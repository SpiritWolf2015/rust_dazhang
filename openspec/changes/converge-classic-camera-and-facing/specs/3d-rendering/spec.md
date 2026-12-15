# Spec Delta

## ADDED Requirements

### Requirement: 朝向单源与 Z-up→Y-up 符号裁决

静态摆放实体与动态实体的朝向 SHALL 出自同一套朝向来源与同一坐标系手性约定，MUST NOT 由两条独立链各自烘焙 / 展开；Z-up→Y-up 的 yaw 符号两支候选 MUST 经本项目两套来源实测裁决并登记证据锚，裁决前 MUST NOT 冻结进规格 / 常量，坐标系反射（det=−1）MUST NOT 以参数微调掩盖。朝向全为表现层只读派生，零新增权威状态、不进 FNV-1a 状态哈希与由 `SNAPSHOT_VERSION`（`openspec/config.yaml` 口径当前 12，以 `crates/w3-core/src/snapshot.rs` 实测为准、本 change 零 bump）定义的快照（ADR 0002 §5 / ADR 0005）。

#### Scenario: 静态摆放与动态实体朝向同源

- **WHEN** 对同一单位分别走装配期静态摆放（主城 / 树 / 金矿）与每帧动态实体（5 农民）呈现路径，并以同一朝向值展开
- **THEN** 两条链由同一朝向来源与同一手性约定求出一致的局部 +X 世界指向，不出现一支烘焙顶点、另一支每帧展开各自取符号；CPU 回归直接复算两支的朝向夹角与局部 +X 世界指向并断言相等、缺同源来源即失败，且按只读视图稳定顺序展开、无墙钟 / `HashMap` 迭代顺序 / 表现层独立随机源

#### Scenario: yaw 符号裁决不预设结论

- **WHEN** 复核 Z-up→Y-up 的保手性旋转与含反射两支 yaw 候选及 270° 算例
- **THEN** 两支一律 `[待核]` 并各给可核验锚与「推荐 + 依据 + 代价 + 备选」，裁决依据是本项目两套来源的实测结果、非参考项目推断；裁决前规格 / 常量不选定任一支、不把反射手性当参数微调掩盖，裁决结论改变四件套任一 artifact 时按 `CODEBUDDY.md §8` 同步回查其余三份并重走规格门

#### Scenario: 朝向判据改坏验红

- **WHEN** 在测试内令静态摆放与动态实体两链取相反 yaw 符号，或把坐标系反射当作可调补偿量注入
- **THEN** 「静态摆放与动态实体朝向同源」判据在两类缺陷态均失败、正式态通过，元断言证明判据非恒真；缺陷态真经生产展开路径注入、缺陷态 / 修复态命令输出留 gitignored 本机 `target/`，无法构造缺陷态时在 `design.md` 登记理由与替代证据（`CODEBUDDY.md §5` 形态① / ②）

#### Scenario: 相机与朝向操作不改确定性

- **WHEN** 在改造后的相机上连续平移 / 缩放 / 旋转并推进若干整数逻辑帧，同时展开静态与动态实体朝向
- **THEN** 逐帧 `compute_state_hash()` 与 `capture_snapshot()` 字节和未操作相机的实例一致，`cargo test -p w3-core --test determinism` 全绿、`git diff -- crates/w3-core/` 为空、`SNAPSHOT_VERSION` 不 bump、golden hash 不变、零版本号 bump；`ScreenProjection` / `Camera::matrix` 仍同源、框选与拾取不出现第二套投影口径

#### Scenario: 真窗口人工清单待人工

- **WHEN** 复核真窗口人工观感清单（主城与 5 农民朝向、相机镜头角度与经典 / Warsmash 对照、高刷下逻辑帧恒定）
- **THEN** 逐项保持 `- [ ]` 与「待人工 / 不标通过」，不以 CPU 回归、离屏 A-B 截图或 CI 全绿覆盖人工验收，CI MUST NOT 声称已验证 GPU 窗口或真实画面，已知限制 / 无证据项如实标注未执行、不冒充通过
