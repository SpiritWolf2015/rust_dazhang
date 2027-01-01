## 1. 成文

- [x] 1.1 四件套 + `decision-memo.md` 按总纲 §2.2 成文，`openspec instructions` 各 artifact 已取模板与规则，规格门 `status: approved` 且指纹由 `python tools/scripts/verify_all.py --fingerprint ai-multi-target-authority` 实算回填。
- [x] 1.2 按 `CODEBUDDY.md §8` 同步回查 proposal / specs / design / tasks 四份一致性；`openspec validate ai-multi-target-authority` 通过。

## 2. 实现

- [x] 2.1 `crates/w3-core/src/gameplay.rs` 把 `AiState.target: Option<PlayerId>` 扩为稳定 `PlayerId` 序多目标，FNV-1a 状态哈希末尾追加稳定席位段，`first_difference()` 给独立诊断名；守单文件 2000 行与单函数 200 行预算。
- [x] 2.2 `crates/w3-core/src/snapshot.rs` 扩 `Snapshot.gameplay.ai` 与 `restore_snapshot()` 逐席恢复、bump `SNAPSHOT_VERSION` 29→30；`PROTOCOL_VERSION` / `SIM_VERSION` 同步为 30、旧版本显式拒绝。
- [x] 2.3 `crates/w3-core/tests/determinism.rs` 与新增同模块外置回归：多目标四处同步 / 恢复、版本拒绝、golden hash 连跑两次实跑重取、形态①反例元断言（改坏验红）；`specs/ai-player-lockstep/spec.md` 同步落 `## MODIFIED Requirements` 收口主 spec。

## 3. 验证与收口

- [x] 3.1 VM 跑 `cargo fmt --all` 后 `cargo fmt --all -- --check`；`cargo test -p w3-core --lib` 与 `cargo test -p w3-core --test determinism -- --nocapture` 重跑全绿（确定性代码改动必跑 `tests/determinism.rs`）。
- [x] 3.2 反向验证（改坏验红）：刻意构造实现项所述缺陷态并保留命令输出，证明新增 / 修改回归在缺陷态失败、修复态通过（测试内反例元断言或 A-B 对照，`CODEBUDDY.md §5` 形态①）；无法构造缺陷态时登记理由与替代证据。
- [x] 3.3 玩法 change「规则文档同步核对」：收尾回答是否需同步 `docs/references/WC3-MELEE-RULES.md`，需同步则更新附录「规则 → 实现覆盖对照」对应行与 §15 变更记录，无需同步则写明依据并写进 `decision-memo.md`「## 规则文档同步」。
- [x] 3.4 实现型 change「源码分析同步核对」：收尾回答是否需同步 `docs/analysis/**`，需同步则由 `analysis-doc-syncer` 按 `F:` owner 映射回写分组索引 / 七段结构篇目（front matter `status`/`owner`/`crates`/`updated`、最近 `docs/analysis/00-索引.md` 登记、`python tools/scripts/check_analysis_docs.py` 验证）、并把结论写进 `decision-memo.md`「## 源码分析同步」；无需同步则写明依据。
- [x] 3.5 `python3 tools/scripts/verify_all.py` 全绿；三类文档同步结论按口径给出；本地提交（中文描述）、`openspec archive ai-multi-target-authority -y`、总纲 `tasks.md` §2.2 勾选。
