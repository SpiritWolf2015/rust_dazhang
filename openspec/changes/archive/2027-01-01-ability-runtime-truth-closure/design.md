## 决策

### D1 以「运行时注入 + 本机导出数据端到端核对」消除数值真值 `[待核]`

按 ADR 0004，真值不该冻结进编译期常量；`[待核]` 的正确消法是核实注入链路并以本机合法导出数据核对。业务规则 `R5.3` / `R6`，核实状态 `[已核]`（VM `local_data/` 导出表与 `inject_export` 端到端实测）。

- **ADR 0002 影响**：真值进内容身份（`content_hash` / `defs_hash`），不进权威运行态 / 状态哈希 / 快照；三版本号不变。
- **备选**：① 把倍率 / `ACbc` 真值冻结进编译期常量 → 否，违反 ADR 0004 与 C33 被否方向 R3；② 仅凭 `openwar3` 自述结论升 `[已核]` → 否，不作 WC3 事实来源；③ 保持 `[待核]` 不动 → 否，用户本轮明确要求继续、且属可自查项（CODEBUDDY.md §3 能自查先自查）。
- **架构原则**：冻结输入边界、显式失败不静默降级、只读参考不复制代码。

### D2 完整门禁在 VM Linux 下执行

`verify_all.py` 的 `cargo fmt` / `cargo test` 在 Debian13 VM（cargo 1.101.0）可跑，宿主机无 cargo 不构成门禁未跑的理由；以 `python3 tools/scripts/verify_all.py` 在 VM 给出 `Verification OK`，宿主机只跑 Python 门禁。核实状态 `[已核]`。

- **ADR 0002 影响**：门禁不改权威状态。
- **备选**：① 以宿主机无 cargo 声称门禁受限 → 否，用户本轮明确指出该借口不成立；② 只跑单条 cargo 命令代替完整入口 → 否，验收线要求 `verify_all.py` → `Verification OK`。

### D3 三类文档同步与人工边界

按 §14 第 5 条与 `CODEBUDDY.md §9` 给出三类结论并同步索引；数值真值 `[待核]` 升 `[已核]`，真窗口人工验收 / CI 双平台仍属人工独占。业务规则 `R6`，核实状态 `[取舍]`。

- **ADR 0002 影响**：文档与门禁不进权威状态 / 哈希 / 快照。
- **备选**：① 把真窗口清单标通过 → 否，`CODEBUDDY.md §10` 人工独占；② 追溯改写归档历史件 → 否，按先例零改。

## 架构设计原则对照

- 正确性 / 确定性优先：不触碰 ADR 0002 契约；真值进内容身份而非权威运行态。
- 分层依赖：`w3-content` 解析导出表 → `w3-app` 注入 → `w3-core` 消费，方向单向。
- 只读参考不复制代码：`openwar3`（MIT）只借实现逻辑；`W3AndroidEngine`（AGPLv3）只作补充参考。

## 参考项目对照

本批命中 `docs/references/UPSTREAM.md` 矩阵 T4 / T3，按「参考优先级」以 `openwar3` 为玩法 / 技能语义主参考；业务规则仍以 `WC3-MELEE-RULES.md` 的 `R-x.y` 为唯一权威。

| 结论 | 参考 / 锚 | 借鉴 | 不借鉴 / 边界 |
|---|---|---|---|
| K1 `[已核]` 真值数据 | VM `local_data/tables/Misc/MechanismValues.yaml`（R5.3 7×8 倍率）、`Units/AbilityData.yaml`（`alias: ACbc` → `code: ANbf`） | 运行时注入链路与真值列 | 导出数据留本机、不入库（ADR 0001）；不打印真值、不冻结进编译期常量（ADR 0004） |
| K2 `[取舍]` 上游默认字面量 | `openwar3/src/sim/spells.ts` 的 `d(lvl,5,0.5)` 等编译期默认字面量 | 只作形状旁证 | 不作本项目数值真值来源，不据其自述冒充已验证事实 |
| K3 `[已核]` 注入链路 | `crates/w3-content/src/definitions.rs:1426`（`parse_mechanisms`）、`crates/w3-core/src/melee_mechanisms.rs:797`（`damage_matrix`） | 内容身份与合成中性回落 | 不新增权威运行态字段、不 bump 三版本号 |

文档状态标记按 `CODEBUDDY.md §3`：`[待核]` 只留数值真值需本机导出数据 / 原版客户端核对与真窗口人工验收 / CI 双平台两类；本批消除前一类、后者按人工独占如实登记。

## Open Questions

- 真窗口 `8.x` 人工清单、CI 双平台 `verify_all.py`、双平台 golden hash 逐字节比对、macOS / ARM64 / 其它 rustc 版本确定性一律「待人工 / 待 VM」，AI 不代签。
- 归档历史件中历期 `[待核]` 措辞按先例零改，本批结论以 §15 追加行与附录 R6 末列就地收敛为准。
