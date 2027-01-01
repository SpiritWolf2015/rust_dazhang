#!/usr/bin/env python3
"""本机 Melee 联机冒烟启动器（CLI 开发夹具入口，供人工验收复跑 / 证据采集）。

用法（在仓库根目录）：
    python tools/scripts/lan_smoke.py
    python tools/scripts/lan_smoke.py --windows 1                 # 真人对 AI
    python tools/scripts/lan_smoke.py --windows 2 --labels 2,1   # 双真人反序标签
    python tools/scripts/lan_smoke.py --windows 2 --labels 1,1   # 双真人相同标签
    python tools/scripts/lan_smoke.py --windows 0 --computer-difficulty insane --computer-race random  # 裁判观战 + 双 AI
    python tools/scripts/lan_smoke.py --port 9000 --map-dir <dir> --defs-dir <dir>
    python tools/scripts/lan_smoke.py --startup-deadline 1800     # 慢机器放宽启动期限

只有一台机器时用回环地址同时拉起显式 Melee Relay 与可玩窗口；`--windows`
是**真人数**：0 为裁判观战 + 2 个 AI 电脑（`human_players=0`、只起一个
观战窗口），1 为 `1=真人, 2=AI`，2 为 `1=真人, 2=真人`：
    cargo run -p w3-relay -- 127.0.0.1:<port> <windows> --melee --startup-deadline 900
    cargo run -p w3-client --example lan_melee -- 127.0.0.1:0 127.0.0.1:<port> <label> <map-dir> <defs-dir>

观战形态下 `<label>` 固定为 `0`（`W3_REFEREE=1` 由 `--windows 0` 隐含，
`--referee` 只是同一开关的显式声明）；`--computer-difficulty` /
`--computer-race` / `--ai-difficulty` 经子进程 `env` 覆盖折进冻结输入，
只注入观战客户端、不污染 Relay 子进程，各端同源。`--ai-difficulty` 缺省
跟随 `--computer-difficulty`，使两个电脑席与装配期难度注入取同一档。
`--windows 1|2` 下这些参数一律显式报错，既有形态逐字节不变。

`<label>` 只是兼容 CLI 标签，席位由配置 Relay 的合法 Welcome 按登记顺序授予；
`--labels` 可给反序或相同标签，验证身份与标签解耦（design D1 / Q2）。启动
顺序为 Hello → Welcome 绑定本席 → Ready 确认同一冻结开局 → 仅席 1 上行完整
帧 0 → Relay 唯一封存并广播（design D3 / D4），不再走普通 Relay 的
「登记齐即起帧」或空输入补齐语义。

p26 起 Hello → Welcome 在资产装配之前完成，但装配仍落在 Relay 的启动
期限内，故默认 `--startup-deadline 900`（≈ 30 s）；90 tick ≈ 3 s 在真实
导出数据下必然超时。帧 0 静态摆放改由冻结登记段在创建时派生，实测帧 0
批 494 B / 单包预算 1175 B，旧「3914 B 超限」结论已作废。脚本就绪判据是
Relay 的 `melee frame zero sealed`，不是 `welcome bound seat`；观战形态的单
窗口阶段改用 `ai difficulty injection`（依据见 `REFEREE_READY_TOKEN` 注释），
最终就绪仍由 Relay 帧 0 封存判定。

**如实标注的边界**：本脚本走 `lan_melee` CLI 开发夹具（`session_id=0`），
绕过房间 TCP 会话 / UDP 发现层 / 导出身份摘要校验 / 倒计时与
`LoadComplete` 握手，也不注入房间选族 / 颜色 / 队伍 / handicap（日志为
`races=[Human, Human] handicaps=[100, 100] teams=[0, 0]`）。验收这些功能
或跨机 LAN 必须用 `war3_lan` 菜单入口。本机 wgpu surface `acquire frame:
Outdated` 属已知环境波动。脚本只做进程编排与日志聚合以采集证据，MUST NOT
据此宣称同机双窗口 / 真人对 AI 验收通过；跨机 LAN、完整一局、视觉对齐与
跨平台确定性仍属「未执行 / 待人工」（§14 第 5 条 / P5）。观战 + 双 AI
形态同样 MUST NOT 据此宣称真窗口人工验收通过；难度 / 随机种族由环境变量
折进冻结输入，各端同源。

`<map-dir>` / `<defs-dir>` 默认从 gitignored 的 `config.toml` 读取 `map_dir` /
`slk_dir` 两个键（与 `crates/w3-client/src/real_map.rs::load_paths` 同口径的极简解析），
导出数据留玩家本机、绝不入库（ADR 0001）。脚本只负责进程编排与日志聚合，
不驱动模拟、不读墙钟决定帧序、不写任何仓库文件；运行输出一律英文。
"""

import argparse
import os
import subprocess
import sys
import threading
import time
from pathlib import Path

# 日志中值得单独提示的关键字（英文 key=value 日志，CODEBUDDY.md §3）。
WATCH_TOKENS = (
    "listening:",
    "lan match assembled",
    "welcome bound seat",
    "melee frame zero sealed",
    "opening binding audit passed",
    "room session bound",
    "reason=export_identity_mismatch",
    "room preflight failed",
    "room countdown aborted",
    "melee session failed",
    "welcome timeout",
    "opening batch exceeds udp budget",
    "registration rejected",
    "frame input timeout",
    "network poll failed",
    "reason=window_run_failed",
    "reason=opening_uplink_failed",
)
# Relay 封存帧 0 才算开局就绪；`welcome bound seat` 只确认单进程握手完成。
SEALED_TOKEN = "melee frame zero sealed"
# 首次 cargo 编译可能很慢；等待就绪日志的上限（脚本层节流，不进模拟状态）。
READY_TIMEOUT_SECONDS = 600
# Relay 启动期限（认证时钟 tick，33 ms/tick）；真实导出数据装配需约 30 s。
DEFAULT_STARTUP_DEADLINE = 900
# `lan_melee` 把 CLI 标签解析成 u8，越界会在窗口内显式失败。
MAX_LABEL = 255
# 观战客户端的 `<player-id>`：`W3_REFEREE=1` 下不绑定本席，固定传 0。
REFEREE_PLAYER_ID = 0
# 观战窗口阶段的就绪 token：`welcome bound seat` 位于
# `crates/w3-client/src/melee/lan_launch.rs::bind_welcome`，其席位语义受
# `is_human(seat)` / 观战席守卫约束，观战形态下不作「本席绑定」证据；同文件
# `run_match` 在装配前无条件打印 `ai difficulty injection`（当前 :353），
# 且证明难度已折进冻结定义，是稳定可观测的阶段就绪判据。最终就绪仍是
# Relay 的 `SEALED_TOKEN`，不因观战形态放宽。
REFEREE_READY_TOKEN = "ai difficulty injection"
# 裁判观战客户端专用的环境变量键；只经子进程 `env` 覆盖注入，不写 os.environ。
REFEREE_ENV = "W3_REFEREE"
COMPUTER_DIFFICULTY_ENV = "W3_COMPUTER_DIFFICULTY"
COMPUTER_RACE_ENV = "W3_COMPUTER_RACE"
AI_DIFFICULTY_ENV = "W3_AI_DIFFICULTY"
# 与 `lan_melee` 的三档 / 四族加随机取值同源；非法值由 argparse 显式拒绝。
DIFFICULTY_CHOICES = ("newbie", "normal", "insane")
RACE_CHOICES = ("random", "human", "orc", "undead", "nightelf")


def read_config_keys() -> dict[str, str]:
    """按 `key = "value"` 极简解析 config.toml，忽略注释 / 分段 / 未知键。"""
    path = Path("config.toml")
    if not path.is_file():
        return {}
    values: dict[str, str] = {}
    for raw in path.read_text(encoding="utf-8").splitlines():
        line = raw.strip()
        if not line or line.startswith("#") or "=" not in line:
            continue
        key, _, value = line.partition("=")
        key = key.strip()
        value = value.strip().strip('"')
        if key and value:
            values[key] = value
    return values


def usable(map_dir: str, defs_dir: str) -> bool:
    """检查目录是否含本项目 w3-export 产出的 YAML 必需文件（非上游 JSON）。"""
    m = Path(map_dir)
    d = Path(defs_dir)
    return (
        (m / "terrain-heightfield.yaml").is_file()
        and (m / "units.yaml").is_file()
        and (d / "Units" / "UnitData.yaml").is_file()
        and (d / "Misc" / "UnitRoles.yaml").is_file()
    )


def probe_local_data() -> tuple[str, str]:
    """回退探测 `local_data` 下可用的导出地图与 16 张 SLK 表。"""
    maps = sorted(Path("local_data/maps").glob("*/terrain-heightfield.yaml"))
    # 优先已端到端验证过的 echoisles（spawns=97 / definitions=1998）。
    preferred = Path("local_data/maps/echoisles/terrain-heightfield.yaml")
    chosen = preferred if preferred.is_file() else (maps[0] if maps else None)
    map_dir = str(chosen.parent) if chosen else ""
    return map_dir, "local_data/tables"


def parse_labels(text: str, windows: int) -> list[int]:
    """解析逗号分隔的非权威 CLI 标签；数量须与真人数一致、值须落在 u8。"""
    parts = [part.strip() for part in text.split(",")]
    if len(parts) != windows:
        raise ValueError(f"label count mismatch: labels={len(parts)} windows={windows}")
    labels: list[int] = []
    for part in parts:
        try:
            label = int(part)
        except ValueError:
            raise ValueError(f"invalid label: value={part} expected=integer") from None
        if not 0 <= label <= MAX_LABEL:
            raise ValueError(f"label out of range: value={label} max={MAX_LABEL}")
        labels.append(label)
    return labels


def build_commands(
    host: str,
    port: int,
    map_dir: str,
    defs_dir: str,
    windows: int = 2,
    labels: list[int] | None = None,
    startup_deadline: int = DEFAULT_STARTUP_DEADLINE,
) -> list[list[str]]:
    """按 relay → 各窗口顺序构造显式 Melee 命令。

    `windows` 即 Relay 的真人数（0 裁判观战 + 双 AI、1 真人对 AI、2 双真人）；
    `labels` 只作非权威 CLI 标签，允许反序或相同，席位由 Welcome 授予、不由
    标签决定；观战形态不用标签，`<player-id>` 固定 0 且只起一个窗口。
    `startup_deadline` 是 Relay 启动会话的失败上界，不驱动 30 Hz 模拟。
    """
    if windows not in (0, 1, 2):
        raise ValueError(f"invalid human count: value={windows} expected=0|1|2")
    if startup_deadline <= 0:
        raise ValueError(
            f"invalid startup deadline: value={startup_deadline} expected=positive_int"
        )
    if windows == 0:
        if labels:
            raise ValueError(f"labels not allowed in referee mode: labels={labels}")
        cli_labels = [REFEREE_PLAYER_ID]
    else:
        cli_labels = labels if labels is not None else list(range(1, windows + 1))
    expected_clients = 1 if windows == 0 else windows
    if len(cli_labels) != expected_clients:
        raise ValueError(
            f"label count mismatch: labels={len(cli_labels)} windows={windows}"
        )
    relay_addr = f"{host}:{port}"
    bind = f"{host}:0"
    common = [
        "cargo",
        "run",
        "-p",
        "w3-client",
        "--example",
        "lan_melee",
        "--",
        bind,
        relay_addr,
    ]
    commands = [
        [
            "cargo", "run", "-p", "w3-relay", "--",
            relay_addr, str(windows), "--melee",
            "--startup-deadline", str(startup_deadline),
        ]
    ]
    for label in cli_labels:
        commands.append([*common, str(label), map_dir, defs_dir])
    return commands


def validate_mode(
    windows: int,
    referee: bool = False,
    computer_difficulty: str | None = None,
    computer_race: str | None = None,
    ai_difficulty: str | None = None,
) -> None:
    """校验形态与观战参数的配对；`windows 1|2` 出现观战参数即显式报错。

    只为避免误用：既有两个真人形态的命令布局与子进程环境一律不改。
    """
    if windows not in (0, 1, 2):
        raise ValueError(f"invalid human count: value={windows} expected=0|1|2")
    flags = [
        f"{name}={value}"
        for name, value in (
            ("referee", referee),
            ("computer_difficulty", computer_difficulty),
            ("computer_race", computer_race),
            ("ai_difficulty", ai_difficulty),
        )
        if value
    ]
    if windows != 0 and flags:
        raise ValueError(
            "referee flags require windows=0: " + " ".join(flags) + f" windows={windows}"
        )


def referee_env(
    windows: int,
    computer_difficulty: str | None = None,
    computer_race: str | None = None,
    ai_difficulty: str | None = None,
) -> dict[str, str]:
    """构造观战客户端子进程的环境变量覆盖（不含 Relay）。

    `--windows 0` 隐含 `W3_REFEREE=1`（`--referee` 是同一开关的显式声明），
    `W3_AI_DIFFICULTY` 缺省跟随 `--computer-difficulty`，兼顾两个电脑席与
    `inject_real_melee_with_difficulty` 的冻结定义注入同源；未提供难度 / 种族
    时保持客户端既有默认，不静默注入猜测值。
    """
    if windows != 0:
        return {}
    env = {REFEREE_ENV: "1"}
    if computer_difficulty:
        env[COMPUTER_DIFFICULTY_ENV] = computer_difficulty
        env[AI_DIFFICULTY_ENV] = ai_difficulty or computer_difficulty
    elif ai_difficulty:
        env[AI_DIFFICULTY_ENV] = ai_difficulty
    if computer_race:
        env[COMPUTER_RACE_ENV] = computer_race
    return env


def merged_environment(overrides: dict[str, str]) -> dict[str, str]:
    """以当前进程环境为底本叠加覆盖，只作为子进程 `env`，不写全局环境。"""
    merged = dict(os.environ)
    if os.name == "nt":
        # Windows 环境块键名大小写不敏感：先删掉仅大小写不同的旧键再叠加。
        upper = {key.upper() for key in overrides}
        for key in [key for key in merged if key.upper() in upper]:
            del merged[key]
    merged.update(overrides)
    return merged


def stage_environments(
    stages: list[tuple[str, str]], client_env: dict[str, str]
) -> list[dict[str, str] | None]:
    """按阶段分配环境覆盖：Relay 不注入，客户端窗口才注入。"""
    return [None if prefix == "relay" else client_env for prefix, _ in stages]


def spawn(command: list[str], env: dict[str, str] | None = None) -> subprocess.Popen:
    """启动子进程并合并 stdout/stderr；显式 UTF-8 解码，不依赖宿主 locale。"""
    kwargs = {
        "stdout": subprocess.PIPE,
        "stderr": subprocess.STDOUT,
        "text": True,
        "encoding": "utf-8",
        "errors": "replace",
        "bufsize": 1,
    }
    if env:
        kwargs["env"] = merged_environment(env)
    if os.name == "nt":
        # Windows：让 Ctrl+C 不直接把 SIGINT 传给子进程组，由脚本统一清理。
        kwargs["creationflags"] = subprocess.CREATE_NEW_PROCESS_GROUP
    return subprocess.Popen(command, **kwargs)


def pump(
    proc: subprocess.Popen,
    prefix: str,
    ready: threading.Event,
    ready_token: str,
    sealed: threading.Event | None = None,
) -> None:
    """逐行转发日志；命中就绪 / 帧 0 封存 / 告警关键字时给出提示。"""
    stream = proc.stdout
    if stream is None:
        return
    for line in stream:
        text = line.rstrip("\r\n")
        if not text:
            continue
        print(f"[{prefix}] {text}", flush=True)
        if ready_token in text:
            ready.set()
        if sealed is not None and SEALED_TOKEN in text:
            sealed.set()
        for token in WATCH_TOKENS:
            if token in text:
                print(f"[NOTE] {prefix}: {token}", flush=True)
                break


def start_stage(
    command: list[str],
    prefix: str,
    ready_token: str,
    processes: list[subprocess.Popen],
    sealed: threading.Event | None = None,
    env: dict[str, str] | None = None,
) -> bool:
    """启动一个阶段并等待其就绪日志；子进程提前退出或超时均以英文报错。"""
    print(f"[launch] {prefix}: {' '.join(command)} ...", flush=True)
    try:
        proc = spawn(command, env)
    except OSError as error:
        print(f"[error] failed to start {prefix}: {error}", flush=True)
        return False
    processes.append(proc)
    ready = threading.Event()
    threading.Thread(
        target=pump, args=(proc, prefix, ready, ready_token, sealed), daemon=True
    ).start()
    deadline = time.monotonic() + READY_TIMEOUT_SECONDS
    while not ready.is_set():
        code = proc.poll()
        if code is not None:
            print(
                f"[error] {prefix} exited before readiness: code={code} token={ready_token}",
                flush=True,
            )
            return False
        if time.monotonic() >= deadline:
            print(f"[error] {prefix} readiness timeout: token={ready_token}", flush=True)
            return False
        ready.wait(0.5)
    return True


def wait_for_sealed(
    sealed: threading.Event,
    processes: list[subprocess.Popen],
    stages: list[tuple[str, str]],
) -> bool:
    """等 Relay 封存帧 0；任一进程提前退出或超时均以英文报错。"""
    deadline = time.monotonic() + READY_TIMEOUT_SECONDS
    while not sealed.is_set():
        for proc, (prefix, _) in zip(processes, stages):
            code = proc.poll()
            if code is not None:
                print(
                    f"[error] {prefix} exited before frame zero seal: code={code}",
                    flush=True,
                )
                return False
        if time.monotonic() >= deadline:
            print(
                f"[error] frame zero seal timeout: token={SEALED_TOKEN}",
                flush=True,
            )
            return False
        sealed.wait(0.5)
    return True


def terminate_all(processes: list[subprocess.Popen]) -> None:
    """退出时终止全部子进程；Windows 下额外兜底清理 cargo 派生的进程树。"""
    for proc in processes:
        if proc.poll() is not None:
            continue
        if os.name == "nt":
            subprocess.run(
                ["taskkill", "/F", "/T", "/PID", str(proc.pid)],
                stdout=subprocess.DEVNULL,
                stderr=subprocess.DEVNULL,
                check=False,
            )
        else:
            proc.terminate()
    for proc in processes:
        try:
            proc.wait(timeout=5)
        except subprocess.TimeoutExpired:
            proc.kill()


def main() -> int:
    parser = argparse.ArgumentParser(description="local Melee LAN smoke launcher")
    parser.add_argument("--host", default="127.0.0.1", help="loopback host")
    parser.add_argument("--port", type=int, default=9000, help="relay UDP port")
    parser.add_argument("--map-dir", default="", help="override config.toml map_dir")
    parser.add_argument("--defs-dir", default="", help="override config.toml slk_dir")
    parser.add_argument(
        "--windows",
        type=int,
        choices=(0, 1, 2),
        default=2,
        help="0 = referee spectator + two AI computers, 1 = human vs AI, "
             "2 = two humans (Melee human count)",
    )
    parser.add_argument(
        "--referee",
        action="store_true",
        help="explicit referee flag (W3_REFEREE=1); --windows 0 already implies it",
    )
    parser.add_argument(
        "--computer-difficulty",
        choices=DIFFICULTY_CHOICES,
        default=None,
        help="both computer slots difficulty (W3_COMPUTER_DIFFICULTY); "
             "requires --windows 0",
    )
    parser.add_argument(
        "--computer-race",
        choices=RACE_CHOICES,
        default=None,
        help="computer slot race (W3_COMPUTER_RACE); requires --windows 0",
    )
    parser.add_argument(
        "--ai-difficulty",
        choices=DIFFICULTY_CHOICES,
        default=None,
        help="frozen-definition injection difficulty (W3_AI_DIFFICULTY); "
             "defaults to --computer-difficulty",
    )
    parser.add_argument(
        "--labels",
        default="",
        help="comma-separated non-authoritative CLI labels, e.g. 2,1 or 1,1",
    )
    parser.add_argument(
        "--startup-deadline",
        type=int,
        default=DEFAULT_STARTUP_DEADLINE,
        help="relay startup deadline in ticks (33 ms/tick), default 900",
    )
    args = parser.parse_args()

    try:
        validate_mode(
            args.windows,
            args.referee,
            args.computer_difficulty,
            args.computer_race,
            args.ai_difficulty,
        )
    except ValueError as error:
        print(f"[error] invalid mode: {error}", flush=True)
        return 2

    try:
        labels = parse_labels(args.labels, args.windows) if args.labels else None
    except ValueError as error:
        print(f"[error] invalid labels: {error}", flush=True)
        return 2

    config = read_config_keys()
    map_dir = args.map_dir or config.get("map_dir", "")
    defs_dir = args.defs_dir or config.get("slk_dir", "")
    if not args.map_dir and not args.defs_dir and not usable(map_dir, defs_dir):
        fallback_map, fallback_defs = probe_local_data()
        if usable(fallback_map, fallback_defs):
            print(
                "[info] config.toml paths are upstream JSON export, falling back to local_data YAML",
                flush=True,
            )
            map_dir, defs_dir = fallback_map, fallback_defs
    if not usable(map_dir, defs_dir):
        print(
            "[error] map_dir / defs_dir missing YAML export: pass --map-dir / --defs-dir",
            flush=True,
        )
        return 1

    try:
        commands = build_commands(
            args.host,
            args.port,
            map_dir,
            defs_dir,
            args.windows,
            labels,
            args.startup_deadline,
        )
    except ValueError as error:
        print(f"[error] invalid command layout: {error}", flush=True)
        return 2

    # 观战形态只有 1 个客户端窗口，且阶段就绪 token 换为稳定可观测的无条件
    # 日志；Relay 阶段与 1|2 形态的 stages 布局逐字节不变。
    client_count = 1 if args.windows == 0 else args.windows
    client_token = REFEREE_READY_TOKEN if args.windows == 0 else "welcome bound seat"
    stages = [("relay", "listening:")] + [
        (f"p{index + 1}", client_token) for index in range(client_count)
    ]
    client_env = referee_env(
        args.windows, args.computer_difficulty, args.computer_race, args.ai_difficulty
    )
    stage_envs = stage_environments(stages, client_env)
    processes: list[subprocess.Popen] = []
    shown_labels = (
        str(REFEREE_PLAYER_ID)
        if args.windows == 0
        else ",".join(str(label) for label in (labels or range(1, args.windows + 1)))
    )
    info = (
        f"[info] local smoke: host={args.host} port={args.port} "
        f"windows={args.windows} human_players={args.windows} mode=melee "
        f"startup_deadline_ticks={args.startup_deadline} "
        f"labels={shown_labels} scope=non_authoritative_labels"
    )
    if args.windows == 0:
        info += (
            " shape=referee_dual_ai referee=1 "
            f"computer_difficulty={args.computer_difficulty or 'default'} "
            f"computer_race={args.computer_race or 'default'} "
            f"ai_difficulty={args.ai_difficulty or args.computer_difficulty or 'default'} "
            f'readiness_token="{REFEREE_READY_TOKEN}"'
        )
    print(info, flush=True)
    if args.windows == 0:
        print(
            "[info] known limit: CLI fixture session_id=0 bypasses room TCP "
            "session, UDP discovery, export identity check, countdown and "
            "LoadComplete handshake; observer plus dual AI shape MUST NOT "
            "claim real-window manual acceptance; difficulty and race are "
            "folded into frozen inputs by env vars with identical values on "
            "each end; evidence only, no acceptance claim",
            flush=True,
        )
    else:
        print(
            "[info] known limit: CLI fixture bypasses room session, discovery, "
            "export identity check, countdown and room slot settings; use war3_lan "
            "for those; evidence only, no acceptance claim",
            flush=True,
        )
    order = " -> ".join(prefix for prefix, _ in stages)
    print(f"[info] startup order {order}; press Ctrl+C to stop", flush=True)
    sealed = threading.Event()
    try:
        for command, (prefix, token), stage_env in zip(commands, stages, stage_envs):
            stage_sealed = sealed if prefix == "relay" else None
            if not start_stage(
                command, prefix, token, processes, stage_sealed, stage_env
            ):
                return 1
        if not wait_for_sealed(sealed, processes, stages):
            return 1
        if args.windows == 0:
            label = "one referee window"
            hint = "observe the dual AI match (read-only)"
        else:
            label = "one window" if args.windows == 1 else "two windows"
            hint = "operate the bound seat by keyboard+mouse"
        print(f"[ready] {label} up: {SEALED_TOKEN}; {hint}", flush=True)
        while True:
            for proc, (prefix, _) in zip(processes, stages):
                code = proc.poll()
                if code is not None:
                    print(f"[error] {prefix} exited early: code={code}", flush=True)
                    return 1
            time.sleep(0.5)
    except KeyboardInterrupt:
        print("[stop] interrupted by user", flush=True)
        return 0
    finally:
        terminate_all(processes)


if __name__ == "__main__":
    sys.exit(main())
