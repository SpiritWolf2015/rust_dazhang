# docker-export-container Specification

## Purpose
定义以容器镜像构建并运行离线 `w3-export` 导出器的交付契约：独立多阶段镜像只承接二进制、构建上下文与最终镜像守住 ADR 0001 零资产边界、MPQ 只读卷与产物可写卷由运行时提供、CLI 参数与现有入口兼容，且不改变 ADR 0002 确定性契约与导出格式语义。本规范只锁定可观察的容器化交付行为，导出格式 / schema / 解析语义仍以 `openspec/specs/native-asset-export/spec.md` 为准。

> 相关 ADR：ADR 0001（资产 / 法律）、ADR 0002（确定性契约）、ADR 0003（范围与分期）。本 change 为非玩法 change，不引用 `docs/references/WC3-MELEE-RULES.md` 的 `R-x.y`。

## Requirements

### Requirement: 独立多阶段镜像只承接 `w3-export` 二进制

系统 SHALL 提供独立多阶段 `Dockerfile.export`：builder 以 `rust:slim-trixie` 与 `RUSTUP_TOOLCHAIN=stable` 执行 `cargo build --release -p w3-export`，runtime 以 `debian:trixie-slim` 只 `COPY --from=builder` 承接 `w3-export` 二进制并声明 `ENTRYPOINT ["w3-export"]`；构建 MUST NOT 依赖宿主预装 Rust、MUST NOT 引入 protoc 供应逻辑或 `w3-net` 构建前提（`crates/w3-export/Cargo.toml:16-19`），MUST NOT 修改现有 `Dockerfile`（ADR 0005 无关）。

#### Scenario: docker build 产出可运行镜像
- **WHEN** 在仓库根执行 `docker build -f tools/docker/Dockerfile.export -t w3-export .`，构建上下文含 `Cargo.toml` / `Cargo.lock` / `rust-toolchain.toml` 与 `crates/w3-export/**`
- **THEN** builder 内 `cargo build --release -p w3-export` 成功、构建以零退出码产出 runtime 镜像，`docker run --rm --entrypoint w3-export w3-export` 可执行且不含源码树、`target/` 或构建工具链

#### Scenario: 不触及现有服务器镜像定义
- **WHEN** 检查 `git diff -- Dockerfile`、构建日志中 protoc 相关步骤与 `Dockerfile.export` 的 builder 依赖清单
- **THEN** 现有 `Dockerfile` diff 为空、构建日志无 `libprotoc 31.1` / `setup_protoc.py` 步骤、`crates/w3-export/Cargo.toml:16-19` 仅 `flate2` / `crc32fast`，与 `w3-relay` 镜像的 protoc 31.1 口径互不影响

### Requirement: 构建上下文与最终镜像零资产边界

`tools/docker/Dockerfile.export.dockerignore` 与 `tools/docker/Dockerfile.dockerignore` 双真值（两份 Dockerfile-specific ignore 内容一致、与各自 Dockerfile 同目录、优先于上下文根 `.dockerignore`、排除规则路径语义仍相对构建上下文根）SHALL 使 `tools/docker/Dockerfile.export` 的构建上下文与最终镜像 MUST NOT 含 MPQ / MPQ 派生 YAML / PNG / GLB / 音效 / `config.toml` / `local_data/` / 密钥 / 宿主机绝对路径；镜像定义 MUST NOT 写死任何宿主机目录或用 `COPY` 把本机数据烤进镜像层（ADR 0001）。

#### Scenario: 构建上下文内容检查
- **WHEN** 检查 `tools/docker/Dockerfile.export.dockerignore` 生效后 `docker build -f tools/docker/Dockerfile.export -t w3-export .` 传入的上下文文件清单
- **THEN** 清单不含 `target/`、`.git/`、`local_data/`、`config.toml`、`*.mpq` / `*.blp` / `*.mdx` / `*.slk` 等禁入后缀与导出目录、密钥类文件（`tools/docker/Dockerfile.export.dockerignore:10-77` 与 `tools/docker/Dockerfile.dockerignore:10-77` 双真值一致，排除规则路径语义仍相对构建上下文根）

#### Scenario: 最终镜像内容检查
- **WHEN** 对产出的 runtime 镜像执行文件系统检查（`docker run --entrypoint` 列文件 / `docker save` 检视层内容）
- **THEN** 镜像内无 `/mpq` / `/out` / `/build` 预置数据、无 `config.toml` / `local_data/`、无游戏资产或派生产物、无密钥与宿主机绝对路径，仅含运行 `w3-export` 所需的最小集合（Debian 基础镜像自带的系统文件不属游戏资产）

### Requirement: MPQ 只读卷与产物可写卷由运行时提供

容器运行 SHALL 以 `-v <本机 MPQ 目录>:/mpq:ro` 提供只读 MPQ 输入、以 `-v <本机输出目录>:/out` 提供可写产物卷；MPQ 与派生产物 MUST NOT 进入镜像层、MUST NOT 被提交进仓库或随发行物分发，容器定义 MUST NOT 写死宿主机绝对路径（ADR 0001 / `openspec/specs/native-asset-export/spec.md:38-40`）。

#### Scenario: 只读 MPQ 卷
- **WHEN** 以只读卷挂载玩家本机 MPQ 目录运行容器，并在容器内尝试向 MPQ 挂载点写入
- **THEN** 导出器可读归档字节（`--list` / `--verify-pkware` 成功），写入被只读挂载拒绝，镜像层与 `git status --short` 均无新增 MPQ 或派生文件

#### Scenario: 产物可写卷
- **WHEN** 以可写卷挂载本机输出目录并运行 defs / map / assets 任一导出命令
- **THEN** 产物只落在宿主机对应输出目录、容器内产物卷与宿主目录一致、不入库且不被 `python tools/scripts/verify_all.py::asset_scan()` 检出的跟踪列表收录

### Requirement: CLI 参数透传与三类导出行为一致

`ENTRYPOINT` SHALL 把 `docker run <image>` 之后的参数原样透传给 `crates/w3-export/src/main.rs:31-99` 的 CLI（`--mpq` 可重复且后者优先、`--list` / `--verify-pkware` / `--extract` / `--out` / `--defs-dir` / `--map` / `--map-dir` / `--assets-dir` / 可重复 `--include`）；defs / map / assets 三类 `docker run` MUST 与宿主直接运行同一 CLI 语义一致，MUST NOT 改 Rust 导出实现、格式语义或 schema。

#### Scenario: defs 导出
- **WHEN** 执行 `docker run --rm -v <本机 MPQ 目录>:/mpq:ro -v <本机输出目录>:/out w3-export --mpq /mpq/<archive> --defs-dir /out/tables`
- **THEN** 表按既有 CLI 优先级合并导出到 `/out/tables`，与 `cargo run -p w3-export -- --mpq <本机归档> --defs-dir <本机输出目录>` 的输出文件名 / 大小 / 关键表 sha256 逐字节一致

#### Scenario: map 导出
- **WHEN** 执行 `docker run --rm -v <本机 MPQ 目录>:/mpq:ro -v <本机输出目录>:/out w3-export --map /mpq/<file.w3x> --map-dir /out/maps/<slug>`
- **THEN** 地图 YAML 产物落到 `/out/maps/<slug>`、`exported map` 日志与宿主直接运行一致，不要求 `config.toml`

#### Scenario: assets 导出与显式失败语义
- **WHEN** 执行 `docker run --rm -v <本机 MPQ 目录>:/mpq:ro -v <本机输出目录>:/out w3-export --mpq /mpq/<archive> --assets-dir /out/assets [--include <子串>]`，并观察 `asset export summary` 与退出码
- **THEN** 失败项逐条列出、非空 `failed` 时以英文 `asset export completed with N failed assets` 与非零退出显式失败、不静默降级（`crates/w3-export/src/main.rs:146-166`），容器退出码与宿主直接运行一致

#### Scenario: 未知参数
- **WHEN** 传入未知参数或互斥参数组合
- **THEN** 以英文结构化错误与非零退出显式失败（`main.rs:97,111-113,131-134,213`），容器行为与宿主直接运行一致、错误文本不含宿主机绝对路径

### Requirement: 文档命令可照抄与统一门禁

README / CONTRIBUTING 的导出器容器小节 SHALL 给出可照抄执行的 `docker build -f tools/docker/Dockerfile.export -t w3-export .` 与 defs / map / assets 三类 `docker run`（含只读 / 可写卷参数）；新增文本 MUST 满足 UTF-8 无 BOM / LF / 末尾换行 / 无行尾空格，统一门禁 MUST 保持通过（`CODEBUDDY.md §2` / §7）。

#### Scenario: 文档命令可照抄执行
- **WHEN** 按容器小节逐条复制 build 与三类 `docker run` 命令执行
- **THEN** 构建与三类导出均按所述参数成功、无需要额外猜测的参数，小节所述卷约定与镜像实际行为一致

#### Scenario: 门禁命令验证
- **WHEN** 依次执行 `python tools/scripts/check_encoding.py`、`cargo fmt --all -- --check`、`python tools/scripts/verify_all.py`、`openspec validate docker-export-container` 与 `python tools/scripts/verify_all.py --fingerprint docker-export-container`
- **THEN** 编码 / 格式 / 资产扫描 / 决策纪要 / 规格校验通过（规格门 `status: pending` 的 fail-closed 信号除外，见 `decision-memo.md`），指纹输出为单行 64 位小写 hex

### Requirement: 确定性契约与依赖面零影响

本 capability MUST NOT 新增权威状态字段（故无需声明进入 FNV-1a 状态哈希或由 `SNAPSHOT_VERSION` 定义的快照），MUST NOT 改 `crates/**` / 三版本号 / `Cargo.lock` / CI 双平台矩阵 / 导出产物 schema，MUST NOT 发布镜像到 registry 或引入 `.ps1` / `.sh` / `.bat` / `.cmd` 平台专属脚本文件（ADR 0001 / ADR 0002）。

#### Scenario: 零内核改动自证
- **WHEN** 检查实施前后 `git diff -- crates/w3-core/`、`git diff -- crates/w3-export/`、`git diff -- Cargo.lock` 与三版本号常量
- **THEN** 三处均无变化；三版本号仍为当前核对值 19（`crates/w3-core/src/snapshot.rs:159-160`、`crates/w3-net/src/packet.rs:97`），`cargo test --workspace`（统一门禁内）保持全绿，不新增权威状态、不 bump `SNAPSHOT_VERSION`、不声称 macOS / ARM64 / 其它 rustc 已验证

#### Scenario: 交付面边界自证
- **WHEN** 检查 `git diff -- .github/workflows/ci.yml`、`git ls-files` 新增项与 `python tools/scripts/check_source_conventions.py` 输出
- **THEN** CI 双平台矩阵与 `python tools/scripts/verify_all.py` 入口不变、无镜像产物 / MPQ 派生资产 / `config.toml` / `local_data/` / 密钥入库、无平台专属脚本后缀，且无 registry 发布步骤
