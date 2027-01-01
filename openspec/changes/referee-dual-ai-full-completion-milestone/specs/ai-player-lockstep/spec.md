## ADDED Requirements

### Requirement: 裁判观战与双 AI 席位的子 change 序列与进度跟踪

系统 SHALL 以本总 change 为伞，把「房主裁判位 + 2 个令人发狂电脑 + 随机种族 + EI 地图」分解为协议零真人数配置 / 多 AI 目标权威态 / 房间电脑难度 / 随机种族派生 / 裁判观战 / relay 零真人大厅 / 双 AI 开局批 / 确定性回归 / EI 实跑验收 / 汇总收口十类子功能模块，每类 MUST 由独立子 change 走四件套 + 规格门 + Rust 实现 + CPU 回归 + 形态①反向验证 + 三类文档同步结论并归档；总纲 `tasks.md` MUST 逐项跟踪子 change 完成状态、MUST NOT 以总 change 自身的单条回归冒充子模块完成。AI 决策 MUST 落在既有 `run_ai` 各端重算接缝内，MUST NOT 作为独立命令注入联机 `CommandBatch` / 回放字节、MUST NOT 新增第二套 AI 决策源 / 随机流；裁判客户端 MUST NOT 占权威席或反写权威状态；新增权威状态字段 MUST 按 `CODEBUDDY.md §5` 四处同步并 bump 三版本号、golden hash 重取。业务规则 `R12.7` / `R12.5` / `R12.2` / `R12.4` / `R10.5`，1.0 范围 `S1`；裁判只读消费迷雾权威态按 `R10.5` 分槽、不反写；ADR 0001 / 0002 / 0004 / 0005；`docs/references/UPSTREAM.md` 矩阵 T1 / T4 / T5 / T6 / T7 与「参考优先级」。

#### Scenario: 子 change 逐个承接

- **WHEN** 按总纲新建某个子 change
- **THEN** 该 change MUST 声明所依据的参考项目固定提交逐锚对照、Rust 落点、CPU 回归与反向验证、三类文档同步结论，并在归档后由总纲 tasks 对应项勾选；子 change 2 MUST 以 `## MODIFIED Requirements` 就地更新主 spec「零或一个 AI 目标」与 v18 措辞为多目标 / v30，验收落点 `tasks.md` 3.1；子 change 2 MUST 以  就地更新主 spec「零或一个 AI 目标」与 v18 措辞为多目标 / v30，验收落点  3.1

#### Scenario: 总纲不冒充实现

- **WHEN** 总 change 自身只有总纲四件套与进度勾选
- **THEN** 结论 MUST NOT 写成「裁判 + 双 AI 形态已完整实现」，未完成子 change MUST 保持未勾选并如实登记

#### Scenario: 决策源唯一与裁判只读

- **WHEN** 任一子 change 把 AI 决策或裁判观战接入对局
- **THEN** 决策 MUST 经 `w3-core` 既有 `run_ai` 接缝按整数帧确定性重算，联机命令帧流 MUST 只承载真人命令、不含 AI 决策或脚本字节；裁判客户端 MUST 只读消费帧、不占权威席、不提交输入

### Requirement: 裁判观战总 change 归档条件与验收

系统 SHALL 仅在十个子 change 全部归档并合并主 specs、总纲 tasks 全勾、双 AI CPU 回归与 `cargo test -p w3-core --test determinism` 全绿、EI 地图房间路径实跑一局的日志证据齐全、`WC3-MELEE-RULES.md` 附录覆盖判定按人工拍板升级、真窗口 `8.x` 人工清单与 CI 双平台 / 双平台 golden hash 比对由人工 / VM 给出结论后，才允许归档本总 change；MUST NOT 以 CPU 回归 / 离屏截图 / 同机结果冒充「规则已完整实现 / 已人工验收」，AI 不代签。业务规则 `R12.7` / `R12.5` / `R12.2` / `R12.4`，1.0 范围 `S1`；`CODEBUDDY.md §3 / §5 / §8 / §9 / §10`。

#### Scenario: 归档前核对

- **WHEN** 提出归档本总 change
- **THEN** MUST 逐项核对十个子 change 的归档状态、总纲 tasks 勾选、主 specs 合并结果、EI 实跑证据、三类文档同步结论与人工验收清单，缺一项即不得归档

#### Scenario: 人工验收不代签

- **WHEN** CPU 回归与门禁给出全绿结果
- **THEN** 真窗口 `8.x` 清单与 CI 双平台 MUST 保持如实标注状态，未标通过的一律不冒充通过
