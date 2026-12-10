# Proposal

## Why

CI 的 `Setup protoc` 步仍用第三方 action `arduino/setup-protoc@v3`（`.github/workflows/ci.yml:60-64`），其官方 master `action.yml` 仍声明 `runs.using: 'node20'`、最新发布 v3.0.0 无 node24 版本，而 GitHub Actions runner 已默认 Node 24 并移除 Node 20，故该 action 被强制跑在 Node 24 上并产生 `Node.js 20 is deprecated` 警告（WebSearch / GitHub API 实取，仓库文件外证据，见 `decision-memo.md` C2）。用户 2026-12-10 明确拍板「新建change做这个替换」，要求以跨平台 Python 脚本直接安装 protoc 31.1、彻底消除该警告；上一轮已澄清「不是升级 protoc 版本，protoc 仍 31.1，变的是谁来装」。

## What Changes

- 新增 `tools/setup_protoc.py`：跨平台纯 Python、只用标准库，按 `os.name` / `platform.machine()` 选择 protobuf 官方 v31.1 release 资产（`protoc-31.1-linux-x86_64.zip` 或 `protoc-31.1-win64.zip`，另有 linux-aarch_64 / osx-* / win32 等），下载、解压、把解压出的 `bin` 目录加入 `GITHUB_PATH`；中文注释 / 英文结构化输出 / 显式失败不静默降级。未知平台、下载失败、解压失败、版本不符 MUST 以英文报错非零退出。
- 把 `.github/workflows/ci.yml` 的 `Setup protoc` 步（`:60-64`）改为单行 `run: python tools/setup_protoc.py`，去掉 `uses: arduino/setup-protoc@v3` 与 `repo-token: ${{ secrets.GITHUB_TOKEN }}`；保留 `verify` job 的双平台矩阵 `[ubuntu-latest, windows-latest]`、`python tools/verify_all.py` 与头部注释（`:1-6`）「run 只写单行命令、不含 shell 语法；平台差异由 tools/verify_all.py 内部（os.name）处理」口径。
- 必要时同步 `CONTRIBUTING.md:27-28` 的「CI 由 `.github/workflows/ci.yml` 的 `setup-protoc` 提供」措辞（如实登记于 `decision-memo.md` 待确认项，不预先声称已改）。
- **明确不纳入**：protoc 版本恒为 31.1、**不升级 protoc**；不改其它 action 版本（`b309839 chore: 升级 CI action 到 Node 24 运行时并同步文档口径` 已完成 checkout@v6 / setup-python@v6 / setup-node@v6 + node-version 24 + README/CONTRIBUTING Node 24，本 change 不再改）；不动 `crates/w3-core/` / 权威状态 / 三版本号 19 / golden hash；不 bump `SNAPSHOT_VERSION` / `SIM_VERSION` / `PROTOCOL_VERSION`；不入库任何二进制或 MPQ 派生数据；不改 `w3net.proto` / `Cargo.lock` / `NOTICE.md`。
- **BREAKING**：无。仅 CI 工具链供应方式替换与一个新增工具脚本，不改运行时 API / 网络协议 / 快照版本 / 玩法；无需 schema 或产物迁移。

## Capabilities

### New Capabilities

- `ci-protoc-provisioning`: 定义 CI 在 `ubuntu-latest` / `windows-latest` 双平台上，以跨平台 Python 脚本从官方 v31.1 release 供应**固定版本** protoc 31.1 的契约 —— 双平台资产名选择、`GITHUB_PATH` 注入、`protoc --version` 版本校验、显式失败不静默降级，以及「不升级 protoc / 不改其它 action 版本 / 不入库二进制 / 零确定性影响」的红线，保证 `prost-build` 双平台生成结果与字节编码一致（ADR 0005）。

**新增最小 capability 的依据（勿新增近重复 capability）**：按 `openspec instructions proposal` 的要求先跑 `openspec list --specs`、再以 `openspec show <id> --type spec --json --no-scenarios` 与 `openspec instructions specs --change ci-protoc-direct-install --json` 核对最相关的既有 capability —— `verification-cli`（2 requirements，只定义 `verify_all.py --fingerprint` 只读指纹查询与参数显式失败，不涉工具链供应）、`cross-platform-determinism`（8 requirements，只定义离线 golden hash 逐字节验证，且「CI 集成边界与门禁」明写 MUST NOT 修改 `.github/workflows/ci.yml`）、`linux-platform-backend`（7 requirements，只定义 winit x11 条件依赖，其「双平台统一门禁与资产扫描不变」是含 `arduino/setup-protoc@v3` / Node 20 口径的归档历史快照）、`content-import`（5 requirements，本机导出 YAML 读取）。四者内聚边界均非「CI 固定版本工具链供应」，把 protoc 安装需求塞进任一者会造出近重复 / 错配 capability（违反 instructions 的「Choose a cohesive boundary」与本轮「勿新增近重复 capability」），故登记**一个新的最小 capability**，不硬凑 MODIFIED delta、不 `skip_specs`（本 change 有明确的 spec 级可观察行为）。

### Modified Capabilities

<!-- 无。本 change 不改动任何既有主 spec 的 requirement；成文期 git diff -- openspec/specs/ 为空。archive 时主 specs 只新增 ci-protoc-provisioning/spec.md，归档前由 spec-steward 复核（CODEBUDDY.md §8）。 -->

## Impact

- **ADR / 阶段**：以 ADR 0005（`docs/decisions/0005-protobuf-payload.md` §3「锁定 `prost` / `prost-build` 版本并写入 `Cargo.lock`；代码生成结果在 CI 的 Windows / Linux 双平台必须字节一致」）为主要依据；ADR 0001（资产与法律）、ADR 0002（确定性契约）声明零影响，三项 ADR 正文均不改；ADR 记「为什么决定」、spec 记「系统该做什么」（`CODEBUDDY.md §8`）。按 `openspec/config.yaml rules.proposal` 的 P0–P5 阶段口径：P0–P6 路线图已全部实施并归档（`CODEBUDDY.md §1`），本 change 属路线图之后的 **CI 工具链维护**，不对应 P0–P5 任一分期、不新增玩法范围、不改 ADR 分期结论。
- **确定性契约零影响（ADR 0002）**：只改 CI 工具链供应与新增工具脚本，不进权威状态 / FNV-1a 状态哈希 / 由 `SNAPSHOT_VERSION` 定义的快照、不改帧序 / 命令排序 / 状态哈希编码、不新增权威状态字段；三版本号与改动前 HEAD 一致且**不 bump**（当前核对值 19：`crates/w3-core/src/snapshot.rs:159-160`、`crates/w3-net/src/packet.rs:97`）、golden hash 与改动前 HEAD 基线逐字节一致且不重取、`git diff -- crates/w3-core/` 为空。tasks 仍含重跑 `cargo test -p w3-core --test determinism`（34 个 `#[test]`）与 `python tools/verify_all.py` 作为**零影响完成判据**，不臆造内核改动；`CODEBUDDY.md §5` 形态①「改坏验红」在本 change 指**脚本缺陷态验红**（改错 release 资产名 / 版本），不是 `w3-core` 权威状态回归测试反向验证，两者不得混淆（`design.md` D4）。
- **资产与法律零影响（ADR 0001）**：protoc 是工具二进制、在 CI runner 临时目录下载使用，**不入库**；无 MPQ 派生 JSON / PNG / GLB / 音效入库，无新增第三方依赖、`Cargo.lock` / `NOTICE.md` 不变；`docs/decisions/0001-license.md:66-73` 四项复核点（引入 `vera20k` 代码 / 引入 AGPLv3 代码 / 转托管联机服务 / 商业双许可）均未触发，**无需 ADR 0001 复核点重评**；无代码复制、无许可证变更。
- **非玩法 change**：不触及单位 / 建筑 / 技能 / 联机 / 回放行为，不引用 `docs/references/WC3-MELEE-RULES.md` 的 `R-x.y` 规则编号、不落 1.0 范围 S1–S6（依据 `openspec/config.yaml:54,60,66,72` 与 `CODEBUDDY.md §9`「WC3 业务规则基线」）；`decision-memo.md`「## 规则文档同步」写「不适用 + 依据」。
- **代码 / 依赖 / owner**：仅新增 `tools/setup_protoc.py`、改 `ci.yml` 一步、可能改 `CONTRIBUTING.md` 措辞；`tools/` 与 `.github/` 不在 `CODEBUDDY.md §9` owner 表任何 owner 明文可写范围内（`docs-owner` 明写「不得修改 ... CI 配置」、`spec-steward` 明写「不得修改 Rust 源码、CI 配置或权限配置」），**owner 归属缺口如实登记为待确认项 / 需用户拍板，不臆造已指定 owner、不自行改 agent 定义**；`design.md` 说明「一个 change 一个 owner」如何满足。
- **参考对照**：`docs/references/UPSTREAM.md:104-112` 矩阵 **T1–T7 均无命中**（`:118` 本不强制出报告，leader 已按 `CODEBUDDY.md §9` 走完 `reference-researcher`），存在「参考缺口」（五项目无「CI 用跨平台脚本装固定版本 protoc / 消除第三方 action 运行时弃用」先例）；`design.md`「## 参考项目对照」据实登记，不编造对照结论；许可证核对无需 ADR 0001 复核点重评（报告结论，见 `decision-memo.md`）。
