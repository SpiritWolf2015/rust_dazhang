# ci-protoc-provisioning Specification

## Purpose

本 capability 定义 CI 构建工具链的固定版本 protoc 供应契约：在 Windows / Linux 双平台矩阵上，由跨平台 Python 脚本从 protobuf 官方 v31.1 release 下载并解压固定版本 protoc 31.1、注入 `GITHUB_PATH`，使 `prost-build` 双平台生成结果与字节编码一致（ADR 0005），并以显式失败取代第三方 action 的运行时弃用警告。契约不新增权威状态、不 bump 三版本号、不入库任何二进制（ADR 0001 / ADR 0002）。

## Requirements

### Requirement: 固定版本 protoc 的双平台供应

CI SHALL 在 `ubuntu-latest` / `windows-latest` 上由跨平台 Python 脚本从 protobuf 官方 v31.1 release 供应固定版本 protoc 31.1；脚本 MUST 只用标准库、按 `os.name` / `platform.machine()` 选 `protoc-31.1-linux-x86_64.zip` 或 `protoc-31.1-win64.zip`，MUST NOT 升级 protoc 版本、MUST NOT 改其它 action 版本。注释中文、运行输出英文（ADR 0005 / `CODEBUDDY.md §2` §3）。

#### Scenario: 双平台资产名选择

- **WHEN** 在 `verify` job 双平台矩阵各执行 `python tools/scripts/setup_protoc.py`
- **THEN** `ubuntu-latest` 取 `protoc-31.1-linux-x86_64.zip`、`windows-latest` 取 `protoc-31.1-win64.zip`，均从官方 v31.1 release 下载；MUST NOT 误取 linux-aarch_64 / osx-* / win32 等其它资产；平台差异在脚本内判断、不维护两套脚本

#### Scenario: GITHUB_PATH 注入与后续步骤可用

- **WHEN** 下载解压成功后脚本把解压出的 `bin` 目录追加到 `GITHUB_PATH`
- **THEN** 后续 `python tools/scripts/verify_all.py` 内 `cargo test --workspace` 的 `w3-net` `build.rs` 能经 `prost-build` 找到同版本 `protoc`；脚本以英文结构化 `key=value` 输出资产名与安装结果、零退出码结束

#### Scenario: 31.1 单一真值口径不被升级

- **WHEN** 审阅本 change 的 `README.md` / `CONTRIBUTING.md` / `tools/dazhang.py` / ADR 0005 与 `ci.yml` 的 diff
- **THEN** `PROTOC_VERSION = "31.1"`（`tools/dazhang.py:34`）与 `version: "31.1"` 口径由脚本常量承接、不升级；`b309839` 已升级的 checkout@v6 / setup-python@v6 / setup-node@v6 + node-version 24 不再改动

### Requirement: 版本校验与显式失败不静默降级

`protoc --version` MUST 校验为 `libprotoc 31.1`；未知平台、下载失败、解压失败、版本不符 MUST 以英文结构化错误文本与非零退出码显式失败，MUST NOT 静默降级、MUST NOT 回落到系统 protoc 或其它版本、MUST NOT 把中文路径或消息拼进日志（`CODEBUDDY.md §3` / §5）。

#### Scenario: 版本校验通过

- **WHEN** 解压并注入 `GITHUB_PATH` 后执行 `protoc --version`
- **THEN** 输出为 `libprotoc 31.1`、版本校验通过、脚本零退出码；本机 `protoc --version` 同值可作核对锚

#### Scenario: 缺陷态验红（改错资产名 / 版本）

- **WHEN** 故意改错 release 资产名、把版本号改成非 31.1，或模拟下载失败 / 解压失败后运行脚本
- **THEN** 每次均以英文报错 + 非零退出码显式失败、不写 `GITHUB_PATH`、不静默降级；恢复正确值后复跑通过；三段输出如实留档。**该验红是脚本缺陷态验红，MUST NOT 与 `CODEBUDDY.md §5` 形态①针对 `w3-core` 权威状态回归测试的反向验证混淆**

#### Scenario: 未知平台与版本不符

- **WHEN** `os.name` / `platform.machine()` 落在两资产映射之外，或 `protoc --version` 不等于 `libprotoc 31.1`
- **THEN** 以英文 `problem=...` 结构化信息非零退出、不下载不解压不注入路径、不回退到系统 protoc；`python tools/scripts/check_source_conventions.py` 通过

### Requirement: CI Setup protoc 步替换与双平台门禁不变

`.github/workflows/ci.yml` 的 `Setup protoc` 步 SHALL 改为单行 `run: python tools/scripts/setup_protoc.py`，去掉 `uses: arduino/setup-protoc@v3` 与 `repo-token`；`verify` 双平台矩阵、`python tools/scripts/verify_all.py` 与「run 只写单行命令、不含 shell 语法」口径 MUST 不变（ADR 0005 §3 / `CODEBUDDY.md §4`）。

#### Scenario: ci.yml diff 边界核对

- **WHEN** 审阅 `.github/workflows/ci.yml` 的 diff
- **THEN** 仅 `Setup protoc` 步变为单行 `run: python tools/scripts/setup_protoc.py`、无 `uses: arduino/setup-protoc@v3` / `repo-token`，`:1-6` 头部注释、`:48` 双平台矩阵、`:80` `python tools/scripts/verify_all.py` 与 `:58-59` 的 ADR 0005 注释均保持

#### Scenario: CI annotations 无 node20 警告（人工验收、不标通过）

- **WHEN** 人工 push 后核对 Windows / Linux 两端 CI 的 annotations
- **THEN** 无 `Node.js 20 is deprecated` 警告。**该项属人工验收，须待人工 push 后核验、成文期与本地门禁一律不标通过**；不以本机 `protoc --version` 或本地门禁全绿冒充

#### Scenario: 双平台 prost-build 生成一致性（CI 验证）

- **WHEN** CI 双平台各跑 `python tools/scripts/verify_all.py`（内含 `cargo test --workspace`）
- **THEN** 两端通过、`prost` 生成代码由同版本 `protoc 31.1` 保证字节一致（ADR 0005 §3）；**该项属 CI 验证、待人工 push 后核验、不预先标通过**

### Requirement: 确定性契约与资产合规零影响

本 capability MUST NOT 新增权威状态字段（故无字段需进入 FNV-1a 状态哈希或由 `SNAPSHOT_VERSION` 定义的快照）；三版本号 19 与 golden hash 基线 MUST 不变且不重取、不 bump；protoc 工具二进制、zip 与 MPQ 派生数据 MUST NOT 入库、无新增第三方依赖（ADR 0001 / ADR 0002 / ADR 0005）。

#### Scenario: 确定性零影响完成判据

- **WHEN** 实施前后各跑 `cargo test -p w3-core --test determinism` 并核对三版本号常量与 golden hash 基线
- **THEN** 34 个 `#[test]` 前后一致且通过、`SNAPSHOT_VERSION` / `SIM_VERSION` / `PROTOCOL_VERSION` 仍 19、golden hash 与改动前 HEAD 逐字节一致且不重取、`git diff -- crates/w3-core/` 为空、不进状态哈希 / 快照 / `first_difference()`

#### Scenario: 资产合规与工具脚本基线

- **WHEN** 跑 `python tools/scripts/verify_all.py` 资产扫描、`git ls-files` 与 `python tools/scripts/check_source_conventions.py`
- **THEN** 无 protoc 二进制 / zip / `*.mpq` / `*.slk` / 导出 JSON / PNG / GLB / 音效入库；`Cargo.lock` / `NOTICE.md` 不变、无新增依赖；新脚本为 `tools/*.py` 跨平台脚本、无 `.ps1` / `.sh` / `.bat` / `.cmd`、UTF-8 无 BOM / LF / 末尾换行 / 无行尾空格

#### Scenario: 统一门禁与 ADR 引用一致性

- **WHEN** 跑 `python tools/scripts/check_encoding.py`、`openspec validate ci-protoc-direct-install` 与 `python tools/scripts/verify_all.py --fingerprint ci-protoc-direct-install`
- **THEN** 编码基线通过、validate 通过、指纹为单行 64 位小写 hex；本 spec 引用 ADR 0005（主）/ ADR 0001 / ADR 0002 且 ADR 正文不改；`decision-memo.md`「## 规则文档同步」为「不适用 + 依据」，四件套不引用 `R-x.y`
