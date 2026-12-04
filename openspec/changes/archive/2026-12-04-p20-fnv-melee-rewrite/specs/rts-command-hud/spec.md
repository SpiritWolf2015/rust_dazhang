# Spec Delta

## ADDED Requirements

### Requirement: 命令卡与 HUD 派生使用与对局一致的 DefId 空间

HUD 的命令卡 12 格、主选择面板、生产队列与 `entity_defs` 关联 SHALL 由**当前对局的 `FrozenDefinitions`** 按对局选定的 `DefId` 空间派生；FNV 空间装配的对局 MUST NOT 再用 `melee::defs::*` 合成整数段常量查表；`decision-memo.md` C11 的 B 组（`src/**` 非 `#[cfg(test)]` 生产代码 + `examples/melee.rs` / `render_probe.rs`）该类常量 MUST 清零，A 组白名单豁免见 `design.md` D2 / `decision-memo.md` C11，既有 `crates/w3-client/tests/**` 与 `src/**` 内联测试夹具派生结果不退化。全部为表现层只读派生，MUST NOT 进权威状态 / 状态哈希 / 快照（`WC3-MELEE-RULES.md` R13.1 / R10.5 / R1.4、ADR 0002 §5）。

#### Scenario: FNV 对局命令卡随选中类型切换

- **WHEN** FNV 空间对局中选中农民 / 生产者 / 战斗单位
- **THEN** 命令卡按该实体在对局 `FrozenDefinitions` 中的定义派生可用格位（采集 / 建造 / 训练 / 移动 / 攻击 / 停止 / 取消），空选中不显示单位命令卡且不生成权威命令（R13.1 / `rts-command-hud` 既有 Requirement）

#### Scenario: 空间混用被检出

- **WHEN** FNV 对局的 HUD 派生表里残留合成整数段 `DefId` 常量（缺陷态）
- **THEN** 「格位仍指向对局定义」的断言 MUST 失败、修复态通过（改坏验红，`CODEBUDDY.md §5` 形态① / R13.6）

#### Scenario: 可移动性过滤在 FNV 路径生效

- **WHEN** FNV 对局中框选含金矿 / 树木 / 主城等建筑并下达移动
- **THEN** HUD 命令层只为可移动单位生成 `Move`，建筑 / 资源点不响应、不改变位置（R1.4 / R13.6 / `unit-orders` spec）
