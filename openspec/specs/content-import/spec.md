# content-import Specification

## Purpose
本规范定义内容导入层契约：从本机导出的 YAML 加载地形高度场与摆放数据，对高度场的 header 与顶点平行数组做尺寸校验、对 `units.yaml` / `doodads.yaml` 摆放做宽容读取（忽略上游未知字段、缺失文件视为空列表、声明数量不符则拒绝）；导出数据及其派生的 PNG / GLB / 音效一律不入库，读取路径由本机配置提供，守住 ADR 0001 资产合规边界。

> 相关 ADR：ADR 0001（资产合规）、ADR 0003（项目范围与分期）。

## Requirements

### Requirement: Load terrain heightfield with validation

系统 SHALL 从 `terrain-heightfield.yaml` 读取 header 与顶点平行数组；`heights` MUST 恰好有 `tilepointWidth × tilepointHeight` 项；任何存在的可选平行数组 MUST 与顶点数同长；`tilepointWidth` / `tilepointHeight` MUST 等于 `mapWidth` / `mapHeight` 加一。读取器 SHALL 只认 `.yaml`，MUST NOT 回退读 `.json`。实现细节见 `design.md`。

#### Scenario: 合法高度场

- **WHEN** 加载尺寸与数组长度一致的 `terrain-heightfield.yaml`
- **THEN** 返回 `ParsedMap`，且 `height_at(ix, iy)` 按 `iy * width + ix` 取值

#### Scenario: 数组长度不符

- **WHEN** 某个平行数组长度与顶点数不一致
- **THEN** 返回 `WrongArrayLength` 错误，不返回部分数据

#### Scenario: 仅提供旧 JSON 不回退

- **WHEN** 目录中只存在 `terrain-heightfield.json` 而无 `.yaml`
- **THEN** 返回显式解析 / 缺表错误，MUST NOT 静默回退读 JSON

### Requirement: Load placements tolerantly

系统 SHALL 从 `units.yaml` / `doodads.yaml` 读取所需字段（数值字段保持原生类型不加引号）；上游其余字段 MUST 被忽略；声明的 `count` 与条目数不一致 MUST 被拒绝；文件缺失 SHALL 视为空列表。读取器 SHALL 只认 `.yaml`。

#### Scenario: 上游新增字段

- **WHEN** YAML 中出现未知字段（inventory、abilities、scale 等）
- **THEN** 读取器仍成功，且已声明字段的值不变

#### Scenario: 仅有地形

- **WHEN** 目录不含 `units.yaml` / `doodads.yaml`
- **THEN** `ParsedMap` 的 units 与 doodads 为空，不报错

### Requirement: Keep exported assets outside the repository

导出 YAML 及其派生的 PNG / GLB / 音效 MUST NOT 被提交进仓库或随发行物分发；读取路径 SHALL 由本机 gitignored 配置的 7 键提供，指向 git 排除的 `/local_data/`。ADR 0001 零资产边界不放宽：同一用户自有设备间复制不是对第三方分发。磁盘导出表、fixture、16 张必需表与生成脚本产物 SHALL 全为 `.yaml`；JSON 内存值类型与模型交换标准 MUST NOT 作为磁盘表读取格式。实现细节见 `design.md`。M8 收口 SHALL 把配置键集合从既有 7 键扩到含 FDF / 界面明文目录与本机导出字体目录（可选键），全部指向 git 排除的 `/local_data/`；新键缺失 MUST 显式降级到既有程序化皮肤 / 内置字体并以英文结构化 `key=value` 日志报告，MUST NOT 静默回落合成默认假装数据齐全、MUST NOT 把 FDF 明文 / 字体路径冻结进编译期常量或权威定义（ADR 0001 / ADR 0004 / §14 第 2 条）。本条为配置读取基础设施类 requirement，玩法规则依据（R13.7 / R13.6）见 `proposal.md` Why。

#### Scenario: 运行时读取

- **WHEN** 内容加载入口收到本机 `local_data/` 下的导出目录与 YAML 表路径（由 gitignored 配置提供）
- **THEN** 打印统计，仓库内不新增任何资产文件，资产扫描门禁通过

#### Scenario: 彻底移除 JSON 文件层

- **WHEN** 检查本机配置 7 键、6 个 fixture、16 张必需表与生成脚本产物的后缀
- **THEN** 全部为 `.yaml`、无 `.json` 导出表 / fixture 残留；JSON 仅出现在内存值类型 / 模型交换路径

#### Scenario: M8 新增可选键缺失显式降级

- **WHEN** 配置仅含既有 7 键、不含 FDF / 字体目录键时装配对局与菜单
- **THEN** 以英文结构化日志明确报告缺项并降级到既有程序化皮肤布局与 `default_fonts` ASCII 文案，逐帧 `compute_state_hash()` / `capture_snapshot()` 字节不变、`first_difference()` 为 `None`，模拟推进不变（ADR 0002 / `CODEBUDDY.md §3`）

#### Scenario: M8 新增键零资产入库

- **WHEN** 配置含 FDF / 字体目录键并核对 `git ls-files` 与资产扫描门禁
- **THEN** 零 FDF 明文 / UI PNG / 字体资产被跟踪，`config.toml` 不入库，读取路径仍由 gitignored 本机配置提供（ADR 0001）

### Requirement: 16 张必需表缺表显式失败

系统 SHALL 把 16 张必需 `.yaml` 表（8 张 `Units/*` + 8 张 `Misc/*`）视为强制输入；任一缺失或解析失败 MUST 返回含相对路径的 `missing required export table` 错误，MUST NOT 静默回退合成默认假装数据齐全。

#### Scenario: 缺表显式报错

- **WHEN** 删掉 `Units/UnitData.yaml` 后加载冻结定义
- **THEN** 返回 `missing required export table: Units/UnitData.yaml`，不返回空定义集、不打印任何导出真值

#### Scenario: 16 张齐全

- **WHEN** 提供 16 张结构合法但不含真值的 YAML 表
- **THEN** 全部加载成功、冻结定义构造完成，内容层测试与必需表回归测试通过

### Requirement: 格式切换的确定性零影响

JSON→YAML 格式切换 MUST NOT 改动确定性模拟内核、MUST NOT 新增权威状态字段；三版本号 `SNAPSHOT_VERSION` / `SIM_VERSION` / `PROTOCOL_VERSION` MUST 保持 **17**，golden hash MUST 保持 `0xdefcd1bb1abd39b1`，MUST 无新增权威状态字段进入 FNV-1a 状态哈希或由 `SNAPSHOT_VERSION` 定义的快照。冻结定义的内容哈希 MUST 基于结构字段值而非文件字节。

#### Scenario: 确定性门禁重跑

- **WHEN** 格式切换落地后重跑确定性验收与 golden hash 基线
- **THEN** 31 passed、三版本号断言仍为 17、确定性内核零改动、`final_hash=0xdefcd1bb1abd39b1` 不变
