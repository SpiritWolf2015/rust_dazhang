## 1. 成文

- [x] 1.1 四件套 + `decision-memo.md` 按总纲 §2.1 成文，`openspec validate ai-difficulty-semantics` 通过、规格门指纹回填。

## 2. 实现

- [x] 2.1 新增 `crates/w3-core/src/ai_difficulty_rules.rs`：`AiDifficulty`、`DIFFICULTY_RULES`、`difficulty_rule()` / `difficulty_code()` / `script_guard()` / `engine_privilege()`。
- [x] 2.2 同模块外置 `ai_difficulty_rules_tests.rs`：稳定序 / 精确查表、三档语义分层、两组形态①反例元断言（共 4 个测试）。
- [x] 2.3 `lib.rs` 加 `pub mod` 与必要重导出，未与既有同名类型冲突。

## 3. 验证与收口

- [x] 3.1 VM 跑 `cargo fmt --all`、`cargo fmt --all -- --check`、`cargo test -p w3-core --lib`（114 passed）、`cargo test -p w3-core --test determinism -- --nocapture`（35 passed）。
- [x] 3.2 VM 跑 `python3 tools/scripts/verify_all.py` → `Verification OK`；三类文档同步结论按口径给出。
- [x] 3.3 本地提交、`openspec archive ai-difficulty-semantics -y`、总纲 `tasks.md` §2.1 勾选。
