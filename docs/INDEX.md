# 文档索引（唯一入口）

本文件是 `docs/` 下所有文档的**唯一入口**。分层按「读者 × 稳定性」组织（借鉴 Linux 内核 `Documentation/index.rst:22-132` 的分组 toctree：读文档的人与文档的稳定程度分开编排），每个子目录自带索引文件。开发约定、业务规则与流程以 [`CODEBUDDY.md`](../CODEBUDDY.md) 为单一权威；本索引只做导航与引用，不另立规则。

> 权威等级不是排序，而是**冲突裁决顺序**：下层与上层冲突时以上层为准并修正下层。

## 权威等级

| 等级 | 文件 / 目录 | 定位 | 可否被下层覆盖 |
|---|---|---|---|
| L0 开发约定唯一权威 | [`CODEBUDDY.md`](../CODEBUDDY.md) | 编码、Git 权限、OpenSpec 与 subagent 工作流；`CONTRIBUTING.md` / `openspec/config.yaml` / CI 只引用它 | 否 |
| L0 业务规则唯一权威 | [`docs/references/WC3-MELEE-RULES.md`](references/WC3-MELEE-RULES.md) | WC3 对战业务规则（范围 S1–S6 与规则编号 `R-x.y`），玩法实现的**需求源**；活文档格式见其 §14 | 否 |
| L1 决策理由 | [`docs/decisions/`](decisions/)（ADR 0001–0005） | 记「为什么决定」；spec 必须引用 ADR 编号，不与 ADR 打架 | 否 |
| L1 系统规格 | [`openspec/specs/`](../openspec/specs/) | 记「系统该做什么」，主 specs 为 source of truth；当前 active change 以 `openspec list` 为准 | 否 |
| L2 事实 / 证据层 | [`docs/references/`](references/) | 固定提交、参考矩阵、导出 schema、反编译工作流；每条事实带可核验 `file:line` / `路径:行号` 锚 | 否 |
| L3 推导层 | [`docs/porting/`](porting/00-索引.md) | 移植复刻考古知识库：对上游固定提交的只读推导、对照与取舍（**非权威**） | **不得覆盖 L0–L2**；与权威冲突时回到人拍板，不静默改权威 |
| L3' 推导层（本项目源码分析） | [`docs/analysis/`](analysis/00-索引.md) | 本项目 `crates/` 的架构 / 模块 / 调用链 / 关键算法只读分析（**非权威**）；按 crate 分组 + `staging/` 未归类区 | **不得覆盖 L0–L2**；与 `docs/porting/` 的上游考古互不替代，锚由 `check_analysis_docs.py` 校验可打开 |
| L4 过程 / 辅助 | [`docs/roadmap/`](roadmap/)、[`docs/development/`](development/00-索引.md)、`README.md` / `NOTICE.md` / `CONTRIBUTING.md` | 路线图、阶段状态、规定性操作手册（编译 / 本机配置 / 导出 / 门禁）、命令速查与法律声明；步骤由 `check_development_docs.py` 校验与脚本 / 配置同源 | 否 |

`docs/porting/` 属**推导层**：只记录「上游怎么实现、本项目借鉴什么 / 不借鉴什么」的可回溯推导，不承担规则、契约或许可证决策；不得据其改写 `WC3-MELEE-RULES.md` 的 `R-x.y`、ADR、主 specs 或 `CODEBUDDY.md`。

`docs/analysis/` 属**推导层（本项目源码分析）**：只记录「本项目源码怎样实现」的架构、调用链与算法语义，API 级说明由 `cargo doc` 从中文 rustdoc 生成；不承担规则、契约或许可证决策，也不与 `docs/porting/` 的上游考古结论互相覆盖。

## 分层索引（读者 × 稳定性）

| 读者 | 从哪开始 | 稳定性 |
|---|---|---|
| 全体贡献者 | [`CODEBUDDY.md`](../CODEBUDDY.md) → [`CONTRIBUTING.md`](../CONTRIBUTING.md) → [`README.md`](../README.md) | 约定级（变更先改权威文件并说明影响面） |
| 玩法 / 实现 owner | [`WC3-MELEE-RULES.md`](references/WC3-MELEE-RULES.md) §0 / §14 → [`openspec/specs/`](../openspec/specs/) | 规则级（规则编号不重排） |
| 参考调研 / 考古 | [`UPSTREAM.md`](references/UPSTREAM.md) 矩阵 T1–T7 → [`docs/porting/00-索引.md`](porting/00-索引.md) | 证据级（固定提交锚）/ 推导级（就地更新） |
| 实现 owner / 集成 | [`docs/analysis/00-索引.md`](analysis/00-索引.md) 分组与 owner 映射 → `openspec/specs/` | 推导级（源码锚就地刷新、门禁校验可打开） |
| 合规 / 法律 | [`NOTICE.md`](../NOTICE.md) → [`ADR 0001`](decisions/0001-license.md) | 决策级（ADR 正文不删改，复核记录追加） |
| 运维 / 排障 | [`README.md`](../README.md)「快速开始」→ [`docs/development/00-索引.md`](development/00-索引.md)（编译 / 配置 / 导出 / 门禁，由 `docs-owner` 维护） | 辅助级（步骤随脚本 / 配置就地更新，同源门禁校验） |

每个子目录必有索引文件（`docs/porting/**` 为 `00-索引.md`；`docs/references/` 以 [`UPSTREAM.md`](references/UPSTREAM.md) 与 [`WC3-MELEE-RULES.md`](references/WC3-MELEE-RULES.md) 承担入口职责，类比 Linux 内核每个子系统目录必有 `index.rst`）；写法约定由各目录的写作约定文件承载，流程由 `CODEBUDDY.md §8 / §9` 承载，契约由 `openspec/specs/` 与 ADR 承载（类比内核 `doc-guide/` 管怎么写、`process/` 管怎么开发、`ABI/` 是契约）。

## 改名 / 重定向表

类比 Linux 内核 `Documentation/.renames.txt` + `gen-redirects.py`（改名后旧链接仍可解析）：文档改名 / 迁移 MUST 先在本表登记，保留旧路径的重定向桩（内容为新相对链接与登记日期），并同步更新全仓交叉引用与 `file:line` 锚；历史条目只增不删、编号不重排。

| 旧路径（相对仓库根） | 新路径 | 生效日期 | 重定向处置 |
|---|---|---|---|
| （暂无；首次改名时在此登记） | — | — | — |

## 相对链接与 `file:line` 锚规则

- **相对链接**：文档间一律用相对路径的 Markdown 链接（如 `[UPSTREAM.md](references/UPSTREAM.md)`、`[00-索引.md](porting/00-索引.md)`）；禁止在文档中写本机真实绝对路径作为仓库内固定值（本机路径只出现在 `config.toml.example` 的示例与 `UPSTREAM.md` 的本机记录中）。
- **`file:line` 锚**：写作 `路径:行号` 或 `路径:起止行`（如 `references/UPSTREAM.md:14`）；跨目录引用写相对仓库根的完整相对路径，便于全仓检索核对。
- **实测**：行号 MUST 由 `grep -n` / Read 实测取得，不凭记忆、不采信转述；引用活文档时附小节标题或规则编号（如 `WC3-MELEE-RULES.md §14`），避免行号漂移后语义失效。
- **上游锚**：参考项目内的锚写 `token/相对路径:行号` 并标明固定提交（见 [`UPSTREAM.md`](references/UPSTREAM.md) 开头表格，如 `UPSTREAM.md:14`），形式为 `W3AndroidEngine/core/...:95-104`（`warsmash` token 沿用于 `docs/porting/warsmash/**`，见 [`porting/00-索引.md`](porting/00-索引.md) 的 token→目录映射）；不写上游在本机的绝对路径。
- **本项目源码锚**：`docs/analysis/**` 内的锚写 `crates/<path>:行号` 或 `路径:起止行`，行号 MUST 由实测取得并由 `tools/scripts/check_analysis_docs.py` 校验真实可打开；不把上游项目名或本机绝对路径写进锚。
- **状态标记**：`[已核]` / `[待核]` / `[取舍]` / `【待确认】` 的含义见 [`docs/porting/00-索引.md`](porting/00-索引.md) 与 [`docs/analysis/00-索引.md`](analysis/00-索引.md)；`【待确认】` 不得写成确定结论。

## 交叉引用规则

- **自下而上**：推导层 / 证据层可引用权威层；权威层不引用推导层作为依据。文档与代码同步是硬条款（借鉴 Linux 内核 `process/4.Coding.rst:338-342`），实现变更后 MUST 回查本文分层索引、`UPSTREAM.md` 矩阵与受影响锚；文档贴代码防漂移（`doc-guide/kernel-doc.rst:9-10,47-49`）。
- **职责分离**：`UPSTREAM.md` 管「上游参考项目」，`WC3-MELEE-RULES.md` 管「WC3 业务规则」，`docs/porting/` 管「上游考古推导过程」，`docs/analysis/` 管「本项目源码怎么实现」，`docs/development/` 管「规定性操作手册（编译 / 配置 / 导出 / 门禁）」，`docs/references/EXPORT-YAML-SCHEMA.md` 管「导出产物目录与 schema」，`openspec/specs/` 管「系统该做什么」的规格化表达，ADR 管「为什么决定」；互不替代。
- **owner 绑定**：文档归属由 `CODEBUDDY.md §9` 的 subagent 表与 `.codebuddy/agents/` 定义绑定（类比内核 `MAINTAINERS:7793-7805` 用 `F:` / `X:` 把文档绑到维护者）；新增文档或目录 MUST 同时更新本文分层索引、对应目录索引与 owner 定义，不允许只在某次会话里口头引用。
- **不引入全局编号**：除 `docs/porting/**` 按知识库写作约定使用 `NN-主题-子主题.md` 与 `00-索引.md` 文件名序号外，其余文档不引入 `00-` 之类的编号前缀（Linux 内核唯一编号是 `process/1.Intro`～`8.Conclusion`）；`docs/porting/**` 的编号只增、不重排、不回收。

## 逐文件登记

本表逐文件列出 `docs/` 下全部文档（不含本索引），是 `check_porting_docs.py` 的 INDEX 判据与人工导航的共同依据；新增文档 MUST 同步登记本表、对应目录索引与 owner 定义。

| 分层 | 文档 |
|---|---|
| L1 决策理由 | [0001-license.md](decisions/0001-license.md) · [0002-determinism.md](decisions/0002-determinism.md) · [0003-scope.md](decisions/0003-scope.md) · [0004-frozen-coordinates.md](decisions/0004-frozen-coordinates.md) · [0005-protobuf-payload.md](decisions/0005-protobuf-payload.md) |
| L2 事实 / 证据层 | [UPSTREAM.md](references/UPSTREAM.md) · [WC3-MELEE-RULES.md](references/WC3-MELEE-RULES.md) · [EXPORT-YAML-SCHEMA.md](references/EXPORT-YAML-SCHEMA.md) · [REVERSE-ENGINEERING-WORKFLOW.md](references/REVERSE-ENGINEERING-WORKFLOW.md) |
| L3 推导层（知识库入口） | [00-索引.md](porting/00-索引.md) |
| L3 推导层（warsmash） | [warsmash/00-索引.md](porting/warsmash/00-索引.md) · [01-相机与场景组织.md](porting/warsmash/details/01-相机与场景组织.md) · [02-常驻实例与节点层.md](porting/warsmash/details/02-常驻实例与节点层.md) · [03-玩法层组织与算法.md](porting/warsmash/details/03-玩法层组织与算法.md) · [04-联机与帧同步组织.md](porting/warsmash/details/04-联机与帧同步组织.md) · [05-经典相机真值链与朝向链.md](porting/warsmash/details/05-经典相机真值链与朝向链.md) · [06-开局焦点与相对平移口径.md](porting/warsmash/details/06-开局焦点与相对平移口径.md) · [07-开局镜头链与单位朝向.md](porting/warsmash/details/07-开局镜头链与单位朝向.md) · [08-开局布阵与拾取添加混合语义.md](porting/warsmash/details/08-开局布阵与拾取添加混合语义.md) · [09-FDF声明式文法与UI装载链.md](porting/warsmash/details/09-FDF声明式文法与UI装载链.md) |
| L3 推导层（vera20k） | [vera20k/00-索引.md](porting/vera20k/00-索引.md) · [01-观战只读席与会话元数据已解析值.md](porting/vera20k/details/01-观战只读席与会话元数据已解析值.md) |
| L3 推导层（openwar3） | [openwar3/00-索引.md](porting/openwar3/00-索引.md) · [01-技能语义注册表与分派.md](porting/openwar3/details/01-技能语义注册表与分派.md) · [02-三档电脑玩家难度与决策链.md](porting/openwar3/details/02-三档电脑玩家难度与决策链.md) · [03-开局席位难度与随机种族派生.md](porting/openwar3/details/03-开局席位难度与随机种族派生.md) · [04-建筑放置与施工状态.md](porting/openwar3/details/04-建筑放置与施工状态.md) · [05-采木往返与工人负载.md](porting/openwar3/details/05-采木往返与工人负载.md) · [06-四族建造表与预算消费.md](porting/openwar3/details/06-四族建造表与预算消费.md) · [07-工人采集切片与维修调度.md](porting/openwar3/details/07-工人采集切片与维修调度.md) · [08-英雄训练与祭坛复活.md](porting/openwar3/details/08-英雄训练与祭坛复活.md) · [09-攻防升级与主基地tier链.md](porting/openwar3/details/09-攻防升级与主基地tier链.md) · [10-captain状态机与六级目标阶梯.md](porting/openwar3/details/10-captain状态机与六级目标阶梯.md) · [11-三档难度分层与只读知识门.md](porting/openwar3/details/11-三档难度分层与只读知识门.md) · [12-EI实跑行为链与真值注入链.md](porting/openwar3/details/12-EI实跑行为链与真值注入链.md) |
| L3 推导层（对照 / 阶段 / 报告） | [comparison/00-索引.md](porting/comparison/00-索引.md) · [phases/00-索引.md](porting/phases/00-索引.md) · [reports/00-索引.md](porting/reports/00-索引.md) · [01-联机实现对照.md](porting/comparison/01-联机实现对照.md) · [02-经典相机与朝向对照.md](porting/comparison/02-经典相机与朝向对照.md) · [03-开局焦点与相机平移口径对照.md](porting/comparison/03-开局焦点与相机平移口径对照.md) · [04-开局镜头与朝向结构对照.md](porting/comparison/04-开局镜头与朝向结构对照.md) · [05-经典开局装配与拾取对照.md](porting/comparison/05-经典开局装配与拾取对照.md) · [06-技能系统本项目与openwar3对照.md](porting/comparison/06-技能系统本项目与openwar3对照.md) · [07-三档电脑玩家AI本项目与openwar3对照.md](porting/comparison/07-三档电脑玩家AI本项目与openwar3对照.md) · [08-裁判观战双AI开局本项目落地对照.md](porting/comparison/08-裁判观战双AI开局本项目落地对照.md) |
| L3' 推导层（本项目源码分析） | [analysis/00-索引.md](analysis/00-索引.md) · [analysis/core/00-索引.md](analysis/core/00-索引.md) · [analysis/core/01-确定性内核与帧编排.md](analysis/core/01-确定性内核与帧编排.md) · [analysis/core/02-技能链与语义注册表.md](analysis/core/02-技能链与语义注册表.md) · [analysis/core/03-命令面与订单状态机.md](analysis/core/03-命令面与订单状态机.md) · [analysis/core/04-世界状态与只读视图.md](analysis/core/04-世界状态与只读视图.md) · [analysis/core/05-战斗结算与波次.md](analysis/core/05-战斗结算与波次.md) · [analysis/core/06-技能分域与光环.md](analysis/core/06-技能分域与光环.md) · [analysis/core/07-物品商店与族机制.md](analysis/core/07-物品商店与族机制.md) · [analysis/core/08-寻路导航与静态摆放.md](analysis/core/08-寻路导航与静态摆放.md) · [analysis/core/09-战争迷雾与野怪.md](analysis/core/09-战争迷雾与野怪.md) · [analysis/core/10-JASS-VM-与-AI-施法.md](analysis/core/10-JASS-VM-与-AI-施法.md) · [analysis/core/11-技能条件逻辑与深层判据.md](analysis/core/11-技能条件逻辑与深层判据.md) · [analysis/core/12-状态哈希与快照结构.md](analysis/core/12-状态哈希与快照结构.md) · [analysis/core/13-攻击死亡与战斗常量.md](analysis/core/13-攻击死亡与战斗常量.md) · [analysis/core/14-技能运行时与光环深层语义.md](analysis/core/14-技能运行时与光环深层语义.md) · [analysis/core/15-对局主体与事件视图.md](analysis/core/15-对局主体与事件视图.md) · [analysis/core/16-AI难度语义与冻结定义注入.md](analysis/core/16-AI难度语义与冻结定义注入.md) · [analysis/core/17-AI难度日程与-run_ai-接缝.md](analysis/core/17-AI难度日程与-run_ai-接缝.md) · [analysis/core/18-AI形状表与决策编排.md](analysis/core/18-AI形状表与决策编排.md) · [analysis/core/19-三档AI确定性契约与模块外置.md](analysis/core/19-三档AI确定性契约与模块外置.md) · [analysis/core/20-多目标AI权威态与稳定席位序编排.md](analysis/core/20-多目标AI权威态与稳定席位序编排.md) · [analysis/content/00-索引.md](analysis/content/00-索引.md) · [analysis/content/01-冻结定义与导出表解析.md](analysis/content/01-冻结定义与导出表解析.md) · [analysis/content/02-元数据合并与目标允许词表.md](analysis/content/02-元数据合并与目标允许词表.md) · [analysis/content/03-自研离线导出器.md](analysis/content/03-自研离线导出器.md) · [analysis/content/04-glTF-与模型资产读取器.md](analysis/content/04-glTF-与模型资产读取器.md) · [analysis/content/05-导出器命令行入口.md](analysis/content/05-导出器命令行入口.md) · [analysis/net/00-索引.md](analysis/net/00-索引.md) · [analysis/net/01-W3N1-帧头与-protobuf-payload.md](analysis/net/01-W3N1-帧头与-protobuf-payload.md) · [analysis/net/02-会话与-relay-广播.md](analysis/net/02-会话与-relay-广播.md) · [analysis/net/03-裁判观战席位与双AI开局批.md](analysis/net/03-裁判观战席位与双AI开局批.md) · [analysis/client/00-索引.md](analysis/client/00-索引.md) · [analysis/client/01-30Hz-累加器与输入命令翻译.md](analysis/client/01-30Hz-累加器与输入命令翻译.md) · [analysis/client/02-HUD-与-FDF-布局.md](analysis/client/02-HUD-与-FDF-布局.md) · [analysis/client/03-相机场景与只读渲染.md](analysis/client/03-相机场景与只读渲染.md) · [analysis/client/04-开局装配与-LAN-启动.md](analysis/client/04-开局装配与-LAN-启动.md) · [analysis/client/05-HUD-皮肤与本机资源管理.md](analysis/client/05-HUD-皮肤与本机资源管理.md) · [analysis/client/06-模型装配与运行时模型.md](analysis/client/06-模型装配与运行时模型.md) · [analysis/client/07-i18n-网络驱动与-HUD-皮肤.md](analysis/client/07-i18n-网络驱动与-HUD-皮肤.md) · [analysis/client/08-随机种族与裁判只读启动.md](analysis/client/08-随机种族与裁判只读启动.md) · [analysis/crosscutting/00-索引.md](analysis/crosscutting/00-索引.md) · [analysis/crosscutting/01-权威状态四处同步与版本号.md](analysis/crosscutting/01-权威状态四处同步与版本号.md) · [analysis/crosscutting/02-源码分层组织结构.md](analysis/crosscutting/02-源码分层组织结构.md) · [analysis/crosscutting/03-注入装配与回放.md](analysis/crosscutting/03-注入装配与回放.md) · [analysis/crosscutting/04-容器化交付与-CI-门禁.md](analysis/crosscutting/04-容器化交付与-CI-门禁.md) · [analysis/crosscutting/05-裁判双AI里程碑跨crate契约.md](analysis/crosscutting/05-裁判双AI里程碑跨crate契约.md) · [analysis/staging/00-索引.md](analysis/staging/00-索引.md) |
| L4 过程 / 辅助（开发操作手册） | [development/00-索引.md](development/00-索引.md) · [development/01-克隆后如何编译.md](development/01-克隆后如何编译.md) · [development/02-本机客户端与配置.md](development/02-本机客户端与配置.md) · [development/03-导出 war3 资源.md](development/03-导出 war3 资源.md) · [development/04-门禁与排障.md](development/04-门禁与排障.md) |
| L4 过程 / 辅助 | [P8-human-orc-melee.md](roadmap/P8-human-orc-melee.md) · [1.0-gameplay-milestones.md](roadmap/1.0-gameplay-milestones.md) |
