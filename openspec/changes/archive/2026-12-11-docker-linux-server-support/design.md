# Design

## Context

现状与动机见 `proposal.md` / `## Why`。仓库内可打开锚：`crates/w3-relay/Cargo.toml:12-14`（`[[bin]] name = "w3-relay"`）、`crates/w3-relay/src/main.rs:3-10,32-35,93-99,103-119`（CLI 用法 / 缺省 `127.0.0.1:9000` / `UdpTransport::bind` / relay 为帧时钟权威、墙钟只决定帧包广播节拍）、`crates/w3-net/build.rs:3-8`（`prost-build::compile_protos` 需 `protoc` 在 PATH 或 `PROTOC` 指定）、`tools/setup_protoc.py:29-35,57-64,94-105,158-194,197-219`（版本锁 31.1、按 `os.name` / `platform.machine()` 选 `linux-x86_64` 资产、runner 临时目录下载解压、`libprotoc 31.1` 校验后写 `GITHUB_PATH`、`--asset-only` 只做资产名选择自证）、`tools/dazhang.py:34`（`PROTOC_VERSION = "31.1"`）、`.github/workflows/ci.yml:44-49,58-61,76-77`（双平台矩阵、Setup protoc 步、`python tools/verify_all.py`）、`rust-toolchain.toml:1-2`（stable）、`Cargo.toml:5-16`（虚拟 workspace / resolver 3）、`.gitignore:7-9,15,26-52,72`（`Cargo.lock` 提交、`config.toml`、禁入后缀、`/local_data/`）、`config.toml.example:1-12`（配置由 `crates/w3-client/src/real_map.rs::load_paths` 解析、相对路径按 CWD；relay 不读它）、`docs/decisions/0005-protobuf-payload.md:41`（§3 双平台同版本 protoc 保证 `prost-build` 生成结果字节一致）。

参考对照报告由 `reference-researcher` 只读核实、经 leader 转达（本会话，仓库文件外证据）；矩阵判定 **T1–T7 均不命中**（`docs/references/UPSTREAM.md:104-112`、`:37` / `:112` 的 T7 语义、`:118` 触发条件），五个只读参考项目无容器化配置、属**参考缺口**（`:122`）。逐条判定见「## 参考项目对照」。

本 change 为**非玩法 / 构建与交付工具链** change：不引用 `docs/references/WC3-MELEE-RULES.md` 的规则编号、不落 1.0 范围 S1–S6（`openspec/config.yaml:54,60,66,72`、`CODEBUDDY.md §9`）。引用 ADR 0005（构建期 protoc 同版本口径）、ADR 0001（资产 / 法律零影响）、ADR 0002（确定性契约零影响），均不改 ADR 正文（ADR 记「为什么决定」、spec 记「系统该做什么」，`CODEBUDDY.md §8`）。阶段按 `openspec/config.yaml:52` 的 P0–P5 口径：P0–P6 已归档（`CODEBUDDY.md §1`），本 change 属路线图之后的构建 / 交付工具链维护，不对应 P0–P5 任一分期。

> 成文期边界：本轮只产出四件套与 `decision-memo.md`、不实施任何代码 / 配置；`## 规格门` 为 `status: pending`，批准由人拍板（AI 不 self-approve）。镜像形态 / CI 集成 / 参数默认值等用户未表态项一律为「推荐 + 依据 + 代价 + 备选」或待确认项，不拿沉默当授权。

## Goals / Non-Goals

**Goals:**

- 以多阶段 `Dockerfile` 在 Linux 上一条 `docker build` 完成 `w3-relay` 的 release 构建、一条 `docker run` 起 relay，免去宿主重复安装 Rust stable / protoc 31.1 / `prost-build`。
- 构建期 protoc 固定 31.1（优先复用 `tools/setup_protoc.py`），守住 ADR 0005 §3 同版本口径；runtime 只拷二进制、默认 `0.0.0.0:9000`、暴露 UDP 9000、`ENTRYPOINT` 参数与现有 CLI 兼容。
- 构建上下文与最终镜像守住 ADR 0001 零资产 / 零密钥边界，ADR 0002 确定性契约零影响（不新增权威状态、不进状态哈希 / 由 `SNAPSHOT_VERSION` 定义的快照、不 bump 三版本号）。
- 遵守 `CODEBUDDY.md §2` 跨平台工具脚本体例与 UTF-8 无 BOM / LF 基线；如实登记参考缺口与 owner 归属缺口。

**Non-Goals:**

- 不改 Rust 源码 / `crates/**`、不改 `Cargo.lock` / `Cargo.toml` / `rust-toolchain.toml`、不改 `w3net.proto` / `NOTICE.md` / ADR 正文。
- 不改 `.github/workflows/ci.yml` 的双平台矩阵与 `python tools/verify_all.py` 统一门禁入口；不发布镜像到 registry；不新增第三方 Rust 依赖。
- 不把任何 MPQ 派生数据 / 导出 JSON / `config.toml` / `local_data/` / 密钥 / 本机绝对路径打进构建上下文或最终镜像。
- 不写 `.ps1` / `.sh` / `.bat` / `.cmd` 等平台专属脚本文件；可选 `docker-compose.yml` 与 CI 镜像构建冒烟不擅自纳入（待确认项，D8）。
- 不在成文期实施代码、不自填 `status: approved`、不写「## 省略说明」规避规格门、不 `push` / `fetch` / `pull` / `clone` / `archive`。

## Decisions

> 每个决策列被否备选（alternatives considered）并关联 ADR 0002，说明对跨平台确定性的影响与分层依赖。统一口径：本 change 改的是**构建与运行交付方式**，`Dockerfile` / `.dockerignore` / 文档都不进权威状态 / FNV-1a 状态哈希 / 由 `SNAPSHOT_VERSION` 定义的快照；「跨平台确定性」在此只指**构建期在容器内装到与 CI / 宿主同版本的 protoc 31.1、使 `prost-build` 生成结果口径一致**（ADR 0005 §3），MUST NOT 据本 change 声称 ADR 0002 的模拟内核跨平台确定性已达成（复核记录仅 Windows 11 与 Debian 12 x86_64 / rustc 1.99.1 通过离线 golden hash 逐字节比对，macOS / 其它 CPU 架构 / 其它 rustc 仍待验证，`docs/decisions/0002-determinism.md:104`、`CODEBUDDY.md §5`）。三版本号当前核对值 19（`crates/w3-core/src/snapshot.rs:159-160`、`crates/w3-net/src/packet.rs:97`），仅作核对锚、不写成易过时锁定值；`openspec/config.yaml:13` / `CODEBUDDY.md §5` 的「当前 12」为历史口径，本轮不改、不冒充已同步。本 change 不涉确定性代码，故 `CODEBUDDY.md §5` 形态①「改坏验红」与 `tests/determinism.rs` 反向验证任务不适用（详见 D9）。

### D1 多阶段 Dockerfile：builder 编译、runtime 只承接二进制

**决定**：新增根目录多阶段 `Dockerfile`。builder 阶段以 Rust stable 官方镜像（或等价 stable 工具链）+ 固定 31.1 的 protoc 执行 `cargo build --release -p w3-relay`；runtime 阶段以最小 Linux 基础镜像只 `COPY --from=builder` 编译出的 `w3-relay` 二进制，不带源码树 / `target/` / protoc / 构建工具链。构建上下文含 `Cargo.lock`（`.gitignore:7-9`）与 `crates/w3-net/src/proto/w3net.proto`，使 `prost-build::compile_protos` 可离线于宿主工具链复现。

**备选（alternatives considered）**：① **单阶段镜像、直接把 `cargo` 与 protoc 留在最终镜像**（否决：镜像携带工具链与源码、攻击面与体积变大，违背「只拷二进制」的推荐形态与 ADR 0001 零资产边界的风险面）；② **只在宿主编译后 `COPY` 本地 `target/release/w3-relay`**（否决：仍需宿主装好工具链，未达成用户「在 Linux 上更方便编译」的动机，且把本机 `target/` 产物带进上下文）；③ **用 CI / registry 的预编译镜像**（否决：用户未就 CI 集成 / 发布镜像表态，且 `proposal.md` 明确不发布到 registry，属待确认项而非既定方案）；④ 为凑「更方便」改 `crates/w3-relay/` 的构建脚本 / `build.rs` 或加 Rust 依赖（否决：超 Scope、会触碰 Rust 源码并引入第二个 owner，`CODEBUDDY.md §8`）。

**ADR 0002 / 跨平台确定性**：**零影响**。镜像分层与 `COPY --from` 都是构建期产物组织，不进权威状态 / 状态哈希 / 快照、不新增权威状态字段、不改 `step()` / `ExecuteFrame→PlayerId→Sequence→Arrival` 排序、不 bump 三版本号。builder 内同版本 protoc 保证 `prost-build` 生成结果满足 ADR 0005 §3 的字节一致前提，这是工具链一致性，不是模拟内核确定性新结论。

**架构原则 / 分层依赖**（`openspec/config.yaml:42-48`）：SRP —— 构建与运行两阶段职责分离、一个 `Dockerfile` 只做「构建 + 交付 relay 二进制」；DIP / 分层 —— `Dockerfile` 不被任何 crate 反向依赖，`w3-core` 零依赖边界与 `w3-core` 不反向依赖上层不变；CARP / 组合 —— 复用既有 `Cargo.lock` 与 proto 定义，不复制或重写构建逻辑。

### D2 构建期 protoc 固定 31.1，优先复用 `tools/setup_protoc.py`

**决定**：builder 阶段优先 `COPY` 并运行 `python tools/setup_protoc.py`（或以其 `PROTOC_VERSION` / `ASSET_BY_PLATFORM` / `EXPECTED_VERSION` 常量为唯一真值、在 Dockerfile 内按 31.1 校验 `protoc --version`），把解压出的 `bin` 加入 PATH 或设置 `PROTOC`，使 `crates/w3-net/build.rs:3-8` 的 `prost-build::compile_protos` 可用；版本不符 MUST 以英文错误与非零退出显式失败、不回落到系统 protoc 或其它版本（`tools/setup_protoc.py:158-180,222-228`）。不升级 protoc、不改 `tools/dazhang.py:34` / `README.md` / `CONTRIBUTING.md` / `ci.yml:61` 的 31.1 口径。

**备选（alternatives considered）**：① **apt / 发行版包管理器装 `protobuf-compiler`**（否决：版本随基础镜像漂移，破坏 ADR 0005 §3 双平台同版本口径与 `libprotoc 31.1` 校验，属用户点名要避免的「apt 版本漂移」）；② **多阶段里从官方 v31.1 release 另写一段下载逻辑、不复用脚本**（可作为备选：避免 builder 依赖 Python 与 `GITHUB_PATH` 语义，但会重复一份资产名 / 版本常量、制造第二真值；故推荐优先复用，具体形态由用户拍板，见 D8 / 待确认项）；③ **依赖宿主预装 protoc / 用 `grpcio-tools` 等 Python 包**（否决：宿主依赖未消除、引入 Python 第三方依赖面，与 31.1 单一真值口径冲突）；④ 把 protoc 二进制 / zip 提交进仓库离线取用（否决：工具二进制入库违反 `CODEBUDDY.md §6` / ADR 0001）。

**ADR 0002 / 跨平台确定性**：**零影响**。版本常量、`PROTOC` 环境变量与 `protoc --version` 输出都是构建期工具信息，不进状态哈希 / 快照、不改冻结输入边界（ADR 0004 的 `f64` 坐标 / 定点单位契约不受影响）；版本校验正是守住 ADR 0005 §3 同版本前提的机械手段，不新增哈希字段。

**架构原则 / 分层依赖**：避免重复定义（单一真值口径由既有脚本常量承接）、参数与策略分离（OCP：版本常量集中，将来若真要升级须另立 change 重评 ADR 0005）；`tools/setup_protoc.py:57-64` 的平台判断只在脚本内用 `os.name` / `platform.machine()`，不维护两套实现（`CODEBUDDY.md §2`）。`GITHUB_PATH` 在容器内不适用时以等价 PATH / `PROTOC` 承接（实施细节，待拍板）。

### D3 runtime 默认绑定、UDP 端口与 ENTRYPOINT 参数兼容

**决定**：runtime 阶段以最小 Linux 基础镜像只承接 `w3-relay` 二进制；`EXPOSE 9000/udp` 并在 `ENTRYPOINT` / `CMD` 默认给出 `0.0.0.0:9000` 与 `2`，`docker run` 追加参数按 `<bind-address> <player-count> [--melee] [--startup-deadline <ticks>]` 原样透传（`crates/w3-relay/src/main.rs:3-6,32-91`）；文档示例用 `-p 9000:9000/udp`，`--melee` 用法照抄可执行。MUST NOT 把 TCP 当作 relay 传输通道（`UdpTransport::bind`，`main.rs:97`）。

**备选（alternatives considered）**：① **沿用 CLI 缺省 `127.0.0.1:9000` 且不显式覆盖**（否决：容器内回环地址使宿主机经端口映射不可达，与用户「在 Linux 上运行服务器程序」动机冲突，spec「缺省回环地址不适用」Scenario 给出负向可核验判据）；② **在 Rust 源码里改默认地址为 `0.0.0.0`**（否决：改 Rust 源码、触碰 `net-owner` / `w3-relay` 实现面、超 Scope 且会让宿主直接运行语义变化）；③ **`EXPOSE 9000`（默认 TCP）或只映射 TCP**（否决：`UdpTransport::bind` 是 UDP，TCP 映射不通、会误导验收）；④ **把参数封装进 `docker-compose.yml` 固定默认值**（否决：compose 本身是待确认项，且用户未就参数默认值表态，不擅自扩范围）；⑤ 用非最小基础镜像携带 shell / 调试工具（否决：增大攻击面与体积，违背「只拷二进制」推荐形态；最小镜像是否需 CA 证书 / 时区等运行前提由用户拍板，见待确认项）。

**ADR 0002 / 跨平台确定性**：**零影响**。绑定地址、端口声明与参数透传是进程启动配置，`main.rs:98-99` 已明确墙钟只决定帧包广播节拍、`MeleeRelay` 是帧时钟权威；容器网络不进权威状态 / 哈希 / 快照、不改 30 Hz 整数帧与命令排序。

**架构原则 / 分层依赖**：ISP / LoD —— 容器只暴露现有 CLI 契约、不引入新 API、不修改 crate 内部；表现层不反写模拟状态、唯一状态所有者不变。

### D4 `.dockerignore` 零资产 / 零密钥边界

**决定**：新增 `.dockerignore`，排除 `target/`、`.git/`、`local_data/`、`config.toml`、`.gitignore:26-52` 的禁入后缀与导出目录、`*.log` / `*.tmp` / 密钥类文件；`.dockerignore` 只做排除、不写任何本机绝对路径。构建上下文与最终镜像 MUST NOT 含 MPQ 派生数据 / `config.toml` / `local_data/` / 密钥；`python tools/verify_all.py::asset_scan()`（`tools/verify_all.py:20-27,88-108`）与 `git ls-files` 保持通过。

**备选（alternatives considered）**：① **只靠 `.gitignore` 隐式保护**（否决：`.gitignore` 不约束 Docker 构建上下文，未跟踪的本机 `config.toml` / `local_data/` 仍可能被打进上下文与镜像层）；② **在 Dockerfile 里逐条 `COPY` 白名单、不写 `.dockerignore`**（可作备选：白名单更严格，但需随新 crate / 新文件手工维护、易漏 `Cargo.lock` / proto，且与用户期望的配套 `.dockerignore` 形态不符；不擅自改用）；③ 把导出数据 / `config.toml` 以卷挂载进容器运行（否决：relay 不读 `config.toml`、不需导出数据（`tools/dazhang.py:35-36`），挂载只会引入资产合规风险面）；④ 把镜像层内容检查推迟到归档后（否决：spec「最终镜像内容检查」Scenario 要求可核验，收尾门禁组须当场覆盖）。

**ADR 0002 / 跨平台确定性**：**零影响**。排除规则是构建上下文过滤，不进权威状态 / 哈希 / 快照；`w3-content` 的原始 `f64` 坐标是冻结输入、本就不进快照与哈希（`CODEBUDDY.md §5`），本 change 也不把它们带进镜像。

**架构原则 / 分层依赖**：守住 `openspec/config.yaml:46`「只读参考不复制代码」与 ADR 0001 零资产红线；`ADR 0001:66-73` 四项复核点（引入 `vera20k` 代码 / 引入 AGPLv3 代码 / 转托管联机服务 / 商业双许可）均未触发、无需复核点重评。

### D5 README / CONTRIBUTING 的 Docker 小节

**决定**：由 `docs-owner` 在 README / CONTRIBUTING 增补 Docker 小节，给出可照抄执行的 `docker build`、`docker run -p 9000:9000/udp <image> 0.0.0.0:9000 2 --melee` 命令、UDP 端口映射说明与 `--melee` 用法；不改 31.1 真值口径、不动 `CODEBUDDY.md` / `UPSTREAM.md` / `NOTICE.md`。文本 UTF-8 无 BOM / LF / 末尾换行 / 无行尾空格（`CODEBUDDY.md §2`）。

**备选（alternatives considered）**：① **只写 `Dockerfile` 不写文档**（否决：用户明确期望配套文档小节，且 spec「文档命令可照抄执行」Scenario 要求可核验）；② **在 `openspec/` 四件套里写使用说明**（否决：spec 记「系统该做什么」、文档记「怎么用」，职责分离；且四件套已规格锁定、改任一 artifact 触发 `CODEBUDDY.md §8` 重走规格门）；③ 由 `spec-steward` 越界改 README / CONTRIBUTING（否决：超本轮可写范围、引入第二个 owner）；④ 文档里顺带写 CI 镜像构建 / registry 推送步骤（否决：均属待确认项 / 明确不做）。

**ADR 0002 / 跨平台确定性**：**零影响**。文档不进权威状态 / 哈希 / 快照、不改依赖图；MUST NOT 把「容器内可运行」表述为 ADR 0002 模拟内核跨平台确定性已达成。

**架构原则 / 分层依赖**：SRP —— 文档归 `docs-owner`、`openspec/` 归 `spec-steward`、容器定义归 `tooling-owner`（D7）；分层依赖图零变化。

### D6 工具脚本跨平台边界与编码基线

**决定**：`Dockerfile` 是 **Docker 语法**、`docker-compose.yml`（若拍板纳入）是 **YAML**、`dockerignore` 是纯文本排除清单，三者都**不是平台专属 shell 脚本文件**；不新增 `.ps1` / `.sh` / `.bat` / `.cmd`，`tools/check_source_conventions.py:31,118-120` 的 `BANNED_SCRIPT_SUFFIXES = {".ps1", ".sh", ".bat", ".cmd"}` 与 `platform-specific script not allowed` 检查不命中。所有文本 UTF-8 无 BOM / LF（`.gitattributes` `* text=auto eol=lf`）；诚实边界：`tools/check_encoding.py:15-25` 的 `TEXT_SUFFIXES` / `TEXT_NAMES` 当前不含无后缀的 `Dockerfile`、`.dockerignore` 与 `.dockerignore` 类文件名，故这两份文件**不受该脚本自动覆盖**，实施期须人工核 UTF-8 无 BOM / LF / 末尾换行 / 无行尾空格（或由 `tooling-owner` 另立独立 change 扩展 `check_encoding.py` 覆盖，属待确认项、不擅自扩范围）；`docker-compose.yml` 因 `.yml` 后缀受覆盖。

**备选（alternatives considered）**：① **写一个 `entrypoint.sh` / `build.ps1` 之类的平台脚本**（否决：`CODEBUDDY.md §2` / §9 与 `tools/check_source_conventions.py:31,120` 硬红线，且 `critic` 清单第 8 项会判违规）；② **维护 Windows / Linux 两套 Dockerfile 或 compose**（否决：违反「平台差异在脚本内判断、不维护两套脚本」体例，容器本身就是统一的 Linux 构建目标）；③ 把 Dockerfile 当 shell 脚本审、据此判本 change 违反跨平台规则（否决：本小节已说清语法边界，`critic` 清单第 8 项针对的是「工具脚本文件后缀」）；④ 改 `tools/check_encoding.py` 把 `Dockerfile` 加入 `TEXT_NAMES`（否决：会引入 `tooling-owner` 的 `tools/` 改动、扩范围且触发第二个 owner，登记为待确认项而非本轮实施）。

**ADR 0002 / 跨平台确定性**：**零影响**。文件格式与编码基线是交付面约定，不进权威状态 / 哈希 / 快照；CI 双平台 `python tools/verify_all.py` 只验证工具链跨平台（`CODEBUDDY.md §4`），不等于模拟内核跨平台确定性已验证。

**架构原则 / 分层依赖**：遵守 `openspec/config.yaml:34-40` 的中文注释 / 英文输出 / 跨平台脚本硬红线；不改 `tools/`、不引入新依赖、分层依赖图零变化。

### D7 owner 分工与「一个 change 一个 owner」如何满足

**决定（如实登记归属缺口，不臆造已确认归属）**：本轮成文仅由 `spec-steward` 写 `openspec/changes/docker-linux-server-support/**`，单一 owner。apply 阶段按用户给出的分工标注：根目录 `Dockerfile` / `.dockerignore` / compose 与 `tools/` / `.github/` 归 `tooling-owner`，README / CONTRIBUTING 文档归 `docs-owner`，`openspec/` 归 `spec-steward`（`tasks.md` 各组标注）。**但** `.codebuddy/agents/tooling-owner.md:17` 明写「不得修改 `crates/**`、`openspec/`、`docs/`、`.codebuddy/`、**根配置**或 `CODEBUDDY.md`」、`.codebuddy/agents/docs-owner.md:16` 明写「不得修改 … CI 配置或 `openspec/`」，`CODEBUDDY.md §9` owner 表也未把根目录文件列入任何 owner 的可写范围 —— 故**根目录容器定义文件的归属是缺口**，需用户 / leader 在 apply 前拍板（扩展 `tooling-owner` 定义 / 另立归属 / 指定由 leader 落盘），`spec-steward` 不得自行改 agent 定义或 `CODEBUDDY.md §9` 表。按 `CODEBUDDY.md §8`「一个 change 一个 owner，配一个只读 critic」：apply 阶段按 `tasks.md` 分组**串行批次**执行、每批次只改单一 owner 的文件、不同时改多个 owner 的文件；成文期不指定 apply 执行者、不回填批准记录。

**备选（alternatives considered）**：① **由 `spec-steward` 一并写根目录 Dockerfile / .dockerignore**（否决：超本轮可写范围且违反「一个 change 一个 owner」）；② **成文期直接改 `.codebuddy/agents/tooling-owner.md` 补可写范围**（否决：本轮可写范围仅 `openspec/`、不得改 agent 定义）；③ **多 owner 并行实施**（否决：`CODEBUDDY.md §8` 明文禁止）；④ **apply 阶段再定、成文期不登记**（否决：规格门批准前须先消解归属缺口，否则 apply 无合法实现所有者；故如实登记为待确认项而非跳过）；⑤ 把文档或容器定义塞进 `openspec/` 规避归属（否决：职责错位、四件套不承载实施文件）。

**ADR 0002 / 跨平台确定性**：owner 边界是协作约定、不改代码与依赖图，不进权威状态 / 哈希 / 快照；即使后续同步 agent 定义，仍属治理文件变更、不影响 ADR 0002 冻结输入边界与 `w3-core` 零依赖。

**架构原则 / 分层依赖**：归属清晰是 SRP 在协作层的映射；不改分层依赖图、不引入新 crate 或新依赖（`openspec/config.yaml:42-48`）。

### D8 可选形态与默认值一律待拍板、不擅自扩范围

**决定**：`docker-compose.yml` 与 CI 镜像构建冒烟、基础镜像具体形态（builder / runtime 的发行版与标签）、默认 `player-count` / 是否默认带 `--melee`、`EXPOSE` 之外的端口策略、是否扩展 `tools/check_encoding.py` 覆盖 Dockerfile，用户均**未表态**，一律登记为「推荐 + 依据 + 代价 + 备选」或待确认项（`decision-memo.md` 待确认项），本轮四件套不把它们写成既定要求。spec 只锁定可观察行为（构建成功 / 上下文与镜像内容 / UDP 可达 / CLI 透传 / 门禁 / 零影响），实现细节归位到 `design.md` 与 `tasks.md`；参考缺口按 `UPSTREAM.md:122` 回到用户拍板、不臆造先例。

**备选（alternatives considered）**：① **默认纳入 `docker-compose.yml`**（推荐度低、待拍板：好处是一键起容器与端口映射；代价是新增根目录 YAML、扩大 owner 面且用户未表态；备选是只在文档写 `docker run`，`proposal.md` 明确不做）；② **把镜像构建冒烟加进 `.github/workflows/ci.yml`**（待拍板：好处是防 Dockerfile 腐化；代价是改 `tooling-owner` 的 CI 文件、触碰双平台矩阵且可能延长 CI；备选是仅本地 `docker build` 人工验收，`proposal.md` 明确不改 CI 矩阵）；③ **固定 builder/runtime 基础镜像标签**（待拍板：钉标签可复现但需维护升级，浮动标签方便但漂移；本轮只写「Rust stable + 最小 Linux 基础镜像」的行为口径）；④ **默认带 `--melee`**（待拍板：`main.rs:68-90` 显示 `--melee` 会改变人数语义与启动会话，不能替用户选；文档给两种用法即可）；⑤ 借本 change 改动 `tools/` 门禁或 ADR 正文（否决：超 Scope、引入第二个 owner、会触发规格解锁）。

**ADR 0002 / 跨平台确定性**：**零影响**。可选形态与默认值都是交付配置，不进权威状态 / 哈希 / 快照；无论拍板结果如何，跨平台确定性待验证项（macOS / ARM64 / 其它 rustc）不因本 change 变化、不声称达成。

**架构原则 / 分层依赖**：SRP / ISP —— 一个 change 只交付「容器化构建与运行 `w3-relay`」这一能力，不把 CI 集成、registry 发布、门禁脚本扩展混进同一改动；`w3-core` 不反向依赖上层、`tools/` 不被 crate 引用的分层不变。

### D9 整体边界、capability 归属与确定性验证适用性

**决定**：零 `w3-core` 权威状态改动、不进状态哈希 / 快照 / `first_difference()`、不 bump 三版本号、`golden hash` 不重取、不动资产、不新增第三方依赖、不改 ADR 0001 / 0002 / 0005 正文；以 `python tools/check_encoding.py` / `cargo fmt --all -- --check` / `cargo test --workspace` / `python tools/verify_all.py` / `openspec validate docker-linux-server-support` / `python tools/verify_all.py --fingerprint docker-linux-server-support` 保证整体不回归。**本 change 不涉确定性代码**：`CODEBUDDY.md §5` 形态①（涉及 `w3-core` 权威状态 / 帧序 / 命令排序 / 状态哈希 / 快照的新增或修改回归测试须「改坏验红」）与 `tests/determinism.rs` 反向验证任务**不适用**，`tasks.md` 不列该任务、不臆造内核改动；`cargo test --workspace` 由统一门禁覆盖零影响判据。capability 归属按 `openspec instructions proposal` 先核 `openspec list --specs` / `openspec show <id> --type spec --json --no-scenarios`：`ci-protoc-provisioning`（CI 固定版本 protoc 供应）、`linux-platform-backend`（winit x11 条件依赖）、`verification-cli`（`--fingerprint` 只读查询）、`cross-platform-determinism`（离线 golden hash 逐字节验证）四者边界均非「容器化 Linux 服务器交付」，故新增最小 capability `docker-linux-server-support`，不硬凑近重复 MODIFIED delta、不 `skip_specs`（本 change 有明确的 spec 级可观察行为，`openspec instructions specs`）。

**备选（alternatives considered）**：① 把需求塞进 `ci-protoc-provisioning` 或 `linux-platform-backend` 作 ADDED / MODIFIED（否决：造出近重复 / 错配 capability，违反 instructions 的「Choose a cohesive boundary」，且 MODIFIED 会触及归档历史 requirement）；② `skip_specs: true`（否决：instructions 只允许「no spec-level behavior change」时用，本 change 有构建 / 上下文与镜像内容 / UDP / CLI / 门禁等可观察行为）；③ 为「看起来更严谨」补一条 `tests/determinism.rs`「改坏验红」任务（否决：本 change 零内核改动、无新增 `w3-core` 回归测试，会把工具链自证冒充 §5 形态①，与 `CODEBUDDY.md §5` 口径冲突）；④ 借本 change 改主 spec / ADR 正文收口历史口径（否决：超 Scope、引入第二个 owner 并触发规格解锁，`CODEBUDDY.md §8`）。

**ADR 0002 / 跨平台确定性**：**零影响**。不新增权威状态（故无需进入状态哈希或由 `SNAPSHOT_VERSION` 定义的快照，`openspec/config.yaml:59`）、不改 `step()` / 命令排序 / 状态哈希编码；跨平台确定性待验证项不因本 change 变化、不声称达成。

**架构原则 / 分层依赖**：唯一状态所有者、只读参考不复制代码、显式失败、诚实边界（不把容器可运行冒充内核确定性验证、不改主 specs 的历史快照口径）。

## 参考项目对照

> 报告由 `reference-researcher` 只读核实、经 leader 转达（本会话，仓库文件外证据），在写本 `design.md` 之前完成；矩阵判定 **T1–T7 均不命中**（`docs/references/UPSTREAM.md:104-112`、`:118` 触发时机），`:118` 的强制委派触发条件不成立，但按 `openspec/config.yaml:67` 与 `CODEBUDDY.md §9` 仍落本节逐条登记判定与核实锚，`critic` 清单第 12 项复核。五项目只读、不复制代码（ADR 0001）；固定提交见 `UPSTREAM.md:11-15`。**据实登记无命中与参考缺口，不编造对照结论**。

**矩阵逐条判定（均无命中）**：

| 矩阵条目 / 项目 | 路径 | 借鉴 | 不借鉴（含许可证理由） | 许可证 | 锚 |
|---|---|---|---|---|---|
| T1 确定性内核 / 状态哈希 / 快照（`vera20k`） | `src/net/`、`services/relay-protocol/`、`docs/` | 无（本 change 无容器化对照可取） | 不改内核 / 哈希 / 快照、不 bump 三版本号；GPLv3 + Section 7 只在真复制代码时进入（ADR 0001） | GPLv3 + Section 7 | `docs/references/UPSTREAM.md:106,119`；`UPSTREAM.md:50` |
| T2 移动 / 寻路 / 帧阶段（`rts_kernel_cs`） | `docs/FRAMEWORK.md`、`docs/MOVEMENT.md`、`docs/NAVIGATION.md` | 无 | 不触及移动 / 寻路；其 `double` 路线本就不采用（ADR 0002）；MIT 但无代码复制 | MIT | `docs/references/UPSTREAM.md:107,119`；`UPSTREAM.md:52` |
| T3 WC3 数据格式 / SLK / 资产管线（`godot_warcraft3`） | `docs/data/`、`tools/slk-export/`、`tools/map-parse/` | 无 | 容器化交付不涉 SLK / 地图 / MDX 管线；其导出 JSON / PNG 属 MPQ 派生资产、MUST NOT 入库或进镜像（ADR 0001）；MIT 但无代码复制 | MIT | `docs/references/UPSTREAM.md:108,119`；`UPSTREAM.md:51,92` |
| T4 玩法语义 / JASS / 技能（`WarsmashModEngine`） | `jassparser/`、`fdfparser/`、`core/assets/abilityBehaviors/` | 无 | 非玩法 change、不引用 `R-x.y`；**AGPLv3 仅借鉴语义、禁止复制代码、不引 Java / LibGDX 依赖**（`openspec/config.yaml:67` 硬要求） | AGPLv3 | `docs/references/UPSTREAM.md:53,109,119`；`openspec/config.yaml:67` |
| T5 场景 / 相机 / HUD（`godot_warcraft3`） | `packages/`、`apps/game/`、`docs/design/game/` | 无 | 容器化交付与场景装配 / HUD 无关；MIT 但无代码复制 | MIT | `docs/references/UPSTREAM.md:110,119` |
| T6 网络传输 / UDP 可靠层 / relay（`vera20k`） | `src/net/`、`services/relay-protocol/` | 无 | 不改 W3N1 帧头 / relay / proto schema（ADR 0005）；容器只承接既有 `UdpTransport::bind` 语义；GPLv3 + Section 7 只在真复制代码时进入 | GPLv3 + Section 7 | `docs/references/UPSTREAM.md:111,119`；`crates/w3-relay/src/main.rs:97` |
| T7 通用 RTS 引擎架构 / 平台适配与跨平台逐字节验收方法论（`ConcordRTS`） | `src/core/determinism/RuntimeAuthorityHashPrimitives.h`、`src/network/lockstep/`、`README.md`、`API.md` | 无 | **T7 的「平台适配」指平台适配层私有实现与跨平台逐字节验收方法论，非容器化**；RA2/YR 专属格式 / 规则不作 WC3 事实来源、README 自述验收不作本项目已验证事实，不得据其声称 ADR 0002 已达成 | GPL-3.0-only（与本项目 GPLv3 同族） | `docs/references/UPSTREAM.md:35,37,112,114,119`；`docs/decisions/0002-determinism.md:104` |

**参考缺口（如实登记，不臆造）**：五个只读参考项目（`vera20k` / `godot_warcraft3` / `rts_kernel_cs` / `WarsmashModEngine` / `ConcordRTS`）**均无** `Dockerfile` / `docker-compose` / `.dockerignore` / devcontainer / `build-push-action` 等容器化配置 —— 于 `C:/open_rts` 检索 `dockerfile|docker-compose|docker build|containerd|devcontainer|build-push-action` 为 **0 命中**，Glob 只命中 "rocker" / "Blocker" / UI Container 类名等无关词缀；本轮只读复核五个项目根目录均无 `docker` / `devcontainer` / `containerd` 命名文件、各 `.github/` 下上述关键词亦 0 命中（本会话命令输出）。按 `UPSTREAM.md:122`「参考项目也没有答案」如实登记**参考缺口**、回到用户拍板、不臆造「借鉴某项目容器实践」、不把边界核实写成承重约束；`decision-memo.md` 承重约束若来自参考项目，锚 MUST 指向本矩阵条目或参考项目内可核验路径，本轮承重约束均来自本仓库文件 / 用户原话 / 命令输出，不来自参考项目。

**许可证与边界小结**：只读参考、不复制代码、不引入依赖，依赖图与产物不受影响；不触及 AGPLv3 / Section 7 / 资产派生，`ADR 0001:66-73` 四项复核点均未触发、**无需 ADR 0001 复核点重评**；`WarsmashModEngine` 仅借鉴语义、禁止复制代码为 `openspec/config.yaml:67` 硬要求。锚：`docs/decisions/0001-license.md:66-73`；`docs/references/UPSTREAM.md:11-15,53,96,109,114,119,122`；`openspec/config.yaml:62-67`；`decision-memo.md` C10 / 待确认项。

## Risks / Trade-offs

- [Risk] builder 内 protoc 版本漂移或找不到 protoc 导致 `prost-build` 失败 → Mitigation：D2 优先复用 `tools/setup_protoc.py` 的 31.1 常量与 `libprotoc 31.1` 校验、显式失败不静默降级；spec「protoc 版本口径自证」Scenario 给出可核验判据。
- [Risk] `.dockerignore` 漏排除本机 `config.toml` / `local_data/` / 资产后缀，把 MPQ 派生数据烤进镜像层 → Mitigation：D4 明确排除清单、spec 两个「上下文 / 镜像内容检查」Scenario、`python tools/verify_all.py::asset_scan()` 与 `git ls-files` 复核；真容器人工验收不标通过。
- [Risk] 容器内沿用缺省 `127.0.0.1:9000` 或只映射 TCP，宿主机连不上 → Mitigation：D3 默认显式 `0.0.0.0:9000` + `9000/udp`、文档写 `-p 9000:9000/udp`；spec「UDP 端口映射后宿主机可达」/「缺省回环地址不适用」成对可核验。
- [Risk] 把「容器内可运行」误当 ADR 0002 模拟内核跨平台确定性已达成 → Mitigation：Decisions 导语与 D1 / D2 / D9 明确限定为 ADR 0005 §3 工具链一致性；不 bump 三版本号、不重取 golden hash、不声称 macOS / ARM64 / 其它 rustc 已验证。
- [Risk] 根目录容器定义文件的 owner 归属缺口未消解、或 apply 阶段多 owner 混合作业 → Mitigation：D7 如实登记缺口与建议、列入 `decision-memo.md` 待确认项；`tasks.md` 按组串行、每批次单一 owner、成文期不改 agent 定义。
- [Risk] 可选形态（compose / CI 冒烟 / 基础镜像标签 / 默认参数）被当成已拍板而擅自扩范围 → Mitigation：D8 逐项列「推荐 + 依据 + 代价 + 备选」，proposal 明确不做、待确认项供人拍板，规格门 `status: pending` 在人拍板前 fail-closed。
- [Risk] `Dockerfile` / `.dockerignore` 不受 `tools/check_encoding.py` 自动覆盖而出现 BOM / CRLF / 行尾空格 → Mitigation：D6 说清语法与编码边界、实施期人工核对（`.gitattributes` 索引层强制 LF），`tasks.md` 门禁组明确该人工核对项；是否扩展脚本覆盖属待确认项、不擅自扩范围。
- [Risk] 参考缺口被误填成「已有先例」或凑 T7 命中 → Mitigation：「## 参考项目对照」据实登记无 T1–T7 命中与 0 命中检索、由 `critic` 第 12 项复核；若改判命中须补报告并回到用户拍板。
- [Risk] `spec_gate_check()` 对 `status: pending` 报 `invalid spec gate status 'pending'` 被误当失败去 self-approve / 写「## 省略说明」 → Mitigation：`decision-memo.md` C9 / 待确认项与 D8 如实登记为**预期 fail-closed 待拍板信号**（`tools/verify_all.py:237-239`），不绕过、不填 `approved` / 指纹 / `approved_by` / `date`（p13 C11 先例）。

## Migration Plan

1. 由用户拍板消解待确认项（镜像形态 / 默认值 / compose / CI 冒烟 / owner 归属缺口 / 参考缺口）后，按 `CODEBUDDY.md §8` / §9 由 `critic` 出规格门报告、人拍板批准并由 `spec-steward` 回填 `status: approved` + 四件套指纹；此后规格锁定。
2. apply 阶段按 `tasks.md` 分组**串行批次**、每批次单一 owner 落地根目录 `Dockerfile` / `.dockerignore`（D1 / D2 / D3 / D4）、README / CONTRIBUTING Docker 小节（D5）、编码与门禁自证（D6 / D9）；执行 `python tools/verify_all.py --fingerprint docker-linux-server-support` 核对指纹未失配。
3. 完成判据：`python tools/check_encoding.py` / `cargo fmt --all -- --check` / `cargo test --workspace` / `python tools/verify_all.py` / `openspec validate docker-linux-server-support` 通过、三版本号仍 19、golden hash 与改动前 HEAD 基线一致且不重取、`git diff -- crates/w3-core/` 为空、本地中文提交（`CODEBUDDY.md §3`）。
4. 真容器人工清单（`docker build` / `docker run` / UDP 映射 / CLI 透传 / 上下文与镜像内容检查）按 `tasks.md` 如实标「待人工验收」，不冒充通过；本地中文提交后由人工 push → CI 在 Windows / Linux 双平台跑 `python tools/verify_all.py` → `/opsx:archive`；归档前由 `spec-steward` 复核主 `openspec/specs/` 只新增 `docker-linux-server-support/spec.md`、既有主 spec 零变化（`CODEBUDDY.md §4` / §9）。
5. 回滚：删除 `Dockerfile` / `.dockerignore` 与文档小节即可；无运行时迁移、无权威状态 / 快照 / 版本号变更，故**无确定性回滚面**（ADR 0002）。人工项一律不标通过。

## Open Questions

> 以下均为供用户 / leader 拍板的方向项，已在 `decision-memo.md`「待确认项」与 D8 给出「推荐 + 依据 + 代价 + 备选」；本轮**不臆造为已定案**，规格门 `status: pending` 在人拍板前 fail-closed，apply 是后续独立会话。若拍板结果改变 specs / 方案 / 任务分解，MUST 按 `CODEBUDDY.md §8` 同步回查四件套并重走规格门，不由实现方自行放行。

- **镜像形态与基础镜像标签**：builder / runtime 的具体发行版与标签、最小镜像是否需额外运行前提（D1 / D3 / D8）。
- **默认参数与端口策略**：是否默认带 `--melee`、默认 `player-count`、`EXPOSE` 之外端口策略（D3 / D8）。
- **protoc 供应形态**：builder 内复用 `tools/setup_protoc.py` 还是等价的 31.1 固定版本校验，`GITHUB_PATH` 在容器内以 PATH / `PROTOC` 承接（D2）。
- **可选 `docker-compose.yml` 与 CI 镜像构建冒烟**：是否纳入本 change（D8，`proposal.md` 明确不做）。
- **owner 归属缺口**：根目录容器定义文件不在 `tooling-owner` 明文可写范围（`.codebuddy/agents/tooling-owner.md:17`），由用户 / leader 拍板归属；apply 按组串行满足「一个 change 一个 owner」（D7）。
- **`tools/check_encoding.py` 是否扩展覆盖 Dockerfile / .dockerignore**：当前不自动覆盖、实施期人工核对（D6）。
- **参考缺口**：五项目无容器化先例，按 `UPSTREAM.md:122` 如实登记、回到用户拍板、不臆造（「## 参考项目对照」）。
- **规格门批准记录回填**：`status: pending`，`fingerprint` / `approved_by` / `date` / `critic` 报告由用户拍板后由 `spec-steward` 回填，本轮一律不填（C9 / `decision-memo.md`）。
