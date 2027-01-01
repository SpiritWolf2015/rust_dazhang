## 1. 成文

- [x] 1.1 四件套 + `decision-memo.md` 按总纲 §2.9 成文，`openspec instructions` 各 artifact 已取模板与规则，规格门 `status: approved` 且指纹由 `python tools/scripts/verify_all.py --fingerprint referee-lan-ei-verification` 实算回填。
- [x] 1.2 按 `CODEBUDDY.md §8` 同步回查 proposal / specs / design / tasks 四份一致性；`openspec validate referee-lan-ei-verification` 通过。

## 2. 实现

- [x] 2.1 在 Debian13 VM 以 EI 地图走 `lan_launch` / `war3_lan` 房间路径实跑一局裁判位 + 双令人发狂 AI + 双随机种族，保留命令 / 退出码 / 输出要点与逐帧哈希一致的日志证据。
- [x] 2.2 把 VM 验收记录与日志证据摘要登记进 `decision-memo.md`「验证记录」与伞总纲进度；真窗口 `8.x` / CI 双平台 / 双平台 golden hash / macOS / ARM64 / 其它 rustc 一律「待人工 / 待 VM」、AI 不代签。
- [x] 2.3 重跑 `cargo test -p w3-core --test determinism -- --nocapture`、`python3 tools/scripts/verify_all.py` 与资产扫描，确认导出 JSON / PNG 未入库；形态①反例元断言（日志冒充人工验收 / 资产入库验红）。

## 3. 验证与收口

- [x] 3.1 VM 跑 `cargo fmt --all` 后 `cargo fmt --all -- --check`；`cargo test -p w3-core --lib` 与 `cargo test -p w3-core --test determinism -- --nocapture` 重跑全绿（确定性代码改动必跑 `tests/determinism.rs`）。
- [x] 3.2 反向验证（改坏验红）：刻意构造实现项所述缺陷态并保留命令输出，证明新增 / 修改回归在缺陷态失败、修复态通过（测试内反例元断言或 A-B 对照，`CODEBUDDY.md §5` 形态①）；无法构造缺陷态时登记理由与替代证据。
- [x] 3.3 玩法 change「规则文档同步核对」：收尾回答是否需同步 `docs/references/WC3-MELEE-RULES.md`，需同步则更新附录「规则 → 实现覆盖对照」对应行与 §15 变更记录，无需同步则写明依据并写进 `decision-memo.md`「## 规则文档同步」。
- [x] 3.4 实现型 change「源码分析同步核对」：收尾回答是否需同步 `docs/analysis/**`，需同步则由 `analysis-doc-syncer` 按 `F:` owner 映射回写分组索引 / 七段结构篇目（front matter `status`/`owner`/`crates`/`updated`、最近 `docs/analysis/00-索引.md` 登记、`python tools/scripts/check_analysis_docs.py` 验证）、并把结论写进 `decision-memo.md`「## 源码分析同步」；无需同步则写明依据。
- [x] 3.5 `python3 tools/scripts/verify_all.py` 全绿；三类文档同步结论按口径给出；本地提交（中文描述）、`openspec archive referee-lan-ei-verification -y`、总纲 `tasks.md` §2.9 勾选。
