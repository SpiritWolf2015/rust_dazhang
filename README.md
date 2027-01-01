# rust_dazhang

用 Rust 从零复刻经典 RTS（即时战略）玩法的开源项目。第一期目标是**确定性模拟内核 + 命令帧同步联机**，玩法范围限定为 Melee 对战。

> **状态：P0–P6 全部已实施并归档（最新归档 `openspec/changes/archive/2026-11-10-cross-platform-golden-hash/`）；当前仅 2 个 active OpenSpec change：`gameplay-command-wire-format`（9/54，未实施）与 `playable-window-smoke`（0/35，P6 窗口冒烟入口提案），主 specs 共 10 个。** 仓库已有确定性模拟内核、内容导入层、wgpu 3D 呈现、lockstep 联机、完整玩法系统、可玩客户端集成层与 app 注入层。

## 许可证

本项目采用 **GPLv3**（见 [LICENSE](LICENSE)）。选择理由、它挡得住和挡不住什么、以及备选方案的权衡，见 [决策记录 0001](docs/decisions/0001-license.md)。

GPLv3 保证的是：任何分发的修改版都必须以同协议提供源码，不能把本项目代码并入闭源专有产品。**它不禁止收费销售或商业服务，也不限制未分发的私有修改。许可证只覆盖代码，不覆盖任何游戏资产或商标**（见下节）。

## 范围

| 做（P0） | 暂不做 |
|---|---|
| 定点数数学、整数逻辑帧、实体 ID、命令队列与稳定排序 | 渲染 / UI / 音频 |
| 全状态哈希、字段级差异定位、快照捕获与恢复 | 网络联机（P4 才接入） |
| 双实例一致性、快照往返、回放三类确定性验收 | MPQ / SLK / MDX / W3X 原生解析器（P1 先读现成导出 JSON） |
| Melee 对战竖切：选中 → 移动 → 攻击 | 战斗 / 经济 / 技能 / 英雄的完整实现 |
| | 自定义地图、战役（远期，需单独立项）；JASS / 触发器 VM 在 P0 阶段暂不做，2026-12-18 已拍板纳入 1.0 |

范围一经冻结即写入 `docs/decisions/`；逻辑帧率、数值语义等确定性契约单独记录。

## 资产与法律声明

**本仓库不包含、也不会分发任何暴雪游戏资产。** 开发或运行前，你必须自备**合法获得**的经典客户端（含 `war3.mpq` / `War3x.mpq` 的 MPQ 版本，不是仅含 `Data/` 的 Reforged/CASC 版本）。资产由你本机的工具解包到本地缓存，运行时通过 `config.toml` 指定的路径读取；解包产物、导出的 SLK/地图 JSON、贴图、模型、音效等一律不得提交进仓库，也不得随发行物分发。

**反编译 / 反汇编产物（伪 C、调用图、行为规格、证据记录）与 MPQ 解包产物同等对待**：一律留在本机仓库外的证据目录，不得提交进仓库，也不得随发行物分发。本项目的 clean-room 呈现层证据流程仅用于用户**合法自备**的经典客户端的私有研究，不绕过任何 EULA / DRM / 登录 / 反作弊机制；该流程产出的是行为规格与视觉对照证据，不进权威状态 / 状态哈希 / 快照，不改变 GPLv3 许可证口径与上文的资产合规边界。

项目名 `rust_dazhang` 为通用词自定名，与原作商标无关；游戏内专名、图标、美术、文本、音乐等具体表达应由本项目原创或中性化替换。

### Disclaimer

> This project is an independent, community-led reimplementation written from
> scratch. It contains **no** Blizzard game files: no MPQ archives, no extracted
> models, textures, sounds, maps, UI assets, nor any JSON or other data derived
> from them. Users must supply their own **legally obtained** copy of the classic
> client and are solely responsible for ensuring that use is lawful in their
> jurisdiction.
>
> `rust_dazhang` is **not affiliated with, endorsed by, sponsored by, or
> approved by Blizzard Entertainment, Inc.** or any of its affiliates. Warcraft,
> Warcraft III, The Frozen Throne and all related marks, names, artwork and
> game content are the property of their respective owners. Any references to
> those works in this repository are descriptive and nominative only, for the
> purpose of identifying compatibility with user-supplied files, and do not
> imply authorization or official status.
>
> The GPLv3 license applies to **source code only**. It grants no rights to any
> third-party game assets, trademarks or data.

## 快速开始

详细操作手册见 [`docs/development/00-索引.md`](docs/development/00-索引.md)：[克隆后如何编译](docs/development/01-克隆后如何编译.md) / [本机客户端与配置](docs/development/02-本机客户端与配置.md) / [导出 war3 资源](<docs/development/03-导出 war3 资源.md>) / [门禁与排障](docs/development/04-门禁与排障.md)；本段只留最短命令清单。

统一运维入口是 `python tools/scripts/dazhang.py`，clone 后先跑 `--help` 自描述全部子命令、`doctor` 只读自检本机工具链与导出数据状态：

```bash
python tools/scripts/dazhang.py --help
python tools/scripts/dazhang.py doctor
```

按前置依赖分三档上手。

**1. 只编译 / 测试**：只需 `protoc 31.1`（`w3-net` 的 `build.rs` 用 `prost-build` 生成消息类型），不需要 Python 门禁依赖、`config.toml` 或任何游戏资产。

```bash
python tools/scripts/dazhang.py build
python tools/scripts/dazhang.py test
python tools/scripts/dazhang.py test -p w3-core --test determinism --nocapture
python tools/scripts/dazhang.py fmt --check
```

`build` / `test` 默认低影响模式：并行 rustc 数取「逻辑 CPU 的一半、上限 4」，并降低进程优先级（Windows 优先级类 / POSIX nice），避免占满 CPU 与内存拖慢桌面；两者都不改编译配置，产物与全速一致。`--full-speed` 恢复 cargo 默认全速，`--jobs N` 手动指定并行数，`--light` 是默认值的显式写法（与 `--full-speed` 互斥）。

**2. 跑统一门禁**：另需 Python 3.12、Node 24 与 `@fission-ai/openspec@2.3.0`（`verify_all.py` 会调 `openspec validate`，见 `.github/workflows/ci.yml`）；`check` 在缺 openspec CLI 时直接给出安装提示。

```bash
npm install -g @fission-ai/openspec@2.3.0
python tools/scripts/dazhang.py check
```

**3. 跑可玩窗口**：需要合法自备的经典客户端 MPQ 与本机导出数据（ADR 0001）。`config.toml` 只在此时有意义；`export --dry-run` 只列命令、不执行导出。`--defs-mpq` 可重复，多归档按传入顺序后者优先覆盖；`smoke` 的 `--` 之后的参数原样透传给 `tools/scripts/lan_smoke.py`。

```bash
cp config.toml.example config.toml
python tools/scripts/dazhang.py export --defs-mpq <war3.mpq> --map <file.w3x> --dry-run
python tools/scripts/dazhang.py export --defs-mpq <war3.mpq> --map <file.w3x>
python tools/scripts/dazhang.py smoke -- --windows 1
```

其余子命令：`fingerprint <change>` 输出 active change 的四件套指纹，`version` 打印 CLI 版本，`help` 打印完整帮助。所有实际动作都转发到现有 `tools/scripts/*.py` 或 cargo，脚本只做命令编排与前置校验。

等价的原生命令（CI 与 `CODEBUDDY.md` §7 速查表使用这一口径）：

```bash
# 1. 复制本机配置（config.toml 已被 .gitignore 排除）
cp config.toml.example config.toml
#    按需修改其中的 map_dir / slk_dir 等 7 个键（见 config.toml.example）

# 2. 单元测试与确定性验收
cargo test -p w3-core --lib
cargo test -p w3-core --test determinism -- --nocapture

# 3. 内容读取器与 app 注入层
cargo test -p w3-content
cargo test -p w3-app

# 4. 全量测试与统一门禁
cargo test --workspace
python tools/scripts/verify_all.py
```

Rust 版本见 `rust-toolchain.toml`。`--lib` 跑各模块的单元测试；确定性验收是 `w3-core` 的集成测试，位于 `crates/w3-core/tests/determinism.rs`，覆盖双实例一致性、快照往返、回放，以及 P2 的移动 / 编队 / 障碍重规划 / 同帧死亡场景。`w3-content` 与 `w3-app` 用合成 fixture 测试，不依赖真实导出数据；全量测试与统一门禁见 `cargo test --workspace` / `python tools/scripts/verify_all.py`。

## Docker 构建与运行 w3-relay

`tools/docker/Dockerfile` 以多阶段构建交付 Linux 上的 relay 服务器：builder 阶段用 Rust stable 与固定 31.1 的 protoc 执行 `cargo build --release -p w3-relay`，runtime 阶段只 `COPY` 出 `w3-relay` 二进制，不带源码树 / `target/` / 构建工具链（ADR 0005）。在仓库根执行：

```bash
docker build -f tools/docker/Dockerfile -t w3-relay .
docker run --rm -p 9000:9000/udp w3-relay 0.0.0.0:9000 2 --melee
```

`-p 9000:9000/udp` 把宿主机 UDP 9000 映射到容器 UDP 9000：relay 走 UDP 传输，`tools/docker/Dockerfile` 的 `EXPOSE 9000/udp` 只声明镜像端口、不会发布它，也不等同于 TCP。镜像默认显式绑 `0.0.0.0:9000`；CLI 的缺省地址是 `127.0.0.1:9000`，若在容器内沿用缺省回环地址，宿主机经端口映射会不可达。

`docker run <image>` 之后的参数按 `<bind-address> <player-count> [--melee] [--startup-deadline <ticks>]` 原样透传给 `w3-relay` 的 CLI（`ENTRYPOINT ["w3-relay"]`、`CMD ["0.0.0.0:9000", "2"]`），与宿主直接 `cargo run -p w3-relay -- ...` 是同一套解析。`--melee` 进入 Melee 对战模式，此时 `<player-count>` 是**真人数**，只接受 1（`1=真人, 2=AI`）或 2（`1=真人, 2=真人`）；不带 `--melee` 时是默认普通 Relay 模式：

```bash
docker run --rm -p 9000:9000/udp w3-relay 0.0.0.0:9000 2
```

`--startup-deadline <ticks>` 只在 `--melee` 下可用，用来设置启动会话的失败上界（正整数 tick；不带该标志时用 CLI 缺省值），只作用于启动认证时钟，不进权威状态、不驱动 30 Hz 帧累加器（ADR 0002）。带该标志的变体：

```bash
docker run --rm -p 9000:9000/udp w3-relay 0.0.0.0:9000 2 --melee --startup-deadline 600
```

**容器构建与运行都不需要 `config.toml` 与本机导出数据**：relay 是 UDP 帧时钟权威、不读 `config.toml`（配置由 `w3-client` 读取）；`tools/docker/Dockerfile.dockerignore` 已把 `config.toml` / `local_data/` / MPQ 派生资产与导出目录 / 密钥排除在构建上下文之外，镜像与构建上下文不含任何游戏资产或密钥（ADR 0001）。这里只需自备 Docker；合法自备的经典客户端与本机导出数据只在跑可玩窗口（见「快速开始」第 3 档）时才有意义，与此处无界面的服务器容器是两回事。

## 使用 Docker 导出本机资源

`tools/docker/Dockerfile.export` 以独立的多阶段构建在 Linux 上交付离线导出器 `w3-export`：builder 用 Rust stable 执行 `cargo build --release -p w3-export`（该 crate 只依赖 `flate2` / `crc32fast`，不需要 protoc 或 Python），runtime 只 `COPY --from=builder` 承接 `w3-export` 二进制，`ENTRYPOINT ["w3-export"]` 且不设默认 `CMD`（各模式互斥）、参数原样透传。构建上下文由 `tools/docker/Dockerfile.export.dockerignore` 与 `tools/docker/Dockerfile.dockerignore` 两份内容一致的 Dockerfile-specific ignore（「双真值」口径）排除 MPQ 与派生资产 / `config.toml` / `local_data/` / 密钥 / `*.md` 等；镜像不预置 `/mpq` / `/out` / `/build` 数据、不写死宿主机绝对路径。在仓库根执行：

```bash
docker build -f tools/docker/Dockerfile.export -t w3-export .
```

下列命令请把 `<MPQ 目录>` 与 `<导出目录>` **替换为玩家本机合法自备的经典客户端目录**与本机输出目录：`-v <MPQ 目录>:/mpq:ro` 是**只读** MPQ 输入卷，`-v <导出目录>:/out` 是**可写**产物卷。镜像本身零资产、不含任何游戏资产或密钥；产物落到本机目录、不进仓库、不随发行物分发（ADR 0001）。**导出容器不需要 `config.toml`**（配置由 `w3-client` 读取）；`docker run w3-export` 之后的参数经 `ENTRYPOINT` 原样透传给 CLI，与宿主直接 `cargo run -p w3-export -- ...` 是同一套解析。

导出表（defs，`--mpq` 可重复，多归档按传入顺序后者优先）：

```bash
docker run --rm -v <MPQ 目录>:/mpq:ro -v <导出目录>:/out w3-export --mpq /mpq/war3.mpq --mpq /mpq/War3Patch.mpq --defs-dir /out/tables
```

导出地图（map）：

```bash
docker run --rm -v <MPQ 目录>:/mpq:ro -v <导出目录>:/out w3-export --map /mpq/Maps/<file.w3x> --map-dir /out/maps/<slug>
```

导出资产（assets，可用可重复的 `--include <子串>` 限定范围）：

```bash
docker run --rm -v <MPQ 目录>:/mpq:ro -v <导出目录>:/out w3-export --mpq /mpq/war3.mpq --assets-dir /out/assets
docker run --rm -v <MPQ 目录>:/mpq:ro -v <导出目录>:/out w3-export --mpq /mpq/war3.mpq --assets-dir /out/assets --include <子串>
```

`--include` 只保留逻辑名含所给子串的资产以缩小导出范围；`--list` / `--verify-pkware` / `--extract` 等其它模式也按同一套参数透传使用，各模式互斥。资产导出会打印 `asset export summary`，失败项逐条列出，`failed` 非空时以英文 `asset export completed with N failed assets` 与非零退出显式失败、不静默降级；未知名参数以英文结构化错误非零退出。导出格式与产物 schema 细节不在本文展开，以 `native-asset-export` 主 spec 与 `docs/references/EXPORT-YAML-SCHEMA.md` 为准。

## 目录（P0–P2）

```text
rust_dazhang/
├─ Cargo.toml              workspace：w3-core（P0）+ w3-content（P1）+ w3-app（P2）
├─ Cargo.lock              提交（应用项目）
├─ LICENSE                 GPLv3 全文
├─ NOTICE.md / CONTRIBUTING.md / CODEBUDDY.md
├─ rust-toolchain.toml     stable
├─ config.toml.example     本机路径模板
├─ crates/w3-core/         确定性模拟内核（零依赖）
│   ├─ src/{lib,fixed,frame,entity,command,state_hash,snapshot,sim_match,angle,nav,world}.rs
│   └─ tests/determinism.rs  双实例 / 快照往返 / 回放 / P2 玩法场景
├─ crates/w3-content/      P1：只读上游导出 JSON（serde / serde_json）
│   ├─ src/{lib,heightfield,placements,table,load}.rs
│   ├─ tests/load_test.rs 与 tests/fixtures/  合成 JSON，不含任何游戏派生资产
│   └─ examples/load_export.rs  端到端加载
├─ crates/w3-app/          P2：冻结地图数据注入 w3-core
│   ├─ src/{lib,freeze,inject}.rs
│   ├─ tests/inject_test.rs  合成 fixture
│   └─ examples/inject_export.rs  端到端注入
├─ tools/                  跨平台 Python 工具脚本（统一入口 / 门禁 / hook）
│   ├─ dazhang.py          统一运维入口（--help 自描述；build/test 默认低影响）
│   ├─ test_dazhang.py     dazhang.py 命令编排单测
│   ├─ check_encoding.py   编码 / 换行基线
│   ├─ guard_git_remote.py 远端命令兜底 hook
│   └─ verify_all.py       统一门禁
├─ docs/decisions/         ADR 0001–0005
└─ docs/references/UPSTREAM.md
```

P0 只建 `w3-core` 一个 crate；P1 增加 `w3-content`（内容读取），P2 增加 `w3-app`（把冻结地图数据注入内核；`w3-core` 仍不反向依赖内容层）。**过渡期不写 MPQ / SLK / MDX / W3X 原生解析器**——真实导出数据由上游 `godot_warcraft3` 的 Node 工具在本机生成，运行时通过 `config.toml` 的路径读取，绝不入库。本机已生成 42 张 SLK 表与 Echo Isles 地图 JSON，并用 `w3-content/examples/load_export.rs` 完成端到端加载验证（129×97 顶点 / 97 单位 / 2491 装饰物 / UnitBalance 836 行）；导出命令与绕过方式见 [`docs/references/UPSTREAM.md`](docs/references/UPSTREAM.md)。

内核模块名为 `sim_match` 而非 `match`（Rust 关键字）；`RtsMatch` 已由 `lib.rs` 重导出，调用方直接用 `w3_core::RtsMatch`。`w3-content` 的坐标是上游 JSON 的原始 `f64`，属于冻结输入，不进权威状态 / 快照 / 哈希；P2 已按 [ADR 0004](docs/decisions/0004-frozen-coordinates.md) 冻结 `f64 → SimFixed` 的转换与舍入规则，并由 `w3-app` 注入。工具脚本一律用跨平台的 Python / Node，不写平台专属 shell 脚本（见 `CODEBUDDY.md` 第 2 节）。

## 参考的上游项目

五者均为**只读参考**，不复制其代码进本仓库，也不作为 git submodule 引入；本地路径与固定提交记录在 `docs/references/UPSTREAM.md`。

| 项目 | 许可证 | 借鉴内容 |
|---|---|---|
| `vera20k` | GPLv3 + 附加条款 | 确定性 lockstep、定点数、命令队列、全状态哈希、UDP 可靠层与 relay 架构、crate 拆分与依赖纪律 |
| `godot_warcraft3` | MIT | MPQ / SLK / BLP / MDX / W3X 格式规格、资产三车道与"工具入库、资产留本机"的合规模型；过渡期直接读其导出 JSON |
| `rts_kernel_cs` | MIT | 模拟内核 API 契约、唯一状态所有者、每帧阶段顺序、命令稳定排序、快照与状态哈希设计 |
| `W3AndroidEngine` | AGPLv3 | Java 17 / LibGDX 的「Warsmash Reforged」（`WarsmashModEngine` 下游分支）：JASS2 / 触发器文法、FDF / 界面解析、CASC / MPQ 数据源、对象数据与相机 / UI 格式（只读补充参考，不复制代码） |
| `openwar3` | MIT | TypeScript 的 WC3 引擎复刻：技能语义注册表 / 条件逻辑 / AI 施法（玩法主参考），运行时读取合法客户端的 VFS / 多版本兼容、跨平台桌面交付、联机重连与 relay 房间、回放收集与状态校验、不作弊 AI、命令卡热键与 observer HUD（只读参考，不复制代码；不作 WC3 业务规则 / 数值事实来源） |

致谢与版权声明见 `NOTICE.md`。五者均不含游戏资产，本项目的资产合规模型与它们一致；**`openwar3` 参考优先级高于 `W3AndroidEngine`**（用户 2027-01-01 拍板：技能功能模块实现均参考 `openwar3` 源码设计、其复刻完成度更高；冲突口径见 `docs/references/UPSTREAM.md`「参考优先级」）。`W3AndroidEngine` 为 AGPLv3，与本项目 GPLv3 组合有条件，未经 ADR 复核不得引入其代码。`openwar3` 为 MIT，与本项目 GPLv3 单向兼容，只读参考、按用户 2026-12-26 拍板允许以其实现逻辑为参照用 Rust 重写等价功能、不复制源文件、不引入依赖或子模块；其仓库零暴雪资产、游戏文件只在本机读取且不上传（见 `docs/references/UPSTREAM.md`「2026-12-18 准入复核」）；其 README / docs 实测与自述结论不作本项目已验证事实。

## 贡献

贡献代码即表示按 **GPLv3** 授权（详见 `CONTRIBUTING.md` 与 `CODEBUDDY.md`）。请勿提交任何游戏资产、从资产解包或导出的文件、或专有名词与美术素材。
