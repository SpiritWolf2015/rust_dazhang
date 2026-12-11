# docker-linux-server-support Specification

## Purpose
定义以容器镜像在 Linux 上构建并运行 `w3-relay` 服务器的交付契约：多阶段镜像固定构建工具链版本、构建上下文与最终镜像守住零资产边界、容器内 UDP 监听与端口映射可用、CLI 参数与现有入口兼容，且不改变确定性契约与资产合规姿态。

## Requirements

### Requirement: 多阶段镜像构建与固定版本 protoc

系统 SHALL 提供多阶段 `Dockerfile`：builder 阶段以 Rust stable 与固定 31.1 的 protoc 执行 `cargo build --release -p w3-relay`，runtime 阶段只承接编译出的 `w3-relay` 二进制；构建 MUST NOT 升级 protoc 版本、MUST NOT 依赖宿主预装 Rust / protoc 工具链（ADR 0005）。

#### Scenario: docker build 产出可运行镜像
- **WHEN** 在仓库根执行 `docker build -f tools/docker/Dockerfile -t w3-relay .`，构建上下文含 `Cargo.lock`、`crates/w3-net/build.rs` 与 proto 定义
- **THEN** builder 内 `prost-build::compile_protos` 由固定 31.1 的 protoc 成功生成消息类型，构建以零退出码产出只含 `w3-relay` 二进制的 runtime 镜像

#### Scenario: protoc 版本口径自证
- **WHEN** 构建期检查 protoc 供应（优先复用 `tools/setup_protoc.py` 或等价的 31.1 固定版本校验）
- **THEN** 版本输出为 `libprotoc 31.1`，与 `tools/setup_protoc.py:29-35` / `tools/dazhang.py:34` 口径一致；版本不符 MUST 以英文错误与非零退出显式失败、不回落到系统 protoc

### Requirement: 构建上下文与最终镜像零资产边界

`tools/docker/Dockerfile.dockerignore` 与 `tools/docker/Dockerfile.export.dockerignore` 双真值（两份 Dockerfile-specific ignore 内容一致、与各自 Dockerfile 同目录、优先于上下文根 `.dockerignore`、排除规则路径语义仍相对构建上下文根）SHALL 排除 `target/`、`.git/`、`local_data/`、`config.toml` 与 `.gitignore:26-52` 的禁入后缀；构建上下文与最终镜像 MUST NOT 含 MPQ 派生数据 / 导出 JSON / `config.toml` / `local_data/` / 密钥 / 本机绝对路径（ADR 0001）。

#### Scenario: 构建上下文内容检查
- **WHEN** 检查 `tools/docker/Dockerfile.dockerignore` 生效后 `docker build -f tools/docker/Dockerfile -t w3-relay .` 传入的上下文文件清单
- **THEN** 清单不含 `target/`、`.git/`、`local_data/`、`config.toml`、`*.mpq` / `*.blp` / `*.mdx` / `*.slk` 等禁入后缀与导出目录

#### Scenario: 最终镜像内容检查
- **WHEN** 对产出的 runtime 镜像执行文件系统检查（如 `docker run --entrypoint` 列出文件 / `docker save` 检视层内容）
- **THEN** 镜像内无源码树、`target/`、protoc 工具二进制、`config.toml`、`local_data/` 或任何资产与密钥，仅含运行 `w3-relay` 所需的最小集合

### Requirement: 容器内 UDP 监听与宿主机可达

镜像 SHALL 默认以 `0.0.0.0:9000` 绑定并声明 UDP 9000；宿主机 MUST 经 UDP 端口映射访问，MUST NOT 把 TCP 当作 relay 传输通道（`UdpTransport::bind`，`crates/w3-relay/src/main.rs:97`）。

#### Scenario: UDP 端口映射后宿主机可达
- **WHEN** 以 `-p 9000:9000/udp` 启动容器并传入 `0.0.0.0:9000 2 --melee`
- **THEN** 容器内日志出现 `listening: address=0.0.0.0:9000 ... mode=melee`，宿主机经 UDP 9000 能与 relay 通信

#### Scenario: 缺省回环地址不适用
- **WHEN** 容器内仍用 CLI 缺省地址 `127.0.0.1:9000` 且未显式传 `0.0.0.0:9000`
- **THEN** 宿主机经端口映射无法访问；镜像默认参数 MUST 显式给出 `0.0.0.0:9000`，并在文档中说明该差异

### Requirement: CLI 参数兼容与 ENTRYPOINT 透传

镜像的 `ENTRYPOINT` SHALL 与 `crates/w3-relay/src/main.rs:3-6,32-91` 的参数顺序兼容：`<bind-address> <player-count> [--melee] [--startup-deadline <ticks>]` 由 `docker run` 原样透传，MUST NOT 改 CLI 解析或 Rust 源码。

#### Scenario: Melee 参数透传
- **WHEN** 执行 `docker run -p 9000:9000/udp <image> 0.0.0.0:9000 2 --melee`
- **THEN** relay 以 `mode=melee human_players=2` 启动，与 `cargo run -p w3-relay -- 0.0.0.0:9000 2 --melee` 语义一致

#### Scenario: 期限参数与非法参数
- **WHEN** 追加 `--startup-deadline <ticks>` 或传入未知参数
- **THEN** 前者按现有 CLI 生效、后者以英文结构化错误与非零退出显式失败（`main.rs:46-66`），容器行为与宿主直接运行一致

### Requirement: 文档与统一门禁

README / CONTRIBUTING 的 Docker 小节 SHALL 给出可照抄执行的 `docker build -f tools/docker/Dockerfile -t w3-relay .` / `docker run` 命令、UDP 端口映射与 `--melee` 用法；新增文本 MUST 满足 UTF-8 无 BOM / LF / 末尾换行 / 无行尾空格，统一门禁 MUST 保持通过（`CODEBUDDY.md §2` / §7）。

#### Scenario: 文档命令可照抄执行
- **WHEN** 按 Docker 小节逐条复制 `docker build -f tools/docker/Dockerfile -t w3-relay .` 与 `docker run -p 9000:9000/udp` 命令执行
- **THEN** 构建与启动成功、小节所述 `--melee` 用法与镜像实际行为一致，无需要额外猜测的参数

#### Scenario: 门禁命令验证
- **WHEN** 依次执行 `python tools/scripts/check_encoding.py`、`cargo fmt --all -- --check`、`python tools/scripts/verify_all.py`、`openspec validate docker-linux-server-support` 与 `python tools/scripts/verify_all.py --fingerprint docker-linux-server-support`
- **THEN** 编码 / 格式 / 资产扫描 / 决策纪要 / 规格校验通过（规格门 `status: pending` 的 fail-closed 信号除外，见 `decision-memo.md`），指纹输出为单行 64 位小写 hex

### Requirement: 确定性契约与依赖面零影响

本 capability MUST NOT 新增权威状态字段（故无需声明进入 FNV-1a 状态哈希或由 `SNAPSHOT_VERSION` 定义的快照），MUST NOT 改 `crates/w3-core/`、三版本号、`Cargo.lock`、CI 双平台矩阵，MUST NOT 发布镜像到 registry 或引入平台专属脚本文件（ADR 0001 / ADR 0002 / ADR 0005）。

#### Scenario: 零内核改动自证
- **WHEN** 检查实施前后 `git diff -- crates/w3-core/`、`git diff -- Cargo.lock` 与三版本号常量
- **THEN** 三处均无变化；`cargo test --workspace`（统一门禁内）保持全绿，不新增权威状态、不 bump `SNAPSHOT_VERSION`

#### Scenario: 交付面边界自证
- **WHEN** 检查 `git diff -- .github/workflows/ci.yml`、`git ls-files` 新增项与 `python tools/scripts/check_source_conventions.py` 输出
- **THEN** CI 双平台矩阵与 `python tools/scripts/verify_all.py` 入口不变、无镜像产物或资产入库、无 `.ps1` / `.sh` / `.bat` / `.cmd` 文件，`check_source_conventions.py` 通过
