# Design

## Context

现状与动机见 `proposal.md` / `## Why`。证据链要点：`crates/w3-export/src/export/assets.rs:87-96` 按 `(listfile)` 归档内原始大小写落盘贴图（`:118,126,138,153` 的 `export_assets` / `selected` 已用小写归一键去重），`crates/w3-export/src/export/mdx.rs:199-211` 的 `normalize_texture_path` 只改分隔符与后缀、保留 MDX 内部 TEXS path 大小写，`crates/w3-export/src/export/gltf.rs:145-161` 的 `split_logical` / `image_uri` 由 `up` 与 `texture_path` 拼出 `<up>textures/<texture_path>`（`:348` 调用点、`:488` `render_gltf`），两路大小写不一致；`crates/w3-content/src/gltf.rs:761-765` 的 `base.join(&uri)` 直读盘，Linux 找不到即 `Err`，`crates/w3-client/src/model_assembly.rs:168-219` 记英文 warn 返回 `None`。VM 上 `crates/w3-client/tests/playable_assets_regression.rs:303` 的 `lan_opening_models_fit_both_content_viewports` panic `no entry found for key`，Windows 同测试通过（`decision-memo.md` C1–C5）。

参考对照报告由 `reference-researcher` 已产出、经 leader 转达（本会话，仓库文件外证据），命中矩阵 **T3**（`docs/references/UPSTREAM.md:108` WC3 数据格式 / 资产管线）为主；**T7 不适用**（`UPSTREAM.md:114` 交叉注记明定 T3 / T4 / T5 MUST NOT 以 `ConcordRTS` 为参考）；不涉 T1 / T2 / T4 / T5 / T6。逐条结论见「## 参考项目对照」。

本 change 为**非玩法 change**：不触及单位 / 建筑 / 技能 / 联机 / 回放行为，不引用 `docs/references/WC3-MELEE-RULES.md` 的规则编号（`openspec/config.yaml:54,60,66,72`、`CODEBUDDY.md §9`）。引用 ADR 0001（资产 / 法律）、ADR 0002（确定性契约）、ADR 0004（冻结坐标与定点单位契约）；ADR 0003 复核点（`docs/decisions/0003-scope.md:81`）不触发——不是导出格式变化、不作自研解析器决定，只修既有导出器的 URI 生成。阶段按 `openspec/config.yaml rules.proposal` 的 P0–P5 口径：P0–P6 已归档，本 change 属路线图之后的离线导出管线补丁型维护（`CODEBUDDY.md §1`）。

> 实现细节归位：spec 只保留可观察行为（SHALL/MUST + WHEN/THEN）；组件名 / 行号锚、索引构造与解析分支、验收命令统一落在 `design.md`（D1 / D2 / D3 / D6）与 `tasks.md`，可核验证据锚落在 `decision-memo.md`「承重约束」。

## Goals / Non-Goals

**Goals:**

- 让导出 glTF 的 `images[].uri` 与实际落盘 PNG 逐段大小写一致，产物自洽，大小写敏感（Debian 12 VM）与不敏感（Windows）两端均可由 `base.join(&uri)` 直读。
- 在 `w3-export` 内以「小写归一贴图逻辑路径 → 真值大小写落盘相对路径」索引完成修复，内容读取层零改动。
- 新增单测含大小写不一致反例与「改坏验红」反向验证；重新导出后两端闭环自测。
- 守住 ADR 0001 零资产边界、ADR 0002 确定性契约零影响（三版本号与改动前 HEAD 一致、不 bump，golden hash 与改动前 HEAD 基线逐字节一致且不重取，核对锚 `crates/w3-core/src/snapshot.rs:159-160` / `crates/w3-core/examples/golden_hash.rs:950-953`）、只读参考不复制代码。

**Non-Goals:**

- 不改贴图落盘路径大小写、不改 `config.toml` / `config.toml.example`、不改 `crates/w3-content/`（含 `base.join(&uri)` 与 `cache.get`）、不改 `crates/w3-client/` / `crates/w3-core/` / CI / 根配置。
- 不做运行时大小写不敏感查找、不做旧产物兼容迁移脚本、不 bump 三版本号、不重取 golden hash、不新增权威状态字段。
- 不顺带收口 `docs/references/UPSTREAM.md:61` 陈旧锚（用户拍板「范围：仅修复」，登记为待确认项 / 后续独立 change）。
- 不引入 Godot / GDScript / `@gltf-transform/core` / Node 工具链或任何新第三方依赖；派生 JSON / PNG / glTF / 音效不入库。

## Decisions

> 每个决策列被否备选（alternatives considered）并关联 ADR 0002。统一口径：导出器是**离线工具**，产物是磁盘字节，不进权威状态 / FNV-1a 状态哈希 / 由 `SNAPSHOT_VERSION` 定义的快照；本 change 改变的「跨平台确定性」仅指**离线产物在大小写敏感与不敏感文件系统上都能被内容层直读**这一资产路径可移植性，MUST NOT 据本 change 声称 ADR 0002 的模拟内核跨平台确定性已达成（该文复核记录中 macOS / 其它 CPU 架构 / 其它 rustc 版本仍属待验证项）。三版本号与改动前 HEAD 一致、不 bump，golden hash 与改动前 HEAD 基线逐字节一致、不重取（当前 HEAD 真值核对锚 `crates/w3-core/src/snapshot.rs:159-160`、`crates/w3-net/src/packet.rs:97`、`crates/w3-core/examples/golden_hash.rs:950-953`、`crates/w3-core/tests/determinism.rs:1130-1131`，仅作核对、不写成易过时锁定值；主 spec `:66-78` 为归档历史快照、按 P2 不收口），由 `tasks.md` 第 3 组确定性回归前后比对锁定。

### D1 导出时同源：小写归一索引 + `image_uri` 解析真值大小写

**决定**：在 `export_assets` 编排（`crates/w3-export/src/export/assets.rs:118,126,153`）里，由已选贴图逻辑名构造「小写归一贴图逻辑路径 → 真值大小写落盘相对路径」索引（键只用于比较 / 去重，值保留 `(listfile)` 原始大小写），只覆盖贴图类；把该索引作为只读输入传入 `render_gltf`（`crates/w3-export/src/export/gltf.rs:488`），`image_uri`（`:159`）在 `:348` 调用点先把 `mat.texture_path` 小写归一查索引、命中后用真值大小写相对路径拼 `<up>textures/<resolved>`；`split_logical` 的 `..` 上溯形态不变。落盘路径生成（`assets.rs:87-96`）保持不变。

**备选（alternatives considered）**：① 运行时大小写不敏感查找（改 `w3-content::load_gltf`，兼容旧产物但掩盖产物不一致、与参考项目「URI 与落盘同源」口径相反，用户 P1 否决）；② 两者都做（跨 `w3-export` 与 `w3-content` 两 crate、回归面更大，用户 P1 否决）；④ 把贴图落盘路径统一小写化（破坏 `config.toml` 大小写敏感路径且丢失 `(listfile)` 真值，用户 P1 否决，且与 `assets.rs:87-96` 注释冲突）；⑤ 在 `mdx.rs::normalize_texture_path` 内硬编码目录首字母大写（把格式语义写死进解析器、不可泛化、违 OCP，否决）。

**ADR 0002 / 跨平台确定性**：索引与 URI 只在离线导出期存在，不进权威状态 / 状态哈希 / 快照；`content_hash()` 基于结构字段值、冻结定义值不变（ADR 0004 的 `f64` 坐标 / 定点单位契约不受影响），故三版本号与 golden hash 不变。跨平台效果：Windows（大小写不敏感）与 Debian 12 VM（大小写敏感）读到同一套大小写自洽 URI，消除 `os error 2`；`base.join(&uri)` 仍是内容层唯一读取路径、不引入按平台分支的行为。

**架构原则 / 分层依赖**（`openspec/config.yaml:42-48`）：SRP —— 产物自洽是导出器的职责，内容读取层保持「按 URI 直读」单一职责；DIP / 分层 —— `w3-core` MUST NOT 反向依赖 `w3-export` / `w3-content`，索引以只读参数由编排层注入 `render_gltf`，不产生反向依赖边；ISP / CARP —— 索引是导出期的小结构、以组合传递而非塞入全局状态；索引命中与未命中的三类口径由 D2 承接（含无源贴图有限例外）。

### D2 索引命中解析真值、无源贴图有限例外、实现缺陷仍显式失败（三类口径）

**决定**（用户 2026-12-09 拍板「有限例外（推荐）」后的口径翻转，`decision-memo.md` P5）：`texture_path` 小写归一后分三类 —— ① **大小写失配（索引命中）**：MUST 用真值大小写相对路径拼 `<up>textures/<resolved>`；② **无源贴图（索引未命中且 4 个 MPQ 的 `(listfile)` 核实无对应 `.blp` / `.tga` 可导出）**：SHALL 保留原 URI、输出英文 warn 登记该无源路径（不冒充已解析、不静默降级），导出继续 —— `godot_warcraft3/tools/asset-convert/src/asset-audit.js:130-134` 的 `generated_dependency` 类「MDX 引用了本机导出管线无法产出的贴图」即此类，去重仅 `replaceabletextures/undergroundtree/undertree.png` ×27 与 `//guldan/drive1/projects/war3/artinprogress/sharedmaps/allen/fx/star5tga.png` ×2（VM 命令输出锚见 `decision-memo.md` C15）；③ **未预期的未命中（实现缺陷，如索引有对应项却查不到）**：仍 MUST 按 `CODEBUDDY.md §5` 以英文错误文本与非零退出显式失败、不写出容错 `images[].uri`、不回退到未解析路径、不把本机绝对路径拼进日志。英文 warn 属结构化 `key=value` 工具输出（`CODEBUDDY.md §3`），只登记无源路径、不写本机导出目录 / `config.toml` 路径；单测覆盖三类（`tasks.md` 1.3 / 1.5）。全量导出口径由 `exported=15972 failed=30` 回到 `exported=16001 failed=1`（唯一失败为已知 `GhoulWarcry1.wav` adpcm 缺陷、`UPSTREAM.md:71`）。

**备选（alternatives considered）**：① **维持严格口径**（旧 D2：索引未命中一律显式失败，接受 `exported=15972 failed=30`、把 29 条登记已知限制）—— 用户 2026-12-09 否决：27 个 OutlandMushroomTree 模型不再产出、影响其它地图装饰物，且把 `generated_dependency` 无源贴图与大小写失配混为一类（VM 全量重导 `/tmp/assets-export-fixed.log` 证据 / C15）；② 照抄 `repair-gltf-uris.mjs:82-84`「PNG 不存在仍写 uri」的一般化容错（否决：不核实 `(listfile)`、不输出英文 warn 登记、不区分实现缺陷，违 `CODEBUDDY.md §5`、掩盖产物不一致；本决定只**有限借鉴**其「无源贴图仍写 URI」形态，见「## 参考项目对照」结论 4 的口径翻转登记）；③ 运行时忽略缺失贴图回退顶点色（否决：表现层静默降级、掩盖导出缺陷，且 `crates/w3-client/src/model_assembly.rs:168-219` 已只记 warn 返回 `None`，不是修复点）；④ 在内容层做二次大小写不敏感查找兜底（否决：跨层且掩盖产物不一致，用户 P1 已否）。

**ADR 0002 / 跨平台确定性**：**影响不变** —— 索引 / URI / 英文 warn / 错误文本均属离线导出期工具输出，不进权威状态 / FNV-1a 状态哈希 / 由 `SNAPSHOT_VERSION` 定义的快照，不新增权威状态字段，`content_hash()` 字段集与三版本号 / golden hash 不变（ADR 0004 冻结坐标契约不受影响）。无源贴图在大小写敏感与不敏感两端同按 `(listfile)` 核实结果保留原 URI 并登记 warn，不产生「Windows 可读、Linux 缺图」的新平台分歧；其余大小写失配已全部解析为真值大小写（试探 `/tmp/case-probe.log` / `/tmp/case-probe2.log`），与 ADR 0002 确定性纪律一致但不新增哈希字段。MUST NOT 据本 change 声称 ADR 0002 模拟内核跨平台确定性新结论。

**架构原则 / 分层依赖**：守住 `openspec/config.yaml:45` 的「显式失败不静默降级」硬红线与唯一状态所有者 —— 例外仅对 `(listfile)` 核实无源这一类开放且 MUST 英文 warn 登记（不冒充已解析、不静默降级），实现缺陷仍在导出器内以非零退出终止、不扩散到 `w3-content` / `w3-client`；`w3-core` 零依赖边界不变（D1 的只读索引注入不产生反向依赖边）。

### D3 范围仅修复：不改落盘大小写 / `config.toml` / `w3-content`

**决定**：本 change 只改 `crates/w3-export/` 与其测试；贴图落盘路径大小写、`config.toml` / `config.toml.example:1-59`、`crates/w3-content/src/gltf.rs:761-765` 的 `base.join(&uri)` 与 `crates/w3-client/src/model_assembly.rs:168-219` 一律零改动。用户拍板「范围：仅修复（推荐）」，代价由「已有导出产物重新导出」吸收。

**备选（alternatives considered）**：③ 顺带收口 `UPSTREAM.md:61` 陈旧锚（用户 P2 否决：引入 `docs-owner` 第二 owner、扩范围）；⑥ 更新 `config.toml.example` 的大小写不敏感注释（否决：该文件现为自研导出器 `local_data/` YAML 模型、与本缺陷无关，属后续独立 change）；⑦ 为兼容旧产物加迁移脚本（否决：超出「仅修复」边界、跨内容层，且 P1 已拍板代价为重新导出）。

**ADR 0002 / 跨平台确定性**：`config.toml` 保持 gitignored、本机路径不进日志 / 权威状态 / 哈希 / 快照（ADR 0001 / `CODEBUDDY.md §2` §3）；内容层不改意味着冻结输入边界与 `content_hash()` 字段集不变，确定性契约零影响。

**架构原则 / 分层依赖**：SRP / ISP —— 一个 change 只动一个 crate 的一个职责，不把文档收口、配置模板、运行时查找混进同一改动；`w3-core` 不反向依赖上层、`w3-content` 不依赖 `w3-export` 的分层不变（`openspec/config.yaml:44-46`）；中文注释 / 英文错误信息、rustfmt 与跨平台脚本约定不因本 change 放宽。

### D4 owner 归属如实登记与「一个 change 一个 owner」

**决定（如实登记，不臆造已确认归属）**：`CODEBUDDY.md §9` owner 表中 `content-owner` 可写范围仅 `crates/w3-content/`，`asset-pipeline` 只有只读 upstream tools，`sim-owner` / `client-owner` / `net-owner` 各有其明示边界，**`w3-export` 不在任何 owner 明文可写范围内**；历史 `openspec/changes/archive/2026-12-03-native-mpq-yaml-export/tasks.md` 第 2 / 5 / 6 组却含大量 `w3-export` 任务（B1 新建 crate、B4 BLP→PNG / MDX→glTF / 音效、B5 收口），构成归属缺口（`decision-memo.md` C10）。建议方案：由 `content-owner` 承接并同步其 agent 定义的可写范围至 `crates/w3-export/`，或由用户拍板指定单一 owner；**同步 `.codebuddy/agents/` 定义不在本 change 可写范围**（用户明确禁止改 agent 定义 / 根配置），登记为待确认项、由用户 / leader 在 apply 前拍板。

**备选（alternatives considered）**：① 由 `asset-pipeline` 承接（否决：职责为跑上游 dev-setup / 验证导出 / 记录 schema 变化、只读上游仓库与本机产物，无 `crates/` 写权限）；② 由 `sim-owner` 承接（否决：明示仅 `crates/w3-core/`，守 ADR 0002，与离线导出器无关）；③ 由 `client-owner` 承接（否决：明示 `crates/w3-client/` / `crates/w3-render/`，本 change 不改客户端）；④ 由 `spec-steward` 自行改 `.codebuddy/agents/` 定义补齐归属（否决：超出本会话可写范围，用户明确禁止）；⑤ 多 owner 并行承接（否决：`CODEBUDDY.md §8`「一个 change 一个 owner，配一个只读 critic」）。

**「一个 change 一个 owner」如何满足**：本 change 的实现面全部落在 `crates/w3-export/` 一个 crate 内（D3），tasks 不写跨 owner 混合作业、不写多 owner 批次；待用户拍板后由**单一 owner** 执行 `/opsx:apply`，配一个只读 `critic` 做代码门，符合 `CODEBUDDY.md §8` / §9。成文期不指定 owner、不回填批准记录。

**ADR 0002 / 跨平台确定性**：owner 边界是协作约定、不改代码与依赖图，不进权威状态 / 哈希 / 快照；若后续同步 agent 定义，属治理文件变更，仍不影响 ADR 0002 的冻结输入边界与 `w3-core` 零依赖。

**架构原则 / 分层依赖**：归属清晰是 SRP 在协作层的映射；不改分层依赖图、不引入新 crate 或新依赖（`openspec/config.yaml:42-48`）。

### D5 参考对照按矩阵 T3 主命中、T7 不适用

**决定**：MDX→glTF 贴图 URI 属离线格式转换 / 资产管线，命中 T3（`UPSTREAM.md:108` 已列「MDX 骨骼 / 蒙皮、BLP、粒子 PE2、挂点拼装、三车道分工」）；T7 不适用（`UPSTREAM.md:114` 明定 T3 / T4 / T5 MUST NOT 以 `ConcordRTS` 为参考，其「软件回退 / 显式失败」限于 D3D11 呈现与设备恢复 `ConcordRTS/API.md:957,961,991,1007` / `README.md:53,66,75`）；T4（AGPLv3 `WarsmashModEngine` 玩法语义）、T5（运行时场景装配 / HUD）、T1 / T2 / T6 均不命中。逐条见「## 参考项目对照」。

**备选（alternatives considered）**：① 判 T7 命中（否决：交叉注记、`ConcordRTS` 为 RA2/YR 引擎，其 RA2/YR 专属格式与规则不作 WC3 事实来源）；② 判 T4 命中并引入 `WarsmashModEngine` 语义（否决：本 change 不写 JASS / 玩法语义，AGPLv3 只借鉴语义、不复制代码）；③ 跳过参考对照（否决：`UPSTREAM.md:118-122` 触发时机、`openspec/config.yaml rules.design` 硬要求）。

**ADR 0002 / 跨平台确定性**：只读参考、不复制代码、不引入依赖，产物与依赖图不受影响；`godot_warcraft3`（MIT）与 `ADR 0001:49` 单向兼容一致，无需 ADR 0001 复核点重评。

**架构原则 / 分层依赖**：守住 `openspec/config.yaml:46`「只读参考不复制代码」硬红线；不引入 Godot / Node 工具链，分层依赖图零变化。

### D6 产物重新导出与两端闭环验收（BREAKING 仅产物）

**决定**：用户 P1 拍板的代价「已有 VM / 本机导出产物需重新导出」由 `tasks.md` 第 2 组承接：两端各重新导出，抽查 `images[].uri` 与落盘 PNG 清单逐段大小写一致，跑 `cargo test -p w3-client --test playable_assets_regression -- --nocapture` 与 `python tools/verify_all.py`；全量导出实测口径（`exported=16001 failed=1`、唯一失败 `Units\Undead\Ghoul\GhoulWarcry1.wav: adpcm initial sample truncated` 属 `UPSTREAM.md:71` 已知格式缺陷、按 `CODEBUDDY.md §5` 显式非零退出）与 `git status --short` 干净作为完成判据；BREAKING 只指导出产物，不改运行时 API、不 bump 三版本号。

**备选（alternatives considered）**：① 提供原地改写旧 glTF URI 的迁移脚本（否决：等价「运行时 / 产物侧容错修补」，超出「仅修复」范围且会掩盖未重新导出的产物）；② bump `SNAPSHOT_VERSION` 或重取 golden hash 以标记产物变化（否决：导出产物不是权威状态、不进快照 / 哈希，`CODEBUDDY.md §5` 与 ADR 0002 不允许无权威状态变化的版本 bump）；③ 只在 VM 单端验收（否决：D3 与 spec 要求大小写敏感 / 不敏感两端闭环，Windows 端须复核不回归）。

**ADR 0002 / 跨平台确定性**：两端验收是 ADR 0002 复核记录「Windows 与 Debian 12 x86_64 离线 golden hash 逐字节比对」方法论在**资产路径层**的应用，MUST NOT 把它冒充模拟内核跨平台确定性新结论；重新导出不改冻结定义值、不改三版本号、不改 golden hash。

**架构原则 / 分层依赖**：验收命令覆盖导出器 → 内容层 → 客户端回归的只读消费链，不改任何依赖边；产物留在 git 排除的 `local_data/`，守住 ADR 0001 零资产边界（`openspec/config.yaml:44-46`）。

## 参考项目对照

> 报告由 `reference-researcher` 已产出、经 leader 转达（本会话，仓库文件外证据），在写本 `design.md` 之前完成；矩阵命中 **T3**（`docs/references/UPSTREAM.md:108`）、**T7 不适用**（`:114`）。锚按 `UPSTREAM.md:119` 指向矩阵条目或参考项目内可核验路径，固定提交见 `UPSTREAM.md:12`（`godot_warcraft3` `18b7a70`）。五项目只读、不复制代码（ADR 0001、`openspec/config.yaml:62-67`）。

1. **结论 1 —— URI 与落盘同源**。项目：`godot_warcraft3`（MIT）。路径：`tools/asset-convert/src/mdx-gltf.js:47-58`（`resolveTexturePng(...)` → `uriFromModelToPng(gltfLogical, resolved.pngLogical)` → `.setURI(uri)`）、`:40-42`（方案 B 外链 URI 注释）。借鉴：URI 由已解析的实际落盘 PNG 逻辑路径生成，作为 D1 索引解析方向的语义依据。不借鉴：`@gltf-transform/core` / Godot / GDScript 实现（矩阵 T3 边界「Godot / GDScript 与 C# 桥接实现不复制」、`UPSTREAM.md:108`），MIT 与 GPLv3 兼容但不复制代码（`ADR 0001:49`）。锚：`docs/references/UPSTREAM.md:108,119`；`godot_warcraft3/tools/asset-convert/src/mdx-gltf.js:47-58,40-42`；`decision-memo.md` C8 / C9。
2. **结论 2 —— 比较环节小写归一、落盘段保留真值大小写**。项目：`godot_warcraft3`（MIT）。路径：`tools/asset-convert/src/paths.js:131-157`（`:133` 公共前缀按不敏感匹配、下行段保留 `pngLogical` 原大小写；`:146` `.toLowerCase()` 比较；`:150-152` ups + 下行段）、`:4-9`（`normalizeLogicalPath` 不改大小写）、`:32-38`（`blpLogicalToPng` 只换后缀）、`:20-22`（`nocase: true`）。借鉴：「小写键索引 → 真值大小写值」口径与只改后缀 / 分隔符的归一规则，对应 D1 索引构造与 `crates/w3-export/src/export/mdx.rs:199-211` 现状。不借鉴：其 `..` 上溯形态不作本项目布局事实来源（本项目 `split_logical` 自己决定 `..` 数量）；不复制 Node 实现（T3 边界 / MIT 只借口径）。锚：`docs/references/UPSTREAM.md:108,119`；`godot_warcraft3/tools/asset-convert/src/paths.js:4-9,20-22,32-38,131-157`；`decision-memo.md` C3 / C8。
3. **结论 3 —— 核对 `UPSTREAM.md:61` 的「小写键索引 → 真值大小写」口径**。项目：`godot_warcraft3`（MIT）。路径：`tools/asset-convert/src/mdx-materials.js:36-47`（`:42` 小写比较、`:44` 取磁盘真实名字）、`:75-76,104-106`；`tools/mpq-extract/src/detect.js:14,27,32`（「case-insensitive filename match」、`byLower` 索引保留 `entry.name`）；`tools/mpq-extract/src/extract.js:98-99,125,130`。借鉴：口径与 `UPSTREAM.md:61` 一致，佐证 D1 不是新发明。不借鉴：Node `detect.js` / `extract.js` 的 MPQ 枚举实现（本项目自研导出器、不复制代码）。**如实登记**：`UPSTREAM.md:61` 括注「已写入 `config.toml.example` 注释」已陈旧（`config.toml.example:1-59` 现为自研导出器 `local_data/` YAML 模型），按用户 P2 仅登记、不改文档（D3 / 待确认项）。锚：`docs/references/UPSTREAM.md:61,119`；`config.toml.example:1-12`；上列参考项目内路径；`decision-memo.md` C11。
4. **结论 4 —— 输出目录镜像逻辑路径大小写、URI 一致性可审计（口径翻转）**。项目：`godot_warcraft3`（MIT）。路径：`docs/data/WC3_ASSET_PATHS.md:7`（路径结构与逻辑路径相同、扩展名不同）、`:10`（`Buildings/` 与 `buildings/` 并存、「以 manifest.json 中的键为准」）、`:41,127,372`；`docs/data/PIPELINE.md:50-52,90,93`；`tools/asset-convert/src/asset-audit.js:130-134`（`index.has(logical.toLowerCase())`，不符报 `generated_dependency`；VM 全量重导 29 条 `texture path not found in texture index` 去重 2 路径即此类「MDX 引用了本机导出管线无法产出的贴图」，与大小写失配是两个不同问题）；`tools/asset-convert/scripts/repair-gltf-uris.mjs:46-90`（用 `uriFromModelToPng` 补 `images[].uri`）、`:82-84`（PNG 不存在仍写 uri）。借鉴：URI 一致性可审计（D6 抽查清单）、落盘目录镜像逻辑路径（D3 不改落盘大小写）；**有限借鉴其「无源贴图仍写 URI」的形态，但限定于 4 个 MPQ 的 `(listfile)` 核实无对应 `.blp` / `.tga` 可导出、且 MUST 输出英文 warn 登记、不冒充已解析、不静默降级；不是容错写 URI 的一般化**（D2 三类口径，实现缺陷仍按 §5 显式失败）。**口径翻转如实登记（critic 清单 10②）**：本条原写「明确不借鉴 `repair-gltf-uris.mjs:82-84`「PNG 不存在仍写 uri」的容错（违 `CODEBUDDY.md §5` 显式失败不静默降级）」，经用户 2026-12-09 拍板「有限例外（推荐）」后翻转，**不是沿用旧否决**；被否的「维持严格口径」见 D2 备选① 与 `decision-memo.md` P5 / 被否方向台账。不借鉴：Godot AssetProvider 实现与不核实无源的一般化容错；派生 JSON / PNG 不入库（ADR 0001 / `CODEBUDDY.md §6`、`UPSTREAM.md:92`）；许可证 MIT 与 GPLv3 兼容但只借形态与口径、不复制代码（`ADR 0001:49`）。锚：`docs/references/UPSTREAM.md:108,119,92`；上列参考项目内路径（固定提交 `UPSTREAM.md:12`）；VM `/tmp/assets-export-fixed.log` 与 4 个 MPQ `--list` 命令输出（仓库文件外证据 / 人工确认项，本会话 leader 转达）；`decision-memo.md` C9 / C15 / P5 / 方向 E。
5. **参考缺口（如实登记，不臆造）**：五个参考项目均无「Rust 自研导出器在大小写敏感文件系统上 URI 与落盘 PNG 大小写不一致」的直接答案——参考项目走 Node / Godot 运行时 AssetProvider，非 `base.join(&uri)` 直读盘；「生成时归一 vs 运行时不敏感查找」已由用户 P1 拍板为前者，不自行补答案（`UPSTREAM.md:122`）；`UPSTREAM.md:61` 落地锚陈旧是否由 `docs-owner` 收口需后续独立 change（待确认项）。锚：`docs/references/UPSTREAM.md:118-122`；`decision-memo.md` 待确认项 / 方向 C。
6. **许可证与边界小结**：仅触及 `godot_warcraft3`（MIT，只借口径与结构、不复制实现，`ADR 0001:49`）；未触及 AGPLv3 `WarsmashModEngine`（T4 未命中、无需 ADR 0001 复核点重评，`UPSTREAM.md:53,96,109`）、`vera20k` Section 7 未进入（`UPSTREAM.md:11,50`）、未以 `ConcordRTS`（GPL-3.0-only）作参考（`UPSTREAM.md:114`）；`WarsmashModEngine` 仅借鉴语义、禁止复制代码为 `openspec/config.yaml rules.design` 硬要求。锚：`docs/references/UPSTREAM.md:11-15,53,96,109,114`；`ADR 0001:49`；`openspec/config.yaml:62-67`。

## Risks / Trade-offs

- [Risk] 已有 VM / 本机导出产物大小写不自洽，直接使用旧产物仍会失败 → Mitigation：用户 P1 已拍板代价为重新导出；`tasks.md` 第 2 组两端各重新导出并抽查 URI 清单，BREAKING 仅在产物层面、不涉运行时 API。
- [Risk] 索引覆盖不全（遗漏贴图类 / 大小写归一漏段）产生新的未命中 → Mitigation：D2 三类口径（无源贴图须 `(listfile)` 核实 + 英文 warn 登记、实现缺陷仍显式失败）+ 单测负例（`tasks.md` 1.3 / 1.5），不静默写容错 URI、不冒充已解析；全量导出 summary 回到 `exported=16001 failed=1` 与无源路径清单去重 2 个样本、样例样本复核（TownHall / Peon / Grunt / AltarOfStorms）。
- [Risk] 误把「两端闭环」当作 ADR 0002 模拟内核跨平台确定性已达成 → Mitigation：D6 与 Decisions 导语明确限定为资产路径可移植性；三版本号不 bump / golden hash 与改动前 HEAD 基线一致且不重取由 `tasks.md` 3.1 逐字节前后比对回归锁定。
- [Risk] owner 归属未定导致 apply 阶段无可写 owner → Mitigation：D4 如实登记缺口与建议、列入 `decision-memo.md` 待确认项；不在成文期臆造归属、不改 agent 定义。
- [Risk] `UPSTREAM.md:61` 陈旧锚继续误导后续读者 → Mitigation：按 P2 仅登记于参考对照结论 3 / 待确认项，由后续独立 change 收口（`design.md` 不引用玩法规则编号、不冒充玩法 change）。

## Migration Plan

1. 由单一 owner（归属待拍板，D4）在 `crates/w3-export/` 内落地 D1 索引与 D2 三类口径（含无源贴图有限例外）、补单测与反向验证（`tasks.md` 第 1 组）。
2. VM（大小写敏感）与 Windows（大小写不敏感）各重新导出一次产物到 git 排除的 `local_data/`；抽查 `images[].uri` 与落盘清单、跑客户端回归与全量门禁（`tasks.md` 第 2 组）。
3. 完成判据：`cargo test -p w3-core --test determinism` 与 golden hash 基线前后逐字节一致、三版本号与改动前 HEAD 一致且不 bump、golden hash 不重取（核对锚 `crates/w3-core/src/snapshot.rs:159-160` / `crates/w3-net/src/packet.rs:97` / `crates/w3-core/examples/golden_hash.rs:950-953` / `crates/w3-core/tests/determinism.rs:1130-1131`）、`cargo fmt --all -- --check` / `python tools/check_encoding.py` / `python tools/verify_all.py` / `openspec validate export-gltf-texture-case` 通过、本地中文提交（`tasks.md` 第 3 组）。
4. 回滚：改动只在 `w3-export` 的 URI 生成路径，回滚代码后重新导出即恢复旧产物口径；不涉数据库 / 网络协议 / 快照版本，无需 schema 迁移；push / CI 双平台验证与归档归人工（`CODEBUDDY.md §4` / §9），不标通过。

## Open Questions

- **owner 归属**：`w3-export` 不在 `CODEBUDDY.md §9` 任何 owner 明文可写范围内（C10）；由 `content-owner` 承接并同步其 agent 定义可写范围，或由用户拍板指定单一 owner。该未知不改变本 change 的 specs / 方案 / 任务分解（D3 单 crate、D4 单 owner），只影响 `/opsx:apply` 的执行者指派，故可安全延后至 apply 前由用户拍板。
- **`UPSTREAM.md:61` 陈旧锚后续处置**：是否由 `docs-owner` 在后续独立 change 收口，由用户拍板（P2 已决定本 change 不碰）。
