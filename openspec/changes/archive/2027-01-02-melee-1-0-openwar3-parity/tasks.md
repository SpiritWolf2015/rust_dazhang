# Tasks

## 1. 规格门与真值拍板（前置）

- [x] 1.1 因截图对照调整四件套，按 `CODEBUDDY.md` §9 解锁规格门并由 `critic` 重审、由人拍板后回填 `status: approved` + 新四件套指纹；验证：`python tools/scripts/verify_all.py` 规格门检查通过
- [x] 1.2 `docs/references/WC3-MELEE-RULES.md` R3.1 与 §15 变更记录已就地同步开局真值；实施收尾时核对附录「规则 → 实现覆盖对照」R3 行；验证：`git diff` 与 `python tools/scripts/verify_all.py::rule_doc_sync_check` 通过

## 2. 开局经济真值化（D1 / R3.1 / R3.2 / R3.4）

- [x] 2.1 在 `w3-content` 与 `w3-app` 增加开局经济与维护费真值注入段，在 `w3-core` 帧零初始化 `PlayerEconomy` 金 / 木 / 人口与维护费档位，并将新增字段同步进 FNV-1a 状态哈希与 `SNAPSHOT_VERSION` 快照（同步 bump 三版本号）；验证：`cargo test -p w3-core --test determinism -- --nocapture` 全绿
- [x] 2.2 编写开局经济回归测试并做反向验证（改坏验红：构造缺陷态证明断言必失败、修复后通过，保留命令输出）；验证：`cargo test -p w3-core --lib` 与 `cargo fmt --all -- --check` 通过

## 3. 右键资源点采集与往返（D2 / R1.4 / R3.3）

- [x] 3.1 在 `w3-client` 右键 `ContextAction` 增加金矿 / 树木实体拾取，分别生成 `Gather` / `HarvestLumber` 订单并绑定真实实体；LAN 装配注入本地席位金矿与树木；保持金矿 / 树木 / 建筑不进入 `Move`（R1.4）；验证：`lan_melee` 单窗口框选农民右键金矿 / 树木可触发采集，`crates/w3-client` 单测通过
- [x] 3.2 在 `w3-core` 完善采集往返权威态（趋近、采集、携载、送回、入账、金矿储金、维护费结算），全部入哈希与快照并同步 bump `SNAPSHOT_VERSION` / `SIM_VERSION` / `PROTOCOL_VERSION`；验证：`cargo test -p w3-core --test determinism -- --nocapture` 全绿
- [x] 3.3 编写采集往返与 R1.4 可移动性回归测试并做反向验证（改坏验红）；验证：`cargo test -p w3-core --lib` 与 `cargo fmt --all -- --check` 通过

## 4. 真值驱动命令卡与空槽 / 背包分离（D3 / R13.1–R13.3）

- [x] 4.1 `CommandCatalog` 改由导出真值 `Trains` / `Builds` / `Buttonpos` / 热键派生，替换 `1xx–4xx` 编译期表；主基地提供农民训练，修正商店卡 `Gather` 误映射；4×3 空槽禁用态与六格英雄背包分离；验证：`crates/w3-client` 命令卡单测与 `lan_melee` 选中主基地 / 农民 / 英雄实测通过
- [x] 4.2 编写命令卡格位冲突顺延、空槽与背包分离、R1.4 过滤回归测试并做反向验证（改坏验红）；验证：`cargo test -p w3-client` 与 `cargo fmt --all -- --check` 通过

## 5. 四族业务闭环分批接线（D4 / S3 / R2 / R6–R10）

- [x] 5.1 接线四族生产 / 建造 / 升级 / 科技入口至真值命令卡，核对 `w3-app` 真值分类与 `w3-core` 队列一致；验证：`cargo test --workspace`、顶栏派生单测逐项断言 `HudModel` 金 / 木 / `supply_used` / `supply_cap` 等于快照值，以及四族开局 `lan_melee` 实测通过
- [x] 5.2 接线英雄技能 / 物品 / 商店 / 野怪 / 中立建筑 / 迷雾隐身只读投影与权威命令入口，保持迷雾为 `w3-core` 权威态进哈希（R10.5）；验证：`cargo test -p w3-core --test determinism -- --nocapture` 全绿，且英雄物品拾取回归测试断言背包槽实例与前后状态哈希差异
- [x] 5.3 按 `openwar3` 的 `SPELL_HANDLERS` / `SpellApi` 与 AI 分层设计用 Rust 重写补齐技能语义与 AI 交互缺口，登记 `[待核]` 数值；验证：`cargo test --workspace` 与 `cargo fmt --all -- --check` 通过

## 6. 截图对照补齐（HUD chrome / 英雄面板 / 地表混合 / 战斗表现）

- [x] 6.1 补齐顶栏 `Quests` / `Menu(F10)` / `Allies(F11)` / `Chat(F12)`、昼夜时钟、维护费档位、左侧英雄头像列与小地图视野遮罩 / 标记；验证：`crates/w3-client` 顶栏与小地图投影单测断言字段与只读快照一致，`lan_melee` 截图对照 `openwar3/public/demoscreens/game1.avif`（R3.2 / R10.5 / R13.5）
- [x] 6.2 补齐英雄肖像 / HP-MP 双条 / 等级 / 技能网格 / 独立六格 Inventory 与生产训练进度 / 队列；清除全场单位 2.5px 队伍色点；验证：英雄面板与训练队列单测断言槽位 / 进度与只读快照一致，选中农民 / 主基地时无英雄装备格（R4.1 / R6 / R7 / R13.1 / R13.5）
- [x] 6.3 实现多 tileset 地表混合与地图切换、命令卡真实图标 / 热键 / 禁用态、单位绿圈 / 等级徽章 / 蓝条与只读战斗反馈；验证：地表装配与命令卡渲染单测断言贴图层集合与图标槽，只读投影单测断言状态哈希不变，`cargo fmt --all -- --check` 通过（R6 / R10.1 / R10.5 / R13.1 / R13.6 / ADR 0002）

## 7. 集成验证与知识库同步核对

- [x] 7.1 全量确定性门禁与代码门：重跑 `cargo test -p w3-core --test determinism -- --nocapture`、`cargo test --workspace`、`cargo fmt --all -- --check`、`python tools/scripts/verify_all.py`；验证：全部退出码 0
- [x] 7.2 规则文档同步核对：回答是否需同步 `docs/references/WC3-MELEE-RULES.md`，需同步则已更新附录覆盖对照与 §15 变更记录，并把结论写入 `decision-memo.md`「## 规则文档同步」；验证：`python tools/scripts/verify_all.py::rule_doc_sync_check` 通过
- [x] 7.3 移植文档同步核对：由 `port-doc-syncer` 按 `openwar3` token 就地更新 `docs/porting/openwar3/` details 条目、最近 `docs/porting/00-索引.md` 登记与对照表（front matter 含 `status` / `owner` / `token` / `updated`，mermaid 围栏按约定），把结论写入 `decision-memo.md`「## 移植文档同步」；验证：`python tools/scripts/check_porting_docs.py` 退出码 0
- [x] 7.4 源码分析同步核对：由 `analysis-doc-syncer` 按 `F:` owner 映射就地更新 `docs/analysis/{core,content,client,net}/` 七段结构篇目、分组 `00-索引.md` 与 `docs/INDEX.md` 逐文件登记（front matter 含 `status` / `owner` / `crates` / `updated`，可打开锚与 mermaid 围栏），把结论写入 `decision-memo.md`「## 源码分析同步」；验证：`python tools/scripts/check_analysis_docs.py` 退出码 0

## Workflow follow-up

- 真窗口人工验收与 CI Windows / Linux 双平台门禁由人工执行，AI 不代签。
- 满足项目审查要求后由用户确认归档（`openspec archive`），归档后核对主 specs 与 `docs/INDEX.md` 登记。
