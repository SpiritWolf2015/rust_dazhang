# Design

## Context

现状与动机见 `proposal.md` / `## Why`。仓库内可打开锚：`.github/workflows/ci.yml:44-49`（`verify` job 双平台矩阵）、`:58-64`（`Setup protoc` 步 `uses: arduino/setup-protoc@v3` + `version: "31.1"` + `repo-token`）、`:1-6`（头部注释「run 只写单行命令、不含 shell 语法；平台差异由 tools/verify_all.py 内部（os.name）处理」）、`:76-80`（Setup Python / Node / OpenSpec CLI / `python tools/verify_all.py`）；protoc 31.1 单一真值口径见 `README.md:64`、`CONTRIBUTING.md:27-31,37`、`tools/dazhang.py:34`（`PROTOC_VERSION = "31.1"`）、`docs/decisions/0005-protobuf-payload.md:41`（§3「锁定 `prost` / `prost-build` 版本并写入 `Cargo.lock`；代码生成结果在 CI 的 Windows / Linux 双平台必须字节一致」）。本机 `protoc --version` = `libprotoc 31.1`；告警根因与 v31.1 release 资产为仓库文件外证据（`decision-memo.md` C2 / C3）。

参考对照报告由 `reference-researcher` 已产出、经 leader 转达（本会话，仓库文件外证据）；矩阵判定 **T1–T7 均无命中**（`docs/references/UPSTREAM.md:104-112`、`:114` 交叉注记），按 `:118` 本不强制出报告，此处如实登记、不臆造对照结论。逐条判定见「## 参考项目对照」。

本 change 为**非玩法 / CI 工具链维护** change：不引用 `docs/references/WC3-MELEE-RULES.md` 的规则编号、不落 1.0 范围 S1–S6（`openspec/config.yaml:54,60,66,72`、`CODEBUDDY.md §9`）。引用 ADR 0005（主）、ADR 0001（资产 / 法律零影响）、ADR 0002（确定性契约零影响），均不改 ADR 正文。阶段按 `openspec/config.yaml rules.proposal` 的 P0–P5 口径：P0–P6 已归档（`CODEBUDDY.md §1`），本 change 属路线图之后的 CI 工具链维护，不对应任一分期。

> 实现细节归位：spec 只保留可观察行为（SHALL/MUST + WHEN/THEN）；资产名 / `GITHUB_PATH` / 平台判断、验收命令、锚与 owner 缺口统一落在 `design.md`（D1–D7）、`tasks.md` 与 `decision-memo.md`「承重约束」。新 capability `ci-protoc-provisioning` 的选取依据见 `proposal.md` Capabilities 与 `decision-memo.md` C13。

## Goals / Non-Goals

**Goals:**

- 以跨平台 Python 脚本直接安装固定版本 protoc 31.1，替换 `arduino/setup-protoc@v3`，彻底消除 `Node.js 20 is deprecated` 警告（最终验收为 CI annotations，人工核对、不标通过）。
- 双平台各按官方 v31.1 release 资产名下载解压、注入 `GITHUB_PATH`、校验 `protoc --version`，未知平台 / 下载失败 / 解压失败 / 版本不符显式失败不静默降级。
- 守住 ADR 0005 §3 的「双平台同版本 protoc 保证 `prost-build` 生成结果与字节编码一致」、ADR 0002 确定性契约零影响（三版本号 19 不 bump、golden hash 不重取、无新增权威状态）、ADR 0001 零资产与零新依赖边界。
- 保留 `ci.yml` 双平台矩阵与 `python tools/verify_all.py` 单行入口，遵守 `CODEBUDDY.md §2` 跨平台工具脚本体例；如实登记 owner 归属缺口与参考缺口。

**Non-Goals:**

- 不升级 protoc 版本、不改其它 action 版本 / `node-version 24`（`b309839` 已完成）、不改 `w3net.proto` / `Cargo.lock` / `NOTICE.md`、不改 README / CONTRIBUTING 的 31.1 真值口径。
- 不动 `crates/w3-core/` / 权威状态 / 三版本号 19 / golden hash / `SNAPSHOT_VERSION` 定义的快照，不改 ADR 正文、不新增 capability 之外的主 spec。
- 不写 `.ps1` / `.sh` / `.bat` / `.cmd`、不维护两套平台脚本、不把 protoc 二进制 / zip / MPQ 派生数据入库；不引入社区 fork / 其它第三方 action / Java 或 Gradle 依赖。
- 不改 `UPSTREAM.md` 矩阵 / `.codebuddy/agents/` 定义 / 参考项目数量；不在成文期实施代码、不自填 `status: approved`、不 `push` / `fetch` / `pull` / `clone` / `archive`。

## Decisions

> 每个决策列被否备选（alternatives considered）并关联 ADR 0002，说明对跨平台确定性的影响与分层依赖。统一口径：本 change 改的是 **CI 工具链供应方式**，脚本与 `ci.yml` 都不进权威状态 / FNV-1a 状态哈希 / 由 `SNAPSHOT_VERSION` 定义的快照；「跨平台确定性」在此只指**工具链在 Windows / Linux 双平台装到同一版本 protoc 31.1、使 `prost-build` 生成结果字节一致**（ADR 0005 §3），MUST NOT 据本 change 声称 ADR 0002 的模拟内核跨平台确定性已达成（该文复核记录中 macOS / 其它 CPU 架构 / 其它 rustc 版本仍属待验证项）。三版本号与改动前 HEAD 一致、不 bump，golden hash 与改动前 HEAD 基线逐字节一致、不重取（当前核对锚 `crates/w3-core/src/snapshot.rs:159-160`、`crates/w3-net/src/packet.rs:97`、34 个 `#[test]`，仅作核对、不写成易过时锁定值），由 `tasks.md` 第 4 组回归前后比对锁定。

### D1 由跨平台 Python 脚本直接安装官方 v31.1 release protoc

**决定**：新增 `tools/setup_protoc.py` —— 纯 Python 标准库、`#!/usr/bin/env python3`、中文 docstring / 注释、英文结构化 `key=value` 输出、UTF-8 无 BOM / LF / 末尾换行 / 无行尾空格；按 `os.name` / `platform.machine()` 把 `ubuntu-latest` 映射到 `protoc-31.1-linux-x86_64.zip`、`windows-latest` 映射到 `protoc-31.1-win64.zip`，从 protobuf 官方 v31.1 release 下载、解压到 CI runner 临时目录，把解压出的 `bin` 追加到 `GITHUB_PATH`。只用标准库（`urllib.request` / `zipfile` / `pathlib` / `os` / `platform` / `sys`），不写本机绝对路径进日志、不写任何仓库文件。

**备选（alternatives considered）**：① **保留 `arduino/setup-protoc@v3` 接受 `Node.js 20 is deprecated` 警告**（否决：根因在该 action 官方 master `action.yml` 仍 `node20`、v3.0.0 无 node24 版本、PR #113 未合并，runner 已默认 Node 24 / 移除 Node 20，靠本项目升级其它 action 消不掉，用户明确要求「彻底消除」，`decision-memo.md` C2 / R1）；② **用社区 fork / 另一个第三方 protoc action**（否决：把「谁来装」继续外包给第三方 action、同样受 Node 运行时弃用周期支配，且引入新第三方依赖面，与 `CODEBUDDY.md §2` 跨平台 Python 工具链体例不符，R2）；③ **升级 protoc 版本**（否决：用户明确「不是升级 protoc 版本，protoc 仍 31.1」，且会破坏 ADR 0005 §3 双平台字节一致契约与 31.1 单一真值口径，C5 / R3）；④ 写 `.ps1` / `.sh` 或维护两套平台脚本（否决：`CODEBUDDY.md §2` / `tools/check_source_conventions.py:31,120` 硬红线）；⑤ 把 protoc 二进制 / zip 提交进仓库离线取用（否决：工具二进制入库违反 `CODEBUDDY.md §6` / ADR 0001 零资产边界）；⑥ 保留 `repo-token: ${{ secrets.GITHUB_TOKEN }}`（否决：去掉 `uses` 后无第三方 action 需要 token，最小权限面）。

**ADR 0002 / 跨平台确定性**：**零影响**。脚本只在 CI runner 临时目录准备工具二进制、不进权威状态 / 状态哈希 / 快照、不新增权威状态字段、不改 `step()` / `ExecuteFrame→PlayerId→Sequence→Arrival` 排序、不 bump 三版本号。跨平台效果是 `ubuntu-latest` / `windows-latest` 装到**同一版本** `libprotoc 31.1`，使 `prost-build` 生成结果满足 ADR 0005 §3 的字节一致前提；这是工具链供应一致性，不是模拟内核确定性新结论。

**架构原则 / 分层依赖**（`openspec/config.yaml:42-48`）：SRP —— 一个脚本只做「下载解压 + 注入路径 + 校验版本」，门禁逻辑仍归 `verify_all.py`；DIP / 分层 —— 脚本只依赖 Python 标准库与 CI 提供的 `GITHUB_PATH` 文件，不被任何 crate 反向依赖，`w3-core` 零依赖边界不变；显式失败不静默降级由 D3 承接；`os.name` 分支只在脚本内、不维护两套实现（`CODEBUDDY.md §2`）。

### D2 版本锁定 31.1、`protoc --version` 校验与 `GITHUB_PATH` 注入

**决定**：脚本内以常量锁定 `PROTOC_VERSION = "31.1"` 与两个 release 资产名（与 `tools/dazhang.py:34` / `ci.yml:63` / `README.md:64` / `CONTRIBUTING.md:37` 单一真值口径一致），解压后执行 `protoc --version` 校验输出为 `libprotoc 31.1`，通过才把 `bin` 目录追加到 `GITHUB_PATH`（GitHub Actions 约定的单行追加，后续步骤可见）。CI `Setup protoc` 步去掉 `version: "31.1"` 输入后，31.1 口径由脚本常量而非 action 输入承接。

**备选（alternatives considered）**：① 不做版本校验、只依赖资产名（否决：无法捕获 release 资产错配 / 压缩包内版本漂移，违反 `CODEBUDDY.md §5` 显式失败）；② 把 31.1 写死进 spec requirement 正文（否决：口径是工程参数且与 `openspec/config.yaml:13` 同类易漂移项，写进权威 spec 会让调参触发 `CODEBUDDY.md §8` 规格解锁；spec 用行为式 SHALL + scenario 点名资产名即可）；③ 改用 `GITHUB_ENV` 或改系统 `PATH`（否决：`GITHUB_PATH` 是 Actions 对「向后续步骤追加可执行目录」的标准机制，语义最窄、与 `ci.yml:5` 单行 run 口径一致）；④ 依赖 runner 预装 protoc / 用 `setup-python` 装 `grpcio-tools`（否决：版本不可控、引入 Python 第三方依赖面、与 31.1 单一真值口径冲突）。

**ADR 0002 / 跨平台确定性**：**零影响**。版本常量、`GITHUB_PATH` 内容与 `protoc --version` 输出都是构建期工具信息，不进状态哈希 / 快照、不改冻结输入边界（ADR 0004 的 `f64` 坐标 / 定点单位契约不受影响）；版本校验正是守住 ADR 0005 §3 双平台同版本前提的机械手段，不新增哈希字段。

**架构原则 / 分层依赖**：避免重复定义（单一真值口径由脚本常量承接、文档不改）、参数与策略分离（OCP：版本常量集中，将来若真要升级须另立 change 重评 ADR 0005）；`ci.yml` 的 `run` 仍单行、平台差异在脚本内判断（`CODEBUDDY.md §4`）。

### D3 显式失败不静默降级与「缺陷态验红」口径

**决定**：未知平台、下载失败（含非 200 / 超时）、解压失败（含 zip 损坏 / 缺 `bin/protoc`）、版本不符 MUST 以英文结构化错误文本（如 `problem=...`）与非零退出码显式失败，MUST NOT 静默降级、MUST NOT 回落到系统 protoc 或其它版本、MUST NOT 写 `GITHUB_PATH`、MUST NOT 把中文路径 / 消息拼进日志（`CODEBUDDY.md §3` / §5）。`tasks.md` 含一条「故意改错 release 资产名 / 版本号 → 报红 → 恢复 → 复跑通过」的**脚本缺陷态验红**任务。**该验红是工具脚本自身失败路径有效性的自证，不是 `CODEBUDDY.md §5` 形态①「涉及 `w3-core` 权威状态 / 帧序 / 命令排序 / 状态哈希 / 快照的新增或修改回归测试」的反向验证，两者 MUST NOT 混淆**（`p14-ai-workflow-guardrails/design.md` D4 先例）。

**备选（alternatives considered）**：① 失败时静默回落到 runner 预装 protoc（否决：掩盖版本漂移、违反显式失败硬红线、破坏 ADR 0005 §3 同版本前提）；② 只输出英文 warn 并继续（否决：CI 会在后续 `cargo test --workspace` 处以难定位的失败暴露，等于静默降级）；③ 把缺陷态验红措辞写成 §5 形态①并据此改 `w3-core` / 重跑 determinism（被否且 MUST NOT 混淆：本 change 零内核改动、不新增 `w3-core` 回归测试，§5 硬门禁与形态①不适用；`cargo test -p w3-core --test determinism` 仅作零影响完成判据）；④ 只跑正常态「全绿」不自证（否决：无法证明失败路径真的会拦）。

**ADR 0002 / 跨平台确定性**：**零影响**。错误文本、退出码、验红临时改动都为构建期工具输出，不进状态哈希 / 快照 / `first_difference()`、不改命令排序、不 bump 三版本号；验红临时改动用完即恢复、不污染工作树。

**架构原则 / 分层依赖**：守住 `openspec/config.yaml:45`「显式失败不静默降级」硬红线与诚实边界（不把工具自证冒充内核确定性验证）；失败在脚本内终止、不扩散到门禁 / crate 层。

### D4 `ci.yml` 单步替换、双平台矩阵与统一门禁不变

**决定**：`.github/workflows/ci.yml:60-64` 的 `Setup protoc` 步改为单行 `run: python tools/setup_protoc.py`（`name: Setup protoc` 可保留），去掉 `uses` / `with.version` / `with.repo-token`；`:44-49` 矩阵 `[ubuntu-latest, windows-latest]`、`:76-80` 的 Setup Python / Node / OpenSpec CLI / `python tools/verify_all.py`、`:1-6` 头部注释与 `:58-59` 的 ADR 0005 注释全部零改动。`conventions` job（`:15-42`）不依赖 protoc、不改。必要时同步 `CONTRIBUTING.md:27-28` 的「`setup-protoc` 提供」措辞，属 `docs-owner` 可写范围、是否纳入本 change 由用户拍板（如实登记为待确认项）。

**备选（alternatives considered）**：① 改矩阵 / 把安装拆到 `conventions` job（否决：超过 Scope、破坏 `CODEBUDDY.md §4` 双平台跑同一入口口径）；② 顺带再改其它 action 版本 / `node-version`（否决：`b309839` 已完成，且与 node20 弃用根因无关，C1 / R4）；③ 用 composite action 或 `run` 多行含 shell 语法（否决：`ci.yml:1-6` 头部注释口径、`CODEBUDDY.md §4`「run 只写单行命令、不含 shell 语法」）；④ 把 `repo-token` 保留给脚本下载（否决：官方 release 资产为公开资源、无需 token，最小权限面）。

**ADR 0002 / 跨平台确定性**：**零影响**。`ci.yml` 是流水线配置、不进权威状态 / 哈希 / 快照；双平台矩阵保留意味着 `python tools/verify_all.py` 仍在 Windows / Linux 跑同一入口验证工具链跨平台（`CODEBUDDY.md §4`），MUST NOT 被表述为 ADR 0002 模拟内核跨平台确定性已验证（该结论归 `openspec/specs/cross-platform-determinism/spec.md`）。

**架构原则 / 分层依赖**：SRP / ISP —— 一个 change 只替换一个 CI 步与新增一个脚本，不把文档收口、action 升级、矩阵调整混进同一改动；`w3-core` 不反向依赖上层、`tools/` 不被 crate 引用的分层不变（`openspec/config.yaml:44-46`）。

### D5 owner 归属如实登记与「一个 change 一个 owner」如何满足

**决定（如实登记，不臆造已确认归属）**：`CODEBUDDY.md §9` owner 表与 `.codebuddy/agents/*.md` 中**没有 tooling / CI owner**，`tools/` 与 `.github/` 不在任何 owner 明文可写范围 —— `docs-owner.md:16`「不得修改 Rust 源码、`.codebuddy/settings.json`、CI 配置或 `openspec/`」、`spec-steward.md:17`「不得修改任何 Rust 源码、CI 配置或权限配置」、`content-owner.md:17` / `sim-owner.md:17` / `net-owner.md:20` / `client-owner.md:20` 均排除 `tools/`（`decision-memo.md` C12）。历史同类缺口由用户 2026-12-09 拍板扩展 `content-owner` 定义收口（`2026-12-09-export-gltf-texture-case/decision-memo.md` P3）；本 change 沿用该先例，**同步 `.codebuddy/agents/` 定义不在本轮可写范围、不得自行改 agent 定义**，登记为待确认项、由用户 / leader 在 apply 前拍板。若 `CONTRIBUTING.md` 措辞确需同步，则触及 `docs-owner` 可写范围，是否纳入本 change 亦待拍板（不预先扩成多 owner）。

**「一个 change 一个 owner」如何满足**：本 change 的实现面是「一个新增脚本 + 一个 CI 步」（可加一处文档措辞），tasks 不写跨 owner 混合作业、不写多 owner 批次；待用户拍板后由**单一 owner** 执行 `/opsx:apply`，配一个只读 `critic` 做代码门，符合 `CODEBUDDY.md §8` / §9。若拍板结果为「扩展某既有 owner 的可写范围」则由主 agent 先同步定义、再委派该 owner；成文期不指定 owner、不回填批准记录。

**备选（alternatives considered）**：① 由 `docs-owner` 承接（否决：明写不得改 CI 配置、且 `tools/` 不在其可写范围）；② 由 `spec-steward` 自行改 `.codebuddy/agents/` 补齐（否决：超出本轮可写范围，且 `spec-steward` 明写不得改 CI 配置）；③ 指定任一 crate owner 硬凑（否决：`sim-owner` / `content-owner` / `net-owner` / `client-owner` 明示边界均不覆盖 `tools/` / `.github/`）；④ 多 owner 并行承接（否决：`CODEBUDDY.md §8`「一个 change 一个 owner，配一个只读 critic」）；⑤ apply 阶段再定、成文期不登记（否决：规格门批准时须先消解归属缺口，否则 apply 无合法实现所有者，违反 `CODEBUDDY.md §9` 串联；故如实登记为待确认项而非跳过）。

**ADR 0002 / 跨平台确定性**：owner 边界是协作约定、不改代码与依赖图，不进权威状态 / 哈希 / 快照；即使后续同步 agent 定义，仍属治理文件变更、不影响 ADR 0002 冻结输入边界与 `w3-core` 零依赖。

**架构原则 / 分层依赖**：归属清晰是 SRP 在协作层的映射；不改分层依赖图、不引入新 crate 或新依赖（`openspec/config.yaml:42-48`）。

### D6 参考对照按矩阵判定无 T1–T7 命中、参考缺口如实登记

**决定**：按 `openspec/config.yaml:67`（`rules.design`）与 `CODEBUDDY.md §9`，`reference-researcher` 报告判 `UPSTREAM.md:104-112` 矩阵 **T1–T7 均无命中**（CI 工具链不属内核 / 格式 / 玩法 / 场景 / 网络 / 引擎架构语义），按 `:118` 本不强制出报告、leader 已按 §9 走完；「## 参考项目对照」据实登记「无命中 + 依据」、边界核实（非承重约束）、参考缺口与许可证核对，不编造对照结论、不引入新的参考项目锚作承重依据。

**备选（alternatives considered）**：① 判 T7 命中以 `ConcordRTS` 作 CI 脚本参考（否决：T7 指平台适配层私有实现 / 逐字节验收方法论即 win32/headless 引擎适配与模拟推进，`ConcordRTS/API.md:316,322`、`README.md:30,43`；凑 T7 会踩 `UPSTREAM.md:35`/`:112`「自述验收不作已验证事实」）；② 判 T3 资产管线命中（否决：`godot_warcraft3` 的 SLK / 地图 / MDX 管线与 protobuf 生成工具链无关，`ci.yml:58-59` 已把 protoc 定位为 `prost-build` 工具、ADR 0005 §3）；③ 把 `WarsmashModEngine` 的 Gradle 插件或 `ConcordRTS/API.md:957,991,1007` 引擎呈现层软件回退推作本项目 CI 失败策略（否决：AGPLv3 仅借鉴语义、禁止复制代码、不引 Java 依赖；呈现层语义不作 CI 事实来源）；④ 跳过「## 参考项目对照」小节（否决：`CODEBUDDY.md §9` / `openspec/config.yaml:67` 与 `critic` 第 12 项对小节存在性的复核）；⑤ 把 `vera20k` 的「跨平台 Python 脚本 + 三平台矩阵」形态冒充「装固定版本 protoc」先例（否决：形态旁证不是先例，参考缺口必须如实登记、回到用户拍板，`UPSTREAM.md:122`）。

**ADR 0002 / 跨平台确定性**：只读参考、不复制代码、不引入依赖，依赖图与产物不受影响；`ADR 0001:66-73` 四项复核点未触发、无需 ADR 0001 复核点重评（`decision-memo.md` C11）。

**架构原则 / 分层依赖**：守住 `openspec/config.yaml:46`「只读参考不复制代码」硬红线；不引入 Java / Gradle / Godot / Node 工具链，分层依赖图零变化。

### D7 整体边界与 capability 归属

**决定**：零 `w3-core` 权威状态改动、不进状态哈希 / 快照 / `first_difference()`、不 bump 三版本号（仍 19）、golden hash 不重取、不动资产、不新增第三方依赖、不改 ADR 0001 / 0002 / 0005 正文；以 `python tools/check_encoding.py` / `cargo fmt --all -- --check` / `cargo test -p w3-core --test determinism`（34 passed，仅作零影响判据）/ `cargo test --workspace` / `python tools/verify_all.py` / `openspec validate ci-protoc-direct-install` 保证整体不回归。capability 归属按 `openspec instructions proposal` 先核 `openspec list --specs` / `openspec show <id> --type spec --json --no-scenarios`：`verification-cli`（`--fingerprint` 只读查询）、`cross-platform-determinism`（golden hash 离线验证且「CI 集成边界与门禁」明写 MUST NOT 改 `.github/workflows/ci.yml`）、`linux-platform-backend`（winit x11 条件依赖，其「双平台统一门禁与资产扫描不变」为含 `arduino/setup-protoc@v3` / Node 20 口径的归档历史快照）、`content-import`（本机导出 YAML 读取）四者边界均非「CI 固定版本工具链供应」，故新增一个最小 capability `ci-protoc-provisioning`，不硬凑近重复 MODIFIED delta、不 `skip_specs`（本 change 有明确的 spec 级可观察行为）。

**备选（alternatives considered）**：① 把需求塞进 `verification-cli` 或 `linux-platform-backend` 作 ADDED / MODIFIED（否决：造出近重复 / 错配 capability，违反 instructions 的「Choose a cohesive boundary」与本轮「勿新增近重复 capability」，且 MODIFIED 会触及含陈旧口径的历史 requirement）；② `skip_specs: true`（否决：instructions 只允许「no spec-level behavior change」时用，本 change 有双平台资产名 / `GITHUB_PATH` / 版本校验 / 显式失败等可观察行为）；③ 借本 change 收口主 spec 的历史 `Node 20` / `setup-protoc@v3` 口径或改 ADR 正文（否决：超 Scope、会引入第二个 owner 并触发规格解锁，`CODEBUDDY.md §8`）。

**ADR 0002 / 跨平台确定性**：**零影响**。不新增权威状态（故无需进入状态哈希或由 `SNAPSHOT_VERSION` 定义的快照）、不改 `step()` / 命令排序 / 状态哈希编码；跨平台确定性待验证项（macOS / ARM64 / 其它 rustc）不因本 change 变化、不声称达成。

**架构原则 / 分层依赖**：唯一状态所有者、只读参考不复制代码、显式失败、诚实边界（不改主 spec 的历史快照口径、如实登记 archiving 前复核）。

## 参考项目对照

> 报告由 `reference-researcher` 已产出、经 leader 转达（本会话，仓库文件外证据），在写本 `design.md` 之前完成；矩阵判定 **T1–T7 均无命中**（`docs/references/UPSTREAM.md:104-112`、`:114` 交叉注记、`:118` 触发时机）。按 `openspec/config.yaml:67` 与 `CODEBUDDY.md §9` 落本节，逐条列「项目 / 路径 / 借鉴 / 不借鉴（含许可证理由）/ 可核验锚」；**据实登记无命中，不编造对照结论**。五项目只读、不复制代码（ADR 0001）。固定提交见 `UPSTREAM.md:11-15`。

**矩阵逐条判定（均无命中）**：

| 矩阵 | 主参考项目 / 路径 | 借鉴 / 不借鉴 | 锚 |
|---|---|---|---|
| T1 确定性内核 / 状态哈希 / 快照（`UPSTREAM.md:106`，`vera20k`） | `vera20k` `src/net/` | 不借鉴：只换 CI 装 protoc 的方式，不改内核 / 哈希 / 快照、不 bump 三版本号；GPLv3 + Section 7 只在真复制代码时进入（ADR 0001） | `docs/references/UPSTREAM.md:106,119`；`decision-memo.md` C8 / C10 |
| T2 移动 / 寻路 / 帧阶段（`UPSTREAM.md:107`，`rts_kernel_cs`） | `rts_kernel_cs` `docs/FRAMEWORK.md` | 不借鉴：不触及移动 / 寻路；其 `double` 路线本就不采用（ADR 0002） | `docs/references/UPSTREAM.md:107,119`；`decision-memo.md` C10 |
| T3 WC3 数据格式 / SLK / 资产管线（`UPSTREAM.md:108`，`godot_warcraft3`） | `godot_warcraft3` `docs/data/` `tools/slk-export/` | 不借鉴：protoc 属 protobuf 生成工具链（`ci.yml:58-59` / ADR 0005 §3），非 SLK / 地图 / MDX 资产管线；MIT 但无代码复制 | `docs/references/UPSTREAM.md:108,119`；`.github/workflows/ci.yml:58-59`；`decision-memo.md` C10 |
| T4 玩法语义 / JASS / 技能（`UPSTREAM.md:109`，`WarsmashModEngine`） | `WarsmashModEngine` `jassparser/` 等 | 不借鉴：非玩法 change、不引用 `R-x.y`；**AGPLv3 仅借鉴语义、禁止复制代码、不引 Java / LibGDX 依赖** | `docs/references/UPSTREAM.md:53,109,119`；`openspec/config.yaml:67` |
| T5 场景 / 相机 / HUD / Melee 初始化（`UPSTREAM.md:110`，`godot_warcraft3`） | `godot_warcraft3` `packages/` | 不借鉴：protoc 与场景装配 / HUD 无关；MIT 但无代码复制 | `docs/references/UPSTREAM.md:110,119`；`decision-memo.md` C10 |
| T6 网络传输 / relay（`UPSTREAM.md:111`，`vera20k`） | `vera20k` `src/net/` | 不借鉴：不改 W3N1 帧头 / relay / proto schema（ADR 0005）；`PROTOCOL_VERSION` 仍 19 | `docs/references/UPSTREAM.md:111,119`；`crates/w3-net/src/packet.rs:97` |
| T7 通用 RTS 架构 / 平台适配与跨平台逐字节验收方法论（`UPSTREAM.md:112`，`ConcordRTS`） | `ConcordRTS` `API.md:316,322` `README.md:30,43` | 不借鉴：T7 指 win32/headless 引擎适配与模拟推进，凑 T7 会踩 `UPSTREAM.md:35`/`:112`「自述验收不作已验证事实」；RA2/YR 专属格式 / 规则不作 WC3 事实来源、README 自述验收不作本项目已验证事实；GPL-3.0-only 与本项目 GPLv3 同族、只读不复制不引依赖 | `docs/references/UPSTREAM.md:35,112,114,119`；`decision-memo.md` C10 |

**边界核实（报告结论，非承重约束、不冒充借鉴）**：

- `ConcordRTS`（GPL-3.0-only）无 `.github/`；`API.md:314-322,733-757` 的「借鉴无；不借鉴平台适配层 / RA2 专属 / README 自述验收」；`API.md:957,991,1007` 的显式失败 / 软件回退属**引擎呈现层**，不据此推 CI 脚本失败策略。锚：报告（本会话 leader 转达）、`docs/references/UPSTREAM.md:114`。
- 唯一带 CI 且涉 protoc 者：`WarsmashModEngine/build.gradle:106-110`、`.github/workflows/ci.yml:50-51` 走 Gradle 插件 —— **不冒充本项目口径**、AGPLv3 不复制代码 / 不引 Java 依赖。锚：报告（本会话 leader 转达）、`docs/references/UPSTREAM.md:53,96,109`。
- 形态旁证（非先例）：`vera20k/.github/workflows/python-tools.yml:10-23` 仅「跨平台 Python 脚本 + 三平台矩阵」形态；`vera20k` 为 GPLv3 + Section 7，只在真复制代码时进入（ADR 0001），本 change 不复制。其余 CI 口径：`rts_kernel_cs/.github/workflows/windows.yml:11-15`、`WarsmashModEngine/.github/workflows/ci.yml:19-25,59-63`；`godot_warcraft3` 无 `.github/`；workflows 全量检索无 `protoc` / `setup-protoc` / `node20` / `deprecated` 命中。锚：报告（本会话 leader 转达）、`docs/references/UPSTREAM.md:11,50,96`。

**参考缺口（如实登记，不臆造）**：五个只读参考项目均无「CI 用跨平台脚本装固定版本 protoc / 消除第三方 action 运行时弃用」先例；方案由用户 P1 / P3 拍板为本项目自定工具链形态，缺口按 `UPSTREAM.md:122` 回到用户拍板、不自行补答案、不冒充已有先例（`decision-memo.md` C11 / P4 / 待确认项）。

**许可证与边界小结**：不触及 AGPLv3 / Section 7 / 资产派生，无代码复制、无新依赖（protoc 为工具二进制不入库，`ADR 0001:63` / `CODEBUDDY.md §6`）；`ADR 0001:66-73` 四项复核点均未触发，**无需 ADR 0001 复核点重评**；`WarsmashModEngine` 仅借鉴语义、禁止复制代码为 `openspec/config.yaml:67` 硬要求。锚：`docs/decisions/0001-license.md:63,66-73`；`docs/references/UPSTREAM.md:11-15,53,96,109,114`；`openspec/config.yaml:62-67`；`decision-memo.md` C11。

## Risks / Trade-offs

- [Risk] 官方 v31.1 release 资产名 / 下载 URL 变更或网络失败导致 CI 装不上 protoc → Mitigation：D1 常量锁定两个资产名、D3 下载 / 解压 / 版本四类失败以英文报错非零退出、不静默降级；`tasks.md` 缺陷态验红覆盖资产名错位；CI 双平台实际验证属人工 push 后核验、不标通过。
- [Risk] `GITHUB_PATH` 未生效或路径带 zip 内目录层级，后续 `prost-build` 找不到 protoc → Mitigation：D2 解压后先 `protoc --version` 校验再注入路径、注入的是解压出的 `bin` 目录；spec 的 `#### Scenario: GITHUB_PATH 注入与后续步骤可用` 给出可执行验证。
- [Risk] 把「双平台 prost-build 生成结果字节一致」误当 ADR 0002 模拟内核跨平台确定性已达成 → Mitigation：Decisions 导语与 D1 / D4 明确限定为 ADR 0005 §3 工具链供应一致性；三版本号不 bump / golden hash 与改动前 HEAD 基线一致且不重取由 `tasks.md` 4.1 前后比对锁定。
- [Risk] owner 归属缺口未消解导致 apply 阶段无可写 owner，或同步 `CONTRIBUTING.md` 引入第二个 owner → Mitigation：D5 如实登记缺口与建议、列入 `decision-memo.md` 待确认项；不在成文期臆造归属、不改 agent 定义、不预先扩成多 owner。
- [Risk] 参考缺口被误填成「已有先例」或凑 T7 命中 → Mitigation：D6 /「参考项目对照」据实登记无 T1–T7 命中与缺口、边界核实标为非承重约束；由 `critic` 第 12 项复核该判定，若改判命中须补报告并回到用户拍板。
- [Risk] `spec_gate_check()` 对 `status: pending` 报 fail-closed，被误当失败去 self-approve / 写「## 省略说明」 → Mitigation：`decision-memo.md` C9 / R6 与 D7 如实登记为预期信号、不绕过、不填指纹 / `approved_by` / `date`（p13 C11 先例）。
- [Risk] 新脚本违反中文注释 / 英文输出 / UTF-8 无 BOM / LF 或出现平台专属脚本后缀 → Mitigation：`tasks.md` 3.1 / 4.2 跑 `python tools/check_encoding.py` / `python tools/check_source_conventions.py` / `python tools/verify_all.py`；`check_code_budget.py` 只统计 `crates/**/*.rs`、不受 `tools/*.py` 影响。

## Migration Plan

1. 由用户拍板消解 owner 归属缺口（D5）与参考缺口（D6）后，按 `CODEBUDDY.md §8` / §9 由 `critic` 出规格门报告、人拍板批准并回填 `status: approved` + 四件套指纹；此后规格锁定。
2. 单一 owner 在 apply 阶段落地 `tools/setup_protoc.py`（D1 / D2 / D3）、把 `ci.yml` 的 `Setup protoc` 步改为单行 `run`（D4）、必要时按拍板结论同步 `CONTRIBUTING.md:27-28` 措辞；执行脚本缺陷态验红与本地门禁（`tasks.md` 第 1–4 组）。
3. 完成判据：`cargo test -p w3-core --test determinism` 34 passed 且三版本号仍 19、golden hash 与改动前 HEAD 基线一致且不重取、`cargo fmt --all -- --check` / `python tools/check_encoding.py` / `python tools/check_source_conventions.py` / `cargo test --workspace` / `python tools/verify_all.py` / `openspec validate ci-protoc-direct-install` 通过、本地中文提交（`CODEBUDDY.md §3`）。
4. 人工 push → CI 在 Windows / Linux 双平台跑 `python tools/verify_all.py`、核对 annotations 无 `Node.js 20 is deprecated`、核对 `prost-build` 双平台生成一致性 → `/opsx:archive`；归档前由 `spec-steward` 复核主 `openspec/specs/` 只新增 `ci-protoc-provisioning/spec.md`、既有主 spec 零变化（`CODEBUDDY.md §4` / §9）。
5. 回滚：新脚本删除、`ci.yml` 该步恢复 `uses: arduino/setup-protoc@v3` 即可；无运行时迁移、无权威状态 / 快照 / 版本号变更，故**无确定性回滚面**（ADR 0002）。人工项一律不标通过。

## Open Questions

> 以下均为「可安全延后而不改变 specs / approach / task breakdown」的未知项，已登记在 `decision-memo.md`「待确认项」，由用户 / leader 拍板；本轮**不臆造为已定案**。

- **owner 归属**：`tools/` 与 `.github/` 不在任何 owner 明文可写范围内（C12 / D5）；由用户拍板指定单一 owner（或按 `2026-12-09-export-gltf-texture-case` P3 先例扩展某 owner 定义）。该未知不改变 specs / 方案 / 任务分解（实现面单一、一个 owner），只影响 `/opsx:apply` 的执行者指派，故可安全延后至 apply 前。
- **`CONTRIBUTING.md:27-28` 措辞是否同步**：是否纳入本 change、是否触及 `docs-owner` 第二 owner，由用户拍板（D4）。
- **参考缺口**：无先例，方案已由用户 P1 / P3 拍板，缺口如实登记、不臆造（D6 / C11）。
- **CI 双平台实际验证 / annotations 无 node20 警告 / prost-build 双平台生成一致性**：待人工 push 后核验与人工验收，不标通过（D4 / C1 / C5）。
- **规格门批准记录回填**：`status: pending`、`fingerprint` / `approved_by` / `date` / `critic` 报告由用户拍板后由 `spec-steward` 回填，本轮一律不填（C9 / C13 / R6）。
