#!/usr/bin/env python3
"""检查代码规模预算：单文件行数、函数体行数、总行数、模块文件数。

用法：python tools/scripts/check_code_budget.py
     python tools/scripts/check_code_budget.py --update-baseline

只读统计 crates/**/*.rs，超阈值以英文报错并以非零退出码失败。
阈值（用户 2026-12-02 二次拍板）：单文件 2000 行、单函数 200 行，
单一硬阈值，不另设目标值。
计数口径：只数「非空、非纯注释的代码行」——不算注释与空行；
不统计第三方库自动生成的代码（按路径与文件头标记排除）。
物理行数只在报告中给出供参考。
存量超阈值项登记在 tools/scripts/code_budget_baseline.json 执行 ratchet：
已登记项只许降不许升；未登记的新文件 / 新函数一律按硬阈值判定。
--update-baseline 只允许把已有基线项下调；拆分 / 外置导致函数换文件时，
仅当旧键已从当前统计中消失且函数名相同才允许继承旧上界（取 min），
绝不自动新增无来源的超阈值项，防止用维护动作洗白新引入的超标代码。
输出为英文；注释中文。只用 Python 标准库，平台差异用 os.name 判断。
"""

from __future__ import annotations

import json
import os
import re
import sys
from dataclasses import dataclass
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent
CRATES = ROOT / "crates"
BASELINE = ROOT / "tools" / "scripts" / "code_budget_baseline.json"

# 单一硬阈值（用户 2026-12-02 二次拍板），代码行口径。
FILE_LIMIT = 2000
FUNCTION_LIMIT = 200

# 第三方库自动生成代码不纳入统计：按路径与文件头标记排除。
# 本项目 prost-build 产物在 OUT_DIR（payload.rs 里 include! 引入），
# 不在 crates/**/*.rs 内，天然不进统计；此处为将来生成文件入库兜底。
GENERATED_PATH_MARKERS = ("/proto/", "/generated/", "_generated.rs", ".generated.rs")
GENERATED_HEADER_MARKERS = ("@generated", "DO NOT EDIT", "automatically generated")

# 函数起始行：支持 pub(...) / async / unsafe / const / extern "C" 前缀。
FN_RE = re.compile(
    r"^(?P<indent>[ \t]*)"
    r"(?:pub(?:\([^)]*\))?\s+)?"
    r"(?:async\s+)?(?:unsafe\s+)?(?:const\s+)?(?:extern\s+\"[^\"]+\"\s+)?"
    r"fn\s+(?P<name>[A-Za-z_][A-Za-z0-9_]*)"
)

PLATFORM = "nt" if os.name == "nt" else "posix"


@dataclass
class FileMetrics:
    """单个 .rs 文件的规模指标。"""

    rel: str
    physical: int
    code: int


@dataclass
class FunctionMetrics:
    """单个函数体的规模指标（启发式粗统计）。"""

    rel: str
    name: str
    line: int
    physical: int
    code: int
    is_test: bool

    @property
    def key(self) -> str:
        """基线字典的键：文件 + 函数名；同名方法取最大实测值。"""
        return f"{self.rel}::{self.name}"


def code_line_count(lines: list[str]) -> int:
    """统计非空、非纯注释的代码行；块注释状态跨行延续。

    与 clippy::too_many_lines 的 `code_in_line` 判定同口径：
    只数含代码的行，纯注释行、文档注释行与空行不计，多行字符串内容计入。
    函数体统计为启发式粗统计，包含签名行与闭合括号行，故略高于 clippy。
    """
    count = 0
    in_block = False
    for line in lines:
        stripped = line.strip()
        if not stripped:
            continue
        if in_block:
            if "*/" in stripped:
                rest = stripped.split("*/", 1)[1].strip()
                in_block = False
                if rest and not rest.startswith("//"):
                    count += 1
            continue
        if stripped.startswith("/*"):
            if "*/" not in stripped:
                in_block = True
            continue
        if stripped.startswith("//") or stripped.startswith("*"):
            continue
        count += 1
    return count


def is_generated(path: Path, text: str) -> bool:
    """判断是否为第三方库自动生成的代码，不纳入统计。"""
    rel = path.relative_to(ROOT).as_posix()
    if any(marker in rel for marker in GENERATED_PATH_MARKERS):
        return True
    head = "\n".join(text.split("\n")[:5])
    return any(marker in head for marker in GENERATED_HEADER_MARKERS)


def is_test_file(rel: str) -> bool:
    """判断文件是否属于测试目录、tests.rs 或外置 *_tests.rs 模块。

    内联测试外置统一命名为 `*_tests.rs`（配 `#[path = "..."] mod tests;`）。
    该标记只用于报告测试函数数量，不豁免函数行数硬阈值。
    """
    return (
        "/tests/" in rel
        or rel.endswith("/tests.rs")
        or "/tests.rs" in rel
        or rel.endswith("_test.rs")
        or rel.endswith("_tests.rs")
    )


def measure_file(
    path: Path, text: str
) -> tuple[FileMetrics, list[FunctionMetrics]]:
    """测量单个文件的物理行数 / 代码行数，并用启发式识别函数体跨度。"""
    rel = path.relative_to(ROOT).as_posix()
    lines = text.split("\n")
    file_metrics = FileMetrics(rel=rel, physical=len(lines), code=code_line_count(lines))

    test_block_start = next(
        (i for i, line in enumerate(lines) if re.match(r"^\s*mod\s+tests\s*\{", line)),
        None,
    )
    test_file = is_test_file(rel)
    functions: list[FunctionMetrics] = []
    i = 0
    while i < len(lines):
        match = FN_RE.match(lines[i])
        if not match:
            i += 1
            continue
        indent = len(match.group("indent").replace("\t", "    "))
        name = match.group("name")
        end = None
        for j in range(i + 1, len(lines)):
            candidate = lines[j]
            leading = len(candidate) - len(candidate.lstrip(" \t"))
            if candidate.strip() == "}" and leading == indent:
                end = j
                break
        if end is None:
            i += 1
            continue
        body = lines[i : end + 1]
        is_test = test_file or (
            test_block_start is not None and i >= test_block_start
        )
        functions.append(
            FunctionMetrics(
                rel=rel,
                name=name,
                line=i + 1,
                physical=end - i + 1,
                code=code_line_count(body),
                is_test=is_test,
            )
        )
        i = end + 1
    return file_metrics, functions


def collect() -> tuple[list[FileMetrics], list[FunctionMetrics], int]:
    """遍历 crates/**/*.rs，排除自动生成代码，返回指标与排除文件数。"""
    files: list[FileMetrics] = []
    functions: list[FunctionMetrics] = []
    excluded = 0
    paths = sorted(CRATES.rglob("*.rs"), key=lambda p: p.relative_to(ROOT).as_posix())
    for path in paths:
        text = path.read_text(encoding="utf-8")
        if is_generated(path, text):
            excluded += 1
            continue
        file_metrics, function_metrics = measure_file(path, text)
        files.append(file_metrics)
        functions.extend(function_metrics)
    return files, functions, excluded


def load_baseline() -> dict:
    """读取 ratchet 基线；缺失时返回空基线。"""
    if not BASELINE.exists():
        return {"schema": "code-budget-baseline/1", "files": {}, "functions": {}}
    return json.loads(BASELINE.read_text(encoding="utf-8"))


def write_baseline(baseline: dict) -> None:
    """字节级写基线，避免 Windows 上把 LF 转成 CRLF。"""
    payload = json.dumps(baseline, ensure_ascii=False, indent=2, sort_keys=True) + "\n"
    BASELINE.write_bytes(payload.encode("utf-8"))


def over_limit_items(
    files: list[FileMetrics], functions: list[FunctionMetrics]
) -> tuple[dict[str, int], dict[str, int]]:
    """汇总当前超硬阈值的文件与函数，用于首次生成 / 下调基线。"""
    file_items = {f.rel: f.code for f in files if f.code > FILE_LIMIT}
    function_items: dict[str, int] = {}
    for fn in functions:
        if fn.code <= FUNCTION_LIMIT:
            continue
        function_items[fn.key] = max(function_items.get(fn.key, 0), fn.code)
    return file_items, function_items


def update_baseline(
    files: list[FileMetrics], functions: list[FunctionMetrics]
) -> int:
    """只允许把已有基线项下调；同名函数换路径时继承旧上界。"""
    baseline = load_baseline()
    current_files, current_functions = over_limit_items(files, functions)
    old_files = baseline.get("files", {})
    old_functions = baseline.get("functions", {})
    first_run = not old_files and not old_functions

    if first_run:
        write_baseline(
            {
                "schema": "code-budget-baseline/1",
                "files": current_files,
                "functions": current_functions,
            }
        )
        print(
            f"Baseline created: files={len(current_files)} "
            f"functions={len(current_functions)}"
        )
        return 0

    # 文件：按路径精确匹配，只许下调；新路径文件超阈值且无旧键则拒绝。
    new_files: dict[str, int] = {}
    for key, allowed in old_files.items():
        measured = current_files.get(key)
        if measured is None:
            continue
        if measured > allowed:
            print(
                f"reason=ratchet_increased kind=file file={key} "
                f"measured={measured} allowed={allowed}",
                file=sys.stderr,
            )
            return 1
        new_files[key] = min(allowed, measured)
    for key, measured in current_files.items():
        if key not in old_files:
            print(
                f"reason=unregistered_limit kind=file file={key} measured={measured}",
                file=sys.stderr,
            )
            return 1

    # 函数：拆分 / 外置会换路径，仅当同名旧键已从当前统计中消失才继承。
    disappeared: dict[str, int] = {}
    for key, allowed in old_functions.items():
        if key in current_functions:
            continue
        name = key.rsplit("::", 1)[-1]
        disappeared[name] = min(disappeared.get(name, allowed), allowed)

    new_functions: dict[str, int] = {}
    for key, allowed in old_functions.items():
        measured = current_functions.get(key)
        if measured is None:
            continue
        if measured > allowed:
            print(
                f"reason=ratchet_increased kind=function function={key} "
                f"measured={measured} allowed={allowed}",
                file=sys.stderr,
            )
            return 1
        new_functions[key] = min(allowed, measured)
    for key, measured in current_functions.items():
        if key in old_functions:
            continue
        name = key.rsplit("::", 1)[-1]
        if name in disappeared:
            new_functions[key] = min(disappeared[name], measured)
        else:
            print(
                f"reason=unregistered_limit kind=function function={key} "
                f"measured={measured}",
                file=sys.stderr,
            )
            return 1

    write_baseline(
        {
            "schema": "code-budget-baseline/1",
            "files": new_files,
            "functions": new_functions,
        }
    )
    print(
        f"Baseline updated: files={len(new_files)} functions={len(new_functions)}"
    )
    return 0


def check(
    files: list[FileMetrics],
    functions: list[FunctionMetrics],
    excluded: int,
) -> tuple[list[str], dict]:
    """执行预算检查，返回英文违规列表与统计摘要。"""
    baseline = load_baseline()
    baseline_files = baseline.get("files", {})
    baseline_functions = baseline.get("functions", {})
    violations: list[str] = []

    for file in files:
        if file.rel in baseline_files:
            allowed = baseline_files[file.rel]
            if file.code > allowed:
                violations.append(
                    f"reason=ratchet_increased kind=file file={file.rel} "
                    f"measured={file.code} allowed={allowed}"
                )
        elif file.code > FILE_LIMIT:
            violations.append(
                f"reason=limit kind=file file={file.rel} "
                f"measured={file.code} limit={FILE_LIMIT}"
            )

    for fn in functions:
        if fn.key in baseline_functions:
            allowed = baseline_functions[fn.key]
            if fn.code > allowed:
                violations.append(
                    f"reason=ratchet_increased kind=function function={fn.key} "
                    f"measured={fn.code} allowed={allowed}"
                )
        elif fn.code > FUNCTION_LIMIT:
            violations.append(
                f"reason=limit kind=function function={fn.key} "
                f"measured={fn.code} limit={FUNCTION_LIMIT}"
            )

    summary = {
        "platform": PLATFORM,
        "files": len(files),
        "functions": len(functions),
        "test_functions": sum(1 for fn in functions if fn.is_test),
        "excluded_generated_files": excluded,
        "module_files": len(files),
        "total_physical_lines": sum(f.physical for f in files),
        "total_code_lines": sum(f.code for f in files),
        "over_limit_files": sum(1 for f in files if f.code > FILE_LIMIT),
        "over_limit_functions": sum(
            1 for fn in functions if fn.code > FUNCTION_LIMIT
        ),
        "ratchet_entries": len(baseline_files) + len(baseline_functions),
    }
    return violations, summary


def main() -> int:
    """入口：正常态检查；--update-baseline 为显式维护动作。"""
    update = len(sys.argv) == 2 and sys.argv[1] == "--update-baseline"
    if len(sys.argv) > 1 and not update:
        print("usage: check_code_budget.py [--update-baseline]", file=sys.stderr)
        return 2

    files, functions, excluded = collect()
    if update:
        return update_baseline(files, functions)

    violations, summary = check(files, functions, excluded)
    if violations:
        print("Code budget check FAILED:", file=sys.stderr)
        for violation in violations[:50]:
            print(f"  {violation}", file=sys.stderr)
        if len(violations) > 50:
            print(f"  ... and {len(violations) - 50} more", file=sys.stderr)
        return 1

    details = " ".join(f"{key}={value}" for key, value in summary.items())
    print(f"Code budget OK: {details}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
