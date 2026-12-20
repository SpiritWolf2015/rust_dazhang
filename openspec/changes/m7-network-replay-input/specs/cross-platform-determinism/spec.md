# Spec Delta

## MODIFIED Requirements

### Requirement: CI 集成边界与门禁

golden-hash 的跨平台 diff MUST NOT 纳入 `tools/verify_all.py` 或 CI 配置：`verify_all.py` 是**单次单平台**门禁，跨平台 diff 需要两端产物汇总后比对，不适合塞进单平台门禁；本 change MUST NOT 修改 `.github/workflows/ci.yml` / `tools/`（CI 改动属 CODEBUDDY.md §10 人工独占），golden-hash diff SHALL 列为人工 / 独立脚本流程。CI matrix（`ubuntu-latest` / `windows-latest`）跑同一单行 `python tools/scripts/verify_all.py` 的既有口径 SHALL 不变，且 MUST NOT 被表述为「已验证模拟内核跨平台确定性」（CODEBUDDY.md §2 / §4）。本 change 自身 MUST 通过 `openspec validate cross-platform-golden-hash` 与 `--strict`（`verify_all.py` 遍历所有 active change）。归档前 SHALL 复核主 `openspec/specs/` 只新增 `cross-platform-determinism/spec.md`、既有 7 个主 spec 零变化；归档顺序 SHALL 排在 `linux-winit-platform-backend` 之后（见 `design.md` D8 / Open Questions）。M7 收口 SHALL 把双平台 golden hash 逐字节比对与 CI 双平台 `verify_all.py` 列为人工 / VM 逐项给结论的验收项、AI MUST NOT 代签；结论只追加 ADR 0002 复核记录、明确 macOS / 其它 CPU 架构 / 其它 rustc 版本仍待验证，MUST NOT 扩大为「全平台确定性已达成」（ADR 0002 复核记录 / `CODEBUDDY.md §5 / §10` / 里程碑 `:57,:71-73`）。原文 `openspec validate cross-platform-golden-hash` 与归档顺序属历史 change 的实施期身份键、不追溯改写；M7 自身按 `openspec validate m7-network-replay-input` / `openspec validate --all` 收敛。

#### Scenario: CI 配置零改动

- **WHEN** 复核 `git diff` 中的 `.github/workflows/ci.yml` 与 `tools/`
- **THEN** 二者零变化，`verify_all.py` 双平台仍只验证工具链跨平台，golden-hash diff 由人工 / 独立流程执行

#### Scenario: validate 与主 specs 收敛

- **WHEN** 执行 `openspec validate cross-platform-golden-hash --strict` 并在归档后检查主 `openspec/specs/`
- **THEN** validate 通过，主 specs 仅新增 `cross-platform-determinism/spec.md`，既有 `deterministic-simulation` 等 7 个主 spec 无 MODIFIED 变化

#### Scenario: M7 双平台比对与 CI 门禁归人工（ADR 0002 / CODEBUDDY.md §10）

- **WHEN** 收尾汇总 Windows 与 Debian 两端 `cargo run -q -p w3-core --example golden_hash` 逐帧文本、CI matrix 双平台 `python tools/scripts/verify_all.py` 输出，并复核 `docs/decisions/0002-determinism.md` 复核记录段与 `decision-memo.md` 人工清单
- **THEN** 逐字节 diff 由人工 / 独立流程执行、结论只表述「Windows 与 Debian 12 x86_64 / rustc 1.99.1 逐帧一致」；CI 双平台仍只验证工具链跨平台、不冒充模拟内核跨平台确定性新验证，macOS / ARM64 / 其它 rustc 版本一律「待人工 / 待 VM」、不标通过；`git diff -- .github/` / `-- tools/` 为空（ADR 0002 / `CODEBUDDY.md §2 / §4 / §5 / §10` / §14 第 5 条）
