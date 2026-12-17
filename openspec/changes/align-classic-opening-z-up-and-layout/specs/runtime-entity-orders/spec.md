# Spec Delta

## MODIFIED Requirements

### Requirement: 动态实体可移动性的分层只读派生

真实 Melee SHALL 从冻结建筑分类、可拔根资格与当前权威根状态派生移动资格，供输入、权威执行和延迟提交共用；普通建筑、资源点和扎根古树不可移动，已拔根的古树仍须有正移动速度。合成模式保留装配映射及运行时速度分层。不得用正的 Spawn 参数代替真实资格或使用白名单；EntityView.speed 原样投影，资格不进权威状态、哈希或快照（R1.2 / R1.4 / R13.6 / ADR 0002）。

#### Scenario: 运行时 Train/Build 产出的建筑不响应 Move

- **WHEN** 运行时经 `GameplayCommandKind::Train` / `Build` 产出建筑（`sim_match.rs::complete_production` 写入 `speed == 0`、不在装配期 `def_ids` 关联中），将其与可移动单位一起框选并对地面右键或按 `M` 下达移动命令
- **THEN** 该建筑 MUST NOT 出现在 `Move` 命令生成集合中、位置不变，只有可移动单位生成 `Move`，落点按稳定 `EntityId` 顺序分配（R1.4 / R13.6）

#### Scenario: 运行时产出的战斗单位正常响应 Move

- **WHEN** 运行时 `Train` 产出战斗单位（`speed > 0`、不在装配期映射中）并框选下达移动命令
- **THEN** 该单位 SHALL 正常生成 `Move` 命令、功能不因「映射未登记」被拦截，逐帧状态哈希与等效脚本一致（R1.4 / R13.6 / ADR 0002）

#### Scenario: frame-0 混合选中仍只为可移动单位生成 Move

- **WHEN** frame-0 装配的农民 + 主城 + 金矿混合选中集合对地面右键或按 `M` 下达移动命令（P8.0 既有回归）
- **THEN** 只为农民生成 `Move`，主城（建筑）与金矿（资源点）MUST NOT 出现在 `Move` 生成集合中、位置不变，过滤后集合与「只含可移动单位」的落点逐条相同（R1.4 / R13.6 / P8.0 回归不退化）

#### Scenario: frame-0 speed 被抬过、视图 speed 不可替代装配映射

- **WHEN** `setup.rs::Builder::spawn` 因 `CommandQueue::submit` 的 `speed.raw() <= 0 → InvalidSpawn` 校验而把 frame-0 实体 `speed` 强制为 `max(1)`，其运行时视图 `speed > 0` 无法区分建筑
- **THEN** 合成夹具继续使用装配映射；真实 Melee 使用冻结分类与当前根状态，不能仅凭 Spawn 正速度放行普通/扎根建筑，也不永久拦截已拔根古树。

### Requirement: 默认空映射经合并函数兜底

在 filter_movable 前 SHALL 合并有效判据：真实新局以权威只读资格优先并保留本席与静态资源过滤；合成装配以已有映射优先，EntityView.speed 补未登记项。保持 filter_movable 的签名、孤立用例及默认空映射回归，缺项不等价于全部放行（R1.4 / R13.6 / ADR 0002）。

#### Scenario: 默认空映射不再等价缺陷态

- **WHEN** `ClientApp::new` 默认空映射（或 `examples/playable.rs` 未注入）下，`view` 含运行时生产建筑且其 `EntityView.speed == 0`
- **THEN** 合并函数产出有效映射，该建筑被判不可移动、MUST NOT 生成 `Move`，效果与「显式注入正确映射」一致；空映射不再触发 `unwrap_or(true)` 全放行（R1.4 / R13.6 / `input.rs::filter_movable`）

#### Scenario: filter_movable 既有行为与签名零改动

- **WHEN** 运行 `tests/movability.rs` 里直接调用 `filter_movable` 与 `degenerate_filter` 的既有反向验证断言
- **THEN** 全部断言零改动仍成立；缺陷态（空 / 退化映射下 frame-0 建筑因 `max(1)` 的 `speed > 0` 被误判可移动）仍令断言失败、正式实现令断言通过（`input.rs::filter_movable` / `CODEBUDDY.md` §5）
