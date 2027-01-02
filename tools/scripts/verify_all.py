#!/usr/bin/env python3
"""统一门禁：编码、格式、测试、OpenSpec 校验、决策纪要、规则文档同步、资产扫描与移植知识库结构。

本地与 CI 共用同一入口：python tools/scripts/verify_all.py
所有输出为英文（日志/错误规则）。任一步失败返回非零退出码。
"""

from __future__ import annotations

import hashlib
import os
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent
CHANGES_DIR = ROOT / "openspec" / "changes"

# 禁止提交的游戏资产及其派生文件后缀。
BANNED_SUFFIXES = {
    ".mpq", ".blp", ".mdx", ".mdl", ".w3x", ".w3m", ".w3e", ".w3i",
    ".w3r", ".w3u", ".wpm", ".doo", ".slk", ".tga", ".pcx", ".glb",
    ".bin", ".wav", ".mp3",
}
# 禁止提交的导出目录名（导出数据只允许留在本机）。
BANNED_DIRS = {"slk-exported", "map-parsed", "asset-converted", "assets-export", "local_data"}
# 决策纪要必填小节（按标题前缀匹配，允许标题带括号说明）。
REQUIRED_MEMO_SECTIONS = ("承重约束", "拍板决策", "待确认项")
# 小改动可显式省略三类小节，但必须给出理由。
MEMO_OMISSION_SECTION = "省略说明"
# 规格门小节；规则（cf18151）生效前已开工的 change 不追溯，不得新增。
SPEC_GATE_SECTION = "规格门"
LEGACY_SPEC_GATE_CHANGES = {"melee-playable-loop"}
# 已过规格门的玩法 change 须在决策纪要给出的「规则文档同步」结论小节（按标题前缀匹配）。
# 只做结构存在性校验：结论是否真实、覆盖对照是否更新由 critic 内容层复核（不进机械门禁）。
RULE_DOC_SYNC_SECTION = "规则文档同步"
# design.md 出现规则编号 R-x.y（或 R<章节>）即视为玩法 change，与 config.yaml 玩法引用规则同源。
# 此处不写死 config.yaml 行号：活文档插入规则后行号会漂移，只作语义同源声明。
RULE_REF_PATTERN = re.compile(r"\bR\d+(?:\.\d+)?\b")
# 已过规格门、且成文期触及 crates/ 的实现型 change 须给出「源码分析同步」结论小节。
# 与规则文档同步同口径：只做结构存在性校验，结论真伪 / 覆盖度由 critic 与新层门禁复核。
ANALYSIS_DOC_SYNC_SECTION = "源码分析同步"
CRATES_REF_PATTERN = re.compile(r"\bcrates/[A-Za-z0-9_.-]+/")
# tasks.md 复选框归一化：任意个连续 `- ` 列表前缀后跟复选框都要覆盖。双层
# 列表（如 `- - [ ] 2.1`）同样是实施进度勾选，翻转不该触发规格解锁；此前只认
# 单层前缀，勾选双层列表项会被误判为四件套内容改动。前缀用 [ \t] 限定水平
# 空白，避免 \s 跨行吞掉别的行；捕获组原样回填，只把 [x]/[X] 归一成 [ ]。
TASKS_CHECKBOX_RE = re.compile(rb"(?m)^((?:[ \t]*-[ \t]+)+)\[[ xX]\]")


def enable_line_buffering() -> None:
    """把 stdout 切成行缓冲，消除 CI 管道里 stdout / stderr 日志顺序倒置。

    CI 的 stdout 是管道（块缓冲），而 `[fail]` 与 `Verification FAILED` 走无缓冲
    的 stderr；失败信息先刷出、`[check]` 执行清单到进程退出时才刷出，导致要在
    长日志里翻找失败原因。仅对支持 `reconfigure` 的文本流生效（单测用 StringIO
    替换 stdout 时跳过），不改变任何输出文本内容，也不新增额外噪音。
    """
    if hasattr(sys.stdout, "reconfigure"):
        sys.stdout.reconfigure(line_buffering=True)


def record(failed: list[str], label: str, ok: bool) -> bool:
    """登记一项门禁结果：失败时按执行顺序追加标签，返回原值不改变门禁语义。"""
    if not ok:
        failed.append(label)
    return ok


def checked_run(failed: list[str], label: str, command: list[str]) -> bool:
    """执行一条 run() 门禁并登记失败标签；命令列表与执行顺序不变。"""
    return record(failed, label, run(label, command))


def failure_summary(failed: list[str]) -> str:
    """把失败标签按执行顺序拼成英文结构化汇总行。"""
    return f"failed_checks={','.join(failed)}"


def run(label: str, command: list[str]) -> bool:
    """执行一条检查命令，打印结果并返回是否成功。"""
    print(f"[check] {label}")
    result = subprocess.run(command, cwd=ROOT)
    if result.returncode != 0:
        print(f"[fail] {label}: exit {result.returncode}", file=sys.stderr)
        return False
    return True


def active_change_names() -> list[str]:
    """列出 active（未归档）的 change 目录名。"""
    if not CHANGES_DIR.is_dir():
        return []
    return sorted(
        child.name
        for child in CHANGES_DIR.iterdir()
        if child.is_dir()
        and child.name != "archive"
        and (child / ".openspec.yaml").exists()
    )


def openspec_command(name: str) -> list[str]:
    """构造 openspec validate 命令。

    Windows 上 npm 生成的是 openspec.cmd（批处理），CreateProcess 无法直接
    执行，需经 cmd.exe；Linux/macOS 上的全局命令可直接调用。
    """
    if os.name == "nt":
        return ["cmd", "/c", "openspec", "validate", name]
    return ["openspec", "validate", name]


def openspec_validate_all_command() -> list[str]:
    """构造 `openspec validate --all`（非 strict，校验全部主 specs）。

    归档后 active change 可能为空，逐 change 校验不再覆盖任何主 spec；复用
    `openspec_command` 的平台分支追加一条全量兜底，保证 `openspec/specs/**`
    始终进门禁。MUST NOT 带 `--strict`：既有主 spec 存在超长 requirement，
    严格模式会让门禁恒红。
    """
    return openspec_command("--all")


def asset_scan() -> bool:
    """检查 git 跟踪文件里是否混入了游戏资产或导出数据。"""
    result = subprocess.run(
        ["git", "ls-files", "-z"], cwd=ROOT, capture_output=True, check=True
    )
    problems = []
    for raw in result.stdout.split(b"\0"):
        if not raw:
            continue
        path = Path(raw.decode("utf-8"))
        if path.suffix.lower() in BANNED_SUFFIXES:
            problems.append(f"{path}: banned asset suffix")
        if any(part in BANNED_DIRS for part in path.parts):
            problems.append(f"{path}: exported asset directory")
    if problems:
        print("[fail] asset scan:", file=sys.stderr)
        for problem in problems:
            print(f"  {problem}", file=sys.stderr)
        return False
    print("[check] asset scan OK")
    return True


def memo_sections(text: str) -> dict[str, str]:
    """按 `## ` 标题切分决策纪要；跳过围栏代码块，返回标题到正文的映射。"""
    sections: dict[str, str] = {}
    current: str | None = None
    lines: list[str] = []
    in_fence = False
    for line in text.splitlines():
        if line.startswith("```"):
            in_fence = not in_fence
            continue
        if in_fence:
            continue
        if line.startswith("## "):
            if current is not None:
                sections[current] = "\n".join(lines).strip()
            current = line[3:].strip()
            lines = []
        elif current is not None:
            lines.append(line)
    if current is not None:
        sections[current] = "\n".join(lines).strip()
    return sections


def memo_section_body(sections: dict[str, str], prefix: str) -> str | None:
    """按标题前缀取小节正文；标题不存在返回 None，正文为空返回空串。"""
    for title, body in sections.items():
        if title.startswith(prefix):
            return body
    return None


def decision_memo_check() -> bool:
    """检查每个已写 proposal 的 active change 是否带有效决策纪要。"""
    problems: list[str] = []
    for name in active_change_names():
        change_dir = CHANGES_DIR / name
        if not (change_dir / "proposal.md").is_file():
            continue
        memo = change_dir / "decision-memo.md"
        if not memo.is_file():
            problems.append(f"{name}: decision-memo.md missing")
            continue
        sections = memo_sections(memo.read_text(encoding="utf-8"))
        omission = memo_section_body(sections, MEMO_OMISSION_SECTION)
        if omission is not None:
            if not omission:
                problems.append(f"{name}: omission reason is empty")
            continue
        for prefix in REQUIRED_MEMO_SECTIONS:
            body = memo_section_body(sections, prefix)
            if body is None:
                problems.append(f"{name}: missing section '{prefix}'")
            elif not body:
                problems.append(f"{name}: section '{prefix}' is empty")
    if problems:
        print("[fail] decision memo:", file=sys.stderr)
        for problem in problems:
            print(f"  {problem}", file=sys.stderr)
        return False
    print("[check] decision memo OK")
    return True


def spec_artifact_fingerprint(change_dir: Path) -> str:
    """计算四件套内容指纹，用于判定「规格锁定」是否被解除。

    tasks.md 的复选框翻转属实施进度（apply 每完成一项就勾），单层与双层
    列表前缀都归一化后不触发解锁；其余内容改动与其余三份文件改动均会改变指纹。
    """
    digest = hashlib.sha256()
    paths = [change_dir / "proposal.md", change_dir / "design.md"]
    specs_dir = change_dir / "specs"
    if specs_dir.is_dir():
        paths += sorted(p for p in specs_dir.rglob("*.md") if p.is_file())
    paths.append(change_dir / "tasks.md")
    for path in paths:
        digest.update(path.relative_to(change_dir).as_posix().encode("utf-8"))
        digest.update(b"\0")
        data = path.read_bytes() if path.is_file() else b""
        if path.name == "tasks.md":
            data = TASKS_CHECKBOX_RE.sub(rb"\1[ ]", data)
        digest.update(data)
        digest.update(b"\0")
    return digest.hexdigest()


def gate_field(body: str, key: str) -> str | None:
    """从规格门小节正文读取 `key: value` 字段，取不到返回 None。"""
    pattern = rf"(?m)^\s*[-*]?\s*{re.escape(key)}\s*[:：]\s*(.+?)\s*$"
    match = re.search(pattern, body)
    if match is None:
        return None
    return match.group(1).strip().strip("`").strip()


def spec_gate_check() -> bool:
    """检查每个已写 proposal 的 active change 是否已过规格门且规格仍锁定。"""
    problems: list[str] = []
    for name in active_change_names():
        change_dir = CHANGES_DIR / name
        if not (change_dir / "proposal.md").is_file():
            continue
        memo = change_dir / "decision-memo.md"
        if not memo.is_file():
            continue  # 缺失已由 decision_memo_check 报告，不重复
        sections = memo_sections(memo.read_text(encoding="utf-8"))
        if memo_section_body(sections, MEMO_OMISSION_SECTION) is not None:
            continue  # 省略说明同时豁免规格门，理由非空由 decision_memo_check 校验
        gate = memo_section_body(sections, SPEC_GATE_SECTION)
        if gate is None:
            if name not in LEGACY_SPEC_GATE_CHANGES:
                problems.append(f"{name}: missing section '{SPEC_GATE_SECTION}'")
            continue
        status = gate_field(gate, "status")
        reason = gate_field(gate, "reason")
        if status == "legacy-exempt":
            if name not in LEGACY_SPEC_GATE_CHANGES:
                problems.append(f"{name}: legacy-exempt is not allowed")
            elif not reason:
                problems.append(f"{name}: legacy-exempt reason is empty")
            continue
        if status == "waived":
            if not reason:
                problems.append(f"{name}: waived reason is empty")
            continue
        if status != "approved":
            problems.append(f"{name}: invalid spec gate status {status!r}")
            continue
        recorded = gate_field(gate, "fingerprint")
        current = spec_artifact_fingerprint(change_dir)
        if recorded != current:
            problems.append(
                f"{name}: spec gate fingerprint mismatch "
                f"(recorded={recorded}, current={current}; re-run spec gate)"
            )
    if problems:
        print("[fail] spec gate:", file=sys.stderr)
        for problem in problems:
            print(f"  {problem}", file=sys.stderr)
        return False
    print("[check] spec gate OK")
    return True


def rule_doc_sync_check() -> bool:
    """校验已过规格门的玩法 change 是否给出「规则文档同步」结论（仅结构，语义由 critic 复核）。

    触发条件：active change 的 design.md 引用了 R-x.y（玩法 change）且规格门
    status 为 approved。pending / waived / legacy-exempt / 省略说明 / 非玩法
    change 一律豁免，避免与规格门 fail-closed 信号叠加、不误伤未归档提案与
    历史归档 change。只校验小节存在且非空，不校验结论真伪（诚实边界）。
    """
    problems: list[str] = []
    for name in active_change_names():
        change_dir = CHANGES_DIR / name
        if not (change_dir / "proposal.md").is_file():
            continue
        design = change_dir / "design.md"
        if not design.is_file() or not RULE_REF_PATTERN.search(
            design.read_text(encoding="utf-8")
        ):
            continue  # 非玩法 change，不需要规则文档同步结论
        memo = change_dir / "decision-memo.md"
        if not memo.is_file():
            continue  # 缺失已由 decision_memo_check 报告，不重复
        sections = memo_sections(memo.read_text(encoding="utf-8"))
        if memo_section_body(sections, MEMO_OMISSION_SECTION) is not None:
            continue  # 小改动省略说明同时豁免
        gate = memo_section_body(sections, SPEC_GATE_SECTION)
        if gate is None or gate_field(gate, "status") != "approved":
            continue  # 未过规格门（含 pending）不要求收尾同步结论
        body = memo_section_body(sections, RULE_DOC_SYNC_SECTION)
        if body is None:
            problems.append(f"{name}: missing section '{RULE_DOC_SYNC_SECTION}'")
        elif not body:
            problems.append(f"{name}: section '{RULE_DOC_SYNC_SECTION}' is empty")
    if problems:
        print("[fail] rule doc sync:", file=sys.stderr)
        for problem in problems:
            print(f"  {problem}", file=sys.stderr)
        return False
    print("[check] rule doc sync OK")
    return True


def analysis_doc_sync_check() -> bool:
    """校验已过规格门的实现型 change 是否给出「源码分析同步」结论（仅结构）。

    触发条件：active change 的 design.md / tasks.md 引用了 crates/ 路径（实现型
    change）且规格门 status 为 approved。pending / waived / legacy-exempt /
    省略说明 / 非实现型 change 一律豁免，不误伤未归档提案与历史归档 change。
    只校验小节存在且非空，不校验结论真伪（诚实边界）；docs/analysis/** 自身
    的布局 / front matter / 索引 / 锚由 check_analysis_docs.py 机械复核。
    """
    problems: list[str] = []
    for name in active_change_names():
        change_dir = CHANGES_DIR / name
        if not (change_dir / "proposal.md").is_file():
            continue
        artifacts = "".join(
            (change_dir / filename).read_text(encoding="utf-8")
            for filename in ("design.md", "tasks.md")
            if (change_dir / filename).is_file()
        )
        if not CRATES_REF_PATTERN.search(artifacts):
            continue  # 非实现型 change，不需要源码分析同步结论
        memo = change_dir / "decision-memo.md"
        if not memo.is_file():
            continue  # 缺失已由 decision_memo_check 报告，不重复
        sections = memo_sections(memo.read_text(encoding="utf-8"))
        if memo_section_body(sections, MEMO_OMISSION_SECTION) is not None:
            continue  # 小改动省略说明同时豁免
        gate = memo_section_body(sections, SPEC_GATE_SECTION)
        if gate is None or gate_field(gate, "status") != "approved":
            continue  # 未过规格门（含 pending）不要求收尾同步结论
        body = memo_section_body(sections, ANALYSIS_DOC_SYNC_SECTION)
        if body is None:
            problems.append(f"{name}: missing section '{ANALYSIS_DOC_SYNC_SECTION}'")
        elif not body:
            problems.append(f"{name}: section '{ANALYSIS_DOC_SYNC_SECTION}' is empty")
    if problems:
        print("[fail] analysis doc sync:", file=sys.stderr)
        for problem in problems:
            print(f"  {problem}", file=sys.stderr)
        return False
    print("[check] analysis doc sync OK")
    return True


def development_doc_sync_hint() -> bool:
    """变更提醒（只提示、不拦截）：最近提交触及开发文档单一事实源但未同步文档。

    借 Linux scripts/checkpatch.pl 的「文件增删移是否需更新 MAINTAINERS」提醒
    口径；CI 浅克隆没有 HEAD~1 时静默跳过，不作为门禁失败。
    """
    try:
        result = subprocess.run(
            ["git", "diff", "--name-only", "HEAD~1", "HEAD"],
            cwd=ROOT, capture_output=True, text=True,
        )
        if result.returncode != 0:
            return True
        files = result.stdout.splitlines()
    except OSError:
        return True
    triggers = {"tools/scripts/dazhang.py", "config.toml.example"}
    hit = [f for f in files if f in triggers or f.startswith("crates/w3-export/")]
    if hit and not any(f.startswith("docs/development/") for f in files):
        print(f"hint=development_docs_may_need_update sources={','.join(hit[:5])}")
    return True


def fingerprint_cli(change_name: str) -> int:
    """只读输出指定 active change 的四件套指纹；失败以英文结构化信息报错。"""
    if change_name not in active_change_names():
        print(f"problem=unknown change change={change_name}", file=sys.stderr)
        return 1
    change_dir = CHANGES_DIR / change_name
    missing = [
        name
        for name in ("proposal.md", "design.md", "tasks.md")
        if not (change_dir / name).is_file()
    ]
    if missing:
        print(
            f"problem=missing artifacts change={change_name} missing={','.join(missing)}",
            file=sys.stderr,
        )
        return 1
    print(spec_artifact_fingerprint(change_dir))
    return 0


def main() -> int:
    # 先切行缓冲：后续 [check] 行与末尾汇总 / 结果要按真实顺序实时刷出。
    enable_line_buffering()
    # 按执行顺序收集失败标签；门禁语义仍由 ok 累积，全部 check 一律跑完。
    failed: list[str] = []
    ok = True
    ok &= checked_run(
        failed, "encoding (UTF-8 no BOM, LF)",
        [sys.executable, "tools/scripts/check_encoding.py"],
    )
    ok &= checked_run(
        failed, "code budget (file / function lines)",
        [sys.executable, "tools/scripts/check_code_budget.py"],
    )
    ok &= checked_run(
        failed, "source conventions (comments / logs / scripts)",
        [sys.executable, "tools/scripts/check_source_conventions.py"],
    )
    ok &= checked_run(
        failed, "commit messages (Chinese description / Conventional Commits)",
        [sys.executable, "tools/scripts/check_commit_messages.py"],
    )
    ok &= checked_run(failed, "cargo fmt", ["cargo", "fmt", "--all", "--", "--check"])
    ok &= checked_run(failed, "cargo test", ["cargo", "test", "--workspace"])

    for name in active_change_names():
        ok &= checked_run(failed, f"openspec validate {name}", openspec_command(name))

    # 兜底：归档后 active change 可能为空，上面的逐 change 校验不再覆盖任何
    # 主 spec；追加一条非 strict 的全量校验，保证主 specs 始终进门禁。
    ok &= checked_run(
        failed, "openspec validate --all (main specs)", openspec_validate_all_command(),
    )

    ok &= record(failed, "asset scan", asset_scan())
    ok &= checked_run(
        failed,
        "porting docs (layout / frontmatter / index / dead links / anchors / snippets / no-asset)",
        [sys.executable, "tools/scripts/check_porting_docs.py"],
    )
    ok &= checked_run(
        failed,
        "analysis docs (layout / frontmatter / index / dead links / anchors / diagrams / no-asset)",
        [sys.executable, "tools/scripts/check_analysis_docs.py"],
    )
    ok &= checked_run(
        failed,
        "development docs (layout / frontmatter / index / dead links / homesource / no-asset)",
        [sys.executable, "tools/scripts/check_development_docs.py"],
    )
    ok &= record(failed, "decision memo", decision_memo_check())
    ok &= record(failed, "spec gate", spec_gate_check())
    ok &= record(failed, "rule doc sync", rule_doc_sync_check())
    ok &= record(failed, "analysis doc sync", analysis_doc_sync_check())
    # 只提示、不拦截的提醒不进失败项汇总。
    ok &= development_doc_sync_hint()

    if not ok:
        print(failure_summary(failed), file=sys.stderr)
        print("Verification FAILED", file=sys.stderr)
        return 1
    print("Verification OK")
    return 0


if __name__ == "__main__":
    args = sys.argv[1:]
    if args and args[0] == "--fingerprint":
        if len(args) != 2:
            print("problem=bad arguments reason=missing change name", file=sys.stderr)
            sys.exit(1)
        sys.exit(fingerprint_cli(args[1]))
    if args:
        print(f"problem=bad arguments arg={args[0]}", file=sys.stderr)
        sys.exit(1)
    sys.exit(main())
