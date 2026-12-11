#!/usr/bin/env python3
"""rust_dazhang 统一运维入口（跨平台，Python 3，零第三方依赖）。

用法：python tools/scripts/dazhang.py --help

形态上提供「一个 CLI 自描述全部运维动作」：clone 后先跑 `doctor` 看缺什么，
再按 build / test / check / export / smoke 逐档上手。本脚本只做命令编排与
前置条件校验，MUST NOT 重写 `tools/scripts/*.py` 已有的门禁 / 冒烟逻辑，也不读写
权威状态、不替 cargo 做构建决策；所有实际动作转发到现有脚本或 cargo。

约定：
- 源码注释与 docstring 中文，运行时输出一律英文（CODEBUDDY.md 第 3 节）。
- 外部命令一律列表形式的 subprocess 参数，SHALL NOT 经过 shell 解释。
- 只读自检（doctor / env-check）缺项标 WARN，退出码仍为 0。
- 依赖本机资产的动作支持 --dry-run，只打印命令、SHALL NOT 执行任何导出。
- build / test 默认低影响模式（限并行 rustc 数 + 降低进程优先级），--full-speed 才恢复全速。
- 退出码：0 成功、1 子命令失败、2 参数或前置条件不满足、127 命令未找到。
"""

from __future__ import annotations

import argparse
import os
import shutil
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent
TOOLS = ROOT / "tools" / "scripts"
VERSION = "dazhang dev CLI 1.0.0"

# protoc 版本由 CI 固定，双平台同版保证 prost-build 生成结果一致（ADR 0005）。
PROTOC_VERSION = "31.1"
# config.toml 只被可玩窗口消费；纯编译与统一门禁都不读它。
CONFIG_FILE = "config.toml"
# 低影响模式的并行编译单元上限：即使核心很多也不让 rustc 实例数超过该值，
# 内存峰值随并发数线性增长，单靠「留一半核心」在大核心数机器上仍会吃满内存。
MAX_LIGHT_JOBS = 4
# POSIX 下子进程提高的 nice 值（降低优先级）；Windows 用优先级类，不用 nice。
LIGHT_NICE = 10
# 统一门禁实际依赖的 tools/scripts/ 脚本，doctor 逐项报告，避免门禁跑挂了才发现缺文件。
GATE_SCRIPTS = (
    "verify_all.py",
    "check_encoding.py",
    "check_source_conventions.py",
    "check_code_budget.py",
    "check_commit_messages.py",
    "lan_smoke.py",
)


def emit(message: str) -> None:
    """打印一条英文运行时输出；统一 flush 防 CI 日志缓冲错序。"""
    print(message, flush=True)


def python_script(name: str) -> list[str]:
    """构造调用 tools/scripts/ 下某个脚本的命令（与 verify_all.py 同用 sys.executable）。"""
    return [sys.executable, str(TOOLS / name)]


def lower_priority() -> None:
    """POSIX 下在子进程启动前降低优先级；本脚本单线程，preexec_fn 使用安全。"""
    os.nice(LIGHT_NICE)


def low_impact_kwargs() -> dict:
    """构造跨平台降低进程优先级的 subprocess 参数，不改命令本身与产物配置。

    Windows 用 BELOW_NORMAL_PRIORITY_CLASS，cargo 派生的 rustc 会继承该
    优先级类；POSIX 用 preexec_fn 提高 nice 值。两者都只影响调度，不影响
    生成结果，故低影响模式与全速模式的产物一致。
    """
    if os.name == "nt":
        return {"creationflags": getattr(subprocess, "BELOW_NORMAL_PRIORITY_CLASS", 0)}
    return {"preexec_fn": lower_priority}


def light_jobs() -> int:
    """低影响模式的并行编译单元数：预留一半逻辑 CPU，且不超过 MAX_LIGHT_JOBS。"""
    cpu = os.cpu_count() or 1
    return max(1, min(cpu // 2, MAX_LIGHT_JOBS))


def run_command(argv: list[str], low_impact: bool = False) -> int:
    """以列表形式运行外部命令并返回退出码（SHALL NOT 经过 shell）。

    low_impact 只降低子进程调度优先级，不改 argv；并发数由调用方通过
    cargo 的 -j 控制，两者配合才同时压住 CPU 抢占与内存峰值。
    """
    emit("RUN: " + " ".join(argv))
    kwargs = low_impact_kwargs() if low_impact else {}
    try:
        return subprocess.run(argv, cwd=str(ROOT), **kwargs).returncode
    except FileNotFoundError:
        emit("ERROR: command not found: " + argv[0])
        return 127


def tool_path(name: str) -> str | None:
    """按 PATH 查找可执行文件；Windows 下 shutil.which 会按 PATHEXT 命中 .CMD。"""
    return shutil.which(name)


def require_tool(name: str) -> int:
    """前置条件：工具缺失时给英文提示与 HINT，返回 0 或 2。"""
    if tool_path(name) is not None:
        return 0
    emit(f"ERROR: {name} not found on PATH")
    emit(
        f"HINT: install {name} and retry; "
        "run `python tools/scripts/dazhang.py doctor` for details"
    )
    return 2


def openspec_available() -> bool:
    """判断 openspec CLI 是否可用；Windows 的 npm 产物是 openspec.cmd。"""
    return tool_path("openspec") is not None or tool_path("openspec.cmd") is not None


def protoc_version() -> str | None:
    """读取 protoc 版本串；不可用时返回 None。显式 encoding，不依赖宿主 locale。"""
    if tool_path("protoc") is None:
        return None
    try:
        result = subprocess.run(
            ["protoc", "--version"],
            capture_output=True,
            text=True,
            encoding="utf-8",
            errors="replace",
            timeout=20,
        )
    except (OSError, subprocess.SubprocessError):
        return None
    return (result.stdout or result.stderr or "").strip() or None


# ---------------------------------------------------------------------------
# 只读诊断
# ---------------------------------------------------------------------------

def report_environment() -> int:
    """env-check：只读报告工具链与本机数据状态，缺项标 WARN 但退出码为 0。"""
    emit(f"python: OK ({sys.version.split()[0]})")
    for name in ("cargo", "rustc", "protoc", "openspec"):
        path = tool_path(name) or tool_path(name + ".cmd")
        emit(f"{name}: " + (f"OK ({path})" if path else "WARN not found on PATH"))
    version = protoc_version()
    if version:
        emit(f"protoc version: {version} (expected {PROTOC_VERSION})")
    config = ROOT / CONFIG_FILE
    emit(
        "config.toml: "
        + ("OK" if config.is_file() else "WARN missing (only needed for playable window)")
    )
    for rel in ("local_data/tables", "local_data/maps"):
        emit(
            f"{rel}: "
            + ("OK" if (ROOT / rel).is_dir() else "WARN missing (local export data)")
        )
    return 0


def doctor() -> int:
    """doctor：环境 + 门禁脚本 + Cargo.lock 的只读自检，退出码为 0。"""
    report_environment()
    for name in GATE_SCRIPTS:
        emit(f"tools/scripts/{name}: " + ("OK" if (TOOLS / name).is_file() else "WARN missing"))
    emit("Cargo.lock: " + ("OK" if (ROOT / "Cargo.lock").is_file() else "WARN missing"))
    return 0


# ---------------------------------------------------------------------------
# 构建与测试（转发到 cargo）
# ---------------------------------------------------------------------------

def cargo_base(package: str | None) -> list[str]:
    """构造 cargo 的基础参数；指定包时只作用于该包，否则作用于整个 workspace。"""
    return ["cargo", "-p", package] if package else ["cargo", "--workspace"]


def run_cargo(argv: list[str], args, trailing: list[str] | None = None) -> int:
    """给 cargo 命令附加低影响参数并执行；build / test 共用同一套口径。

    低影响 = 用 -j 限制并行 rustc 实例数（压住内存峰值）+ 降低进程优先级
    （压住 CPU 抢占）；两者都不改编译配置，产物与全速模式一致。
    trailing 是 `--` 之后传给测试二进制的参数，MUST 排在 -j 之后，
    否则 cargo 会把 -j 当成测试二进制的参数。
    """
    if args.jobs is not None and args.jobs <= 0:
        emit("ERROR: --jobs must be a positive integer")
        return 2
    low_impact = args.speed == "light"
    jobs = args.jobs
    if low_impact and jobs is None:
        jobs = light_jobs()
    if jobs is not None:
        argv += ["-j", str(jobs)]
    if trailing:
        argv += trailing
    if low_impact:
        emit(
            f"light mode: jobs={jobs} cpu={os.cpu_count() or 1} "
            "priority=below_normal; use --full-speed for default cargo behavior"
        )
    else:
        emit("full-speed mode: jobs=cargo_default priority=normal")
    return run_command(argv, low_impact=low_impact)


def cmd_build(args) -> int:
    """build：默认低影响模式，--full-speed 才恢复 cargo 默认的全速并发。"""
    if require_tool("cargo"):
        return 2
    argv = ["cargo", "build"] + cargo_base(args.package)[1:]
    if args.release:
        argv.append("--release")
    return run_cargo(argv, args)


def cmd_test(args) -> int:
    """test：默认低影响模式；--nocapture 放在 `--` 之后传给测试二进制。"""
    if require_tool("cargo"):
        return 2
    argv = ["cargo", "test"] + cargo_base(args.package)[1:]
    if args.test:
        argv += ["--test", args.test]
    trailing = ["--", "--nocapture"] if args.nocapture else None
    return run_cargo(argv, args, trailing=trailing)


def cmd_fmt(args) -> int:
    """fmt：cargo fmt --all，--check 走提交前的校验口径。"""
    if require_tool("cargo"):
        return 2
    argv = ["cargo", "fmt", "--all"]
    if args.check:
        argv += ["--", "--check"]
    return run_command(argv)


def cmd_check(args) -> int:
    """check：转发统一门禁；openspec CLI 缺失时先给明确提示，不让新人面对裸报错。"""
    if not openspec_available():
        emit("ERROR: openspec CLI not found; verify_all.py calls `openspec validate`")
        emit("HINT: npm install -g @fission-ai/openspec@1.3.1 (see .github/workflows/ci.yml)")
        return 2
    return run_command(python_script("verify_all.py"))


def cmd_fingerprint(args) -> int:
    """fingerprint：只读输出指定 active change 的四件套指纹。"""
    return run_command(python_script("verify_all.py") + ["--fingerprint", args.change])


# ---------------------------------------------------------------------------
# 本机导出与冒烟夹具
# ---------------------------------------------------------------------------

def export_commands(args) -> list[list[str]]:
    """按 defs → map 顺序构造 w3-export 命令；未提供来源的部分不构造。

    参数均为玩家本机 MPQ / 地图路径（ADR 0001），脚本不校验其合法性，
    也不把路径写进仓库；`--dry-run` 下只打印、SHALL NOT 启动 cargo。
    """
    commands: list[list[str]] = []
    prefix = ["cargo", "run", "-p", "w3-export", "--"]
    if args.defs_mpq:
        argv = list(prefix)
        for mpq in args.defs_mpq:
            argv += ["--mpq", mpq]
        argv += ["--defs-dir", args.defs_dir]
        commands.append(argv)
    if args.map:
        map_dir = args.map_dir or "local_data/maps/" + Path(args.map).stem
        commands.append(prefix + ["--map", args.map, "--map-dir", map_dir])
    return commands


def cmd_export(args) -> int:
    """export：转发生成本机 YAML 导出数据；--dry-run 只列命令。"""
    commands = export_commands(args)
    if not commands:
        emit("ERROR: nothing to export; pass --defs-mpq and/or --map")
        return 2
    if args.dry_run:
        emit(f"DRY-RUN export: {len(commands)} command(s) would run:")
        for argv in commands:
            emit("  would run " + " ".join(argv))
        return 0
    if require_tool("cargo"):
        return 2
    for argv in commands:
        code = run_command(argv)
        if code:
            return code
    return 0


def cmd_smoke(args) -> int:
    """smoke：转发 lan_smoke.py，`--` 之后的参数原样透传给夹具。

    argparse.REMAINDER 会保留分隔用的 `--` 本身，而 lan_smoke.py 不认识它，
    故转发前 MUST 剥掉首个 `--`；其余参数保持列表形式，不拼字符串。
    """
    extra = list(args.extra)
    if extra and extra[0] == "--":
        extra.pop(0)
    return run_command(python_script("lan_smoke.py") + extra)


# ---------------------------------------------------------------------------
# 子命令入口
# ---------------------------------------------------------------------------

def cmd_env_check(args) -> int:
    return report_environment()


def cmd_doctor(args) -> int:
    return doctor()


def cmd_version(args) -> int:
    emit(VERSION)
    return 0


def add_speed_arguments(parser: argparse.ArgumentParser) -> None:
    """为 build / test 挂载同一套低影响参数，保证两个命令口径一致。"""
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument(
        "--light", dest="speed", action="store_const", const="light", default="light",
        help="low-impact mode (default): limited jobs and lower priority",
    )
    mode.add_argument(
        "--full-speed", dest="speed", action="store_const", const="full",
        help="restore cargo default parallelism and normal priority",
    )
    parser.add_argument(
        "--jobs", type=int, default=None,
        help="override parallel rustc count (default: half of logical CPUs, max 4)",
    )


def build_parser() -> argparse.ArgumentParser:
    """构造完整子命令集；--help 即 clone 后的上手清单。"""
    parser = argparse.ArgumentParser(
        prog="dazhang.py",
        description="rust_dazhang unified dev/ops entry (cross-platform Python).",
        epilog=(
            "quick start: doctor -> build -> test -> check; "
            "build and test default to low-impact, --full-speed restores full speed; "
            "export and smoke need local export data (ADR 0001)."
        ),
    )
    sub = parser.add_subparsers(dest="command")

    p_doctor = sub.add_parser("doctor", help="self-check toolchain, gates, local data")
    p_doctor.set_defaults(func=cmd_doctor)

    p_env = sub.add_parser("env-check", help="report toolchain and local data state")
    p_env.set_defaults(func=cmd_env_check)

    p_build = sub.add_parser(
        "build", help="cargo build (default: low-impact; --full-speed restores full speed)"
    )
    p_build.add_argument("-p", "--package", default=None, help="restrict to one crate")
    p_build.add_argument("--release", action="store_true", help="release profile")
    add_speed_arguments(p_build)
    p_build.set_defaults(func=cmd_build)

    p_test = sub.add_parser(
        "test", help="cargo test (default: low-impact; --full-speed restores full speed)"
    )
    p_test.add_argument("-p", "--package", default=None, help="restrict to one crate")
    p_test.add_argument("--test", default=None, help="one integration test target")
    p_test.add_argument("--nocapture", action="store_true", help="pass --nocapture")
    add_speed_arguments(p_test)
    p_test.set_defaults(func=cmd_test)

    p_fmt = sub.add_parser("fmt", help="cargo fmt --all (optionally --check)")
    p_fmt.add_argument("--check", action="store_true", help="check only, reformat nothing")
    p_fmt.set_defaults(func=cmd_fmt)

    p_check = sub.add_parser("check", help="run tools/scripts/verify_all.py gates")
    p_check.set_defaults(func=cmd_check)

    p_fp = sub.add_parser("fingerprint", help="print spec artifact fingerprint of a change")
    p_fp.add_argument("change", help="active OpenSpec change name")
    p_fp.set_defaults(func=cmd_fingerprint)

    p_export = sub.add_parser("export", help="generate local YAML export via w3-export")
    p_export.add_argument("--defs-mpq", action="append", default=[], help="repeatable MPQ path")
    p_export.add_argument("--defs-dir", default="local_data/tables", help="tables output dir")
    p_export.add_argument("--map", default=None, help="local .w3x map path")
    p_export.add_argument("--map-dir", default="", help="map output dir (default: by map stem)")
    p_export.add_argument("--dry-run", action="store_true", help="list commands, run nothing")
    p_export.set_defaults(func=cmd_export)

    p_smoke = sub.add_parser("smoke", help="run tools/scripts/lan_smoke.py (pass-through args)")
    p_smoke.add_argument("extra", nargs=argparse.REMAINDER, help="args after -- go to lan_smoke.py")
    p_smoke.set_defaults(func=cmd_smoke)

    p_version = sub.add_parser("version", help="print CLI version")
    p_version.set_defaults(func=cmd_version)

    sub.add_parser("help", help="print full subcommand help").set_defaults(func=None)
    return parser


def main(argv: list[str] | None = None) -> int:
    parser = build_parser()
    args = parser.parse_args(argv)
    if args.command is None or args.command == "help":
        parser.print_help()
        return 0
    return args.func(args)


if __name__ == "__main__":
    sys.exit(main())
