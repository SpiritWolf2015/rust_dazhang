#!/usr/bin/env python3
"""移植复刻知识库结构门禁：校验 docs/porting/ 与 docs/INDEX.md 的信息架构。

用户 2026-12-13 拍板「一次性全量固化」文档知识库与移植复刻工作流，本脚本
把知识库约定固化为可执行门禁，由 tools/scripts/verify_all.py 统一调用。

七类检查：
  LAYOUT      —— docs/porting/ 唯一入口 00-索引.md + 五类目录 + 无散落文档。
  FRONTMATTER —— 非索引文档带 status/owner/token/updated，status 取约定值。
  INDEX       —— 非索引文档登记进最近的 00-索引.md；docs/INDEX.md 覆盖全部 md。
  DEAD_LINK   —— 受检文档内相对链接目标可解析。
  ANCHOR      —— 考古文档每条结论段落带 路径:行号 锚，锚根落在 UPSTREAM.md 声明的参考项目内。
  SNIPPET     —— 代码块是 <=15 行短片段（mermaid 图围栏 <=80 行）、紧邻来源锚、不含完整可编译实现。
  NO_ASSET    —— 不出现 MPQ 派生资产 / 导出路径的数据引用，资产文件不入库。

判据防退化：--selftest 在临时目录构造合规迷你知识库，逐类注入缺陷态并断言
对应 reason 出现，恢复后断言再次全绿；正常态运行也先跑自测再扫真实仓库。

用法：python tools/scripts/check_porting_docs.py
      python tools/scripts/check_porting_docs.py --selftest
退出码：0 通过 / 1 校验失败 / 2 参数错误。
输出为英文结构化 key=value；注释中文；只用 Python 标准库、跨平台。
"""

from __future__ import annotations

import re
import sys
import tempfile
from dataclasses import dataclass
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent

# 知识库根目录、唯一总索引与固定参考版本声明；诊断输出一律用仓库相对 POSIX 路径。
PORTING_REL = "docs/porting"
DOCS_INDEX_REL = "docs/INDEX.md"
UPSTREAM_REL = "docs/references/UPSTREAM.md"
ENTRY_NAME = "00-索引.md"

# 六类目录（2026-12-26 新增 openwar3 token）与考古文档前缀（相对 docs/porting/）。
CLASSES = ("warsmash", "vera20k", "openwar3", "comparison", "phases", "reports")
ARCHAEOLOGY_PREFIXES = (
    "warsmash/details/",
    "vera20k/details/",
    "openwar3/details/",
    "comparison/",
)

FM_REQUIRED = ("status", "owner", "token", "updated")
# front matter 的 status 三态见 docs/porting/00-索引.md「写作约定」；
# 同时兼容状态标记 [已核] / [待核] / [取舍] / 【待确认】 的归一化值。
STATUS_VALUES = {"骨架", "在写", "已核", "待核", "取舍", "待确认"}

SNIPPET_MAX_LINES = 15
# 图围栏语言集合：mermaid 流程图 / 时序图 / 类图 / 状态图是图形化推导示意、不是上游代码片段，
# 按 docs/porting/00-索引.md 合规边界允许较完整呈现；独立行数上限防止围栏成为任意超长内容的后门。
DIAGRAM_FENCE_LANGUAGES = {"mermaid"}
DIAGRAM_MAX_LINES = 80
# 格式模板围栏（front matter 写法示例）不是上游代码片段，豁免来源锚 / 完整实现检查，
# 但仍受短片段行数上限约束，避免成为超长内容的后门。
TEMPLATE_FENCE_LANGUAGES = {"yaml", "yml"}
# 结论 / 证据小节编号（docs/porting/00-索引.md 单篇九段结构）；1 背景、8 迁移提示豁免。
CONCLUSION_SECTIONS = {"2", "3", "4", "5", "6", "7", "9"}
CONCLUSION_MARKER_RE = re.compile(r"\[(?:已核|待核|取舍)\]|【待确认】")
SECTION_HEADING_RE = re.compile(r"^##\s+(\d+)\.")
# 本项目内部证据锚的根（固定提交定位由 docs/references/UPSTREAM.md 声明的锚承担）。
PROJECT_ROOTS = {"docs", "openspec", "crates", "tools", ".github"}

LINK_RE = re.compile(r"\[[^\]]*\]\(([^)]+)\)")
INLINE_CODE_RE = re.compile(r"`([^`]+)`")
EXTERNAL_PREFIXES = ("http://", "https://", "mailto:", "data:", "ftp://")

# 路径:行号 形式锚；路径须含扩展名，行号支持 42 / 760-768 两种写法。
# `docs/porting/**` 的篇目与索引文件名含中文（如 `00-索引.md`、`03-玩法层组织与算法.md`），
# 路径段用 `\w`（Python 默认 Unicode）兼容中文文件名；若退回纯 ASCII 字符类，
# 结论段里的中文路径锚会被误判为 anchor_missing。
ANCHOR_RE = re.compile(
    r"(?<![\w./\\-])"
    r"(?P<path>[A-Za-z0-9_][\w./\\-]*\.[A-Za-z0-9_-]+)"
    r":(?P<line>\d+(?:-\d+)?)"
)
# UPSTREAM.md「固定参考版本」表格行：第一列项目名、第三列固定提交。
UPSTREAM_ROW_RE = re.compile(
    r"(?m)^\|\s*`([^`]+)`\s*\|[^|]*\|\s*`([0-9a-fA-F]{7,40})`\s*\|"
)
# docs/porting/00-索引.md「上游 token → 目录映射」表格行：token / 目录 / 上游项目。
TOKEN_ROW_RE = re.compile(
    r"(?m)^\|\s*`([^`]+)`\s*\|\s*`([^`]+)`\s*\|([^|]*)\|"
)
PORTING_ENTRY_REL = "docs/porting/00-索引.md"

# 完整可编译实现特征：入口函数定义，或类声明带成对花括号的完整函数体。
FN_MAIN_RE = re.compile(
    r"\bfn\s+main\s*\(|\bfunc\s+main\s*\(|\bint\s+main\s*\("
    r"|\bpublic\s+static\s+void\s+main\s*\("
)
CLASS_DECL_RE = re.compile(r"\b(?:public\s+|abstract\s+|final\s+)?class\s+[A-Za-z_]\w*")

# MPQ 派生资产后缀（与 verify_all.py::BANNED_SUFFIXES 同源）。
ASSET_EXTENSIONS = (
    "mpq", "blp", "mdx", "mdl", "w3x", "w3m", "w3e", "w3i", "w3r", "w3u",
    "wpm", "doo", "slk", "tga", "pcx", "glb", "wav", "mp3",
)
BANNED_FILE_SUFFIXES = {"." + ext for ext in ASSET_EXTENSIONS}
ASSET_SUFFIX_RE = re.compile(r"\.(?:" + "|".join(ASSET_EXTENSIONS) + r")\b", re.I)
# 导出目录名（与 verify_all.py::BANNED_DIRS 同源，另含导出根目录 assets）。
EXPORT_DIR_MARKERS = {
    "slk-exported", "map-parsed", "asset-converted", "assets-export",
    "local_data", "assets",
}
# config.toml / local_data 只允许出现在说明散文，不允许作为数据路径引用。
DATA_PATH_MARKERS = ("config.toml", "local_data", "local-data")


@dataclass
class CodeBlock:
    """围栏代码块：0-based 起止行索引与内容行列表。"""

    start: int
    end: int
    content: list[str]


def read(path: Path) -> str:
    """字节级读取 UTF-8 文本；坏字节容错替换，避免门禁自身崩溃。"""
    return path.read_bytes().decode("utf-8", errors="replace")


def write_fixture(path: Path, text: str) -> None:
    """字节级写自测 fixture，避免 Windows 上把 LF 转成 CRLF。"""
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(text.encode("utf-8"))


def rel(root: Path, path: Path) -> str:
    """取相对 root 的 POSIX 路径；绝不把本机绝对路径写进诊断输出。"""
    text = path.as_posix()
    prefix = root.as_posix().rstrip("/") + "/"
    if text.startswith(prefix):
        return text[len(prefix):]
    return path.name


def ascii_value(value: str) -> str:
    """把可能含中文的诊断数据转义成 ASCII，保证运行输出全英文。"""
    return value.encode("unicode_escape").decode("ascii")[:80]


def has_cjk(text: str) -> bool:
    """判断文本是否含 CJK 统一表意文字。"""
    return any("\u4e00" <= ch <= "\u9fff" for ch in text)


def parse_front_matter(text: str) -> dict[str, str] | None:
    """解析文件开头的 YAML front matter；缺失或格式不完整返回 None。"""
    lines = text.splitlines()
    if not lines or lines[0].strip() != "---":
        return None
    end = None
    for i in range(1, len(lines)):
        if lines[i].strip() == "---":
            end = i
            break
    if end is None:
        return None
    fields: dict[str, str] = {}
    for line in lines[1:end]:
        match = re.match(r"^([A-Za-z_][\w-]*)\s*:\s*(.*)$", line)
        if match:
            fields[match.group(1)] = match.group(2).strip().strip("\"'")
    return fields


def front_matter_end(lines: list[str]) -> int:
    """返回 front matter 结束行（含）的 0-based 索引；无 front matter 返回 -1。"""
    if not lines or lines[0].strip() != "---":
        return -1
    for i in range(1, len(lines)):
        if lines[i].strip() == "---":
            return i
    return -1


def code_blocks(lines: list[str]) -> list[CodeBlock]:
    """切出所有 ``` 围栏代码块；未闭合块按到文件末尾处理。"""
    blocks: list[CodeBlock] = []
    i = 0
    while i < len(lines):
        if not lines[i].lstrip().startswith("```"):
            i += 1
            continue
        closed = False
        for j in range(i + 1, len(lines)):
            if lines[j].lstrip().startswith("```"):
                blocks.append(CodeBlock(start=i, end=j, content=lines[i + 1:j]))
                i = j + 1
                closed = True
                break
        if not closed:
            blocks.append(CodeBlock(start=i, end=len(lines) - 1, content=lines[i + 1:]))
            break
    return blocks


def paragraphs(lines: list[str], blocks: list[CodeBlock]) -> list[tuple[int, str, str | None]]:
    """按空行分段，返回 (1-based 起始行, 段落文本, 所在小节编号)。

    跳过 front matter、代码块与标题 / 引用行；小节编号取最近的 `## N.` 标题，
    用于区分九段结构里的结论 / 证据段与背景 / 迁移提示段。
    """
    fenced: set[int] = set()
    for block in blocks:
        fenced.update(range(block.start, block.end + 1))
    fm_end = front_matter_end(lines)
    result: list[tuple[int, str, str | None]] = []
    current: list[tuple[int, str]] = []
    section: str | None = None

    def flush() -> None:
        if current:
            result.append((current[0][0], "\n".join(item[1] for item in current), section))
            current.clear()

    for i, line in enumerate(lines):
        stripped = line.strip()
        heading = SECTION_HEADING_RE.match(stripped)
        if heading:
            flush()
            section = heading.group(1)
            continue
        if i <= fm_end or i in fenced or not stripped or stripped.startswith("#") or stripped.startswith(">"):
            flush()
            continue
        current.append((i + 1, line))
    flush()
    return result


def local_links(text: str):
    """产出 markdown 链接里的本地目标（去锚点、去标题、跳过外部协议）。"""
    for match in LINK_RE.finditer(text):
        target = match.group(1).strip()
        if target.startswith("<") and target.endswith(">"):
            target = target[1:-1].strip()
        target = target.split(" \"", 1)[0].strip()
        if target.startswith(EXTERNAL_PREFIXES):
            continue
        target = target.split("#", 1)[0].strip()
        if target:
            yield target


def link_exists(root: Path, source: Path, target: str) -> bool:
    """依次按「源文档同目录 / docs 根 / 仓库根」解析本地链接目标。"""
    docs = root / "docs"
    candidates = (
        (source.parent / target).resolve(),
        (docs / target.lstrip("/")).resolve(),
        (root / target.lstrip("/")).resolve(),
    )
    return any(candidate.exists() for candidate in candidates)


def data_references(text: str, lines: list[str]) -> list[tuple[int, str]]:
    """收集「作为数据引用」的路径形态：链接目标 / 代码块内容 / front matter 值 / 反引号路径。

    说明散文里提到 war3.mpq 或 config.toml 不受本项约束；只有引用形态才受检。
    """
    refs: list[tuple[int, str]] = []
    for lineno, line in enumerate(lines, 1):
        for match in LINK_RE.finditer(line):
            target = match.group(1).strip()
            if target.startswith("<") and target.endswith(">"):
                target = target[1:-1].strip()
            target = target.split(" \"", 1)[0].strip()
            if target.startswith(EXTERNAL_PREFIXES):
                continue
            refs.append((lineno, target.split("#", 1)[0].strip()))
    fields = parse_front_matter(text)
    if fields:
        for value in fields.values():
            refs.append((1, value))
    for block in code_blocks(lines):
        for offset, content_line in enumerate(block.content):
            refs.append((block.start + 2 + offset, content_line))
    for lineno, line in enumerate(lines, 1):
        for match in INLINE_CODE_RE.finditer(line):
            token = match.group(1)
            if "/" in token or "\\" in token:
                refs.append((lineno, token))
    return refs


def upstream_roots(root: Path) -> tuple[set[str], set[str]]:
    """解析「声明的参考项目根」与固定提交集合。

    根集合 = UPSTREAM.md 固定参考版本表格里的项目名，加上 00-索引.md token 映射表中
    明确绑定到某个上游项目的 token（如 warsmash -> WarsmashModEngine）。
    """
    path = root / UPSTREAM_REL
    if not path.is_file():
        return set(), set()
    rows = UPSTREAM_ROW_RE.findall(read(path))
    projects = {name.strip() for name, _ in rows}
    commits = {commit.strip().lower() for _, commit in rows}
    roots = set(projects)
    entry = root / PORTING_ENTRY_REL
    if entry.is_file():
        for token, _directory, upstream_cell in TOKEN_ROW_RE.findall(read(entry)):
            if any(project in upstream_cell for project in projects):
                roots.add(token.strip())
    return roots, commits


def check_layout(root: Path, porting: Path, porting_md: list[Path]) -> list[str]:
    """LAYOUT：唯一入口、五类目录、无散落未分类文档、无资产文件入库。"""
    violations: list[str] = []
    if not porting.is_dir():
        # 骨架由 docs-owner 建立；缺失时给出明确可诊断结论，不崩也不静默通过。
        return [f"reason=porting_root_missing path={PORTING_REL} note=skeleton_not_ready"]
    entry = porting / ENTRY_NAME
    if not entry.is_file():
        violations.append(f"reason=porting_entry_missing path={PORTING_REL}/{ENTRY_NAME}")
    root_indexes = [p for p in porting.glob("*.md") if p.name.startswith("00-索引")]
    if len(root_indexes) > 1 or (root_indexes and root_indexes[0].name != ENTRY_NAME):
        violations.append(f"reason=porting_entry_not_unique path={PORTING_REL}")
    for cls in CLASSES:
        if not (porting / cls).is_dir():
            violations.append(f"reason=porting_class_missing path={PORTING_REL}/{cls}")
    for path in porting.glob("*.md"):
        if path.name != ENTRY_NAME:
            violations.append(
                f"reason=layout_unclassified path={rel(root, path)} note=root_level_doc"
            )
    for child in porting.iterdir():
        if child.is_dir() and child.name not in CLASSES:
            violations.append(
                f"reason=layout_unclassified path={rel(root, child)} note=unknown_class"
            )
    for path in porting_md:
        parts = path.relative_to(porting).parts
        if len(parts) > 1 and parts[0] not in CLASSES:
            violations.append(
                f"reason=layout_unclassified path={rel(root, path)} note=unknown_class_doc"
            )
    for path in porting.rglob("*"):
        if path.is_file() and path.suffix.lower() in BANNED_FILE_SUFFIXES:
            violations.append(f"reason=no_asset_file path={rel(root, path)}")
    return violations


def check_index_coverage(root: Path, docs: Path, all_md: list[Path], index: Path) -> list[str]:
    """INDEX：docs/INDEX.md 覆盖所有 docs/**/*.md（无孤儿）。"""
    if not docs.is_dir():
        return ["reason=docs_root_missing path=docs"]
    if not index.is_file():
        return [f"reason=index_missing path={DOCS_INDEX_REL}"]
    text = read(index)
    violations: list[str] = []
    for path in all_md:
        path_rel = rel(root, path)
        if path_rel == DOCS_INDEX_REL:
            continue
        short = path_rel[len("docs/"):] if path_rel.startswith("docs/") else path_rel
        if path.name not in text and short not in text and path_rel not in text:
            violations.append(f"reason=index_orphan path={path_rel}")
    return violations


def check_upstream_declaration(root: Path) -> list[str]:
    """ANCHOR 语义锁：UPSTREAM.md 必须能解析出非空项目名与固定提交集合。"""
    projects, commits = upstream_roots(root)
    if not projects or not commits:
        return [
            f"reason=anchor_upstream_unparsed path={UPSTREAM_REL} "
            f"note=project_or_commit_missing"
        ]
    return []


def check_frontmatter(root: Path, porting_md: list[Path]) -> list[str]:
    """FRONTMATTER：非索引文档四字段齐全且 status 取约定值。"""
    violations: list[str] = []
    for path in porting_md:
        if path.name == ENTRY_NAME:
            continue
        path_rel = rel(root, path)
        fields = parse_front_matter(read(path))
        if fields is None:
            violations.append(f"reason=frontmatter_missing path={path_rel}")
            continue
        for key in FM_REQUIRED:
            if not fields.get(key):
                violations.append(f"reason=frontmatter_field path={path_rel} field={key}")
        status = fields.get("status", "").strip().strip("[]【】").strip()
        if status and status not in STATUS_VALUES:
            violations.append(
                f"reason=frontmatter_status path={path_rel} status={ascii_value(status)}"
            )
    return violations


def check_porting_index(root: Path, porting: Path, porting_md: list[Path]) -> list[str]:
    """INDEX：每篇非索引文档登记进最近的 00-索引.md（防知识库孤儿）。"""
    violations: list[str] = []
    for path in porting_md:
        if path.name == ENTRY_NAME:
            continue
        path_rel = rel(root, path)
        index: Path | None = None
        cur = path.parent
        while True:
            candidate = cur / ENTRY_NAME
            if candidate.is_file():
                index = candidate
                break
            if cur == porting:
                break
            cur = cur.parent
        if index is None:
            violations.append(f"reason=porting_index_missing path={path_rel}")
            continue
        text = read(index)
        short = path.relative_to(index.parent).as_posix()
        if path.name not in text and short not in text:
            violations.append(
                f"reason=porting_index_orphan path={path_rel} index={rel(root, index)}"
            )
    return violations


def check_dead_links(root: Path, scanned: list[Path]) -> list[str]:
    """DEAD_LINK：受检文档内相对链接目标存在。"""
    violations: list[str] = []
    for path in scanned:
        path_rel = rel(root, path)
        for target in local_links(read(path)):
            if not link_exists(root, path, target):
                violations.append(
                    f"reason=dead_link path={path_rel} target={ascii_value(target)}"
                )
    return violations


def check_anchors(
    root: Path,
    porting: Path,
    porting_md: list[Path],
    roots: set[str],
    commits: set[str],
) -> list[str]:
    """ANCHOR：考古文档结论段落带 路径:行号 锚，且锚根落在声明的参考项目根下。

    锚根形态三类：① 显式 `项目名/token/相对路径:行号`；② 本项目内部证据锚
    （docs/ / openspec/ 等，固定提交定位由 UPSTREAM.md 的锚承担）；③ 相对项目根的
    裸 / 缩写锚（如 `Camera.java:232-286`），须由文档自己声明固定提交与参考项目，
    依据 00-索引.md 合规边界「每条片段带来源锚与 token 与固定提交」及 §9 缩写约定。
    """
    violations: list[str] = []
    for path in porting_md:
        if path.name == ENTRY_NAME:
            continue
        short = path.relative_to(porting).as_posix()
        if not any(short.startswith(prefix) for prefix in ARCHAEOLOGY_PREFIXES):
            continue
        path_rel = rel(root, path)
        text = read(path)
        lines = text.splitlines()
        declares_commit = any(commit in text for commit in commits)
        declares_project = any(
            re.search(r"(?<![\w-])" + re.escape(name) + r"(?![\w-])", text)
            for name in roots
        )
        declared_root = declares_commit and declares_project
        for lineno, body, section in paragraphs(lines, code_blocks(lines)):
            if not has_cjk(body):
                continue
            # 有九段结构时按小节编号判结论段；无编号时回退到状态标记。
            is_conclusion = (
                section in CONCLUSION_SECTIONS
                if section is not None
                else bool(CONCLUSION_MARKER_RE.search(body))
            )
            if is_conclusion and not ANCHOR_RE.search(body):
                violations.append(f"reason=anchor_missing path={path_rel} line={lineno}")
        for match in ANCHOR_RE.finditer(text):
            anchor_path = match.group("path")
            anchor_root = anchor_path.replace("\\", "/").split("/", 1)[0]
            if anchor_root in roots or anchor_root in PROJECT_ROOTS or declared_root:
                continue
            violations.append(
                f"reason=anchor_root_unknown path={path_rel} "
                f"anchor={ascii_value(match.group(0))} root={ascii_value(anchor_root)}"
            )
    return violations


def check_snippets(root: Path, scanned: list[Path]) -> list[str]:
    """SNIPPET：短片段 / 图围栏独立上限、紧邻来源锚、不含完整可编译实现特征。"""
    violations: list[str] = []
    for path in scanned:
        path_rel = rel(root, path)
        lines = read(path).splitlines()
        for block in code_blocks(lines):
            lineno = block.start + 1
            body = "\n".join(block.content)
            size = len(block.content)
            fence = lines[block.start].strip().lstrip("`").strip().lower()
            is_diagram = fence in DIAGRAM_FENCE_LANGUAGES
            # 图围栏按独立上限判红并标明 fence；模板 / 普通代码片段仍守 15 行上限。
            limit = DIAGRAM_MAX_LINES if is_diagram else SNIPPET_MAX_LINES
            if size > limit:
                reason = "diagram_too_long" if is_diagram else "snippet_too_long"
                suffix = f" fence={fence}" if is_diagram else ""
                violations.append(
                    f"reason={reason} path={path_rel} line={lineno} "
                    f"lines={size} limit={limit}{suffix}"
                )
            # front matter 写法示例等格式模板不是上游代码片段，只受行数上限约束。
            if fence in TEMPLATE_FENCE_LANGUAGES:
                continue
            window = (
                lines[max(0, block.start - 3):block.start]
                + lines[block.end + 1:block.end + 3]
            )
            if not any(ANCHOR_RE.search(line) for line in window):
                violations.append(f"reason=snippet_no_anchor path={path_rel} line={lineno}")
            if FN_MAIN_RE.search(body) or (
                CLASS_DECL_RE.search(body) and "{" in body and "}" in body
            ):
                violations.append(f"reason=snippet_full_impl path={path_rel} line={lineno}")
    return violations


def check_no_asset(root: Path, scanned: list[Path]) -> list[str]:
    """NO_ASSET：禁止 MPQ 派生资产 / 导出路径以数据引用形态出现。"""
    violations: list[str] = []
    for path in scanned:
        path_rel = rel(root, path)
        text = read(path)
        for lineno, ref in data_references(text, text.splitlines()):
            low = ref.replace("\\", "/").lower()
            parts = set(low.split("/"))
            if ASSET_SUFFIX_RE.search(ref):
                violations.append(
                    f"reason=no_asset_asset_path path={path_rel} line={lineno} "
                    f"ref={ascii_value(ref)}"
                )
            if parts & EXPORT_DIR_MARKERS:
                violations.append(
                    f"reason=no_asset_export_dir path={path_rel} line={lineno} "
                    f"ref={ascii_value(ref)}"
                )
            if any(marker in low for marker in DATA_PATH_MARKERS):
                violations.append(
                    f"reason=no_asset_data_ref path={path_rel} line={lineno} "
                    f"ref={ascii_value(ref)}"
                )
    return violations


def scan(root: Path) -> tuple[list[str], dict]:
    """执行一次完整扫描，返回结构化违规清单与统计摘要。"""
    docs = root / "docs"
    porting = docs / "porting"
    index = docs / "INDEX.md"
    all_md = sorted(p for p in docs.rglob("*.md") if p.is_file()) if docs.is_dir() else []
    porting_md = (
        sorted(p for p in porting.rglob("*.md") if p.is_file()) if porting.is_dir() else []
    )
    scanned = sorted(set(porting_md + ([index] if index.is_file() else [])))

    violations: list[str] = []
    violations.extend(check_layout(root, porting, porting_md))
    violations.extend(check_index_coverage(root, docs, all_md, index))
    skeleton_ready = porting.is_dir()
    if not skeleton_ready:
        # 骨架未就位时短路后续针对 porting 的检查，让诊断聚焦根因。
        return violations, summary(violations, len(scanned), skeleton_ready, "ok")

    roots, commits = upstream_roots(root)
    violations.extend(check_upstream_declaration(root))
    violations.extend(check_frontmatter(root, porting_md))
    violations.extend(check_porting_index(root, porting, porting_md))
    violations.extend(check_dead_links(root, scanned))
    violations.extend(check_anchors(root, porting, porting_md, roots, commits))
    violations.extend(check_snippets(root, scanned))
    violations.extend(check_no_asset(root, scanned))
    return violations, summary(violations, len(scanned), skeleton_ready, "ok")


def summary(violations: list[str], files: int, skeleton_ready: bool, selftest: str) -> dict:
    """构造英文结构化统计摘要。"""
    return {
        "skeleton_ready": "true" if skeleton_ready else "false",
        "files": files,
        "violations": len(violations),
        "selftest": selftest,
    }


def fixture_front_matter(status: str = "已核", token: str = "porting") -> str:
    """自测 fixture 的合规 front matter 文本。"""
    return (
        "---\nstatus: " + status + "\nowner: porting-docs\ntoken: " + token
        + "\nupdated: 2026-12-13\n---\n\n"
    )


def build_fixture(tmp: Path) -> dict[str, str]:
    """构造合规迷你知识库，返回 相对路径 -> 原文 以便逐案恢复。"""
    porting = tmp / "docs" / "porting"
    for cls in CLASSES:
        (porting / cls).mkdir(parents=True, exist_ok=True)
    (porting / "warsmash" / "details").mkdir(parents=True, exist_ok=True)
    (porting / "vera20k" / "details").mkdir(parents=True, exist_ok=True)

    fm = fixture_front_matter()
    entries: dict[str, str] = {
        "docs/references/UPSTREAM.md": (
            "# 上游参考项目（只读）\n\n"
            "| 项目 | 本地路径 | 固定提交 | 上游 | 许可证 |\n"
            "|---|---|---|---|---|\n"
            "| `vera20k` | `C:/open_rts/vera20k` | `305ea3a75` | https://example.invalid/vera20k | GPLv3 |\n"
            "| `WarsmashModEngine` | `C:/open_rts/WarsmashModEngine` | "
            "`f9e0aeed4be372d6016519d0e97b384aa873f374` | https://example.invalid/wme | AGPLv3 |\n"
        ),
        "docs/INDEX.md": (
            "# Docs Index\n\n"
            "- [references/UPSTREAM.md](references/UPSTREAM.md)\n"
            "- [porting/00-索引.md](porting/00-索引.md)\n"
            "- [porting/warsmash/00-索引.md](porting/warsmash/00-索引.md)\n"
            "- [porting/warsmash/details/01-示例.md](porting/warsmash/details/01-示例.md)\n"
            "- [porting/vera20k/00-索引.md](porting/vera20k/00-索引.md)\n"
            "- [porting/comparison/00-索引.md](porting/comparison/00-索引.md)\n"
            "- [porting/comparison/01-对照.md](porting/comparison/01-对照.md)\n"
            "- [porting/phases/01-阶段.md](porting/phases/01-阶段.md)\n"
            "- [porting/reports/01-报告.md](porting/reports/01-报告.md)\n"
        ),
        "docs/porting/00-索引.md": (
            "# Porting Index\n\n"
            "- [warsmash/00-索引.md](warsmash/00-索引.md)\n"
            "- [warsmash/details/01-示例.md](warsmash/details/01-示例.md)\n"
            "- [vera20k/00-索引.md](vera20k/00-索引.md)\n"
            "- [comparison/00-索引.md](comparison/00-索引.md)\n"
            "- [comparison/01-对照.md](comparison/01-对照.md)\n"
            "- [phases/01-阶段.md](phases/01-阶段.md)\n"
            "- [reports/01-报告.md](reports/01-报告.md)\n"
        ),
        "docs/porting/warsmash/00-索引.md": (
            "# Warsmash Index\n\n- [details/01-示例.md](details/01-示例.md)\n"
        ),
        "docs/porting/vera20k/00-索引.md": "# Vera20k Index\n",
        "docs/porting/comparison/00-索引.md": (
            "# Comparison Index\n\n- [01-对照.md](01-对照.md)\n"
        ),
        "docs/porting/warsmash/details/01-示例.md": (
            fm + "# 示例考古结论\n\n## 2. 结论\n\n"
            "依据 `vera20k/src/net/lockstep.rs:42` 的帧编排，命令按序入队。\n\n"
            "来源锚：`vera20k/src/net/lockstep.rs:42`\n\n"
            "```rust\nlet frame = 30;\nlet order = \"stable\";\n```\n\n"
            "上段片段据 `vera20k/src/net/lockstep.rs:42`。\n"
        ),
        "docs/porting/comparison/01-对照.md": (
            fixture_front_matter(token="comparison") + "# 对照结论\n\n"
            "对照 `vera20k/src/net/lockstep.rs:42` 与 "
            "`WarsmashModEngine/jassparser/Parser.java:17`，结论为仅借鉴语义。\n"
        ),
        "docs/porting/phases/01-阶段.md": (
            fm + "# 阶段\n\n阶段划分见 [索引](../00-索引.md)。\n"
        ),
        "docs/porting/reports/01-报告.md": (
            fm + "# 报告\n\n报告结论见 [索引](../00-索引.md)。\n"
        ),
    }
    for path_rel, text in entries.items():
        write_fixture(tmp / path_rel, text)
    return entries


def has_reason(violations: list[str], reason: str) -> bool:
    """判断违规清单里是否出现指定 reason= 值。"""
    return any(line.startswith("reason=" + reason + " ") for line in violations)


def run_selftest() -> int:
    """构造各类缺陷态断言判据真红、正常态真绿，防判据退化为恒真。"""
    results: list[tuple[str, bool, list[str]]] = []
    with tempfile.TemporaryDirectory() as td:
        tmp = Path(td)
        entries = build_fixture(tmp)
        clean, _ = scan(tmp)
        results.append(("BASELINE_GREEN", not clean, clean))

        def patch(path_rel: str, text: str) -> list[str]:
            write_fixture(tmp / path_rel, text)
            return scan(tmp)[0]

        def restore(path_rel: str) -> None:
            write_fixture(tmp / path_rel, entries[path_rel])

        # CASE：缺 front matter 与非法 status。
        v = patch("docs/porting/phases/01-阶段.md", "# 阶段\n\n无元数据正文。\n")
        results.append(("FRONTMATTER_MISSING", has_reason(v, "frontmatter_missing"), v))
        restore("docs/porting/phases/01-阶段.md")

        v = patch(
            "docs/porting/phases/01-阶段.md",
            fixture_front_matter(status="已核对") + "# 阶段\n\n阶段见索引。\n",
        )
        results.append(("FRONTMATTER_STATUS", has_reason(v, "frontmatter_status"), v))
        restore("docs/porting/phases/01-阶段.md")

        # CASE：未登记进最近索引的孤儿文档。
        orphan = "docs/porting/phases/02-未登记.md"
        write_fixture(tmp / orphan, fixture_front_matter() + "# 孤儿\n\n正文。\n")
        v = scan(tmp)[0]
        results.append(("PORTING_INDEX_ORPHAN", has_reason(v, "porting_index_orphan"), v))
        (tmp / orphan).unlink()

        # CASE：docs/INDEX.md 出现死链 / 未覆盖孤儿。
        v = patch("docs/INDEX.md", entries["docs/INDEX.md"] + "\n[坏链接](porting/MISSING.md)\n")
        results.append(("DEAD_LINK", has_reason(v, "dead_link"), v))
        v = patch(
            "docs/INDEX.md",
            entries["docs/INDEX.md"].replace(
                "- [porting/reports/01-报告.md](porting/reports/01-报告.md)\n", ""
            ),
        )
        results.append(("INDEX_ORPHAN", has_reason(v, "index_orphan"), v))
        restore("docs/INDEX.md")

        # CASE：考古文档结论段落无锚 / 锚根未声明。
        archaeology = "docs/porting/warsmash/details/01-示例.md"
        v = patch(archaeology, entries[archaeology] + "\n这是一条没有来源锚的结论段落。\n")
        results.append(("ANCHOR_MISSING", has_reason(v, "anchor_missing"), v))
        v = patch(archaeology, entries[archaeology] + "\n另见 `ghostproj/src/X.java:1`。\n")
        results.append(("ANCHOR_ROOT_UNKNOWN", has_reason(v, "anchor_root_unknown"), v))
        # 文档声明了固定提交与参考项目时，相对项目根的裸 / 缩写锚合规（防判据恒真）。
        v = patch(
            archaeology,
            entries[archaeology] + "\n固定提交 `305ea3a75`，另见 `core/src/X.java:1`。\n",
        )
        results.append(("ANCHOR_DECLARED_ROOT_OK", not has_reason(v, "anchor_root_unknown"), v))
        restore(archaeology)

        # CASE：无紧邻来源锚的代码块 / 超长片段 / 完整可编译实现。
        report = "docs/porting/reports/01-报告.md"
        anchor_line = "来源锚：`vera20k/src/net/lockstep.rs:42`\n\n"
        v = patch(report, entries[report] + "\n```\nlet x = 1;\n```\n")
        results.append(("SNIPPET_NO_ANCHOR", has_reason(v, "snippet_no_anchor"), v))
        long_body = "```\n" + "".join(f"let n{i} = {i};\n" for i in range(16)) + "```\n"
        v = patch(report, entries[report] + "\n" + anchor_line + long_body)
        results.append(("SNIPPET_TOO_LONG", has_reason(v, "snippet_too_long"), v))
        full_impl = "```rust\nfn main() {\n    println!(\"hi\");\n}\n```\n"
        v = patch(report, entries[report] + "\n" + anchor_line + full_impl)
        results.append(("SNIPPET_FULL_IMPL", has_reason(v, "snippet_full_impl"), v))
        restore(report)

        # front matter 写法模板豁免来源锚，但仍受短片段行数上限约束。
        entry = "docs/porting/00-索引.md"
        template = "```yaml\nstatus: 已核\nowner: port-doc-syncer\n```\n"
        v = patch(entry, entries[entry] + "\n" + template)
        results.append(("SNIPPET_TEMPLATE_OK", not has_reason(v, "snippet_no_anchor"), v))
        long_template = "```yaml\n" + "".join(f"k{i}: v{i}\n" for i in range(16)) + "```\n"
        v = patch(entry, entries[entry] + "\n" + long_template)
        results.append(("TEMPLATE_TOO_LONG", has_reason(v, "snippet_too_long"), v))
        restore(entry)

        # CASE：mermaid 图是图形化推导示意、非上游代码片段，按独立上限放行；仍须紧邻来源锚。
        def mermaid_diagram(content_lines: int) -> str:
            """生成合规 mermaid 流程图围栏，content_lines 为围栏内内容行数。"""
            body = ["```mermaid", "flowchart TD"]
            i = 0
            while len(body) - 1 < content_lines:
                body.append(f"    N{i}[节点{i}] --> N{i + 1}[节点{i + 1}]")
                i += 1
            body.append("```")
            return "\n".join(body) + "\n"

        diagram_anchor = "来源锚：`vera20k/src/net/lockstep.rs:42`\n\n"
        v = patch(report, entries[report] + "\n" + diagram_anchor + mermaid_diagram(16))
        results.append(("DIAGRAM_MERMAID_OK", not v, v))
        v = patch(report, entries[report] + "\n" + diagram_anchor + mermaid_diagram(79))
        results.append(("DIAGRAM_MERMAID_LONG_OK", not v, v))
        v = patch(report, entries[report] + "\n" + diagram_anchor + mermaid_diagram(80))
        results.append(("DIAGRAM_MERMAID_BOUNDARY_OK", not v, v))
        v = patch(report, entries[report] + "\n" + diagram_anchor + mermaid_diagram(81))
        results.append((
            "DIAGRAM_MERMAID_TOO_LONG",
            has_reason(v, "diagram_too_long")
            and any("fence=mermaid" in line for line in v)
            and not has_reason(v, "snippet_too_long"),
            v,
        ))
        v = patch(report, entries[report] + "\n" + mermaid_diagram(16))
        results.append((
            "DIAGRAM_MERMAID_NO_ANCHOR",
            has_reason(v, "snippet_no_anchor") and not has_reason(v, "snippet_too_long"),
            v,
        ))
        # 非图围栏 16 行仍触发 15 行上限，图围栏豁免不得外溢到代码片段。
        long_text_fence = "```text\n" + "".join(f"line {i}\n" for i in range(16)) + "```\n"
        v = patch(report, entries[report] + "\n" + diagram_anchor + long_text_fence)
        results.append(("DIAGRAM_CODE_FENCE_STILL_15", has_reason(v, "snippet_too_long"), v))
        restore(report)

        # CASE：资产路径 / 导出目录作为数据引用。
        v = patch("docs/INDEX.md", entries["docs/INDEX.md"] + "\n[数据](porting/reports/units.mpq)\n")
        results.append(("NO_ASSET_ASSET_PATH", has_reason(v, "no_asset_asset_path"), v))
        v = patch("docs/INDEX.md", entries["docs/INDEX.md"] + "\n[导出](local_data/summary.json)\n")
        results.append(("NO_ASSET_EXPORT_DIR", has_reason(v, "no_asset_export_dir"), v))
        v = patch("docs/INDEX.md", entries["docs/INDEX.md"] + "\n[配置](config.toml)\n")
        results.append(("NO_ASSET_DATA_REF", has_reason(v, "no_asset_data_ref"), v))
        restore("docs/INDEX.md")

        # CASE：根目录散落未分类文档。
        write_fixture(tmp / "docs" / "porting" / "散落.md", fixture_front_matter() + "# 散落\n")
        v = scan(tmp)[0]
        results.append(("LAYOUT_UNCLASSIFIED", has_reason(v, "layout_unclassified"), v))
        (tmp / "docs" / "porting" / "散落.md").unlink()

        # CASE：UPSTREAM.md 声明缺失应触发 ANCHOR 语义锁。
        upstream = tmp / UPSTREAM_REL
        upstream.unlink()
        v = scan(tmp)[0]
        results.append(("ANCHOR_UPSTREAM_MISSING", has_reason(v, "anchor_upstream_unparsed"), v))
        write_fixture(upstream, entries[UPSTREAM_REL])
        v = scan(tmp)[0]
        results.append(("ANCHOR_UPSTREAM_OK", not has_reason(v, "anchor_upstream_unparsed"), v))

        restored, _ = scan(tmp)
        results.append(("RESTORED_GREEN", not restored, restored))
        results.append(("PORTING_SKELETON_OK", not has_reason(clean, "porting_root_missing"), clean))

    # 类比 ss 导航语义锁：空仓库骨架缺失 MUST 被明确拦下而非静默通过。
    with tempfile.TemporaryDirectory() as td2:
        broken, _ = scan(Path(td2))
    results.append(("PORTING_SKELETON_MISSING", has_reason(broken, "porting_root_missing"), broken))

    failed = 0
    for name, ok, detail in results:
        print(f"SELFTEST {name:<28} {'OK' if ok else 'FAIL'}")
        if not ok:
            failed += 1
            for line in detail[:6]:
                print("    " + line, file=sys.stderr)
    print(f"selftest: cases={len(results)} failed={failed}")
    return 1 if failed else 0


def main() -> int:
    """入口：正常态先跑自测再扫真实仓库；--selftest 只跑自测。"""
    args = sys.argv[1:]
    if args == ["--selftest"]:
        return run_selftest()
    if args:
        print(
            f"reason=bad_arguments arg={ascii_value(args[0])} "
            f"usage=check_porting_docs.py [--selftest]",
            file=sys.stderr,
        )
        return 2

    # 统一门禁一次调用即覆盖「判据真红自测 + 真实仓库扫描」，防判据退化为恒真。
    selftest = run_selftest()
    violations, stats = scan(ROOT)
    stats["selftest"] = "ok" if selftest == 0 else "fail"
    for line in violations:
        print(line, file=sys.stderr)
    details = " ".join(f"{key}={value}" for key, value in stats.items())
    print(f"porting docs: {details}")
    if selftest != 0 or violations:
        print("Porting docs check FAILED", file=sys.stderr)
        return 1
    print("Porting docs OK")
    return 0


if __name__ == "__main__":
    sys.exit(main())
