## 1. 成文

- [x] 1.1 四件套 + `decision-memo.md` 按总纲 §2.2 成文，规格门拍板形态①、`openspec validate` 通过、指纹回填。

## 2. 实现

- [x] 2.1 `gameplay.rs` 加 `ai_difficulty: Option<AiDifficulty>`、`with_ai_difficulty()`、`ai_difficulty()`，`compute_defs_hash` 末尾非空追加独立 `0xA1` + 难度码段；builder / getter 外置 `ai_difficulty_injection.rs` 守单文件 2000 行预算。
- [x] 2.2 `sim_match_world.rs::run_ai` / `set_ai` 只读消费难度派生既有 `AiState` 日程形状（helper 外置 `ai_difficulty_schedule.rs`）；未注入逐字节不变。
- [x] 2.3 同模块外置 `ai_difficulty_injection_tests.rs`：注入改 hash / 两端同源、未注入逐字节不变、三档日程形状与形态①反例元断言（共 4 个测试）。

## 3. 验证与收口

- [x] 3.1 VM 跑 `cargo fmt --all`、`cargo fmt --all -- --check`、`cargo test -p w3-core --lib`（118 passed）、`determinism`（35 passed）。
- [x] 3.2 VM 跑 `python3 tools/scripts/verify_all.py` → `Verification OK`；三类文档同步结论按口径给出。
- [x] 3.3 本地提交、`openspec archive ai-difficulty-injection -y`、总纲 `tasks.md` §2.2 勾选。
