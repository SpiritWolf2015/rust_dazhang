# Proposal

> 本轮**只成文与 validate、不 apply**：不搬文件、不改 `tools/` 脚本 / `CODEBUDDY.md` / `.github/` / `.codebuddy/settings.json` / 主 specs / active 四件套 / archive / `docs/references/WC3-MELEE-RULES.md`。用户已就分层方案拍板三项（见 `decision-memo.md`「拍板决策」），本 change 走完整 OpenSpec 流程成文；`## 规格门` 保持 `status: pending`、由人拍板后回填，AI 未 self-approve。本 change 是**纯工程目录布局 + 命令字面同步、零玩法语义变更**，非玩法 change。

## Why

仓库根目录堆放 Docker 交付文件（`Dockerfile` / `Dockerfile.export` / `.dockerignore`），`tools/` 根目录同时堆放 16 个 `.py` 门禁脚本与 `code_budget_baseline.json`：交付层、脚本层与仓库根混杂，根目录整洁性差，Dockerfile 位置、脚本门禁入口与 ignore 真值都不成体系。用户据此拍板「Docker 交付文件下沉 `tools/docker/`、脚本下沉 `tools/scripts/`、走完整 OpenSpec 流程」三项（锚 `decision-memo.md` P1–P3），本 change 把该方案固化为规格与串行实施清单，使后续 apply 有可核验的契约与门禁。

## What Changes

- **BREAKING（文件位置 / 命令字面层面）**：根 `Dockerfile` / `Dockerfile.export` / `.dockerignore` 一并移入 `tools/docker/`；根 `.dockerignore` 删除，改用 BuildKit Dockerfile-specific ignore 两份 `tools/docker/Dockerfile.dockerignore` 与 `tools/docker/Dockerfile.export.dockerignore`——原 72 行清单**逐字复制、内容一致**，只在头部**新增**双真值口径注释（清单任何一行都不改），排除规则路径语义仍相对构建上下文根。
- **BREAKING（文件位置 / 命令字面层面）**：`tools/` 下 16 个 `.py` 与 `code_budget_baseline.json` 移入 `tools/scripts/`；6 个脚本的 `ROOT` 推导由 `.parent.parent` 改 `.parent.parent.parent`，`check_source_conventions.py` 的 `tools_dir.iterdir()` 改扫 `tools/scripts/`，`check_encoding.py` 无 ROOT 常量（靠 `git ls-files` + CWD=ROOT）只需调用方改路径。
- 全仓**命令字面同步**：CI 六条 `run: python tools/...`、`Dockerfile:19` 的 `RUN python3 tools/setup_protoc.py`、`.codebuddy/settings.json` 两条 allow 与一条 PreToolUse hook（**:19/:20/:52 由用户随后手动改**，AI 受 `permissions.deny` 禁止编辑）、`tools/dazhang.py` 编排入口、主 specs、文档与 agent 定义，统一改到 `python tools/scripts/x.py` 口径；`test_*.py` 用 `sys.path.insert(0, __file__.parent)` 同目录 import，整组同迁不断。
- 构建上下文**仍是仓库根**（`COPY . .` 要取 `Cargo.toml` / `Cargo.lock` / `crates/**`）；两条构建命令为 `docker build -f tools/docker/Dockerfile -t w3-relay .` 与 `docker build -f tools/docker/Dockerfile.export -t w3-export .`。
- **真值口径订正与显式豁免（证据锚逐条按真实行号）**：现状是 `.dockerignore:1`「只排除，不写任何本机绝对路径（ADR 0001）」、`:2`「必须保留 Cargo.toml / Cargo.lock / rust-toolchain.toml / crates/** /」、`:3`「tools/setup_protoc.py 与 proto 定义；`**` 覆盖任意层级（含根目录）」（`wc -l .dockerignore` → 72；`:1-3` **不含**「复用现有 .dockerignore」字样）；失效措辞只在 `Dockerfile.export:2`「构建上下文复用现有 .dockerignore」与 `openspec/specs/docker-export-container/spec.md:24` 的「复用现有 `.dockerignore` SHALL …」（`:27` 的 Scenario 与 `:28` 的 `.dockerignore:5-72` 锚从属该口径）。迁移后 `tools/docker/Dockerfile.export:2` 改写为双真值口径、两份 ignore **头部新增**双真值注释（原 72 行清单逐字复制）、`docker-linux-server-support/spec.md` 与 `docker-export-container/spec.md` 两个 Docker 主 spec 同步字面；验证判据收窄到精确串「构建上下文复用现有」或明确指向 `.dockerignore` 的失效单一真值措辞（正则 `复用现有 .?\\.dockerignore`，覆盖主 spec 的带反引号字面），`path` 限定到 `tools/docker/Dockerfile.export` 与两份 ignore（tasks 3.2 限定到上述两个 Docker 主 spec），不再要求 `path="tools/docker/"` / `path="openspec/specs/"` 零命中。**显式豁免、零改动**：`Dockerfile:17`（B0 后 `tools/docker/Dockerfile:17`）「复用 tools/setup_protoc.py 的 31.1 单一真值」随 B0 搬入 `tools/docker/` 但与 `.dockerignore` 无关；`openspec/specs/ci-protoc-provisioning/spec.md:23`「#### Scenario: 31.1 单一真值口径不被升级」在 B2 白名单外、属主 spec 身份键。两者均为 **protoc 版本语义、非本次 `.dockerignore` 真值口径**，宽判据（`单一真值` / `复用现有 \\.dockerignore|单一真值`）一律不用，避免为凑绿误改而破坏 `openspec validate --all`。
- **史料一律不改**（见 `decision-memo.md`「史料不改」）：7 个 active change 已 `status: approved` 的四件套（64 行旧路径）、`openspec/changes/archive/**`、`docs/references/WC3-MELEE-RULES.md` §15 变更记录保留原样；主 specs 不在四件套指纹集合内、改它们不触发规格解锁。
- **明确不做**：不改 `crates/**`、不 bump 三版本号、不改脚本业务逻辑（仅路径推导与目录字面）、不改 CI 双平台矩阵语义、不新增依赖 / 资产 / 密钥、不改 ADR 正文、不实现任何玩法规则编号 `R-x.y`、不 archive、不本地 commit（本轮）。

## Capabilities

### New Capabilities
- `tooling-layout`: 工具脚本与 Docker 交付文件的分层布局行为契约——`tools/docker/` 四文件与 `tools/scripts/` 脚本 / 基线的唯一落点、两条 `-f` 构建命令、双 Dockerfile-specific ignore 真值一致性、统一门禁入口 `python tools/scripts/verify_all.py`、CI 双平台入口与史料不改 / 零确定性影响的边界，均以 SHALL/MUST 与可执行验证表达。

### Modified Capabilities
<!-- 无。本 change 只新增一个 capability；成文期不改任何既有主 spec 的 requirement（不新增 MODIFIED delta）；主 specs 的命令字面同步属 apply 阶段 B2 的实现层同步，`git diff -- openspec/specs/` 本轮为空。 -->

## Impact

- **路线图阶段**：P0–P5 全部已实施并归档（`CODEBUDDY.md §1`，当前 active change 以 `openspec list` 为准）；本 change 不新增路线图阶段，属 P6 之后的**工程目录布局 / 工具链治理**，非玩法 change，不实现任何 `R-x.y`、不动 1.0 范围 S1–S6。
- **ADR**：0001（资产与法律边界：两份 ignore 纯复制、不新增资产 / 密钥，排除规则路径语义仍相对上下文根；根 `.gitignore` 与 `verify_all.py::asset_scan()` 不受 `.dockerignore` 位置影响）、0002（确定性契约：不动 `crates/`、不 bump 版本号、零确定性影响）、0005（网络 canonical 约束，本 change 不触及）。ADR 记「为什么决定」、spec 记「系统该做什么」（`CODEBUDDY.md §8`）；本 change **不新增 / 不改任何 ADR 正文**，delta spec 逐处引用上述 ADR 编号。
- **确定性契约**：**零 `w3-core` 权威状态改动、零确定性影响**。不新增权威状态字段（故无需进入 FNV-1a 状态哈希与由 `SNAPSHOT_VERSION` 定义的快照）、不改帧序 / 命令排序 / 状态哈希编码 / golden hash；`CODEBUDDY.md §5` 硬门禁与形态①反向验证**不适用**，tasks **不放** `tests/determinism.rs` 重跑任务（不臆造内核改动）。不影响 ADR 0002 已验证的 Windows / Debian 12 x86_64 逐字节比对，也不改变 macOS / ARM64 / 其它 rustc 版本的待验证项口径。
- **资产 / 法律边界**：零暴雪资产、零 MPQ 派生 JSON / PNG / GLB / 音效入库；`Cargo.lock` 不变、不登记 `NOTICE.md`、不新增第三方依赖；五个只读参考项目不变（矩阵 T1–T7 均不命中，逐条判定见 `design.md`「## 参考项目对照」）。
- **代码 / 系统**：本轮改动仅落在 `openspec/changes/tools-scripts-docker-layout/`；apply 阶段按 B0 → B1 → B2 → B3 批次串行、一次一个 owner，不同时改多 owner 文件（`CODEBUDDY.md §8` / §9）。成文 owner 为 `spec-steward`；B0 搬运与 `.codebuddy/settings.json` 三行由用户手动改、B1 归 `tooling-owner`、B2 归 `spec-steward`、B3 归 `docs-owner` / leader。
- **门禁 / CI**：统一门禁入口由 `python tools/verify_all.py` 改为 `python tools/scripts/verify_all.py`；CI `verify` / `conventions` job 双平台矩阵跑同一入口的语义不变，仅 `run:` 字面同步。真容器验收本机 `docker: command not found`（已实测），只能列「待人工」。
- **史料边界**：`tools/verify_all.py:207-246` 的 `spec_gate_check()` 只校验 active change 目录内四件套，不含 decision-memo / 主 specs / archive；7 个 active change 规格门均 `status: approved` + `fingerprint`。改任一 approved 四件套即指纹失配、须按 `CODEBUDDY.md §8` 重走规格门，故一律不改。
