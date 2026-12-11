# Tasks

> 本文件为 `docker-linux-server-support` 的实施清单，**本轮只立项成文、不实施代码 / 配置**，全部复选框保持 `- [ ]` 未勾，apply 是后续独立会话。本 change 为**非玩法 / 构建与交付工具链** change：零 `w3-core` 权威状态改动、零确定性影响、不 bump 三版本号、不动资产、不新增依赖、不改 ADR 正文。**`CODEBUDDY.md §5` 形态①（`w3-core` 权威状态回归测试「改坏验红」）与 `tests/determinism.rs` 反向验证任务不适用**：本 change 不涉确定性代码、无新增内核回归测试，依据见 `design.md` D9；`cargo test --workspace` 由统一门禁覆盖零影响判据，不臆造内核改动、不把工具链自证冒充 §5 形态①。
> **owner 分工与串行批次**：本轮成文仅 `spec-steward` 写 `openspec/`（单一 owner）。apply 阶段按组**串行**、每批次只改单一 owner 的文件、不同时改多个 owner 的文件（`CODEBUDDY.md §8`「一个 change 一个 owner，配一个只读 critic」）：第 1 组根目录 `Dockerfile` / `.dockerignore` / compose 与 `tools/` / `.github/` 归 `tooling-owner`（按用户给出的分工），第 2 组文档归 `docs-owner`，`openspec/` 归 `spec-steward`。**归属缺口如实登记**：`.codebuddy/agents/tooling-owner.md:17` 明写「不得修改 … 根配置」，根目录容器定义文件不在其明文可写范围，apply 前须由用户 / leader 拍板（`design.md` D7 / `decision-memo.md` 待确认项）；`spec-steward` 不改 agent 定义。
> **规格门**：`decision-memo.md`「## 规格门」保持 `status: pending`（`tools/verify_all.py:237` 的 `invalid spec gate status 'pending'` 为设计上的 fail-closed 待拍板信号），批准记录（`approved` + 指纹 + `approved_by` + `date`）由人拍板后由 `spec-steward` 回填，本轮不 self-approve、不写「## 省略说明」。

## 1. 容器构建定义（apply 阶段 owner：tooling-owner，归属待拍板）

- [x] 1.1 新增根目录多阶段 `Dockerfile`：builder 用 Rust stable + 固定 31.1 的 protoc 执行 `cargo build --release -p w3-relay`，runtime 用最小 Linux 基础镜像只 `COPY --from=builder` 承接 `w3-relay` 二进制，不带源码树 / `target/` / protoc / 构建工具链。验证：`docker build` 零退出产出镜像；`docker run --entrypoint` 列出 runtime 文件确认只含运行所需最小集合；`design.md` D1 与 spec「多阶段镜像构建与固定版本 protoc」一致。
- [x] 1.2 在 builder 内优先复用 `tools/setup_protoc.py` 的 31.1 常量与 `libprotoc 31.1` 校验（或等价的 31.1 固定版本校验），把 protoc 加入 PATH 或设置 `PROTOC` 供 `crates/w3-net/build.rs:8` 的 `prost-build::compile_protos` 使用；版本不符 MUST 英文报错非零退出、不回落系统 protoc。验证：构建日志出现 `libprotoc 31.1` / `setup_ok` 口径，与 `tools/setup_protoc.py:29-35` / `tools/dazhang.py:34` 一致；故意改错版本时构建显式失败、恢复后通过（构建期失败路径自证，**不是** `CODEBUDDY.md §5` 形态①内核回归验证）。
- [x] 1.3 配置 `EXPOSE 9000/udp` 与 `ENTRYPOINT` / `CMD` 默认 `0.0.0.0:9000 2`，参数按 `<bind-address> <player-count> [--melee] [--startup-deadline <ticks>]` 原样透传，MUST NOT 改 CLI 解析或 Rust 源码、MUST NOT 把 TCP 当作传输通道。验证：`docker run -p 9000:9000/udp <image> 0.0.0.0:9000 2 --melee` 的日志与 `cargo run -p w3-relay -- 0.0.0.0:9000 2 --melee` 语义一致；未知参数报英文结构化错误非零退出（`crates/w3-relay/src/main.rs:46-66`）；spec「CLI 参数兼容与 ENTRYPOINT 透传」两个 Scenario 覆盖。
- [x] 1.4 新增根目录 `.dockerignore`，排除 `target/`、`.git/`、`local_data/`、`config.toml`、`.gitignore:26-52` 的禁入后缀与导出目录、`*.log` / `*.tmp` / 密钥类文件，不写任何本机绝对路径。验证：检查 `docker build` 传入的上下文文件清单无上述项；`python tools/verify_all.py` 资产扫描通过、`git ls-files` 无禁入后缀；spec「构建上下文内容检查」/「最终镜像内容检查」两个 Scenario 覆盖。
- [x] 1.5 人工核对 `Dockerfile` / `.dockerignore` 为 UTF-8 无 BOM / LF / 末尾换行 / 无行尾空格（`tools/check_encoding.py:15-25` 的 `TEXT_SUFFIXES` / `TEXT_NAMES` 当前不含这两类文件名、不自动覆盖，`.gitattributes` 在索引层强制 LF）；不新增 `.ps1` / `.sh` / `.bat` / `.cmd`。验证：`python tools/check_encoding.py` 与 `python tools/check_source_conventions.py` 通过、`dockerfile` 与 `.dockerignore` 字节级人工核对无 BOM / CRLF / 行尾空格；`design.md` D6 边界说明与 `critic` 清单第 8 项口径一致；是否扩展 `check_encoding.py` 覆盖属待确认项、本轮不擅自改 `tools/`。

## 2. 文档 Docker 小节（apply 阶段 owner：docs-owner）

- [x] 2.1 在 README / CONTRIBUTING 增补 Docker 小节：可照抄执行的 `docker build`、`docker run -p 9000:9000/udp <image> 0.0.0.0:9000 2 --melee` 命令、UDP 端口映射与 `--melee` 用法、缺省 `127.0.0.1:9000` 与 `0.0.0.0:9000` 的差异说明。验证：按小节逐条复制命令执行成功、`--melee` 用法与镜像实际行为一致；`git diff -- README.md` / `git diff -- CONTRIBUTING.md` 仅该小节；31.1 真值口径与 `CODEBUDDY.md` / `UPSTREAM.md` / `NOTICE.md` 零改动（`design.md` D5）。
- [x] 2.2 按用户拍板结论核对可选形态（`docker-compose.yml` / CI 镜像构建冒烟 / 基础镜像标签 / 默认参数）是否纳入；未拍板则零改动并如实登记。验证：`git diff -- .github/workflows/ci.yml` 为空（不改双平台矩阵与 `python tools/verify_all.py` 入口）、无 registry 发布步骤；结论写进 `decision-memo.md` 待确认项对应条、不冒充已同步（`design.md` D8）。

## 3. 编码 / 源码约定 / 零资产与统一门禁自证

- [x] 3.1 跑 `python tools/check_encoding.py`、`python tools/check_source_conventions.py`、`cargo fmt --all -- --check`、`cargo test --workspace`。验证：四条命令全部成功；UTF-8 无 BOM / LF / 末尾换行 / 无行尾空格；无平台专属脚本后缀；`tools/check_code_budget.py` 只统计 `crates/**/*.rs`、不受本次根目录文件影响（`CODEBUDDY.md §2` / §7）。
- [x] 3.2 跑 `python tools/verify_all.py`、`openspec validate docker-linux-server-support`、`python tools/verify_all.py --fingerprint docker-linux-server-support`。验证：`cargo test --workspace` / 资产扫描 / 决策纪要检查 / `openspec validate` 通过、指纹为单行 64 位小写 hex 且与「## 规格门」已批准字段（若已回填）一致；`spec_gate_check()` 在 `status: pending` 期间报 `invalid spec gate status 'pending'` 属**预期 fail-closed 待拍板信号**（`tools/verify_all.py:237-239`、p13 C11 先例），如实登记、不绕过、不填 `approved` / 指纹 / `approved_by` / `date`、不冒充「统一门禁全绿」；`rule_doc_sync_check()` 对非玩法 change 豁免。
- [x] 3.3 零内核 / 零资产 / 零依赖边界自证：核对 `git diff -- crates/w3-core/`、`git diff -- crates/w3-net/`、`git diff -- Cargo.lock`、`git diff -- .github/workflows/ci.yml`、`git diff -- docs/decisions/` 均为空，三版本号仍 19（`crates/w3-core/src/snapshot.rs:159-160`、`crates/w3-net/src/packet.rs:97`），golden hash 与改动前 HEAD 基线一致且不重取。验证：不进 FNV-1a 状态哈希 / 由 `SNAPSHOT_VERSION` 定义的快照 / `first_difference()`、不改 `step()` / 命令排序、不新增权威状态字段（故无需声明进入哈希或快照）；`python tools/verify_all.py::asset_scan()` 通过；无 MPQ 派生数据 / `config.toml` / `local_data/` / 密钥入库或入镜像（ADR 0001 / ADR 0002 / `design.md` D9）。

## 4. 真容器人工验收清单（如实标「待人工验收」，不冒充通过）

- [ ] 4.1 **待人工验收**：在真实 Linux Docker 环境执行 `docker build`，核对 builder 内 protoc 为 `libprotoc 31.1`、`cargo build --release -p w3-relay` 成功、runtime 镜像只含 `w3-relay` 二进制。验证：保留构建日志与 `docker images` 输出；本轮成文期与本地门禁全绿均不冒充该验收。
- [ ] 4.2 **待人工验收**：执行 `docker run -p 9000:9000/udp <image> 0.0.0.0:9000 2 --melee` 与 `--startup-deadline <ticks>` 变体，核对 UDP 端口映射后宿主机可达、日志 `listening: address=0.0.0.0:9000 ... mode=melee`、参数透传与宿主直接运行一致；另核对仅 TCP 映射 / 缺省回环地址时不可达的负向判据。验证：保留 `docker run` 日志与宿主机 UDP 连通结果；不以文本推导冒充真容器验收（spec 的 `#### Scenario:` 逐条对应）。
- [ ] 4.3 **待人工验收**：以 `docker save` 检视层内容 / `docker run --entrypoint` 列文件，核对最终镜像与构建上下文均无源码树、`target/`、`config.toml`、`local_data/`、资产、密钥与本机绝对路径。验证：保留镜像内容检查输出；`python tools/verify_all.py` 资产扫描只覆盖 `git ls-files`、不代签镜像层内容检查（`design.md` D4）。

## 5. 四件套一致性、规格门状态与收尾

- [x] 5.1 四件套一致性自证：核对 `proposal.md` Scope、`specs/docker-linux-server-support/spec.md` 的 6 条 requirement 与 `#### Scenario:`、`design.md` D1–D9 与「## 参考项目对照」、`tasks.md` 分组逐项对应；确认不写近重复 MODIFIED delta、不改主 `openspec/specs/**`。验证：`openspec validate docker-linux-server-support` 通过、`git diff -- openspec/specs/` 为空；归档前由 `spec-steward` 复核主 specs 只新增 `docker-linux-server-support/spec.md`（`CODEBUDDY.md §8`）。
- [x] 5.2 决策纪要 / 规格门结构自证：确认 `decision-memo.md` 三必填小节（承重约束 / 拍板决策 / 待确认项）非空、每条承重约束带 `file:line` / commit / 命令输出证据锚、「## 规则文档同步」为「不适用 + 依据」、「## 规格门」仅 `status: pending` + 非空 `reason`、无 `fingerprint` / `approved_by` / `date`、无「## 省略说明」、不 self-approve。验证：`python -c "import sys;sys.path.insert(0,'tools');import verify_all as v;print(v.decision_memo_check())"` 输出 True；待确认项含镜像形态 / 默认值 / compose / CI 冒烟 / owner 归属缺口 / 参考缺口 / 规格门批准记录回填，不冒充已拍板。
- [ ] 5.3 按 `CODEBUDDY.md §9` 走 `critic` 代码门（全清单，含第 7 / 10 项四件套一致性、第 8 项平台专属脚本边界、第 12 项参考对照、第 13 项规则文档同步），由只读 `critic` 出报告；随后本地中文提交（英文 type 前缀保留、描述中文，`CODEBUDDY.md §3` / §4）。验证：`critic` 报告结论与非阻塞残留如实登记进 `decision-memo.md`；`git log -1 --format='%s'` 描述为中文、`python tools/check_commit_messages.py` 通过；代码门不代签人工验收。
- [ ] 5.4 人工清单状态自证：逐项核对真容器人工验收（第 4 组）、人工 push、CI 双平台 `python tools/verify_all.py`、人工 `/opsx:archive` 均如实标注「**待人工 / 不标通过**」，不以本机门禁全绿冒充；AI 不 `push` / `fetch` / `pull` / `clone` / `archive`（`CODEBUDDY.md §4` / §10）。验证：`decision-memo.md` 待确认项与 `## Workflow follow-up` 措辞一致、无一条标「已通过」；`openspec validate docker-linux-server-support` 与编码检查在交付前复跑通过。

## Workflow follow-up

- 规格门：`critic` 按清单第 7 / 10 / 12 项与 `CODEBUDDY.md §8` 四件套一致性出报告 → 用户拍板（不拿沉默当授权）→ `spec-steward` 回填 `status: approved` + 四件套指纹（`python tools/verify_all.py --fingerprint docker-linux-server-support`）+ `approved_by` + `date`；本轮 `status: pending`、AI 未 self-approve、未填指纹。参考矩阵「T1–T7 均不命中」判定待 `critic` 第 12 项复核；若改判命中须补 `reference-researcher` 对照报告并回到用户拍板，不臆造。
- **owner 归属缺口待用户拍板**（`.codebuddy/agents/tooling-owner.md:17` 明写不得改根配置；`design.md` D7 / `decision-memo.md` 待确认项）：拍板后按 `tasks.md` 分组**串行批次**由单一 owner 在后续独立会话执行 `/opsx:apply`，配一个只读 `critic` 做代码门，不同时改多 owner 文件；本轮不执行任一复选框、不勾任一任务、不改 agent 定义。
- **待人工 / 不标通过**：本地中文提交后由人工 push → CI 在 Windows / Linux 双平台跑 `python tools/verify_all.py` → 真容器人工验收（第 4 组）→ `/opsx:archive`。以上均未执行、不标通过；AI 不得 push / fetch / pull / clone、不得 archive。
- 归档前由 `spec-steward` 确认主 `openspec/specs/` 只新增 `docker-linux-server-support/spec.md`、既有主 spec 零变化，并在交付说明写明主 specs 是否变化。
