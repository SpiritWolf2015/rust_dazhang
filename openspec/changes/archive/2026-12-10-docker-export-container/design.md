# Design

## Context

现状与动机见 `proposal.md` / `## Why`。仓库内可打开锚：`Dockerfile:1-34`（现有 `w3-relay` 多阶段镜像：builder `rust:slim-trixie` + `python3` / `ca-certificates` + `RUSTUP_TOOLCHAIN=stable` + `tools/setup_protoc.py` 锁 protoc 31.1，runtime `debian:trixie-slim` 只拷二进制、`EXPOSE 9000/udp`、`ENTRYPOINT ["w3-relay"]`、`CMD ["0.0.0.0:9000","2"]`）、`.dockerignore:1-72`（排除 `target/` / `.git/` / `local_data/` / `config.toml` / 禁入资产后缀 / 密钥 / `*.md` / `.github/` / `docs/` / `openspec/`）、`README.md:115-138` 与 `CONTRIBUTING.md:42-46`（现有 relay 容器小节）、`crates/w3-export/Cargo.toml:12-19`（`[[bin]] w3-export`，依赖仅 `flate2` / `crc32fast`，不依赖 `w3-net` / protoc）、`crates/w3-export/src/main.rs:1-20,31-99,102-214`（CLI 六种用法；`:146-166` 资产失败项逐条列出并显式非零退出）、`openspec/specs/native-asset-export/spec.md:10-12,14-17,24-26,28-36,38-40,42-50,66-68,89-91,127,131-136`（导出格式语义、`local_data/` 零资产、离线工具零确定性影响、`w3-export` 分层、产物重新导出与 VM / Windows 两端闭环验收）、`config.toml.example:9-12,43-54`（`--defs-dir` / `--map-dir` / `--mpq` 命令口径）、`tools/dazhang.py:263-300`（`export` 子命令按 defs→map 顺序转发 `cargo run -p w3-export --`）、`.gitignore:15,26-52,72`、`docs/references/UPSTREAM.md:92,96,104-122`、`.codebuddy/agents/tooling-owner.md:3,13,17,24,37`。（2026-12-10 用户拍板基础镜像升级与规格解锁：两个 Dockerfile 的基础镜像同步升级为 Debian 13 trixie，上述 `Dockerfile:1-34` 锚的镜像名按升级后口径登记，`rust:slim-trixie` / `debian:trixie-slim` 与其余三份一致；升级实施由 tooling-owner 后续批次做、本轮不改根目录文件，升级决策见 D10、trixie 侧实证见 `decision-memo.md`「## 基础镜像升级与规格解锁（2026-12-10）」；升级前的 bookworm 时点证据见下段 VM 验证结果与 C2 / C3 / P2 括注，如实保留、不改写历史。）

**VM 验证结果（仓库文件外证据 / 本会话命令输出，不冒充仓库内锚）**：在 192.168.56.12 的 Debian 12（Docker 29.5.3）用一次性临时 Dockerfile（VM 侧临时目录，**不进仓库**）构建 `w3-export:test`（`rust:slim-bookworm` 编译 `cargo build --release -p w3-export` → `debian:bookworm-slim` 只拷 1.02MB 二进制，镜像 28.7MB、无 `/mpq` / `/out` / `/build` / `config.toml`）。以只读 MPQ 卷 + 可写产物卷挂载 4 个 MPQ 实测：`--list` 10682 文件名、`--verify-pkware ok=0 failed=0`；18 张表与本机 `local_data/tables` 文件名 / 大小 / 5 张关键表 sha256 逐字节一致；一张 `.w3x` 地图导出 5 个 YAML（16641 顶点 / 115 单位 / 2255 装饰物）；限定范围资产 66 个 `failed=0`。全量导出（4 个 MPQ 按优先级合并、不带 `--include`）72s、`exported=16001 failed=1`、19265 文件 / 1.1G，textures 6380 / models 6528 / audio 6357 与本机基准逐类一致，大小写归一化后三类文件名清单 sha256 一致、抽样 PNG 内容 sha256 一致；唯一失败项 `Units/Undead/Ghoul/GhoulWarcry1.wav`（`adpcm initial sample truncated`），本机基准同样缺该文件，属 `w3-export` 既有 ADPCM 解析缺口、与容器化无关，`exit=1` 是显式失败设计。镜像内唯一 PNG 为 Debian 系统 logo（非游戏资产）；产物留 VM 侧输出目录、未回传未入库；测试容器已清理；本机仓库零改动、指纹 `68fbaa6c…` 未变。逐条证据锚见 `decision-memo.md` C2。（该证据为升级前时点：基础镜像已按用户 2026-12-10 拍板升级为 trixie，trixie 侧实证见 `decision-memo.md` 新增小节「## 基础镜像升级与规格解锁（2026-12-10）」；本段 bookworm 时点记录如实保留、不改写历史。）

参考对照报告由 `reference-researcher` 只读核实、经 leader 转达（本会话，仓库文件外证据），在写本 `design.md` 之前完成；矩阵判定 **T3 边界命中**（按运行 / 合规边界命中、按格式语义不命中），T1 / T2 / T4 / T5 / T6 / T7 均不命中（`docs/references/UPSTREAM.md:104-122`、`:118` 触发时机）。逐条判定、借鉴 / 不借鉴、许可证与参考缺口见「## 参考项目对照」。仓库内已有交付先例（`Dockerfile:1-34`、`.dockerignore:9-41`、`openspec/changes/docker-linux-server-support/design.md:124-140`）**不得冒充参考项目结论**；该 change 判 T1–T7 全不命中，与本次 T3 边界命中不矛盾。

本 change 为**非玩法 / 构建与交付工具链** change：不引用 `docs/references/WC3-MELEE-RULES.md` 的规则编号、不落 1.0 范围 S1–S6（`openspec/config.yaml:54,60,66,72`、`CODEBUDDY.md §9`）。引用 ADR 0001（资产 / 法律零影响）、ADR 0002（确定性契约零影响）、ADR 0003（范围与分期），均不改 ADR 正文（ADR 记「为什么决定」、spec 记「系统该做什么」，`CODEBUDDY.md §8`）。阶段按 `openspec/config.yaml:52` 的 P0–P5 口径：P0–P6 已归档（`CODEBUDDY.md §1`），本 change 属路线图之后的构建 / 交付工具链维护，不对应 P0–P5 任一分期。

> 成文期边界：本轮只产出四件套与 `decision-memo.md`、不实施任何代码 / 配置；`## 规格门` 为 `status: pending`，批准由人拍板（AI 不 self-approve）。镜像形态 / 卷挂载约定 / CI 集成 / 是否改现有 `Dockerfile` 等用户未表态项一律为「推荐 + 依据 + 代价 + 备选」或待确认项，不拿沉默当授权。

## Goals / Non-Goals

**Goals:**

- 以独立多阶段 `Dockerfile.export` 在 Linux 上一条 `docker build -f Dockerfile.export -t w3-export .` 完成 `w3-export` 的 release 构建，runtime 只承接二进制、`ENTRYPOINT ["w3-export"]`，免去宿主重复安装 Rust stable 工具链。
- 复用 `.dockerignore` 保证构建上下文与最终镜像零资产、零密钥、零宿主机绝对路径（ADR 0001）；MPQ 只读卷与产物可写卷由运行时提供，产物不入库、不发布 registry。
- 文档给出一条 build 与 defs / map / assets 三类 `docker run` 的可照抄命令，参数与既有 CLI 一致、不重定义导出格式语义。
- 守住 ADR 0002 确定性契约零影响（不新增权威状态、不进状态哈希 / 由 `SNAPSHOT_VERSION` 定义的快照、不 bump 三版本号），遵守 `CODEBUDDY.md §2` 跨平台工具脚本体例与 UTF-8 无 BOM / LF 基线；如实登记参考缺口与 owner 治理缺口。

**Non-Goals:**

- 不改 Rust 源码 / `crates/**`、不改导出实现 / 格式语义 / schema / 解析、不改 `Cargo.lock` / `Cargo.toml` / `rust-toolchain.toml` / `NOTICE.md` / ADR 正文、不改主 `openspec/specs/**`。
- 不改 `.github/workflows/ci.yml` 的双平台矩阵与 `python tools/verify_all.py` 统一门禁入口；不发布镜像到 registry；不新增第三方依赖。
- 不改现有 `Dockerfile`（`w3-relay` 服务器镜像）的 protoc 31.1 / UDP 9000 / `ENTRYPOINT` 口径；不把 MPQ / 派生 YAML / PNG / GLB / 音效 / `config.toml` / `local_data/` / 密钥 / 本机绝对路径打进构建上下文或镜像层。
- 不写 `.ps1` / `.sh` / `.bat` / `.cmd` 等平台专属脚本文件；可选 `docker-compose.yml`、CI 镜像构建冒烟、「单 `Dockerfile` 多 target」不擅自纳入（待确认项，D8）。
- 不在成文期实施代码、不改 agent 定义 / `CODEBUDDY.md §9`、不自填 `status: approved`、不写「## 省略说明」规避规格门、不 `push` / `fetch` / `pull` / `clone` / `archive`。

## Decisions

> 每个决策列被否备选（alternatives considered）并关联 ADR 0002，说明对跨平台确定性的影响与分层依赖。统一口径：本 change 改的是**构建与运行交付方式**，`Dockerfile.export` / `.dockerignore` / 文档都不进权威状态 / FNV-1a 状态哈希 / 由 `SNAPSHOT_VERSION` 定义的快照；VM 侧「容器内全量导出与本机基准逐类一致」是**离线导出器的字节一致性证据**（`native-asset-export` 的既有验收面），MUST NOT 据此声称 ADR 0002 的模拟内核跨平台确定性已达成（复核记录仅 Windows 11 与 Debian 12 x86_64 / rustc 1.99.1 通过离线 golden hash 逐字节比对，macOS / 其它 CPU 架构 / 其它 rustc 仍待验证，`docs/decisions/0002-determinism.md:104`、`CODEBUDDY.md §5`）。三版本号当前核对值 19（`crates/w3-core/src/snapshot.rs:159-160`、`crates/w3-net/src/packet.rs:97`），仅作核对锚、不写成易过时锁定值；`openspec/config.yaml:59` / `CODEBUDDY.md §5` 的「当前 12」为历史口径，本轮不改、不冒充已同步。本 change 不涉确定性代码，故 `CODEBUDDY.md §5` 形态①「改坏验红」与 `tests/determinism.rs` 反向验证任务不适用（详见 D9）。

### D1 独立 `Dockerfile.export`：builder 编译、runtime 只承接二进制

**决定（推荐）**：新增根目录独立多阶段 `Dockerfile.export`。builder 用 `rust:slim-trixie` + `RUSTUP_TOOLCHAIN=stable` 执行 `cargo build --release -p w3-export`；runtime 用 `debian:trixie-slim` 只 `COPY --from=builder /build/target/release/w3-export`，`ENTRYPOINT ["w3-export"]`，不带 `CMD` 默认参数（导出器各模式互斥、无合理缺省）。不改现有 `Dockerfile`、不引入 protoc 31.1 供应逻辑（`crates/w3-export/Cargo.toml:16-19` 仅 `flate2` / `crc32fast`、不依赖 `w3-net`）。

**备选（alternatives considered）**：① **改现有 `Dockerfile` 增一个 target / 单 Dockerfile 多 target**（否决为推荐、保留为备选：会让 `w3-relay` 镜像定义与导出器 target 共处一文件、protoc 31.1 口径与零 protoc 构建混在一起，且用户未就是否改现有 `Dockerfile` 表态，见待确认项）；② **单阶段镜像、把 `cargo` 与源码留在最终镜像**（否决：镜像携带工具链与源码、攻击面与体积变大，违背「只拷二进制」与 ADR 0001 零资产边界的风险面）；③ **宿主编译后 `COPY` 本地 `target/release/w3-export`**（否决：仍需宿主装好工具链，未达成用户「在 Debian VM 里测试使用 Docker 重新导出」的动机，且把本机 `target/` 产物带进上下文）；④ **用 CI / registry 的预编译镜像**（否决：用户未就 CI 集成 / 发布镜像表态，`proposal.md` 明确不发布 registry，属待确认项而非既定方案）；⑤ 借本 change 改 `crates/w3-export/` 的 CLI 或加 Rust 依赖让容器更好用（否决：超 Scope、触碰 Rust 源码并引入第二个 owner，`CODEBUDDY.md §8`）。

**ADR 0002 / 跨平台确定性**：**零影响**。镜像分层与 `COPY --from` 都是构建期产物组织，不进权威状态 / 状态哈希 / 快照、不新增权威状态字段、不改 `step()` / `ExecuteFrame→PlayerId→Sequence→Arrival` 排序、不 bump 三版本号。builder 内 Rust stable 通道口径与 `Dockerfile:6-7` 一致，只保证构建工具链可复现，不是模拟内核确定性新结论。

**架构原则 / 分层依赖**（`openspec/config.yaml:42-48`）：SRP —— 构建与运行两阶段职责分离、一个 `Dockerfile.export` 只做「构建 + 交付 `w3-export` 二进制」，与 `Dockerfile` 的 relay 交付互不污染；DIP / 分层 —— 容器定义不被任何 crate 反向依赖，`w3-core` 零依赖边界与「不反向依赖上层」不变；CARP / 组合 —— 复用既有 `Cargo.lock` 与 `crates/w3-export/**`，不复制或重写构建逻辑。

### D2 复用现有 `.dockerignore`、不写死宿主机绝对路径

**决定**：不为 `Dockerfile.export` 另写 `.dockerignore` 副本，直接复用 `.dockerignore:1-72`（`**` 覆盖任意层级、含根目录），保证构建上下文排除 `target/` / `.git/` / `local_data/` / `config.toml` / 禁入资产后缀与导出目录 / 密钥类文件 / 文档与规范目录；`Dockerfile.export` 内 MUST NOT 写任何宿主机绝对路径、MUST NOT `COPY` 本机导出数据。

**备选（alternatives considered）**：① **新增 `Dockerfile.export.dockerignore` 单独排除清单**（否决为推荐、保留为备选：制造第二真值、两份清单漂移即可能把 MPQ 派生数据放进上下文；Docker 单文件 ignore 语法属待确认项，不擅自扩范围）；② **在 builder 里 `RUN` 一段清理脚本删掉敏感文件**（否决：文件已进入上下文与中间层、删除不等于未传输，且引入 shell 逻辑，违背 `CODEBUDDY.md §2`）；③ **用 `.gitignore` 代替 `.dockerignore`**（否决：Docker 不读 `.gitignore`，`local_data/` 与本机文件会被打进上下文）；④ 借本 change 收紧 `.dockerignore`（否决：现有清单已覆盖本 change 需要的排除项，改动会影响 `w3-relay` 镜像构建上下文、属超 Scope；如确需收紧另立 change）。

**ADR 0002 / 跨平台确定性**：**零影响**。排除清单只作用于 Docker 构建上下文，不进权威状态 / 状态哈希 / 快照、不改冻结输入边界（ADR 0004 的 `f64` 坐标 / 定点单位契约不受影响）；`w3-content` 的本机导出数据依旧经 `config.toml` 只读加载，容器只在运行时经卷读 MPQ。

**架构原则 / 分层依赖**：单一真值（一份 `.dockerignore` 服务两个镜像定义）、OCP（新增镜像不修改既有排除清单）、避免重复定义；不引平台专属脚本、不把合规做成运行时隐式行为。

### D3 运行时卷约定：MPQ 只读卷 + 产物可写卷、镜像零资产

**决定（推荐）**：文档与验收一律用 `-v <本机 MPQ 目录>:/mpq:ro -v <本机输出目录>:/out`：MPQ 输入只读、产物可写卷在宿主机侧；容器定义不预置 `/mpq` / `/out` 数据、不写死宿主机绝对路径；产物不入库、不随发行物分发、不发布 registry。借鉴 `godot_warcraft3` 的「工具入库、资产留本机」合规模型与三车道分工（见「## 参考项目对照」，锚 `docs/references/UPSTREAM.md:96,108`）。

**备选（alternatives considered）**：① **把 MPQ 或派生数据 `COPY` 进镜像层**（否决：直接违反 ADR 0001 / `CODEBUDDY.md §6`，是硬红线不是形态选择）；② **不经卷、在容器内从网络拉取游戏数据**（否决：无合法来源、且用户自备合法客户端是前提，`native-asset-export/spec.md:38-40`）；③ **把产物卷固定为容器内绝对路径并写死宿主机目录名**（否决：跨机器不可移植、把本机路径写进交付物，与 `UPSTREAM.md:96` 与 `--game-dir` 式运行时提供路径的借鉴结论相悖）；④ **用 `docker-compose.yml` 固化卷与命令**（否决为推荐、保留为备选：compose 本身是待确认项、用户未表态，见 D8）；⑤ **发布镜像到 registry 供他人拉取**（否决：用户未表态、`proposal.md` 明确不纳入；镜像虽零资产但发布形态属交付策略变更）。

**ADR 0002 / 跨平台确定性**：**零影响**。卷挂载是运行时的文件可见性配置，不进权威状态 / 哈希 / 快照、不改 30 Hz 整数帧与命令排序；VM 侧「18 张表 / 5 关键表 sha256 / 三类资产文件名清单与本机基准一致」属导出器输出字节一致性证据，只支撑「容器化不改导出语义」，不构成 ADR 0002 新结论、不得据此扩展已验证平台组合。

**架构原则 / 分层依赖**：DIP —— 导出器只依赖「可读的 MPQ 字节 + 可写输出目录」抽象，不依赖具体宿主路径或容器实现；LoD / ISP —— 容器定义不感知 `w3-content` / `config.toml` 的配置解析；显式失败（MPQ 卷缺失时 CLI 报英文错误、非零退出，不静默降级到合成数据）。

### D4 CLI 参数透传与显式失败语义不变

**决定**：`ENTRYPOINT ["w3-export"]` 把 `docker run <image>` 之后的参数原样透传给 `crates/w3-export/src/main.rs:31-99`；文档给出 defs（`--mpq ... --defs-dir /out/tables`）、map（`--map ... --map-dir /out/maps/<slug>`）、assets（`--mpq ... --assets-dir /out/assets [--include <子串>]`）三类命令，参数与 `config.toml.example:48,52` / `tools/dazhang.py:263-300` 的既有口径一致。资产失败项逐条列出 + 非零退出（`main.rs:146-166`）在容器内 MUST 保持一致，MUST NOT 为让 `exit=0` 改导出实现去容忍既有 ADPCM 缺口（`GhoulWarcry1.wav`）。

**备选（alternatives considered）**：① **为容器另写 wrapper 入口脚本统一参数**（否决：新增 `.sh` 平台专属脚本、制造第二套参数口径，违反 `CODEBUDDY.md §2` 且掩盖 CLI 语义）；② **把三类命令硬编码进 `CMD` / `ENTRYPOINT`**（否决：导出器各模式互斥、无法覆盖 `--list` / `--verify-pkware` / `--extract` 与可重复 `--mpq` / `--include`，与 CLI 兼容契约冲突）；③ **改 `w3-export` 让唯一失败项静默跳过以让全量导出 `exit=0`**（否决：改 Rust 导出实现 / 格式语义、触碰 `w3-export` owner，且把 `CODEBUDDY.md §5`「显式失败不静默降级」红线改坏，属超 Scope）；④ 借本 change 改 `config.toml.example` 或 `tools/dazhang.py` 的导出命令口径（否决：`native-asset-export/spec.md:129,136-139` 明确 MUST NOT 通过修改配置模板 / 内容读取层兼容旧产物，且引入 tooling / docs owner）。

**ADR 0002 / 跨平台确定性**：**零影响**。参数透传与退出码是进程启动配置，不进权威状态 / 状态哈希 / 快照；唯一失败项的 `exit=1` 是既有离线工具的显式失败设计，与确定性内核无关；容器与宿主两端产物一致由 spec 的 `#### Scenario:` 逐类可核验，不重取 golden hash、不新增权威状态字段。

**架构原则 / 分层依赖**：SRP / OCP —— 容器只做进程承载、不重写导出策略；唯一状态所有者与冻结输入边界不变；显式失败、诚实边界（不把 `failed=1` 写成 `failed=0`、不把既有解析缺口写成容器化缺陷）。

### D5 文档给出可照抄命令（docs-owner）

**决定**：在 README / CONTRIBUTING 增补导出器容器小节（`README.md:115-138` 现有 relay 容器小节旁），给出 `docker build -f Dockerfile.export -t w3-export .` 与 defs / map / assets 三类 `docker run`（含 `-v <本机 MPQ 目录>:/mpq:ro -v <本机输出目录>:/out`），并说明「镜像零资产、MPQ 只读卷、产物可写卷、产物不入库、需自备合法客户端 MPQ」；命令可照抄执行、不写死宿主机路径、不出现任何真值 schema 或导出产物。

**备选（alternatives considered）**：① **只在 `decision-memo.md` / `design.md` 记命令、不改 README**（否决：交付物缺可照抄入口，`spec.md`「文档命令可照抄与统一门禁」Scenario 无落点）；② **把 VM 侧临时 Dockerfile 与导出产物清单写进文档**（否决：临时 Dockerfile 不进仓库、产物清单属 MPQ 派生数据线索，且 `ADR 0001` 禁止把资产 / 本机路径写进交付物）；③ **另立独立 `docs/docker-export.md`**（否决为推荐之外的备选：现有 Docker 内容集中在 README / CONTRIBUTING，新增文档层级属扩范围、由用户拍板，见 D8）；④ 顺手改 README 的 relay 小节措辞（否决：与 `docker-linux-server-support` 已交付文档耦合、超 Scope）。

**ADR 0002 / 跨平台确定性**：**零影响**。文档文本不进权威状态 / 状态哈希 / 快照；文档所述命令只做交付方式说明，不构成 ADR 0002 已验证平台组合的新结论。

**架构原则 / 分层依赖**：文档与实现分离（docs-owner 单点改文档、tooling-owner 单点改容器定义）、单一真值（命令参数与 `w3-export` CLI 同源）、UTF-8 无 BOM / LF 基线与中文文档约定（`CODEBUDDY.md §2` / §3）。

### D6 工具脚本跨平台与编码边界

**决定**：`Dockerfile.export` 是 Docker 语法、`.dockerignore` 是纯文本排除清单，均**不是** `.ps1` / `.sh` / `.bat` / `.cmd` 平台专属脚本文件，`tools/check_source_conventions.py:31` 的 `BANNED_SCRIPT_SUFFIXES` 不命中；`tools/check_encoding.py` 的 `TEXT_SUFFIXES` / `TEXT_NAMES` 当前不自动覆盖无后缀 / 点文件名（上一轮 `design.md` D6 诚实边界、`.codebuddy/agents/tooling-owner.md:37`），实施期 MUST 人工字节级核对 UTF-8 无 BOM / LF / 末尾换行 / 无行尾空格，`.gitattributes` 在索引层强制 LF。

**备选（alternatives considered）**：① **为 `Dockerfile.export` 写一段 `.sh` 构建脚本**（否决：`CODEBUDDY.md §2` 硬规则，不写平台专属脚本文件）；② **借本 change 扩展 `tools/check_encoding.py` 覆盖 `Dockerfile*`**（否决为推荐、保留为备选：属 `tooling-owner` 可写范围 / 门禁口径变更、用户未表态、会引入第二个 owner 与规格门范围变化，见待确认项）；③ **用 PowerShell 生成容器定义文件**（否决：`CODEBUDDY.md §2` 明确 PowerShell 5.1 写 UTF-8 带 BOM、禁止写文件）；④ 把编码核对塞进 `tools/` 之外的新脚本（否决：无跨平台脚本体例支撑）。

**ADR 0002 / 跨平台确定性**：**零影响**。编码与脚本体例是文本 / 工具链约束，不进权威状态 / 状态哈希 / 快照；`CODEBUDDY.md §2` 的「工具链跨平台」与 ADR 0002 的「模拟内核跨平台确定性」是两件事，不得据本条声称已达成。

**架构原则 / 分层依赖**：跨平台差异在既有脚本内判断（不维护两套脚本）、单一门禁入口 `python tools/verify_all.py` 不变；诚实边界（不把「人工核对」写成「脚本已自动覆盖」）。

### D7 owner 范围治理缺口：apply 前由 leader 同步

**决定**：如实登记缺口 —— `.codebuddy/agents/tooling-owner.md:17` 与 `CODEBUDDY.md §9` 的 `tooling-owner` 明文可写范围为根目录 `Dockerfile` / `.dockerignore` / `docker-compose*.yml`（2026-12-10 用户 Q3 拍板扩入），`Dockerfile.export` 别名未列入；若采用 D1 的独立文件形态，MUST 把 `Dockerfile*` 纳入该范围。这属 agent 定义 / `CODEBUDDY.md §9` 的治理改动，**成文期不改 agent 定义**，apply 前由 leader 同步或由用户拍板（待确认项）。

**备选（alternatives considered）**：① **成文期直接改 `.codebuddy/agents/tooling-owner.md`**（否决：本轮可写范围仅 `openspec/changes/docker-export-container/**`，且 agent 定义治理属 leader / 用户拍板）；② **改用现有 `Dockerfile` 多 target 以避开范围缺口**（否决：这正是用户未表态的形态选择，见 D1 备选① / D8，不拿沉默当授权）；③ **把缺口藏起来、apply 时让 tooling-owner 越界写**（否决：违反 `CODEBUDDY.md §8` 一个 change 一个 owner 与可写范围硬规则）；④ 把 `Dockerfile.export` 放进 `tools/` 规避根目录范围（否决：Docker 构建上下文与 `.dockerignore` 相对根目录、镜像定义须在仓库根，且 `tools/` 归 tooling-owner 但语义错配）。

**ADR 0002 / 跨平台确定性**：**零影响**。agent 定义与治理文档不进权威状态 / 状态哈希 / 快照；范围同步只影响后续 apply 的作业分工，不改变容器化交付的可观察行为。

**架构原则 / 分层依赖**：一个 change 一个 owner、按组串行（`tasks.md`）；不动 `crates/**` / `openspec/specs/**` / CI 配置；缺口如实登记、不臆造已指定 owner。

### D8 可选形态与未表态项：推荐 + 依据 + 代价 + 备选，不擅自扩范围

**决定**：以「独立 `Dockerfile.export` + 复用 `.dockerignore` + 文档小节」为**推荐最小方案**（依据 C2 的 VM 实测可行、C3 的现有交付先例、C5 的既有导出语义、C10 的参考对照边界命中；代价：多一个根目录镜像定义文件、需 D7 治理同步、需要真容器人工验收）。下列未表态项**一律不纳入本轮四件套的既定范围**，登记在 `decision-memo.md` 待确认项供人拍板：

| 未表态项 | 推荐 | 依据 | 代价 | 备选 |
|---|---|---|---|---|
| 镜像形态 | 独立 `Dockerfile.export` | `Dockerfile:1-34` 的 relay 定义与 protoc 31.1 口径不改、VM 实测形态 | 多一个根目录文件 + D7 治理同步 | 单 `Dockerfile` 多 target（`--target` 切换）；改现有 `Dockerfile` 增导出阶段 |
| 卷挂载约定 | `/mpq:ro` + `/out`，不写死宿主路径 | `UPSTREAM.md:96,108`、`ASSET_LANES.md:23-50`、`PIPELINE.md:243-253` | 文档须给出 `<本机目录>` 占位符、无法一键跑 | 其它容器内路径名 / 单一可写卷 / compose 固化 |
| CI 集成 | 不改双平台矩阵、不加镜像构建冒烟 | `CODEBUDDY.md §9` / `.github/workflows/ci.yml` 双平台矩阵以 `python tools/verify_all.py` 为同一入口 | 镜像构建不在 CI 机械复验、靠真容器人工清单 | 加 CI 冒烟 job（须另立 change 重评门禁范围） |
| `docker-compose.yml` | 不纳入 | 用户未表态、compose 会固化卷与命令 | 无一键编排 | 拍板后纳入（已在 tooling-owner 范围内） |
| registry 发布 | 不发布 | `proposal.md` 明确不纳入、ADR 0001 交付边界 | 他机须自行 `docker build` | 拍板后另立 change |
| `check_encoding.py` 覆盖无后缀文件 | 不改、人工核对 | D6 诚实边界、`tooling-owner.md:37` | 自动门禁不覆盖容器定义文件 | 拍板后扩展 `TEXT_NAMES`（tooling-owner 范围） |
| 文档落点 | README / CONTRIBUTING 现有 Docker 内容旁 | `README.md:115-138`、`CONTRIBUTING.md:42-46` | 无独立文档页 | 另立 `docs/docker-export.md`（待拍板） |
| 规格门批准 | `status: pending`、由人拍板 | `CODEBUDDY.md §8` / §9、模板 `:55-61` | 统一门禁保持 fail-closed 信号 | 无（不得 AI self-approve / 写「省略说明」） |

**备选（alternatives considered）**：上表每项「备选」列即为被否 / 待拍板方向；④ 把多项可选形态打包成「看起来更完整」一次落地（否决：用户仅拍板「提新 change」，未就形态表态，打包即拿沉默当授权且引入多 owner / CI 配置改动）；⑤ 因参考缺口而自行臆造「某参考项目已有镜像零资产先例」（否决：`UPSTREAM.md:122` 明确回到用户拍板，见「## 参考项目对照」）。

**ADR 0002 / 跨平台确定性**：**零影响**。以上均为交付形态 / 编排 / 门禁范围选择，不进权威状态 / 状态哈希 / 快照；任何命中 ADR 0002 的实现改动都不在本 change 范围。

**架构原则 / 分层依赖**：最小改动面、单一 owner 串行批次、规格锁定后改任一四件套 artifact 须重走规格门（`CODEBUDDY.md §8`）；不设 `## Open Questions` —— 会改变 specs / 方案 / 任务分解的未知项不许当「可安全延后」记，一律进 `decision-memo.md` 待确认项回到人拍板（instructions 的 Open Questions 判据）。

### D9 确定性反向验证不适用（依据登记）

**决定**：`tasks.md` 不含 `tests/determinism.rs` 重跑 / `CODEBUDDY.md §5` 形态①「改坏验红」任务，也不含玩法规则文档同步核对任务（非玩法 change）。

**备选（alternatives considered）**：① **为「看起来更严谨」补一条 `tests/determinism.rs` 改坏验红任务**（否决：本 change 零内核改动、无新增 `w3-core` 回归测试，会把工具链 / 容器自证冒充 §5 形态①，与 `CODEBUDDY.md §5` 口径冲突）；② **把 VM 侧三类资产文件名 sha256 对照写成 §5 形态①证据**（否决：那是离线导出器输出字节一致性，不是权威状态 / 帧序 / 哈希 / 快照的缺陷态验红）；③ 为凑流程补玩法规则文档同步核对任务（否决：`openspec/config.yaml:72` 仅约束玩法 change，本 change 不引用规则编号）。

**ADR 0002 / 跨平台确定性**：**零影响**，且不作任何新验证结论；`cargo test --workspace` 由统一门禁覆盖零影响判据，`git diff -- crates/w3-core/` 为空与三版本号仍 19 为可核验判据。

**架构原则 / 分层依赖**：显式失败 / 诚实边界（不把不存在的内核验证写成已做）、不引第二个 owner 的测试面；`decision-memo.md`「## 规则文档同步」写「不适用 + 依据」。

### D10 基础镜像同步升级 Debian 13 trixie（2026-12-10 用户拍板）

**决定**：把 `Dockerfile`（`w3-relay` 镜像）与 `Dockerfile.export`（`w3-export` 镜像）两个根目录文件的基础镜像从 Debian 12 bookworm 同步升级到 Debian 13 trixie —— builder `rust:slim-bookworm` → `rust:slim-trixie`、runtime `debian:bookworm-slim` → `debian:trixie-slim`。理由：bookworm 临近官方支持结束（用户 2026-12-10 经 AskUserQuestion 拍板 Q1「两个 Dockerfile 都改（推荐）」，**仓库文件外证据 / 人工确认项**，本会话用户消息 / leader 转达）。四件套里写死 bookworm 镜像名作为要求 / 决定 / 任务口径的位置已按 `CODEBUDDY.md §8` 解锁并同步回查改为 trixie（proposal / specs / design / tasks 一起更新，不允许只改一份），升级前时点的历史证据加括注、不改写历史（见 Context 与 `decision-memo.md` C2 / C3 / P2 / VM 验证记录）。trixie 侧 VM 实证逐条命令输出见 `decision-memo.md`「## 基础镜像升级与规格解锁（2026-12-10）」。升级实际落盘由 `tooling-owner` 后续批次做、本轮不改根目录文件；**不改变 capability 边界、卷挂载约定、零资产边界与 Q2 最小方案的其它结论**：`Dockerfile.export` 仍是独立多阶段、`/mpq:ro` + `/out` 卷与 `.dockerignore` 零资产边界不变、`ENTRYPOINT ["w3-export"]` 参数透传不变、不把导出器 target 并入 `Dockerfile`、不改 `Dockerfile` 的 protoc 31.1 / UDP 9000 / `ENTRYPOINT ["w3-relay"]` 口径；spec「MUST NOT 修改现有 `Dockerfile`」指镜像定义形态与 capability 边界，基础镜像标签升级属构建工具链版本维护、不构成形态改动。

**备选（alternatives considered）**：① **保持 bookworm**（否决：Debian 12 临近官方支持结束，用户拍板明确升级，继续沿用会把临近 EOL 的基础镜像留在交付物中）；② **换 Ubuntu / Alpine 基础**（否决：glibc / Rust 官方镜像变体口径变化 —— Alpine 为 musl、Ubuntu 与现有 Debian 变体的 `rust:slim-*` 口径不同，会改变 `ldd` / glibc 运行前提与 `tools/setup_protoc.py` 已验证口径，属超范围且引入第二个 owner 的容器定义改动）；③ **钉具体 trixie 版本标签**（备选、本轮不采纳：可复现性更强但需持续维护升级；当前沿用 `rust:slim-trixie` / `debian:trixie-slim` 的滚动发行版标签，与既有 bookworm 标签口径一致）；④ **只改 `Dockerfile.export`、不动 `Dockerfile`**（否决：用户 Q1 明确「两个 Dockerfile 都改」，`Dockerfile` 同样临近 EOL）；⑤ **不解锁、直接让 tooling-owner 改根目录文件而四件套保留 bookworm 口径**（否决：`CODEBUDDY.md §8` 规格锁定与四件套一致性要求，写死的镜像名是 spec 要求 / design 决定 / tasks 任务口径，改动即须同步回查并重走规格门）。

**ADR 0002 / 跨平台确定性**：**零影响**。基础镜像标签只改构建期工具链来源与 runtime 基础层，不进权威状态 / FNV-1a 状态哈希 / 由 `SNAPSHOT_VERSION` 定义的快照、不新增权威状态字段、不改 `step()` / `ExecuteFrame→PlayerId→Sequence→Arrival` 排序、不 bump 三版本号（当前核对值 19）；`w3-core` 零依赖边界与冻结输入边界不变。构建期工具链一致性仍按 ADR 0005 §3 的 protoc 31.1 口径：trixie 侧 relay 构建日志 `event=version_ok output=libprotoc_31.1` / `libprotoc 31.1` 证明 `tools/setup_protoc.py` 在 trixie 的 python3 下正常、protoc 31.1 供应逻辑不变（`decision-memo.md`「## 基础镜像升级与规格解锁（2026-12-10）」）。不据本决策声称 ADR 0002 模拟内核跨平台确定性已达成（复核记录仅 Windows 11 与 Debian 12 x86_64 / rustc 1.99.1 通过离线 golden hash 逐字节比对，macOS / 其它 CPU 架构 / 其它 rustc 仍待验证，`docs/decisions/0002-determinism.md:104`、`CODEBUDDY.md §5`）；本 change 不涉确定性代码，故 `CODEBUDDY.md §5` 形态①「改坏验红」与 `tests/determinism.rs` 反向验证任务仍不适用（D9）。

**架构原则 / 分层依赖**（`openspec/config.yaml:42-48`）：OCP —— 只替换基础镜像标签、不修改既有镜像定义结构与分层逻辑；SRP —— 两个 `Dockerfile*` 各自仍只承接一个二进制交付、升级不引入新职责；DIP / 分层 —— 容器定义不被任何 crate 反向依赖，`w3-core` 零依赖边界与「不反向依赖上层」不变；单一真值 —— 两个文件用同一组 trixie 标签、不制造 bookworm / trixie 混用，`.dockerignore` 单一清单不变；诚实边界 —— 升级前 bookworm 时点证据如实保留并加括注、不以 trixie 实证改写历史。

## 参考项目对照

> 报告由 `reference-researcher` 只读核实、经 leader 转达（本会话，仓库文件外证据），在写本 `design.md` 之前完成；满足 `openspec/config.yaml:67` 与 `CODEBUDDY.md §9`（凡 T1–T7 命中的 change MUST 先出报告），由 `critic` 清单第 12 项复核。矩阵判定 **T3 边界命中**（按运行 / 合规边界命中、按格式语义不命中；`docs/references/UPSTREAM.md:108` 的 T3 路径含 `PIPELINE.md` / `ASSET_LANES.md` / `tools/`，`:118` 凡涉及即须先出报告）；**T1 / T2 / T4 / T5 / T6 / T7 均不命中**（`:112,:37,:35` 的 T7「平台适配」指内核适配层与跨平台逐字节验收方法论、非容器交付；`:114` T3 MUST NOT 以 `ConcordRTS` 为参考）。五个参考项目只读、不复制代码（ADR 0001）；固定提交见 `UPSTREAM.md:11-15`；`decision-memo.md` 承重约束若来自参考项目，锚指向矩阵条目或参考项目内可核验路径（C10 / C11）。

**逐条对照（项目 / 路径 / 借鉴 / 不借鉴 / 许可证 / 锚）**：

| 矩阵条目 / 项目 | 路径 | 借鉴 | 不借鉴（含许可证理由） | 许可证 | 锚 |
|---|---|---|---|---|---|
| **T3 命中（边界）** `godot_warcraft3` 合规模型 | `docs/data/LEGAL.md:10-27`、`docs/architecture/ASSET_LANES.md:13-17` | 「工具入库、资产留本机」合规模型：镜像只承接工具 / 二进制，MPQ 与产物走运行时卷 | 不借鉴 `.cache/` / `assets/*` 布局、StormLib / Node / Godot 实现；MIT 但 ADR 0001 只读、不复制代码、不引入依赖 | MIT | `docs/references/UPSTREAM.md:96,108,118`；参考项目内 `docs/data/LEGAL.md:10-27`；`docs/decisions/0001-license.md` |
| **T3 命中（边界）** `godot_warcraft3` 三车道 / 管线 | `docs/architecture/ASSET_LANES.md:23-50,53-58`、`docs/data/PIPELINE.md:8-31,229-241,243-253` | 三车道（视觉 / 数据 / 地图）分工、MPQ 输入只读卷、`local_data/` 产物可写卷、数据车道不进镜像层、`--game-dir` 式运行时提供本机路径 | 不借鉴目录名 / schema 作格式事实、4 个 Node 工具实现 / SLK schema / 地图解析逻辑 / Godot AssetProvider / GDScript 与 C# 桥接；派生 JSON / PNG MUST NOT 入库或进镜像（本 change 不改格式语义 / schema / 解析 / Rust 实现） | MIT | `docs/references/UPSTREAM.md:92,96,108`；参考项目内 `ASSET_LANES.md:23-50,53-58`、`PIPELINE.md:8-31,229-241,243-253` |
| **T3 命中（边界）** `godot_warcraft3` 容器与路径 | `docs/data/CONTENT_PACKS.md:22-32,55`、`docs/data/WC3_ASSET_PATHS.md:5-8,360-372`、`tools/README.md:52-64` | MPQ 容器只读、不写死宿主机绝对路径 | 不借鉴 `MPQ_PRIORITY` / Edition / 目录语义去改导出实现（本 change 不改格式语义）；`tools/mpq-extract\|slk-export\|map-parse\|asset-convert/` 经 Glob 核实真实存在、只作路径锚、不复制工具代码 | MIT | `docs/references/UPSTREAM.md:108,118`；参考项目内 `CONTENT_PACKS.md:22-32,55`、`WC3_ASSET_PATHS.md:5-8,360-372`、`tools/README.md:52-64` |
| T1 确定性内核 / 状态哈希 / 快照（`vera20k`） | `src/net/`、`services/relay-protocol/`、`docs/` | 无（本 change 无内核对照可取） | 不改内核 / 哈希 / 快照、不 bump 三版本号；GPLv3 + Section 7 附加条款只在真复制代码时进入（ADR 0001） | GPLv3 + Section 7 | `docs/references/UPSTREAM.md:106,119` |
| T2 移动 / 寻路 / 帧阶段（`rts_kernel_cs`） | `docs/FRAMEWORK.md`、`docs/MOVEMENT.md`、`docs/NAVIGATION.md`、`src/`、`tests/` | 无 | 不触及移动 / 寻路；其 `double` 路线本就不采用（ADR 0002）；MIT 但无代码复制 | MIT | `docs/references/UPSTREAM.md:107,119` |
| T4 玩法语义 / JASS / 技能（`WarsmashModEngine`） | `jassparser/`、`fdfparser/`、`core/assets/abilityBehaviors/` | 无 | 非玩法 change、不引用玩法规则编号；**AGPLv3 仅借鉴语义、禁止复制代码、不引 Java / LibGDX 依赖**（`openspec/config.yaml:67` 硬要求） | AGPLv3 | `docs/references/UPSTREAM.md:53,109,119`；`openspec/config.yaml:67` |
| T5 场景 / 相机 / HUD（`godot_warcraft3`） | `packages/`、`apps/game/`、`docs/design/game/` | 无 | 容器化交付与场景装配 / HUD 无关；MIT 但无代码复制 | MIT | `docs/references/UPSTREAM.md:110,119` |
| T6 网络传输 / UDP 可靠层（`vera20k`） | `src/net/`、`services/relay-protocol/` | 无 | 不改 W3N1 帧头 / relay / proto schema（ADR 0005）；本 change 不碰 `Dockerfile:30-34` 的 UDP 9000 / `ENTRYPOINT` | GPLv3 + Section 7 | `docs/references/UPSTREAM.md:111,119`；`Dockerfile:30-34` |
| T7 通用 RTS 引擎架构 / 平台适配（`ConcordRTS`） | `src/core/determinism/RuntimeAuthorityHashPrimitives.h`、`src/network/lockstep/`、`README.md`、`API.md` | 无 | **T7 的「平台适配」指内核适配层私有实现与跨平台逐字节验收方法论，非容器交付**；T3 MUST NOT 以其为参考；RA2/YR 专属格式 / 规则不作 WC3 事实来源、README 自述验收不作本项目已验证事实，不得据其声称 ADR 0002 已达成 | GPL-3.0-only（与本项目 GPLv3 同族） | `docs/references/UPSTREAM.md:35,37,112,114,119`；`docs/decisions/0002-determinism.md:104` |

**参考缺口（如实登记、不臆造）**：五个参考项目 `find` + 关键词 Grep **0 命中** `Dockerfile` / `docker-compose` / `.dockerignore` / devcontainer / `build-push-action`，无「镜像零资产 + 卷挂载」先例（本会话命令输出）；按 `UPSTREAM.md:122`「参考项目也没有答案」回到用户拍板，登记在 `decision-memo.md` 待确认项，不臆造「借鉴某项目容器实践」、不把仓库内交付先例冒充参考项目结论。仓库内已有交付先例（`Dockerfile:1-34`、`.dockerignore:9-41`、`openspec/changes/docker-linux-server-support/design.md:124-140`，该 change 判 T1–T7 全不命中）可作**本仓库**依据（C3），与本次 T3 边界命中不矛盾，二者证据类型不同、不得混写。

**许可证与边界小结**：仅触及 `godot_warcraft3`(MIT) 文档语义与 MPQ 派生资产边界；不触及 AGPLv3 / Section 7 / `ConcordRTS`(GPL-3.0-only) 的代码或依赖；五项目只读、不复制代码、无代码或依赖引入，`docs/decisions/0001-license.md:66-73` 四项复核点均未触发、**无需 ADR 0001 复核点重评**；`WarsmashModEngine` 仅借鉴语义、禁止复制代码为 `openspec/config.yaml:67` 硬要求。派生 JSON / PNG / GLB / 音效 MUST NOT 入库或进镜像（`UPSTREAM.md:92,96`）。锚：`docs/references/UPSTREAM.md:11-15,53,92,96,104-122`；`openspec/config.yaml:62-67`；`decision-memo.md` C10 / C11 / 待确认项。

## Risks / Trade-offs

- [Risk] builder 内 Rust stable 通道漂移或 `cargo build --release -p w3-export` 失败 → Mitigation：D1 显式 `RUSTUP_TOOLCHAIN=stable` 与 `Dockerfile:6-7` 同口径、构建上下文含 `Cargo.lock`（`.gitignore:7-9`）；spec「docker build 产出可运行镜像」Scenario 给出可核验判据，VM 侧已实测该形态可行（C2）。
- [Risk] `.dockerignore` 漏排除本机 `config.toml` / `local_data/` / 资产后缀，把 MPQ 派生数据烤进镜像层 → Mitigation：D2 复用单一清单、spec 两个「构建上下文 / 最终镜像内容检查」Scenario、`python tools/verify_all.py::asset_scan()` 与 `git ls-files` 复核；真容器人工验收不标通过。
- [Risk] 把 MPQ 或产物写进镜像 / 写死宿主机绝对路径以图省事 → Mitigation：D3 硬边界、卷约定与文档占位符、spec「只读 MPQ 卷」/「产物可写卷」成对可核验；`critic` 清单第 6 项（资产合规）复核。
- [Risk] 为让全量导出 `exit=0` 而改 `w3-export` 容忍既有 ADPCM 缺口 → Mitigation：D4 明确唯一失败项 `GhoulWarcry1.wav` 属既有解析缺口、与容器化无关，`failed=1` / `exit=1` 是显式失败设计；`git diff -- crates/w3-export/` 为空为判据，不冒充「全量成功」。
- [Risk] 把 VM 侧导出产物逐类一致误当 ADR 0002 模拟内核跨平台确定性已达成 → Mitigation：Decisions 导语与 D1 / D3 / D9 明确限定为离线导出器字节一致性；不 bump 三版本号、不重取 golden hash、不声称 macOS / ARM64 / 其它 rustc 已验证。
- [Risk] `Dockerfile.export` 的 owner 归属缺口未消解、或 apply 阶段多 owner 混合作业 → Mitigation：D7 如实登记缺口与建议、列入 `decision-memo.md` 待确认项；`tasks.md` 按组串行、每批次单一 owner、成文期不改 agent 定义。
- [Risk] 可选形态（compose / CI 冒烟 / 单 Dockerfile 多 target / registry / 文档落点 / 编码脚本覆盖）被当成已拍板而擅自扩范围 → Mitigation：D8 逐项列「推荐 + 依据 + 代价 + 备选」，proposal 明确不做、待确认项供人拍板，规格门 `status: pending` 在人拍板前 fail-closed。
- [Risk] `Dockerfile.export` 不受 `tools/check_encoding.py` 自动覆盖而出现 BOM / CRLF / 行尾空格 → Mitigation：D6 说清语法与编码边界、实施期人工字节级核对（`.gitattributes` 索引层强制 LF），`tasks.md` 门禁组明确该人工核对项；是否扩展脚本覆盖属待确认项、不擅自扩范围。
- [Risk] 参考缺口被误填成「已有先例」或把 T3 边界命中扩成「格式语义命中」→ Mitigation：「## 参考项目对照」据实登记 0 命中检索、逐条借鉴 / 不借鉴与许可证、由 `critic` 第 12 项复核；若改判须补报告并回到用户拍板。
- [Risk] `spec_gate_check()` 对 `status: pending` 报 `invalid spec gate status 'pending'` 被误当失败去 self-approve / 写「## 省略说明」 → Mitigation：`decision-memo.md` C9 / 待确认项与 D8 如实登记为**预期 fail-closed 待拍板信号**（`tools/verify_all.py:237-239`），不绕过、不填 `approved` / 指纹 / `approved_by` / `date`（p13 C11 先例）。

## Migration Plan

1. **成文期（本轮）**：只写四件套与 `decision-memo.md`，`## 规格门` 保持 `status: pending`；不实施代码 / 配置、不改 agent 定义、不勾 `tasks.md` 任一复选框、不改主 `openspec/specs/**`。
2. **规格门**：`critic` 按清单第 7 / 10 / 12 项与 `CODEBUDDY.md §8` 四件套一致性出报告 → 用户拍板（不拿沉默当授权）→ `spec-steward` 回填 `status: approved` + `fingerprint`（`python tools/verify_all.py --fingerprint docker-export-container`）+ `approved_by` + `date`；`decision-memo.md` 不在指纹集合内、回填不触发解锁。
3. **apply 前置**：由 leader / 用户消解 D7 治理缺口（把 `Dockerfile*` 纳入 `tooling-owner` 范围并同步 `CODEBUDDY.md §9`），或改判形态为单 `Dockerfile` 多 target（须重走规格门）；`tasks.md` 按组串行、每批次单一 owner。
4. **实施与验收**：`tooling-owner` 落地 `Dockerfile.export` 并人工核对编码 → `docs-owner` 增补文档命令 → 统一门禁 / `openspec validate` / 指纹 → 真容器人工清单（如实标「待人工验收」）→ `critic` 代码门 → 本地中文提交。
5. **人工独占收尾**：人工 push → CI 在 Windows / Linux 双平台跑 `python tools/verify_all.py` → `/opsx:archive`；归档前由 `spec-steward` 确认主 specs 只新增 `docker-export-container/spec.md`。
6. **回滚**：本 change 全为新增容器定义与文档小节，回滚即删除新增文件 / 小节并还原文档（`git revert` 由人工执行）；不改运行时 API / 网络协议 / 快照版本 / 导出产物格式，故无 schema 或产物迁移、无需 ADR 正文回改。
