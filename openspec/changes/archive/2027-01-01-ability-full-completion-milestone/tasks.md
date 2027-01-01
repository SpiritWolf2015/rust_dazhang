## 1. 总纲成文

- [x] 1.1 按用户 2027-01-01 拍板把本 change 定位为伞 change：四件套 + `decision-memo.md` 重写的总纲、子 change 序列、归档条件与进度跟踪口径。
- [x] 1.2 按 `CODEBUDDY.md §8` 同步回查 proposal / specs / design / tasks 四份，重算规格门指纹并回填。

## 2. 子 change 序列（逐个新建 / 实施 / 归档，完成后勾选）

- [x] 2.1 `ability-spell-handler-dispel`：驱散类逐 code 语义（`SPELL_HANDLERS` 的 `dispel` 8 个 code）。
- [x] 2.2 `ability-spell-handler-summons`：召唤 / 变形 / 转化类逐 code 语义。
- [x] 2.3 `ability-ai-casting-decisions`：`src/ai/casting.ts` 决策分层 / 友敌池 / 独立 pass 时钟 / 命令卡序。
- [x] 2.4 `ability-field-scheduling`：`src/sim/world.ts` 的持续场 / 波次整数帧调度。
- [x] 2.5 `ability-target-admission`：目标允许与阵营承认。
- [x] 2.6 `ability-aura-passives`：光环 / 被动 / buff 深层语义与每帧重算。
- [x] 2.7 `ability-item-shop-skills`：道具 / 商店 / 回城类技能效果。
- [x] 2.8 `ability-hero-leveling`：技能点 / 等级 / 学习 / 升级与四族英雄技能全量。
- [x] 2.9 `ability-four-race-regression`：四族技能全量 CPU 回归 + 反向验证。
- [x] 2.10 `ability-milestone-closure`：汇总验收、三类文档同步收口与总 change 归档。

## 3. 收口与归档前核对（全部子 change 完成后）

- [x] 3.1 核对十个子 change 归档状态、主 specs 合并结果与总纲 tasks 全勾。
- [x] 3.2 核对四族技能全量 CPU 回归、`determinism`、`verify_all.py` 的 Python 部分；`WC3-MELEE-RULES.md` 附录 R6 覆盖判定升级属人工拍板、未升级并如实登记，CPU 回归不冒充「规则已完整实现 / 已人工验收」。
- [x] 3.3 人工清单如实标注：真窗口 `8.x`、`verify_all.py` CI 双平台、双平台 golden hash 逐字节比对、macOS / ARM64 / 其它 rustc 版本确定性一律「待人工 / 待 VM」，AI 不代签；全部达标后才归档本总 change。
