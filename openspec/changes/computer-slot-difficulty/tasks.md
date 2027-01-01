## 1. 成文

- [x] 1.1 四件套 + `decision-memo.md` 按总纲 §2.3 成文，`openspec instructions` 各 artifact 已取模板与规则，规格门 `status: approved` 且指纹由 `python tools/scripts/verify_all.py --fingerprint computer-slot-difficulty` 实算回填。
- [x] 1.2 按 `CODEBUDDY.md §8` 同步回查 proposal / specs / design / tasks 四份一致性；`openspec validate computer-slot-difficulty` 通过。

## 2. 实现

- [ ] 2.1 `crates/w3-client/src/menu/state.rs` 给 `RoomSlot` 增三档难度字段、`launch_config()` 折进 `LaunchConfig.ai_difficulty`（双 AI 共用全对局难度档）。
- [ ] 2.2 `crates/w3-client/src/menu/session.rs` 的 `put_slot` / `read_slot` 会话描述符只追加扩码、旧码 / 非法码显式失败；沿用 `with_ai_difficulty` 的 `0xA1`+码段口径、不新增权威运行态字段。
- [ ] 2.3 新增同模块外置回归：三档扩码往返、旧码显式失败、`defs_hash` / `content_hash` 两端同源、未注入态逐字节不变、形态①反例元断言（改坏验红）。

## 3. 验证与收口

- [ ] 3.1 VM 跑 `cargo fmt --all` 后 `cargo fmt --all -- --check`；`cargo test -p w3-core --lib` 与 `cargo test -p w3-core --test determinism -- --nocapture` 重跑全绿（确定性代码改动必跑 `tests/determinism.rs`）。
- [ ] 3.2 反向验证（改坏验红）：刻意构造实现项所述缺陷态并保留命令输出，证明新增 / 修改回归在缺陷态失败、修复态通过（测试内反例元断言或 A-B 对照，`CODEBUDDY.md §5` 形态①）；无法构造缺陷态时登记理由与替代证据。
- [ ] 3.3 玩法 change「规则文档同步核对」：收尾回答是否需同步 `docs/references/WC3-MELEE-RULES.md`，需同步则更新附录「规则 → 实现覆盖对照」对应行与 §15 变更记录，无需同步则写明依据并写进 `decision-memo.md`「## 规则文档同步」。
- [ ] 3.4 实现型 change「源码分析同步核对」：收尾回答是否需同步 `docs/analysis/**`，需同步则由 `analysis-doc-syncer` 按 `F:` owner 映射回写分组索引 / 七段结构篇目（front matter `status`/`owner`/`crates`/`updated`、最近 `docs/analysis/00-索引.md` 登记、`python tools/scripts/check_analysis_docs.py` 验证）、并把结论写进 `decision-memo.md`「## 源码分析同步」；无需同步则写明依据。
- [ ] 3.5 `python3 tools/scripts/verify_all.py` 全绿；三类文档同步结论按口径给出；本地提交（中文描述）、`openspec archive computer-slot-difficulty -y`、总纲 `tasks.md` §2.3 勾选。
