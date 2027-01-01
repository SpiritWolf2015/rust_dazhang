#!/usr/bin/env python3
"""开发操作手册知识库门禁：校验 docs/development/ 结构与「同源」事实。

用户 2027-01-01 拍板「新建 docs/development/（L4）并配同源门禁」：本层承载
clone 后如何编译、如何配置本机 war3 目录、如何导出资源等规定性操作手册，
与 docs/analysis/ 的 L3' 推导层源码分析互不替代。

六类检查：
  LAYOUT      —— docs/development/ 唯一入口 00-索引.md + 无散落子目录 / 资产文件。
  FRONTMATTER —— 非索引文档带 status/owner/sources/updated，status 取约定值。
  INDEX       —— 非索引文档登记进 00-索引.md；docs/INDEX.md 覆盖全部 md。
  DEAD_LINK   —— 受检文档内相对链接目标可解析。
  HOMESOURCE  —— 文档提到的 config.toml 键 MUST 在 config.toml.example 中；
                 dazhang.py 子命令 MUST 在 dazhang.py 的 add_parser 声明中。
  NO_ASSET    —— 不出现 MPQ 派生资产 / 导出路径的数据引用。

判据防退化：--selftest 在临时目录构造合规迷你知识库与单一事实源，逐类注入
缺陷态并断言对应 reason 出现，恢复后断言再次全绿；正常态先跑自测再扫真实仓库。

用法：python tools/scripts/check_development_docs.py
      python tools/scripts/check_development_docs.py --selftest
退出码：0 通过 / 1 校验失败 / 2 参数错误。
输出为英文结构化 key=value；注释中文；只用 Python 标准库、跨平台。
"""

from __future__ import annotations

import re
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent

DEV_REL = "docs/development"
DOCS_INDEX_REL = "docs/INDEX.md"
CONFIG_EXAMPLE_REL = "config.toml.example"
CLI_REL = "tools/scripts/dazhang.py"
ENTRY_NAME = "00-索引.md"

FM_REQUIRED = ("status", "owner", "sources", "updated")
STATUS_VALUES = {"骨架", "在写", "已核", "废弃", "已移除"}

LINK_RE = re.compile(r"\[[^\]]*\]\(([^)]+)\)")
INLINE_CODE_RE = re.compile(r"`([^`]+)`")
EXTERNAL_PREFIXES = ("http://", "https://", "mailto:", "data:", "ftp://")
ANCHOR_RE = re.compile(
    r"(?<![\w./\\-])([A-Za-z0-9_][\w./\\-]*\.[A-Za-z0-9_-]+):(\d+(?:-\d+)?)"
)
# 配置键都以这些后缀结尾；普通小写下划线词（如 local_data）不进入校验，避免误报。
KEY_SUFFIXES = ("_dir", "_table", "_image", "_texture", "_source", "_file", "_path")
KEY_TOKEN_RE = re.compile(r"^[a-z][a-z0-9_]*$")
CONFIG_KEY_RE = re.compile(r"(?m)^\s*#?\s*([a-z_]+)\s*=")
CLI_PARSER_RE = re.compile(r"add_parser\(\s*\"([a-z][a-z-]*)\"", re.S)
CLI_USAGE_RE = re.compile(r"dazhang\.py[ \t]+([a-z][a-z-]*)")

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


def local_links(text: str):
    """产出 markdown 链接里的本地目标（去锚点、跳过外部协议）。"""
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


def source_facts(root: Path) -> tuple[set[str], set[str]]:
    """从单一事实源解析配置键集合与 CLI 子命令集合；缺失返回空集合。"""
    config = root / CONFIG_EXAMPLE_REL
    cli = root / CLI_REL
    keys = set(CONFIG_KEY_RE.findall(read(config))) if config.is_file() else set()
    cmds = set(CLI_PARSER_RE.findall(read(cli))) if cli.is_file() else set()
    return keys, cmds


def check_layout(root: Path, dev: Path, dev_md: list[Path]) -> list[str]:
    """LAYOUT：唯一入口、无散落子目录文档、无资产文件入库。"""
    violations: list[str] = []
    if not dev.is_dir():
        return [f"reason=development_root_missing path={DEV_REL} note=skeleton_not_ready"]
    if not (dev / ENTRY_NAME).is_file():
        violations.append(f"reason=development_entry_missing path={DEV_REL}/{ENTRY_NAME}")
    root_indexes = [p for p in dev.glob("*.md") if p.name.startswith("00-索引")]
    if len(root_indexes) > 1 or (root_indexes and root_indexes[0].name != ENTRY_NAME):
        violations.append(f"reason=development_entry_not_unique path={DEV_REL}")
    for child in dev.iterdir():
        if child.is_dir():
            violations.append(f"reason=layout_unclassified path={rel(root, child)} note=subdirectory")
    for path in dev.rglob("*"):
        if path.is_file() and path.suffix.lower() in BANNED_FILE_SUFFIXES:
            violations.append(f"reason=no_asset_file path={rel(root, path)}")
    for path in dev_md:
        if path.parent != dev:
            violations.append(f"reason=layout_unclassified path={rel(root, path)} note=nested_doc")
    return violations


def check_index_coverage(root: Path, index: Path, dev_md: list[Path]) -> list[str]:
    """INDEX：docs/INDEX.md 覆盖所有 docs/development/**/*.md（无孤儿）。"""
    if not index.is_file():
        return [f"reason=index_missing path={DOCS_INDEX_REL}"]
    text = read(index)
    violations: list[str] = []
    for path in dev_md:
        path_rel = rel(root, path)
        short = path_rel[len("docs/"):] if path_rel.startswith("docs/") else path_rel
        if path.name not in text and short not in text and path_rel not in text:
            violations.append(f"reason=index_orphan path={path_rel}")
    return violations


def check_frontmatter(root: Path, dev_md: list[Path]) -> list[str]:
    """FRONTMATTER：非索引文档四字段齐全且 status 取约定值。"""
    violations: list[str] = []
    for path in dev_md:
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


def check_dev_index(root: Path, dev: Path, dev_md: list[Path]) -> list[str]:
    """INDEX：每篇非索引文档登记进 00-索引.md（防知识库孤儿）。"""
    index = dev / ENTRY_NAME
    if not index.is_file():
        return []
    text = read(index)
    violations: list[str] = []
    for path in dev_md:
        if path.name == ENTRY_NAME:
            continue
        if path.name not in text:
            violations.append(f"reason=development_index_orphan path={rel(root, path)}")
    return violations


def check_dead_links(root: Path, scanned: list[Path]) -> list[str]:
    """DEAD_LINK：受检文档内相对链接目标存在。"""
    violations: list[str] = []
    for path in scanned:
        for target in local_links(read(path)):
            if not link_exists(root, path, target):
                violations.append(
                    f"reason=dead_link path={rel(root, path)} target={ascii_value(target)}"
                )
    return violations


def check_homesource(root: Path, dev_md: list[Path], keys: set[str], cmds: set[str]) -> list[str]:
    """HOMESOURCE：文档提到的配置键 / CLI 子命令 MUST 与单一事实源一致。

    键只校验带下划线且以配置键常见后缀结尾的反引号 token；命令校验
    `dazhang.py <cmd>` 形态。这样既能防「文档抄了不存在的键 / 子命令」，
    又不会把 local_data 之类的普通词误判为键。
    """
    violations: list[str] = []
    for path in dev_md:
        path_rel = rel(root, path)
        text = read(path)
        for match in INLINE_CODE_RE.finditer(text):
            token = match.group(1)
            if KEY_TOKEN_RE.match(token) and token.endswith(KEY_SUFFIXES) and token not in keys:
                violations.append(
                    f"reason=unknown_config_key path={path_rel} key={ascii_value(token)}"
                )
        for match in CLI_USAGE_RE.finditer(text):
            cmd = match.group(1)
            if cmd not in cmds:
                violations.append(
                    f"reason=unknown_subcommand path={path_rel} cmd={ascii_value(cmd)}"
                )
    return violations


def check_no_asset(root: Path, scanned: list[Path]) -> list[str]:
    """NO_ASSET：文档链接目标不得指向 MPQ 派生资产 / 导出目录。

    操作手册正文里的命令示例必然出现 `--mpq <war3.mpq>`、`local_data/tables`
    一类路径，属规定性说明而非数据引用；资产文件是否入库由 LAYOUT 的
    no_asset_file 与 verify_all.py::asset_scan() 兜底，故本判据只看链接目标。
    """
    violations: list[str] = []
    for path in scanned:
        path_rel = rel(root, path)
        text = read(path)
        for lineno, line in enumerate(text.splitlines(), 1):
            for match in LINK_RE.finditer(line):
                target = match.group(1).strip()
                if target.startswith(EXTERNAL_PREFIXES):
                    continue
                target = target.split("#", 1)[0].strip()
                low = target.replace("\\", "/").lower()
                if low.endswith("config.toml.example"):
                    continue  # 仓库内配置模板，属单一事实源而非本机数据引用
                if ASSET_SUFFIX_RE.search(target):
                    violations.append(
                        f"reason=no_asset_asset_path path={path_rel} line={lineno} "
                        f"ref={ascii_value(target)}"
                    )
                if set(low.split("/")) & EXPORT_DIR_MARKERS:
                    violations.append(
                        f"reason=no_asset_export_dir path={path_rel} line={lineno} "
                        f"ref={ascii_value(target)}"
                    )
                if any(marker in low for marker in DATA_PATH_MARKERS):
                    violations.append(
                        f"reason=no_asset_data_ref path={path_rel} line={lineno} "
                        f"ref={ascii_value(target)}"
                    )
    return violations


def scan(root: Path) -> tuple[list[str], dict]:
    """执行一次完整扫描，返回结构化违规清单与统计摘要。"""
    dev = root / "docs" / "development"
    index = root / DOCS_INDEX_REL
    dev_md = sorted(p for p in dev.rglob("*.md") if p.is_file()) if dev.is_dir() else []
    scanned = sorted(set(dev_md + ([index] if index.is_file() else [])))
    violations: list[str] = []
    violations.extend(check_layout(root, dev, dev_md))
    if not dev.is_dir():
        return violations, summary(violations, len(scanned), False, "ok")
    keys, cmds = source_facts(root)
    violations.extend(check_index_coverage(root, index, dev_md))
    violations.extend(check_frontmatter(root, dev_md))
    violations.extend(check_dev_index(root, dev, dev_md))
    violations.extend(check_dead_links(root, scanned))
    violations.extend(check_homesource(root, dev_md, keys, cmds))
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
        "---\nstatus: " + status + "\nowner: docs-owner\nsources: config.toml.example"
        "\nupdated: 2027-01-01\n---\n\n"
    )


def build_fixture(tmp: Path) -> dict[str, str]:
    """构造合规迷你知识库与单一事实源，返回 相对路径 -> 原文 以便逐案恢复。"""
    (tmp / "docs" / "development").mkdir(parents=True, exist_ok=True)
    (tmp / "tools" / "scripts").mkdir(parents=True, exist_ok=True)
    entries: dict[str, str] = {
        "config.toml.example": (
            "# example\nmap_dir = \"local_data/maps/x\"\nfonts_dir = \"local_data/fonts\"\n"
        ),
        "tools/scripts/dazhang.py": (
            "sub.add_parser(\"doctor\", help=\"x\")\n"
            "sub.add_parser(\"build\", help=\"x\")\n"
        ),
        "docs/INDEX.md": (
            "# Docs Index\n\n- [development/00-索引.md](development/00-索引.md)\n"
            "- [development/01-示例.md](development/01-示例.md)\n"
        ),
        "docs/development/00-索引.md": (
            "# Development Index\n\n- [01-示例.md](01-示例.md)\n"
        ),
        "docs/development/01-示例.md": (
            fixture_front_matter()
            + "# 示例操作手册\n\n## 步骤\n\n"
            "复制 `config.toml.example` 为 `config.toml` 后设置 `map_dir` 与 `fonts_dir`；"
            "先跑 `python tools/scripts/dazhang.py doctor`，缺项标 WARN。\n\n"
            "格式规范见 [EXPORT-YAML-SCHEMA.md](../references/EXPORT-YAML-SCHEMA.md)。\n"
        ),
    }
    (tmp / "docs" / "references").mkdir(parents=True, exist_ok=True)
    write_fixture(tmp / "docs/references/EXPORT-YAML-SCHEMA.md", "# Schema\n")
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

        doc = "docs/development/01-示例.md"
        v = patch(doc, "# 示例\n\n无元数据正文。\n")
        results.append(("FRONTMATTER_MISSING", has_reason(v, "frontmatter_missing"), v))
        restore(doc)

        v = patch(doc, fixture_front_matter(status="已核对") + "# 示例\n\n正文。\n")
        results.append(("FRONTMATTER_STATUS", has_reason(v, "frontmatter_status"), v))
        restore(doc)

        orphan = "docs/development/02-未登记.md"
        write_fixture(tmp / orphan, fixture_front_matter() + "# 孤儿\n\n正文。\n")
        v = scan(tmp)[0]
        results.append(("DEVELOPMENT_INDEX_ORPHAN", has_reason(v, "development_index_orphan"), v))
        (tmp / orphan).unlink()

        v = patch("docs/INDEX.md", entries["docs/INDEX.md"].replace(
            "- [development/01-示例.md](development/01-示例.md)\n", ""))
        results.append(("INDEX_ORPHAN", has_reason(v, "index_orphan"), v))
        restore("docs/INDEX.md")

        v = patch("docs/INDEX.md", entries["docs/INDEX.md"] + "\n[坏链接](development/MISSING.md)\n")
        results.append(("DEAD_LINK", has_reason(v, "dead_link"), v))
        restore("docs/INDEX.md")

        v = patch(doc, entries[doc] + "\n可选键 `ghost_dir` 由导出器生成。\n")
        results.append(("UNKNOWN_CONFIG_KEY", has_reason(v, "unknown_config_key"), v))
        v = patch(doc, entries[doc] + "\n另见 `python tools/scripts/dazhang.py frobnicate`。\n")
        results.append(("UNKNOWN_SUBCOMMAND", has_reason(v, "unknown_subcommand"), v))
        restore(doc)

        v = patch("docs/INDEX.md", entries["docs/INDEX.md"] + "\n[数据](development/units.mpq)\n")
        results.append(("NO_ASSET_ASSET_PATH", has_reason(v, "no_asset_asset_path"), v))
        restore("docs/INDEX.md")

        (tmp / "docs" / "development" / "sub").mkdir()
        write_fixture(tmp / "docs/development/sub/x.md", fixture_front_matter() + "# 子目录\n")
        v = scan(tmp)[0]
        results.append(("LAYOUT_SUBDIRECTORY", has_reason(v, "layout_unclassified"), v))
        (tmp / "docs/development/sub/x.md").unlink()
        (tmp / "docs" / "development" / "sub").rmdir()

        restored, _ = scan(tmp)
        results.append(("RESTORED_GREEN", not restored, restored))
        results.append(("DEVELOPMENT_SKELETON_OK", not has_reason(clean, "development_root_missing"), clean))

    with tempfile.TemporaryDirectory() as td2:
        broken, _ = scan(Path(td2))
    results.append(("DEVELOPMENT_SKELETON_MISSING", has_reason(broken, "development_root_missing"), broken))

    failed = 0
    for name, ok, detail in results:
        print(f"SELFTEST {name:<30} {'OK' if ok else 'FAIL'}")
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
            f"usage=check_development_docs.py [--selftest]",
            file=sys.stderr,
        )
        return 2
    selftest = run_selftest()
    violations, stats = scan(ROOT)
    stats["selftest"] = "ok" if selftest == 0 else "fail"
    for line in violations:
        print(line, file=sys.stderr)
    details = " ".join(f"{key}={value}" for key, value in stats.items())
    print(f"development docs: {details}")
    if selftest != 0 or violations:
        print("Development docs check FAILED", file=sys.stderr)
        return 1
    print("Development docs OK")
    return 0


if __name__ == "__main__":
    sys.exit(main())
