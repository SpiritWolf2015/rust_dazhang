# Spec Delta

## ADDED Requirements

### Requirement: 命令卡 12 格在 FNV 空间装配下由对局定义派生

系统 SHALL 在 FNV 空间装配的对局中，仍按「命令卡 12 格由定义层数据派生并随选中类型切换」的既有契约派生格位；格位目标 `DefId` MUST 落在当前对局 `FrozenDefinitions` 的 FNV 键集合内，MUST NOT 使用 `melee::defs::*` 合成整数段常量、`decision-memo.md` C11 的 B 组该类常量 MUST 清零（A 组白名单见 `design.md` D2 / `decision-memo.md` C11）。键位 → 命令、两级 chords 子菜单、编队 / 子组 / `Shift` 队列全部保持表现层只读派生、不进权威状态 / 哈希 / 快照（`WC3-MELEE-RULES.md` R13.1 / R13.6 / R1.4 / R10.5、ADR 0002 §5 / ADR 0005）。

#### Scenario: FNV 对局键盘命令落在定义空间

- **WHEN** FNV 空间对局中经键盘 `B` 子菜单下达训练 / 建造，或经 `M` / `A` 下达移动 / 攻击
- **THEN** 生成的玩法命令目标 `DefId` 全部可在当前对局 `FrozenDefinitions` 查到；命令与鼠标路径走同一输入翻译链，回放逐帧哈希一致（R13.1 / R13.6 / R12.4 / ADR 0005）

#### Scenario: 键盘路径复用 R1.4 分层过滤

- **WHEN** FNV 对局中框选含金矿 / 树木 / 主城后按 `M` 或 `A`
- **THEN** 金矿 / 树木 / 主城 / 建筑等不可移动实体 MUST NOT 生成 `Move`、MUST NOT 改变位置，落点按稳定 `EntityId` 顺序分配（R1.4 / R13.6）

#### Scenario: 反向验证

- **WHEN** 把 FNV 命令卡派生改回合成整数段常量或绕过 R1.4 过滤（缺陷态）
- **THEN** 「目标命中对局定义」与「建筑不响应 Move」的反例断言 MUST 失败、修复态通过（改坏验红，`CODEBUDDY.md §5` 形态① / R13.6）
