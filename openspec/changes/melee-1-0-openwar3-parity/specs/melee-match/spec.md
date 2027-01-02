# Spec Delta

## ADDED Requirements

### Requirement: Melee 开局装配注入资源点与经济（R3.1 / R3.3 / R1.4）

系统 SHALL 在联机 Melee 开局装配时为每个本地席位绑定真实金矿与附近树木实体，并以拍板真值初始化玩家经济，保证 HUD 顶栏与权威快照同步显示非 0 资源与人口；资源点与建筑 MUST NOT 响应 `Move`（R1.4）。

#### Scenario: 联机单窗口开局
- **WHEN** 一局 `lan_melee` 真人对 AI 对局完成帧零封印
- **THEN** HUD 顶栏显示的金、木、人口与快照权威值一致，且本地席位金矿已绑定可供右键采集（R3.1 / R3.3）

### Requirement: 四族业务闭环接线（S3 / R2 / R4.1 / R10.5）

系统 SHALL 将内核已有的四族单位、建筑、科技、英雄、道具、野怪、中立建筑与迷雾 / 隐身能力，经导出真值接入真实可玩入口；迷雾 / 视野网格保持 `w3-core` 权威态并进状态哈希与快照（R10.5 / ADR 0002）。

#### Scenario: 四族开局与生产
- **WHEN** 玩家选择任一族进入 Melee 对局
- **THEN** 该族工人、主基地、人口建筑与可训练单位由本机导出真值派生，命令卡入口与内核生产规则一致（S3 / R2 / R4.1）

#### Scenario: 迷雾权威态保持
- **WHEN** 任意玩家视野变化导致迷雾格更新
- **THEN** 迷雾网格进入 FNV-1a 状态哈希与快照，表现层只读消费不反写（R10.5 / ADR 0002）

## MODIFIED Requirements

### Requirement: 一局 Melee 对战可装配并打完

系统 SHALL 提供一局 1v1 Melee 对战的确定性会话：开局为双方布置主城、农民与资源点，玩家经窗口输入完成采集、建造、训练、进攻，直到分出胜负。对局**权威逻辑闭环**运行期 MUST NOT 直接读取任何本机导出资产或配置文件；允许 `w3-app` 在装配期把由本机合法导出表派生的真值与拍板规则真值（500 金 / 150 木，R3.1）注入 `FrozenDefinitions` 后冻结，内容哈希 MUST 进快照头部、哈希固定（ADR 0001 / 0002 / 0004）。真实地图表现层经 gitignored `config.toml` 可选接入，属只读表现层接缝，MUST NOT 进权威状态 / 哈希 / 快照。

#### Scenario: 开局布置

- **WHEN** 启动 `melee` 可玩入口（需 gitignored `config.toml` 指向本机 Echo Isles 导出）
- **THEN** 双方各有主城、农民与资源点，资源与人口有确定初值（含 500 金 / 150 木，R3.1），且全部权威坐标由冻结整数常量构造

#### Scenario: 打完一局

- **WHEN** 玩家依次采集资源、建造兵营、训练战斗单位并摧毁敌方主城
- **THEN** 内核按既有结算阶段产生唯一胜负结果，HUD 显示胜负，且玩家可重开新一局

#### Scenario: CPU 对局装配零资产

- **WHEN** 在不含 `config.toml` 与任何导出目录的干净环境运行 CPU 对局装配（`MeleeDriver` / `melee_loop.rs`）或既有 `playable` 合成入口
- **THEN** 一局仍能启动并打完，权威逻辑不读取任何资产文件

#### Scenario: 真实视觉入口依赖本机导出

- **WHEN** 启动 `melee` 可玩 example，且已提供 gitignored 的 `config.toml` 指向本机 Echo Isles 导出
- **THEN** 真实地形 / 地表贴图 / 小地图底图作为只读表现层呈现，权威状态、状态哈希与快照不变
- **WHEN** 启动 `melee` 可玩 example 但 `config.toml` 缺失或导出数据无效
- **THEN** 显式失败、不回落合成色块 demo（与 `proposal.md` / `design.md` D7 一致）

### Requirement: 冻结内容定义零资产

对局 SHALL 以冻结定义启动，至少覆盖农民、主城、兵营、战斗单位、资源点、技能与升级；内容哈希 MUST 进入快照头部；**`FrozenDefinitions` 构造路径** MUST NOT 直接读取 `config.toml`、导出 JSON 或任何游戏资产，但允许 `w3-app` 在装配期把本机合法导出真值段（四族分类、维护费与命令卡真值）与拍板规则真值（开局 500 金 / 150 木，R3.1；导出表无该列）注入后再冻结，注入值不冻结进编译期默认常量（ADR 0001 / 0004 / R3.1 / R13.1）。

#### Scenario: 定义冻结

- **WHEN** 一局开始
- **THEN** `FrozenDefinitions` 校验通过、内容哈希固定，对局中定义不被热更新

#### Scenario: 拒绝不匹配恢复

- **WHEN** 用不同内容哈希的定义恢复快照
- **THEN** 明确拒绝恢复，不产生半初始化的对局

#### Scenario: 真值注入后冻结与确定性一致

- **WHEN** `w3-app` 将本机导出真值段与 500 金 / 150 木注入后再冻结定义并启动两实例同命令序列对局
- **THEN** 内容哈希随注入值变化并固定，两实例逐帧状态哈希与快照一致，且不读 `config.toml`、不入库任何资产（ADR 0002 / 0004 / R3.1）
