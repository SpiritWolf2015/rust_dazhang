# Tasks

> 本文件为 `ci-protoc-direct-install` 的实施清单，**本轮只立项成文、不实施代码**，全部复选框保持 `- [ ]` 未勾，apply 是后续独立会话。本 change 为非玩法 / CI 工具链维护 change（owner 归属待用户拍板，一个 change 一个 owner、配只读 `critic`），零 `w3-core` 权威状态改动、零确定性影响、不 bump 三版本号 19、不动资产、不新增依赖、不改 ADR 正文。`CODEBUDDY.md §5` 形态①（`w3-core` 权威状态回归测试反向验证）**不适用**：3.1 的「缺陷态验红」是 `tools/setup_protoc.py` 自身失败路径的自证，两者不得混淆；4.1 的 `cargo test -p w3-core --test determinism` 仅作**零影响完成判据**、不臆造内核改动。`## 规格门` 保持 `status: pending`、批准记录由人拍板后回填。

## 1. 新增跨平台安装脚本 `tools/setup_protoc.py`

- [x] 1.1 新增 `tools/setup_protoc.py`：`#!/usr/bin/env python3`、纯 Python 标准库（`urllib.request` / `zipfile` / `pathlib` / `os` / `platform` / `sys`）、中文 docstring / 注释、英文结构化 `key=value` 输出、UTF-8 无 BOM / LF / 末尾换行 / 无行尾空格；常量锁定 `PROTOC_VERSION = "31.1"` 与两个 release 资产名，按 `os.name` / `platform.machine()` 把 `ubuntu-latest` 映射到 `protoc-31.1-linux-x86_64.zip`、`windows-latest` 映射到 `protoc-31.1-win64.zip`。验证：`python tools/check_encoding.py` 与 `python tools/check_source_conventions.py` 覆盖新文件通过、无 `.ps1` / `.sh` / `.bat` / `.cmd`；常量与 `tools/dazhang.py:34`、`README.md:64`、`CONTRIBUTING.md:37` 的 31.1 口径一致。
- [x] 1.2 实现从 protobuf 官方 v31.1 release 下载、解压到 CI runner 临时目录、把解压出的 `bin` 目录追加到 `GITHUB_PATH`，并在注入前执行 `protoc --version` 校验输出为 `libprotoc 31.1`。验证：本机按两平台资产名各跑一次（或用平台参数模拟）成功、输出英文结构化摘要且零退出；校验与注入顺序由 spec `#### Scenario: GITHUB_PATH 注入与后续步骤可用` / `#### Scenario: 版本校验通过` 覆盖；不写本机绝对路径进日志、不写任何仓库文件（`git status --short` 仅实施文件）。
- [x] 1.3 实现四类显式失败：未知平台、下载失败（含非 200 / 超时）、解压失败（含 zip 损坏 / 缺 `bin/protoc`）、版本不符，均以英文结构化错误文本（如 `problem=...`）与非零退出码结束，MUST NOT 静默降级 / 回落到系统 protoc / 写 `GITHUB_PATH`。验证：四类各构造一次，均非零退出且无 `GITHUB_PATH` 写入；`CODEBUDDY.md §3` / §5 与 `python tools/check_source_conventions.py` 通过；错误文本不含中文路径 / 消息。

## 2. `ci.yml` 单步替换与文档措辞核对

- [x] 2.1 把 `.github/workflows/ci.yml:60-64` 的 `Setup protoc` 步改为单行 `run: python tools/setup_protoc.py`，去掉 `uses: arduino/setup-protoc@v3` / `with.version` / `with.repo-token`。验证：`git diff -- .github/workflows/ci.yml` 仅该步；`:1-6` 头部注释、`:44-49` 双平台矩阵、`:58-59` ADR 0005 注释、`:76-80` 的 Setup Python / Node（node-version 24）/ OpenSpec CLI / `python tools/verify_all.py` 全部不变；`run` 只单行、不含 shell 语法（`CODEBUDDY.md §4`）。
- [x] 2.2 按用户拍板结论核对 `CONTRIBUTING.md:27-28` 的「CI 由 `.github/workflows/ci.yml` 的 `setup-protoc` 提供」措辞是否需要改为新脚本口径；若拍板不纳入则零改动并如实登记。验证：`git diff -- CONTRIBUTING.md` 与拍板结论一致（最多该处措辞）；`README.md` / `tools/dazhang.py` / ADR 0005 的 31.1 真值口径零改动；结论写进 `decision-memo.md` 待确认项对应条、不冒充已同步。

## 3. 缺陷态验红与编码 / 脚本基线自证

- [x] 3.1 **脚本缺陷态验红**：故意改错 release 资产名、把版本号改成非 31.1，并模拟下载失败 / 解压失败，逐次跑 `python tools/setup_protoc.py` 观察英文报错 + 非零退出（缺陷态报红），恢复正确值后复跑以零退出通过（修复态通过）；三段 / 多段输出如实留档、临时改动用完即恢复。验证：报红 / 通过输出成对留档、`git status --short` 无残留；**措辞 MUST 明确这是「`tools/setup_protoc.py` 自身失败路径的缺陷态验红」，不是 `CODEBUDDY.md §5` 形态①针对 `w3-core` 权威状态回归测试的反向验证，不据此改内核或声称 §5 形态①已履行**（`decision-memo.md` C8 / `design.md` D3）。
- [x] 3.2 编码 / 源码约定 / 跨平台脚本自证：跑 `python tools/check_encoding.py`、`python tools/check_source_conventions.py`、`cargo fmt --all -- --check`；核对新脚本注释中文 / 输出英文、平台差异只在脚本内用 `os.name` / `platform.machine()` 判断、不维护两套脚本、无平台专属后缀；`tools/check_code_budget.py` 只统计 `crates/**/*.rs`、不受 `tools/*.py` 影响。验证：四条命令全部成功、编码基线全绿；两平台资产名选择在本机按平台参数各核一次（`#### Scenario: 双平台资产名选择`），如无双平台环境则如实标「待 CI 双平台」、不冒充已验证。

## 4. 确定性零影响与统一门禁完成判据

- [x] 4.1 零内核 / 零确定性边界自证：实施前后各跑 `cargo test -p w3-core --test determinism`（34 个 `#[test]` 前后一致且通过），核对 `SNAPSHOT_VERSION` / `SIM_VERSION`（`crates/w3-core/src/snapshot.rs:159-160`）与 `PROTOCOL_VERSION`（`crates/w3-net/src/packet.rs:97`）仍 19、golden hash 与改动前 HEAD 基线逐字节一致且不重取。验证：`git diff -- crates/w3-core/` / `git diff -- crates/w3-net/` 为空、三版本号常量仍 19、不进状态哈希 / 由 `SNAPSHOT_VERSION` 定义的快照 / `first_difference()`、不改 `step()` / 命令排序；本条是**零影响完成判据**，不臆造内核改动（ADR 0002 / `design.md` D7）。
- [x] 4.2 全量门禁：`cargo test --workspace`、`python tools/verify_all.py`、`openspec validate ci-protoc-direct-install`、`python tools/verify_all.py --fingerprint ci-protoc-direct-install`。验证：`cargo test --workspace` 与 `openspec validate` 成功、指纹为单行 64 位小写 hex 且与 `## 规格门` 已批准字段（若已回填）一致；`decision_memo_check()` 为 True；`spec_gate_check()` 在 `status: pending` 期间报 `invalid spec gate status 'pending'` 属**预期 fail-closed 信号**（p13 C11 先例），如实登记、不绕过、不填 `approved` / 指纹、不冒充「统一门禁全绿」；`rule_doc_sync_check()` 对 pending / 非玩法 change 豁免。
- [x] 4.3 零资产 / 零依赖边界自证：`python tools/verify_all.py` 资产扫描通过、`git ls-files` 无 protoc 二进制 / zip / `*.mpq` / `*.blp` / `*.mdx` / `*.slk` / 导出 JSON / PNG / GLB / 音效；`Cargo.lock` / `NOTICE.md` / `w3net.proto` 不变，无新增第三方依赖，`ADR 0001:66-73` 四项复核点未触发。验证：资产扫描 OK、三条 `git diff` 为空、`git diff -- docs/decisions/` 为空（ADR 正文未改）；protoc 为工具二进制、仅留 CI runner 临时目录、不入库（ADR 0001 / `CODEBUDDY.md §6`）。

## 5. 四件套一致性、规格门状态与人工清单自证

- [x] 5.1 四件套一致性自证：核对 `proposal.md` Scope、`specs/ci-protoc-provisioning/spec.md` 的 4 条 requirement 与 `#### Scenario:`、`design.md` D1–D7 与「## 参考项目对照」、`tasks.md` 分组逐项对应；确认新 capability 不写近重复 MODIFIED delta、不改主 `openspec/specs/**`。验证：`openspec validate ci-protoc-direct-install` 通过、`git diff -- openspec/specs/` 为空；归档前由 `spec-steward` 复核主 specs 只新增 `ci-protoc-provisioning/spec.md`（`CODEBUDDY.md §8`）。
- [x] 5.2 决策纪要 / 规格门结构自证：确认 `decision-memo.md` 三必填小节（承重约束 / 拍板决策 / 待确认项）非空、每条承重约束带 `file:line` / commit / 命令输出证据锚、「## 规则文档同步」为「不适用 + 依据」、「## 规格门」仅 `status: pending` + 非空 `reason`、无 `fingerprint` / `approved_by` / `date`、无「## 省略说明」、不 self-approve。验证：`python -c "import sys;sys.path.insert(0,'tools');import verify_all as v;print(v.decision_memo_check())"` 输出 True；待确认项含 owner 归属、参考缺口、CI 双平台验证、annotations 验收、规格门批准记录回填，不冒充已拍板。
- [x] 5.3 人工清单状态自证：逐项核对人工 push / CI 双平台 `python tools/verify_all.py` / CI annotations 无 `Node.js 20 is deprecated` 警告 / protoc 31.1 双平台 `prost-build` 生成一致性 / `/opsx:archive` 均如实标注「**待人工 / 不标通过**」，不以本机 `protoc --version` 或本地门禁全绿冒充；本地中文提交（英文 type 前缀保留、描述中文）由 leader 统一处理。验证：`decision-memo.md` 待确认项与 `## Workflow follow-up` 措辞一致、无一条标「已通过」；AI 不 `push` / `fetch` / `pull` / `clone` / `archive`（`CODEBUDDY.md §4` / §10）。

## Workflow follow-up

- 规格门：`critic` 按清单第 7 / 10 / 12 项与 `CODEBUDDY.md §8` 四件套一致性出报告 → 用户拍板（不拿沉默当授权）→ `spec-steward` 回填 `status: approved` + 四件套指纹（`python tools/verify_all.py --fingerprint ci-protoc-direct-install`）+ `approved_by` + `date`；本轮 `status: pending`、AI 未 self-approve、未填指纹。参考矩阵「无 T1–T7 命中」判定待 `critic` 第 12 项复核；若改判命中则补 `reference-researcher` 对照报告并回到用户拍板，不臆造。
- **owner 归属待用户拍板**（`tools/` 与 `.github/` 无明文 owner，`design.md` D5 / `decision-memo.md` C12）：拍板后由**单一 owner** 在后续独立会话执行 `/opsx:apply`，配一个只读 `critic` 做代码门，不同时改多 owner 文件；本轮不执行任一复选框、不勾任一任务、不改 agent 定义。
- **待人工 / 不标通过**：本地中文提交后由人工 push → CI 在 Windows / Linux 双平台跑 `python tools/verify_all.py` 并核对 annotations 无 `Node.js 20 is deprecated`、核对 `prost-build` 双平台生成结果一致（ADR 0005 §3）→ `/opsx:archive`。以上均未执行、不标通过；AI 不得 push / fetch / pull / clone、不得 archive。
- 归档前由 `spec-steward` 确认主 `openspec/specs/` 只新增 `ci-protoc-provisioning/spec.md`、既有主 spec 零变化，并在交付说明写明主 specs 是否变化。
