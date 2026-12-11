# 决策纪要 — `tools-scripts-docker-layout`

> 取料纪律：基于仓库 artifacts 回填；「拍板」项须有明确记载，找不到的一律进「待确认项」，不把 AI 事后归纳写成「用户已确认」。
> 合规边界：纯文档，不进状态哈希 / 快照、不含资产。
> 本轮只成文与 validate、不 apply；用户已拍板三项方案并要求走完整 OpenSpec 流程，故**不写「## 省略说明」**、不免规格门。`## 规格门` 保持 `status: pending`，由人拍板后回填（AI 未 self-approve）。

## 承重约束（逐条带锚）

| # | 约束 | 证据锚 |
|---|---|---|
| C1 | Docker 官方「Build context」文档：Dockerfile-specific ignore 与 Dockerfile **同目录**、命名 `<Dockerfile名>.dockerignore`，**优先于**上下文根 `.dockerignore`；`docker build` 默认走 Buildx / BuildKit；ignore 文件自身自动排除、仍随 Dockerfile 发送给 builder；**排除规则路径语义相对构建上下文根**、非相对 Dockerfile 目录。这是「两份 ignore 与 Dockerfile 同放 `tools/docker/`、排除清单逐字复制仍生效」的前提 | 用户提供的 Docker 官方「Build context」文档结论（仓库外证据 / 人工确认项，本轮据用户查明口径登记、未在本机二次打开）；本机 `docker --version` 与 `command -v docker` 均输出 `docker: command not found`（2026-12-11 实测命令输出） |
| C2 | 真容器验收**只能列「待人工」**，不得在本仓库声称已验证 BuildKit ignore 生效或镜像可构建 | `docker --version` → `/usr/bin/bash: line 4: docker: command not found`；`command -v docker` → `docker: command not found`（2026-12-11 本机命令输出） |
| C3 | **真值口径现状（逐条按真实锚）**：① `.dockerignore:1`「只排除，不写任何本机绝对路径（ADR 0001）」、`:2`「必须保留 Cargo.toml / Cargo.lock / rust-toolchain.toml / crates/** /」、`:3`「tools/setup_protoc.py 与 proto 定义；`**` 覆盖任意层级（含根目录）」——`:1-3` **不含**「复用现有 .dockerignore」字样；② `Dockerfile.export:2` 才是「构建上下文复用现有 .dockerignore」；③ `openspec/specs/docker-export-container/spec.md:24` 的 requirement 以「复用现有 `.dockerignore` SHALL …」开头，`:27` 的 Scenario WHEN 写「`.dockerignore` 生效后 `docker build -f Dockerfile.export`」、`:28` 的 THEN 锚「`.dockerignore:5-72`」。迁移后 ②③ 的失效单一真值口径 MUST 改写：`tools/docker/Dockerfile.export:2` 改为双真值口径、两份 ignore **头部新增**双真值注释（原 72 行清单逐字复制、只在头部加口径说明）、两个 Docker 主 spec 同步字面。判据 MUST 收窄到精确串「构建上下文复用现有」或明确指向 `.dockerignore` 的失效单一真值措辞（正则 `复用现有 .?\\.dockerignore`），`path` 限定到 `tools/docker/Dockerfile.export` 与两份 ignore、tasks 3.2 限定到两个 Docker 主 spec；**显式豁免、零改动** `tools/docker/Dockerfile:17` 的 protoc 31.1 单一真值与 `openspec/specs/ci-protoc-provisioning/spec.md:23` 的 Scenario（均为 protoc 版本语义、非本次 `.dockerignore` 真值口径；后者还属 B2 白名单外的主 spec 身份键，改了破坏 `openspec validate --all`） | `.dockerignore:1` / `:2` / `:3`（逐行只读核实；`wc -l .dockerignore` → 72）、`Dockerfile.export:2`（「构建上下文复用现有 .dockerignore」）、`Dockerfile:17`（「复用 tools/setup_protoc.py 的 31.1 单一真值」）、`openspec/specs/docker-export-container/spec.md:24,27,28`、`openspec/specs/ci-protoc-provisioning/spec.md:23`（`#### Scenario: 31.1 单一真值口径不被升级`） |
| C4 | 主 `openspec/specs/verification-cli/spec.md` 整篇规格对象是 `python tools/verify_all.py` 的 `--fingerprint` 输出契约与退出码，命令字面改动即触及该 spec 的 requirement / Scenario | `openspec/specs/verification-cli/spec.md:10,16,22,26,35,55`（逐行只读核实均为 `python tools/verify_all.py` 字面） |
| C5 | 两个 Docker 主 spec 承载 Dockerfile / `.dockerignore` / `docker build` 字面；迁移须同步这两个 spec 的 requirement 与 Scenario | `openspec/specs/docker-linux-server-support/spec.md:13,22,25,58,61,65,77,78`；`openspec/specs/docker-export-container/spec.md:15,24,27,28,44,68,75,87,88`（逐行只读核实） |
| C6 | 全仓主 specs 改动面：**14 个主 spec 文件、41 行 `python tools/x.py`、11 行 Dockerfile·`.dockerignore` 字面、9 处 `docker build`** | `grep -rl "python tools/.*\.py" openspec/specs/ \| wc -l` → 14；`grep -rc "python tools/.*\.py" openspec/specs/` 逐文件计数合计 → 41 行（按字面串计 49 处，其中 38 处为 `verify_all.py`，属计数单位差异）；`grep -rnoE "Dockerfile\|\.dockerignore" openspec/specs/` → 11 行 / 15 个字面串；`grep -rho "docker build" openspec/specs/ \| wc -l` → 9；逐行明细见 `openspec/specs/docker-export-container/spec.md:12,15,19,20,24,27,28,68` 与 `docker-linux-server-support/spec.md:10,22,25` |
| C7 | `tools/verify_all.py:207-246` 的 `spec_gate_check()` **只校验 active change 目录内四件套**（`proposal` / `design` / `specs` / `tasks`），**不含** decision-memo、主 specs、archive；主 specs 改字面不触发规格解锁 | `tools/verify_all.py:207-246`（`spec_gate_check()` 函数体、`spec_artifact_fingerprint(change_dir)` 调用）、`tools/verify_all.py:17`（`ROOT`）；`openspec/specs/verification-cli/spec.md:10,12`（指纹口径与「不进状态哈希 / 快照」声明） |
| C8 | 7 个 active change 规格门均 `status: approved` + `fingerprint`（各自 decision-memo「## 规格门」）；改任一 approved 四件套 ⇒ 指纹失配 ⇒ 按 `CODEBUDDY.md §8` 重走规格门 | `openspec list` 输出 7 个 active change；逐个 `grep -m1 "^- status:" openspec/changes/*/decision-memo.md` → 全为 `- status: approved`（`fix-ei-start-and-minimap`、`p12`–`p17`）；`CODEBUDDY.md §8` 规格锁定与重审 |
| C9 | **史料不改**：7 个 active 四件套里 64 行旧路径、`openspec/changes/archive/**`、`docs/references/WC3-MELEE-RULES.md` §15 变更记录 `:439-490` 一律作为史料保留 | `grep -rn "python tools/" <7 个 active change>/{proposal.md,design.md,tasks.md,specs/}` → 64 行（含 decision-memo 的全体 md 为 87 行，口径差异如实登记）；`grep -rn "python tools/\|Dockerfile\|docker build" openspec/changes/archive/ --include="*.md"` → 496 行（用户查明口径 506 行，量级一致、均不改）；`docs/references/WC3-MELEE-RULES.md:427`（`## 15. 变更记录` 起）与 `:439-490`；`UPSTREAM.md:43`「归档历史快照不回填」先例 |
| C10 | 6 个脚本 `ROOT = Path(__file__).resolve().parent.parent` 迁移后须改 `.parent.parent.parent`，否则门禁脚本从 `tools/scripts/` 推导到 `tools/` 而非仓库根；`check_source_conventions.py:115` 的 `tools_dir.iterdir()` 须改扫 `tools/scripts/`，否则平台专属脚本后缀门禁空转；`check_encoding.py` 无 ROOT 常量、靠 `git ls-files` + CWD=ROOT，只需调用方改路径 | `tools/verify_all.py:17,320-331`、`tools/dazhang.py:29-30,60,171`、`tools/check_source_conventions.py:15,115-121`、`tools/check_code_budget.py:30-32`（`BASELINE = ROOT / "tools" / "code_budget_baseline.json"`）、`tools/check_commit_messages.py:20`、`tools/gameplay_online_smoke.py:27`；`tools/check_encoding.py:37-51`（`tracked_files()` 用 `git ls-files --cached --others --exclude-standard -z`，`--others` **实际覆盖 `??` 未跟踪文件**，`subprocess.run` 无 `cwd`、由调用方以仓库根 CWD 调用；`python tools/check_encoding.py` → `Encoding check OK: 797 text files checked`，2026-12-11 本机命令输出） |
| C11 | CI 六条 `run: python tools/...`、`.codebuddy/settings.json` 两条 allow 与一条 PreToolUse hook、`Dockerfile:19` 的 `RUN python3 tools/setup_protoc.py` 都是命令字面消费者 | `.github/workflows/ci.yml:30,33,39,42,61,77`（另 `:6,36` 为注释）；`.codebuddy/settings.json:19,20`（`Bash(python tools/check_encoding.py:*)` / `Bash(python tools/verify_all.py:*)`）、`:52`（`"command": "python tools/guard_git_remote.py"`）；`Dockerfile:19` 只读核实为 `RUN python3 tools/setup_protoc.py --platform linux-x86_64 \` |
| C12 | `.codebuddy/settings.json` 的 hook / allow **由用户随后手动改**（3 行），AI 被 `permissions.deny` 禁止编辑权限配置 | 用户拍板第 2 项明确记载；`CODEBUDDY.md §4` 权限矩阵 / §10 AI 与人工责任边界；`.codebuddy/settings.json` 的 `permissions.deny` 与 `PreToolUse` hook `tools/guard_git_remote.py`（`CODEBUDDY.md §4` 第 2 层技术强制） |
| C13 | `test_*.py` 用 `sys.path.insert(0, str(Path(__file__).resolve().parent))` 同目录 import，整组 16 个 `.py` + `code_budget_baseline.json` 同迁不破坏 import | `tools/test_check_commit_messages.py:21`、`tools/test_dazhang.py:19`、`tools/test_gen_misc_tables.py:13`、`tools/test_lan_smoke.py:13`、`tools/test_verify_all.py:21`；`ls tools/*.py tools/*.json` → 16 个 `.py` + `code_budget_baseline.json` |
| C14 | ADR 0001：不新增资产 / 密钥，两份 ignore 纯复制、排除规则路径语义仍相对上下文根；根 `.gitignore` 与 `verify_all.py::asset_scan()` 不受 `.dockerignore` 位置影响。ADR 0002：不动 `crates/`、不 bump 版本号、零确定性影响 | `docs/decisions/0001-license.md`、`docs/decisions/0002-determinism.md`、`CODEBUDDY.md §5` / §6；`tools/verify_all.py` 的 `asset_scan()`；`.dockerignore:1`（「只排除，不写任何本机绝对路径（ADR 0001）」） |
| C15 | 构建上下文仍是仓库根，`COPY . .` 要取 `Cargo.toml` / `Cargo.lock` / `crates/**`；两条命令为 `docker build -f tools/docker/Dockerfile -t w3-relay .` 与 `docker build -f tools/docker/Dockerfile.export -t w3-export .` | `Dockerfile:14-15`（`WORKDIR /build` + `COPY . .`）、`Dockerfile.export` builder 段；用户拍板第 1 项与「目标布局 / 构建上下文仍是仓库根」明确记载；`CODEBUDDY.md §9` `tooling-owner` 可写范围（根目录 `Dockerfile*` / `.dockerignore` / `docker-compose*.yml`） |
| C16 | 参考矩阵判定 **T1–T7 均不命中**（纯工程目录布局 / CI 编排 / 命令字面同步，不涉玩法语义、资产管线语义、确定性内核与跨平台验收方法论实现），沿用 p16 先例；本轮不委派 `reference-researcher`、无对照报告、无参考缺口 | `docs/references/UPSTREAM.md:104-114`（矩阵 T1–T7 与触发时机）、`UPSTREAM.md:118`（凡涉及 T1–T7 才 MUST 出报告）；`openspec/changes/p16-reverse-engineering-workflow/design.md`「## 参考项目对照」（同判定先例）、`p12-ability-doc-reconciliation/design.md` 同小节；`openspec/config.yaml rules.design` |

## 拍板决策（含被否备选与理由）

- **P1 根 `Dockerfile` / `Dockerfile.export` → `tools/docker/`，`.dockerignore` 一并移走**，改用 BuildKit Dockerfile-specific ignore：`tools/docker/Dockerfile.dockerignore` 与 `tools/docker/Dockerfile.export.dockerignore` 两份，原 72 行清单逐字复制、内容一致，**只在头部新增双真值口径注释**（不改清单任何一行）。锚：用户拍板第 1 项（本轮任务书明确记载）、C1 / C3 / C15。**被否备选：`.dockerignore` 留根作为单一真值**——被用户否决，理由是根目录整洁；代价是接受「双真值漂移」风险（见 `design.md` Risks），用「逐字复制 + 一致性验证命令」缓解。
- **P2 `tools/` 下 16 个 `.py` + `code_budget_baseline.json` → `tools/scripts/`，`.codebuddy/settings.json` 的 hook / allow 由用户随后手动改（AI 被 `permissions.deny` 禁止编辑）**。锚：用户拍板第 2 项、C10 / C11 / C12 / C13。**被否备选：脚本留在 `tools/` 根只搬 Docker 文件**（根目录整洁目标只完成一半，否决）；**只搬部分脚本 / 用软链**（`test_*.py` 同目录 import 与 Windows 跨平台基线不允许，否决，见 `CODEBUDDY.md §2` 工具脚本跨平台约定）。
- **P3 走完整 OpenSpec 流程**（四件套 + 决策纪要 + 参考对照判定 + 规格门 + 代码门 + 门禁），不做「小改动省略」。锚：用户拍板第 3 项、C7 / C8 / C16；`CODEBUDDY.md §8` / §9。**被否备选：以「纯目录整理」为由走 `## 省略说明` / `skip_specs: true` / 规格门 `waived`**——与用户明确要求冲突，否决。
- **P4 构建上下文仍是仓库根、`-f` 指向 `tools/docker/` 下 Dockerfile**（由三项拍板派生的实施口径）。锚：用户「目标布局 / 构建上下文仍是仓库根 / 两条 build 命令」明确记载、C1 / C15。**被否备选：把构建上下文也收进 `tools/docker/`**——`COPY . .` 将取不到 `Cargo.toml` / `Cargo.lock` / `crates/**`，否决。
- **P5 史料一律不改、主 specs 属可改面**（由 C7 / C8 / C9 派生的边界口径，用户已查明并写入本轮任务书）。锚：C7 / C8 / C9、`CODEBUDDY.md §8`。**被否备选：顺手把 7 个 approved 四件套 / archive / 规则文档 §15 的旧路径一起批量替换**——会触发指纹失配、按 §8 重走 7 次规格门，否决。

## 被否方向台账

- **R1 `.dockerignore` 留根作为单一真值** → 用户以「根目录整洁」否决（P1）；若后续 Dockerfile-specific ignore 在目标 Builder 上不生效（见待确认项 legacy builder），MUST 整体重估，不沿用旧否决。
- **R2 连 active 四件套 / archive / `WC3-MELEE-RULES.md §15` 一起改** → 按 `CODEBUDDY.md §8` 指纹失配须重走规格门，且史料不回填是先例（`UPSTREAM.md:43`），否决（P5）。
- **R3 把构建上下文挪进 `tools/docker/` 或改 `-f` 相对路径语义** → 违反 C15 / C1 排除规则路径相对上下文根，否决（P4）。
- **R4 以「小改动」豁免规格门 / 省略决策纪要** → 与 P3 冲突，否决。

## 待确认项（如实标注，不冒充已拍板）

- **真容器验收** → 本机 `docker: command not found`（C2），`docker build -f tools/docker/Dockerfile -t w3-relay .` / `docker build -f tools/docker/Dockerfile.export -t w3-export .` 两条命令的实构建、BuildKit Dockerfile-specific ignore 生效性、镜像零资产边界，全部**待人工**（有 Docker 的环境执行），不得在本仓库标通过。
- **legacy builder**：`DOCKER_BUILDKIT=0` 下 Dockerfile-specific ignore 不生效等于零排除；是否把「必须使用 BuildKit / 禁止 `DOCKER_BUILDKIT=0`」写成硬约束或仅登记为已知限制 → **待用户拍板**（`design.md` Risks / Open Questions 如实登记，不臆造）。
- **`.codebuddy/settings.json` 三行手动改的时序窗口**：hook / allow 失效窗口内 AI 侧门禁如何自证 → 待用户改完后由代码门 `critic` 复核（C12）。
- **规格门批准记录回填**：`status: approved` + 四件套 `fingerprint` + `approved_by` + `date` → 待 `critic` 规格门报告与用户拍板后由 `spec-steward` 回填，本轮 `pending`、AI 未 self-approve（C8）。
- **apply 阶段批次分工与 owner 序列**：成文 owner 为 `spec-steward`；B0 用户手动改 settings.json、B1 `tooling-owner`、B2 `spec-steward`、B3 `docs-owner` / leader 按 `CODEBUDDY.md §8`「一个 change 一个 owner」按批次串行、不同时改多 owner 文件 → 由 leader 在规格门批准后编排确认。
- **已知限制（代码门 residual，仅呈现不足、不影响运行，不扩范围）**：`crates/w3-core/tests/golden_hash.rs:916`、`crates/w3-export/src/export/{misc,yaml}.rs:6,7` 共 3 处 Rust `//!` 注释仍写 `tools/gen_misc_tables.py`；`README.md:192-197`「目录（P0–P2）」仍展示旧单层 `tools/` 树；`tools/docker/Dockerfile:18` 的「31.1 单一真值」与两份 `*.dockerignore:8` 的裸 `tools/setup_protoc.py` 按 C3 显式豁免与「原 72 行清单逐字副本」要求保留旧路径字面。以上均为注释 / 阶段史料 / 规格豁免，非活调用路径；`crates/` 与史料零改动，故不在本 change 内修正，由代码门 `critic` 如实登记为已知限制（`critic` 报告「已知限制与 residual」小节）。`check_encoding.py` 不覆盖 4 个 Docker 交付文件，由 `tooling-owner.md:37` 登记并字节级复核。

## 停止条件（追加阶段 / 归档前）

1. 承重约束逐条仍有证据锚、无一条被本轮改动证伪（尤其 C1 的 Dockerfile-specific ignore 语义与 C7 的指纹集合边界）。
2. 待确认项已清空或显式豁免（真容器验收 / legacy builder / settings.json 失效窗口 / 规格门回填）。
3. 不以「预设问题问完」「问了 N 轮」当收敛。

## 史料不改（指纹集合边界）

- **指纹集合**：`tools/verify_all.py:207-246` 的 `spec_gate_check()` 与 `spec_artifact_fingerprint()` 只取 active change 目录内 `proposal.md` / `design.md` / `specs/**/*.md` / `tasks.md`；`decision-memo.md`、主 `openspec/specs/**`、`openspec/changes/archive/**` 均不在集合内（C7）。因此**本 change 的四件套与纪要可改**，改主 specs **不触发** `CODEBUDDY.md §8` 规格解锁。
- **一律保留**：7 个 active change 已 `status: approved` + `fingerprint` 的四件套（64 行旧路径）、`openspec/changes/archive/**`（历史快照）、`docs/references/WC3-MELEE-RULES.md` §15 变更记录 `:439-490`（历史沿革）——全部作为史料零改动（C8 / C9；`UPSTREAM.md:43` 先例）。
- **可改面**：本 change 目录内的四件套 / 纪要、主 `openspec/specs/**`（B2 命令字面同步）、`.github/workflows/ci.yml`（B1）、`tools/**`（B0/B1）、根目录 Docker 交付文件（B0）、文档与 agent 定义（B3）、`.codebuddy/settings.json` 三行（仅用户）。
- **违反后果**：改任一 approved 四件套 ⇒ 指纹失配 ⇒ `verify_all.py` 报 `spec gate fingerprint mismatch` ⇒ 按 `CODEBUDDY.md §8` 同步回查其余三份并重走规格门（重新出 `critic` 报告、重新由人拍板）。

## 规则文档同步

- 结论：**无需同步**。本 change 是**非玩法 / 纯工程目录布局 + 命令字面同步 change**，不实现任何玩法、不触及 `docs/references/WC3-MELEE-RULES.md` 的 `R-x.y` 实现状态 / §13.7 现状 / 附录「规则 → 实现覆盖对照」/ §15 变更记录 / 参考项目数量（仍五个）；`docs/references/WC3-MELEE-RULES.md` §15 变更记录 `:439-490` 按「史料不改」零改动（C9）。依据 `WC3-MELEE-RULES.md §14` 第 5 条与 `openspec/config.yaml rules.proposal`。
- MUST NOT 把「引用某编号 / 某 §」冒充「规则已实现」；proposal / specs / design / tasks 不承接任何玩法规则编号的实现需求。
- 结构门禁：`tools/verify_all.py::rule_doc_sync_check()` 仅对过规格门 `status: approved` 且 `design.md` 引用 `R-x.y` 的玩法 change 校验本小节存在且非空；本 change `status: pending` 且非玩法，**`rule_doc_sync_check()` 豁免**。本小节仍按 §14 第 5 条如实给出「无需同步」结论、保持非空；结论语义真实性由 `critic` 清单第 13 项复核，机械门禁只校验结构、不冒充语义验证。

## 规格门

- status: approved
- fingerprint: cc429bfa8ef42860e870d0cad7600a2b8c2e4c92b4ae44b881d4c1a4324b2e8e
- approved_by: 用户（2026-12-11 由人拍板明确批准规格门；`critic` 规格门复审第 2 轮结论「可提交用户批准，0 blocker」；非 AI self-approve、非沉默授权）
- date: 2026-12-11
- reason: 批准依据为用户 2026-12-11 明确拍板批准与 `critic` 规格门复审第 2 轮结论「可提交用户批准，0 blocker」（仓库文件外证据 / 人工确认项，如实登记、不冒充额外验证）。批准记录 5 字段由 `spec-steward` 在人拍板后按 `openspec/decision-memo.template.md:55-61` 格式回填；指纹为修订后四件套指纹，`python tools/verify_all.py --fingerprint tools-scripts-docker-layout` 已实测输出 `cc429bfa…` 并与回填值一致。`decision-memo.md` 不在 `tools/verify_all.py::spec_artifact_fingerprint()` 集合内（C7），回填不动四件套任一 artifact、不触发规格解锁。规格自批准起锁定，此后改任一四件套 artifact 即视为解锁，MUST 按 `CODEBUDDY.md §8` 同步回查其余三份并重走规格门（重新出 `critic` 报告、重新由人拍板），不得由实现方自行放行。

批准前本小节为 `status: pending`、AI 未 self-approve、未填指纹 / 批准人 / 日期 / 省略说明，`spec_gate_check()` 对 `pending` 报 `invalid spec gate status 'pending'` 属**预期 fail-closed 信号**、如实登记、从未绕过；文件内其它小节的「保持 `pending` / 由人拍板后回填 / 未填指纹」为成文期流程约束记录，批准状态一律以本小节 `status: approved` 为准（沿用 p13 / p22 先例）。本轮只回填批准记录，apply 阶段批次分工与 owner 序列、`critic` 代码门、真容器人工验收、本地 commit、人工 push、CI 双平台、`openspec archive tools-scripts-docker-layout -y` 一律待执行、不标通过；批准仅解锁 apply 阶段。
