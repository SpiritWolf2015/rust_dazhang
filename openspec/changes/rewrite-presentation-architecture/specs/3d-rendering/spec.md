# Spec Delta

## ADDED Requirements

### Requirement: 常驻实例与节点层的场景组织

表现层 SHALL 以常驻实例、节点、批次槽位与游标组织静态模型几何 / 呈现 / 场景，按只读视图稳定顺序复用槽位，MUST NOT 以每帧重建整份顶点流作为唯一展开方式（ADR 0002 §5 / ADR 0005）。相机 / 节点常驻矩阵、逆旋转向量与 dirty 门控 MUST 由 setter 置 dirty、仅 dirty 时重算并清 dirty。

#### Scenario: 常驻槽位跨帧复用与稳定顺序

- **WHEN** 连续重绘含 4 族实体、静态树 / 装饰物与迷雾遮罩的画面
- **THEN** 实例 / 节点 / 批次以常驻游标复用既有槽位、`clear()` 只置 `count=0` 后按稳定顺序回填，不产生每帧全量顶点流重建；无墙钟 / `HashMap` 迭代顺序 / 表现层独立随机源；CPU 回归以容量 / 分配计数与稳定顺序断言守住，`cargo test -p w3-render` 相关用例全绿

#### Scenario: dirty 门控的相机与节点重算

- **WHEN** 相机 setter 置 dirty 后推进一帧，随后相机与只读视图不变连续重绘若干帧
- **THEN** 仅 dirty 帧重算 4 组矩阵、`inverseRotation` 共轭与 7 组 `billboardedVectors` 并清 dirty，静止帧复用缓存；`anyBillboarding` 类条件 MUST 强制逐帧重算节点朝向；CPU 回归断言重算次数与相机变化前后射线夹角，`cargo test -p w3-client` 相关用例全绿

#### Scenario: 节点层局部旋转与世界矩阵语义

- **WHEN** 相机位姿变化使 billboard 节点 dirty 并触发 `recalculateTransformation`
- **THEN** 局部旋转由相机逆旋转射线与父级逆旋转复合求出、落在节点局部旋转而非整棵树变换或投影矩阵，`worldMatrix = parent.worldMatrix · localMatrix` 且保留 pivot / scale、法线同步；`ScreenProjection` / `Camera::matrix` 仍同源、框选与拾取不出现第二套投影口径

### Requirement: 常驻组织的表现层只读与确定性边界

常驻实例 / 节点 / 批次 / 矩阵 / 相机位姿 SHALL 只从只读 `WorldView`、只读 `Snapshot` 与表现层只读派生构造，MUST NOT 反写 `RtsMatch`，MUST NOT 进 FNV-1a 状态哈希 / `first_difference()` / 由 `SNAPSHOT_VERSION`（以 `crates/w3-core/src/snapshot.rs` 实测为准、本 change 零 bump，避免写死存量陈旧数值）定义的快照。本 change **零新增权威状态，故无需扩展状态哈希与快照字段集合**；若将来新增权威状态 MUST 同时进入二者并跑 `cargo test -p w3-core --test determinism`（ADR 0002 §5）。

#### Scenario: 相机操作与常驻状态不改确定性

- **WHEN** 在改造后的相机上连续平移 / 缩放 / 旋转并推进若干整数逻辑帧
- **THEN** 逐帧 `compute_state_hash()` 与 `capture_snapshot()` 字节和未操作相机的实例一致，`cargo test -p w3-core --test determinism` 全绿、`git diff -- crates/w3-core/` 为空、`SNAPSHOT_VERSION` 以 `snapshot.rs` 实测为准、本 change 零 bump（不写死 12 也不写死 19）、golden hash 不变、零版本号 bump

#### Scenario: 单一 owner 与真实资产零入库边界

- **WHEN** 核对本 change 的改动文件清单与 `git status --short`
- **THEN** 仅 `crates/w3-render/` / `crates/w3-client/` 表现层文件（`client-owner` 单一 owner）；`w3-core` / `w3-net` / `w3-relay` / `Cargo.lock` / CI / 工具脚本 / `docs/` / `.codebuddy/` 零改动，仅归档前 `port-doc-syncer` 按 `tasks.md` 契约回写 `docs/porting/**`；仓库无任何 MPQ 派生数据 / 真实导出 JSON / glTF / PNG / 音效入库，离屏 A-B 图与截图留 gitignored 本机 `target/`（ADR 0001）

#### Scenario: 顶点布局与着色器口径不预设结论

- **WHEN** 复核 `SceneVertex`（60B）、`scene.wgsl` 的 `Globals` / `VertexInput` 与 `VertexBufferLayout`
- **THEN** 呈现与拾取仍共用同源投影、至多一套顶点布局口径；三者「是否零改动」以 `design.md`「## Open Questions」的人拍板结论为准，本 change 不预设零改动也不擅自改写权威定义，结论改变四件套时按 `CODEBUDDY.md §8` 同步回查其余三份并重走规格门

### Requirement: 常驻组织反向验证、离屏 A-B 与人工验收边界

新增 / 修改的常驻组织回归 MUST 证明缺陷态失败、修复态通过（`CODEBUDDY.md §5`）：以测试内反例元断言或 A-B 对照覆盖「退回每帧重建顶点流」与「相机变化后不更新」两类退化，缺陷态须真经生产展开路径注入；仅「全绿」不算完成。真窗口人工观感一律「待人工 / 不标通过」，CI MUST NOT 声称已验证 GPU 窗口或真实画面。

#### Scenario: 改坏验红

- **WHEN** 在测试内把常驻组织退化为每帧重建顶点流，或令相机变化后不更新节点朝向 / 矩阵
- **THEN** 「常驻槽位跨帧复用」与「dirty 门控的相机与节点重算」判据在两类缺陷态均失败、正式态通过，元断言证明判据非恒真；缺陷态 / 修复态命令输出留档，无法构造缺陷态时在 `design.md` 登记理由与替代证据

#### Scenario: 全量门禁与离屏 A-B

- **WHEN** 收尾执行 `cargo fmt --all -- --check`、`cargo test --workspace`、`cargo test -p w3-core --test determinism`、`python tools/scripts/check_encoding.py`、`openspec validate rewrite-presentation-architecture --strict`、`python tools/scripts/verify_all.py` 与 `render_probe` 离屏 A-B 对照
- **THEN** 门禁全绿、四件套指纹不漂移（`status: pending` 期 `spec_gate_check()` 报红属预期 fail-closed、不绕过），离屏对照显示相机变化后树冠朝向随视角更新且常驻组织不失真；离屏图不入库、不冒充真窗口观感验收

#### Scenario: 真窗口人工清单待人工

- **WHEN** 复核真窗口人工观感清单
- **THEN** 逐项保持 `- [ ]` 与「待人工 / 不标通过」，不以 CPU 回归、离屏 A-B 截图或 CI 全绿覆盖人工验收，已知限制 / 无证据项如实标注未执行、不冒充通过
