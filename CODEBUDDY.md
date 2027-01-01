# CODEBUDDY.md

本文件是 `rust_dazhang` 项目的**单一权威开发约定**。CodeBuddy Code 与所有 subagent 每次会话自动加载；`CONTRIBUTING.md`、`openspec/config.yaml`、CI 配置只引用本文件，不另立冲突规则。规则变更先改这里。

## 1. 项目速览

- GPLv3、Rust edition 2024 虚拟 workspace；`w3-core`（零依赖确定性模拟内核）、`w3-content`（读取本机导出 JSON）。
- **1.0 版本范围（用户 2026-11-14 拍板，同日再澄清）**：只做**局域网联机对战**（含**真人 VS AI 敌人玩家**，AI 玩家全部功能属 1.0 必做；仅不做**纯本地单机对局形态**）与**回放录像保存 / 加载**，把**4 个种族、各种道具、地图野怪、中立建筑**功能做完，**战争迷雾 / 隐身纳入 1.0**（按 `WC3-MELEE-RULES.md` §0.3 T3 的 2026-12-18 拍板修订与 R10.5：迷雾 / 视野网格为 `w3-core` 按玩家视角分槽的**权威状态**，MUST 进 FNV-1a 状态哈希 / 快照 / `first_difference()` / 恢复；表现层只读消费、不反写权威状态。2027-01-01 按该文 §14 第 2 条就地更新此处旧的「表现层只读派生」句，业务规则仍以 `WC3-MELEE-RULES.md` 为唯一权威）；**不做**地图编辑器、RPG 自定义地图、剧情战役。完整范围、规则编号 `R-x.y` 与张力处置见 `docs/references/WC3-MELEE-RULES.md` §0（业务规则单一权威，玩法实现 / review / 单测 MUST 引用其规则编号）。
- 阶段：P0–P6 全部已实施并归档；当前 active OpenSpec change 与主 specs 以 `openspec list` / `openspec list --specs` 为准（不在本文件枚举，易过时）。`melee-playable-loop` 已归档（`2026-11-14-melee-playable-loop`），其单机对 AI 能力已按用户拍板保留为 1.0 联机对战的 AI 玩家功能、本地窗口作开发夹具，处置见 `WC3-MELEE-RULES.md` §0.3 T1。
- 参考项目只读（共五个）：`vera20k`(GPLv3)、`godot_warcraft3`(MIT)、`rts_kernel_cs`(MIT)、`W3AndroidEngine`(AGPLv3)、`openwar3`(MIT)，见 `docs/references/UPSTREAM.md` 与 `NOTICE.md`；**参考优先级 `openwar3` 高于 `W3AndroidEngine`**（用户 2027-01-01 拍板：技能功能模块实现均参考 `openwar3` 源码设计，其 WC3 复刻完成度更高），冲突时按 `UPSTREAM.md`「参考优先级」小节裁决。
- 架构设计原则（SRP / OCP / LSP / DIP / ISP / LoD / CARP 与本项目硬红线）已内联到 `openspec/config.yaml` 的 context 与 `critic.md` 审查清单；本文件与 ADR 为单一权威，不另立独立原则文档。

## 2. 编码与换行（硬性基线）

- 所有源码、配置与文档文件：**UTF-8 无 BOM**、**LF** 换行、文件末尾有换行、无行尾空格。
- 权威文件：`.editorconfig`（编辑器）、`.gitattributes`（覆盖 `core.autocrlf=true`，消除 CRLF 警告）。
- 检查命令：`python tools/scripts/check_encoding.py`（本地 pre-commit 与 CI 都执行）。
- **Rust 源码格式一律遵循 Rust 官方 `rustfmt` 默认风格**（仓库无 `rustfmt.toml` / `.rustfmt.toml`）。所有写 Rust 源码的 subagent 写完后 MUST 运行 `cargo fmt --all` 格式化；提交前 MUST 运行 `cargo fmt --all -- --check` 校验，不通过不得提交。
- Windows 注意：PowerShell 5.1 的 `-Encoding utf8` **会写入 BOM**，默认更是 UTF-16 LE；**禁止用 PowerShell 生成源码或配置文件**，改用 Write 工具、Node 或 Python（写文件时用 `UTF8Encoding($false)`）。终端使用 Windows Terminal 或 `chcp 65001`。
- **工具脚本一律用跨平台运行时**：需要写工具 / 校验 / 生成脚本时，优先 Python（`tools/scripts/*.py`）或 Node（`tools/scripts/*.mjs`），**不写 Windows PowerShell（`.ps1`）或平台专属 shell 脚本（`.sh` / `.bat` / `.cmd`）**；入口统一为 `python tools/scripts/xxx.py` / `node tools/scripts/xxx.mjs`。这样既支持 Windows / Linux 跨平台使用，也避开上一条 PowerShell 5.x 无法输出 UTF-8 无 BOM 的编码坑。需要平台差异时在脚本内用 `os.name` / `process.platform` 判断，不维护两套脚本（现有 `verify_all.py::openspec_command()` 即为例）。
- 本条只约束**工具链**跨平台；[ADR 0002](docs/decisions/0002-determinism.md) 的「模拟内核跨平台确定性」仍是待验证项，不得据本条声称已达成。
- 中文注释本身不会乱码；乱码的根因是编码/换行不一致，不靠改变注释语言解决。注释语言是团队约定，编码基线才是防乱码手段。
- **代码规模预算（2026-12-02 用户二次拍板）**：`tools/scripts/check_code_budget.py` 只读统计 `crates/**/*.rs` 的总行数 / 单文件行数 / 函数体行数 / 模块文件数，超阈值英文报错 + 非零退出，挂进 `tools/scripts/verify_all.py`；CI 的 `verify` job 双平台矩阵跑同一入口，故自动覆盖 Windows / Linux，另在 `conventions` job 加独立一步快速失败。阈值：**单文件 2000 行、单函数 200 行**，单一硬阈值，不另设目标值。计数口径为「非空、非纯注释的代码行」——**不算注释与空行**；**不统计第三方库自动生成的代码**（按路径 / 文件头标记排除；本项目 prost-build 产物在 `OUT_DIR`，由 `payload.rs` 的 `include!` 引入，不在 `crates/**/*.rs` 内）。物理行数只作报告，总行数 / 模块文件数只报告趋势、不设硬阈值；测试函数同样受 200 行约束、不豁免。存量超阈值项登记在 `tools/scripts/code_budget_baseline.json` 执行 ratchet：已登记项只许降不许升，未登记的新文件 / 新函数一律按硬阈值判定。`--update-baseline` 只允许下调已有项、绝不自动新增无来源的超阈值项（拆分 / 外置换路径时仅允许同名函数继承旧上界，取 min），禁止用它洗白新引入的超标代码；拆分存量后逐批跑该命令收紧基线，review 须核对基线 diff。内联 `#[cfg(test)] mod tests` 外置时统一命名为 `*_tests.rs`（配 `#[path = "..."] mod tests;`），保持同模块以继续访问私有项；MUST NOT 搬到 crate 根 `tests/` 目录而把内部 API 改成 `pub`。

## 3. 注释、日志与文案

- **源码注释一律中文**，包括模块级 `//!`、所有 `pub` API 的 rustdoc `///`、行内 `//`；现有英文注释已全部重写。
- **日志输出、错误信息一律英文**：`log` crate + `RUST_LOG`，结构化 `key=value`；`thiserror` / `anyhow` 错误文本与 `panic!` 文本用英文；禁止把中文路径或中文消息拼进日志，禁止散落的 `println!`。
- **UI 文案走 i18n，可用中文**；UI 文本不进日志、不进权威状态、不进状态哈希。
- 工具脚本（`tools/scripts/*.py`）的注释中文、运行输出英文，同样遵守本条。
- **git 提交信息（commit message）描述一律中文**，与源码注释规则一致；Conventional Commits 的英文 type 前缀（`feat:` / `fix:` / `docs:` / `chore:` 等）保留，仅描述文本用中文。
- 例外：由工具生成、会被自动覆盖的文件不纳入手工注释语言规则，其文本由生成器决定——包括 `Cargo.lock`、OpenSpec archive 生成的主 spec 标题，以及 `.codebuddy/commands/` 与 `.codebuddy/skills/` 中 OpenSpec init 生成的指令文件。项目自己编写的 `.codebuddy/agents/` 必须中文。
- **文档状态标记纪律（活文档 / 知识库 / 四件套通用，随本文件 clone 生效）**：`[待核]` 只用于两类——① 数值 / 键位 / 倍率真值需本机导出数据或原版客户端核对（ADR 0001 / 0004，不冻结进权威定义）；② 真窗口人工验收 / CI 双平台归人工或 VM（§9 / §10，不代签）。能自查的 MUST 先自查再写：参考项目源码可读出的机制 / 结构 / 顺序结论直接给 `[已核]` / `[取舍]` + `路径:行号` 锚，本机导出表可核的列名 / 枚举 / 计数先核，上游锚行号可用 `git show <固定提交>:<path>` 实测的就地刷新；MUST 复用既有已核锚（如 `WC3-MELEE-RULES.md` 附录「参考项目佐证锚」），不把可核实项挂成 `[待核]`。每条 `[待核]` 写清「谁、用什么、怎么消」，MUST NOT 堆免责套话或把免责长串逐行复制进 §15 变更记录 / 附录覆盖对照 / `docs/porting/**`。改规则条文按 §14 第 2 条注明日期与依据。

## 4. Git 权限矩阵（AI 强制）

| 类别 | 命令 | 执行者 |
|---|---|---|
| 本地只读 | `git status` / `log` / `diff` / `show` / `blame` / `branch` | AI |
| 本地写入 | `git add` / `commit` / `tag`（本地）/ `stash` / `worktree` / `branch` 增删 | AI |
| **远端同步** | `git push`（含 `--force` / `--tags` / `--all`）、`git fetch`、`git pull`、`git clone`、`git submodule update`、`git remote add/set-url/remove/prune`、`gh pr create/merge/comment`、`gh repo/release`、`glab` | **仅程序员手动** |

- **所有与远端交换的命令一律由人工执行**，AI 不得代劳；这也包括"从远端同步到本地"的 `fetch` / `pull` / `clone`。
- 三层技术强制：
  1. **文档约定**：本文件 + `CONTRIBUTING.md`。
  2. **工具层**：`.codebuddy/settings.json` 的 `permissions.deny`（优先级最高，`bypassPermissions` 也不能绕过）+ `PreToolUse` hook `tools/scripts/guard_git_remote.py`（正则兜底，防止规则语法漏匹配）。
  3. **CI / 本地门禁**：`tools/scripts/verify_all.py` + `.github/workflows/ci.yml`；CI 用 matrix 在 `ubuntu-latest` 与 `windows-latest` **双平台跑同一 `python tools/scripts/verify_all.py` 入口**，验证工具链跨平台（`run` 只写单行命令、不含 shell 语法，平台差异由 `verify_all.py` 内部 `os.name` 处理）。这**不等于** ADR 0002 模拟内核跨平台确定性已验证；若托管平台非 GitHub，把同一命令配到其流水线。
- 提交规范：Conventional Commits（英文 type 前缀 `feat:` / `fix:` / `docs:` / `chore:` 保留）、**中文描述首行 ≤ 72 字符**（语言规则见第 3 节）、一个改动一个 commit / PR、PR 描述约 15 行。

## 5. 确定性硬门禁（ADR 0002）

- `SimFixed` Q47.16 整数数学；整数帧、30 Hz 冻结；命令按 `ExecuteFrame → PlayerId → Sequence → Arrival` 稳定排序；稳定 `EntityId` 顺序；FNV-1a 状态哈希；快照（`SNAPSHOT_VERSION`，当前 33）是帧提交后的完整状态，头部含 `defs_hash` / `content_hash`（2027-01-02 按 `WC3-MELEE-RULES.md` §14 第 2 条就地更新此处旧的「当前 32」：v33 captain 四态机与六级 `pickTarget` ladder 的编组 / 进攻 / 撤退权威态，三版本号 `SNAPSHOT_VERSION` / `SIM_VERSION` / `PROTOCOL_VERSION` 32→33 全套同步，golden hash 按新实现重取；确定性门禁口径不变。同日曾按同条把「当前 31」更新为 32：v32 采木命令面 `GameplayCommandKind::HarvestLumber` 与 `LumberHarvestState` 采木往返 / 携木量权威态、三版本号 31→32 全套同步；同日曾按同条把「当前 30」更新为 31：v31 建筑放置命令面 `GameplayCommandKind::Build` 与建造占位 / 施工进度权威态 `BuildingPlacementState`、三版本号 30→31 全套同步；2027-01-01 曾按同条把「当前 29」更新为 30：v30 多 AI 目标权威态 `AiState.targets` 与三版本号 29→30 全套同步）。
- 任何改动 `crates/w3-core/` 的实现，必须通过 `cargo test -p w3-core --test determinism`；新增权威状态字段必须**同时**进入状态哈希与快照。
- **回归测试反向验证（改坏验红）**：涉及 `w3-core` 权威状态、帧序、命令排序、状态哈希或快照的新增 / 修改回归测试，MUST 证明该测试在**缺陷态**会失败、修复后通过——仅「全绿」不构成验证。证据形态二选一：① 测试内构造反例并加元断言防退化（让旧实现必失败、新实现必通过）；② 缺陷态 / 修复态 A-B 对照、先写失败测试再写实现、或刻意改坏被测代码验红，保留命令输出。无法构造缺陷态的 MUST 在 `design.md` 登记理由与替代证据；由 `critic` 清单第 11 项③ 复核。
- `w3-core` 不得依赖 `w3-content` / `render` / `ui` / `audio` / `net`；表现层不得反写模拟状态；`w3-content` 的原始 `f64` 坐标是冻结输入，不进快照与哈希。
- 跨平台确定性已在 Windows 与 Debian 12 x86_64 / rustc 1.99.1 通过离线 golden hash 逐字节比对验证（见 ADR 0002 复核记录与 `openspec/specs/cross-platform-determinism/spec.md`）；macOS、其它 CPU 架构（ARM64 等）与其它 rustc 版本仍属待验证项，不得声称全平台达成。

## 6. 资产与法律（ADR 0001）

- 零资产定义按 `openwar3` 口径（用户 2026-12-26 拍板，见 ADR 0001 同日复核记录）：**只排除暴雪资产文件**——仓库不含 MPQ / W3X / BLP / MDX / MDL / W3E / DOO / SLK 及其派生的 JSON / PNG / GLB / 音效 / 地图 / 导出数据目录；导出数据留在玩家本机，由 gitignored 的 `config.toml` 提供路径，`.gitignore` 与 CI 资产扫描双重把关。
- **引擎自研逻辑代码属 Original code**：可以包含四字符 rawcode 分派键、行为语义注册表、技能名等字符串常量，以及按 `openwar3`（MIT，与 GPLv3 单向兼容）实现逻辑用 Rust 重写的玩法功能；这些不是 copyrighted assets，不受零资产红线约束。数值真值仍运行时读玩家本机合法导出表、不冻结进编译期默认常量（ADR 0004）。`W3AndroidEngine`（AGPLv3）仍只读语义参考、不复制代码，且优先级低于 `openwar3`。
- 新增依赖前检查许可证与 GPLv3 兼容性；`Cargo.lock` 提交；第三方代码在 `NOTICE.md` 登记。
- 密钥、`config.toml`、relay ticket、`.env` 一律不入库。

## 7. 命令速查

| 用途 | 命令 |
|---|---|
| 统一运维入口（`--help` / `doctor` / `build` / `test` / `check`） | `python tools/scripts/dazhang.py --help` |
| 单元测试 | `cargo test -p w3-core --lib` |
| 确定性验收 | `cargo test -p w3-core --test determinism -- --nocapture` |
| 内容层测试 | `cargo test -p w3-content` |
| 全量测试 | `cargo test --workspace` |
| 格式（提交前校验） | `cargo fmt --all -- --check` |
| 格式（写完自动排版） | `cargo fmt --all` |
| 编码 | `python tools/scripts/check_encoding.py` |
| 源码约定 | `python tools/scripts/check_source_conventions.py` |
| 源码分析知识库 | `python tools/scripts/check_analysis_docs.py` |
| 开发操作手册 | `python tools/scripts/check_development_docs.py` |
| 提交信息 | `python tools/scripts/check_commit_messages.py` |
| 统一门禁 | `python tools/scripts/verify_all.py` |
| 端到端加载 | `cargo run -p w3-content --example load_export -- <map-dir> <table.json>` |
| OpenSpec | `openspec list` / `openspec validate <change>` / `openspec archive <change> -y` |

`python tools/scripts/dazhang.py` 是统一运维入口（完整用法与三档前置依赖见 `README.md`「快速开始」）：`--help` 自描述全部子命令，`doctor` 只读自检，`build` / `test` 默认低影响（`--full-speed` 恢复全速、`--jobs N` 手动并行数），`check` 转发本表的统一门禁。脚本只做命令编排与前置校验，不重写门禁逻辑；**CI 不经过该入口**，仍直接跑 `python tools/scripts/verify_all.py`。

## 8. OpenSpec 工作流

- schema `spec-driven`，artifact 顺序 `proposal → specs → design → tasks`；项目上下文与 per-artifact 规则在 `openspec/config.yaml`。
- 新建提案：`openspec new change <name>` → `openspec status --change <name> --json` → `openspec instructions <artifact> --change <name> --json` → 写文件 → `openspec validate <name>`；完成后 `/opsx:archive`。
- 已归档的 P0–P6 在 `openspec/changes/archive/`；主 specs 是 source of truth。
- **ADR 记"为什么决定"，OpenSpec 记"系统该做什么"**；spec 必须引用 ADR 编号，避免两份规范打架。
- **决策纪要**：每个 change 在 `proposal` 阶段同步产出 `decision-memo.md`（模板 `openspec/decision-memo.template.md`，含「## 规则文档同步」/「## 移植文档同步」/「## 源码分析同步」三类收尾结论小节，结构与豁免口径由 `verify_all.py` 校验）。只记三类：拍板决策（含被否备选与理由）、承重约束（逐条带 `file:line` / commit / 命令输出证据锚）、待确认项；**无证据项 MUST NOT 写成「用户已确认」，不拿沉默当授权**。能自查的事实不问人，不确定先给「推荐 + 依据 + 代价 + 备选」再请人拍板。
- 决策纪要是纯文档，不进状态哈希 / 快照、不含资产；目标与方向已清楚的小改动可显式声明省略，但范围 / 方案澄清、事实核对、决定确认三件事不可省。
- **成文顺序与四件套一致性**：决策纪要把承重约束与拍板决策逐条站稳后，才进入成文，按 `proposal → specs → design → tasks`（`/opsx:propose`）在同一轮提案流程内生成完整四件套；MUST NOT 先成文再靠局部补改收敛（会让 proposal 的 Scope、specs 的 `#### Scenario:`、design 的 alternatives、tasks 的步骤互相打架）。实施返工确需改动任一 artifact 时，MUST 同步回查其余三份并一起更新，不允许只改一份；由 `critic` 清单第 7 / 10 项复核。
- 一个 change 一个 owner，配一个只读 critic；`mode` 不使用 `bypassPermissions`。

## 9. Subagent 工作流

| Subagent | 职责 | 可写范围 | tools |
|---|---|---|---|
| `spec-steward` | OpenSpec change 制作 / validate / archive，维护 ADR 与 spec 一致性 | `openspec/`、`docs/decisions/` | — |
| `sim-owner` | `w3-core` 唯一实现所有者，守 ADR 0002 | `crates/w3-core/` | — |
| `content-owner` | `w3-content`，守资产合规 | `crates/w3-content/` | — |
| `client-owner` | P6 可玩客户端集成层唯一实现所有者，守 ADR 0002 与只读表现边界 | `crates/w3-client/`、`crates/w3-render/` | — |
| `net-owner` | `w3-net` / `w3-relay` 网络传输层唯一实现所有者，守 ADR 0002 与 ADR 0005 canonical 约束 | `crates/w3-net/`、`crates/w3-relay/` | — |
| `asset-pipeline` | 跑上游 dev-setup、验证导出、记录 schema 变化 | 只读上游仓库，产物留本机 | — |
| `tooling-owner` | 跨平台工具脚本 / CI 配置 / 容器化交付文件的唯一实现所有者，守 ADR 0001 与 §2 脚本跨平台基线 | `tools/scripts/`、`tools/docker/`、`.github/` | — |
| `critic` | 审查确定性、所有权、许可证、编码、资产入库 | **只读，不写任何文件** | — |
| `docs-owner` | README / NOTICE / CONTRIBUTING / UPSTREAM 同步，维护参考项目矩阵与 `docs/INDEX.md` | 文档文件 | — |
| `reference-researcher` | 按 `docs/references/UPSTREAM.md` 矩阵对五个参考项目（矩阵 T1–T7）做只读调研，产出带证据锚的对照报告 | **只读，不写任何文件** | — |
| `warsmash-archaeologist` | 对 `W3AndroidEngine`（AGPLv3，Warsmash 下游分支）固定提交做只读考古（`viewer5/` 相机 / 场景 / 渲染、JASS2 / FDF / 玩法格式语义），按 `docs/porting/00-索引.md` 出带 `路径:行号` 锚的「考古对照报告」；`warsmash` token 与目录沿用不变 | **只读，不写任何文件** | `Read` / `Glob` / `Grep` / 只读 `Bash` |
| `vera20k-archaeologist` | 对 `vera20k` 固定提交做只读考古（确定性内核 / lockstep / 网络传输 / crate 拆分），出带 `路径:行号` 锚的「考古对照报告」 | **只读，不写任何文件** | `Read` / `Glob` / `Grep` / 只读 `Bash` |
| `openwar3-archaeologist` | 对 `openwar3` 固定提交做只读考古（技能语义 / AI / 运行时数据读取 / 联机回放工程实践），出带 `路径:行号` 锚的「考古对照报告」 | **只读，不写任何文件** | `Read` / `Glob` / `Grep` / 只读 `Bash` |
| `port-doc-syncer` | 把考古对照报告按 `docs/porting/00-索引.md` 写作约定（front matter / 九段结构 / 状态标记 / 就地更新 / 不重编号）同步进移植知识库，维护索引与合规边界 | `docs/porting/**`，不改 `crates/` 与 `openspec/` | `Read` / `Write` / `Edit` / `Glob` / `Grep` |
| `source-analysis-researcher` | 按 `docs/analysis/00-索引.md` 的 owner 映射对本项目 `crates/**` 做只读调研，出带可打开 `crates/<path>:行号` 锚的「源码分析对照报告」 | **只读，不写任何文件** | `Read` / `Glob` / `Grep` / 只读 `Bash` |
| `analysis-doc-syncer` | 把源码分析结论按 `docs/analysis/00-索引.md` 写作约定（front matter / 七段结构 / mermaid 围栏 / 可打开锚 / 稳定度迁移）同步进源码分析知识库 | `docs/analysis/**`，不改 `crates/` / `openspec/` / `docs/porting/**` | `Read` / `Write` / `Edit` / `Glob` / `Grep` |

- 定义文件在 `.codebuddy/agents/`；每个 subagent 声明 own files 与 tools，继承 `permissions.deny`；critic 与两个 `*-archaeologist` 只读；Agent Team 的 leader 只编排不写。上表 `tools` 列只列本轮新增 subagent 的显式 tools，既有 subagent 的 tools 以 `.codebuddy/agents/` 定义文件为准（`—` 表示不在本表重复）。
- 串联（**一次参考对照 + 一次规格门 + 一次考古对照 + 一次源码分析对照 + 一次代码门**）：`reference-researcher` 按 `docs/references/UPSTREAM.md` 矩阵出「参考对照报告」（凡 T1–T7 命中的 change MUST 有）→ `/opsx:propose` → `spec-steward` 产出四件套（含 `design.md`「## 参考项目对照」）与 `decision-memo.md` → **规格门**：`critic` 按清单第 7 / 10 项与 §8 四件套一致性审规格，按输出格式出报告，**由人拍板**（不拿沉默当授权）；批准记录（`status: approved` + 四件套指纹）写进 `decision-memo.md` 的「规格门」小节（格式见 `openspec/decision-memo.template.md`），此后**规格锁定**并由 `verify_all.py` 机械校验 → **一次考古对照**：`warsmash-archaeologist` / `vera20k-archaeologist` / `openwar3-archaeologist` 按 `docs/porting/00-索引.md` 的 token→目录映射对固定提交做只读考古、出带 `路径:行号` 锚的「考古对照报告」 → `/opsx:apply`（对应 owner）→ **移植文档同步**：`port-doc-syncer` 把考古结论按九段结构同步进 `docs/porting/**` → **源码分析对照与同步**：`source-analysis-researcher` 按 `docs/analysis/00-索引.md` 的 owner 映射出带 `crates/<path>:行号` 锚的「源码分析对照报告」，`analysis-doc-syncer` 按七段结构同步进 `docs/analysis/**`（目录 / 篇目移动时同 commit 同步分组索引、`docs/INDEX.md` 逐文件登记与「改名 / 重定向表」）→ `critic` 代码门（全清单）→ 本地 commit → **人工 push** → CI 在 Windows / Linux 双平台跑 `python tools/scripts/verify_all.py` 门禁 → `/opsx:archive`。
- **移植复刻工作流边界**：考古 subagent（`warsmash-archaeologist` / `vera20k-archaeologist` / `openwar3-archaeologist`）**只读、不写任何文件**，报告在对话内产出；`port-doc-syncer` **只写 `docs/porting/**`**，不改 `crates/` 与 `openspec/`（不写 Rust 源码 / CI / 工具脚本 / 四件套）。`docs/porting/` 是 [`docs/INDEX.md`](docs/INDEX.md) 的 **L3 推导层、非权威**，不得覆盖 `CODEBUDDY.md` / `WC3-MELEE-RULES.md` / ADR / `openspec/specs`；固定提交、锚写法、就地更新、编号不重排与短代码片段对照的合规边界见 `docs/porting/00-索引.md`，AGPLv3 衍生作品争议已由用户 2026-12-13 拍板接受并如实登记于 ADR 0001 修订记录，不静默放宽。**源码分析工作流边界**（用户 2027-01-01 拍板「独立 `docs/analysis/` 层 + 机械门禁」）：`source-analysis-researcher` **只读、不写任何文件**；`analysis-doc-syncer` **只写 `docs/analysis/**`**，不改 `crates/` / `openspec/` / `CODEBUDDY.md` / `tools/scripts/` / `docs/porting/**`，`docs/INDEX.md` 由主 agent / `docs-owner` 同步；`docs/analysis/` 是 [`docs/INDEX.md`](docs/INDEX.md) 的 **L3' 推导层、非权威**，与 `docs/porting/` 的上游考古互不替代，写作约定见 `docs/analysis/00-索引.md`。
- **知识库文档图形化表达（正式规则，2026-12-28 用户拍板固化）**：`docs/porting/**` 与 `docs/analysis/**` 等知识库文档凡涉及架构 / 模块组织 / 函数调用流程 / 交互 / 关键算法，MUST 用 `mermaid` 图形（`flowchart` / `classDiagram` / `sequenceDiagram` / `stateDiagram-v2`）把整体与细节说清楚，图内节点只用类名 / 字段名 / 方法名 / 语义标签；`路径:行号` 只作复核入口（图前溯源锚 + 图后逐锚说明表），**不得用行号堆砌代替解释**——上游 git 更新后行号漂移，图按符号名定位仍可读。九段结构篇目 / 对照篇新建或就地更新时先自查 mermaid 覆盖度，缺图存量篇目按同口径补齐；图围栏守 `docs/porting/00-索引.md`「mermaid 图围栏」（≤80 行、前后 3 行内有 `路径:行号` 锚、逐锚说明表、不贴上游代码片段），由 `critic` 与 `tools/scripts/check_porting_docs.py` / `tools/scripts/check_analysis_docs.py` 复核（`docs/analysis/**` 守 `docs/analysis/00-索引.md` 的「mermaid 图围栏」与七段结构）。索引类 `00-索引.md` 以导航表为主、不受本条 MUST 约束。
- **规格锁定与重审**：实现期确需改动四件套任一 artifact 即视为解锁（指纹失配由 `verify_all.py` 判定），MUST 按 §8 同步回查其余三份，由 `spec-steward` 修订后**重走规格门**（重新出报告、重新由人拍板），不得由实现方自行放行。目标与方向已清楚的小改动、纯文档 / 规则改动可显式声明省略规格门，但人工清单如实标注与 `verify_all.py` 门禁不可省。
- **Rust 源码格式化门禁（所有写 Rust 的 subagent）**：写代码时即按 `rustfmt` 默认风格组织；写完后先 `cargo fmt --all`，提交前 `cargo fmt --all -- --check`；`critic` 在提交前 review MUST 复跑该校验，不通过不得提交。提交信息描述按第 3 节用中文。
- **只读参考项目共五个**（见第 1 节 / `docs/references/UPSTREAM.md`）：按「按任务类型的强制参考矩阵」**融入工作流**——凡 T1–T7 命中的 change MUST 经 `reference-researcher` 出对照报告、MUST 在 `design.md` 落「## 参考项目对照」、由 `critic` 第 12 项复核；`W3AndroidEngine` 是 Java 17 / LibGDX 的「Warsmash Reforged」、`WarsmashModEngine` 的下游分支、AGPLv3，仅作 JASS2 / FDF / 对象数据分层 / 相机与 UI 格式的补充参考（矩阵 T4 次参考），五个项目均不复制代码进仓库，AGPLv3 与 GPLv3 组合有条件，未经 ADR 0001 复核不得引入其代码；`openwar3` 是 TypeScript 的 WC3 引擎复刻、MIT，**优先级高于 `W3AndroidEngine`**，既是矩阵 T4 玩法 / 技能语义主参考（`SPELL_HANDLERS` / `useSpecific` / 条件逻辑 / AI 施法，这段时间技能功能模块的设计来源），也承接 T7 运行时数据读取 / 跨平台交付 / 联机重连与回放 / AI 与 HUD 交互工程实践；其 README / docs 实测与自述结论 MUST NOT 冒充本项目已验证事实，WC3 数据格式 / 场景 HUD 主参考仍分别是 T3 / T5，WC3 业务规则仍以 `WC3-MELEE-RULES.md` 为唯一权威、数值真值仍读本机导出表（ADR 0004）。
- **源码分析知识库与机械门禁（用户 2027-01-01 拍板）**：`docs/analysis/` 按 crate 分组（`core/` / `content/` / `net/` / `client/` / `crosscutting/` / `staging/`），`F:` 风格 owner 映射见 `docs/analysis/00-索引.md`；实现变更后 MUST 回查分组索引、[`docs/INDEX.md`](docs/INDEX.md) 逐文件登记与受影响 `crates/` 锚（借 Linux `MAINTAINERS` 的 `F:` 绑定与 `checkpatch.pl` 的「文件增删移是否需更新 MAINTAINERS」提醒）。机械门禁两层：`python tools/scripts/check_analysis_docs.py` 校验布局 / front matter / 索引 / 死链 / **锚行号真实可打开** / mermaid 围栏 / 资产（含 `--selftest` 缺陷态反向验证），`verify_all.py::analysis_doc_sync_check()` 校验已过规格门且成文期触及 `crates/` 的 active change 在 `decision-memo.md` 给出「## 源码分析同步」结论；`pending` / `waived` / `legacy-exempt` / 省略说明 / 非实现型 change 豁免，口径与「规则文档同步」一致，只校验结构、结论真伪由 `critic` 复核。
- **开发操作手册 L4 层（用户 2027-01-01 拍板）**：[`docs/development/`](docs/development/00-索引.md) 承载 clone 后如何编译、本机 war3 目录与配置、如何导出 war3 资源、门禁与排障等**规定性操作手册**，由 `docs-owner` 维护；与 `docs/analysis/`（L3' 推导层源码分析）、`docs/references/EXPORT-YAML-SCHEMA.md`（L2 导出 schema 权威）互不替代，[`README.md`](README.md)「快速开始」只留最短命令清单并链接到该层。单一事实源为 `config.toml.example`（配置键）、`tools/scripts/dazhang.py`（子命令）与 `EXPORT-YAML-SCHEMA.md`（目录结构）；`python tools/scripts/check_development_docs.py` 校验布局 / front matter / 索引 / 死链 / **配置键与 CLI 子命令同源** / 资产链接（含 `--selftest` 反向验证），`verify_all.py::development_doc_sync_hint()` 在单一事实源变更而文档未同步时给结构化提醒（只提示、不拦截）。脚本 / 配置变更 MUST 同 commit 回查对应篇目。
- **工具脚本跨平台（所有 subagent）**：需要脚本时用 Python（`tools/scripts/*.py`）或 Node（`tools/scripts/*.mjs`），不写 `.ps1` / `.sh` / `.bat` / `.cmd`；平台差异在脚本内判断，不维护两套。规则与理由见第 2 节。

- **WC3 业务规则基线（全局，所有 subagent 适用）**：`docs/references/WC3-MELEE-RULES.md` 是玩法实现的**需求源**，含 1.0 范围 S1–S6 与规则编号 `R-x.y`。凡涉及玩法 / 单位 / 建筑 / 资源 / 英雄 / 道具 / 野怪 / 中立建筑 / 联机 / 回放的 change，MUST 在 proposal / design / specs / tasks 引用规则编号；`critic` 按清单第 13 项复核符合性。规则与本机导出数据不符时先标 `[待核]` 并回到人拍板，不静默改规则（见该文 §14）。**特别注意 R1 实体分类与命令可移动性**——金矿 / 树木 / 主基地等建筑与资源点 MUST NOT 响应 `Move`。
- **规则文档同步（正式规则，2026-11-22 用户拍板固化）**：`docs/references/WC3-MELEE-RULES.md` 是玩法实现的需求源，玩法 change 收尾 MUST 在 `decision-memo.md` 的「## 规则文档同步」小节给出「是否需同步本文」的结论并更新附录「规则 → 实现覆盖对照」与 §15 变更记录（见该文 §14 第 5 条）。`tools/scripts/verify_all.py::rule_doc_sync_check()` 做结构门禁——仅对过规格门 `status: approved` 且 `design.md` 引用 `R-x.y` 的玩法 change 校验该小节存在且非空，`pending` / `waived` / `legacy-exempt` / 省略说明 / 非玩法 change 豁免，不误伤历史归档 change；`openspec/config.yaml` 的 `rules.proposal` / `rules.tasks` 与 `openspec/decision-memo.template.md` 承载强制约定与骨架，`critic` 按清单第 13 项做内容层复核。结论的语义真实性（是否真同步、是否把规则编号引用冒充已实现、真窗口人工清单是否未标通过）由 `critic` 复核，机械门禁只校验结构、不冒充语义验证。

## 10. AI 与人工的责任边界

- **AI**：实现、测试、文档、本地提交、本地只读查询、本地门禁执行。
- **人工独占**：`push` / `fetch` / `pull` / `clone` 及任何远端变更、发布、合并 PR、服务器与密钥操作、许可证变更、依赖重大升级。
