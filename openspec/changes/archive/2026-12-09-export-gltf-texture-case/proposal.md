# Proposal

## Why

自研离线导出器 `w3-export` 生成的 glTF 贴图 URI 与落盘 PNG 相对路径大小写不一致：MDX 内部 TEXS path 为 `textures/buildings/...`，而按 `(listfile)` 归档内真值落盘的是 `textures/Buildings/...`（`crates/w3-export/src/export/mdx.rs:199-211`、`crates/w3-export/src/export/assets.rs:87-96`、`crates/w3-export/src/export/gltf.rs:145-161`）。Windows 大小写不敏感可直读，Debian 12 VM（大小写敏感）上 `crates/w3-content/src/gltf.rs:761-765` 的 `base.join(&uri)` 报 `No such file or directory (os error 2)`，`crates/w3-client/tests/playable_assets_regression.rs:303` 的 `lan_opening_models_fit_both_content_viewports` panic `no entry found for key`（VM 命令输出锚见 `decision-memo.md` C1 / C5）。全量导出已实测、根因已定位，用户 2026-12-09 拍板立项修复导出路径大小写。

## What Changes

- 在 `w3-export` 的 `export_assets` 编排里，由已选贴图逻辑名建立「小写归一贴图逻辑路径 → 真值大小写落盘相对路径」索引（`crates/w3-export/src/export/assets.rs:118,126,153`）。
- `render_gltf` / `image_uri` 用该索引把 `texture_path` 解析到真实大小写路径后生成 URI（`crates/w3-export/src/export/gltf.rs:159,348,488`），产物自洽、内容层零改动。
- 索引未命中按用户 2026-12-09「有限例外（推荐）」拆三类：①大小写失配（索引命中）MUST 解析到真值大小写相对路径；②无源贴图（索引未命中且 4 个 MPQ 的 `(listfile)` 核实无对应 `.blp` / `.tga` 可导出）保留原 URI 并输出英文 warn 登记、不冒充已解析、不静默降级、导出继续，去重仅 2 个路径样本（`decision-memo.md` C15）；③未预期的未命中（实现缺陷，如索引有对应项却查不到）仍按 `CODEBUDDY.md §5` 以英文错误文本与非零退出显式失败。导出口径回到 `exported=16001 failed=1`。
- 新增 `w3-export` 单测：大小写不一致反例（`textures/buildings/...` 对 `textures/Buildings/...`）+ 反向验证（改坏验红），以及重新导出后在大小写敏感 / 不敏感两端闭环自测。
- **BREAKING**（仅导出产物）：已有 VM / 本机导出产物需重新导出（用户拍板代价）；不改运行时 API、不 bump 三版本号、不改 `config.toml` / `config.toml.example`、不改贴图落盘路径大小写、不改 `crates/w3-content/`。
- 不顺带收口 `docs/references/UPSTREAM.md:61` 陈旧锚（登记为待确认项 / 后续独立 change，用户拍板「范围：仅修复」）。

## Capabilities

### New Capabilities

<!-- 无。本 change 只修改既有 `native-asset-export` capability（主 spec `openspec/specs/native-asset-export/spec.md`），不新增近重复 capability。 -->

### Modified Capabilities

- `native-asset-export`: ADDED 三条 requirements ——「glTF 贴图 URI 与落盘 PNG 路径大小写同源」「产物重新导出与两端闭环验收」「贴图 URI 大小写解析回归反向验证（改坏验红）」（标题与主 spec 既有「回归测试反向验证（改坏验红）」区分，避免归档期同名冲突）；既有 7 条 requirement 与 `## Purpose` 一字不动、不被 delta 覆盖。delta 为既有 capability，**不写 `## Purpose`**、delta 顶部不写说明块、不新增凑数的 MODIFIED delta。

## Impact

- **确定性契约零影响（ADR 0002 / ADR 0004）**：只改离线导出器的产物 URI 生成，不进权威状态 / FNV-1a 状态哈希 / 由 `SNAPSHOT_VERSION` 定义的快照；三版本号 `SNAPSHOT_VERSION` / `SIM_VERSION` / `PROTOCOL_VERSION` 与改动前 HEAD 一致、不 bump，golden hash 与改动前 HEAD 基线逐字节一致、不重取，无新增权威状态字段。当前 HEAD 核对值（仅作可打开核对锚、不写成易过时锁定值）：三版本号 19（`crates/w3-core/src/snapshot.rs:159-160`、`crates/w3-net/src/packet.rs:97`）、v19 golden hash `0xe0710a1e0964aeef`（`crates/w3-core/examples/golden_hash.rs:950-953`）、determinism 断言 19 且 34 个 `#[test]`（`crates/w3-core/tests/determinism.rs:1130-1131`）。主 spec `openspec/specs/native-asset-export/spec.md:66-78` 的 17 / `0xdefcd1bb1abd39b1` / 31 passed 是 2026-12-03 归档历史快照（critic R2 已登记为主 spec 与 `openspec/config.yaml:13,59` 的既有漂移），按 P2「仅修复」本 change 不收口主 spec。ADR 0004 冻结的 `f64` 坐标 / 定点单位契约不受影响：贴图 URI 属表现层资产路径，不进冻结定义与 `content_hash()`；三类口径新增的英文 warn 属离线导出期工具输出，同样不进权威状态 / FNV-1a 状态哈希 / 由 `SNAPSHOT_VERSION` 定义的快照，无新增权威状态字段。
- **资产与法律零影响（ADR 0001）**：产物仍落 git 排除的 `local_data/`，派生 PNG / glTF / 音效不入库、不随发行物分发；只读参考 `godot_warcraft3`（MIT）有限借鉴其「无源贴图仍写 URI」形态（限定 `(listfile)` 核实无源 + 英文 warn 登记、不是容错写 URI 的一般化，见 `design.md` 结论 4 口径翻转）、不复制代码（`ADR 0001:49`）；无源贴图原 URI 只作英文 warn 登记、不冒充已解析，派生 PNG / glTF 仍不入库。
- **范围 / 阶段 / ADR**：引用 ADR 0001（资产 / 法律）、ADR 0002（确定性契约）、ADR 0004（冻结坐标与定点单位契约）；ADR 0003 范围不触发复核点（不是导出格式变化、不作自研解析器决定，仅修复既有导出器 URI 生成，见 `docs/decisions/0003-scope.md:81`）。按 `openspec/config.yaml rules.proposal` 的 P0–P5 阶段口径：P0–P6 路线图已全部实施并归档（`CODEBUDDY.md §1`），本 change 属路线图之后的**离线导出管线补丁型维护**，不对应 P0–P5 任一分期、不新增玩法范围；本轮属实施揭示设计问题后按 `CODEBUDDY.md §8` 的规格解锁重审（用户 2026-12-09 拍板「有限例外」），不新增阶段 / ADR 引用。
- **非玩法 change**：不触及单位 / 建筑 / 技能 / 联机 / 回放行为；依据 `openspec/config.yaml:54,60,66,72` 与 `CODEBUDDY.md §9`「WC3 业务规则基线」（`docs/references/WC3-MELEE-RULES.md` 是玩法需求源），不引用 `R-x.y` 规则编号，`decision-memo.md`「## 规则文档同步」写「不适用 + 依据」。
- **代码 / 依赖 / owner**：仅 `crates/w3-export/` 与其测试，无新增第三方依赖、无 `Cargo.lock` / `NOTICE.md` 变化；`crates/w3-core/`、`crates/w3-content/`、`crates/w3-client/`、CI 与根配置零改动。`CODEBUDDY.md §9` owner 表未明文覆盖 `w3-export`，归属缺口如实登记于 `design.md` D4 与 `decision-memo.md` 待确认项，不臆造已确认归属。
