#!/usr/bin/env python3
"""检查代码规模预算：单文件行数、函数体行数、总行数、模块文件数。

用法：python tools/check_code_budget.py
     python tools/check_code_budget.py --update-baseline

只读统计 crates/**/*.rs，超阈值以英文报错并以非零退出码失败。
判定口径为「非空、非纯注释的代码行」，对齐 clippy::too_many_lines 与
pnpm CODE_STYLE_GUIDE 的计数口径；物理行数只在报告中给出供参考。
存量超红线项登记在 tools/code_budget_baseline.json 执行 ratchet：
已登记项只许降不许升；未登记的新文件 / 新函数一律按目标值判定。
--update-baseline 只允许把已有基线项下调，绝不自动新增超红线项，
防止用维护动作洗白新引入的超标代码；新增项须人工审查后手动登记。
输出为英文；注释中文。只用 Python 标准库，平台差异用 os.name 判断。
"""

from __future__ import annotations

import json
import os
import re
import sys
from dataclasses import dataclass
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
CRATES = ROOT / "crates"
BASELINE = ROOT / "tools" / "code_budget_baseline.json"

# 单文件硬红线（用户 2026-12-02 经验值），代码行口径。
FILE_RED_LINE = 2000
# 单文件目标值：新代码 MUST 遵守、存量收敛目标。
FILE_TARGET = 1000
# 单函数硬红线（用户 2026-12-02 经验值），代码行口径。
FUNCTION_RED_LINE = 200
# 单函数目标值：对齐 clippy too-many-lines-threshold 官方默认 100。
FUNCTION_TARGET = 100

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
    去掉函数体外层大括号、trim 首尾空行后，只数含代码的行。
    多行字符串内容计入，纯注释行与空行不计。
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


def rust_files() -> list[Path]:
    """返回 crates/** 下全部 .rs 文件，按相对路径稳定排序。"""
    return sorted(CRATES.rglob("*.rs"), key=lambda p: p.relative_to(ROOT).as_posix())


def is_test_file(rel: str) -> bool:
    """判断文件是否属于测试目录、tests.rs 或外置 *_tests.rs 模块。

    内联测试外置统一命名为 `*_tests.rs`（配 `#[path = "..."] mod tests;`），
    门禁据此豁免测试函数，对齐 pnpm「Tests are exempt」与 clippy 实践。
    """
    return (
        "/tests/" in rel
        or rel.endswith("/tests.rs")
        or "/tests.rs" in rel
        or rel.endswith("_test.rs")
        or rel.endswith("_tests.rs")
    )


def measure_file(path: Path) -> tuple[FileMetrics, list[FunctionMetrics]]:
    """测量单个文件的物理行数 / 代码行数，并用启发式识别函数体跨度。"""
    rel = path.relative_to(ROOT).as_posix()
    lines = path.read_text(encoding="utf-8").split("\n")
    file_metrics = FileMetrics(rel=rel, physical=len(lines), code=code_line_count(lines))

    first_cfg_test = next(
        (i for i, line in enumerate(lines) if "#[cfg(test)]" in line), None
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
            first_cfg_test is not None and i >= first_cfg_test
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


def load_baseline() -> dict:
    """读取 ratchet 基线；缺失时返回空基线。"""
    if not BASELINE.exists():
        return {"schema": "code-budget-baseline/1", "files": {}, "functions": {}}
    return json.loads(BASELINE.read_text(encoding="utf-8"))


def write_baseline(baseline: dict) -> None:
    """字节级写基线，避免 Windows 上把 LF 转成 CRLF。"""
    payload = json.dumps(baseline, ensure_ascii=False, indent=2, sort_keys=True) + "\n"
    BASELINE.write_bytes(payload.encode("utf-8"))


def over_target_items(
    files: list[FileMetrics], functions: list[FunctionMetrics]
) -> tuple[dict[str, int], dict[str, int]]:
    """汇总当前超目标值的文件与函数，用于首次生成 / 下调基线。

    ratchet 覆盖所有超目标值项，而不只是超硬红线项；否则存量项会在
    门禁启用当天全部以 reason=target 报红，形同虚设。
    """
    file_items = {f.rel: f.code for f in files if f.code > FILE_TARGET}
    function_items: dict[str, int] = {}
    for fn in functions:
        if fn.is_test or fn.code <= FUNCTION_TARGET:
            continue
        function_items[fn.key] = max(function_items.get(fn.key, 0), fn.code)
    return file_items, function_items


def update_baseline(
    files: list[FileMetrics], functions: list[FunctionMetrics]
) -> int:
    """只允许把已有基线项下调，绝不自动新增超目标值项。"""
    baseline = load_baseline()
    current_files, current_functions = over_target_items(files, functions)
    first_run = not baseline.get("files") and not baseline.get("functions")

    new_files: dict[str, int] = {}
    for key, allowed in baseline.get("files", {}).items():
        measured = current_files.get(key)
        if measured is None:
            # 该项已降到目标值以下，从基线移除。
            continue
        new_files[key] = min(allowed, measured)

    new_functions: dict[str, int] = {}
    for key, allowed in baseline.get("functions", {}).items():
        measured = current_functions.get(key)
        if measured is None:
            continue
        new_functions[key] = min(allowed, measured)

    if first_run:
        # 首次生成：把当前所有超目标值项按实测值登记为 ratchet 上界。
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

    # 只允许下调：若当前实测反而超过旧上界，显式拒绝，防止洗白新超标。
    for key, measured in current_files.items():
        if key in baseline.get("files", {}) and measured > baseline["files"][key]:
            print(
                f"reason=ratchet_increased kind=file file={key} "
                f"measured={measured} allowed={baseline['files'][key]}",
                file=sys.stderr,
            )
            return 1
    for key, measured in current_functions.items():
        if (
            key in baseline.get("functions", {})
            and measured > baseline["functions"][key]
        ):
            print(
                f"reason=ratchet_increased kind=function function={key} "
                f"measured={measured} allowed={baseline['functions'][key]}",
                file=sys.stderr,
            )
            return 1

    # 首次运行允许创建基线；此后若出现未登记的新超红线项，拒绝自动登记。
    if baseline.get("files") or baseline.get("functions"):
        for key in current_files:
            if key not in baseline.get("files", {}):
                print(
                    f"reason=unregistered_red_line kind=file file={key} "
                    f"measured={current_files[key]}",
                    file=sys.stderr,
                )
                return 1
        for key in current_functions:
            if key not in baseline.get("functions", {}):
                print(
                    f"reason=unregistered_red_line kind=function function={key} "
                    f"measured={current_functions[key]}",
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
    files: list[FileMetrics], functions: list[FunctionMetrics]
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
        elif file.code > FILE_RED_LINE:
            violations.append(
                f"reason=red_line kind=file file={file.rel} "
                f"measured={file.code} limit={FILE_RED_LINE}"
            )
        elif file.code > FILE_TARGET:
            violations.append(
                f"reason=target kind=file file={file.rel} "
                f"measured={file.code} limit={FILE_TARGET}"
            )

    for fn in functions:
        if fn.is_test:
            continue
        if fn.key in baseline_functions:
            allowed = baseline_functions[fn.key]
            if fn.code > allowed:
                violations.append(
                    f"reason=ratchet_increased kind=function function={fn.key} "
                    f"measured={fn.code} allowed={allowed}"
                )
        elif fn.code > FUNCTION_RED_LINE:
            violations.append(
                f"reason=red_line kind=function function={fn.key} "
                f"measured={fn.code} limit={FUNCTION_RED_LINE}"
            )
        elif fn.code > FUNCTION_TARGET:
            violations.append(
                f"reason=target kind=function function={fn.key} "
                f"measured={fn.code} limit={FUNCTION_TARGET}"
            )

    over_files = sum(1 for f in files if f.code > FILE_RED_LINE)
    over_functions = sum(
        1 for fn in functions if not fn.is_test and fn.code > FUNCTION_RED_LINE
    )
    summary = {
        "platform": PLATFORM,
        "files": len(files),
        "functions": len(functions),
        "module_files": len(files),
        "total_physical_lines": sum(f.physical for f in files),
        "total_code_lines": sum(f.code for f in files),
        "over_red_line_files": over_files,
        "over_red_line_functions": over_functions,
        "ratchet_entries": len(baseline_files) + len(baseline_functions),
    }
    return violations, summary


def main() -> int:
    """入口：正常态检查；--update-baseline 为显式维护动作。"""
    update = len(sys.argv) == 2 and sys.argv[1] == "--update-baseline"
    if len(sys.argv) > 1 and not update:
        print("usage: check_code_budget.py [--update-baseline]", file=sys.stderr)
        return 2

    files: list[FileMetrics] = []
    functions: list[FunctionMetrics] = []
    for path in rust_files():
        file_metrics, function_metrics = measure_file(path)
        files.append(file_metrics)
        functions.extend(function_metrics)

    if update:
        return update_baseline(files, functions)

    violations, summary = check(files, functions)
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
