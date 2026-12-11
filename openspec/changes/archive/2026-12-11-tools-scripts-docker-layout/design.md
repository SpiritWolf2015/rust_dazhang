# Design

## Context

动机见 `proposal.md` 的 Why；requirements 见 `specs/tooling-layout/spec.md`。本节只记成文必须站稳的现状与约束（逐条证据锚见 `decision-memo.md`「承重约束」C1–C16）：

- 现状：根 `Dockerfile` / `Dockerfile.export` / `.dockerignore`（72 行），`tools/` 根 16 个 `.py` + `code_budget_baseline.json`；`Dockerfile:14-15` 的 `COPY . .` 依赖仓库根构建上下文。
- Dockerfile-specific ignore 语义（仓库外证据 / 人工确认项）：与 Dockerfile 同目录、命名 `<Dockerfile名>.dockerignore`，优先于上下文根 `.dockerignore`，`docker build` 默认走 Buildx / BuildKit，ignore 文件自身自动排除但随 Dockerfile 发送给 builder；**排除规则路径语义相对构建上下文根**，不是相对 Dockerfile 目录（C1）。
- 指纹集合边界：`tools/verify_all.py:207-246` 的 `spec_gate_check()` 只取 active change 目录内四件套，主 specs / decision-memo / archive 不在集合内；7 个 active change 均 `status: approved` + `fingerprint`，史料一律不改（C7–C9）。
- 真值口径现状（C3 真实锚）：`.dockerignore:1-3` 分别是「只排除，不写任何本机绝对路径（ADR 0001）」/「必须保留 Cargo.toml / Cargo.lock / rust-toolchain.toml / crates/** /」/「tools/setup_protoc.py 与 proto 定义；`**` 覆盖任意层级（含根目录）」，**不含**「复用现有 .dockerignore」；该字样只在 `Dockerfile.export:2` 与 `openspec/specs/docker-export-container/spec.md:24`（`:27`/`:28` 从属）。故失效口径判据只收窄到精确串「构建上下文复用现有」或明确指向 `.dockerignore` 的失效单一真值措辞（正则 `复用现有 .?\\.dockerignore`），`path` 限定到 `tools/docker/Dockerfile.export` 与两份 ignore、B2 限定到两个 Docker 主 spec；`Dockerfile:17` 的 protoc 31.1 单一真值与 `openspec/specs/ci-protoc-provisioning/spec.md:23` 的 Scenario **显式豁免**（protoc 版本语义、非本次 `.dockerignore` 真值口径），不以宽判据 `单一真值` 要求 `tools/docker/` 或 `openspec/specs/` 零命中（C3）。
- 消费者面：6 个脚本 `ROOT` 推导、`.github/workflows/ci.yml` 六条 `run:`、`.codebuddy/settings.json:19,20,52`（AI 被 `permissions.deny` 禁止编辑）、`Dockerfile:19`、`tools/dazhang.py` 编排、14 个主 spec 文件、文档与 agent 定义（C4–C6、C10–C13）。
- 本机 `docker: command not found`（命令输出）：真容器验收只能列「待人工」，不得据本设计声称 BuildKit ignore 已在本机验证（C2）。

## Goals / Non-Goals

**Goals:**

- 把 Docker 交付层（`tools/docker/` 四文件）与脚本门禁层（`tools/scripts/`）分开，根目录整洁；构建上下文仍为仓库根。
- 双 ignore 原 72 行清单逐字一致、只在头部**新增**双真值口径注释；`tools/docker/Dockerfile.export:2` 的失效单一真值注释改为双真值口径；零资产边界不因文件位置变化而弱化。
- 全仓命令字面同步到新路径，且脚本自洽（ROOT 推导 / 平台后缀门禁 / 同目录 import / CI 双平台入口）。
- 明确「史料不改」的可改面与不可改面，避免 approved 四件套指纹失配触发 `CODEBUDDY.md §8` 规格解锁。

**Non-Goals:**

- 不改脚本业务逻辑、不改 `crates/**`、不 bump 三版本号、不改 ADR 正文、不实现任何玩法规则编号 `R-x.y`。
- 不把构建上下文收进 `tools/docker/`、不引入 registry 发布 / 新依赖 / 新参考项目、不新增平台专属脚本后缀。
- 不追溯改写 7 个 approved 四件套 / archive / `WC3-MELEE-RULES.md §15`；不在本轮 apply、不本地 commit、不 archive（本轮只成文与 validate）。

## Decisions

### D1 Docker 交付文件下沉 + 双 Dockerfile-specific ignore 真值

`tools/docker/` 放 `Dockerfile` / `Dockerfile.export` / `Dockerfile.dockerignore` / `Dockerfile.export.dockerignore` 四文件；根 `.dockerignore` 删除，两份 ignore 由原 72 行清单**逐字复制**、内容一致，**只在头部新增**双真值口径注释（清单任何一行不改）；`Dockerfile.export:2`（B0 后 `tools/docker/Dockerfile.export:2`）的失效注释「构建上下文复用现有 .dockerignore」改为双真值口径。`.dockerignore:1-3` 的原文是「只排除，不写任何本机绝对路径」「必须保留 Cargo.toml … / tools/setup_protoc.py 与 proto 定义」「`**` 覆盖任意层级（含根目录）」，本就不是失效口径、不作改写对象（C3 真实锚）。排除规则路径语义保持相对上下文根；`COPY . .` 仍能取 `Cargo.toml` / `Cargo.lock` / `crates/**`（C1 / C3 / C15）。

- **口径判据与豁免**：验证收窄到精确串「构建上下文复用现有」或明确指向 `.dockerignore` 的失效单一真值措辞（正则 `复用现有 .?\\.dockerignore`），`path` 限定到 `tools/docker/Dockerfile.export` 与两份 ignore（B2 限定到两个 Docker 主 spec）；`tools/docker/Dockerfile:17`「复用 tools/setup_protoc.py 的 31.1 单一真值」随 B0 搬入而与 `.dockerignore` 无关、`openspec/specs/ci-protoc-provisioning/spec.md:23`「Scenario: 31.1 单一真值口径不被升级」是 B2 白名单外的主 spec 身份键，两者均为 protoc 版本语义、非本次 `.dockerignore` 真值口径，**显式豁免、零改动**，与 spec「双 Dockerfile-specific ignore 真值一致性」Scenario 及 tasks 2.5 / 3.2 验证命令一致。

- **Alternatives considered**: ① `.dockerignore` 留根作为单一真值——**被用户否决**，理由「根目录整洁」（`decision-memo.md` 拍板决策 P1 / 被否方向台账第 1 项）；② 只把 Dockerfile 搬走、保留根 `.dockerignore` 并在 Dockerfile 里用 `COPY` 引用——排除规则路径语义相对上下文根，且根仍留交付文件，否决；③ 在 `tools/docker/` 放一份符号链接指向根 `.dockerignore`——Windows / Linux 平台差异与 `CODEBUDDY.md §2` 跨平台基线不允许，否决；④ 用 `docker build --ignorefile` 之类显式参数——改变命令契约、与 `docker build` 默认 Buildx / BuildKit 口径不符，否决。
- **ADR 0002 / 跨平台确定性影响**：零。不改 `crates/`、不进权威状态 / 哈希 / 快照、不 bump；镜像构建发生在模拟内核之外，不影响 Windows / Debian 12 x86_64 已验证的逐字节比对，也不改变 macOS / ARM64 / 其它 rustc 的待验证项口径。
- **架构原则**：SRP（交付层与脚本层各归其位）、显式失败不静默降级（双真值漂移用一致性验证命令显式检出，不靠约定）、ADR 0001 分层与零资产边界不变；`w3-core` 不反向依赖上层、冻结输入边界不受影响。

### D2 脚本下沉 `tools/scripts/` 且只改路径推导字面

16 个 `.py` 与 `code_budget_baseline.json` 整组同迁；6 个脚本 `ROOT` 由 `.parent.parent` 改 `.parent.parent.parent`，`check_source_conventions.py:115` 的 `tools_dir.iterdir()` 改扫 `tools/scripts/`，`check_encoding.py` 无 ROOT 常量靠 `git ls-files` + CWD=ROOT 只需调用方改路径；`test_*.py` 用 `sys.path.insert(0, __file__.parent)` 同目录 import 整组同迁不断（C10 / C13）。

- **Alternatives considered**: ① 脚本留在 `tools/` 根只搬 Docker 文件——根目录整洁目标只完成一半，否决（`decision-memo.md` P2）；② 只搬门禁脚本、留下 `test_*.py` 与 smoke 脚本——打断同目录 import 与 `tools/dazhang.py` 编排，否决；③ 用软链 / 转发壳脚本保持旧路径——引入平台专属脚本后缀风险与 `CODEBUDDY.md §2` 跨平台基线冲突，否决；④ 在 `PATH` / 环境变量里做路径映射——依赖本机全局状态、CI 双平台不可复现，否决。
- **ADR 0002 / 跨平台确定性影响**：零。门禁脚本是构建期只读校验，不在模拟内核依赖链上；路径推导改动仅影响脚本定位仓库根，不改变任何权威状态 / 帧序 / 命令排序 / 哈希编码；CI 双平台跑同一 Python 入口的既有验收方法论不变。
- **架构原则**：DIP / ISP（调用方只依赖稳定入口 `python tools/scripts/verify_all.py`，不依赖脚本落点细节）、CARP（脚本与其基线 JSON 同组）、跨平台脚本基线（`tools/*.py` → `tools/scripts/*.py`，不写 `.ps1` / `.sh` / `.bat` / `.cmd`）。

### D3 构建上下文保持仓库根，命令加 `-f`

两条命令定案为 `docker build -f tools/docker/Dockerfile -t w3-relay .` 与 `docker build -f tools/docker/Dockerfile.export -t w3-export .`，末尾 `.` 保持上下文为仓库根；`-f` 路径相对仓库根（C1 / C15）。

- **Alternatives considered**: ① 把上下文收进 `tools/docker/`（`docker build -f Dockerfile tools/docker/`）——`COPY . .` 取不到 `Cargo.toml` / `Cargo.lock` / `crates/**`，否决（`decision-memo.md` 拍板决策 P4 / 被否方向台账第 3 项）；② 用 `COPY --from` / 多上下文或 `COPY ../..` 跨上下文取源码——BuildKit 不允许上下文外 COPY、且改变 ADR 0001 零资产边界口径，否决；③ 保持无 `-f` 的 `docker build` 靠默认 Dockerfile——根 Dockerfile 已搬走，不再可发现，否决。
- **ADR 0002 / 跨平台确定性影响**：零。构建上下文与 `-f` 只影响镜像构建输入集合，不进入状态哈希 / 快照；`Cargo.lock` / `crates/**` 仍完整入上下文，已验证的跨平台构建契约不变。
- **架构原则**：显式失败不静默降级（显式 `-f` 而非隐式默认发现）、SRP（镜像定义与上下文取用分离）、ADR 0001 零资产边界仍由排除清单承担。

### D4 全仓命令字面同步 + 史料不改

B1 同步 CI 六条 `run:` / `Dockerfile:19` / `tools/dazhang.py` 编排；B2 同步 14 个主 spec 文件（41 行 `python tools/x.py`、11 行 Dockerfile·`.dockerignore` 字面、9 处 `docker build`）；B3 同步 README / CONTRIBUTING / `CODEBUDDY.md §7` 命令速查表 / agent 定义里的路径字面。真值口径字面同步的判据**只**落在两个 Docker 主 spec（`docker-linux-server-support/spec.md` / `docker-export-container/spec.md`）与 `tools/docker/Dockerfile.export` + 两份 ignore，用收窄判据 `构建上下文复用现有|复用现有 .?\\.dockerignore`；`openspec/specs/ci-protoc-provisioning/spec.md:23` 的 protoc 31.1 Scenario 在白名单外、显式豁免，宽判据不用于 `openspec/specs/` 或 `tools/docker/` 全域零命中，避免为凑绿误改主 spec 身份键而破坏 `openspec validate --all`（C3）。7 个 approved 四件套、`openspec/changes/archive/**`、`WC3-MELEE-RULES.md §15` 一律作为史料零改动（C4–C9）。

- **Alternatives considered**: ① 顺手批量替换史料旧路径——触发 7 次指纹失配与 `CODEBUDDY.md §8` 重走规格门，且 `UPSTREAM.md:43` 已立归档快照不回填先例，否决（`decision-memo.md` 拍板决策 P5 / 被否方向台账第 2 项）；② 只改代码 / CI 不改主 specs 与文档——留下 41 行失效命令字面，统一门禁与验收口径分裂，否决；③ 把主 specs 也列入「史料不改」——主 specs 不在指纹集合内、是 source of truth，不改即无法交付新布局，否决。
- **ADR 0002 / 跨平台确定性影响**：零。文档 / 规格字面是构建期摘要，不构成权威状态、不进状态哈希与由 `SNAPSHOT_VERSION` 定义的快照（`verification-cli/spec.md:12` 口径）；主 specs 改动不触发规格解锁（C7）。
- **架构原则**：ADR 记「为什么决定」、spec 记「系统该做什么」（`CODEBUDDY.md §8`）——本 change 不改 ADR 正文、只同步 spec 的命令字面；唯一状态所有者 / 分层依赖不变。

### D5 走完整 OpenSpec 流程且规格门保持 pending

成文期同步产出 `decision-memo.md`，按模板站稳承重约束 / 拍板决策 / 待确认项，不写「## 省略说明」；`## 规格门` 保持 `status: pending`，由 `critic` 规格门报告 + 用户拍板后回填指纹与批准记录（C8 / C16；`decision-memo.md` P3）。

- **Alternatives considered**: ① 以「纯目录整理」走 `## 省略说明` / `skip_specs: true` / 规格门 `waived`——与用户第 3 项拍板「走完整 OpenSpec 流程」冲突，否决（`decision-memo.md` 被否方向台账第 4 项 / 拍板决策 P3）；② AI 自行回填 `status: approved` + 指纹——不拿沉默当授权、不 self-approve，否决。
- **ADR 0002 / 跨平台确定性影响**：零。决策纪要与规格门记录是纯文档，不进状态哈希 / 快照；`spec_gate_check()` 对 `pending` 的 fail-closed 信号属预期、如实登记不绕过。
- **架构原则**：`CODEBUDDY.md §8` 四件套一致性（proposal / specs / design / tasks 同轮成文）、显式失败不静默降级、只读 critic 复核。

### D6 `.codebuddy/settings.json` 三行由用户手动改

`:19` / `:20` 的 allow 与 `:52` 的 PreToolUse hook 由用户随后手动改（AI 被 `permissions.deny` 禁止编辑，`CODEBUDDY.md §4` / §10）；B0 把这一失效窗口显式列为「待人工」，由代码门 `critic` 复核（C11 / C12）。

- **Alternatives considered**: ① AI 代改权限配置——被 `permissions.deny` 硬禁止，否决；② 不改 settings.json、靠 `Bash(python tools/...)` 通配放行——与既有 allow 精确条目口径不符且 hook 命令失效，否决；③ 把 hook 改挂到新路径的转发脚本——引入额外脚本与平台差异，否决。
- **ADR 0002 / 跨平台确定性影响**：零。权限配置不进入任何构建 / 模拟输入；失效窗口只影响本地门禁编排，不影响 CI 双平台入口。
- **架构原则**：AI 与人工责任边界（`CODEBUDDY.md §10`）、显式失败不静默降级（窗口如实登记而非假装无影响）。

## 参考项目对照

> 按 `openspec/config.yaml rules.design` 与 `CODEBUDDY.md §9`：凡命中 `docs/references/UPSTREAM.md:104-114` 矩阵 T1–T7 的 change MUST 有本小节，逐条列「项目 / 路径 / 借鉴 / 不借鉴（含许可证理由）/ 可核验锚」。本 change 经核对 **T1–T7 均不命中**（纯工程目录布局 / CI 编排 / 命令字面同步，不涉玩法语义、资产管线语义、确定性内核与跨平台验收方法论**实现**），沿用 `p16-reverse-engineering-workflow/design.md`「## 参考项目对照」与 `p12-ability-doc-reconciliation/design.md` 同小节先例，故本轮**不委派** `reference-researcher`、无对照报告、无参考项目新增借鉴、**无参考缺口**；该判定待 `critic` 清单第 12 项复核。表格「借鉴」列一律为「无」并给不命中理由。

| 矩阵 | 项目 / 路径（相对 `UPSTREAM.md:9-15` 各自项目根） | 借鉴 | 不借鉴（含许可证理由）/ 命中判定 / 可核验锚 |
|---|---|---|---|
| T1 确定性内核 / lockstep / 状态哈希 / 命令排序 / 快照（`UPSTREAM.md:106`） | `vera20k`（GPLv3 + Section 7 附加条款）`src/net/`、`services/relay-protocol/`、`docs/` | 无 | **不命中**：不改内核实现、不 bump、零新增权威状态，ADR 0002 契约零改动。GPLv3 + Section 7 **只有真的复制代码时**才进入，本轮只读不复制（`UPSTREAM.md:50,106` / `0001-license.md:14,30,66-73`）。锚：`decision-memo.md` C14 / C16、`crates/**` 零改动 |
| T2 移动 / 寻路 / 编队 / 帧阶段（`UPSTREAM.md:107`） | `rts_kernel_cs`（MIT）`docs/FRAMEWORK.md`、`MOVEMENT.md`、`NAVIGATION.md`、`src/`、`tests/` | 无 | **不命中**：不触移动 / 寻路 / 帧阶段语义；其 `double` 数值路线与「不承诺跨平台确定性」**不采用**（ADR 0002 / `UPSTREAM.md:52`），C# 实现不复制。锚：`decision-memo.md` C14 / C16 |
| T3 WC3 数据格式 / SLK / 地图解析 / 资产管线（`UPSTREAM.md:108`） | `godot_warcraft3`（MIT）`docs/data/PIPELINE.md`、`WC3_ASSET_PATHS.md`、`CONTENT_PACKS.md`、`docs/architecture/ASSET_LANES.md`、`MAP_DATA.md`、`tools/mpq-extract\|slk-export\|map-parse\|asset-convert/` | 无 | **不命中**：不改导出管线 / schema / 资产解析；仅**沿用**本项目既有排除清单（`tools/` 本地文件、非参考项目结论），零资产边界不变。资产与派生 JSON / PNG / GLB 一律不入库（ADR 0001 / `UPSTREAM.md:63-92`）、Godot / GDScript 实现不复制。锚：`.dockerignore:1`、`decision-memo.md` C14 / C15 |
| T4 玩法语义 / JASS / 技能 / FDF UI / 经典规则（`UPSTREAM.md:109`） | `WarsmashModEngine`（AGPLv3）`jassparser/`、`fdfparser/`、`core/assets/abilityBehaviors/*.json`、`resources/Scripts/` | 无 | **不命中**：非玩法 change，不实现任何技能 / 玩法语义、不承接任何玩法规则编号作需求依据。**AGPLv3 只借语义、禁复制代码**，本轮连语义也不借、不引 Java / LibGDX 依赖；与 GPLv3 组合有条件，未经 ADR 0001 复核不得引入其代码（`CODEBUDDY.md §9` / `openspec/config.yaml rules.design` / `UPSTREAM.md:53`）。锚：`decision-memo.md` C16、`design.md` Non-Goals |
| T5 场景装配 / 相机 / HUD / Melee 初始化 / 3D 呈现（`UPSTREAM.md:110`） | `godot_warcraft3`（MIT）`packages/`、`apps/game/`、`docs/design/game/`、`docs/roadmap/` | 无 | **不命中**：不触场景装配 / 呈现 / HUD 实现；`UPSTREAM.md:114` 明令 T5 MUST NOT 以 `ConcordRTS` 为参考；`FACTION_UNIT_ROSTERS.md` 原创三族名 / 数值本就不借鉴。锚：`design.md` D4 明确不改 `crates/**` |
| T6 网络传输 / UDP 可靠层 / relay 广播重传（`UPSTREAM.md:111`） | `vera20k`（GPLv3 + Section 7）`src/net/`、`services/relay-protocol/` | 无 | **不命中**：不改 W3N1 帧头 / relay / proto schema（ADR 0005），镜像 `ENTRYPOINT ["w3-relay"]` 与端口映射语义不变，只改 Dockerfile 落点与命令字面。锚：`Dockerfile:29-34`、`decision-memo.md` C15 |
| T7 通用 RTS 引擎架构 / 确定性内核与表现层分离 / 平台适配与跨平台逐字节验收方法论（`UPSTREAM.md:112`） | `ConcordRTS`（GPL-3.0-only）`src/core/determinism/RuntimeAuthorityHashPrimitives.h`、`src/network/lockstep/`、`src/network/snapshots/`、`src/runtime/contracts/`、`API.md`、`README.md` | 无 | **不命中（仅红线层）**：本 change 只同步 CI `run:` 字面、双平台矩阵跑同一 Python 门禁入口的既有工程实践不变，不实现 / 不改动平台适配层与逐字节验收方法论；其 RA2 / YR 专属格式（SHP / VXL / TMP / MIX / INI）、规则 / 数值不作 WC3 事实来源，`README.md` 自述「逐字节一致」**不作本项目已验证事实**（`UPSTREAM.md:35,112,114`）；GPL-3.0-only 与本项目 GPLv3 同族、只读不复制不引依赖。锚：`.github/workflows/ci.yml` 双平台矩阵、`CODEBUDDY.md §4` |

**红线边界（逐条声明）：**

- 五个只读参考项目仍是 `vera20k`（GPLv3 + Section 7）、`godot_warcraft3`（MIT）、`rts_kernel_cs`（MIT）、`WarsmashModEngine`（AGPLv3，仅借鉴语义、禁复制代码）、`ConcordRTS`（GPL-3.0-only，RA2/YR 规则不作 WC3 事实来源）——全部只读、不复制代码、不引入依赖（`CODEBUDDY.md §1` / §9、`UPSTREAM.md:9-15,96,100`）；本 change 不登记第六个参考项目。
- `WarsmashModEngine` AGPLv3 与 `vera20k` Section 7 的许可证边界按上表逐行执行；`ConcordRTS` 的 README 自述验收不作已验证事实；`rts_kernel_cs` 的 `double` 路线不采用。
- 承重约束证据锚**全部来自本仓库 artifacts、用户查明的 Docker 官方文档结论（仓库外证据 / 人工确认项）与本机命令输出**，见「## Context」与 `decision-memo.md`「承重约束」表；**无一条来自参考项目**，故无「矩阵条目 / 参考项目内路径」类锚需要双标（C1 / C16）。
- **参考缺口：无**（本 change 不命中矩阵，按 `UPSTREAM.md:118` 的条件式要求无需 `reference-researcher` 报告，故本轮未委派；判定待 `critic` 清单第 12 项复核）。若规格门改判命中任一 T1–T7，MUST 补对照报告并回到用户拍板，不臆造。本机 `docker: command not found` 与 `DOCKER_BUILDKIT=0` 的 legacy builder 不确定性属**工具 / Builder 能力边界**，登记在 `decision-memo.md`「待确认项」与下方 Risks，**不是**参考项目对照缺口，不混为一谈。

## Risks / Trade-offs

- **[Risk] legacy builder**：`DOCKER_BUILDKIT=0` 下 Dockerfile-specific ignore 不生效，等于零排除（上下文可能把 `target/` / `.git/` / 本机数据送进 builder，触及 ADR 0001 零资产边界）→ Mitigation：显式以默认 Buildx / BuildKit 为前提写进文档与 `decision-memo.md`「待确认项」；是否把「禁止 `DOCKER_BUILDKIT=0`」升格为硬约束交用户拍板，不臆造；真容器验收待人工（C1 / C2）。
- **[Risk] 双真值漂移**：两份 ignore 后续只改一份会造成两镜像排除行为不一致 → Mitigation：B1 用「原 72 行清单逐字复制（只在头部**新增**双真值口径注释、清单不改）+ 两文件之间 `diff` 为空 + 与原 72 行清单比对」的可执行验证，把一致性检查写进 spec Scenario 与 tasks 验证命令；`design.md` D1 不靠口头约定。
- **[Risk] 宽泛验证判据误伤无关语义**：若用 `复用现有 \\.dockerignore|单一真值` 并要求 `path="tools/docker/"` / `path="openspec/specs/"` 零命中，会误中随 B0 搬入的 `Dockerfile:17`「复用 tools/setup_protoc.py 的 31.1 单一真值」与 B2 白名单外 `openspec/specs/ci-protoc-provisioning/spec.md:23` 的「31.1 单一真值口径不被升级」Scenario；两者均属 protoc 版本语义、非本次 `.dockerignore` 真值口径，不该改，若改则破坏主 spec 身份键与 `openspec validate --all`，不改则 Scenario 必然失败 → Mitigation：判据收窄到精确串「构建上下文复用现有」或明确指向 `.dockerignore` 的失效单一真值措辞（正则 `复用现有 .?\\.dockerignore`），`path` 限定到 `tools/docker/Dockerfile.export` 与两份 ignore、B2 限定到两个 Docker 主 spec，并在 proposal / spec Scenario / D1 / D4 / tasks 2.5 / 3.2 / `decision-memo.md` C3 **显式豁免**两处 protoc 语义；四件套与纪要同轮同步回查（C3 / `CODEBUDDY.md §8`）。
- **[Risk] settings.json hook 失效窗口**：用户手动改 `:19,20,52` 之前，`python tools/guard_git_remote.py` 的旧路径 hook 失效、两条 allow 拦不到新路径 → Mitigation：B0 把该窗口标「待人工 / 不标通过」，`critic` 代码门复核三行已改且 `python tools/scripts/guard_git_remote.py` 可调用；AI 不改权限配置（D6）。
- **[Risk] Windows `write_text()` LF→CRLF 破坏四件套指纹**：批量改文本时 `Path.write_text()` / 默认 `open(..., "w")` 会把 LF 变 CRLF，令 `spec_artifact_fingerprint()` 漂移、触发 `CODEBUDDY.md §8` 规格解锁 → Mitigation：脚本化改写一律字节级 `Path.write_bytes(...)` 或 `open(..., "w", newline="\n", encoding="utf-8")`，改完 `python tools/scripts/check_encoding.py` 与 `python tools/scripts/verify_all.py --fingerprint <change>` 复核指纹未失配；不追溯改写 approved 四件套（C8 / C9）。
- **[Risk] ROOT 推导或平台后缀门禁空转**：6 个脚本只搬不改 `.parent.parent.parent`，或 `check_source_conventions.py` 仍扫 `tools/` 根 → 门禁看似全绿实则失效 → Mitigation：spec「统一门禁入口与脚本自洽」要求构造 `.ps1` / `.sh` 探针验红、删除后验绿，并把 `test_*.py` 同目录 import 纳入 B1 验证（C10 / C13）。
- **[Risk] 史料误改触发规格解锁**：批量替换旧路径时误伤 7 个 approved 四件套 / archive / `WC3-MELEE-RULES.md §15` → Mitigation：B1–B3 用精确路径白名单、`git diff --` 对史料目录为空作为完成判据；主 specs 不在指纹集合内、改它们不解锁（C7–C9 / D4）。
- **[Risk] 命令字面残留**：README / CONTRIBUTING / `CODEBUDDY.md §7` / agent 定义 / 主 specs 里的 `python tools/x.py` 与 `docker build` 未同步 → Mitigation：B2 / B3 用全仓 Grep 残留为零、`openspec validate --all` 与 `python tools/scripts/verify_all.py` 通过作完成判据；史料区域的残留按「史料不改」显式豁免、不冒充全仓清零。
- **[Trade-off] 双真值 vs 单一真值**：用户为根目录整洁接受两份 ignore 的维护成本，代价是漂移风险与 BuildKit 版本前提；如实登记，不冒充「零代价」（P1 / D1）。
- **[Trade-off] 完整流程 vs 纯搬运**：按用户第 3 项拍板走完整 OpenSpec 流程，代价是规格门 / 代码门 / 人工 push / CI / archive 的串联开销；不拿「纯工程目录整理」当省略理由（P3 / D5）。

## Migration Plan

1. **本轮（成文期，不 apply）**：按 `openspec/decision-memo.template.md` 站稳承重约束与拍板决策后，一次成文四件套 + `decision-memo.md`（`proposal → specs → design → tasks`）；`openspec validate tools-scripts-docker-layout` + `python tools/check_encoding.py`；`git diff -- openspec/specs/ -- tools/ -- .github/ -- .codebuddy/ -- crates/` 为空；`## 规格门` 保持 `status: pending`。
2. **规格门**：`critic` 按清单第 7 / 10 / 12 / 13 项与 `CODEBUDDY.md §8` 四件套一致性出规格门报告 → **用户拍板**（不拿沉默当授权）→ `spec-steward` 回填 `status: approved` + 四件套指纹（`python tools/verify_all.py --fingerprint tools-scripts-docker-layout`，成文期脚本仍在旧路径）+ `approved_by` + `date` → 规格锁定。
3. **apply 阶段按批次串行、一次一个 owner**（`CODEBUDDY.md §8` / §9）：B0 搬运 + 用户手动改 `.codebuddy/settings.json` 三行 → B1 `tooling-owner`（脚本 ROOT / iterdir / CI 六条 / Dockerfile RUN / 两份 ignore 头部**新增**双真值注释且 72 行清单逐字复制 / `Dockerfile.export:2` 失效注释改写 / 构建命令注释）→ B2 `spec-steward`（14 个主 spec 文件命令字面；真值口径判据只限两个 Docker 主 spec，`ci-protoc-provisioning/spec.md:23` 豁免）→ B3 `docs-owner` / leader（README / CONTRIBUTING / `CODEBUDDY.md §7` / agent 定义）。每批次验证命令用**新路径口径**；不同时改多个 owner 的文件。
4. **代码门与门禁**：`critic` 全清单代码门 → `python tools/scripts/check_encoding.py`、`python tools/scripts/check_source_conventions.py`、`python tools/scripts/verify_all.py`、`openspec validate --all`、`cargo fmt --all -- --check`；`spec_gate_check()` 无 `fingerprint mismatch`；史料 `git diff` 为空。真容器验收、`.codebuddy/settings.json` 三行改毕由人工确认、不标通过。
5. **回滚**：纯文件搬运 + 命令字面同步，无跨版本迁移 / 状态 / 快照兼容性问题（ADR 0002 §7 不适用）；回滚 = 把文件搬回原路径并还原命令字面（同样字节级写、复核 LF 与指纹），已回填的规格门记录按 §8 视为解锁、须重走规格门。
6. **收尾（人工 / leader）**：本地 commit → **人工 push** → CI 在 Windows / Linux 双平台跑同一 `python tools/scripts/verify_all.py` 入口 → `/opsx:archive`；AI 不 push / fetch / pull / clone、不 archive。

## Open Questions

- **真容器验收待人工**：本机 `docker: command not found`，两条 `-f` 命令的实构建、BuildKit Dockerfile-specific ignore 生效性、镜像零资产边界与 `docker run` 可执行性，须在有 Docker 的环境由人工验证；本仓库不标通过（C2，`decision-memo.md`「待确认项」）。
- **legacy builder 处置**：`DOCKER_BUILDKIT=0` 是否写成硬约束、或只登记为已知限制 → 待用户拍板，结论可能改变 spec 的 ignore requirement 或 tasks 拆解，故**不烘焙进任务清单**（`decision-memo.md`「待确认项」/ Risks）。
- 上述两项均属「可以安全延后而不改变本轮 specs / 方案 / task 拆解」之外的未决项，已如实登记到 `decision-memo.md`，不在 tasks 里臆造为已定案。
