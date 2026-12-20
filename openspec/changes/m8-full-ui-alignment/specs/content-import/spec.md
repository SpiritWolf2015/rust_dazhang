# Spec Delta

## MODIFIED Requirements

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
