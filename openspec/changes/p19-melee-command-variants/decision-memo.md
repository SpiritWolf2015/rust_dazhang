# 决策纪要 — 三命令变体：巡逻 / 保持位置 / 攻击移动

> 本 change 为用户 2026-11-29 明确拍板「开启三命令变体正式变更」启动；按同日已拍板的「砍流程」口径（见下），本纪要只登记省略依据与规则文档同步结论，不重走规格门 / 不写多轮 critic 报告 / 不新增人拍板环节。四件套（proposal / specs / design / tasks）在同一轮提案流程内一次成文，`openspec validate` 机械校验。

## 省略说明

- **省略规格门（`## 规格门` 小节）与三类必填小节（承重约束 / 拍板决策 / 待确认项）**：依据用户 2026-11-29 拍板「1、2、3 我都同意」中的第 1 项「省略规格门与决策纪要」、第 2 项「合并 owner 批次、减少 critic 轮次」，本轮按砍流程口径连续实施到应用与本地提交，不恢复人拍板 / 指纹锁定 / 重审链路。`tools/verify_all.py::spec_gate_check()` 与 `decision_memo_check()` 按 `MEMO_OMISSION_SECTION` 对「## 省略说明」小节豁免；四件套指纹不锁定、实现期改动 artifact 不触发规格解锁。
- **省略 `reference-researcher` 独立一轮对照报告**：依据同一拍板（合并批次 / 减轮次）；`docs/references/UPSTREAM.md` 矩阵 T1 / T3 / T5 命中的对照已内联到 `design.md`「## 参考项目对照」（逐条列项目 / 路径 / 借鉴 / 不借鉴 / 许可证理由 / 锚），只读语义、零代码复制、参考缺口如实登记。
- **省略 `critic` 规格门 / 代码门多轮报告**：以 `cargo test -p w3-core --test determinism` + 形态①反向验证 + `python tools/verify_all.py` 全量门禁替代机械验证；本轮不新开 critic 轮次。
- **不省略**：四件套成文、`openspec validate`、规则文档同步结论、`CODEBUDDY.md §5` 形态①反向验证、全量门禁、本地中文 commit。

## 实现调整登记（与四件套初稿偏差，如实记录、不冒充重走规格门）

- **`UnitState.resume` 权威槽未落地，改用订单自带恢复目标**：proposal / design D2-D3 / tasks 1.2 / 1.4 / 1.6 与 unit-orders spec 初稿写「`UnitState` 新增 `resume: Option<Order>`」「命中转 `Order::Attack` 并从 `resume` 恢复」。实施时为避免新增 `UnitState` 权威字段造成第五处同步，改为 `Order::AttackMoveEngaged { x, y, group, target }` 把原行军目标与交战目标一并编码进订单本身；目标不再存活时在同一索敌帧阶段转回 `Order::AttackMove`。`Order` / `OrderRecord` 因此新增 4 个订单变体（非初稿的 3 个），索敌帧阶段名为 `resolve_command_engagements`、位于 `step()` 阶段 5a（非初稿 5c）。四件套相关文案已按此实现同步订正；规格门按「省略说明」豁免、不重走人拍板。
- **golden hash v12 实跑与 v11 同值**：按 v12 实现连跑两次逐字节一致，`final_hash=0x93ee017f91eea9e9` / 整份文本 sha256 `55290f2200b13b1471f22fd5f049eea93f9646f496443d619ed060cfa37b3e3d`，与上一轮 v11 记录相同；原因是固定脚本只触发既有命令 / 订单、新增编码分支未触发、既有编码一字未动。proposal / spec / design / tasks 初稿的「旧 v11 值标失效」措辞已按「同值、历史沿革保留、不冒充免跑」如实订正；不声称哈希布局未变、不声称双平台比对完成。

## 规则文档同步

- **结论：需要同步，已列入 `tasks.md` 5.1**。本 change 触及 `docs/references/WC3-MELEE-RULES.md` R13.2（通用命令快捷键 / `A` 点地面 attack-move / `S` 与 `H` 不合并）、R13.6（范围限定段「`P` / `H` / `A` 攻击移动由后续独立 change 承接」与 R1.4 分层过滤复用）、R13.7（现状补记「新增命令变体仍由后续独立 change 承接」）、R1.4 / R13.6 的可移动性过滤实现状态，以及附录「规则 → 实现覆盖对照」R13 行与 §15 变更记录。
- **口径**：按 §14 第 5 条只登记实现状态与差距，不静默改规则条文语义；R13.2:279 的 `[待核]` attack-move 顺延措辞按 §14 第 2 条处理（注明日期与依据、不静默改规则）；索敌 / 警戒半径等具体数值一律 `[待核]` 编译期合成原创整数、不冻结进权威定义、不写具体数值 / 导出字段名 / 四字符 rawcode / 技能名 / 资产（ADR 0001 / 0004）。
- **诚实边界**：CPU 回归 / 确定性验收已过 MUST NOT 冒充「规则已完整实现 / 已人工验收」；真窗口人工清单、golden hash v12 双平台逐字节比对、CI 双平台 `verify_all.py` 一律「待人工 / 待 VM」、不标通过、不声称全平台确定性达成。
