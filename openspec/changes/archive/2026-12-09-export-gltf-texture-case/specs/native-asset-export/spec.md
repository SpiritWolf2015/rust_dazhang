# Spec Delta

## ADDED Requirements

### Requirement: glTF 贴图 URI 与落盘 PNG 路径大小写同源

导出器 SHALL 使每个 glTF `images[].uri` 解析到实际落盘 PNG 的相对路径（逐段保留真值大小写）；MUST 由导出时构造的「小写归一贴图逻辑路径 → 真值大小写落盘相对路径」索引解析生成，MUST NOT 改动贴图落盘路径大小写、MUST NOT 在内容读取层做大小写不敏感查找。索引命中（大小写失配）MUST 解析到真值大小写相对路径；索引未命中 MUST 分两类：经 `(listfile)` 核实无对应 `.blp` / `.tga` 可导出的无源贴图 SHALL 保留原 URI 并输出英文 warn 登记、MUST NOT 冒充已解析或静默降级、导出继续；其余未预期的未命中（实现缺陷，如索引有对应项却查不到）仍 MUST 按 `CODEBUDDY.md §5` 以英文错误文本与非零退出显式失败。本行为不新增权威状态字段、不进入 FNV-1a 状态哈希或由 `SNAPSHOT_VERSION` 定义的快照。

#### Scenario: 大小写敏感文件系统贴图可解码

- **WHEN** 在 Debian 12 VM（大小写敏感）用修复后的导出器重新导出并运行 `cargo test -p w3-client --test playable_assets_regression`
- **THEN** `lan_opening_models_fit_both_content_viewports` 通过、`base.join(&uri)` 命中 `textures/Buildings/...` 真实 PNG、无 `No such file or directory (os error 2)`、`entity_models` 含 `town-hall` 与 `peasant` 键

#### Scenario: URI 由落盘真值生成

- **WHEN** 抽查任一导出 glTF 的 `images[].uri` 与 `local_data/textures/` 落盘清单（TownHall / Peon / Grunt / AltarOfStorms 样本）
- **THEN** 每个 URI 经索引命中的段与落盘相对路径逐段大小写一致、`..` 上溯形态由 `split_logical` 决定且不变、`crates/w3-content/` diff 为空

#### Scenario: 无源贴图有限例外（英文 warn 登记后继续）

- **WHEN** 构造 `(listfile)` 核实无对应 `.blp` / `.tga` 可导出的无源贴图样本（去重 2 个路径：`replaceabletextures/undergroundtree/undertree.png` ×27、`//guldan/drive1/projects/war3/artinprogress/sharedmaps/allen/fx/star5tga.png` ×2）并运行导出器与 `cargo test -p w3-export --lib` 无源贴图负例单测
- **THEN** 保留原 URI、输出英文 warn 登记无源路径清单、不冒充已解析、不静默降级、导出继续；warn 文本为英文结构化 `key=value` 且不泄露本机导出目录或 `config.toml` 路径；全量 `asset export summary` 回到 `exported=16001 failed=1`（唯一失败 `Units\Undead\Ghoul\GhoulWarcry1.wav: adpcm initial sample truncated` 属 `UPSTREAM.md:71` 已知格式缺陷）

#### Scenario: 实现缺陷导致的未命中仍显式失败

- **WHEN** 构造索引有对应 `(listfile)` 项却查不到的未预期未命中构造样本并运行 `cargo test -p w3-export --lib` 负例单测
- **THEN** 仍按 `CODEBUDDY.md §5` 返回英文错误文本、非零退出、不写出容错 `images[].uri`、不静默降级、错误文本不泄露本机绝对路径；`python tools/check_source_conventions.py` 通过

#### Scenario: 确定性契约与零资产边界不变

- **WHEN** 在改动前 HEAD 与实施改动后分别运行 `cargo test -p w3-core --test determinism` 与 golden hash 基线并做前后逐字节比对，核对三版本号常量、资产扫描与 `git status --short`
- **THEN** determinism 前后结果一致且通过、golden hash 基线输出与改动前 HEAD 逐字节一致（不重取）、`SNAPSHOT_VERSION` / `SIM_VERSION` / `PROTOCOL_VERSION` 与改动前 HEAD 相同且不 bump、无新增权威状态字段进入状态哈希或由 `SNAPSHOT_VERSION` 定义的快照、跟踪列表无 `local_data/` 或派生 PNG / glTF / 音效条目

### Requirement: 产物重新导出与两端闭环验收

修复后的导出产物 MUST 自洽；已有导出产物 SHALL 通过重新导出迁移（**BREAKING** 仅指导出产物、不改运行时 API 与三版本号）。系统 SHALL 在大小写敏感（Debian 12 VM）与大小写不敏感（Windows）两端各完成一次完整导出与回归测试，MUST NOT 通过修改 `config.toml` / `config.toml.example` 或内容读取层兼容旧产物。

#### Scenario: VM 与 Windows 两端闭环

- **WHEN** 两端各重新导出并运行 `cargo test -p w3-client --test playable_assets_regression -- --nocapture` 与 `python tools/verify_all.py`
- **THEN** 两端通过；导出 summary 与全量导出实测口径一致（`exported=16001 failed=1`，唯一失败 `Units\Undead\Ghoul\GhoulWarcry1.wav: adpcm initial sample truncated` 属已知格式缺陷、按 `CODEBUDDY.md §5` 显式非零退出）；表 19 张、地图 5 个 YAML、3264 glTF、6380 PNG、6357 音频；`git status --short` 干净

#### Scenario: 内容层与配置零改动

- **WHEN** 审阅 `crates/w3-content/`、`config.toml.example` 与 `crates/w3-core/` 的 diff 及 `base.join(&uri)` 实现
- **THEN** 三者 diff 为空、无大小写不敏感查找分支、`config.toml` 保持 gitignored 且本机路径不进日志与权威状态

### Requirement: 贴图 URI 大小写解析回归反向验证（改坏验红）

涉及贴图 URI 大小写解析的新增回归测试 MUST 按 `CODEBUDDY.md §5` 形态①证明在缺陷态会失败、修复后通过：测试内构造大小写不一致反例并加元断言防退化。仅「全绿」不构成验证。

#### Scenario: 缺陷态必红、修复态必绿

- **WHEN** 在单测内构造「保留 MDX TEXS 小写 `textures/buildings/...` 而落盘为 `textures/Buildings/...`」反例并加元断言，先以旧拼接 URI 的缺陷态运行、再以索引解析的修复态运行
- **THEN** 缺陷态元断言捕获 URI 大小写失配 / `No such file or directory` 必红、修复态正向断言通过、反向验证输出留档，不冒充已验证
