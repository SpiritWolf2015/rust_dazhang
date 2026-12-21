# native-asset-export Specification

## Purpose
定义自研离线资产导出能力契约：纯字节读取玩家本机经典 1.27a MPQ、跨平台（Linux 免装 war3 游戏）解包并导出全套 SLK/txt 表、地图、BLP、MDX、音效到 git 排除的 `local_data/`，产出可注释 YAML 与不含真值的结构模板；导出器是离线工具，不进权威状态 / 状态哈希 / 快照，守住 ADR 0001 零资产边界与 ADR 0002 确定性契约。实现细节（组件名、依赖、解析分支、门禁）见 `design.md`，本规范只描述可观察行为。

> 相关 ADR：ADR 0001（资产/法律）、ADR 0002（确定性契约）、ADR 0003（范围与分期，`:81` 复核点；修订记录由 B5 追加、不改正文，见 `tasks.md` 6.4）。本 change 为非玩法 change，不引用 `WC3-MELEE-RULES.md` 的 `R-x.y`。

## Requirements

### Requirement: 纯字节、跨平台的 MPQ 解包

系统 SHALL 纯读 MPQ 文件字节完成解包，MUST NOT 运行 war3 游戏、MUST NOT 调用平台专属 API 或依赖上游导出工具；在 Linux 上只要能读到 MPQ 文件即可运行，无需安装游戏。公开的 MPQ v1 格式规格仅作索引，MUST NOT 复制第三方头文件 / C 实现；压缩与加密解码 SHALL 自行实现或复用仓库既有解码能力。

#### Scenario: Linux 免装游戏解包

- **WHEN** 在 Ubuntu 24.04 / 26.04 上提供可读的本机 MPQ 文件并运行离线导出工具
- **THEN** 解包成功、进程不启动 war3 游戏、不加载平台专属 DLL，产出与 Win11 侧同结构的导出目录

#### Scenario: 不运行游戏、不调用外部工具

- **WHEN** 审阅导出工具的进程行为与依赖清单
- **THEN** 无游戏进程 / DLL 加载 / 上游导出脚本调用，错误文本为英文且不泄露本机绝对路径

### Requirement: 首版全套格式导出与 YAML 输出

系统 SHALL 首版覆盖 MPQ 解包 + SLK/txt 表 + 地图（w3i / w3e / doo 等）+ BLP→PNG + MDX→glTF + 音效导出，彻底不依赖上游导出工具；导出表 SHALL 为可注释的 YAML，派生 PNG / glTF / 音效 SHALL 落到 `local_data/` 对应子目录。M8 收口 SHALL 把覆盖扩到 FDF / 界面明文与本机客户端导出字体：新增可选本机导出目录由 gitignored 配置提供，产物 MUST NOT 提交进仓库或随发行物分发（ADR 0001 路径 A / ADR 0004）；FDF / 字体导出的字段语义与键名 `[待核]` 由人工或 VM 用本机合法导出数据核对消除，MUST NOT 冻结进权威定义（§14 第 2 条）。**BREAKING** 仅指导出产物与 `config.toml` 契约，不改运行时 API 与三版本号（当前 24）。本条为导出器基础设施类 requirement，玩法规则依据（R13.7 / S1–S6）见 `proposal.md` Why。

#### Scenario: 全套产物落盘

- **WHEN** 对本机 MPQ 运行一次完整导出
- **THEN** `local_data/tables/`、`local_data/maps/`、`local_data/textures/`、`local_data/models/`、`local_data/audio/` 均产出对应格式文件，且 `git status --short` 无任何新增资产被跟踪

#### Scenario: 可注释 YAML

- **WHEN** 打开任一导出的 `.yaml` 表
- **THEN** 文件含来源 / 生成说明注释、可被标准 YAML 解析器读取，符合仓库 UTF-8 无 BOM / LF / 末尾换行 / 无行尾空格编码基线

#### Scenario: M8 FDF 与字体导出落盘且零入库

- **WHEN** 对本机合法 MPQ 运行含 FDF / 界面明文与字体的完整导出并核对 `git ls-files`
- **THEN** `local_data/` 下产出对应 FDF 明文与字体文件、导出器自测与端到端加载用例全绿，仓库零 FDF 明文 / UI PNG / 字体资产被跟踪，`w3-core` 零改动、三版本号仍 24、golden hash `0x04767bcef9797bc6` 不变（ADR 0002）

#### Scenario: M8 导出器不依赖上游工具链

- **WHEN** 在仅能读取 MPQ 文件字节的 Linux 环境运行含 FDF / 字体的导出器并核对依赖清单
- **THEN** 导出成功、不调用平台专属 API / 上游 `dev-setup` / Godot 工具链，`Cargo.lock` 无新增 Java / LibGDX / Netty 依赖（`UPSTREAM.md` 矩阵 T3 / T4）

### Requirement: `local_data/` git 排除与零资产边界

系统 SHALL 以 `/local_data/` 作为本机资源与导出数据的唯一组织目录；该目录 MUST 被 git 排除，且 MUST 被仓库资产扫描门禁列为禁止提交目录；导出真值、`*.mpq` / `*.slk` 及派生 JSON / PNG / GLB / 音效 MUST NOT 被提交进仓库或随发行物分发。仓库 SHALL 只放工具、格式规范与**不含真值**的结构模板。ADR 0001「不随发行物分发 / 用户自备合法客户端」措辞不放宽：同一用户自有设备间复制不是对第三方分发。

#### Scenario: 资产扫描与 git 排除

- **WHEN** 运行仓库资产扫描门禁并检查版本控制跟踪列表
- **THEN** 扫描通过、`local_data` 在禁止目录清单内、跟踪列表无任何 `local_data/` 或 `*.mpq` / `*.slk` 条目

#### Scenario: 仓库只含结构模板

- **WHEN** 审阅格式规范文档与仓库内表样例
- **THEN** 只含 schema / 空 `records` 结构模板与标量约定，不含任何真值行、rawcode 或本机绝对路径

### Requirement: YAML 标量加引号与 `content_hash()` 不变

导出表 `records` 内所有单元格 SHALL 写成带引号的字符串，避免 YAML 隐式类型把 `yes` / `no` / `1e3` / `0x` 推成布尔或科学计数法；同一数值经字符串与数字两种表示 MUST 解析出相同的权威整数值。`content_hash()` MUST 基于结构字段值而非文件字节，JSON→YAML 格式切换 MUST NOT 改变冻结定义的内容哈希或 golden hash。

#### Scenario: 隐式类型不改权威数值

- **WHEN** 导出含 `yes` / `1e3` / `0x10` 字面量的单元格并由内容层解析
- **THEN** 单元格为带引号字符串、字符串与数字两种表示解析结果一致，`content_hash()` 与格式切换前相同

#### Scenario: 格式切换不改 golden hash

- **WHEN** 分别以 B0 前 JSON 与 B0 后 YAML 加载同结构冻结定义并运行 golden hash 基线
- **THEN** 两次 `final_hash=0xdefcd1bb1abd39b1` 逐字节一致

### Requirement: 确定性契约零影响（三版本号 17 不变）

本 change MUST NOT 改动确定性模拟内核、MUST NOT 新增权威状态字段；三版本号 `SNAPSHOT_VERSION` / `SIM_VERSION` / `PROTOCOL_VERSION` MUST 保持 **17**，golden hash MUST 保持 `0xdefcd1bb1abd39b1`，MUST 无新增权威状态字段进入 FNV-1a 状态哈希或由 `SNAPSHOT_VERSION` 定义的快照。导出器是离线工具，不进权威状态 / 状态哈希 / 快照；确定性风险集中在冻结定义内容哈希的字段集与顺序，SHALL 由回归测试锁定。

#### Scenario: 三版本号与哈希不变

- **WHEN** 重跑确定性验收与 golden hash 基线
- **THEN** determinism 31 passed、三版本号断言均为 17、`final_hash=0xdefcd1bb1abd39b1` 不变、确定性内核零改动

#### Scenario: 无新增权威状态字段

- **WHEN** 审阅导出组件与内容层的改动及状态哈希 / 快照字段集
- **THEN** 无新增字段进入状态哈希或由 `SNAPSHOT_VERSION` 定义的快照，四处同步结构零改动

### Requirement: 回归测试反向验证（改坏验红）

涉及冻结定义内容哈希字段集 / 顺序与 YAML 标量解析的新增回归测试 MUST 按 `CODEBUDDY.md §5` 形态①证明在缺陷态会失败、修复后通过：测试内构造反例并加元断言防退化。仅「全绿」不构成验证。

#### Scenario: 缺陷态必红、修复态必绿

- **WHEN** 在测试内构造「单元格未加引号导致 `yes`→布尔」「字符串 / 数字表示解析不一致」「内容哈希字段顺序被调换」三类反例并运行内容层回归与确定性验收
- **THEN** 每个反例的元断言捕获缺陷、对应正向断言在修复实现下通过；反向验证输出留档，不冒充已验证

### Requirement: 新建独立 `w3-export` crate 的分层与规模约束

系统 SHALL 把离线导出能力与运行时内容读取层分离：MUST NOT 把 MPQ / SLK / BLP / MDX 解析并入内容读取层；确定性内核 MUST NOT 反向依赖导出组件。新增代码 SHALL 遵守仓库代码规模门禁（单文件 2000 行 / 单函数 200 行硬阈值），MUST NOT 新增超阈值项。

#### Scenario: SRP 分层与规模门禁

- **WHEN** 运行仓库代码规模门禁并检查依赖图
- **THEN** 无超阈值文件 / 函数、规模基线不新增条目、确定性内核的依赖图不含导出组件或内容读取层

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
- **THEN** 仍按 `CODEBUDDY.md §5` 返回英文错误文本、非零退出、不写出容错 `images[].uri`、不静默降级、错误文本不泄露本机绝对路径；`python tools/scripts/check_source_conventions.py` 通过

#### Scenario: 确定性契约与零资产边界不变

- **WHEN** 在改动前 HEAD 与实施改动后分别运行 `cargo test -p w3-core --test determinism` 与 golden hash 基线并做前后逐字节比对，核对三版本号常量、资产扫描与 `git status --short`
- **THEN** determinism 前后结果一致且通过、golden hash 基线输出与改动前 HEAD 逐字节一致（不重取）、`SNAPSHOT_VERSION` / `SIM_VERSION` / `PROTOCOL_VERSION` 与改动前 HEAD 相同且不 bump、无新增权威状态字段进入状态哈希或由 `SNAPSHOT_VERSION` 定义的快照、跟踪列表无 `local_data/` 或派生 PNG / glTF / 音效条目

### Requirement: 产物重新导出与两端闭环验收

修复后的导出产物 MUST 自洽；已有导出产物 SHALL 通过重新导出迁移（**BREAKING** 仅指导出产物、不改运行时 API 与三版本号）。系统 SHALL 在大小写敏感（Debian 12 VM）与大小写不敏感（Windows）两端各完成一次完整导出与回归测试，MUST NOT 通过修改 `config.toml` / `config.toml.example` 或内容读取层兼容旧产物。

#### Scenario: VM 与 Windows 两端闭环

- **WHEN** 两端各重新导出并运行 `cargo test -p w3-client --test playable_assets_regression -- --nocapture` 与 `python tools/scripts/verify_all.py`
- **THEN** 两端通过；导出 summary 与全量导出实测口径一致（`exported=16001 failed=1`，唯一失败 `Units\Undead\Ghoul\GhoulWarcry1.wav: adpcm initial sample truncated` 属已知格式缺陷、按 `CODEBUDDY.md §5` 显式非零退出）；表 19 张、地图 5 个 YAML、3264 glTF、6380 PNG、6357 音频；`git status --short` 干净

#### Scenario: 内容层与配置零改动

- **WHEN** 审阅 `crates/w3-content/`、`config.toml.example` 与 `crates/w3-core/` 的 diff 及 `base.join(&uri)` 实现
- **THEN** 三者 diff 为空、无大小写不敏感查找分支、`config.toml` 保持 gitignored 且本机路径不进日志与权威状态

### Requirement: 贴图 URI 大小写解析回归反向验证（改坏验红）

涉及贴图 URI 大小写解析的新增回归测试 MUST 按 `CODEBUDDY.md §5` 形态①证明在缺陷态会失败、修复后通过：测试内构造大小写不一致反例并加元断言防退化。仅「全绿」不构成验证。

#### Scenario: 缺陷态必红、修复态必绿

- **WHEN** 在单测内构造「保留 MDX TEXS 小写 `textures/buildings/...` 而落盘为 `textures/Buildings/...`」反例并加元断言，先以旧拼接 URI 的缺陷态运行、再以索引解析的修复态运行
- **THEN** 缺陷态元断言捕获 URI 大小写失配 / `No such file or directory` 必红、修复态正向断言通过、反向验证输出留档，不冒充已验证
