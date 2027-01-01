#!/usr/bin/env python3
"""本项目源码分析知识库结构门禁：校验 docs/analysis/ 的信息架构与源码锚。

用户 2027-01-01 拍板「独立 docs/analysis/ 层 + 机械门禁」：本层承载本项目
crates/ 的架构 / 调用链 / 关键算法分析，与 docs/porting/ 的上游考古推导层
互不替代。判据沿用 check_porting_docs.py 的七类检查，并额外要求每条
crates/ 锚的行号真实可打开，避免文档落后于源码后沉淀死锚。

七类检查：
  LAYOUT      —— docs/analysis/ 唯一入口 00-索引.md + 六类目录 + 无散落文档。
  FRONTMATTER —— 非索引文档带 status/owner/crates/updated，status 取约定值。
  INDEX       —— 非索引文档登记进最近的 00-索引.md；docs/INDEX.md 覆盖全部 md。
  DEAD_LINK   —— 受检文档内相对链接目标可解析。
  ANCHOR      —— 结论段落带 路径:行号 锚，crates/ 锚行号真实可打开。
  DIAGRAM     —— mermaid 图围栏 <=80 行、紧邻来源锚；其它围栏 <=15 行。
  NO_ASSET    —— 不出现 MPQ 派生资产 / 导出路径的数据引用。

判据防退化：--selftest 在临时目录构造合规迷你知识库与源码，逐类注入缺陷态
并断言对应 reason 出现，恢复后断言再次全绿；正常态运行也先跑自测再扫真实仓库。

用法：python tools/scripts/check_analysis_docs.py
      python tools/scripts/check_analysis_docs.py --selftest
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

# 源码分析层根目录、唯一总索引与文档总入口；诊断输出一律用仓库相对 POSIX 路径。
ANALYSIS_REL = "docs/analysis"
DOCS_INDEX_REL = "docs/INDEX.md"
ENTRY_NAME = "00-索引.md"

# 按 crate / 子系统分组，另设未归类区（借 Linux Documentation/staging/）。
CLASSES = ("core", "content", "net", "client", "crosscutting", "staging")

FM_REQUIRED = ("status", "owner", "crates", "updated")
# 状态迁移规则见 docs/analysis/00-索引.md「稳定度与迁移」：骨架 -> 在写 -> 已核，
# 已核篇可转「测试中」，废弃篇保留原号标「废弃」，移出知识库才标「已移除」。
STATUS_VALUES = {"骨架", "在写", "已核", "测试中", "废弃", "已移除"}

SNIPPET_MAX_LINES = 15
DIAGRAM_FENCE_LANGUAGES = {"mermaid"}
DIAGRAM_MAX_LINES = 80
TEMPLATE_FENCE_LANGUAGES = {"yaml", "yml"}
# 七段结构的结论 / 证据小节编号；1 背景、8 不适用于本层。
CONCLUSION_SECTIONS = {"2", "3", "4", "5", "6", "7"}
CONCLUSION_MARKER_RE = re.compile(r"\[(?:已核|待核|取舍)\]|【待确认】")
SECTION_HEADING_RE = re.compile(r"^##\s+(\d+)\.")
PROJECT_ROOTS = {"crates", "docs", "openspec", "tools", ".github"}

LINK_RE = re.compile(r"\[[^\]]*\]\(([^)]+)\)")
INLINE_CODE_RE = re.compile(r"`([^`]+)`")
EXTERNAL_PREFIXES = ("http://", "https://", "mailto:", "data:", "ftp://")

# 路径:行号 形式锚；路径须含扩展名，行号支持 42 / 760-768 两种写法。
ANCHOR_RE = re.compile(
    r"(?<![\w./\\-])"
    r"(?P<path>[A-Za-z0-9_][\w./\\-]*\.[A-Za-z0-9_-]+)"
    r":(?P<line>\d+(?:-\d+)?)"
)

# MPQ 派生资产后缀（与 verify_all.py::BANNED_SUFFIXES 同源）。
ASSET_EXTENSIONS = (
    "mpq", "blp", "mdx", "mdl", "w3x", "w3m", "w3e", "w3i", "w3r", "w3u",
    "wpm", "doo", "slk", "tga", "pcx", "glb", "wav", "mp3",
)
BANNED_FILE_SUFFIXES = {"." + ext for ext in ASSET_EXTENSIONS}
ASSET_SUFFIX_RE = re.compile(r"\.(?:" + "|".join(ASSET_EXTENSIONS) + r")\b", re.I)
EXPORT_DIR_MARKERS = {
    "slk-exported", "map-parsed", "asset-converted", "assets-export",
    "local_data", "assets",
}
DATA_PATH_MARKERS = ("config.toml", "local_data", "local-data")

FN_MAIN_RE = re.compile(r"\bfn\s+main\s*\(")
CLASS_DECL_RE = re.compile(r"\b(?:pub\s+)?struct\s+[A-Za-z_]\w*")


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
    """按空行分段，返回 (1-based 起始行, 段落文本, 所在小节编号)。"""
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
        yield target.split("#", 1)[0].strip()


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
    """收集「作为数据引用」的路径形态：链接目标 / 代码块内容 / front matter 值 / 反引号路径。"""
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


def check_layout(root: Path, analysis: Path, analysis_md: list[Path]) -> list[str]:
    """LAYOUT：唯一入口、六类目录、无散落未分类文档、无资产文件入库。"""
    violations: list[str] = []
    if not analysis.is_dir():
        return [f"reason=analysis_root_missing path={ANALYSIS_REL} note=skeleton_not_ready"]
    if not (analysis / ENTRY_NAME).is_file():
        violations.append(f"reason=analysis_entry_missing path={ANALYSIS_REL}/{ENTRY_NAME}")
    root_indexes = [p for p in analysis.glob("*.md") if p.name.startswith("00-索引")]
    if len(root_indexes) > 1 or (root_indexes and root_indexes[0].name != ENTRY_NAME):
        violations.append(f"reason=analysis_entry_not_unique path={ANALYSIS_REL}")
    for cls in CLASSES:
        if not (analysis / cls).is_dir():
            violations.append(f"reason=analysis_class_missing path={ANALYSIS_REL}/{cls}")
    for path in analysis.glob("*.md"):
        if path.name != ENTRY_NAME:
            violations.append(f"reason=layout_unclassified path={rel(root, path)} note=root_level_doc")
    for child in analysis.iterdir():
        if child.is_dir() and child.name not in CLASSES:
            violations.append(f"reason=layout_unclassified path={rel(root, child)} note=unknown_class")
    for path in analysis_md:
        parts = path.relative_to(analysis).parts
        if len(parts) > 1 and parts[0] not in CLASSES:
            violations.append(f"reason=layout_unclassified path={rel(root, path)} note=unknown_class_doc")
    for path in analysis.rglob("*"):
        if path.is_file() and path.suffix.lower() in BANNED_FILE_SUFFIXES:
            violations.append(f"reason=no_asset_file path={rel(root, path)}")
    return violations


def check_index_coverage(root: Path, docs: Path, index: Path) -> list[str]:
    """INDEX：docs/INDEX.md 覆盖所有 docs/analysis/**/*.md（无孤儿）。"""
    if not index.is_file():
        return [f"reason=index_missing path={DOCS_INDEX_REL}"]
    text = read(index)
    violations: list[str] = []
    for path in sorted((docs / "analysis").rglob("*.md")):
        if not path.is_file():
            continue
        path_rel = rel(root, path)
        short = path_rel[len("docs/"):] if path_rel.startswith("docs/") else path_rel
        if path.name not in text and short not in text and path_rel not in text:
            violations.append(f"reason=index_orphan path={path_rel}")
    return violations


def check_frontmatter(root: Path, analysis_md: list[Path]) -> list[str]:
    """FRONTMATTER：非索引文档四字段齐全且 status 取约定值。"""
    violations: list[str] = []
    for path in analysis_md:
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
            violations.append(f"reason=frontmatter_status path={path_rel} status={ascii_value(status)}")
    return violations


def check_analysis_index(root: Path, analysis: Path, analysis_md: list[Path]) -> list[str]:
    """INDEX：每篇非索引文档登记进最近的 00-索引.md（防知识库孤儿）。"""
    violations: list[str] = []
    for path in analysis_md:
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
            if cur == analysis:
                break
            cur = cur.parent
        if index is None:
            violations.append(f"reason=analysis_index_missing path={path_rel}")
            continue
        text = read(index)
        short = path.relative_to(index.parent).as_posix()
        if path.name not in text and short not in text:
            violations.append(f"reason=analysis_index_orphan path={path_rel} index={rel(root, index)}")
    return violations


def check_dead_links(root: Path, scanned: list[Path]) -> list[str]:
    """DEAD_LINK：受检文档内相对链接目标存在。"""
    violations: list[str] = []
    for path in scanned:
        path_rel = rel(root, path)
        for target in local_links(read(path)):
            if target and not link_exists(root, path, target):
                violations.append(f"reason=dead_link path={path_rel} target={ascii_value(target)}")
    return violations


def check_anchors(root: Path, analysis_md: list[Path]) -> list[str]:
    """ANCHOR：结论段落带 路径:行号 锚，且 crates/ 锚行号真实可打开。

    与 check_porting_docs.py 的差别：本层锚指向本项目源码，行号漂移会让结论
    失真，故额外按文件真实行数校验（防文档落后于源码后沉淀死锚）。
    """
    violations: list[str] = []
    line_cache: dict[Path, int] = {}
    for path in analysis_md:
        if path.name == ENTRY_NAME:
            continue
        path_rel = rel(root, path)
        text = read(path)
        lines = text.splitlines()
        blocks = code_blocks(lines)
        for lineno, body, section in paragraphs(lines, blocks):
            if not has_cjk(body):
                continue
            is_conclusion = (
                section in CONCLUSION_SECTIONS
                if section is not None
                else bool(CONCLUSION_MARKER_RE.search(body))
            )
            if is_conclusion and not ANCHOR_RE.search(body):
                violations.append(f"reason=anchor_missing path={path_rel} line={lineno}")
        for match in ANCHOR_RE.finditer(text):
            anchor_path = match.group("path").replace("\\", "/")
            anchor_root = anchor_path.split("/", 1)[0]
            if anchor_root not in PROJECT_ROOTS:
                violations.append(
                    f"reason=anchor_root_unknown path={path_rel} "
                    f"anchor={ascii_value(match.group(0))} root={ascii_value(anchor_root)}"
                )
                continue
            if anchor_root != "crates":
                continue
            source = root / anchor_path
            if source not in line_cache:
                line_cache[source] = len(read(source).splitlines()) if source.is_file() else 0
            total = line_cache[source]
            if total == 0:
                violations.append(f"reason=anchor_file_missing path={path_rel} anchor={ascii_value(match.group(0))}")
                continue
            nums = [int(x) for x in match.group("line").split("-")]
            if nums[0] < 1 or nums[-1] > total:
                violations.append(
                    f"reason=anchor_out_of_range path={path_rel} "
                    f"anchor={ascii_value(match.group(0))} max={total}"
                )
    return violations


def check_diagrams(root: Path, scanned: list[Path]) -> list[str]:
    """DIAGRAM：图围栏独立上限、紧邻来源锚、不含完整可编译实现特征。"""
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
            limit = DIAGRAM_MAX_LINES if is_diagram else SNIPPET_MAX_LINES
            if size > limit:
                reason = "diagram_too_long" if is_diagram else "snippet_too_long"
                suffix = f" fence={fence}" if is_diagram else ""
                violations.append(
                    f"reason={reason} path={path_rel} line={lineno} lines={size} limit={limit}{suffix}"
                )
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
                    f"reason=no_asset_asset_path path={path_rel} line={lineno} ref={ascii_value(ref)}"
                )
            if parts & EXPORT_DIR_MARKERS:
                violations.append(
                    f"reason=no_asset_export_dir path={path_rel} line={lineno} ref={ascii_value(ref)}"
                )
            if any(marker in low for marker in DATA_PATH_MARKERS):
                violations.append(
                    f"reason=no_asset_data_ref path={path_rel} line={lineno} ref={ascii_value(ref)}"
                )
    return violations


def scan(root: Path) -> tuple[list[str], dict]:
    """执行一次完整扫描，返回结构化违规清单与统计摘要。"""
    docs = root / "docs"
    analysis = docs / "analysis"
    index = docs / "INDEX.md"
    analysis_md = (
        sorted(p for p in analysis.rglob("*.md") if p.is_file()) if analysis.is_dir() else []
    )
    scanned = sorted(set(analysis_md + ([index] if index.is_file() else [])))

    violations: list[str] = []
    violations.extend(check_layout(root, analysis, analysis_md))
    if not analysis.is_dir():
        return violations, summary(violations, len(scanned), False, "ok")
    violations.extend(check_index_coverage(root, docs, index))
    violations.extend(check_frontmatter(root, analysis_md))
    violations.extend(check_analysis_index(root, analysis, analysis_md))
    violations.extend(check_dead_links(root, scanned))
    violations.extend(check_anchors(root, analysis_md))
    violations.extend(check_diagrams(root, scanned))
    violations.extend(check_no_asset(root, scanned))
    return violations, summary(violations, len(scanned), True, "ok")


def summary(violations: list[str], files: int, skeleton_ready: bool, selftest: str) -> dict:
    """构造英文结构化统计摘要。"""
    return {
        "skeleton_ready": "true" if skeleton_ready else "false",
        "files": files,
        "violations": len(violations),
        "selftest": selftest,
    }


def fixture_front_matter(status: str = "已核") -> str:
    """自测 fixture 的合规 front matter 文本。"""
    return (
        "---\nstatus: " + status + "\nowner: analysis-docs\ncrates: crates/w3-core/"
        "\nupdated: 2027-01-01\n---\n\n"
    )


def build_fixture(tmp: Path) -> dict[str, str]:
    """构造合规迷你知识库与源码，返回 相对路径 -> 原文 以便逐案恢复。"""
    analysis = tmp / "docs" / "analysis"
    for cls in CLASSES:
        (analysis / cls).mkdir(parents=True, exist_ok=True)
    (tmp / "crates" / "w3-core" / "src").mkdir(parents=True, exist_ok=True)
    (tmp / "crates" / "w3-core" / "src" / "lib.rs").write_bytes(
        "\n".join(f"pub fn f{i}() {{}}" for i in range(20)).encode("utf-8") + b"\n"
    )
    entries: dict[str, str] = {
        "docs/INDEX.md": (
            "# Docs Index\n\n"
            "- [analysis/00-索引.md](analysis/00-索引.md)\n"
            "- [analysis/core/00-索引.md](analysis/core/00-索引.md)\n"
            "- [analysis/core/01-示例.md](analysis/core/01-示例.md)\n"
        ),
        "docs/analysis/00-索引.md": (
            "# Analysis Index\n\n"
            "- [core/00-索引.md](core/00-索引.md)\n"
            "- [core/01-示例.md](core/01-示例.md)\n"
            "- [content/00-索引.md](content/00-索引.md)\n"
            "- [net/00-索引.md](net/00-索引.md)\n"
            "- [client/00-索引.md](client/00-索引.md)\n"
            "- [crosscutting/00-索引.md](crosscutting/00-索引.md)\n"
            "- [staging/00-索引.md](staging/00-索引.md)\n"
        ),
        "docs/analysis/core/00-索引.md": "# Core Index\n\n- [01-示例.md](01-示例.md)\n",
        "docs/analysis/content/00-索引.md": "# Content Index\n",
        "docs/analysis/net/00-索引.md": "# Net Index\n",
        "docs/analysis/client/00-索引.md": "# Client Index\n",
        "docs/analysis/crosscutting/00-索引.md": "# Crosscutting Index\n",
        "docs/analysis/staging/00-索引.md": "# Staging Index\n",
        "docs/analysis/core/01-示例.md": (
            fixture_front_matter()
            + "# 示例源码分析\n\n## 2. 结论\n\n"
            "帧推进见 `crates/w3-core/src/lib.rs:3` 的整数帧语义。\n\n"
            "来源锚：`crates/w3-core/src/lib.rs:3`\n\n"
            "```mermaid\nflowchart TD\n    A[帧] --> B[结算]\n```\n\n"
            "上图节点对应 `crates/w3-core/src/lib.rs:3`。\n"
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

        doc = "docs/analysis/core/01-示例.md"
        v = patch(doc, "# 示例\n\n无元数据正文。\n")
        results.append(("FRONTMATTER_MISSING", has_reason(v, "frontmatter_missing"), v))
        restore(doc)

        v = patch(doc, fixture_front_matter(status="已核对") + "# 示例\n\n正文。\n")
        results.append(("FRONTMATTER_STATUS", has_reason(v, "frontmatter_status"), v))
        restore(doc)

        orphan = "docs/analysis/core/02-未登记.md"
        write_fixture(tmp / orphan, fixture_front_matter() + "# 孤儿\n\n正文。\n")
        v = scan(tmp)[0]
        results.append(("ANALYSIS_INDEX_ORPHAN", has_reason(v, "analysis_index_orphan"), v))
        (tmp / orphan).unlink()

        v = patch("docs/INDEX.md", entries["docs/INDEX.md"].replace(
            "- [analysis/core/01-示例.md](analysis/core/01-示例.md)\n", ""))
        results.append(("INDEX_ORPHAN", has_reason(v, "index_orphan"), v))
        restore("docs/INDEX.md")

        v = patch("docs/INDEX.md", entries["docs/INDEX.md"] + "\n[坏链接](analysis/MISSING.md)\n")
        results.append(("DEAD_LINK", has_reason(v, "dead_link"), v))
        restore("docs/INDEX.md")

        v = patch(doc, entries[doc] + "\n这是一条没有来源锚的结论段落。\n")
        results.append(("ANCHOR_MISSING", has_reason(v, "anchor_missing"), v))
        v = patch(doc, entries[doc] + "\n另见 `ghost/src/X.rs:1`。\n")
        results.append(("ANCHOR_ROOT_UNKNOWN", has_reason(v, "anchor_root_unknown"), v))
        v = patch(doc, entries[doc] + "\n另见 `crates/w3-core/src/lib.rs:9999`。\n")
        results.append(("ANCHOR_OUT_OF_RANGE", has_reason(v, "anchor_out_of_range"), v))
        v = patch(doc, entries[doc] + "\n另见 `crates/w3-core/src/nope.rs:1`。\n")
        results.append(("ANCHOR_FILE_MISSING", has_reason(v, "anchor_file_missing"), v))
        restore(doc)

        anchor_line = "来源锚：`crates/w3-core/src/lib.rs:3`\n\n"
        # 追加块前后 3 行窗口 MUST 无锚，否则会被既有锚放行。
        v = patch(doc, entries[doc] + "\n填充行一。\n填充行二。\n填充行三。\n填充行四。\n\n```\nlet x = 1;\n```\n")
        results.append(("SNIPPET_NO_ANCHOR", has_reason(v, "snippet_no_anchor"), v))
        long_body = "```\n" + "".join(f"let n{i} = {i};\n" for i in range(16)) + "```\n"
        v = patch(doc, entries[doc] + "\n" + anchor_line + long_body)
        results.append(("SNIPPET_TOO_LONG", has_reason(v, "snippet_too_long"), v))
        full_impl = "```rust\nfn main() {\n    println!(\"hi\");\n}\n```\n"
        v = patch(doc, entries[doc] + "\n" + anchor_line + full_impl)
        results.append(("SNIPPET_FULL_IMPL", has_reason(v, "snippet_full_impl"), v))
        restore(doc)

        def diagram(content_lines: int) -> str:
            """生成合规 mermaid 流程图围栏。"""
            body = ["```mermaid", "flowchart TD"]
            i = 0
            while len(body) - 1 < content_lines:
                body.append(f"    N{i}[节点{i}] --> N{i + 1}[节点{i + 1}]")
                i += 1
            body.append("```")
            return "\n".join(body) + "\n"

        v = patch(doc, entries[doc] + "\n" + anchor_line + diagram(81))
        results.append((
            "DIAGRAM_TOO_LONG",
            has_reason(v, "diagram_too_long") and not has_reason(v, "snippet_too_long"), v,
        ))
        restore(doc)

        v = patch("docs/INDEX.md", entries["docs/INDEX.md"] + "\n[数据](analysis/core/units.mpq)\n")
        results.append(("NO_ASSET_ASSET_PATH", has_reason(v, "no_asset_asset_path"), v))
        restore("docs/INDEX.md")

        write_fixture(tmp / "docs" / "analysis" / "散落.md", fixture_front_matter() + "# 散落\n")
        v = scan(tmp)[0]
        results.append(("LAYOUT_UNCLASSIFIED", has_reason(v, "layout_unclassified"), v))
        (tmp / "docs" / "analysis" / "散落.md").unlink()

        restored, _ = scan(tmp)
        results.append(("RESTORED_GREEN", not restored, restored))
        results.append(("ANALYSIS_SKELETON_OK", not has_reason(clean, "analysis_root_missing"), clean))

    with tempfile.TemporaryDirectory() as td2:
        broken, _ = scan(Path(td2))
    results.append(("ANALYSIS_SKELETON_MISSING", has_reason(broken, "analysis_root_missing"), broken))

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
            f"usage=check_analysis_docs.py [--selftest]",
            file=sys.stderr,
        )
        return 2

    selftest = run_selftest()
    violations, stats = scan(ROOT)
    stats["selftest"] = "ok" if selftest == 0 else "fail"
    for line in violations:
        print(line, file=sys.stderr)
    details = " ".join(f"{key}={value}" for key, value in stats.items())
    print(f"analysis docs: {details}")
    if selftest != 0 or violations:
        print("Analysis docs check FAILED", file=sys.stderr)
        return 1
    print("Analysis docs OK")
    return 0


if __name__ == "__main__":
    sys.exit(main())
