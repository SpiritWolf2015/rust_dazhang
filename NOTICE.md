# NOTICE — rust_dazhang

本文件记录本项目的版权、许可证与上游致谢。**本仓库不包含任何暴雪游戏资产**（见 `README.md` 免责声明与 [ADR 0001](docs/decisions/0001-license.md)）。

## 本项目

- 版权：Copyright (C) 2026 rust_dazhang contributors
- 许可证：GNU General Public License v3.0（见 `LICENSE`）
- 本项目为独立从零编写，**未复制任何上游仓库的源文件**；按用户 2026-12-26 拍板，允许以 `openwar3`（MIT）实现逻辑为参照用 Rust 重写等价功能并在此登记（见 ADR 0001 同日复核记录）。

## 上游参考项目

下表五个项目用于设计借鉴与格式规格；其源文件不进入本仓库、也不作为 git 子模块引入（`openwar3` 的 MIT 实现逻辑按用户 2026-12-26 拍板允许用 Rust 重写，见下）。

| 项目 | 许可证 / 版权 | 借鉴内容 | 本地参考路径 |
|---|---|---|---|
| `vera20k` | GPLv3 + Section 7 附加条款；Copyright © 2026 Halvor Nikolai Rusten and VERA20K contributors | 确定性 lockstep、定点数、命令队列、全状态哈希、UDP 可靠层与 relay 架构、crate 拆分与依赖纪律 | `C:/open_rts/vera20k` |
| `godot_warcraft3` | MIT；Copyright (c) 2026 李维民 | WC3 MPQ / SLK / BLP / MDX / W3X 格式规格、资产三车道与"工具入库、资产留本机"合规模型；P1 起读取其本机导出 JSON | `C:/open_rts/godot_warcraft3` |
| `rts_kernel_cs` | MIT；Copyright (c) 2026 李维民 | 模拟内核 API 契约、唯一状态所有者、帧阶段顺序、命令稳定排序、快照与状态哈希设计 | `C:/open_rts/rts_kernel_cs` |
| `W3AndroidEngine` | AGPLv3；`README.md:14` 标注 AGPL-3.0、`README.md:351-353` Credits 段致谢 Retera 的 Warsmash 引擎，根目录 `LICENSE` 为 AGPLv3 全文 | Java 17 / LibGDX 的「Warsmash Reforged」（`WarsmashModEngine` 下游分支）：JASS2 解释器与文法、FDF / 界面解析、CASC / MPQ 数据源、对象数据与技能行为结构、相机 / 场景 / UI 格式、Android / 桌面启动器（只读补充参考，不复制代码） | `D:/gzcData/learn/projects/rust/open_rts/W3AndroidEngine` |
| `openwar3` | MIT（Copyright (c) 2026 OpenWar3，见其 `LICENSE` 与 `README.md` Legal 段） | **参考优先级高于 `W3AndroidEngine`**：WC3 玩法 / 技能语义主参考（`SPELL_HANDLERS` / `useSpecific` / 条件逻辑 / AI 施法，这段时间技能功能模块的设计来源）；WC3 引擎复刻工程实践：运行时读取合法客户端的 VFS / CASC-MPQ 双挂载与多版本兼容、跨平台桌面交付、联机 host 权威与多人重连 / relay 房间、回放收集与状态校验、不作弊 AI、命令卡热键与 observer HUD、子系统文档化取证方法（MIT，与 GPLv3 单向兼容；按用户 2026-12-26 拍板允许以其实现逻辑为参照用 Rust 重写等价功能、保留 MIT 版权与许可声明并在此登记；不作 WC3 业务规则 / 数值事实来源） | `C:/open_rts/openwar3` |

固定参考的提交与各自用途详见 [`docs/references/UPSTREAM.md`](docs/references/UPSTREAM.md)。

MIT 条款要求保留版权与许可声明；`W3AndroidEngine` 为 AGPLv3，与本项目 GPLv3 组合有条件，未经 ADR 0001 复核不得引入其代码（准入复核见 `docs/references/UPSTREAM.md`「2027-01-01 上游替换复核」）。按用户 2027-01-01 拍板，`openwar3` 参考优先级高于 `W3AndroidEngine`，玩法 / 技能语义以 `openwar3` 为主参考。若将来引入其中任一项目的代码片段，须在对应文件保留其原始版权头，并在此处登记来源与许可证。`openwar3` 为 MIT，与本项目 GPLv3 单向兼容：按用户 2026-12-26 拍板允许以其 `SPELL_HANDLERS` / `KNOWN_ABILITIES` / AI 等实现逻辑为参照**用 Rust 重写等价功能**、不复制 TypeScript 源文件、不引入依赖或子模块，并保留其 MIT 版权与许可声明；其仓库零暴雪资产、游戏文件只在本机读取且不上传其仓库零暴雪资产、游戏文件只在本机读取且不上传（见 `docs/references/UPSTREAM.md`「2026-12-18 准入复核」）。

## 第三方 crate 依赖（P3 w3-render）

P3 新增 `crates/w3-render`（wgpu 3D 渲染层）引入以下 crates.io 依赖；许可证结论已逐一核对各 crate 的 `Cargo.toml`：

| crate | 版本 | 许可证 |
|---|---|---|
| `wgpu` | 30.0.1 | MIT OR Apache-2.0 |
| `winit` | 0.30.13 | Apache-2.0 |
| `glam` | 0.29.3 | MIT OR Apache-2.0 |
| `bytemuck` | 1.25.0 | Zlib OR Apache-2.0 OR MIT |
| `serde` / `serde_json` | 1.0.229 / 1.0.154 | MIT OR Apache-2.0 |
| `thiserror` | 2.0.18 | MIT OR Apache-2.0 |
| `log` | 0.4.35 | MIT OR Apache-2.0 |
| `naga`（`wgpu` 传递依赖） | 30.0.1 | MIT OR Apache-2.0 |

- 上述均为 MIT / Apache-2.0 / Zlib 宽松许可，与本项目 GPLv3 兼容；均为 crates.io 依赖，版本由 `Cargo.lock` 锁定，**未复制任何上游源码进仓库**，沿用「本项目为独立从零编写」的声明。
- `winit` 在本项目禁用默认 wayland / x11 features（本机离线缓存缺 `ab_glyph`），仅启用 `rwh_06`；不影响许可证结论。
- 其余传递依赖未逐一核验，`Cargo.lock` 为依赖图权威清单。
- `W3AndroidEngine`（AGPLv3）仍仅为只读补充参考，**未引入其代码**。
- 资产边界不变：导出 JSON / PNG / GLB 等资产留在本机，绝不入库（见 [ADR 0001](docs/decisions/0001-license.md)）。

## 第三方 crate 依赖（P4 / protobuf-payload）

[ADR 0005](docs/decisions/0005-protobuf-payload.md) 与 `protobuf-payload` change 把 `W3N1` 包的 payload 层改用 Protocol Buffers，新增以下 crates.io 依赖；许可证结论已逐一核对各 crate 的 `Cargo.toml`：

| crate | 版本 | 许可证 |
|---|---|---|
| `prost` | 0.13.5 | Apache-2.0 |
| `prost-build`（build-dependency） | 0.13.5 | Apache-2.0 |
| `prost-derive` / `prost-types`（传递依赖） | 0.13.5 | Apache-2.0 |
| `prettyplease` / `petgraph` / `multimap` / `heck` / `itertools` / `tempfile` / `regex`（`prost-build` 传递依赖） | 见 `Cargo.lock` | MIT OR Apache-2.0 |

- 上述均为 Apache-2.0 或 MIT OR Apache-2.0 宽松许可，与本项目 GPLv3 兼容；均为 crates.io 依赖，版本由 `Cargo.lock` 锁定，**未复制任何上游源码进仓库**，沿用「本项目为独立从零编写」的声明。
- 生成代码由 `build.rs` 调用 `protoc` 在构建期产生，不属于提交进仓库的第三方源码；CI 双平台须安装同版本 protoc 以保证生成结果一致。
- `W3N1` 帧头仍为本项目自有实现（显式小端 + FNV-1a），未引入第三方线格式代码（见 [ADR 0002](docs/decisions/0002-determinism.md)）。
- 其余传递依赖未逐一核验，`Cargo.lock` 为依赖图权威清单。

## 第三方 crate 依赖（P6 / playable-client）

P6 `p6-playable-client` change 新增 `crates/w3-client`（可玩客户端集成层），引入以下 crates.io 依赖；许可证结论已由 `client-owner` 逐一核对各 crate 的 `Cargo.toml`：

| crate | 版本 | 许可证 |
|---|---|---|
| `egui`（直接依赖） | 0.37.0 | MIT OR Apache-2.0（本项目取 MIT 一侧） |
| `egui-wgpu`（直接依赖） | 0.37.0 | MIT OR Apache-2.0（本项目取 MIT 一侧） |
| `egui-winit`（直接依赖） | 0.37.0 | MIT OR Apache-2.0（本项目取 MIT 一侧） |
| `self_cell`（传递依赖） | 1.3.0 | Apache-2.0 OR GPL-2.0-only（本项目取 Apache-2.0 一侧） |

- 兼容性结论：`egui` 家族明确取 MIT 一侧、`self_cell` 明确取 Apache-2.0 一侧，均与本项目 GPLv3 兼容；均为 crates.io 依赖，版本由 `Cargo.lock` 锁定，**未复制任何上游源码进仓库**，沿用「本项目为独立从零编写」的声明。
- `self_cell` 为双许可（`Apache-2.0 OR GPL-2.0-only`）：`GPL-2.0-only` 一侧与 GPLv3 不兼容，本项目明确选择 `Apache-2.0` 一侧以消除合规争议。它是 egui / epaint 文本栅格化链路（`vello_cpu` / `skrifa` / `read-fonts`）的传递依赖，非直接依赖。
- `egui-winit` 以 `default-features = false` 引入，避免拉入 `ab_glyph` / wayland / x11 等平台装饰依赖，与 `w3-render` 保持最小 `winit` feature 集（`rwh_06`）一致；不影响许可证结论。
- `egui` 的 `default_fonts` feature **已启用**（`playable-window-smoke` change，经用户拍板）：引入 `epaint_default_fonts`，其许可证为 `(MIT OR Apache-2.0) AND OFL-1.1 AND Ubuntu-font-1.0`。字体许可证登记见下节；属 `CODEBUDDY.md` 第 10 节人工独占的许可证变更，已由程序员本人授权。内置字体为 egui/epaint 编译时内嵌的开源字体，**仓库不新增任何字体资产文件**。
- 待复核：另有 4 个新增包（`objc2-app-kit` / `objc2-ui-kit` / `wgpu-core-deps-wasm` 属其他平台 target，另一个为本地 `w3-client` crate 自身）本机未逐一核验许可证，建议 CI 双平台时由 `docs-owner` 补齐；本轮不编造其许可证。
- 其余传递依赖未逐一核验，`Cargo.lock` 为依赖图权威清单。
- 资产边界不变：导出 JSON / PNG / GLB 等资产留在本机，绝不入库（见 [ADR 0001](docs/decisions/0001-license.md)）。

## 内置开源字体（playable-window-smoke）

`w3-client` 启用 `egui/default_fonts` 后，`epaint_default_fonts` 在编译期把开源字体内嵌进二进制，用于 HUD 文字渲染；M8 起**可选**运行时读取玩家本机合法客户端导出字体（路径由 gitignored 本机 `config.toml` 的 `fonts_dir` 提供、不入库、不随发行物分发、不复制字体文件进仓库），`egui/default_fonts` 编译期内嵌的开源字体仍启用为缺字体时的中性回落；资产边界（ADR 0001）不变：

| 字体 / crate | 许可证 | 版权 |
|---|---|---|
| `epaint_default_fonts`（Ubuntu Font 与若干 emoji 字体集合） | `(MIT OR Apache-2.0) AND OFL-1.1 AND Ubuntu-font-1.0` | 字体作者与 Canonical Ltd.（Ubuntu Font Licence 1.0）、各 OFL 字体作者 |

- 兼容性结论：crate 代码为 MIT OR Apache-2.0，字体数据为 OFL-1.1 / Ubuntu-font-1.0；OFL-1.1 与 GPLv3 兼容，Ubuntu Font Licence 1.0 允许随应用分发且不要求应用改用同许可证，故与本项目 GPLv3 组合可接受。许可证变更已由程序员本人拍板（`CODEBUDDY.md` 第 10 节人工独占）。
- 内置 `epaint_default_fonts` 不含 CJK 字形；M8 已把 i18n 文案由 ASCII 扩为中文，CJK 字形由玩家本机合法客户端导出字体运行时提供，`default_fonts` + ASCII 为缺字体中性回落；本机导出字体的许可证与 GPLv3 兼容性、ADR 0001 复核结论**由程序员本人核对并拍板登记**（`CODEBUDDY.md §10` 人工独占），在此如实登记「待人工核对」、不写「已核对通过」、不臆造许可证结论。
- 字体数据由 crates.io 依赖在构建期内嵌，**未复制任何字体文件进仓库**；`Cargo.lock` 为依赖图权威清单。

## 第三方 crate 依赖（真实地图视觉 / PNG 解码）

`melee-playable-loop` 阶段 2 在 `w3-content` 新增 `image`（仅启用 `png` feature，`default-features = false`），用于把本机导出的 BLP→PNG 地表贴图与 `war3mapMap.png` 小地图底图解码为 RGBA8。许可证结论由 `cargo metadata` 的 `license` 字段逐一核对；均为 crates.io 依赖、版本由 `Cargo.lock` 锁定，**未复制任何上游源码进仓库**：

| crate | 版本 | 许可证 |
|---|---|---|
| `image`（直接依赖） | 0.25.10 | MIT OR Apache-2.0 |
| `png`（传递依赖） | 0.18.1 | MIT OR Apache-2.0 |
| `flate2` / `fdeflate`（DEFLATE 解码） | 1.1.11 / 0.3.7 | MIT OR Apache-2.0 |
| `miniz_oxide`（DEFLATE 解码，两个版本并存） | 0.8.9 / 0.9.1 | MIT OR Zlib OR Apache-2.0 |
| `crc32fast` / `adler2` / `simd-adler32`（校验链） | 1.5.4 / 2.0.1 / 0.3.10 | MIT OR Apache-2.0 / 0BSD OR MIT OR Apache-2.0 / MIT |
| `zlib-rs` | 0.6.8 | Zlib |
| `byteorder-lite` | 0.1.0 | Unlicense OR MIT |
| `moxcms` / `pxfm`（色彩管理） | 0.8.1 / 0.1.30 | BSD-3-Clause OR Apache-2.0 |

- 兼容性结论：上述均为 MIT / Apache-2.0 / BSD-3-Clause / Zlib / 0BSD / Unlicense 宽松许可，与本项目 GPLv3 兼容；`miniz_oxide` 取 MIT 或 Apache-2.0 一侧、`byteorder-lite` 取 MIT 一侧以消除争议。
- `image` 仅启用 `png` feature，未启用其它编解码器 / 默认 feature，依赖面最小；`naga` 已是 P3 `wgpu` 的既有传递依赖，本节不重复登记。
- 资产边界不变：解码的 PNG 派生自玩家本机合法获得的经典客户端，留在本机、绝不入库（见 [ADR 0001](docs/decisions/0001-license.md)）；本 crate 只含读取器，测试用合成 fixture。
- 其余传递依赖未逐一核验，`Cargo.lock` 为依赖图权威清单。

## 第三方 crate 依赖（YAML 导出表解析）

B0 在 `w3-content` 新增 `serde_yml`（0.0.13）与其传递依赖 `noyalib`（0.0.5），用于读取本机可注释的 YAML 导出表；`w3-app` / `w3-render` 仅在测试与示例中使用同一解析器。许可证结论由 `cargo metadata` 的 `license` 字段核对：

| crate | 版本 | 许可证 |
|---|---|---|
| `serde_yml`（直接依赖） | 0.0.13 | MIT OR Apache-2.0 |
| `noyalib`（传递依赖） | 0.0.5 | MIT OR Apache-2.0 |

- 兼容性结论：均为 MIT / Apache-2.0 宽松许可，与本项目 GPLv3 兼容；版本由 `Cargo.lock` 锁定，未复制任何上游源码进仓库。
- 资产边界不变：YAML 导出表派生自玩家本机合法获得的经典客户端，留在 `local_data/`（git 排除），绝不入库、不随发行物分发、不转发第三方（见 [ADR 0001](docs/decisions/0001-license.md)）。

- `w3-export` 把 `flate2`（1.1.11）/ `crc32fast`（1.5.4）提升为直接依赖，用于 MPQ 扇区 zlib 解压；`crc32fast` 为扇区 CRC32 校验预留能力（本批尚未接线）。二者许可证已在上节登记（`flate2` MIT OR Apache-2.0、`crc32fast` MIT OR Apache-2.0），均为 `Cargo.lock` 既有 crate、无新增第三方解码依赖。

## 第三方资产与商标

Warcraft、Warcraft III、The Frozen Throne 及相关名称、美术、音乐与游戏内容归其各自权利人所有。本项目与暴雪娱乐无关联、未获其授权或背书。玩家须自备合法获得的经典客户端；仓库不分发任何资产或由资产派生的文件。

## 许可与署名问题

请通过仓库 Issue 提出。
