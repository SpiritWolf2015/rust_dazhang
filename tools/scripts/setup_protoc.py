#!/usr/bin/env python3
"""在 CI runner 临时目录安装固定版本 protoc 31.1（跨平台、纯标准库）。

用法：python tools/scripts/setup_protoc.py [--platform linux-x86_64|win64] [--asset-only]

按 os.name / platform.machine() 选择 protobuf 官方 v31.1 release 资产，
下载到 RUNNER_TEMP（或新建临时目录）、解压、先用解压出的 protoc 校验版本，
通过后才把解压出的 bin 目录追加到 GITHUB_PATH。protoc 是工具二进制，
只在 runner 临时目录落地，不入库、不随发行物分发（ADR 0001 / CODEBUDDY.md §6）。
四类显式失败（未知平台 / 下载失败 / 解压失败 / 版本不符）一律英文结构化
problem=... 错误 + 非零退出，不写 GITHUB_PATH、不回落系统 protoc。
--platform / --asset-only 仅供本机双平台资产名选择自证；CI 不传任何参数。
"""

from __future__ import annotations

import os
import platform
import subprocess
import sys
import tempfile
import urllib.error
import urllib.request
import zipfile
from pathlib import Path

# 版本与官方 release 资产名锁定 31.1，口径同 tools/scripts/dazhang.py / README /
# CONTRIBUTING / ADR 0005；本 change 不升级 protoc、变的是谁来装。
PROTOC_VERSION = "31.1"
RELEASE_BASE = "https://github.com/protocolbuffers/protobuf/releases/download/v31.1"
ASSET_BY_PLATFORM = {
    "linux-x86_64": "protoc-31.1-linux-x86_64.zip",
    "win64": "protoc-31.1-win64.zip",
}
EXPECTED_VERSION = "libprotoc 31.1"
# 下载与版本校验超时（秒）：CI 网络异常须显式失败，不能静默等待或降级。
DOWNLOAD_TIMEOUT = 60
VERSION_TIMEOUT = 30


class SetupError(Exception):
    """携带英文结构化 problem=... 文本的显式失败。"""


def emit(message: str) -> None:
    """打印一条英文结构化运行时输出；flush 防 CI 日志缓冲错序。"""
    print(message, flush=True)


def fail(problem: str, **fields: str) -> None:
    """构造英文结构化错误并终止当前流程；不含本机绝对路径。"""
    parts = [f"problem={problem}"]
    parts += [f"{key}={value}" for key, value in fields.items()]
    raise SetupError(" ".join(parts))


def platform_label(os_name: str, machine: str) -> str | None:
    """把 os.name / platform.machine() 映射为两个官方资产之一；映射外返回 None。"""
    arch = machine.lower()
    if os_name == "posix" and arch in ("x86_64", "amd64"):
        return "linux-x86_64"
    if os_name == "nt" and arch in ("amd64", "x86_64"):
        return "win64"
    return None


def protoc_exe_name(label: str) -> str:
    """按所选资产给出 zip 内 bin 目录下的可执行文件名。"""
    return "protoc.exe" if label == "win64" else "protoc"


def parse_args(argv: list[str]) -> tuple[str | None, bool]:
    """解析本机自证用的可选参数；CI 不传参，未知参数显式失败。"""
    override: str | None = None
    asset_only = False
    index = 0
    while index < len(argv):
        arg = argv[index]
        if arg == "--platform":
            index += 1
            if index >= len(argv):
                fail("bad_arguments", reason="missing_platform_value")
            override = argv[index]
            if override not in ASSET_BY_PLATFORM:
                fail("bad_arguments", reason="unknown_platform_value")
        elif arg == "--asset-only":
            asset_only = True
        else:
            fail("bad_arguments", reason="unknown_argument")
        index += 1
    return override, asset_only


def make_workspace() -> Path:
    """优先在 RUNNER_TEMP 下建独立临时目录；本机自证用系统临时目录。"""
    runner_temp = os.environ.get("RUNNER_TEMP")
    try:
        if runner_temp:
            base = Path(runner_temp)
            base.mkdir(parents=True, exist_ok=True)
            return Path(tempfile.mkdtemp(prefix="protoc-setup-", dir=base))
        return Path(tempfile.mkdtemp(prefix="protoc-setup-"))
    except OSError as error:
        fail("workspace_failed", reason=type(error).__name__)


def download_asset(asset: str, target: Path) -> None:
    """下载官方 release 资产；非 200 / 超时 / 传输异常 / 空响应一律显式失败。"""
    url = f"{RELEASE_BASE}/{asset}"
    try:
        request = urllib.request.Request(url, headers={"User-Agent": "rust-dazhang-ci"})
        with urllib.request.urlopen(request, timeout=DOWNLOAD_TIMEOUT) as response:
            if getattr(response, "status", None) != 200:
                fail("download_failed", asset=asset, reason="unexpected_status")
            data = response.read()
    except SetupError:
        raise
    except urllib.error.HTTPError as error:
        fail("download_failed", asset=asset, reason=f"http_status_{error.code}")
    except (urllib.error.URLError, TimeoutError, OSError) as error:
        fail("download_failed", asset=asset, reason=type(error).__name__)
    if not data:
        fail("download_failed", asset=asset, reason="empty_body")
    try:
        target.write_bytes(data)
    except OSError as error:
        fail("download_failed", asset=asset, reason=type(error).__name__)
    emit(f"event=downloaded asset={asset} bytes={len(data)}")


def extract_asset(archive: Path, install_dir: Path, exe_name: str) -> Path:
    """解压并确认 bin/<protoc 可执行> 存在；zip 损坏 / 缺件显式失败。"""
    try:
        with zipfile.ZipFile(archive) as zf:
            # 拒绝绝对路径与 .. 成员，避免 zip-slip 写出临时目录之外。
            for member in zf.namelist():
                if member.startswith(("/", "\\")) or ".." in Path(member).parts:
                    fail("extract_failed", reason="unsafe_member")
            zf.extractall(install_dir)
    except SetupError:
        raise
    except (zipfile.BadZipFile, OSError, RuntimeError, ValueError) as error:
        fail("extract_failed", reason=type(error).__name__)
    bin_dir = install_dir / "bin"
    exe = bin_dir / exe_name
    if not exe.is_file():
        fail("extract_failed", reason="missing_bin_protoc")
    # zipfile 不保留 POSIX 执行位，Linux 资产解压后须补回可执行权限。
    if os.name == "posix":
        try:
            exe.chmod(exe.stat().st_mode | 0o111)
        except OSError as error:
            fail("extract_failed", reason=type(error).__name__)
    emit("event=extracted bin_dir_present=true protoc_present=true")
    return bin_dir


def check_version(exe: Path) -> None:
    """注入 GITHUB_PATH 前执行解压出的 protoc --version，输出必须为 libprotoc 31.1。"""
    try:
        result = subprocess.run(
            [str(exe), "--version"],
            capture_output=True,
            text=True,
            encoding="utf-8",
            errors="replace",
            timeout=VERSION_TIMEOUT,
            check=False,
        )
    except (OSError, subprocess.SubprocessError) as error:
        fail("version_check_failed", reason=type(error).__name__)
    output = f"{result.stdout or ''} {result.stderr or ''}".strip().replace(" ", "_")
    if result.returncode != 0 or output != EXPECTED_VERSION.replace(" ", "_"):
        fail(
            "version_mismatch",
            expected=EXPECTED_VERSION.replace(" ", "_"),
            actual=output or "empty",
            exit_code=str(result.returncode),
        )
    emit(f"event=version_ok output={EXPECTED_VERSION.replace(' ', '_')}")


def inject_github_path(bin_dir: Path) -> None:
    """把 bin 目录追加到 GITHUB_PATH；本机无该文件时显式标注为本机自证。"""
    path_file = os.environ.get("GITHUB_PATH")
    if not path_file:
        emit("event=github_path_skipped reason=not_in_ci")
        return
    try:
        with open(path_file, "a", encoding="utf-8", newline="\n") as handle:
            handle.write(bin_dir.as_posix() + "\n")
    except OSError as error:
        fail("github_path_write_failed", reason=type(error).__name__)
    emit("event=github_path_appended scope=bin_dir")


def run(argv: list[str]) -> int:
    """编排：选资产 → 下载 → 解压 → 版本校验 → 注入 PATH → 结构化摘要。"""
    override, asset_only = parse_args(argv)
    label = override or platform_label(os.name, platform.machine())
    if label is None:
        fail("unsupported_platform", os_name=os.name, machine=platform.machine().lower())
    asset = ASSET_BY_PLATFORM[label]
    emit(
        f"event=platform_selected platform={label} asset={asset} "
        f"version={PROTOC_VERSION}"
    )
    if asset_only:
        emit("event=asset_only scope=selection_check downloads=0 github_path_writes=0")
        return 0
    workspace = make_workspace()
    archive = workspace / asset
    download_asset(asset, archive)
    bin_dir = extract_asset(archive, workspace / "install", protoc_exe_name(label))
    # 版本校验 MUST 在注入 PATH 之前；任何失败都不会走到下一行。
    check_version(bin_dir / protoc_exe_name(label))
    inject_github_path(bin_dir)
    emit(f"event=setup_ok asset={asset} version={PROTOC_VERSION}")
    return 0


def main() -> int:
    """显式失败以英文结构化错误文本 + 非零退出码结束，不静默降级。"""
    try:
        return run(sys.argv[1:])
    except SetupError as error:
        print(str(error), file=sys.stderr, flush=True)
        return 1


if __name__ == "__main__":
    sys.exit(main())
