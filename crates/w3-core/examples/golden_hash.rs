//! 跨平台 golden-hash 基线工具（ADR 0002 的验证入口，change `cross-platform-golden-hash`）。
//!
//! 本 example 完全离线：固定配置、固定命令脚本、固定帧数，全部输入都是编译期常量，
//! 不读文件 / 网络 / 环境变量 / 命令行参数 / 标准输入，不使用墙钟、随机数、窗口或资产。
//! 只调用 `w3-core` 的公开 API，不新增、不改写任何权威状态，也不改动内核实现。
//!
//! 输出是逐帧绝对哈希文本，供 Windows 与 Linux 两端逐字节 diff：
//! - 每帧一行 `frame=<十进制帧号> hash=0x<16 位定宽小写十六进制>`；
//! - 末尾有且仅有一行汇总 `frames=<N> final_hash=0x<016x> schema=<编译期常量>`；
//! - 所有行以 LF 结束，不含时间戳、路径、主机名或工具链探测值等平台相关信息。
//!
//! P8.5a 基线：新增英雄复活三组权威状态进入 `compute_state_hash()`、复活
//! 冻结常量段进入 `compute_defs_hash()`，逐帧哈希布局实质变化，故基线必变。
//! 当时的 Windows 侧取值为 `final_hash=0xada6506e1da36c11`、整份文本 sha256
//! `8b48b8f2035bd7dc3df4b37c8e21c9d896cdc6caa2a367c5dc23f3df04fc99a3`
//! （41 行 / 1371 字节）。
//!
//! P8.5b 基线重取（Q1 / Q7 / tasks 7.3）：新增主城升级三组权威状态进入
//! `compute_state_hash()`、主城升级冻结常量段 + 类别 / tier 需求链进入
//! `compute_defs_hash()`，`SNAPSHOT_VERSION` / `SIM_VERSION` bump 4→5，
//! 逐帧哈希布局再次实质变化，故基线必变、不沿用 P8.5a v4 值、不声称逐字节
//! 不变。本文件输出格式未变，`GOLDEN_SCHEMA` 仍为 `golden-hash/1`；记录值
//! 仅作人工比对留档，不作自动断言。
//!
//! Windows 侧（Windows 11 / x86_64 / rustc 1.99.1）按新实现重取：
//! - 41 行 / 1371 字节，`final_hash=0xce89a7baf4d711ec`；
//! - 整份文本 sha256 `202b7490f94cbc059a266c1663fc21e847e55ebb2c3620750f4346855475742c`。
//! ADR 0002 复核记录与 P8.5a 的旧值（`final_hash=0x3d7e4312f63844e5` /
//! `0xada6506e1da36c11`）已失效，不沿用、不声称逐字节不变。
//! **Debian 12 x86_64 侧 v4 / v5 离线逐字节比对仍待人工 / VM 执行；macOS、
//! 其它 CPU 架构（ARM64 等）与其它 rustc 版本仍属待验证项**，不得据本记录
//! 扩大为跨平台确定性结论或声称本 change 有新验证（Q7）。
//!
//! P8.5c 基线重取（Q4 / Q12 / tasks 7.5）：新增野怪 / 营地 / 中立归属 /
//! leash 状态机 / 掉落事实 / 地面物品 / 物品实例 / 击杀收益登记 / 确定性
//! 随机码消费序列等权威状态进入 `compute_state_hash()`，野怪冻结常量段 /
//! 营地脚本 / 掉落表分层 / 中立类别登记进入 `compute_defs_hash()`，
//! `SNAPSHOT_VERSION` / `SIM_VERSION` bump 5→6，逐帧哈希布局再次实质
//! 变化，故基线必变、不沿用 P8.5b v5 值、不声称逐字节不变。
//!
//! Windows 侧（Windows 11 / x86_64 / rustc 1.99.1）按 v6 实现重取：
//! - 41 行 / 1371 字节，`final_hash=0xc802b63cd6c55b74`；
//! - 整份文本 sha256 `c5927605d534348e4e92db6ecb4042a42abfa7cd9077fe70da5283717c4f7d7e`。
//! 上文 P8.5b 的 `final_hash=0xce89a7baf4d711ec` 已失效，不沿用。
//! **Debian 12 x86_64 侧 v4 / v5 / v6 逐字节离线比对仍待人工 / VM 执行；
//! macOS、其它 CPU 架构（ARM64 等）与其它 rustc 版本仍属待验证项**，
//! 不得据本记录扩大为跨平台确定性结论或声称本 change 有新验证（Q12）。
//!
//! P8.5d 基线重取（Q4 / Q12 / tasks 3.4）：新增顶层权威状态 `item_shop`
//! （六格定长实例背包 / 复活死亡背包 / 拾取购买使用丢弃移交售卖事实 /
//! 商店库存与刷新计数 / 回城传送施法帧目标次数 / 随机码消费序列 / 购买
//! 扣费登记）进入 `compute_state_hash()`，商店 / 道具 / 回城冻结定义段
//! 进入 `compute_defs_hash()`，`ItemInstanceState` 扩展 `holder` / `slot`，
//! `SNAPSHOT_VERSION` / `SIM_VERSION` bump 6→7，逐帧哈希布局再次实质
//! 变化，故基线必变、不沿用 P8.5c v6 值、不声称逐字节不变。
//!
//! Windows 侧（Windows 11 / x86_64 / rustc 1.99.1）按 v7 实现重取：
//! - 41 行 / 1371 字节，`final_hash=0x940cb016f6630f1e`；
//! - 整份文本 sha256 `d6c0c944d6ac3397cd16995ab82bce3243ecd7673d4788fec336c332936aaa41`。
//! 上文 P8.5c v6 的 `final_hash=0xc802b63cd6c55b74` 已失效、不沿用、
//! 不声称逐字节不变。**Debian 12 x86_64 侧 v4 / v5 / v6 / v7 逐字节
//! 离线比对仍待人工 / VM 执行；macOS、其它 CPU 架构（ARM64 等）与其它
//! rustc 版本仍属待验证项**，不得据本记录扩大为跨平台确定性结论或
//! 声称本 change 有新验证（Q12）；不声称 Debian 12 侧 v4 / v5 /
//! v6 / v7 逐字节比对已完成。
//!
//! P8 → P9 基线重取（Q2 / Q3 / Q5' / tasks 3.3 / 4.4）：新增 `w3-core`
//! 顶层权威状态 `faction_mechanics` 进入 `compute_state_hash()`，
//! 族特色机制冻结常量段 + 回血条件定义层类别登记进入
//! `compute_defs_hash()`，`SNAPSHOT_VERSION` / `SIM_VERSION` bump 7→8，
//! 逐帧哈希布局再次实质变化，故基线必变、不沿用 P8.5d v7 值、
//! 不声称逐字节不变。本文件输出格式未变，`GOLDEN_SCHEMA` 仍为
//! `golden-hash/1`；记录值仅作人工比对留档，不作自动断言。
//!
//! Windows 侧（Windows 11 / x86_64 / rustc 1.99.1）按 v8 实现重取：
//! - 41 行 / 1371 字节，`final_hash=0x0b53a047b1f8e5e0`；
//! - 整份文本 sha256 `aa0754e2640badd6fb93cbfeb7b73cdb54fcc70d4497a50ca29d2c84d9d628d4`。
//! 上文 P8.5d v7 的 `final_hash=0x940cb016f6630f1e` 已失效、不沿用、
//! 不声称逐字节不变。**Debian 12 x86_64 侧 v4 / v5 / v6 / v7 / v8
//! 逐字节离线比对仍待人工 / VM 执行；macOS、其它 CPU 架构（ARM64 等）
//! 与其它 rustc 版本仍属待验证项**，不得据本记录扩大为跨平台确定性
//! 结论或声称本 change 有新验证（Q5' / Q8'）；不声称 Debian 12 侧
//! v4 / v5 / v6 / v7 / v8 逐字节比对已完成。
//!
//! P11 基线重取（Q3 / Q4 / Q5 / Q8 / tasks 7.3）：新增 `WorldGameplayState.abilities`
//! 技能系统权威运行态（zone / 召唤 / 光环受益集 / 被动 proc / 变身 /
//! buff 分类 / 链接 / `rng_draws` / 进行中施法）进入 `compute_state_hash()`，
//! 技能清单 / 行为目录 / buff 分类 / 冻结常量段进入 `compute_defs_hash()`，
//! `SNAPSHOT_VERSION` / `SIM_VERSION` bump 8→9，逐帧哈希布局再次实质变化，
//! 故基线必变、不沿用 P9 v8 值 `0x0b53a047b1f8e5e0`、不声称逐字节不变。
//! 本文件输出格式未变，`GOLDEN_SCHEMA` 仍为 `golden-hash/1`；记录值仅作
//! 人工比对留档，不作自动断言。
//!
//! Windows 侧（Windows 11 / x86_64 / rustc 1.99.1）按 v9 实现重取：
//! - 41 行 / 1371 字节，`final_hash=0x240467029c2b423c`；
//! - 整份文本 sha256 `4bb9e9f860a060bdaf1b0785c3307de35fa8c10bd1d8e70759b1b8041350fa60`。
//! 上文 P9 的 `final_hash=0x0b53a047b1f8e5e0` 已失效、不沿用、不声称逐字节
//! 不变。**Debian 12 x86_64 侧 v4 / v5 / v6 / v7 / v8 / v9、macOS、
//! 其它 CPU 架构（ARM64 等）与其它 rustc 版本的逐字节离线比对仍待 VM / 人工
//! 执行**，不得据本记录扩大为跨平台确定性结论或声称本 change 有新验证
//! 结论（Q6 / Q8）；不声称 Debian 12 侧 v4–v9 逐字节比对已完成。
//!
//! P18 基线重取（Q1 / Q2 / Q3 / tasks 3.3；ADR 0002 §6-7 / D1 / D3）：
//! P18 新增顶层权威状态 `melee_mechanisms`（六字段稳定序）经
//! `MeleeMechanismsState::hash` 进入 `compute_state_hash()`，逐帧哈希布局
//! 因此实质变化、基线必变、不沿用 P11 v9 值 `0x240467029c2b423c`、不声称
//! 逐字节不变；`BuybackHero` 为唯一新增玩法命令变体。诚实说明：`SNAPSHOT_VERSION`
//! / `SIM_VERSION` bump 9→10 是配套版本门禁，版本号常量本身 MUST NOT 进入
//! `compute_state_hash()`（哈希参与字段固定，ADR 0002 §6），故基线变化的
//! 主因是新增权威运行态字段、不是版本号字面量。机制常量属编译期合成
//! 占位层、MUST NOT 编入 `compute_defs_hash()`，不改 `content_hash()`。
//! 本文件输出格式未变，`GOLDEN_SCHEMA` 仍为 `golden-hash/1`；记录值仅作
//! 人工比对留档，不作自动断言。
//!
//! Windows 侧（Windows 11 / x86_64 / rustc 1.99.1）按 v10 实现重取：
//! - 41 行 / 1371 字节，`final_hash=0x313ebf22ede567ef`；
//! - 整份文本 sha256 `39b9c82c958109807c8930807cc30d1f8ba2b3f3b9ec1152ddd12f07aa2e969c`。
//! 上文 P11 的 `final_hash=0x240467029c2b423c` 已失效、不沿用、不声称逐字节
//! 不变。**Debian 12 x86_64 侧 v4 / v5 / v6 / v7 / v8 / v9 / v10、macOS、
//! 其它 CPU 架构（ARM64 等）与其它 rustc 版本的逐字节离线比对仍待 VM / 人工
//! 执行**，不得据本记录扩大为跨平台确定性结论或声称本 change 有新验证
//! 结论；不声称 Debian 12 侧 v4–v10 逐字节比对已完成。
//!
//! P13 apply 批次 3 基线重取（v11；ADR 0002 §6-7 / D1 / D3）：批次 2 新增
//! `AbilityRosterRuntimeState` 七字段经 `WorldGameplayState::hash` 进入
//! `compute_state_hash()`，全量分段技能常量表 72→120 的新分类 / 族别 / 分段
//! 席位经 `compute_defs_hash()` 进入 `defs_hash` / `content_hash` 快照头部；
//! 批次 3 把 `SNAPSHOT_VERSION` / `SIM_VERSION` bump 10→11，并按 v11 新实现
//! 如实重取 golden hash。诚实说明：版本号常量本身 MUST NOT 进入
//! `compute_state_hash()`（哈希参与字段固定，ADR 0002 §6），基线变化的主因
//! 是新增权威运行态字段与定义层内容哈希，不是版本号字面量。上文 P18 的
//! 旧 v10 值 `final_hash=0x313ebf22ede567ef`、整份文本 sha256
//! `39b9c82c958109807c8930807cc30d1f8ba2b3f3b9ec1152ddd12f07aa2e969c`
//! 已失效、不沿用、不声称逐字节不变。本文件输出格式未变，`GOLDEN_SCHEMA`
//! 仍为 `golden-hash/1`；记录值仅作人工比对留档，不作自动断言。
//!
//! Windows 侧（Windows 11 / x86_64 / rustc 1.99.1）按 v11 实现重取：
//! - 41 行 / 1371 字节，`final_hash=0xbeb63c62b651caff`；
//! - 整份输出文本 sha256 `9235c724ccad7937a61a4fe3c4efe55c8694b29f147816af4f76111677e455e5`。
//! **Debian 12 x86_64 侧 v4 / v5 / v6 / v7 / v8 / v9 / v10 / v11、macOS、
//! 其它 CPU 架构（ARM64 等）与其它 rustc 版本的逐字节离线比对仍待 VM / 人工
//! 执行**，不得据本记录扩大为跨平台确定性结论或声称本 change 有新验证
//! 结论；不声称 Debian 12 侧 v4–v11 逐字节比对已完成，也不声称全平台 /
//! 全 CPU 确定性已达成。
//!
//! 2026-11-29 连续执行阶段 1–3 基线重取（仍 v11，未 bump）：阶段 1 把
//! `FrozenDefinitions.melee_mechanisms` 经 `compute_defs_hash()` 纳入
//! `defs_hash` / `content_hash`；阶段 2+3 再新增三段冻结定义、`content_hash`
//! 纳入单位角色 / 中立建筑段，并把 `NeutralBuildingState` 九字段经
//! `WorldGameplayState::hash` 进入 `compute_state_hash()`。定义层与权威运行态
//! 的哈希参与字段集合变化，故基线必变；`SNAPSHOT_VERSION` / `SIM_VERSION` /
//! `PROTOCOL_VERSION` 仍 11（本轮复用既有命令面、未触发协议版本 bump），
//! 版本号字面量本身不进哈希（ADR 0002 §6）。上文 P13 的旧 v11 值
//! `final_hash=0xbeb63c62b651caff`、整份文本 sha256
//! `9235c724ccad7937a61a4fe3c4efe55c8694b29f147816af4f76111677e455e5` 已失效、
//! 不沿用、不声称逐字节不变。输出格式未变，`GOLDEN_SCHEMA` 仍
//! `golden-hash/1`；记录值仅作人工比对留档，不作自动断言。
//!
//! Windows 侧（Windows 11 / x86_64 / rustc 1.99.1）按当前实现重取（连跑两次
//! 一致）：
//! - 41 行 / 1371 字节，`final_hash=0x93ee017f91eea9e9`；
//! - 整份输出文本 sha256
//!   `55290f2200b13b1471f22fd5f049eea93f9646f496443d619ed060cfa37b3e3d`。
//! **Debian 12 x86_64 侧 v4–v11、macOS、其它 CPU 架构（ARM64 等）与其它
//! rustc 版本的逐字节离线比对仍待 VM / 人工执行**，不据本记录扩大为跨平台
//! 确定性结论；不声称双平台 / 全平台 / 全 CPU 确定性已达成。
//!
//! P19 三命令变体基线重取（v12；ADR 0002 §6-7 / D6）：`SNAPSHOT_VERSION` /
//! `SIM_VERSION` / `PROTOCOL_VERSION` 11→12 全套同步，`CommandKind` 新增
//! HoldPosition / Patrol / AttackMove，`Order` / `OrderRecord` 新增 4 个订单
//! 变体（含交战态与巡逻往返 `leg`），`hash_command` 只追加 tag 7–9、
//! `hash_order` 只追加 tag 4–7，新增固定索敌帧阶段 5a。诚实说明：本次按
//! v12 实现连跑两次实跑重取（非沿用旧记录），41 行 / 1371 字节、逐字节
//! 一致，得到的 `final_hash` 与整份文本 sha256 与上一轮 v11 记录**相同**——
//! 原因是本固定脚本只提交既有 7 类命令、订单只落到既有 Idle / Stop /
//! Move / Attack，`hash_command` 的 tag 0–6 与 `hash_order` 的 tag 0–3
//! 一字未动、阶段 5a 对这些既有订单无操作，新增的变体分支在本脚本中
//! 从未被触发，故这些帧的哈希参与字段实际取值集合未变。这不等于「哈希
//! 布局未变」（编码函数确实新增分支），也不冒充旧记录可免跑；旧记录作为
//! 历史沿革保留，不称其失效、也不据相同值声称无需重取。
//!
//! Windows 侧（Windows 11 / x86_64 / rustc 1.99.1）按 v12 实现重取：
//! - 41 行 / 1371 字节，`final_hash=0x93ee017f91eea9e9`；
//! - 整份输出文本 sha256
//!   `55290f2200b13b1471f22fd5f049eea93f9646f496443d619ed060cfa37b3e3d`。
//! **Debian 12 x86_64 侧 v4–v12、macOS、其它 CPU 架构（ARM64 等）与其它
//! rustc 版本的逐字节离线比对仍待 VM / 人工执行**，不据本记录扩大为跨平台
//! 确定性结论；不声称双平台 / 全平台 / 全 CPU 确定性已达成。
//!
//! 1.0 迭代块二基线重取（仍 v12，未 bump）：新增可注入 `CombatConstants`
//! 常量段（R3.2 维护费 / R5.4 溅射弹射 / R5.6 空中单位 / R4.5 防御建筑）
//! 经 `MeleeMechanismsConstants::hash` 编入 `compute_defs_hash()` →
//! `defs_hash` / `content_hash`，而 `compute_state_hash()` 纳入
//! `self.defs.content_hash()`，故定义层哈希参与取值变化、基线必变。
//! 四个机制默认中性（无导出表时结算行为与 P19 逐字节一致），不新增
//! `UnitState` 权威字段 / 不改 proto / Spawn 命令面 / 快照形状，复用既有
//! 命令面未触发协议版本 bump；`SNAPSHOT_VERSION` / `SIM_VERSION` /
//! `PROTOCOL_VERSION` 仍 12，版本号字面量本身不进哈希（ADR 0002 §6）。
//! 与 2026-11-29 连续执行阶段 1–3（定义层哈希变化、仍 v11 未 bump）同一
//! 先例。上文 P19 的旧 v12 值 `final_hash=0x93ee017f91eea9e9`、整份文本
//! sha256 为 `55290f2200b13b1471f22fd5f049eea93f9646f496443d619ed060cfa37b3e3d`，
//! 作为历史沿革保留，不称失效、不冒充可免跑；本轮按新实现连跑两次实跑
//! 重取（非沿用旧记录）。
//!
//! Windows 侧（Windows 11 / x86_64 / rustc 1.99.1）按当前实现重取：
//! - 41 行 / 1371 字节，`final_hash=0x961490706fe2af59`；
//! - 整份输出文本 sha256
//!   `975b0a97c1a896b3b0ae733d1ba59fdc973d2f1caee297f07a485f080bfa3623`。
//! **Debian 12 x86_64 侧 v4–v12、macOS、其它 CPU 架构（ARM64 等）与其它
//! rustc 版本的逐字节离线比对仍待 VM / 人工执行**，不据本记录扩大为跨平台
//! 确定性结论；不声称双平台 / 全平台 / 全 CPU 确定性已达成。
//!
//! 1.0 迭代块三基线重取（仍 v12，未 bump）：新增 `CombatConstants` 的
//! R6.1 经验自动升级 / 等级上限 / R6.4 属性成长五个可注入字段，经
//! `MeleeMechanismsConstants::hash` 编入 `compute_defs_hash()` →
//! `defs_hash` / `content_hash`，而 `compute_state_hash()` 纳入
//! `self.defs.content_hash()`，故定义层哈希参与取值变化、基线必变。
//! 新增字段默认中性（无导出表时结算行为与块二逐字节一致），不新增
//! `UnitState` 权威字段 / 不改 proto / Spawn 命令面 / 快照形状，复用既有
//! 命令面未触发协议版本 bump；`SNAPSHOT_VERSION` / `SIM_VERSION` /
//! `PROTOCOL_VERSION` 仍 12，版本号字面量本身不进哈希（ADR 0002 §6）。
//! 与 2026-11-29 阶段 1–3 / 块二「定义层哈希变化、未 bump」同一先例。
//! 上文块二的旧值 `final_hash=0x961490706fe2af59`、整份文本旧 sha256
//! 为 `975b0a97c1a896b3b0ae733d1ba59fdc973d2f1caee297f07a485f080bfa3623`，
//! 作为历史沿革保留，不称失效、不冒充可免跑；本轮按新实现连跑两次实跑
//! 重取（非沿用旧记录）。
//!
//! Windows 侧（Windows 11 / x86_64 / rustc 1.99.1）按当前实现重取：
//! - 41 行 / 1371 字节，`final_hash=0x398df32145467d32`；
//! - 整份输出文本 sha256
//!   `81067c8b73764a3f8cb28899b716c89951373bb84b4ab0526c8507a33e11170b`。
//! **Debian 12 x86_64 侧 v4–v12、macOS、其它 CPU 架构（ARM64 等）与其它
//! rustc 版本的逐字节离线比对仍待 VM / 人工执行**，不据本记录扩大为跨平台
//! 确定性结论；不声称双平台 / 全平台 / 全 CPU 确定性已达成。
//!
//! 1.0 迭代块四基线重取（仍 v12，未 bump）：新增 `CombatConstants` 的
//! R6.4 三属性（力量 / 敏捷 / 智力按等级纯派生）与护甲减伤七个可注入
//! 字段，经 `MeleeMechanismsConstants::hash` 编入 `compute_defs_hash()`
//! → `defs_hash` / `content_hash`，而 `compute_state_hash()` 纳入
//! `self.defs.content_hash()`，故定义层哈希参与取值变化、基线必变。
//! 属性是 `HeroState.level` 的纯函数、MUST NOT 新增权威状态字段；护甲
//! 减伤只作用于英雄目标、封顶 80%，默认全 0 中性、既有伤害结算逐字节
//! 不变。不新增 `UnitState` 权威字段 / 不改 proto / Spawn 命令面 / 快照
//! 形状，复用既有命令面未触发协议版本 bump；`SNAPSHOT_VERSION` /
//! `SIM_VERSION` / `PROTOCOL_VERSION` 仍 12，版本号字面量本身不进哈希
//! （ADR 0002 §6）。与 2026-11-29 阶段 1–3 / 块二 / 块三同一先例。
//! 上文块三的旧值 `final_hash=0x398df32145467d32`、整份文本旧 sha256
//! 为 `81067c8b73764a3f8cb28899b716c89951373bb84b4ab0526c8507a33e11170b`，
//! 作为历史沿革保留，不称失效、不冒充可免跑；本轮按新实现连跑两次实跑
//! 重取（非沿用旧记录）。
//!
//! Windows 侧（Windows 11 / x86_64 / rustc 1.99.1）按当前实现重取：
//! - 41 行 / 1371 字节，`final_hash=0x9dee88b98fef678e`；
//! - 整份输出文本 sha256
//!   `654ea46b30f173b6660a6a744e1c0d81af551101ad33cf7754b750f2cab6bbdb`。
//! **Debian 12 x86_64 侧 v4–v12、macOS、其它 CPU 架构（ARM64 等）与其它
//! rustc 版本的逐字节离线比对仍待 VM / 人工执行**，不据本记录扩大为跨平台
//! 确定性结论；不声称双平台 / 全平台 / 全 CPU 确定性已达成。
//!
//! 1.0 迭代块五基线重取（仍 v12，未 bump）：新增 `CombatConstants` 的
//! R4.6 建造占位校验开关与 R8.2 营地分级收益（xp / gold 每档加成百分比）
//! 三个可注入字段，经 `MeleeMechanismsConstants::hash` 编入
//! `compute_defs_hash()` → `defs_hash` / `content_hash`，而
//! `compute_state_hash()` 纳入 `self.defs.content_hash()`，故定义层哈希参与
//! 取值变化、基线必变。R4.6 只按既有 `Train { is_building: true }` 命令面
//! 校验目标格地形 / 动态占地，R8.2 按 `CampScript.tier` 缩放既有
//! `script.xp` / `script.gold`，默认全 0 / false 中性、既有结算逐字节不变；
//! 两者都不新增 `UnitState` 权威字段 / 不改 proto / Spawn 命令面 / 快照
//! 形状，`SNAPSHOT_VERSION` / `SIM_VERSION` / `PROTOCOL_VERSION` 仍 12
//! （ADR 0002 §6）。与 2026-11-29 阶段 1–3 / 块二 / 块三 / 块四同一先例。
//! 上文块四的旧值 `final_hash=0x9dee88b98fef678e`、整份文本旧 sha256
//! 为 `654ea46b30f173b6660a6a744e1c0d81af551101ad33cf7754b750f2cab6bbdb`，
//! 作为历史沿革保留，不称失效、不冒充可免跑；本轮按新实现连跑两次实跑
//! 重取（非沿用旧记录）。
//!
//! Windows 侧（Windows 11 / x86_64 / rustc 1.99.1）按当前实现重取：
//! - 41 行 / 1371 字节，`final_hash=0x2a3bed0b1704d373`；
//! - 整份输出文本 sha256
//!   `4a317d05b2ceea19695017532558f382493a768804d35b6386fed646ec11610f`。
//! **Debian 12 x86_64 侧 v4–v12、macOS、其它 CPU 架构（ARM64 等）与其它
//! rustc 版本的逐字节离线比对仍待 VM / 人工执行**，不据本记录扩大为跨平台
//! 确定性结论；不声称双平台 / 全平台 / 全 CPU 确定性已达成。
//!
//! 1.0 迭代块六基线重取（仍 v12，未 bump）：新增 `CombatConstants` 的
//! R8.4 野怪夜间睡眠抑制索敌开关与 R6.1 击杀敌方单位经验两个可注入字段，
//! 经 `MeleeMechanismsConstants::hash` 编入 `compute_defs_hash()`
//! → `defs_hash` / `content_hash`，而 `compute_state_hash()` 纳入
//! `self.defs.content_hash()`，故定义层哈希参与取值变化、基线必变。
//! R8.4 复用既有 `sleeping_creeps` 权威集合（昼夜结算帧末产出、AI 下一帧
//! 消费）抑制睡眠野怪主动索敌 / 攻击对，R6.1 把击杀经验落在既有权威字段
//! `HeroState.xp`（野怪经验仍由 `settle_creep_deaths` 单独结算、不重复）；
//! 默认全 false / 0 中性、既有行为逐字节不变。两者都不新增
//! `UnitState` 权威字段 / 不改 proto / Spawn 命令面 / 快照形状，
//! `SNAPSHOT_VERSION` / `SIM_VERSION` / `PROTOCOL_VERSION` 仍 12
//! （ADR 0002 §6）。与 2026-11-29 阶段 1–3 / 块二 / 块三 / 块四 / 块五
//! 同一先例。上文块五的旧值 `final_hash=0x2a3bed0b1704d373`、整份文本旧
//! sha256 为 `4a317d05b2ceea19695017532558f382493a768804d35b6386fed646ec11610f`，
//! 作为历史沿革保留，不称失效、不冒充可免跑；本轮按新实现连跑两次实跑
//! 重取（非沿用旧记录）。
//!
//! Windows 侧（Windows 11 / x86_64 / rustc 1.99.1）按当前实现重取：
//! - 41 行 / 1371 字节，`final_hash=0x7f7bd624cefe0d94`；
//! - 整份输出文本 sha256
//!   `1e5b54c2b39831119bab0b7cce81b767ec9767038d671e603becd4ba2ffc01f4`。
//! **Debian 12 x86_64 侧 v4–v12、macOS、其它 CPU 架构（ARM64 等）与其它
//! rustc 版本的逐字节离线比对仍待 VM / 人工执行**，不据本记录扩大为跨平台
//! 确定性结论；不声称双平台 / 全平台 / 全 CPU 确定性已达成。
//!
//! 1.0 迭代块七基线重取（仍 v12，未 bump）：新增 `CombatConstants` 的
//! R3.1 木材采集基数与 R3.3 并行采集工人数上限两个可注入字段，经
//! `MeleeMechanismsConstants::hash` 编入 `compute_defs_hash()`
//! → `defs_hash` / `content_hash`，而 `compute_state_hash()` 纳入
//! `self.defs.content_hash()`，故定义层哈希参与取值变化、基线必变。
//! `gather()` 按注入同时写既有权威字段 `PlayerEconomy.lumber`，并按稳定
//! `EntityId` 顺序统计活跃采集者、只有前 N 个获收益（总收益封顶）；
//! 默认全 0 中性、既有只产黄金行为逐字节不变。两者都不新增
//! `UnitState` 权威字段 / 不改 proto / Spawn 命令面 / 快照形状，
//! `SNAPSHOT_VERSION` / `SIM_VERSION` / `PROTOCOL_VERSION` 仍 12
//! （ADR 0002 §6）。与 2026-11-29 阶段 1–3 / 块二 / 块三 / 块四 / 块五 /
//! 块六同一先例。上文块六的旧值 `final_hash=0x7f7bd624cefe0d94`、整份文本旧
//! sha256 为 `1e5b54c2b39831119bab0b7cce81b767ec9767038d671e603becd4ba2ffc01f4`，
//! 作为历史沿革保留，不称失效、不冒充可免跑；本轮按新实现连跑两次实跑
//! 重取（非沿用旧记录）。
//!
//! Windows 侧（Windows 11 / x86_64 / rustc 1.99.1）按当前实现重取：
//! - 41 行 / 1371 字节，`final_hash=0x2b90dc674d8e1a7a`；
//! - 整份输出文本 sha256
//!   `a0632b8af3cfe9ce4bb21d386477bd4a50230f8884574d0c30681f16e2f43aef`。
//! **Debian 12 x86_64 侧 v4–v12、macOS、其它 CPU 架构（ARM64 等）与其它
//! rustc 版本的逐字节离线比对仍待 VM / 人工执行**，不据本记录扩大为跨平台
//! 确定性结论；不声称双平台 / 全平台 / 全 CPU 确定性已达成。
//!
//! 1.0 迭代块八基线重取（仍 v12，未 bump）：新增 `CombatConstants` 的
//! R11.1 摧毁全部建筑判胜开关与 R10.4 隐身目标免被攻击开关两个可注入
//! 字段，经 `MeleeMechanismsConstants::hash` 编入 `compute_defs_hash()`
//! → `defs_hash` / `content_hash`，而 `compute_state_hash()` 纳入
//! `self.defs.content_hash()`，故定义层哈希参与取值变化、基线必变。
//! `resolve_victory` 开启后按稳定玩家序统计存活建筑（`speed.raw()==0`），
//! 无建筑玩家淘汰且恰一名玩家仍有建筑时判胜；`resolve_attacks` 开启后
//! 跳过隐身且未被 `detected` 揭示的目标（复用既有权威集合、反隐仍生效）。
//! 默认全 false 中性、既有行为逐字节不变。两者都不新增
//! `UnitState` 权威字段 / 不改 proto / Spawn 命令面 / 快照形状，
//! `SNAPSHOT_VERSION` / `SIM_VERSION` / `PROTOCOL_VERSION` 仍 12
//! （ADR 0002 §6）。与 2026-11-29 阶段 1–3 / 块二 / 块三 / 块四 / 块五 /
//! 块六 / 块七同一先例。上文块七的旧值 `final_hash=0x2b90dc674d8e1a7a`、
//! 整份文本旧 sha256 为
//! `a0632b8af3cfe9ce4bb21d386477bd4a50230f8884574d0c30681f16e2f43aef`，
//! 作为历史沿革保留，不称失效、不冒充可免跑；本轮按新实现连跑两次实跑
//! 重取（非沿用旧记录）。
//!
//! Windows 侧（Windows 11 / x86_64 / rustc 1.99.1）按当前实现重取：
//! - 41 行 / 1371 字节，`final_hash=0xfd6af4f038df7405`；
//! - 整份输出文本 sha256
//!   `cc001f96367cf4056bb5cf1c7c8a71eea50f9f5d44cca62df9258c74ad74a86a`。
//! **Debian 12 x86_64 侧 v4–v12、macOS、其它 CPU 架构（ARM64 等）与其它
//! rustc 版本的逐字节离线比对仍待 VM / 人工执行**，不据本记录扩大为跨平台
//! 确定性结论；不声称双平台 / 全平台 / 全 CPU 确定性已达成。
//!
//! 1.0 迭代块九基线重取（仍 v12，未 bump）：新增 `CombatConstants` 的
//! R1.5 金矿结算产金基数与 R10.3 回血每帧恢复量两个可注入字段，经
//! `MeleeMechanismsConstants::hash` 编入 `compute_defs_hash()`
//! → `defs_hash` / `content_hash`，而 `compute_state_hash()` 纳入
//! `self.defs.content_hash()`，故定义层哈希参与取值变化、基线必变。
//! `advance_faction_mechanics` 消费既有 `MineSettled` 事实把黄金写入
//! 既有 `PlayerEconomy.gold`，并按 `RegenCondition::applies` 重算本帧
//! 生效单位、把恢复写入既有 `UnitState.hp` 且封顶 `max_hp`；默认全 0
//! 中性、既有「只登记事实」行为逐字节不变。两者都不新增
//! `UnitState` 权威字段 / 不改 proto / Spawn 命令面 / 快照形状，
//! `SNAPSHOT_VERSION` / `SIM_VERSION` / `PROTOCOL_VERSION` 仍 12
//! （ADR 0002 §6）。与 2026-11-29 阶段 1–3 / 块二 / 块三 / 块四 / 块五 /
//! 块六 / 块七 / 块八同一先例。上文块八的旧值
//! `final_hash=0xfd6af4f038df7405`、整份文本旧 sha256 为
//! `cc001f96367cf4056bb5cf1c7c8a71eea50f9f5d44cca62df9258c74ad74a86a`，
//! 作为历史沿革保留，不称失效、不冒充可免跑；本轮按新实现连跑两次实跑
//! 重取（非沿用旧记录）。
//!
//! Windows 侧（Windows 11 / x86_64 / rustc 1.99.1）按当前实现重取：
//! - 41 行 / 1371 字节，`final_hash=0xef4b33b68ad3eebe`；
//! - 整份输出文本 sha256
//!   `f649fcf890a27cd7a3f920c7e3b7783e19fe1c82514bf44e3233655522961982`。
//! **Debian 12 x86_64 侧 v4–v12、macOS、其它 CPU 架构（ARM64 等）与其它
//! rustc 版本的逐字节离线比对仍待 VM / 人工执行**，不据本记录扩大为跨平台
//! 确定性结论；不声称双平台 / 全平台 / 全 CPU 确定性已达成。
//!
//! 1.0 迭代块十基线重取（仍 v12，未 bump）：新增 `CombatConstants` 的
//! R1.5 食尸回血量与 R3.4 / R10.3 月亮井恢复开关两个可注入字段，经
//! `MeleeMechanismsConstants::hash` 编入 `compute_defs_hash()`
//! → `defs_hash` / `content_hash`，而 `compute_state_hash()` 纳入
//! `self.defs.content_hash()`，故定义层哈希参与取值变化、基线必变。
//! `faction_consume_corpse` 成功消费尸体时按注入给 consumer 写既有
//! `UnitState.hp`（封顶 `max_hp`），`faction_bind_moon_well` 开关开启后
//! 按既有 `moon_wells` 登记量给井 owner 的存活友方单位恢复 HP；默认
//! 全 0 / false 中性、既有「只计数 / 只登记」行为逐字节不变。两者都
//! 不新增 `UnitState` 权威字段 / 不改 proto / Spawn 命令面 / 快照形状，
//! `SNAPSHOT_VERSION` / `SIM_VERSION` / `PROTOCOL_VERSION` 仍 12
//! （ADR 0002 §6）。与 2026-11-29 阶段 1–3 / 块二 / 块三 / 块四 / 块五 /
//! 块六 / 块七 / 块八 / 块九同一先例。上文块九的旧值
//! `final_hash=0xef4b33b68ad3eebe`、整份文本旧 sha256 为
//! `f649fcf890a27cd7a3f920c7e3b7783e19fe1c82514bf44e3233655522961982`，
//! 作为历史沿革保留，不称失效、不冒充可免跑；本轮按新实现连跑两次实跑
//! 重取（非沿用旧记录）。
//!
//! Windows 侧（Windows 11 / x86_64 / rustc 1.99.1）按当前实现重取：
//! - 41 行 / 1371 字节，`final_hash=0x28e979ff74ee9939`；
//! - 整份输出文本 sha256
//!   `bac64b1d3ca2541eba3c3a7d85d379fb76a2f12a66808cea00ad71f5f06069cd`。
//! **Debian 12 x86_64 侧 v4–v12、macOS、其它 CPU 架构（ARM64 等）与其它
//! rustc 版本的逐字节离线比对仍待 VM / 人工执行**，不据本记录扩大为跨平台
//! 确定性结论；不声称双平台 / 全平台 / 全 CPU 确定性已达成。
//!
//! 1.0 迭代块十一基线重取（仍 v12，未 bump）：新增 `CombatConstants` 的
//! R1.2 扎根古树拦 `Move` 开关与 R5.6 视线阻挡半径两个可注入字段，经
//! `MeleeMechanismsConstants::hash` 编入 `compute_defs_hash()`
//! → `defs_hash` / `content_hash`，而 `compute_state_hash()` 纳入
//! `self.defs.content_hash()`，故定义层哈希参与取值变化、基线必变。
//! Move 命令分发在既有 R1.4 过滤之后按 `rooted_ancients` 拦扎根古树，
//! `resolve_attacks` 在射程判定后按整数椭圆几何消费 `sight_blockers`
//! 并跳过被阻挡攻击；默认全 false / 0 中性、既有行为逐字节不变。
//! 两者都不新增 `UnitState` 权威字段 / 不改 proto / Spawn 命令面 /
//! 快照形状，`SNAPSHOT_VERSION` / `SIM_VERSION` / `PROTOCOL_VERSION` 仍 12
//! （ADR 0002 §6）。与 2026-11-29 阶段 1–3 / 块二 / 块三 / 块四 / 块五 /
//! 块六 / 块七 / 块八 / 块九 / 块十同一先例。上文块十的旧值
//! `final_hash=0x28e979ff74ee9939`、整份文本旧 sha256 为
//! `bac64b1d3ca2541eba3c3a7d85d379fb76a2f12a66808cea00ad71f5f06069cd`，
//! 作为历史沿革保留，不称失效、不冒充可免跑；本轮按新实现连跑两次实跑
//! 重取（非沿用旧记录）。
//!
//! Windows 侧（Windows 11 / x86_64 / rustc 1.99.1）按当前实现重取：
//! - 41 行 / 1371 字节，`final_hash=0x9e65337b85b65a69`；
//! - 整份输出文本 sha256
//!   `6a02928876a6d6c64866a40d6529de298c76d4597ecb3efe89e89db19e25da80`。
//! **Debian 12 x86_64 侧 v4–v12、macOS、其它 CPU 架构（ARM64 等）与其它
//! rustc 版本的逐字节离线比对仍待 VM / 人工执行**，不据本记录扩大为跨平台
//! 确定性结论；不声称双平台 / 全平台 / 全 CPU 确定性已达成。
//!
//! 1.0 迭代块十二基线重取（仍 v12，未 bump）：新增 `CombatConstants` 的
//! R6.1 / R6.5 三类经验机制真正参与入账两个可注入开关
//! （`xp_settlement_gate` / `xp_per_hero_tier_factor`，默认中性），经
//! `MeleeMechanismsConstants::hash` 编入 `compute_defs_hash()` →
//! `defs_hash` / `content_hash`，而 `compute_state_hash()` 纳入
//! `self.defs.content_hash()`，故定义层哈希参与取值变化、基线必变。
//! 两开关只把 `xp_settlements` 已登记的 `adjusted_xp_total` /
//! `tier_factors` 消费进既有 `HeroState.xp` 入账，默认关闭时既有
//! 「`total` 均分 + 统一首档因子」路径逐字节不变、p17 锁定语义不受
//! 影响；不新增 `UnitState` 权威字段 / 不改 proto / Spawn 命令面 / 快照
//! 形状，`SNAPSHOT_VERSION` / `SIM_VERSION` / `PROTOCOL_VERSION` 仍 12
//! （ADR 0002 §6）。与 2026-11-29 阶段 1–3 / 块二～块十一同一先例。
//! 上文块十一的旧值 `final_hash=0x9e65337b85b65a69`、整份文本旧 sha256
//! 为 `6a02928876a6d6c64866a40d6529de298c76d4597ecb3efe89e89db19e25da80`，
//! 作为历史沿革保留，不称失效、不冒充可免跑；本轮按新实现连跑两次实跑
//! 重取（非沿用旧记录）。
//!
//! Windows 侧（Windows 11 / x86_64 / rustc 1.99.1）按当前实现重取：
//! - 41 行 / 1371 字节，`final_hash=0xf82677457bb164a0`；
//! - 整份输出文本 sha256
//!   为 `8ddc7d6ebcb8c1346339efd8fe9fd383e9f5693820c5ed7ea1f1f834470dc240`。
//! **Debian 12 x86_64 侧 v4–v12、macOS、其它 CPU 架构（ARM64 等）与其它
//! rustc 版本的逐字节离线比对仍待 VM / 人工执行**，不据本记录扩大为跨平台
//! 确定性结论；不声称双平台 / 全平台 / 全 CPU 确定性已达成。
//!
//! 1.0 迭代块十三基线重取（仍 v12，未 bump）：新增 `CombatConstants` 的
//! R7.1 / R6 光环受益集真正参与结算两个可注入字段
//! （`aura_regen_hp_per_tick` / `aura_regen_mana_per_tick`，默认全 0
//! 中性），经 `MeleeMechanismsConstants::hash` 编入 `compute_defs_hash()`
//! → `defs_hash` / `content_hash`，而 `compute_state_hash()` 纳入
//! `self.defs.content_hash()`，故定义层哈希参与取值变化、基线必变。
//! 两字段只把 `gameplay.abilities.aura_beneficiaries` 已登记的受益集
//! 消费进既有 `UnitState.hp` / `UnitGameplayState.mana` 恢复结算，默认
//! 全 0 时既有行为逐字节不变；不新增权威字段 / 帧阶段 / 不改 proto /
//! Spawn 命令面 / 快照形状，`SNAPSHOT_VERSION` / `SIM_VERSION` /
//! `PROTOCOL_VERSION` 仍 12（ADR 0002 §6）。与 2026-11-29 阶段 1–3 /
//! 块二～块十二同一先例。
//! 上文块十二的旧值 `final_hash=0xf82677457bb164a0`、整份文本旧 sha256
//! 为 `8ddc7d6ebcb8c1346339efd8fe9fd383e9f5693820c5ed7ea1f1f834470dc240`，
//! 作为历史沿革保留，不称失效、不冒充可免跑；本轮按新实现连跑两次实跑
//! 重取（非沿用旧记录）。
//!
//! Windows 侧（Windows 11 / x86_64 / rustc 1.99.1）按当前实现重取：
//! - 41 行 / 1371 字节，`final_hash=0xb33444326fc8e87b`；
//! - 整份输出文本 sha256
//!   为 `702ab420967a87466628b043fdcbe6ab01cf8d8834ca52cfc1a0e7b56b44997a`。
//! **Debian 12 x86_64 侧 v4–v12、macOS、其它 CPU 架构（ARM64 等）与其它
//! rustc 版本的逐字节离线比对仍待 VM / 人工执行**，不据本记录扩大为跨平台
//! 确定性结论；不声称双平台 / 全平台 / 全 CPU 确定性已达成。
//!
//! 1.0 迭代块十四基线重取（仍 v12，未 bump）：新增 `CombatConstants` 的
//! R5 / R6 区域状态真正参与结算两个可注入字段
//! （`zone_damage_per_tick` / `zone_regen_hp_per_tick`，默认全 0 中性），
//! 经 `MeleeMechanismsConstants::hash` 编入 `compute_defs_hash()` →
//! `defs_hash` / `content_hash`，而 `compute_state_hash()` 纳入
//! `self.defs.content_hash()`，故定义层哈希参与取值变化、基线必变。
//! 两字段只把 `gameplay.abilities.zones` 已登记的受益集消费进既有
//! `UnitState.hp` 逐帧结算（伤害封底 1、恢复封顶 `max_hp`），默认全 0
//! 时既有行为逐字节不变；不新增权威字段 / 帧阶段 / 不改 proto / Spawn
//! 命令面 / 快照形状，`SNAPSHOT_VERSION` / `SIM_VERSION` /
//! `PROTOCOL_VERSION` 仍 12（ADR 0002 §6）。与 2026-11-29 阶段 1–3 /
//! 块二～块十三同一先例。
//! 上文块十三的旧值 `final_hash=0xb33444326fc8e87b`、整份文本旧 sha256
//! 为 `702ab420967a87466628b043fdcbe6ab01cf8d8834ca52cfc1a0e7b56b44997a`，
//! 作为历史沿革保留，不称失效、不冒充可免跑；本轮按新实现连跑两次实跑
//! 重取（非沿用旧记录）。
//!
//! Windows 侧（Windows 11 / x86_64 / rustc 1.99.1）按当前实现重取：
//! - 41 行 / 1371 字节，`final_hash=0x32597532972973a7`；
//! - 整份输出文本 sha256
//!   为 `7eb5cef90c5516bd4fd38a13234c8bfe5637803fcc859c43924a5b6f71062f45`。
//! **Debian 12 x86_64 侧 v4–v12、macOS、其它 CPU 架构（ARM64 等）与其它
//! rustc 版本的逐字节离线比对仍待 VM / 人工执行**，不据本记录扩大为跨平台
//! 确定性结论；不声称双平台 / 全平台 / 全 CPU 确定性已达成。
//!
//! 1.0 迭代查漏补缺 + 块十五合并基线重取（仍 v12，未 bump）：按用户
//! 2026-11-29 更新的反编译核验记录只读核对已实现业务逻辑，修 R3.2
//! 木材维护费遗漏、把 R6.5 建筑击杀开关 / 召唤物折减因子从编译期
//! 常量改为可注入，并在块十五补 R6.4 力量→攻击换算列，共新增
//! `CombatConstants` 五个可注入字段，经 `MeleeMechanismsConstants::hash`
//! 编入 `compute_defs_hash()` → `defs_hash` / `content_hash`，而
//! `compute_state_hash()` 纳入 `self.defs.content_hash()`，故定义层
//! 哈希参与取值变化、基线必变。五字段缺省全取合成中性值（木材税率
//! 100% / 建筑开关 1 / 召唤物因子 50 / 力量换算 0），既有行为逐字节
//! 不变；数值一律 `[待核]`、运行时读本机导出数据、不入库、不冻结真值
//! （ADR 0001 / 0004）。不新增 `UnitState` 权威字段 / 帧阶段 / 不改
//! proto / Spawn 命令面 / 快照形状，`SNAPSHOT_VERSION` / `SIM_VERSION` /
//! `PROTOCOL_VERSION` 仍 12（ADR 0002 §6）。与 2026-11-29 阶段 1–3 /
//! 块二～块十四同一先例。
//! 上文块十四的旧值 `final_hash=0x32597532972973a7`、整份文本旧 sha256
//! 为 `7eb5cef90c5516bd4fd38a13234c8bfe5637803fcc859c43924a5b6f71062f45`，
//! 作为历史沿革保留，不称失效、不冒充可免跑；本轮合并两部分后按最终
//! 实现连跑两次实跑重取（非沿用旧记录），查漏补缺阶段单独实跑的中间值
//! 因块十五继续新增定义层字段未作为基线、不冒充可免跑。
//!
//! Windows 侧（Windows 11 / x86_64 / rustc 1.99.1）按当前实现重取：
//! - 41 行 / 1371 字节，`final_hash=0x23016dc45c42b7cb`；
//! - 整份输出文本 sha256
//!   为 `4768a6848295b5cd40013fb006d841de3b60ca4449769c58fb637570dec2e909`。
//! **Debian 12 x86_64 侧 v4–v12、macOS、其它 CPU 架构（ARM64 等）与其它
//! rustc 版本的逐字节离线比对仍待 VM / 人工执行**，不据本记录扩大为跨平台
//! 确定性结论；不声称双平台 / 全平台 / 全 CPU 确定性已达成。
//!
//! 1.0 迭代块十六基线重取（R10.2 开局相位偏移，仍 v12，未 bump）：新增
//! `FactionMechanicsConstants.opening_phase_offset_frames` 默认中性可注入
//! 定义层常量，经 `compute_defs_hash()` 进入 `defs_hash` / `content_hash`，
//! 而 `compute_state_hash()` 纳入 `self.defs.content_hash()`，故定义层哈希
//! 参与取值变化、基线必变。该常量由纯函数 `opening_day_night()` 折算成
//! `DayNightClock` 权威运行态初值（定义层 → 权威初值，与 `initialize_stock`
//! 同精神），`create_with_definitions` 一次性投影、既有 `settle()` 逐帧
//! 增量逻辑不变；默认偏移 0 派生白昼起点 `Day / 0 / 0`、既有行为逐字节
//! 不变，注入真值后开局相位真正参与首次入夜 / 野怪睡眠 / 夜间隐身 /
//! 回血条件结算。不新增 `UnitState` 权威字段 / 帧阶段、不改 proto /
//! Spawn 命令面 / 快照形状 / 状态哈希参与字段，`SNAPSHOT_VERSION` /
//! `SIM_VERSION` / `PROTOCOL_VERSION` 仍 12（ADR 0002 §6）；与 2026-11-29
//! 阶段 1–3 / 块二～块十五「定义层哈希变化、未 bump」同一先例。数值一律
//! `[待核]`、运行时读本机合法导出数据、不入库（ADR 0001 / 0004）。
//! 上文查漏补缺 + 块十五段的旧值 `final_hash=0x23016dc45c42b7cb`、整份
//! 文本旧 sha256
//!   为 `4768a6848295b5cd40013fb006d841de3b60ca4449769c58fb637570dec2e909`，
//! 作为历史沿革保留、不称失效、不冒充可免跑；本轮按新实现连跑两次实跑
//! 重取（非沿用旧记录）。
//!
//! Windows 侧（Windows 11 / x86_64 / rustc 1.99.1）按当前实现重取：
//! - 41 行 / 1371 字节，`final_hash=0x6ba87c39cccc2d72`；
//! - 整份输出文本 sha256
//!   为 `d7c7a669c19f00079f60a92882cb785ba61258e0f75a918b5d7a693b59de2551`。
//! **Debian 12 x86_64 侧 v4–v12、macOS、其它 CPU 架构（ARM64 等）与其它
//! rustc 版本的逐字节离线比对仍待 VM / 人工执行**，不据本记录扩大为跨平台
//! 确定性结论；不声称双平台 / 全平台 / 全 CPU 确定性已达成。
//!
//! 1.0 迭代块十七基线重取（R8.2 掉落梯度，仍 v12，未 bump）：新增
//! `CombatConstants.tier_drop_unlock_step` 默认中性可注入定义层常量，经
//! `MeleeMechanismsConstants::hash` 编入 `compute_defs_hash()` →
//! `defs_hash` / `content_hash`，而 `compute_state_hash()` 纳入
//! `self.defs.content_hash()`，故定义层哈希参与取值变化、基线必变。
//! 结算层 `settle_creep_deaths` 掉落循环按冻结营地脚本 `CampScript.tier`
//! 经纯函数 `tier_drop_set_limit()` 限制参与抽取的互斥组数量（只取
//! `set_id` 稳定键序最前的 `tier × step` 个组），让营地等级真正参与
//! 掉落梯度结算；默认步长 0 时返回 `None`、所有 set 照常抽取，既有
//! 行为逐字节不变。不新增 `UnitState` 权威字段 / 帧阶段 / 不改 proto /
//! Spawn 命令面 / 快照形状 / 状态哈希参与字段，`SNAPSHOT_VERSION` /
//! `SIM_VERSION` / `PROTOCOL_VERSION` 仍 12（ADR 0002 §6）；与 2026-11-29
//! 阶段 1–3 / 块二～块十六「定义层哈希变化、未 bump」同一先例。数值一律
//! `[待核]`、运行时读本机合法导出数据、不入库（ADR 0001 / 0004）。
//! 上文块十六段的旧值 `final_hash=0x6ba87c39cccc2d72`、整份文本旧
//! sha256
//!   为 `d7c7a669c19f00079f60a92882cb785ba61258e0f75a918b5d7a693b59de2551`，
//! 作为历史沿革保留、不称失效、不冒充可免跑；本轮按新实现连跑两次实跑
//! 重取（非沿用旧记录）。
//!
//! Windows 侧（Windows 11 / x86_64 / rustc 1.99.1）按当前实现重取：
//! - 41 行 / 1371 字节，`final_hash=0x044e2614781d531d`；
//! - 整份输出文本 sha256
//!   为 `6a3bdf732dd6b688b2aab015472fbf472f211aedee2ee5d9eb7f8caca9ca0807`。
//! **Debian 12 x86_64 侧 v4–v12、macOS、其它 CPU 架构（ARM64 等）与其它
//! rustc 版本的逐字节离线比对仍待 VM / 人工执行**，不据本记录扩大为跨平台
//! 确定性结论；不声称双平台 / 全平台 / 全 CPU 确定性已达成。
//!
//! 1.0 迭代块十八基线重取（R3.2 维护费阈值回退选行，仍 v12，未 bump）：
//! 新增 `CombatConstants` 的 `upkeep_row_index` / `upkeep_row_low` /
//! `upkeep_row_high` 默认中性可注入字段（三行候选阈值 + 选行索引），经
//! `MeleeMechanismsConstants::hash` 编入 `compute_defs_hash()` →
//! `defs_hash` / `content_hash`，而 `compute_state_hash()` 纳入
//! `self.defs.content_hash()`，故定义层哈希参与取值变化、基线必变。
//! 纯函数 `effective_upkeep_thresholds()` 按索引 0..=2 选中一行阈值、
//! 越界（含默认 -1）回退既有两标量阈值；`upkeep_percent` /
//! `upkeep_lumber_percent` 消费它 → `gather()` 采金 / 采木真正按选中
//! 行档位折减。默认 -1 时既有两标量路径逐字节不变、完全兼容既有注入。
//! 不新增 `UnitState` 权威字段 / 帧阶段 / 不改 proto / Spawn 命令面 /
//! 快照形状 / 状态哈希参与字段，`SNAPSHOT_VERSION` / `SIM_VERSION` /
//! `PROTOCOL_VERSION` 仍 12（ADR 0002 §6）；与 2026-11-29 阶段 1–3 /
//! 块二～块十七「定义层哈希变化、未 bump」同一先例。数值一律 `[待核]`、
//! 运行时读本机合法导出数据、不入库（ADR 0001 / 0004）。
//! 上文块十七段的旧值 `final_hash=0x044e2614781d531d`、整份文本旧
//! sha256
//!   为 `6a3bdf732dd6b688b2aab015472fbf472f211aedee2ee5d9eb7f8caca9ca0807`，
//! 作为历史沿革保留、不称失效、不冒充可免跑；本轮按新实现连跑两次实跑
//! 重取（非沿用旧记录）。
//!
//! Windows 侧（Windows 11 / x86_64 / rustc 1.99.1）按当前实现重取：
//! - 41 行 / 1371 字节，`final_hash=0xd6ac922a6fe947cf`；
//! - 整份输出文本 sha256
//!   为 `5c579222a2bc73b974807defa684ac7200df6071309299a09c77cc72475fab24`。
//! **Debian 12 x86_64 侧 v4–v12、macOS、其它 CPU 架构（ARM64 等）与其它
//! rustc 版本的逐字节离线比对仍待 VM / 人工执行**，不据本记录扩大为跨平台
//! 确定性结论；不声称双平台 / 全平台 / 全 CPU 确定性已达成。
//!
//! 块十九基线复核（R7.3 货架清单整表注入，2026-11-29）：本块只在内容层 /
//! app 层补「本机导出 `Misc/ShopShelves.json` → `FrozenDefinitions` →
//! `with_item_shop`」的注入通道，缺表时不调用注入、默认 `FrozenDefinitions`
//! 逐字节不变；本 example 用 `RtsMatch::create_with_world` 固定脚本、不经
//! app 层 / 内容层注入，故 `compute_defs_hash()` / `compute_state_hash()`
//! 的哈希参与字段与编码一字未变。按新实现连跑两次实跑重取（非沿用旧记录），
//! `final_hash=0xd6ac922a6fe947cf`、整份输出文本 sha256
//! 为 `5c579222a2bc73b974807defa684ac7200df6071309299a09c77cc72475fab24`
//! （41 行 / 1371 字节，`schema=golden-hash/1` 不变），与块十八同值：
//! 这是「默认路径逐字节不变」的实跑证据，不冒充「哈希布局未变」或
//! 「旧值可免跑」，也不据本记录扩大为跨平台确定性结论。
//!
//! 块二十基线复核（野怪营地整表注入，2026-11-29）：本块只在内容层 / app
//! 层补「本机导出 `Misc/CampScripts.json` / `DropTables.json` /
//! `NeutralCategories.json` → `FrozenDefinitions` 三段 → `with_creep_camps`」
//! 的注入通道，缺表时三 build 结果为空 `BTreeMap`、与既有传参完全等价、
//! 默认 `FrozenDefinitions` 逐字节不变；本 example 用
//! `RtsMatch::create_with_world` 固定脚本、不经 app 层 / 内容层注入，故
//! `compute_defs_hash()` / `compute_state_hash()` 的哈希参与字段与编码一字
//! 未变。按新实现连跑两次实跑重取（非沿用旧记录），仍为
//! `final_hash=0xd6ac922a6fe947cf`、整份输出文本 sha256
//! 为 `5c579222a2bc73b974807defa684ac7200df6071309299a09c77cc72475fab24`
//! （41 行 / 1371 字节，`schema=golden-hash/1` 不变），与块十八 / 块十九
//! 同值：这是「默认路径逐字节不变」的实跑证据，不冒充「哈希布局未变」或
//! 「旧值可免跑」，也不据本记录扩大为跨平台确定性结论。
//!
//! 块二十一基线重取（金矿玩法大块 / v13，2026-11-29）：路径 A (b) 的
//! R3.3 单矿上限 + R1.5 储量耗尽落地。`Gather` 命令面新增 `mine` 目标、
//! proto `GameplayGather` 启用 `reserved 2` 为 `uint64 mine = 2`，权威状态
//! `MeleeMechanismsState` 新增 `gold_mine_remaining` / `gold_mine_workers`
//! 两容器进入 `compute_state_hash()`，定义层 `CombatConstants` 三新字段
//! 经 `compute_defs_hash()` → `defs_hash` → `content_hash` 进入同一条链；
//! 逐帧哈希布局与内容身份均实质变化，故 `SNAPSHOT_VERSION` / `SIM_VERSION`
//! / `PROTOCOL_VERSION` 12→13 同步 bump、基线必变、不沿用块二十 v12 值。
//! Windows 侧（Windows 11 / x86_64 / rustc 1.99.1）按 v13 新实现连跑两次
//! 实跑重取（非沿用旧记录）：`final_hash=0xfd4b167009e36f66`、整份输出
//! 文本 sha256
//! 为 `96b10af91f18502bc80dc33e3df9625cd4411fdb20742715e48b3a7281df86b6`
//! （41 行 / 1371 字节，`schema=golden-hash/1` 不变）。上文块二十段旧值
//! `final_hash=0xd6ac922a6fe947cf` 作历史沿革保留、不称失效、不冒充可
//! 免跑。**Debian 12 x86_64 侧 v4–v13、macOS、其它 CPU 架构（ARM64 等）
//! 与其它 rustc 版本的逐字节离线比对仍待 VM / 人工执行**，不据本记录扩大
//! 为跨平台确定性结论。
//!
//! 块二十二基线复核（金矿实体来源并切换装配层，2026-11-30）：本块只在
//! `w3-client` 装配层把 `MeleeSetup` frame-0 已 `Spawn` 的两座金矿实体
//! （`local_mine` / `ai_mine`）填进三条采集路径的 `mine`（开局 `Gather` /
//! AI 外部脚本 / 交互采集只读注入），`w3-core` 命令面 / proto / 权威状态 /
//! 快照 / 状态哈希参与字段 / 三版本号（仍 13）一字未改；本 example 用
//! `RtsMatch::create_with_world` 固定脚本、不经 client / app 层注入，
//! `compute_defs_hash()` / `compute_state_hash()` 的哈希参与字段与编码
//! 一字未变，故按新实现连跑两次实跑重取（非沿用旧记录）仍为
//! `final_hash=0xfd4b167009e36f66`、整份输出文本 sha256
//! 为 `96b10af91f18502bc80dc33e3df9625cd4411fdb20742715e48b3a7281df86b6`
//! （41 行 / 1371 字节，`schema=golden-hash/1` 不变），与块二十一 v13
//! 同值——这是「默认路径逐字节不变」的实跑证据，不冒充「哈希布局未变」
//! 或「旧值可免跑」，也不据本记录扩大为跨平台确定性结论。
//!
//! 块二十三基线重取（链式弹跳与点目标登记集合结算，2026-11-30）：
//! `CombatConstants` 新增三个默认 0 中性可注入字段
//! （`chain_bounce_damage_per_tick` / `point_target_damage_per_tick` /
//! `point_target_radius_raw`）经 `CombatConstants::hash` 编入
//! `compute_defs_hash()` → `defs_hash` → `compute_state_hash()`，定义层
//! 哈希参与取值变化、基线必变，不沿用块二十二 v13 值；三版本号仍 13
//! （不改命令面 / proto / 快照形状 / 权威字段）。Windows 侧
//! （Windows 11 / x86_64 / rustc 1.99.1）按新实现连跑两次实跑重取
//! （非沿用旧记录）：`final_hash=0x319bf34487198667`、整份输出文本
//! sha256
//! 为 `239f6809b89375d76fd2d3bf81d98177e73b31848d7ed5eb2dae207db461c202`
//! （41 行 / 1371 字节，`schema=golden-hash/1` 不变）。上文块二十二段
//! 旧值 `final_hash=0xfd4b167009e36f66` 作历史沿革保留、不称失效、不
//! 冒充可免跑。**Debian 12 x86_64 侧 v4–v13、macOS、其它 CPU 架构
//! （ARM64 等）与其它 rustc 版本的逐字节离线比对仍待 VM / 人工执行**，
//! 不据本记录扩大为跨平台确定性结论。
//!
//! 块二十四基线重取（变身状态按 state_code 分档结算，2026-11-30）：
//! `CombatConstants` 新增两个默认 0 中性可注入字段
//! （`transform_damage_per_state_code` /
//! `transform_regen_hp_per_state_code`）经 `CombatConstants::hash` 编入
//! `compute_defs_hash()` → `defs_hash` → `compute_state_hash()`，定义层
//! 哈希参与取值变化、基线必变，不沿用块二十三值；三版本号仍 13
//! （不改命令面 / proto / 快照形状 / 权威字段）。Windows 侧
//! （Windows 11 / x86_64 / rustc 1.99.1）按新实现连跑两次实跑重取
//! （非沿用旧记录）：`final_hash=0x28bfccfcf864674b`、整份输出文本
//! sha256
//! 为 `6b6f7ee161db466553e062fdb786dd2cdcc4c7d4eb52687c7128dda4e53c2940`
//! （41 行 / 1371 字节，`schema=golden-hash/1` 不变）。上文块二十三
//! 段旧值 `final_hash=0x319bf34487198667` 作历史沿革保留、不称失效、
//! 不冒充可免跑。**Debian 12 x86_64 侧 v4–v13、macOS、其它 CPU 架构
//! （ARM64 等）与其它 rustc 版本的逐字节离线比对仍待 VM / 人工执行**，
//! 不据本记录扩大为跨平台确定性结论。
//!
//! 块二十五基线复核（回放录像保存 / 加载，2026-11-30）：本块只在
//! `w3-app` 应用层新增 `replay.rs`（录像字节格式 + 本机文件 IO），
//! 命令编解码复用 `w3-net` 既有帧批，`w3-core` 命令面 / proto / 权威
//! 状态 / 快照 / 状态哈希参与字段 / 三版本号（仍 13）一字未改；本
//! example 用 `RtsMatch::create_with_world` 固定脚本、不经 app 层注入，
//! `compute_defs_hash()` / `compute_state_hash()` 的哈希参与字段与编码
//! 一字未变，故按新实现连跑两次实跑重取（非沿用旧记录）仍为
//! `final_hash=0x28bfccfcf864674b`、整份输出文本 sha256
//! 为 `6b6f7ee161db466553e062fdb786dd2cdcc4c7d4eb52687c7128dda4e53c2940`
//! （41 行 / 1371 字节，`schema=golden-hash/1` 不变），与块二十四
//! 逐字节同值——这是「默认路径逐字节不变」的实跑证据，不冒充「哈希
//! 布局未变」或「旧值可免跑」，也不据本记录扩大为跨平台确定性结论。
//!
//! 块二十六基线复核（只读观看会话：变速 / 多视角 / 观战席位，2026-11-30）：
//! 本块承接用户 2026-11-30 范围拍板，只在 `w3-client` 表现层新增
//! `viewing.rs`（纯整数 `PlaybackSpeed` / `ViewSeat` / `SpectatorRegistry`
//! / `ViewingSession`、复用既有 `FrameAccumulator`），`w3-core` 命令面 /
//! proto / 权威状态 / 快照 / 状态哈希参与字段 / 三版本号（仍 13）一字
//! 未改；观看会话不持有 / 不写入 `RtsMatch`，MUST NOT 进状态哈希 / 快照
//!（ADR 0002 §2、§5）。本 example 用 `RtsMatch::create_with_world` 固定
//! 脚本、不经 client / app 层观看会话，`compute_defs_hash()` /
//! `compute_state_hash()` 的哈希参与字段与编码一字未变，故按新实现连跑
//! 两次实跑重取（非沿用旧记录）仍为 `final_hash=0x28bfccfcf864674b`、
//! 整份输出文本 sha256
//! 为 `6b6f7ee161db466553e062fdb786dd2cdcc4c7d4eb52687c7128dda4e53c2940`
//! （41 行 / 1371 字节，`schema=golden-hash/1` 不变），与块二十四 /
//! 块二十五逐字节同值——这是「默认路径逐字节不变」的实跑证据，不冒充
//! 「哈希布局未变」或「旧值可免跑」，也不据本记录扩大为跨平台确定性结论。
//!
//! 块二十七基线复核（R12.5 客户端重连会话接线 / 中途加入降级契约，2026-11-30）：
//! 本块承接用户 2026-11-30 范围拍板与块二十六如实标注的「客户端会话接线 /
//! 中途加入降级契约属后续块」边界，只在 `w3-client` 表现层新增 `rejoin.rs`
//! （`RejoinController` 生命周期相位 + 降级决策）与 `NetSessionDriver` 的只读
//! 门 / 追帧接线（非 `Active` 相位显式拒绝命令、不本地代跑）。`w3-core` 命令面
//! / proto / 权威状态 / 快照 / 状态哈希参与字段 / 三版本号（仍 13）一字未改；
//! 控制器结构上不持有 / 不写入 `RtsMatch`，MUST NOT 进状态哈希 / 快照
//! （ADR 0002 §2、§5）。本 example 用 `RtsMatch::create_with_world` 固定脚本、
//! 不经 client 层会话接线，`compute_defs_hash()` / `compute_state_hash()` 的
//! 哈希参与字段与编码一字未变，故按新实现连跑两次实跑重取（非沿用旧记录）
//! 仍为 `final_hash=0x28bfccfcf864674b`、整份输出文本 sha256
//! 为 `6b6f7ee161db466553e062fdb786dd2cdcc4c7d4eb52687c7128dda4e53c2940`
//! （41 行 / 1371 字节，`schema=golden-hash/1` 不变），与块二十四 / 块二十五
//! / 块二十六逐字节同值——这是「默认路径逐字节不变」的实跑证据，不冒充「哈希
//! 布局未变」或「旧值可免跑」，也不据本记录扩大为跨平台确定性结论。
//!
//! 块二十八基线重取（被动 proc 订阅 / Buff 分类登记集合结算，2026-11-30）：
//! 本块在 `CombatConstants` 新增四个默认 0 中性可注入字段，经
//! `CombatConstants::hash` 编入 `compute_defs_hash()` → `defs_hash` →
//! `compute_state_hash()` 的 `self.defs.content_hash()`，定义层哈希参与取值
//! 变化、基线必变、不沿用块二十七值；三版本号仍 13、未 bump。默认全 0 时
//! `advance_faction_mechanics` 两段新结算门控不进，既有行为逐字节不变。
//! 按新实现连跑两次实跑重取（非沿用旧记录）：
//! `final_hash=0x3151f07898351abd`、整份输出文本 sha256
//! 为 `0633060a72b86995c438edd182c007c17e4510b5907476425053533fb794a5f4`
//! （41 行 / 1371 字节，`schema=golden-hash/1` 不变）；块二十七段旧值
//! `0x28bfccfcf864674b` 作历史沿革保留、不称失效、不冒充可免跑；
//! 不据本记录扩大为跨平台确定性结论（ADR 0002 复核记录同步）。
//!
//! 块二十九基线复核（召唤物到期生命周期闭环，2026-11-30）：本块是结构性
//! 生命周期闭环修复（`advance_ability_system` 到期时把召唤实体写既有权威
//! 字段 `alive = false` 并清订单 / 路径），零新增常量 / 权威字段 / 帧阶段 /
//! proto / 快照形状 / 状态哈希参与字段，三版本号仍 13、未 bump；改动只发生
//! 在含召唤物到期的对局。本 example 用 `RtsMatch::create_with_world` 固定
//! 脚本、不含施法 / 召唤，`compute_defs_hash()` / `compute_state_hash()` 的
//! 哈希参与字段与编码一字未变，故按新实现连跑两次实跑重取（非沿用旧记录）
//! 仍为 `final_hash=0x3151f07898351abd`、整份输出文本 sha256
//! 为 `0633060a72b86995c438edd182c007c17e4510b5907476425053533fb794a5f4`
//! （41 行 / 1371 字节，`schema=golden-hash/1` 不变），与块二十八逐字节同值
//! ——这是「默认路径逐字节不变」的实跑证据，不冒充「哈希布局未变」或「旧值
//! 可免跑」；不据本记录扩大为跨平台确定性结论（ADR 0002 复核记录同步）。
//!
//! 块三十基线重取（R5.3 克制矩阵维度 7×8 + 完整按 DefId，2026-12-01）：
//! 本块把 `ATTACK_TYPE_COUNT` 4→7 / `ARMOR_TYPE_COUNT` 4→8、`SYNTHETIC_DAMAGE_MATRIX`
//! 与 `CombatConstants` 定长数组扩到 7，`ConstantsPatch` 补 6 列（140→146），
//! `Spawn` 命令面 / proto / `UnitState.def_id` / `PositionRecord.def_id` 全套新增，
//! `def_id` 进状态哈希 / 快照 / `first_difference()` / `restore_snapshot` 四处同步，
//! 定义层新增 `unit_type_codes` 表进 `compute_defs_hash`，三版本号 13→14 全套同步。
//! `CombatConstants::hash()` 数组长度变化 + `def_id` 新字段进 `hash_unit` +
//! `compute_defs_hash` 追加编码段，defs_hash 与逐帧布局均实质变化、基线必变、
//! 不沿用块二十九值；回落派生（码 0..3）与中性矩阵保证无导出表时既有结算
//! 逐字节不变，但哈希参与字段已变、不冒充「哈希布局未变」。按新实现连跑两次
//! 实跑重取（非沿用旧记录）：`final_hash=0xbab4a7b9d2c62d7a`、整份输出文本
//! sha256 为 `b7e174f1b5a956059b8cfce4203ce2858f1a27ff3621d0fec7cbe3f0e8e88dcd`
//! （41 行 / 1371 字节，`schema=golden-hash/1` 不变）；块二十九旧值
//! `0x3151f07898351abd` 作历史沿革保留、不称失效、不冒充可免跑；
//! 不据本记录扩大为跨平台确定性结论（ADR 0002 复核记录同步）。
//! 块三十一基线重取（R10.3 月亮井存量消耗生命周期，2026-12-01）：
//! 本块在 `CombatConstants` 新增一个默认 0 中性可注入字段
//! `moon_well_charges`，经 `CombatConstants::hash` 编入
//! `compute_defs_hash()` → `defs_hash` → `compute_state_hash()` 的
//! `self.defs.content_hash()`，定义层哈希参与取值变化、基线必变、
//! 不沿用块三十值；三版本号仍 14、未 bump（零新增权威字段 / 命令面 /
//! proto / 快照形状，存量消耗复用既有 `FactionMechanicsState.moon_wells`
//! 权威字段的值语义切换）。默认 `charges = 0` 时存量段门控不进、
//! `BindMoonWell` 回落既有绑定一次性恢复行为、既有结算逐字节不变，但
//! 哈希参与字段已变、不冒充「哈希布局未变」。按新实现连跑两次实跑重取
//! （非沿用旧记录）：`final_hash=0x615db87f94a644ac`、整份输出文本 sha256
//! 为 `dc295676e88de4ad7b42f7a8496d1eac4e8663d8e741f9623b056017f13df29e`
//! （41 行 / 1371 字节，`schema=golden-hash/1` 不变）；块三十旧值
//! `0xbab4a7b9d2c62d7a` 作历史沿革保留、不称失效、不冒充可免跑；
//! 不据本记录扩大为跨平台确定性结论（ADR 0002 复核记录同步）。
//! 块三十二基线重取（R6.4 属性书永久加成，2026-12-02）：本块在
//! `StatMods` 新增 `bonus_str` / `bonus_agi` / `bonus_int` 三个权威
//! 运行态字段，`UnitGameplayState::hash` 显式追加三段 `write_i64`
//! 编码；`ItemShopDefinitions` 新增 `tome_bonuses` 登记并进 `hash`。
//! 即使默认全 0 中性，`compute_state_hash` 的哈希布局也已改变、
//! 基线必变、不沿用块三十一值；新增权威运行态字段按 ADR 0002
//! 联动 `SNAPSHOT_VERSION` / `SIM_VERSION` / `PROTOCOL_VERSION`
//! 14→15，旧 v14 及更早快照 / 回放 / 网络包明确拒绝。按新实现连跑
//! 两次实跑重取（非沿用旧记录）：`final_hash=0x0a7989b915f8af24`、
//! 整份输出文本 sha256 为 `e3aaae9172e9b8cec3b830eaa77540b87d430f6fcf8e60365d7915e8983d2e96`
//! （41 行 / 1371 字节，`schema=golden-hash/1` 不变）；块三十一旧值
//! `0x615db87f94a644ac` 作历史沿革保留、不称失效、不冒充可免跑；
//! 不据本记录扩大为跨平台确定性结论（ADR 0002 复核记录同步）。
//! 块三十三基线重取（R6.4 攻速承接 + 攻击冷却权威字段，2026-12-02）：
//! 本块在 `UnitGameplayState` 新增 1 个权威运行态字段
//! `attack_cooldown_frames`，`UnitGameplayState::hash` 显式追加一段
//! `write_u32` 编码；`CombatConstants` 新增 `base_attack_interval_frames`
//! / `agi_attack_speed_percent_per_point` 两个可注入常量并进 `hash`。
//! 即使默认全 0 中性，哈希布局也已改变、基线必变、不沿用块三十二值；
//! 新增权威运行态字段按 ADR 0002 §7 联动 `SNAPSHOT_VERSION` /
//! `SIM_VERSION` / `PROTOCOL_VERSION` 15→16（本块 proto 线格式一字
//! 不动、仅因联动 bump），旧 v15 及更早快照 / 回放 / 网络包明确拒绝。
//! 按新实现连跑两次实跑重取（非沿用旧记录）：`final_hash=0x8507a31605387218`、
//! 整份输出文本 sha256 为 `3e419546996fa60deeb97485bc238cebe01395f1bdc16a5beafcf4d63ed2054a`
//! （41 行 / 1371 字节，`schema=golden-hash/1` 不变）；块三十二旧值
//! `0x0a7989b915f8af24` 作历史沿革保留、不称失效、不冒充可免跑；
//! 不据本记录扩大为跨平台确定性结论（ADR 0002 复核记录同步）。
//! 块三十四基线重取（两套 DefId 空间对齐，2026-12-02）：本块在
//! `ItemShopDefinitions` 新增 `def_id_aliases` 冻结定义登记，并在
//! `ItemShopDefinitions::hash` 显式追加 `write_u64(len)` 与每对
//! key/value 编码，经 `compute_defs_hash` → `defs_hash` →
//! `compute_state_hash()` 的 `self.defs.content_hash()` 使哈希布局
//! 改变、基线必变、不沿用块三十三值；即使默认空表也写入 len 标记，
//! 不冒充「哈希布局未变」。本块为纯冻结定义层改动、无新增权威
//! 运行态字段，三版本号仍 16（不升），旧 v15 及更早拒绝边界不变。
//! 按新实现连跑两次实跑重取（非沿用旧记录）：`final_hash=0xdefcd1bb1abd39b1`、
//! 整份输出文本 sha256 为 `be38cf34679d8eff77d2a10df18ce0c6e0eb2b0e5ecf1211619a1235cb9ab5ff`
//! （41 行 / 1371 字节，`schema=golden-hash/1` 不变）；块三十三旧值
//! `0x8507a31605387218` 作历史沿革保留、不称失效、不冒充可免跑；
//! 不据本记录扩大为跨平台确定性结论（ADR 0002 复核记录同步）。
//! 块三十五基线复核（道具真值注入 → 结算链路，2026-12-02）：本块只在
//! `RtsMatch` 新增 `apply_item_stat_mods()` 结算接线（拾取永久宝物 /
//! 购买完成 / 使用消耗品三处），沿块三十四 `item_identity()` 查到
//! `ItemDef.hp_mod` / `damage_mod` 后经既有 `Settlement::apply_stat_mod`
//! 写入既有权威运行态 `stat_mods`，攻击结算 / 治疗封顶已消费这两字段。
//! 零新增权威字段、零 `hash()` / 快照形状 / 命令面 / proto 变化，三版本
//! 号仍 16（不升）；默认中性（`item_identity` 返回 `None` 或修正全 0）
//! 逐字节不变，故 defs_hash / 状态哈希布局不变、golden hash 基线不变。
//! 按新实现连跑两次实跑复核（非沿用旧记录、不冒充可免跑）：
//! `final_hash=0xdefcd1bb1abd39b1`、整份输出文本 sha256 为
//! `be38cf34679d8eff77d2a10df18ce0c6e0eb2b0e5ecf1211619a1235cb9ab5ff`
//! （41 行 / 1371 字节，`schema=golden-hash/1` 不变），与块三十四记录
//! 逐字节一致、两次运行 `diff` 无差异；不据本记录扩大为跨平台确定性
//! 结论（ADR 0002 复核记录同步）。
//! 块三十六基线复核（道具属性修正回退，2026-12-02）：本块在
//! `ItemInstanceState` 新增 `applied_damage_mod` / `applied_hp_mod`
//! 两个权威运行态账本字段，并在 `CreepCampState::hash` 的
//! `item_instances` 循环内逐实例显式 `write_i64` 编码（默认 0
//! 也写入、不冒充哈希布局未变）；`first_difference` 增
//! `creep_item_applied_mods` 独立诊断名、`Settlement` 增
//! `revert_stat_mod` 对称入口，四处同步 + 三版本号 16→17（proto
//! 线格式一字不动、仅联动 bump）。但本 example 脚本不含任何道具
//! 实例（`item_instances` 空表），循环内新增编码段不参与取值，
//! 定义层 `defs_hash` 亦未变，故 golden hash 基线不变。按新实现
//! 连跑两次实跑复核（非沿用旧记录、不冒充可免跑）：
//! `final_hash=0xdefcd1bb1abd39b1`、整份输出文本 sha256 为
//! `be38cf34679d8eff77d2a10df18ce0c6e0eb2b0e5ecf1211619a1235cb9ab5ff`
//! （41 行 / 1371 字节，`schema=golden-hash/1` 不变），
//! 与块三十五记录逐字节一致、两次运行 `diff` 无差异；不据本记录
//! 扩大为跨平台确定性结论（ADR 0002 复核记录同步）。
//! 块三十七基线复核（道具效果真值注入 A+B，2026-12-02）：A 在
//! `submit_use_item` 让使用效果优先按 `canonical_item_def` 对齐后的
//! `item_def` 查 `item_effects`、缺键回退 `instance.effect`；B 在 app
//! 注入层把 `ItemData.abilList` 关联技能的 `CoreAbilityDef.effects`
//! 派生进 `item_effects`（Misc 显式非零优先、默认零效果补位）。两处
//! 均为结算接线 / 注入层改动：零新增权威运行态字段、零 `hash()` /
//! 快照形状 / 命令面 / proto 变化，三版本号仍 17（不升）；example
//! 脚本不调 `freeze_definitions`、无道具实例，故 defs_hash / 状态哈希
//! 布局不变、golden hash 基线不变。按新实现连跑两次实跑复核（非沿用
//! 旧记录、不冒充可免跑）：`final_hash=0xdefcd1bb1abd39b1`、整份输出文本
//! sha256 为 `be38cf34679d8eff77d2a10df18ce0c6e0eb2b0e5ecf1211619a1235cb9ab5ff`
//! （41 行 / 1371 字节，`schema=golden-hash/1` 不变），
//! 与块三十六记录逐字节一致、两次运行 `diff` 无差异；不据本记录扩大
//! 为跨平台确定性结论（ADR 0002 复核记录同步）。
//! 块三十八基线复核（② 真值独立通道 + ① 缺表显式报错，2026-12-02）：
//! ② 在 `FrozenDefinitions` 新增 `with_item_effects`（无条件、空表中性、
//! 重算 `defs_hash`），把 `ItemData.abilList` 派生的 SLK 真值覆盖进
//! `item_effects`，不再受 `Misc/ShopShelves.json` 是否为空门控；① 把
//! 加载层 16 张必需表改为缺失 / 解析失败显式报错。两处均为定义层 /
//! 加载层改动：零新增权威运行态字段、零 `hash()` / 快照形状 / 命令面 /
//! proto 变化，三版本号仍 17（不升）；example 脚本不调
//! `freeze_definitions`、无道具实例，且空表中性，故 defs_hash / 状态哈希
//! 布局不变、golden hash 基线不变。按新实现连跑两次实跑复核（非沿用
//! 旧记录、不冒充可免跑）：`final_hash=0xdefcd1bb1abd39b1`、整份输出文本
//! sha256 为 `be38cf34679d8eff77d2a10df18ce0c6e0eb2b0e5ecf1211619a1235cb9ab5ff`
//! （41 行 / 1371 字节，`schema=golden-hash/1` 不变），
//! 与块三十七记录逐字节一致、两次运行 `diff` 无差异；不据本记录扩大
//! 为跨平台确定性结论（ADR 0002 复核记录同步）。
//! 块三十九基线复核（③ 补齐导出数据，2026-12-02）：本块只新增
//! `tools/gen_misc_tables.py` 生成脚本与 `tools/test_gen_misc_tables.py`
//! 自测、同步文档与配置模板说明，**w3-core / w3-net / w3-client /
//! w3-relay / w3-render / w3-content 源码零 diff**。产物是本机导出目录
//! `<slk-dir>/Misc/*.json`（不入库，ADR 0001），不参与构建、不进权威
//! 状态 / 哈希 / 快照，三版本号仍 17（不升）。按新实现连跑两次实跑
//! 复核（非沿用旧记录、不冒充可免跑）：`final_hash=0xdefcd1bb1abd39b1`、
//! 整份输出文本 sha256 为 `be38cf34679d8eff77d2a10df18ce0c6e0eb2b0e5ecf1211619a1235cb9ab5ff`
//! （41 行 / 1371 字节，`schema=golden-hash/1` 不变），
//! 与块三十八记录逐字节一致、两次运行 `diff` 无差异；不据本记录扩大
//! 为跨平台确定性结论（ADR 0002 复核记录同步）。
//! 块四十基线复核（P25 单目标 AI / v18，2026-12-06）：`AiState.enabled`
//! 全局 bool 改为 `AiState.target: Option<PlayerId>`，`SetAi` 目标取外层
//! `GameplayCommand.player_id`，`run_ai` 只筛选目标席空闲实体；四处同步
//! 进哈希 / 快照 / 恢复 / 首差异，三版本号 17→18。状态哈希的 AI 段由
//! `write_u8(u8::from(enabled))` 改成显式 Option tag；本 example 脚本不
//! 提交 `SetAi`，目标恒为 `None`，tag 编码仍是单字节 0，命令编码、
//! 定义层与帧阶段均不变，故逐帧哈希布局不变、golden hash 基线不变。
//! 按新实现连跑两次实跑复核（非沿用旧记录、不冒充可免跑）：
//! `final_hash=0xdefcd1bb1abd39b1`、整份输出文本 sha256 为
//! `be38cf34679d8eff77d2a10df18ce0c6e0eb2b0e5ecf1211619a1235cb9ab5ff`
//! （41 行 / 1371 字节，`schema=golden-hash/1` 不变），与块三十九记录
//! 逐字节一致、两次运行 `diff` 无差异；不据本记录扩大为跨平台确定性
//! 结论（ADR 0002 复核记录同步）。
//!
//! p26 基线重取（v19 静态摆放身份派生，2026-12-06）：新增权威派生状态
//! `static_placement`（派生身份 + 稳定 `EntityId` 生成顺序）作为追加编码
//! 段进入 `compute_state_hash()`，`SNAPSHOT_VERSION` / `SIM_VERSION`
//! 18→19；本 example 走 `create_with_world`、静态摆放表为空，故派生实体
//! 集合为空、命令 / 定义层 / 帧阶段 / 随机流全部不变，但哈希链尾追加了
//! 派生身份与长度编码，逐帧哈希布局实质变化，基线必变、不沿用 v18 值、
//! 不声称逐字节不变。输出格式未变，`GOLDEN_SCHEMA` 仍为 `golden-hash/1`。
//!
//! 新旧值比较证据（同一生产入口 `cargo run -q -p w3-core --example
//! golden_hash`，41 行 / 1371 字节）：
//! - v18 旧值 `final_hash=0xdefcd1bb1abd39b1`、整份文本 sha256
//!   `be38cf34679d8eff77d2a10df18ce0c6e0eb2b0e5ecf1211619a1235cb9ab5ff`
//!   （块四十记录，已失效、不沿用）；
//! - v19 实跑重取 `final_hash=0xe0710a1e0964aeef`、整份文本 sha256
//!   `9c1725b48f344cf0efe643372128c585fef0d633b31ae63eb5973ee76687667f`。
//! 改坏验红 A-B：临时去掉 `static_placement.hash()` 追加段后本入口回到
//! v18 旧值，恢复正式实现后重新得到 v19 值，命令输出见交付报告。
//! **Debian 12 x86_64 侧 v19 逐字节离线比对仍待人工 / VM 执行；macOS、
//! 其它 CPU 架构（ARM64 等）与其它 rustc 版本仍属待验证项**，不得据本
//! 记录扩大为跨平台确定性结论或声称全平台达成（ADR 0002）。

//! 复核（1.0 迭代 M1 移除 4 张自定义结构表，2026-12-18）：`FrozenDefinitions`
//! 的营地脚本 / 掉落表 / 中立类别三段从 `compute_defs_hash` 移除，
//! `defs_hash` → `content_hash` → `compute_state_hash` 布局变化，按新实现
//! 连跑两次实跑重取（非沿用旧记录、不冒充可免跑）：
//! - 41 行 / 1371 字节，`final_hash=0x64b716e1af322186`、整份文本 sha256
//!   `6950dfad84f483417e3dd92e3a8426fdb157891067f673dd7fcc56d73ffb662a`；
//! - 两次输出逐字节一致，输出格式未变、`GOLDEN_SCHEMA` 仍为 `golden-hash/1`；
//! - 三版本号同步 bump 20→21、旧版本明确拒绝，记录值仅作人工比对留档。
//!
//! 复核（1.0 迭代 M2「订单 / 行为逐帧状态机 + 碰撞 / 寻路玩家分槽」，2026-12-19）：
//! 新增顶层权威状态 `order_behavior`（逐实体相位 / 当前行为 / 队列长度 /
//! 提交校验结论登记 / 玩家分槽）经 `OrderBehaviorRuntimeState::hash`
//! 追加到 `compute_state_hash()` 的 FNV-1a 链尾，逐帧哈希布局实质变化，
//! 三版本号 21→22 全套同步，故基线必变、不沿用 v21 值、不冒充可免跑。
//! 按新实现连跑两次实跑重取（不沿用旧记录、两次输出逐字节一致）：
//! - 41 行 / 1371 字节，`final_hash=0x63c15734f9ba9643`、整份文本 sha256
//!   `129e6a5ea719caf0a07cdec4c8defbc73efd5ff57742289244512f2e91c82290`；
//! - 输出格式未变，`GOLDEN_SCHEMA` 仍为 `golden-hash/1`；
//! - 上文 M1 的 `final_hash=0x64b716e1af322186` 已失效、不沿用；
//! - 本记录为 Debian13 VM（rustc 1.100.1 / x86_64）一侧实跑值，
//!   Windows / Debian 双平台逐字节比对与 macOS / ARM64 / 其它 rustc
//!   仍待人工 / VM 执行，不声称全平台确定性达成（ADR 0002）。
//!
//! 复核（1.0 迭代 M3「四族完整化 + 迷雾权威化」，2026-12-19）：新增顶层
//! 权威状态 `fog_of_war`（按 `PlayerId` 分槽的三态网格 / 当前可见集合 /
//! 已探索层）经 `FogOfWarState::hash` 追加到 `compute_state_hash()` 的
//! FNV-1a 链尾、进 `Snapshot` 顶层字段与 `first_difference()`，逐帧哈希
//! 布局实质变化，三版本号 22→23 全套同步，故基线必变、不沿用 v22 值、
//! 不冒充可免跑。按新实现连跑两次实跑重取（不沿用旧记录、`diff` 无差异）：
//! - 41 行 / 1371 字节，`final_hash=0xa5d7b3a7732ded86`、整份文本 sha256
//!   `5ce40ff977d9e5aa6db89f910bd569c72a15bc79793133a13d687c87d2210c05`；
//! - 输出格式未变，`GOLDEN_SCHEMA` 仍为 `golden-hash/1`；
//! - 上文 M2 的 `final_hash=0x63c15734f9ba9643` 已失效、不沿用；
//! - 本记录仍为 Debian13 VM 一侧实跑值，双平台逐字节比对与 macOS /
//!   ARM64 / 其它 rustc 仍待人工 / VM 执行，不声称全平台确定性达成。

//! 复核（1.0 迭代 M4「能力 / 效果层全量」，2026-12-19）：新增顶层权威状态
//! `ability_effect`（按 `(EntityId, DefId)` 稳定键序的效果组合身份 /
//! 分派计数 / 升级链快照与 R5 真值消费后的伤害）经 `EffectCompositionState::hash`
//! 追加到 `compute_state_hash()` 的 FNV-1a 链尾、进 `Snapshot` 顶层字段与
//! `first_difference()`，逐帧哈希布局实质变化，三版本号 23→24 全套同步，
//! 故基线必变、不沿用 v23 值、不冒充可免跑。按新实现连跑两次实跑重取
//! （不沿用旧记录、`diff` 无差异）：
//! - 41 行 / 1371 字节，`final_hash=0x04767bcef9797bc6`、整份文本 sha256
//!   `5fbbc394af4f9c91d331b9334478ed81420803c48c03a37d76c855e1a9394c99`；
//! - 输出格式未变，`GOLDEN_SCHEMA` 仍为 `golden-hash/1`；
//! - 上文 M3 的 `final_hash=0xa5d7b3a7732ded86` 已失效、不沿用；
//! - 本记录仍为 Debian13 VM（rustc 1.100.1 / x86_64）一侧实跑值，双平台
//!   逐字节比对与 macOS / ARM64 / 其它 rustc 仍待人工 / VM 执行，不声称
//!   全平台确定性达成。

//! 复核（v30 多 AI 目标权威态，2027-01-01）：`AiState.target` 改为
//! `AiState.targets: BTreeSet<PlayerId>`，`WorldGameplayState::hash` 的
//! 显式 Option tag 段改为显式长度 + `BTreeSet` 稳定席位序编码，逐帧哈希
//! 布局实质变化，故基线必变、不沿用旧记录；`SNAPSHOT_VERSION` /
//! `SIM_VERSION` / `PROTOCOL_VERSION` 29→30 全套同步（ADR 0002 §6-8）。
//! 本 example 不提交 `SetAi`、目标集合为空，命令 / 定义层 / 帧阶段 /
//! 随机流不变，变化只来自编码段本身；输出格式未变、`GOLDEN_SCHEMA`
//! 仍为 `golden-hash/1`。同一生产入口 `cargo run -q -p w3-core --example
//! golden_hash` 连跑两次实跑重取（`diff` 无差异、不冒充可免跑）：
//! - 41 行 / 1371 字节，`final_hash=0xe9778c94635978a1`、整份文本 sha256
//!   `e1b3b9d401010d33f1a9ad286c5d41c968c3f7a5e50294d59344a33edbdc6b8c`；
//! - 上文 M4 的 `final_hash=0x04767bcef9797bc6` 作为历史沿革保留、不沿用；
//! - 本记录为 Debian13 VM（rustc 1.101.0 / x86_64）一侧实跑值，Windows
//!   逐字节比对与 macOS / ARM64 / 其它 rustc 仍待人工 / VM 执行，不声称
//!   全平台确定性达成（ADR 0002 复核记录）。

//! 复核（v31 建筑放置 / 施工进度权威态，子 change
//! `ai-build-placement-authority`）：`WorldGameplayState` 追加
//! `building_placements`（施工占位 `BTreeMap` + 已完工占地 `BTreeSet`）
//! 两条权威字段，经 `WorldGameplayState::hash` 显式小端编码追加到
//! `compute_state_hash()` 的 FNV-1a 链；`GameplayCommandKind::Build`
//! （kind 码 43）为唯一新增玩法命令变体，`SNAPSHOT_VERSION` /
//! `SIM_VERSION` / `PROTOCOL_VERSION` 30→31 全套同步。逐帧哈希布局实质
//! 变化，故基线必变、不沿用 v30 值、不声称可免跑。本 example 不提交
//! `Build`、施工占位与占地集合为空，命令 / 定义层 / 帧阶段 / 随机流
//! 不变，变化只来自编码段本身；输出格式未变、`GOLDEN_SCHEMA` 仍为
//! `golden-hash/1`。同一生产入口 `cargo run -q -p w3-core --example
//! golden_hash` 连跑两次实跑重取（`diff -u` 无差异）：
//! - 41 行 / 1371 字节，`final_hash=0xcdff33aa71fa0e61`、整份文本 sha256
//!   `bfffda532d192d50dedf244b12c076fcd896a3bdcaefb11473a546a0a628ca55`；
//! - 上文 v30 的 `final_hash=0xe9778c94635978a1` 作为历史沿革保留、不沿用；
//! - 本记录为 Debian13 VM（rustc 1.101.0 / x86_64）一侧实跑值，Windows
//!   逐字节比对与 macOS / ARM64 / 其它 rustc 仍待人工 / VM 执行，不声称
//!   全平台确定性达成（ADR 0002 复核记录）。分层哈希链基线按同一新实现
//!   连跑两次重取为 `0xe1964f09f062840a`，不沿用 v30 的
//!   `0x7b8c8a0a2bd2680a`。

//! 复核（v32 采木命令 / 木材工人往返权威态，子 change
//! `ai-harvest-lumber`）：`WorldGameplayState` 追加 `lumber_harvest`
//! （木材工人 `BTreeMap` + 拒单计数 `BTreeMap`）两条权威字段，经
//! `WorldGameplayState::hash` 显式小端编码追加到 `compute_state_hash()`
//! 的 FNV-1a 链；`GameplayCommandKind::HarvestLumber`（kind 码 44）
//! 为唯一新增玩法命令变体，`SNAPSHOT_VERSION` / `SIM_VERSION` /
//! `PROTOCOL_VERSION` 31→32 全套同步。逐帧哈希布局实质变化，故基线必变、
//! 不沿用 v31 值、不声称可免跑。本 example 不提交 `HarvestLumber`、
//! 木材工人表与拒单计数为空，命令 / 定义层 / 帧阶段 / 随机流不变，
//! 变化只来自编码段本身；输出格式未变、`GOLDEN_SCHEMA` 仍为
//! `golden-hash/1`。同一生产入口 `cargo run -q -p w3-core --example
//! golden_hash` 连跑两次实跑重取（`diff -q` 无差异）：
//! - 41 行 / 1371 字节，`final_hash=0x2c8ca6a04f24c921`、整份文本 sha256
//!   `0761cc49d1f0883caa15b581d6b25d974443b57e5a4d1192b0e0c6ba6616e45c`；
//! - 上文 v31 的 `final_hash=0xcdff33aa71fa0e61` 作为历史沿革保留、不沿用；
//! - 本记录为 Debian13 VM（rustc 1.101.0 / x86_64）一侧实跑值，Windows
//!   逐字节比对与 macOS / ARM64 / 其它 rustc 仍待人工 / VM 执行，不声称
//!   全平台确定性达成（ADR 0002 复核记录）。分层哈希链基线按同一新实现
//!   连跑两次重取为 `0x03fd004ea799a00a`，不沿用 v31 的
//!   `0xe1964f09f062840a`。
//! 复核（v33 captain 四态机 / 编组、进攻、撤退权威态，子 change
//! `ai-captain-and-waves`）：`WorldGameplayState` 追加 `captains`
//! （按稳定 `PlayerId` 分槽的 `CaptainState`，全为整数与
//! `BTreeMap` / `BTreeSet` 稳定键序），经 `WorldGameplayState::hash`
//! → `CaptainState::hash` 显式小端编码追加到 `compute_state_hash()`
//! 的 FNV-1a 链；`SNAPSHOT_VERSION` / `SIM_VERSION` 32→33，
//! `PROTOCOL_VERSION` 32→33 同步，无新增玩法命令变体 / proto tag。
//! 逐帧哈希布局实质变化，故基线必变、不沿用 v32 值、不声称可免跑。
//! 本 example 不启用 AI、编组容器为空，命令 / 定义层 / 帧阶段 /
//! 随机流不变，变化只来自编码段本身；输出格式未变、`GOLDEN_SCHEMA`
//! 仍为 `golden-hash/1`。同一生产入口 `cargo run -q -p w3-core
//! --example golden_hash` 连跑两次实跑重取（`diff -q` 无差异）：
//! - 41 行 / 1371 字节，`final_hash=0x005cec7bd6a5ed81`、整份文本
//!   sha256 `4f28530bffde2faa4ea6d734573bbf5d2456af81cf6726177e1f7ba92b14f3a9`；
//! - 上文 v32 的 `final_hash=0x2c8ca6a04f24c921` 作为历史沿革保留、不沿用；
//! - 本记录为 Debian13 VM（rustc 1.101.0 / x86_64）一侧实跑值，Windows
//!   逐字节比对与 macOS / ARM64 / 其它 rustc 仍待人工 / VM 执行，不声称
//!   全平台确定性达成（ADR 0002 复核记录）。分层哈希链基线按同一新实现
//!   连跑两次重取为 `0x9dbeaaf4cb5fce0a`，不沿用 v32 的
//!   `0x03fd004ea799a00a`。
//! 复核（v34 开局经济真值，change `melee-1-0-openwar3-parity` 第一批）：
//! `FrozenDefinitions` 新增可选 `opening_economy` 段经 `compute_defs_hash`
//! 末尾 `0xA6` 独立段进入 `defs_hash` / `content_hash`，空段不追加任何字节；
//! 帧零开局金木投影进既有 `PlayerEconomy.gold` / `lumber`（已在状态哈希链），
//! 维护费在既有 `gather()` 路径一次性折减。`SNAPSHOT_VERSION` / `SIM_VERSION`
//! 33→34，`PROTOCOL_VERSION` 由 net-owner 并行处理。默认合成夹具未注入真值段，
//! 逐帧哈希布局与内容身份不变：按 v34 实现连跑两次
//! `cargo run -q -p w3-core --example golden_hash`（`diff -q` 无差异）实跑复核
//! `final_hash=0x005cec7bd6a5ed81`、41 行 / 1371 字节、整份文本 sha256
//! `4f28530bffde2faa4ea6d734573bbf5d2456af81cf6726177e1f7ba92b14f3a9`，
//! 与 v33 基线逐字节一致、无需换值重取（不声称跳过实跑）；macOS / 其它 CPU
//! 架构 / 其它 rustc 仍待人工 / VM 验证（ADR 0002 复核记录）。
//!
//! 复核（v35 采集往返权威态，change `melee-1-0-openwar3-parity` 第二批）：
//! `LumberWorker` 新增 `dropoff` / `carried_gold` / `is_gold` 三字段与
//! `LumberPhase::AtResource` / `ToDropoff` 两相位，经 `LumberHarvestState::hash`
//! → `WorldGameplayState::hash` 追加到逐帧 FNV-1a 链，四处同步并 bump
//! `SNAPSHOT_VERSION` / `SIM_VERSION` 34→35。本 example 未注入开局经济
//! 真值、未提交 `Gather` / `HarvestLumber`，`lumber_harvest.workers` 恒空，
//! 且新增字节仅在逐工人循环内写出，故默认中性路径哈希参与取值不变。按
//! v35 实现连跑两次 `cargo run -q -p w3-core --example golden_hash`
//! （`diff -q` 无差异）实跑复核：`final_hash=0x005cec7bd6a5ed81`、41 行 /
//! 1371 字节、整份输出文本 sha256
//! `4f28530bffde2faa4ea6d734573bbf5d2456af81cf6726177e1f7ba92b14f3a9`，
//! 与 v34 基线逐字节同值——这是「默认路径逐字节不变」的实跑证据，不冒充
//! 「哈希布局未变」或「旧值可免跑」；不声称全平台 / 全 CPU 确定性达成
//! （ADR 0002 复核记录）。

use w3_core::{
    Command, CommandKind, EntityId, Frame, MatchConfig, RtsMatch, SimFixed, StaticWorld,
};

/// 固定种子，与 `determinism.rs::config()` 一致。
const SEED: u64 = 0x5eed;
/// ADR 0002 冻结的 30 Hz 逻辑帧率。
const LOGIC_FPS: u32 = 30;
/// 固定内容哈希。
const CONTENT_HASH: u64 = 0xC0FFEE;
/// 合成静态世界的宽高（不读取地图数据）。
const WORLD_WIDTH: u32 = 16;
const WORLD_HEIGHT: u32 = 16;
/// 固定推进帧数，与 `determinism.rs` 交错测试的观测窗口一致。
const FRAME_COUNT: u64 = 40;
/// 输出格式与工具版本：编译期常量字面量，两端源码相同即字节相同。
const GOLDEN_SCHEMA: &str = "golden-hash/1";

/// 由整数字面量构造 Q47.16 定点值；显式处理错误，不静默吞错。
fn fixed(value: i64) -> SimFixed {
    SimFixed::from_int(value).expect("golden_hash: reason=fixed_conversion_failed")
}

/// 生成命令；初值全部为编译期常量。
fn spawn_kind(x: i64, y: i64) -> CommandKind {
    CommandKind::Spawn {
        x: fixed(x),
        y: fixed(y),
        hp: 100,
        speed: fixed(3),
        attack_damage: 100,
        attack_range: fixed(100),
        unit_def: 0,
        facing: 0,
    }
}

/// 移动命令；`group` 与 `append` 分别覆盖群体规划与追加订单。
fn move_kind(entity: EntityId, x: i64, y: i64, group: u32, append: bool) -> CommandKind {
    CommandKind::Move {
        entity,
        x: fixed(x),
        y: fixed(y),
        group,
        append,
    }
}

/// 硬编码的固定命令脚本，全部数值均为编译期字面常量。
///
/// 骨架与 `determinism.rs::script()` 同构：帧 0 玩家 1 / 2 各一个 Spawn
/// （按 `PlayerId -> Sequence -> Arrival` 稳定排序分配 ID 1 / 2）、帧 1 两个 Move、
/// 帧 6 一个 Stop、帧 12 一个 Move。此后追加 Spawn / Attack / SetObstacle /
/// RemoveObstacle / 群体移动 / 追加订单 / Noop，以覆盖更多确定性代码路径：
/// 攻击结算、动态占地与重规划、分帧群体规划、待执行订单队列、稳定排序中的空命令。
fn script() -> Vec<Command> {
    let first = EntityId::new(1).expect("golden_hash: reason=invalid_entity_id");
    let second = EntityId::new(2).expect("golden_hash: reason=invalid_entity_id");
    let third = EntityId::new(3).expect("golden_hash: reason=invalid_entity_id");

    vec![
        // 帧 0：两个 Spawn，稳定排序分配 ID 1 / 2。
        Command::new(Frame::new(0), 1, 1, spawn_kind(0, 0)),
        Command::new(Frame::new(0), 2, 1, spawn_kind(0, 0)),
        // 帧 1：两个普通移动，含负坐标（由世界边界 clamp）。
        Command::new(Frame::new(1), 1, 2, move_kind(first, 5, 3, 0, false)),
        Command::new(Frame::new(1), 2, 2, move_kind(second, -4, 2, 0, false)),
        // 帧 2：第三个单位，作为攻击目标，分配 ID 3。
        Command::new(Frame::new(2), 3, 1, spawn_kind(2, 2)),
        // 帧 3：同帧两次攻击，覆盖攻击结算与存活复核。
        Command::new(
            Frame::new(3),
            1,
            3,
            CommandKind::Attack {
                attacker: first,
                target: third,
            },
        ),
        Command::new(
            Frame::new(3),
            2,
            3,
            CommandKind::Attack {
                attacker: second,
                target: third,
            },
        ),
        // 帧 4：新增动态占地，触发在途单位确定性重规划。
        Command::new(
            Frame::new(4),
            1,
            4,
            CommandKind::SetObstacle {
                id: 1,
                x: 3,
                y: 0,
                w: 1,
                h: 4,
            },
        ),
        // 帧 6：Stop，与参考脚本一致。
        Command::new(Frame::new(6), 1, 5, CommandKind::Stop { entity: first }),
        // 帧 8：移除占地，再次触发重规划。
        Command::new(Frame::new(8), 1, 6, CommandKind::RemoveObstacle { id: 1 }),
        // 帧 10：新增第二个动态占地。
        Command::new(
            Frame::new(10),
            2,
            4,
            CommandKind::SetObstacle {
                id: 2,
                x: 6,
                y: 4,
                w: 2,
                h: 2,
            },
        ),
        // 帧 12：Move，与参考脚本一致。
        Command::new(Frame::new(12), 2, 5, move_kind(second, 9, 9, 0, false)),
        // 帧 14：同帧群体移动，覆盖分帧群体规划与稳定 ID 顺序。
        Command::new(Frame::new(14), 1, 7, move_kind(first, 7, 7, 7, false)),
        Command::new(Frame::new(14), 2, 6, move_kind(second, 7, 7, 7, false)),
        // 帧 18：追加订单，覆盖待执行订单队列。
        Command::new(Frame::new(18), 1, 8, move_kind(first, 1, 1, 0, true)),
        // 帧 20：Noop，覆盖不改变状态的命令也参与稳定排序。
        Command::new(Frame::new(20), 3, 2, CommandKind::Noop),
        // 帧 24：移除第二个动态占地。
        Command::new(Frame::new(24), 2, 7, CommandKind::RemoveObstacle { id: 2 }),
    ]
}

fn main() {
    let config = MatchConfig {
        seed: SEED,
        logic_fps: LOGIC_FPS,
        content_hash: CONTENT_HASH,
    };
    let world = StaticWorld::open_world(WORLD_WIDTH, WORLD_HEIGHT, SimFixed::ONE);
    let mut sim = RtsMatch::create_with_world(config, world);

    // 全部命令在任何 step() 之前一次性提交；到达序号按脚本顺序冻结。
    for command in script() {
        sim.submit_command(command)
            .expect("golden_hash: reason=command_rejected");
    }

    for _ in 0..FRAME_COUNT {
        // 帧号取步进前的逻辑帧：step() 提交后时钟 +1，与 0 基编号保持一致。
        let frame = sim.read_view().tick;
        sim.step();
        let hash = sim.compute_state_hash();
        print!("frame={frame} hash=0x{hash:016x}\n");
    }

    // 汇总行：最终哈希由同一纯函数重新计算，必然等于最后一帧的哈希。
    let final_hash = sim.compute_state_hash();
    print!("frames={FRAME_COUNT} final_hash=0x{final_hash:016x} schema={GOLDEN_SCHEMA}\n");
}
