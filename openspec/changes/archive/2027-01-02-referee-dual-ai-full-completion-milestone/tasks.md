## 1. 总纲成文

- [x] 1.1 按用户 2027-01-01 拍板把本 change 定位为伞 change：四件套 + `decision-memo.md` 的总纲、子 change 序列、归档条件与进度跟踪口径。
- [x] 1.2 按 `CODEBUDDY.md §8` 同步回查 proposal / specs / design / tasks 四份，重算规格门指纹并回填。

## 2. 子 change 序列（逐个新建 / 实施 / 归档，完成后勾选）

- [x] 2.1 `melee-zero-human-config`：协议零真人数 `[Ai, Ai]`、`ai_targets()`、描述符 / 摘要 / Ready 同源校验。
- [x] 2.2 `ai-multi-target-authority`：`AiState` 多目标四处同步、三版本号 29→30、golden hash 重取与反向验证改坏验红；MUST 以 `## MODIFIED Requirements` 就地更新主 spec `ai-player-lockstep` 的「零或一个目标」与 v18 措辞（critic B1）。
- [x] 2.3 `computer-slot-difficulty`：房间槽位三档难度、会话描述符扩码、菜单路径折进 `LaunchConfig.ai_difficulty`。
- [x] 2.4 `random-race-derivation`：`Race::Random`、会话码 5、冻结 seed + 席位确定性派生实际种族。
- [x] 2.5 `referee-observation`：裁判位接线、`can_start` 放宽、观战客户端不绑定本席 / 不提交输入、只读帧消费。
- [x] 2.6 `relay-zero-human-lobby`：`MeleeRelay` / `Lobby` 支持 0 真人、观战令牌与启动期限、帧 0 封存。
- [x] 2.7 `dual-ai-opening-batch`：双 AI 开局批两条 `SetAi`、`lan_launch` / `war3_lan` 房间路径接线。
- [x] 2.8 `referee-dual-ai-determinism`：裁判 + 双 AI 逐帧哈希 / 快照 / `first_difference()` / golden hash 与随机种族四族回归、形态①反例元断言。
- [x] 2.9 `referee-lan-ei-verification`：EI 地图房间路径实跑一局（VM 验收记录与日志证据）。
- [x] 2.10 `referee-milestone-closure`：汇总验收、三类文档同步收口与总 change 归档。

## 3. 收口与归档前核对（全部子 change 完成后）

- [x] 3.1 核对十个子 change 归档状态、主 specs 合并结果（含 `ai-player-lockstep` 已就地更新为多目标 / v30）与总纲 tasks 全勾。
- [x] 3.2 核对双 AI CPU 回归、`determinism`、`verify_all.py` 的 Python 部分；`WC3-MELEE-RULES.md` 附录覆盖判定升级属人工拍板、未升级并如实登记，CPU 回归不冒充「规则已完整实现 / 已人工验收」。
- [x] 3.3 核对「规则文档同步」与「源码分析同步」逐批结论齐全：`docs/references/WC3-MELEE-RULES.md` §15 / 附录覆盖对照、`docs/porting/**`、`docs/analysis/**` 与 `docs/INDEX.md` 逐文件登记同步。
- [x] 3.4 人工清单如实标注：真窗口 `8.x`、`verify_all.py` CI 双平台、双平台 golden hash 逐字节比对、macOS / ARM64 / 其它 rustc 版本确定性一律「待人工 / 待 VM」，AI 不代签；全部达标后才归档本总 change。
