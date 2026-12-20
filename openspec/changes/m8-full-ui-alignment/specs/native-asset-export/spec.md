# Spec Delta

## MODIFIED Requirements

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
