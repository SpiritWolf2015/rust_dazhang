# 贡献指南

开发约定以 [`CODEBUDDY.md`](CODEBUDDY.md) 为**单一权威**：UTF-8 无 BOM / LF 编码基线、源码注释（含 `pub` rustdoc）中文、日志与错误英文、UI 文案走 i18n、Rust 源码遵循官方 rustfmt 默认风格、git 提交信息描述中文、工具脚本用跨平台 Python / Node、以及 git 权限矩阵。本文件只引用，不另立规则。

**Git 边界（强制）**：AI 可执行 `status` / `log` / `diff` / `show` / `add` / `commit` 等本地操作；`push` / `fetch` / `pull` / `clone` / `submodule update` / `remote set-url` / `gh pr ...` 等所有远端同步命令**仅由程序员手动执行**，由 `.codebuddy/settings.json` 的 `permissions.deny` 与 `PreToolUse` hook 强制拦截。

## 许可证与署名

- 本项目采用 **GPLv3**（见 `LICENSE`、[ADR 0001](docs/decisions/0001-license.md)）。**提交贡献即表示你同意按 GPLv3 授权你的代码**，并确认你有权这样授权。
- **请勿提交**任何游戏资产、从 MPQ 解包或导出的文件（含 SLK / 地图 JSON、PNG / GLB / 音效），或原作的专有名称与美术素材。这些路径已被 `.gitignore` 排除；法律边界见 `README.md` 免责声明。
- 反编译 / 反汇编产物（伪 C、调用图、行为规格、证据记录）与 MPQ 解包产物同等对待，**同样请勿提交**；这些产物留在本机仓库外的证据目录，不进仓库，也不随发行物分发。
- 若引入任何第三方代码，保留其原始版权与许可证头，并在 `NOTICE.md` 登记来源。

## 开发前

推荐用统一运维入口 `python tools/scripts/dazhang.py`（完整用法与三档前置依赖见
[`README.md` 快速开始](README.md#快速开始)）：`--help` 列出全部子命令，`doctor`
只读自检缺什么。

```bash
python tools/scripts/dazhang.py doctor
python tools/scripts/dazhang.py build        # 默认低影响，--full-speed 恢复全速
python tools/scripts/dazhang.py test -p w3-core --test determinism --nocapture
python tools/scripts/dazhang.py check        # 提交前统一门禁
```

`w3-net` 的 `build.rs` 用 `prost-build` 调用 `protoc` 生成消息类型，本机需安装
`protoc`（CI 由 `tools/scripts/setup_protoc.py` 跨平台脚本安装）。版本见
`NOTICE.md` 与 CI 配置；双平台保持同版本以保证生成结果一致（见
[ADR 0005](docs/decisions/0005-protobuf-payload.md)）。跑 `check` 另需 Python
3.12、Node 24 与 `@fission-ai/openspec@2.3.0`；只有跑可玩窗口才需要
`cp config.toml.example config.toml` 与本机导出数据（ADR 0001）。

等价的原生命令（CI 与 `CODEBUDDY.md` §7 速查表使用这一口径）：

```bash
protoc --version   # 需可用，例如 libprotoc 31.1
cargo test -p w3-core --lib
cargo test -p w3-core --test determinism -- --nocapture
```

在 Linux 上以容器构建并运行 relay 服务器，无需宿主预装 Rust / protoc；完整命令、UDP 端口映射与参数透传见 [`README.md` 的 Docker 小节](README.md#docker-构建与运行-w3-relay)。核心两条（仓库根执行）：

```bash
docker build -f tools/docker/Dockerfile -t w3-relay .
docker run --rm -p 9000:9000/udp w3-relay 0.0.0.0:9000 2 --melee
```

在 Linux 上以容器构建离线导出器 `w3-export` 同样无需宿主预装 Rust；完整的可照抄命令、只读 MPQ 卷 / 可写产物卷约定与资产合规说明见 [`README.md` 的导出器容器小节](README.md#使用-docker-导出本机资源)。核心一条（仓库根执行）：

```bash
docker build -f tools/docker/Dockerfile.export -t w3-export .
```

## 确定性是硬门禁

改动以下任何一项，必须先让 `crates/w3-core/tests/determinism.rs` 全绿，并在 PR 描述里说明影响（契约见 [ADR 0002](docs/decisions/0002-determinism.md)）：

- 权威状态字段、定点数语义
- 帧阶段顺序、`logic_fps`
- 命令排序键、命令冻结时机
- 状态哈希的字节编码或参与字段
- 由 `SNAPSHOT_VERSION` 定义的快照字段或恢复校验（当前 30；2027-01-01 按 `WC3-MELEE-RULES.md` §14 第 2 条与 `CODEBUDDY.md §5` 就地订正 v30 多 AI 目标权威态 / 三版本号全套同步）

新增权威状态必须**同时**进入快照与状态哈希；新增内部决策必须保证稳定顺序，禁止 `HashMap` 迭代、墙钟、渲染帧率、异步完成顺序影响规则。表现层不得反写模拟状态。

## 测试与格式

- 每个修复或功能配 1–3 个聚焦回归测试，走生产代码，用边界用例，不做网格扫描或全量穷举。
- **写完 Rust 源码先运行 `cargo fmt --all`**，按 Rust 官方 `rustfmt` 默认风格自动排版（仓库无 `rustfmt.toml`）。
- **提交前 MUST 运行 `cargo fmt --all -- --check` 与 `cargo test --workspace`**（或 `python tools/scripts/dazhang.py check`，内含这两步与其余门禁），不通过不得提交；`critic` 在提交前 review 会复跑格式校验。
- 单元测试随模块写在 `#[cfg(test)]` 里（`--lib`）；跨模块验收写成集成测试（`--test <name>`）。
- **工具脚本一律用跨平台的 Python / Node**（`tools/scripts/*.py` / `tools/scripts/*.mjs`），不写 `.ps1` / `.sh` / `.bat` / `.cmd`；平台差异在脚本内用 `os.name` / `process.platform` 判断，不维护两套脚本（见 `CODEBUDDY.md` 第 2 节）。

## 分支与提交

- 从 `main` 建 `feature/<topic>` 分支，PR 目标 `main`；不直接向 `main` 提交或推送。
- commit message 用 Conventional Commits：英文 type 前缀（`feat:` / `fix:` / `docs:` / `chore:` 等）保留，**描述一律中文**（与源码中文注释规则一致，见 `CODEBUDDY.md` 第 3 节），首行不超过 72 字符；正文用中文说明"改了什么 / 为什么 / 怎么验证"。
- 一个改动一个 PR，保持小；无关发现另开 Issue，描述位置与影响即可。
- 贡献者署名以你希望公开的 GitHub 用户名或姓名为准；Git 本地配置不会自动建立该偏好。

## 范围

1.0 最终范围与业务规则以 [WC3-MELEE-RULES.md](docs/references/WC3-MELEE-RULES.md) §0 为单一权威：只做局域网联机对战（含真人 VS AI 玩家，AI 玩家全部功能属 1.0）与回放、4 种族 / 道具 / 野怪 / 中立建筑、战争迷雾 / 隐身；不做纯本地单机对局形态、地图编辑器、RPG 自定义地图、剧情战役。分期与「为什么决定」见 [ADR 0003](docs/decisions/0003-scope.md)（含 2026-11-14 修订记录）。JASS / 触发器 VM、自定义地图、战役等仍属不做，提交这类实现前先开 ADR 讨论；迷雾 / 隐身已纳入 1.0，不属远期。
