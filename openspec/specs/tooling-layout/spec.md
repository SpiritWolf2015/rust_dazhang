# tooling-layout Specification

## Purpose

定义工具脚本与 Docker 交付文件分层布局的可核验行为契约：唯一落点、两条 `-f` 构建命令、双 Dockerfile-specific ignore 真值一致性、统一门禁入口与 CI 双平台入口，并界定史料不改与零确定性影响的边界（ADR 0001 / ADR 0002）。

## Requirements

### Requirement: 唯一分层落点

系统 SHALL 把 Docker 交付文件集中在 `tools/docker/` 四文件、把 16 个 `.py` 与 `code_budget_baseline.json` 集中在 `tools/scripts/`；仓库根 MUST NOT 再含 `Dockerfile` / `Dockerfile.export` / `.dockerignore`，`tools/` 根 MUST NOT 再含 `.py` / `code_budget_baseline.json`。本 capability 零新增权威状态，故无需进入 FNV-1a 状态哈希与由 `SNAPSHOT_VERSION` 定义的快照（当前 12，`CODEBUDDY.md §5`；`verification-cli/spec.md:12` 史料记 3，本 change 不判定 / 不 bump 版本号）。

#### Scenario: 新落点齐备与旧落点清零

- **WHEN** 迁移完成后核对文件落点
- **THEN** `Glob pattern="tools/docker/{Dockerfile,Dockerfile.export,Dockerfile.dockerignore,Dockerfile.export.dockerignore}"` 命中 4 个文件；`Glob pattern="tools/scripts/*.py"` 命中 16 个、`tools/scripts/code_budget_baseline.json` 存在；`Glob pattern="{Dockerfile,Dockerfile.export,.dockerignore}"` 与 `Glob pattern="tools/*.py"` 均零命中；`git status --short` 显示旧路径删除 / 新路径新增成对出现

#### Scenario: 构建上下文仍为仓库根

- **WHEN** 核对 `tools/docker/Dockerfile` 与 `tools/docker/Dockerfile.export` 的 builder 段
- **THEN** `Grep pattern="COPY . \." path="tools/docker/Dockerfile"` 命中且 `WORKDIR` 未变；两条 Dockerfile 的 `COPY . .` 仍取 `Cargo.toml` / `Cargo.lock` / `crates/**`；构建上下文 MUST NOT 收进 `tools/docker/`

### Requirement: 两条带 -f 的镜像构建命令

系统 SHALL 以 `docker build -f tools/docker/Dockerfile -t w3-relay .` 与 `docker build -f tools/docker/Dockerfile.export -t w3-export .` 为唯一可照抄构建命令；`-f` 路径 MUST 相对仓库根，末尾 `.` MUST 保持构建上下文为仓库根（ADR 0001）。

#### Scenario: 命令字面全仓一致

- **WHEN** 核对 README / CONTRIBUTING 的 Docker 小节与两个 Docker 主 spec 的命令字面
- **THEN** `Grep pattern="docker build -f tools/docker/Dockerfile -t w3-relay \\.|docker build -f tools/docker/Dockerfile.export -t w3-export \\." path="."` 命中两条口径；`Grep pattern="docker build -f Dockerfile.export|docker build -f Dockerfile |docker build -t w3-relay" path="openspec/specs/"` 返回零命中；`openspec/specs/docker-linux-server-support/spec.md:13,58,61` 与 `docker-export-container/spec.md:15,68` 的 `docker build` 字面同步到 `-f tools/docker/` 口径

### Requirement: 双 Dockerfile-specific ignore 真值一致性

两份 ignore MUST 与各自 Dockerfile 同目录、命名 `<Dockerfile名>.dockerignore`，内容 MUST 含原 72 行 `.dockerignore` 清单的逐字副本且彼此一致；只在头部 MUST **新增**双真值口径注释、清单任何一行 MUST NOT 改；排除规则路径语义 MUST 相对构建上下文根而非 Dockerfile 目录；`tools/docker/Dockerfile.export` 的失效单一真值注释口径 MUST 改为「双真值」（ADR 0001）。

#### Scenario: 逐字复制与双真值注释

- **WHEN** 核对两份 ignore 与 Dockerfile 注释
- **THEN** `tools/docker/Dockerfile.dockerignore` 与 `tools/docker/Dockerfile.export.dockerignore` 各含原 `.dockerignore` 72 行清单的逐字副本（仅在头部**新增**双真值口径注释，新增行不计入清单）、两份之间 `diff` 为空；`Grep pattern="双真值"` 分别以 `path="tools/docker/Dockerfile.export"`、`path="tools/docker/Dockerfile.dockerignore"`、`path="tools/docker/Dockerfile.export.dockerignore"` 为限均命中；收窄判据 `Grep pattern="构建上下文复用现有|复用现有 .?\\.dockerignore"` 以同样三个 `path` 为限均零命中；**显式豁免** `tools/docker/Dockerfile:17` 的 protoc 31.1 单一真值（随 B0 搬入 `tools/docker/`、与 `.dockerignore` 无关）与 `openspec/specs/ci-protoc-provisioning/spec.md:23` 的「#### Scenario: 31.1 单一真值口径不被升级」（B2 白名单外的主 spec 身份键），两者零改动理由均为 protoc 版本语义、非本次 `.dockerignore` 真值口径；`openspec/specs/docker-linux-server-support/spec.md` 与 `docker-export-container/spec.md:24,27,28`（含 `:28` 的 `.dockerignore:5-72` 锚）同步改写

#### Scenario: 零资产边界不受位置影响

- **WHEN** 核对排除规则语义与资产扫描
- **THEN** 排除项仍相对上下文根（`target/` / `.git/` / `local_data/` / `config.toml` / `*.mpq` / `*.blp` / `*.mdx` / `*.slk` 等，`openspec/specs/docker-export-container/spec.md:28`）；`python tools/scripts/verify_all.py` 的 `asset_scan()` 通过、根 `.gitignore` 零改动、`git ls-files` 无禁入后缀或密钥 / 资产入库（ADR 0001）

### Requirement: 统一门禁入口与脚本自洽

系统 SHALL 以 `python tools/scripts/verify_all.py` 为统一门禁入口；6 个脚本的 `ROOT` 推导 MUST 指向仓库根，`check_source_conventions.py` 的平台专属脚本后缀门禁 MUST 扫 `tools/scripts/`，`check_encoding.py` 的 `git ls-files` + CWD=ROOT 口径 MUST 由调用方以新路径调用；`test_*.py` 同目录 import MUST 不断（`CODEBUDDY.md §2`）。

#### Scenario: 新路径门禁可执行

- **WHEN** 在仓库根依次执行 `python tools/scripts/check_encoding.py`、`python tools/scripts/check_source_conventions.py`、`python tools/scripts/verify_all.py --fingerprint tools-scripts-docker-layout`
- **THEN** 三条命令退出码均为 0；`--fingerprint` 输出单行 64 位小写 hex 且不写任何文件（`openspec/specs/verification-cli/spec.md:10,12`）；`python tools/scripts/check_code_budget.py` 仍能定位 `tools/scripts/code_budget_baseline.json`

#### Scenario: 脚本门禁不空转与同目录 import 不断

- **WHEN** 核对 `tools/scripts/check_source_conventions.py` 的 `tools_dir` 与 `tools/scripts/test_*.py` 的 import
- **THEN** 平台专属后缀扫描目标为 `tools/scripts/`，构造一个临时 `.ps1` / `.sh` 后缀探针时该门禁英文报错非零退出、删除探针后通过；`python tools/scripts/test_verify_all.py` 与其余 `test_*.py` 全部通过、无 `ModuleNotFoundError`

### Requirement: CI 双平台入口与权限配置同步

CI 的 `verify` / `conventions` job MUST 在 Windows / Linux 双平台矩阵跑同一 `python tools/scripts/verify_all.py` 入口，六条 `run:` 字面 MUST 同步；`.codebuddy/settings.json` 两条 allow 与一条 PreToolUse hook 三行 MUST 由用户手动同步，`tools/docker/Dockerfile` 内 `RUN python3 tools/setup_protoc.py` MUST 改为 `tools/scripts/` 口径（ADR 0001 / `CODEBUDDY.md §4`）。

#### Scenario: 双平台入口与残留清零

- **WHEN** 核对 `.github/workflows/ci.yml` 与 `.codebuddy/settings.json`
- **THEN** `Grep pattern="python tools/scripts/" path=".github/workflows/ci.yml"` 命中六条 `run:`（`:30,33,39,42,61,77`）；`Grep pattern="python tools/(?!scripts/)" path=".github/workflows/ci.yml"` 零命中；双平台 `matrix` 不变；`.codebuddy/settings.json:19,20,52` 三条指向 `tools/scripts/`，失效窗口内 `python tools/scripts/guard_git_remote.py` 由 PreToolUse hook 可调用

#### Scenario: 史料与指纹集合边界

- **WHEN** 迁移后跑统一门禁并核对史料
- **THEN** `python tools/scripts/verify_all.py` 输出 `Verification OK`、`spec_gate_check()` 不报 `fingerprint mismatch`；`git diff -- openspec/changes/fix-ei-start-and-minimap/ -- openspec/changes/p12-ability-doc-reconciliation/ -- openspec/changes/p13-ability-full-roster/ -- openspec/changes/p14-ai-workflow-guardrails/ -- openspec/changes/p15-presentation-evidence-workflow/ -- openspec/changes/p16-reverse-engineering-workflow/ -- openspec/changes/p17-melee-mechanism-alignment/ -- openspec/changes/archive/ -- docs/references/WC3-MELEE-RULES.md` 为空；`openspec validate --all` 通过

### Requirement: 零玩法语义与零确定性影响

本 capability MUST NOT 改 `crates/**`、MUST NOT bump 三版本号、MUST NOT 新增依赖 / 资产 / 密钥、MUST NOT 实现任何玩法规则编号 `R-x.y`；ADR 0002 的帧序 / 命令排序 / 状态哈希 / 快照契约与已验证的 Windows / Debian 12 x86_64 逐字节比对结论 MUST 不受影响。

#### Scenario: 权威状态与门禁零改动自证

- **WHEN** 核对 `crates/**` 与确定性门禁
- **THEN** `git diff -- crates/` 为空；三版本号不变、`SNAPSHOT_VERSION` 不变；`CODEBUDDY.md §5` 硬门禁与形态①反向验证不适用，故 tasks **不含** `cargo test -p w3-core --test determinism` 重跑任务；`python tools/scripts/verify_all.py` 内 `cargo test --workspace` 仍通过、不得据本 change 声称跨平台确定性全平台达成

#### Scenario: 真容器验收待人工

- **WHEN** 在有 Docker 的环境按两条 `-f` 命令实构建
- **THEN** 由人工验证 BuildKit Dockerfile-specific ignore 生效、镜像零资产边界与 `docker run` 可执行；本机 `docker: command not found`（命令输出），本仓库 MUST NOT 把真容器验收标为通过，结论登记在 `decision-memo.md`「待确认项」
