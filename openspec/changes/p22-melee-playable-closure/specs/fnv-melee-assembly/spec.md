# Spec Delta

## ADDED Requirements

### Requirement: 可玩入口按真实摆放接线实现已声明的一局闭环

系统 SHALL 让 FNV 空间可玩对局的唯一入口实际接上帧冻结 AI 对手脚本与敌方主城逐帧存活检测，使本 capability 既有「真实导出对局可打完一局」Requirement 在实现上成立；AI 布局 / 敌方主城 / `entity_defs` SHALL 由装配层按真实摆放派生（不硬编码合成开局 ID），不改既有 Requirement 语义（R1.4 / R11.1 / R12.7 / ADR 0002 §3）。

#### Scenario: 已声明契约落到入口实现（R11.1 / R12.7）

- **WHEN** FNV 空间对局经唯一可玩入口装配（接 `MeleeDriver` 帧冻结 AI 脚本与胜负检测）并推进至敌方主城被摧毁
- **THEN** AI 席位产生帧冻结采集 / 训练行为、`resolve_victory` 产生唯一胜负；入口装配不引用合成整数段布局 ID；双实例逐帧哈希一致（ADR 0002）

#### Scenario: 入口不接线时既有闭环契约不成立（反向验证，CODEBUDDY.md §5 形态①）

- **WHEN** 构造缺陷态把入口回退为通用步进客户端、不接 AI 脚本，经同一路径注入「一局可打完」判据
- **THEN** 判据在缺陷态必失败、正式接线态必通过；元断言证明缺陷态无 AI 命令 / 无胜负结算、判据非恒真
