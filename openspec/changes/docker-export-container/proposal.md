# Proposal

## Why

用户 2026-12-10 依次要求「同步到本机的 virtualbox 的 Debian 虚拟机上测试 docker 功能，ip 是 192.168.56.12」→「能在 Debian 虚拟机里测试一下使用 Docker 来重新导出 war3 资源是否正常吗」→「先在虚拟机跑全量资产导出」→「现在提「导出器容器化」的新 OpenSpec change」（本会话用户原话 / leader 转达，仓库文件外证据 / 人工确认项，见 `decision-memo.md` C1 / P1）：已在 Debian 12 VM 上以一次性临时 Dockerfile 验证「用 Docker 编译并运行自研导出器 `w3-export`」可行，且全量资产导出与本机基准逐类一致（本会话命令输出，见 `decision-memo.md` C2）。本 change 把这条已验证可行的交付路径**正式纳入仓库交付**，使 Linux 新机器无需重复安装 Rust stable 工具链即可编译、运行离线导出器；只做容器化构建与运行交付，不改导出器行为本身。除此之外用户**未**就镜像形态、卷挂载约定、CI 集成、是否改现有 `Dockerfile` 表态，不拿沉默当授权（`decision-memo.md` 待确认项）。

## What Changes

- 新增根目录 `Dockerfile.export`（独立多阶段）：builder 用 `rust:slim-bookworm` + `RUSTUP_TOOLCHAIN=stable` 执行 `cargo build --release -p w3-export`；runtime 用 `debian:bookworm-slim` 只拷 `w3-export` 二进制、`ENTRYPOINT ["w3-export"]`（`design.md` D1）。`crates/w3-export/Cargo.toml:16-19` 不依赖 `w3-net` / `protoc`，builder 无需 protoc 31.1 供应逻辑。
- 复用现有 `.dockerignore` 保证构建上下文零资产；镜像与上下文 MUST NOT 含 MPQ / 派生资产 / `config.toml` / `local_data/` / 密钥 / 宿主机绝对路径（`design.md` D2 / D3）。
- 文档增补可照抄命令：一条 `docker build -f Dockerfile.export -t w3-export .` 与 defs / map / assets 三类 `docker run`（`-v <本机 MPQ 目录>:/mpq:ro -v <本机输出目录>:/out`，参数与 `w3-export` CLI 一致）（`design.md` D5）。
- 明确卷挂载约定：MPQ 只读卷、产物可写卷、不写死宿主机绝对路径、产物不入库、不发布 registry（`design.md` D3）。
- **明确不纳入（不擅自扩范围）**：不改 Rust 源码 / `crates/**`、不改导出实现 / 格式语义 / schema / 解析、不改 CI 双平台矩阵、不发布镜像到 registry、不引入平台专属脚本文件（`.ps1` / `.sh` / `.bat` / `.cmd`）、不新增依赖；可选 `docker-compose.yml`、CI 镜像构建冒烟、是否改为「单 `Dockerfile` 多 target」仅列为备选 / 待确认项（`design.md` D8、`decision-memo.md` 待确认项）。
- **治理缺口如实登记**：`tooling-owner` 现明文可写范围是根目录 `Dockerfile` / `.dockerignore` / `docker-compose*.yml`（`.codebuddy/agents/tooling-owner.md:17`、`CODEBUDDY.md §9`）；采用 `Dockerfile.export` 需把 `Dockerfile*` 纳入范围，属 agent 定义 / §9 治理改动，成文期不改 agent 定义、由 leader 在 apply 前同步（`design.md` D7、`decision-memo.md` 待确认项）。
- **BREAKING**：无。仅新增容器化交付文件与文档小节，不改运行时 API / 网络协议 / 快照版本 / 玩法 / 导出产物格式；无需 schema 或产物迁移。

## Capabilities

### New Capabilities

- `docker-export-container`: 定义以容器镜像构建并运行离线 `w3-export` 导出器的交付契约 —— 独立多阶段镜像只承接二进制、构建上下文与最终镜像的零资产边界、MPQ 只读卷与产物可写卷的运行时约定、CLI 参数透传与显式失败语义、文档可照抄命令与统一门禁，以及「不改 Rust 导出实现 / 不改 CI 双平台矩阵 / 不发布 registry / 零确定性影响」的红线（ADR 0001 / ADR 0002）。

**新增 capability 的依据**：按 `openspec instructions proposal` 先跑 `openspec list --specs`（39 个主 capability），再以 `openspec show <id> --type spec --json --no-scenarios` 核对最相关既有 capability —— `native-asset-export`（10 requirements，只定义纯字节 MPQ 解包、全套格式与 YAML、`local_data/` 零资产边界、golden hash 与 `w3-export` 分层；本 change 不改其任一 requirement）、`content-import`（5，只定义本机导出 YAML 的内容读取契约）、`ci-protoc-provisioning`（4，只定义 CI 双平台供应 protoc 31.1）、`cross-platform-determinism`（8，只定义离线 golden hash 逐字节验收）、`verification-cli`（2，只定义 `--fingerprint` 只读查询）。`docker-linux-server-support` 是**尚未归档的 active change**（`openspec list --specs` 无此主 spec），其 delta 边界是 `w3-relay` 服务器容器化（UDP 9000 / protoc 31.1 / ENTRYPOINT 参数），与导出器容器化是不同可观察行为。以上内聚边界均非「容器化导出交付」，塞进任一者会造出近重复 / 错配 capability（instructions 的「Choose a cohesive boundary」），故新增一个最小 capability；不硬凑 MODIFIED `native-asset-export` delta、不 `skip_specs`（本 change 有明确的 spec 级可观察行为）。成文期 `git diff -- openspec/specs/` 为空。

### Modified Capabilities

<!-- 无。本 change 不改动任何既有主 spec 的 requirement（含 native-asset-export 的导出格式语义）；archive 时主 specs 只新增 docker-export-container/spec.md，归档前由 spec-steward 复核（CODEBUDDY.md §8）。 -->

## Impact

- **ADR / 阶段**：引用 ADR 0001（`docs/decisions/0001-license.md`，资产 / 法律零影响）、ADR 0002（`docs/decisions/0002-determinism.md`，确定性契约零影响）、ADR 0003（`docs/decisions/0003-scope.md`，范围与分期）；三项 ADR 正文均不改；ADR 记「为什么决定」、spec 记「系统该做什么」（`CODEBUDDY.md §8`，spec delta 引用 ADR 编号）。按 `openspec/config.yaml:52` 的 P0–P5 阶段口径：P0–P6 路线图已全部实施并归档（`CODEBUDDY.md §1`），本 change 属路线图之后的**构建 / 交付工具链维护**，不对应 P0–P5 任一分期、不新增玩法范围、不改 ADR 分期结论。
- **确定性契约零影响（ADR 0002 / §5）**：容器化只改构建与运行交付方式，不进权威状态 / FNV-1a 状态哈希 / 由 `SNAPSHOT_VERSION` 定义的快照、不改帧序 / 命令排序 / 状态哈希编码、不新增权威状态字段（故无需声明进入状态哈希或快照，`openspec/config.yaml:59`）、不 bump 三版本号（当前核对值 19：`crates/w3-core/src/snapshot.rs:159-160`、`crates/w3-net/src/packet.rs:97`）、`git diff -- crates/w3-core/` 为空、`Cargo.lock` 不变。MUST NOT 据本 change 声称「模拟内核跨平台确定性已达成」：ADR 0002 复核记录（`docs/decisions/0002-determinism.md:104`）仅 Windows 11 与 Debian 12 x86_64 / rustc 1.99.1 通过离线 golden hash 逐字节比对，macOS / 其它 CPU 架构（ARM64 等）/ 其它 rustc 版本仍属待验证项（`CODEBUDDY.md §5`）。`openspec/config.yaml:59` 与 `CODEBUDDY.md §5` 的「当前 12」为历史口径，本轮不改、不冒充已同步。本 change 不涉确定性代码，故 `CODEBUDDY.md §5` 形态①「改坏验红」与 `tests/determinism.rs` 反向验证任务不适用（依据见 `design.md` D9 与 `tasks.md` 顶部说明）。
- **资产与法律零影响（ADR 0001 / `CODEBUDDY.md §6`）**：构建上下文与最终镜像 MUST NOT 含任何 MPQ / 派生 YAML / PNG / GLB / 音效 / `config.toml` / `local_data/` / 密钥 / 宿主机绝对路径（`.gitignore:15,26-52,72`、`.dockerignore:9-41`、`docs/references/UPSTREAM.md:92,96`）；MPQ 与产物只经运行时卷由玩家本机合法客户端提供（同一用户自有设备间复制不是对第三方分发，`openspec/specs/native-asset-export/spec.md:38-40`）；无新增第三方依赖、`Cargo.lock` / `NOTICE.md` 不变；`docs/decisions/0001-license.md:66-73` 四项复核点均未触发、无需复核点重评；无代码复制、无许可证变更。
- **非玩法 change**：不触及单位 / 建筑 / 技能 / 联机 / 回放行为，不引用 `docs/references/WC3-MELEE-RULES.md` 的 `R-x.y` 规则编号、不落 1.0 范围 S1–S6（依据 `openspec/config.yaml:54,60,66,72` 与 `CODEBUDDY.md §9`「WC3 业务规则基线」）；`decision-memo.md`「## 规则文档同步」写「不适用 + 依据」，`tasks.md` 不含玩法规则文档同步核对任务。
- **工具脚本跨平台边界（`CODEBUDDY.md §2`）**：`Dockerfile.export` 是 Docker 语法、`.dockerignore` 是纯文本排除清单，均非 `.ps1` / `.sh` / `.bat` / `.cmd` 平台专属脚本文件；`tools/check_encoding.py` 当前不自动覆盖无后缀 / 点文件名（上一轮 `design.md` D6 诚实边界），实施期人工字节级核对，所有文本 UTF-8 无 BOM / LF / 末尾换行 / 无行尾空格（`.gitattributes` 索引层强制 LF）。边界详见 `design.md` D6。
- **参考对照**：`docs/references/UPSTREAM.md:104-122` 矩阵 **T3 边界命中**（按运行 / 合规边界命中、按格式语义不命中；`:108` T3 路径含 `PIPELINE.md` / `ASSET_LANES.md` / `tools/`，`:118` 凡涉及即须先出报告，`:96` 工具入库、资产留本机，`:114` T3 MUST NOT 以 `ConcordRTS` 为参考）；T1 / T2 / T4 / T5 / T6 / T7 均不命中（T7 的「平台适配」指内核适配层与逐字节验收方法论、非容器交付，锚 `:112,:37,:35`）。`reference-researcher` 已在写 `design.md` 之前出只读「参考对照报告」（本会话，仓库文件外证据），五个参考项目无「镜像零资产 + 卷挂载」先例属**参考缺口**（`:122` 如实登记、回到用户拍板、不臆造）。`design.md`「## 参考项目对照」逐条登记判定、借鉴 / 不借鉴、许可证与可核验锚；`decision-memo.md` 承重约束若来自参考项目，锚指向矩阵条目或参考项目内路径。
- **owner / 可写范围**：本轮只成文，`spec-steward` 仅写 `openspec/changes/docker-export-container/**`；apply 阶段根目录 `Dockerfile.export` / `.dockerignore` 归 `tooling-owner`、文档归 `docs-owner`、`openspec/` 归 `spec-steward`，按组串行、每批次单一 owner（`tasks.md`）。`Dockerfile.export` 别名未进入 `.codebuddy/agents/tooling-owner.md:17` 与 `CODEBUDDY.md §9` 的明文范围，属**治理缺口**如实登记为待确认项 / apply 前由 leader 同步，不臆造已指定 owner、不自行改 agent 定义（`design.md` D7）。
