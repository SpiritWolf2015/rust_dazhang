## 1. 总纲成文

- [x] 1.1 按用户 2027-01-01 拍板把本 change 定位为伞 change：四件套 + `decision-memo.md` 的总纲、子 change 序列、归档条件与进度跟踪口径。
- [x] 1.2 按 `CODEBUDDY.md §8` 同步回查 proposal / specs / design / tasks 四份，重算规格门指纹并回填；按 `critic` 规格门报告修 B1 / B2 与主要 residual 后再次回查四份、重算指纹。

## 2. 子 change 序列（逐个新建 / 实施 / 归档，完成后勾选）

- [x] 2.1 `ai-difficulty-semantics`：三档难度语义注册表（`MELEE_NEWBIE` / `MELEE_NORMAL` / `MELEE_INSANE`、脚本守卫 / 引擎特权分账、newbie 首波延迟 / 波间隔 / 升级上限的形状列），Rust 静态表 + 精确查表 + 形态①反例元断言；静态表只登记三档枚举 / 难度码与合成中性形状，`[待核]` 倍率与波次秒数按 ADR 0004 运行时注入。
- [x] 2.2 `ai-difficulty-injection`：难度档注入接缝（形态二选一由本子 change 规格门拍板：冻结定义只读分派，或权威字段四处同步 + `SNAPSHOT_VERSION` 29→30 + golden hash 重取；各端重算可读，不进联机帧流）。
- [x] 2.3 `ai-build-order-decisions`：建造 / 训练 / 升级决策（build array、`SetBuildUnit` / `SetBuildUpgr` / `SetBuildExpand`、newbie 只研 1 级与塔 / 二三级生产 / 第二英雄门槛）。
- [x] 2.4 `ai-economy-decisions`：采集 / 维修 / 扩张决策（harvest slices 累积有序、`SetPeonsRepair` 全难度、INSANE 收益只在 DEPOSIT 入账乘一次且仍穿维护费 / 税收）。
- [x] 2.5 `ai-captain-waves`：captain / 进攻波次 / 英雄与复活（newbie 首波四分钟与波间隔、英雄作为 build row 按复活计价）。
- [x] 2.6 `ai-casting-decisions`：施法决策分层（`tryCast`、独立 pass 时钟、友敌池、命令卡序、不作弊可用性门）。
- [x] 2.7 `ai-insane-privileges`：INSANE 引擎特权与不作弊口径（`bypassFog` 基于权威迷雾分槽的只读知识门、DEPOSIT 端双倍采集收益、地图已知数据不受门控）。
- [x] 2.8 `ai-four-race-profiles`：四族 AI 策略表（经典 `human` / `orc` / `elf` / `undead` 建造行为主参考，Computer+ `profile` / `plan` / `power` 只作对照）。
- [ ] 2.9 `ai-determinism-regression`：三档确定性回归（双实例逐帧哈希、快照往返、`first_difference()`、golden hash、决策源唯一与不入联机帧流）。
- [ ] 2.10 `ai-milestone-closure`：汇总验收、三类文档同步收口与总 change 归档。

## 3. 收口与归档前核对（全部子 change 完成后）

- [ ] 3.1 核对十个子 change 归档状态、主 specs 合并结果与总纲 tasks 全勾。
- [ ] 3.2 核对三档 AI CPU 回归、`determinism`、`verify_all.py` 的 Python 部分；`WC3-MELEE-RULES.md` 附录 R12.7 覆盖判定升级属人工拍板、未升级并如实登记，CPU 回归不冒充「规则已完整实现 / 已人工验收」。
- [ ] 3.3 核对「规则文档同步」与「源码分析同步」逐批结论齐全：`docs/references/WC3-MELEE-RULES.md` §15 / 附录覆盖对照、`docs/porting/openwar3/**`、`docs/analysis/core/**` 与 `docs/INDEX.md` 逐文件登记同步。
- [ ] 3.4 人工清单如实标注：真窗口 `8.x`、`verify_all.py` CI 双平台、双平台 golden hash 逐字节比对、macOS / ARM64 / 其它 rustc 版本确定性一律「待人工 / 待 VM」，AI 不代签；全部达标后才归档本总 change。
