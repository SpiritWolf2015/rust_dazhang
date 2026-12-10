# Proposal

## Why

用户 2026-12-10 明确拍板「新建change，添加本项目的Docker支持，这样可以更方便的在Linux上编译、运行服务器程序」（本会话用户消息 / leader 转达，仓库文件外证据 / 人工确认项，见 `decision-memo.md` P1 / C1）：现有 `w3-relay` 只能在已配好 Rust stable、`protoc 31.1`、`prost-build` 的宿主上直接 `cargo run`（`crates/w3-relay/src/main.rs:3-6,93-97`），Linux 新机器要重复装工具链；把构建与运行收进容器镜像后，一条 `docker build` 产出服务器镜像、一条 `docker run` 即可起 relay。本 change 只做**容器化构建与运行交付**，不改服务器程序行为本身。除此之外用户未就镜像形态、CI 集成、参数默认值等表态，不拿沉默当授权（`decision-memo.md` 待确认项）。

## What Changes

- 新增多阶段 `Dockerfile`：builder 阶段用 Rust stable + 固定 31.1 的 protoc（优先复用 `tools/setup_protoc.py`），执行 `cargo build --release -p w3-relay`；runtime 阶段用最小 Linux 基础镜像、只拷 `w3-relay` 二进制，默认绑 `0.0.0.0:9000`、暴露 UDP 9000，`ENTRYPOINT` 参数与现有 CLI 兼容（`design.md` D1 / D3）。
- 新增 `.dockerignore`：排除 `target/`、`.git/`、`local_data/`、`config.toml` 与 `.gitignore:26-52` 的禁入后缀；构建上下文与最终镜像 MUST NOT 含任何 MPQ 派生数据 / `config.toml` / `local_data/` / 密钥 / 本机绝对路径（`design.md` D4）。
- 在 README / CONTRIBUTING 增补 Docker 小节：含 `docker build`、`docker run` 的 UDP 端口映射与 `--melee` 用法，命令可照抄执行（`design.md` D5）。
- **明确不纳入（不擅自扩范围）**：不改 Rust 源码、不改 CI 双平台矩阵、不发布镜像到 registry、不把任何资产或本机路径打进镜像、不引入平台专属脚本文件（`.ps1` / `.sh` / `.bat` / `.cmd`）；可选 `docker-compose.yml` 与 CI 镜像构建冒烟仅列为待确认项 / 备选（`design.md` D8、`decision-memo.md` 待确认项）。
- **BREAKING**：无。仅新增容器化交付文件与文档小节，不改运行时 API / 网络协议 / 快照版本 / 玩法；无需 schema 或产物迁移。

## Capabilities

### New Capabilities

- `docker-linux-server-support`: 定义容器化构建与运行 `w3-relay` 服务器的行为契约 —— 多阶段镜像与固定 31.1 protoc、构建上下文与最终镜像的零资产边界、容器内 UDP 监听与端口映射、CLI 参数兼容与 ENTRYPOINT 透传、文档与统一门禁，以及「不改 Rust 源码 / 不改 CI 双平台矩阵 / 不发布 registry / 零确定性影响」的红线（ADR 0001 / ADR 0002 / ADR 0005）。

**新增 capability 的依据**：按 `openspec instructions proposal` 先跑 `openspec list --specs`，再以 `openspec show <id> --type spec --json --no-scenarios` 核对最相关既有 capability —— `ci-protoc-provisioning`（4 requirements，只定义 CI 双平台供应 protoc 31.1）、`linux-platform-backend`（7 requirements，只定义 winit x11 条件依赖）、`verification-cli`（2 requirements，只定义 `--fingerprint` 只读查询）、`cross-platform-determinism`（8 requirements，只定义离线 golden hash 逐字节验证）。四者内聚边界均非「容器化 Linux 服务器交付」，塞进任一者会造出近重复 / 错配 capability（instructions 的「Choose a cohesive boundary」），故按本轮建议新增一个最小 capability，不硬凑 MODIFIED delta、不 `skip_specs`（本 change 有明确的 spec 级可观察行为）。

### Modified Capabilities

<!-- 无。本 change 不改动任何既有主 spec 的 requirement；成文期 `git diff -- openspec/specs/` 为空。archive 时主 specs 只新增 docker-linux-server-support/spec.md，归档前由 spec-steward 复核（CODEBUDDY.md §8）。 -->

## Impact

- **ADR / 阶段**：以 ADR 0005（`docs/decisions/0005-protobuf-payload.md:41` §3「锁定 `prost` / `prost-build` 版本…代码生成结果在 CI 的 Windows / Linux 双平台必须字节一致」）为构建期同版本 protoc 口径依据；ADR 0001（`docs/decisions/0001-license.md`）声明资产与法律零影响、ADR 0002（`docs/decisions/0002-determinism.md`）声明确定性契约零影响，三项 ADR 正文均不改；ADR 记「为什么决定」、spec 记「系统该做什么」（`CODEBUDDY.md §8`）。按 `openspec/config.yaml:52` 的 P0–P5 阶段口径：P0–P6 路线图已全部实施并归档（`CODEBUDDY.md §1`），本 change 属路线图之后的**构建 / 交付工具链维护**，不对应 P0–P5 任一分期、不新增玩法范围、不改 ADR 分期结论。
- **确定性契约零影响（ADR 0002）**：容器化只改构建与运行交付方式，不进权威状态 / FNV-1a 状态哈希 / 由 `SNAPSHOT_VERSION` 定义的快照、不改帧序 / 命令排序 / 状态哈希编码、不新增权威状态字段（故无需声明进入状态哈希或快照，`openspec/config.yaml:59`）、不 bump 三版本号、`git diff -- crates/w3-core/` 为空。MUST NOT 据本 change 声称「模拟内核跨平台确定性已达成」：ADR 0002 复核记录（`docs/decisions/0002-determinism.md:104` 及复核小节）仅 Windows 11 与 Debian 12 x86_64 / rustc 1.99.1 通过离线 golden hash 逐字节比对，macOS、其它 CPU 架构（ARM64 等）与其它 rustc 版本仍属待验证项（`CODEBUDDY.md §5`）。本 change 不涉确定性代码，故 `CODEBUDDY.md §5` 形态①「改坏验红」与 `tests/determinism.rs` 反向验证任务不适用（依据见 `design.md` D9 与 `tasks.md` 顶部说明）。
- **资产与法律零影响（ADR 0001）**：构建上下文与最终镜像 MUST NOT 含任何 MPQ 派生数据 / `config.toml` / `local_data/` / 密钥（`.gitignore:15,26-52,72`、`config.toml.example:1-12`）；relay 不读 `config.toml`、不需任何导出数据（`tools/dazhang.py:35-36`、`crates/w3-relay/src/main.rs:93-97`）；无 MPQ 派生 JSON / PNG / GLB / 音效入库，无新增第三方 Rust 依赖、`Cargo.lock` / `NOTICE.md` 不变；`ADR 0001:66-73` 四项复核点均未触发、无需复核点重评；无代码复制、无许可证变更。
- **非玩法 change**：不触及单位 / 建筑 / 技能 / 联机 / 回放行为，不引用 `docs/references/WC3-MELEE-RULES.md` 的 `R-x.y` 规则编号、不落 1.0 范围 S1–S6（依据 `openspec/config.yaml:54,60,66,72` 与 `CODEBUDDY.md §9`「WC3 业务规则基线」）；`decision-memo.md`「## 规则文档同步」写「不适用 + 依据」。
- **工具脚本跨平台边界（`CODEBUDDY.md §2`）**：`Dockerfile` 是 Docker 语法、`docker-compose.yml`（若拍板纳入）是 YAML，均非平台专属 shell 脚本文件；不写 `.ps1` / `.sh` / `.bat` / `.cmd`，`tools/check_source_conventions.py:31` 的 `BANNED_SCRIPT_SUFFIXES` 不命中；所有文本 UTF-8 无 BOM / LF（`.gitattributes` `* text=auto eol=lf`）。边界详见 `design.md` D6。
- **参考对照**：`docs/references/UPSTREAM.md:104-112` 矩阵 **T1–T7 均不命中**（T7 的「平台适配」指 `ConcordRTS` 平台适配层私有实现与跨平台逐字节验收方法论、非容器化，锚 `:112` / `:37`），`:118` 强制委派触发条件不成立；五个只读参考项目无 Dockerfile / compose / `.dockerignore` / devcontainer / build-push-action 等容器化配置，属**参考缺口**（`UPSTREAM.md:122` 如实登记、回到用户拍板、不臆造锚）。`design.md`「## 参考项目对照」逐条登记判定与核实锚。
- **owner / 可写范围**：本轮只成文，`spec-steward` 仅写 `openspec/changes/docker-linux-server-support/**`；apply 阶段根目录 `Dockerfile` / `.dockerignore` / compose 与文档分属不同 owner 文件（分工见 `tasks.md`），但 `.codebuddy/agents/tooling-owner.md:17` 明写「不得修改 … 根配置」，故**根目录文件归属缺口如实登记为待确认项、需用户 / leader 拍板**，不臆造已指定 owner、不自行改 agent 定义（`design.md` D7 / `decision-memo.md` 待确认项）。
