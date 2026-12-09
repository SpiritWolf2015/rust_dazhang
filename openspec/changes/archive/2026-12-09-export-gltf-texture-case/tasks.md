# Tasks

> 分批 1–3，每组自带测试与验证、不把测试集中到最后一组。每条 `- [ ] X.Y` 含验证方式；本轮只成文、不实施代码、不实际打勾。owner 归属缺口见 `design.md` D4 与 `decision-memo.md` 待确认项，apply 由单一 owner 承接（不在本轮臆造）。push / CI 双平台 / 归档归人工，不标通过（`CODEBUDDY.md §4` / §9）。

## 1. 索引构造、URI 解析与单测（`crates/w3-export/`）

- [x] 1.1 在 `export_assets` 编排（`crates/w3-export/src/export/assets.rs:118,126,153`）里由已选贴图逻辑名构造「小写归一贴图逻辑路径 → 真值大小写落盘相对路径」索引：键只用于比较 / 去重，值保留 `(listfile)` 原始大小写，只覆盖贴图类；落盘路径生成（`assets.rs:87-96`）零改动。验证：`cargo test -p w3-export --lib` 索引构造单测通过、`git diff -- crates/w3-export/src/export/assets.rs` 不触及 `write_file` / `logical_to_path` 分支。
- [x] 1.2 把索引作为只读输入传入 `render_gltf`（`crates/w3-export/src/export/gltf.rs:488`），`image_uri`（`:159`）在 `:348` 调用点先把 `mat.texture_path` 小写归一查索引、命中后用真值大小写相对路径拼 `<up>textures/<resolved>`；`split_logical` 的 `..` 上溯形态、`mdx.rs::normalize_texture_path`、贴图落盘路径大小写、`config.toml` / `config.toml.example`、`crates/w3-content/` 一律零改动。验证：`cargo test -p w3-export --lib` 的 URI 解析单测通过、`git diff -- crates/w3-content/ config.toml.example` 为空、`grep -n "image_uri" crates/w3-export/src/export/gltf.rs` 命中解析后路径。
- [x] 1.3 实现三类未命中口径（`CODEBUDDY.md §8` 规格解锁修订 / `design.md` D2 / 用户 2026-12-09「有限例外（推荐）」）：①大小写失配（索引命中）用真值大小写相对路径拼 URI；②无源贴图（索引未命中且 4 个 MPQ 的 `(listfile)` 核实无对应 `.blp` / `.tga` 可导出）保留原 URI、输出英文 warn 登记、不冒充已解析、不静默降级、导出继续；③未预期的未命中（实现缺陷，如索引有对应项却查不到）仍按 `CODEBUDDY.md §5` 英文错误文本、非零退出、不写出容错 `images[].uri`、不把本机绝对路径拼进日志；不照抄 `repair-gltf-uris.mjs:82-84` 的一般化容错写 URI。验证：`cargo test -p w3-export --lib` 无源贴图 warn 负例单测断言 warn 为英文结构化 `key=value` 且登记无源路径、实现缺陷负例单测断言错误为英文且退出非零；无源路径清单去重 2 个样本 `replaceabletextures/undergroundtree/undertree.png` ×27 与 `//guldan/drive1/projects/war3/artinprogress/sharedmaps/allen/fx/star5tga.png` ×2（VM `/tmp/assets-export-fixed.log` 命令输出锚），4 个 MPQ `--list` 核实无对应 `.blp` / `.tga` 可导出；全量 `asset export summary` 回到 `exported=16001 failed=1`；`python tools/check_source_conventions.py` 通过。
- [x] 1.4 新增单测覆盖大小写不一致反例与正向断言：`textures/buildings/...` 对 `textures/Buildings/...`、`textures/units/...` 对 `textures/Units/...`，含 TownHall / Peon / Grunt / AltarOfStorms 样本；断言 URI 与落盘相对路径逐段大小写一致、索引未命中显式失败。验证：`cargo test -p w3-export --lib` 全绿、反例样本与 `docs/references/UPSTREAM.md:108` T3 口径一致、测试不依赖本机真实导出资产（合成 fixture）。
- [x] 1.5 反向验证（改坏验红，`CODEBUDDY.md §5` 形态①）：测试内构造「旧拼接 URI 保留 MDX TEXS 小写而落盘为真值大小写」缺陷态并加元断言防退化，先刻意改坏被测代码验红、修复后验绿，保留命令输出；仅「全绿」不构成验证。验证：缺陷态 `cargo test -p w3-export --lib` 反例元断言必红、修复态全绿，A-B 命令输出留档于本机（不入库）、`decision-memo.md` 如实登记证据。
- [x] 1.6 本组格式与约定自带：新增 Rust 中文模块级注释 / rustdoc、英文错误文本，写完后 `cargo fmt --all`、提交前 `cargo fmt --all -- --check`；无新增第三方依赖与 `Cargo.lock` / `NOTICE.md` 变化。验证：两条 fmt 命令通过、`python tools/check_source_conventions.py` 与 `python tools/check_code_budget.py` 通过（单文件 2000 / 单函数 200、无新增超阈值项）、`git diff -- Cargo.lock NOTICE.md` 为空。

## 2. 重新导出与 VM / Windows 两端闭环自测

- [x] 2.1 VM（Debian 12，大小写敏感）与本机 Windows（大小写不敏感）各重新全量导出一次到 git 排除的 `local_data/`（用户 P1 拍板代价，已有产物不兼容）；记录 `asset export summary` 与产物计数。验证：两端 summary 与全量导出实测口径一致（`exported=16001 failed=1`，唯一失败 `Units\Undead\Ghoul\GhoulWarcry1.wav: adpcm initial sample truncated` 属 `docs/references/UPSTREAM.md:71` 已知格式缺陷、按 `CODEBUDDY.md §5` 显式非零退出）、表 19 张 / 地图 5 个 YAML / 3264 glTF / 6380 PNG / 6357 音频、`git status --short` 干净（资产不入库）。
- [x] 2.2 抽查两端导出 glTF 的 `images[].uri` 与 `local_data/textures/` 落盘清单（TownHall / Peon / Grunt / AltarOfStorms 样本），确认逐段大小写一致、无 `textures/buildings/...` 指向 `textures/Buildings/...` 的残留；不改 `config.toml`。验证：抽查命令输出无大小写失配项、`grep -rn "textures/buildings" local_data/models/` 命中为空（本机产物、不入库）、`git status --short` 干净。
- [x] 2.3 VM 端跑客户端回归：`cargo test -p w3-client --test playable_assets_regression -- --nocapture`，确认 `lan_opening_models_fit_both_content_viewports`（`crates/w3-client/tests/playable_assets_regression.rs:303`）通过。验证：用例通过、无 `no entry found for key` panic、无 `cannot decode ... No such file or directory (os error 2)`、`entity_models` 含 `town-hall` / `peasant` 键；命令输出留档于本机（如 `/tmp/smoke.log` / `/tmp/verify.log`），不写进仓库。
- [x] 2.4 Windows 端跑同一 `playable_assets_regression` 与冒烟，确认修复不引入回归（该端修复前即通过）。验证：用例通过、日志无 `model skipped` 新增项、`git diff -- crates/w3-content/ crates/w3-client/` 为空。

## 3. 完成判据与统一门禁

- [x] 3.1 确定性契约零影响复核（本 change 不改 `w3-core`，仍按 `CODEBUDDY.md §5` 与 `openspec/config.yaml rules.tasks` 回归）：改动前 HEAD 与实施改动后分别跑 `cargo test -p w3-core --test determinism -- --nocapture` 与 `cargo run -p w3-core --example golden_hash` 做前后逐字节比对。验证：determinism 前后结果一致且通过（当前 HEAD 断言 19、共 34 个 `#[test]`，`crates/w3-core/tests/determinism.rs:1130-1131`）、golden hash 基线输出与改动前 HEAD 逐字节一致且不重取（当前 HEAD v19 值 `0xe0710a1e0964aeef`，`crates/w3-core/examples/golden_hash.rs:950-953`；`0xdefcd1bb1abd39b1` 为 v18 已失效旧值）、`SNAPSHOT_VERSION` / `SIM_VERSION` / `PROTOCOL_VERSION` 与改动前 HEAD 相同且不 bump（当前 HEAD 均 19，`crates/w3-core/src/snapshot.rs:159-160` / `crates/w3-net/src/packet.rs:97`）、`git diff -- crates/w3-core/` 为空、无新增权威状态字段进入 FNV-1a 状态哈希或由 `SNAPSHOT_VERSION` 定义的快照；以上真值仅作核对锚、不写成易过时锁定值。
- [x] 3.2 编码 / 格式 / 源码约定复核：`python tools/check_encoding.py`、`cargo fmt --all -- --check`、`python tools/check_source_conventions.py`、`python tools/check_code_budget.py`。验证：四条命令全通过、文件 UTF-8 无 BOM / LF / 末尾换行 / 无行尾空格、日志与错误信息英文。
- [x] 3.3 统一门禁与本地提交：`python tools/verify_all.py`（内含 `openspec validate export-gltf-texture-case`、`openspec validate --all`、资产扫描、决策纪要 / 规格门 / 规则文档同步结构门禁）、`python tools/verify_all.py --fingerprint export-gltf-texture-case` 输出四件套指纹供规格门人拍板后回填核对。验证：`Verification OK`、`openspec validate export-gltf-texture-case` 通过、`git log -1 --oneline` 描述为中文（Conventional Commits 英文 type 前缀）；成文期 `status: pending` 的 fail-closed 信号由人拍板后消除，不为凑绿改状态、不 self-approve。

## Workflow follow-up

- 规格门由 `critic` 出报告、由人拍板后回填 `decision-memo.md`「## 规格门」的 `status` / 指纹 / `approved_by` / `date`，此后规格锁定。
- 人工 push、CI 在 Windows / Linux 双平台门禁、`/opsx:archive` 与本 change 归档均归人工，本轮不标通过。
