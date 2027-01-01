//! 联机 Melee 开局单位装配层（1.0 迭代 / `S1`）。
//!
//! 本机导出的地图（`units.yaml`）只有 `sloc` 起始点、金矿、野怪与中立建筑，
//! 没有各族主城 / 农民摆放；本模块从两个 `sloc` 起始点派生双方开局
//! `Spawn` 命令，补齐「开局己方主城 + 农民」这一装配层缺口。
//!
//! 规则基线（`docs/references/WC3-MELEE-RULES.md`）：`S1` 局域网联机对战、
//! `R12.2` 只传输入命令不传状态、`R12.7` AI 席位 `SetAi` / `run_ai`、
//! `R1.4` 可移动性过滤（`Spawn` 不生成 `Move`）、`R11.5` 重开同脚本。
//! 开局单位数量 / 坐标 / 种族选取属 `[待核]` 装配层参数
//! （`docs/references/UPSTREAM.md:109`：Melee 初始化动作表语义不在此仓库
//! 固定提交内），MUST NOT 冒充原版或 1:1 复刻。
//!
//! 全部为只读装配层派生：命令只经 `LanOpening` 的 `submit_input` → relay
//! 帧流 → 各端 `w3_net::apply_frame` 进入权威状态（R12.2 / ADR 0005 §4），
//! MUST NOT 本地静默 `submit_command`；不新增权威状态字段、不改 FNV-1a
//! 状态哈希字段集合或 `SNAPSHOT_VERSION` 快照（ADR 0002）。
//!
//! **装配层呈现对齐口径（诚实边界）**：`inject_map` 已在冻结边界把导出
//! 坐标按 `WORLD_COORDINATE_DIVISOR=64` 整数投影（ADR 0004 §1 / §3，与
//! 本模块 `COORDINATE_DIVISOR` 同源），动态实体、静态世界、地形 / 树 /
//! 标记（`WORLD_SCALE=2/128=1/64`）、相机 `OPENING_PAN` 与
//! `input.rs` 的 `freeze_point` 同处 ±128 玩法世界空间。故本模块派生的
//! 开局 Spawn 命令与注入摆放批 MUST NOT 再做第二次 `raw/64` 投影；
//! 只新增整数偏移与校验，不改 `w3-app` 注入口径、不动 `content_hash`
//! （`world.identity()` 只取静态世界身份）、不新增浮点→权威状态路径，
//! 也不冒充原版 / 1:1 复刻。

use w3_content::ParsedMap;
use w3_core::{Command, CommandKind, DefId, FactionSlot, Frame, FrozenDefinitions, SimFixed};

use super::defs::Race;
use super::lan_seats::SeatPlan;

/// 起始点摆放的 `typeId`（导出表 FourCC）。
pub(crate) const START_LOCATION_ID: &str = "sloc";
/// 主城 / 农民摆放的 `typeId`；`unit_def` 由 `definition_id` 走 FNV-1a 冻结。
/// `runtime_models::bind_opening_entities` 复用同一对键反查 frame-0 命令，
/// 保证精确 `EntityId → 模型键` 绑定与开局命令口径同源。
pub(crate) const TOWN_HALL_ID: &str = "htow";
pub(crate) const WORKER_ID: &str = "hpea";

/// 开局命令独立固定 `Sequence` 段起点。
///
/// 避开 `injection.spawn_commands` 的 `index+1` 段与 `SET_AI_SEQUENCE`
/// （100_000），使 `ExecuteFrame → PlayerId → Sequence → Arrival`
/// 稳定排序的两端同源且不撞既有段（ADR 0002 §3）。
pub(super) const MELEE_START_SEQUENCE_BASE: u32 = 10_000;

/// 每席位农民相对起始点的确定性固定偏移（导出世界单位，稳定顺序）。
///
/// 纯编译期整数常量，无随机源、无墙钟、无 `HashMap` 迭代；偏移经冻结边界
/// 转成 `SimFixed` 后叠加，不新增 `f64` → 权威状态的路径（ADR 0004）。
///
/// **间距实算依据（表现层 `[待核]` 装配参数，不冒充经典开局规则）**：
/// 动态单位按 `scene.rs` 的 `MODEL_DISPLAY_SCALE × ENTITY_DISPLAY_SCALE`
/// = 1.2 放大，即 `gltf_to_world` 的 `s = MODEL_WORLD_SCALE × 1.2 = 3/160`。
/// 本机导出的 `peasant` glTF 实体 geoset 局部跨度约 `129 × 69`（离线量测），
/// 换算世界水平足迹约 `2.4 × 1.3`、保守半跨度 `2 × 1`；`town-hall`
/// 实体主体局部跨度约 `360 × 366`，世界足迹约 `6.8 × 6.9`、保守半跨度
/// `4 × 4`。旧偏移 `(256,0)…(384,±128)` 经 `raw/64` 只隔 4–6 世界单位，
/// 7 个实体互相穿插成「红白半透明碎片」。
///
/// 现偏移按 `64 导出单位 = 1 世界单位`（`COORDINATE_DIVISOR` 同口径）取
/// `(6,-3) (6,0) (6,3) (10,-3) (10,3)` 世界单位（相对主城 3–5 tile 量级，
/// 经典开局的一屏可辨簇）：同行农民横距 `4`、同列纵距 `3`，分别不小于
/// 农民半跨度之和 `4` / `2`；第一列与主城主体横距 `6` 也不小于 `2 + 4`，
/// 主城与农民簇清晰可辨且全部落在开局取景内。放大到 `20–32` 世界单位的
/// 旧值会让大半农民超出约 21 世界单位的水平视野半宽，是真窗口「看不到 5
/// 个农民」的根因；判据与改坏验红见 `lan_start_tests.rs` 的 AABB 不交叠
/// 回归与 `playable_assets_regression` 的 6 实体入镜判据。
pub(super) const WORKER_OFFSETS: [(i64, i64); 5] =
    [(384, -192), (384, 0), (384, 192), (640, -192), (640, 192)];

/// 开局取景 pad（世界单位，纯整数只读派生）。
///
/// 取 `WORKER_OFFSETS` 经 `COORDINATE_DIVISOR` 投影后的簇中心之半，与
/// `start_locations::opening_pan()` / `SeatPlan::camera_pan` 共用同一来源；
/// 两席与单机夹具因此不出现第二套硬编码焦点偏移。只作用于表现层取景，
/// MUST NOT 反写权威坐标、不进状态哈希 / 快照（ADR 0002）。
pub(super) const fn opening_view_pad() -> [i64; 2] {
    let mut sum_x = 0i64;
    let mut sum_y = 0i64;
    let mut index = 0;
    while index < WORKER_OFFSETS.len() {
        sum_x += WORKER_OFFSETS[index].0;
        sum_y += WORKER_OFFSETS[index].1;
        index += 1;
    }
    let count = WORKER_OFFSETS.len() as i64;
    [
        sum_x / count / COORDINATE_DIVISOR / 2,
        sum_y / count / COORDINATE_DIVISOR / 2,
    ]
}

/// 每席位命令数：1 个主城 + `WORKER_OFFSETS` 个农民。
pub(crate) const COMMANDS_PER_SEAT: u32 = 1 + WORKER_OFFSETS.len() as u32;
/// 开局 `Spawn` 的 100% 血量初值（与既有逐字节基线一致）。
pub(crate) const BASE_SPAWN_HP: i64 = 100;
/// 房间 handicap 经典档位（与 `menu::state::Handicap::percent` 同源）。
const HANDICAP_PERCENTS: [u8; 3] = [100, 75, 50];

/// 冻结坐标到静态世界空间的整数投影分母。
///
/// `64 = EXPORT_TILE_SIZE / WORLD_TILE_SIZE`（`real_map.rs:38-44` 的
/// `WORLD_SCALE=2/128=1/64` 的冻结整数倒数）；纯整数除法向零截断，量化
/// 残差为 1/1024 世界单位，不新增 `f64` 算术或第二条浮点→权威状态路径。
/// 口径由装配层单点决定、两端同源，MUST NOT 因平台或地图不同变化。
pub(super) const COORDINATE_DIVISOR: i64 = 64;

/// 一个已冻结的起始席位（装配层只读派生数据，席位由槽映射给定）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct StartSeat {
    seat: u8,
    x_raw: i64,
    y_raw: i64,
    /// 本席 `sloc` 导出角度（弧度）冻结成的权威离散角。
    facing: i64,
}

/// 用 `SeatPlan` 的合法双槽升序映射取得席位 1 / 2 与其冻结投影坐标。
///
/// P25 / D2：`sloc` 的原始 `owner` 只作元数据，MUST NOT 直接投影成席位；
/// 缺 / 重 / 多槽、非法 / 歧义 / 重叠与中立分类冲突一律由 `SeatPlan` 在
/// 启动前显式报错，不猜 `EntityId` 起始值、不按原始 owner 猜测或回退单槽。
fn collect_seats(parsed: &ParsedMap, defs: &FrozenDefinitions) -> Result<Vec<StartSeat>, String> {
    let plan = SeatPlan::from_map(parsed, defs)
        .map_err(|error| format!("lan_start: reason=seat_plan_failed detail={error}"))?;
    let mut seats = Vec::with_capacity(plan.seats().len());
    for (&slot, &seat) in plan.seats() {
        let (x, y) = plan
            .focus(seat)
            .ok_or_else(|| format!("lan_start: reason=missing_seat_focus seat={seat}"))?;
        // 与 Warsmash `createNewUnit` 的 `unitAngle → toDegrees → CUnit.facing`
        // 同构：开局单位朝向取自本席 `sloc` 的导出角度（弧度），经冻结边界
        // 换算成权威离散角；f64 只在装配层出现，不进权威状态（ADR 0004）。
        let angle = parsed
            .units
            .iter()
            .find(|unit| unit.type_id == START_LOCATION_ID && unit.owner == slot)
            .map(|unit| unit.angle)
            .unwrap_or(0.0);
        seats.push(StartSeat {
            seat,
            x_raw: x.raw(),
            y_raw: y.raw(),
            facing: discrete_facing(angle)?,
        });
    }
    // `BTreeMap<i64, u8>` 按原始槽升序迭代；显式按席位复排，不依赖迭代巧合。
    seats.sort_by_key(|entry| entry.seat);
    if seats.len() != 2 || seats[0].seat == seats[1].seat {
        return Err(format!(
            "lan_start: reason=unsupported_seat_layout count={}",
            seats.len()
        ));
    }
    Ok(seats)
}

/// 导出摆放角度（弧度）冻结成权威离散角（一整圈 = `ANGLE_SCALE`）。
///
/// 非有限角度显式报错；`f64` 只在冻结边界出现，换算结果进入
/// `CommandKind::Spawn.facing` 整数面（ADR 0004）。
fn discrete_facing(angle: f64) -> Result<i64, String> {
    if !angle.is_finite() {
        return Err("lan_start: reason=invalid_sloc_angle".to_string());
    }
    Ok((angle / std::f64::consts::TAU * w3_core::ANGLE_SCALE as f64).round() as i64)
}

/// 把导出单位偏移冻结成 `SimFixed` 并叠加到起始点；溢出显式报错。
fn offset_position(base: SimFixed, offset_export: i64) -> Result<SimFixed, String> {
    let offset = SimFixed::from_int(offset_export / COORDINATE_DIVISOR).map_err(|error| {
        format!("lan_start: reason=offset_freeze_failed offset={offset_export} error={error:?}")
    })?;
    base.checked_add(offset).map_err(|error| {
        format!("lan_start: reason=coordinate_overflow offset={offset_export} error={error:?}")
    })
}

/// 校验注入摆放批已落在玩法世界尺度，原样交出、不再二次投影。
///
/// `inject_map` 已在冻结边界完成 `freeze_f64(...).raw()/64` 投影，与
/// `COORDINATE_DIVISOR` 同源；再除一次会让帧 0 摆放比静态场景 / 相机小
/// 64 倍。`ExecuteFrame` / `PlayerId` / `Sequence` / 冻结初值与
/// `unit_def` 一字不动；`arrival` 由 `w3-net` 提交时分配，注入命令到
/// 此处 MUST 仍为 0，否则显式报错（不静默改写 ADR 0002 §3 的到达序号）。
/// 非 `Spawn` 命令不允许混入开局摆放段。
pub(super) fn validate_opening_placements(commands: &[Command]) -> Result<Vec<Command>, String> {
    for (index, command) in commands.iter().enumerate() {
        if command.arrival() != 0 {
            return Err(format!(
                "lan_start: reason=unexpected_arrival index={index} arrival={}",
                command.arrival()
            ));
        }
        if !matches!(command.kind, CommandKind::Spawn { .. }) {
            return Err(format!(
                "lan_start: reason=unexpected_command_kind index={index}"
            ));
        }
    }
    Ok(commands.to_vec())
}

/// 生成一条与 `inject_map` 冻结常量同口径的 `Spawn` 命令体。
///
/// `hp` / `speed` / `attack_damage` / `attack_range` 沿用 `inject_map`
/// （`inject.rs:1268-1290`）的编译期常量，均为 `[待核]` 装配层占位值；
/// `unit_def` 只作 FNV 定义层身份登记，不做定义层速度 / 伤害投影（定义层
/// `spd` 为 Q47.16 raw 量级、建筑为 0，而 frame-0 `Spawn` 要求 `speed>0`）。
fn spawn_kind(
    x: SimFixed,
    y: SimFixed,
    hp: i64,
    unit_def: w3_core::DefId,
    facing: i64,
) -> CommandKind {
    CommandKind::Spawn {
        x,
        y,
        hp,
        speed: SimFixed::from_int(3).expect("lan_start: reason=bounded_spawn_speed"),
        attack_damage: 10,
        attack_range: SimFixed::from_int(10).expect("lan_start: reason=bounded_spawn_range"),
        unit_def,
        facing,
    }
}

/// 从 `sloc` 起始点派生双方开局 `Spawn` 命令。
///
/// 每席位 1 个主城（`definition_id("htow")`）+ 5 个农民
/// （`definition_id("hpea")`），`Frame::new(0)`、`PlayerId` 取自两条合法
/// `sloc` 原始槽升序映射出的席位 1 / 2（P25 / D2），`Sequence` 落在独立
/// 固定段 `[10_000, 10_000 + 席位数 × 6)`。
/// 缺 `sloc` / 冻结失败 / DefId 不在 `FrozenDefinitions` 键集合内 MUST
/// 以英文 `key=value` 显式报错，不静默降级（ADR 0004 / p20 方案 B）。
pub fn melee_start_commands(
    parsed: &ParsedMap,
    defs: &FrozenDefinitions,
) -> Result<Vec<Command>, String> {
    // 既有入口保持默认人族双席的 FNV 键口径，逐字节不变（A 组夹具 / 回归基线）。
    let hall_id = w3_app::definition_id(TOWN_HALL_ID);
    let worker_id = w3_app::definition_id(WORKER_ID);
    for (key, id) in [(TOWN_HALL_ID, hall_id), (WORKER_ID, worker_id)] {
        if !defs.units().contains_key(&id) {
            return Err(format!(
                "lan_start: reason=unit_def_not_in_definitions key={key} def_id={id}"
            ));
        }
    }
    assemble_start_commands(
        parsed,
        defs,
        &[(hall_id, worker_id); 2],
        &[BASE_SPAWN_HP; 2],
    )
}

/// 房间 handicap 档位 → 开局 `Spawn` 权威血量初值（整数、无浮点）。
///
/// 只接受经典 100 / 75 / 50 档，未知档位以英文 `key=value` 显式失败，
/// 不静默回落 100%；两端房间槽位经 TCP 同步，帧 0 批因此同源。
pub fn handicap_spawn_hp(percents: &[u8; 2]) -> Result<[i64; 2], String> {
    let mut hps = [BASE_SPAWN_HP; 2];
    for (seat, percent) in percents.iter().enumerate() {
        if !HANDICAP_PERCENTS.contains(percent) {
            return Err(format!(
                "lan_start: reason=unknown_handicap_percent seat={seat} percent={percent}"
            ));
        }
        if *percent == 0 {
            return Err(format!(
                "lan_start: reason=zero_handicap_percent seat={seat}"
            ));
        }
        hps[seat] = BASE_SPAWN_HP * i64::from(*percent) / 100;
    }
    Ok(hps)
}

/// 房间选族 → 四族席位的稳定映射。
///
/// `FactionSlot::ALL` 由 app 层从本机导出 SLK `race` 列的**字典序**映射
/// （`inject.rs` build_faction_roles），不是原版族名事实；这里把 `Race`
/// 枚举顺序映射到该席位序是本项目 `[取舍]` 的稳定口径，MUST NOT 写成
/// 「原版种族顺序已核」。两端经同一冻结定义与房间槽位同步，结果同源。
fn race_slot(race: Race) -> FactionSlot {
    let index = match race {
        Race::Human => 0,
        Race::Orc => 1,
        Race::Undead => 2,
        Race::NightElf => 3,
        // 随机族 MUST 在装配前解析，不静默回落人族席位序。
        Race::Random => panic!("lan start: reason=unresolved_random_race"),
    };
    FactionSlot::ALL[index]
}

/// 按族从冻结定义数据驱动派生 `(主城, 农民)` 的 `DefId`。
///
/// 只查 `faction_unit_roles()` 的四族席位 / `is_worker` / `is_building` 与
/// `town_hall_defs()`，按 `BTreeMap` / `BTreeSet` 的稳定升序取首个命中；
/// 不硬编码原版 FourCC、不冻结导出真值、不冒充 1:1 复刻。任一类别缺项
/// MUST 以英文 `key=value` 显式失败，不静默回落人族（ADR 0001 / 0004）。
pub fn race_start_ids(defs: &FrozenDefinitions, race: Race) -> Result<(DefId, DefId), String> {
    let slot = race_slot(race);
    let units = defs.units();
    let roles = defs.faction_unit_roles();
    let worker = roles
        .iter()
        .find(|(id, role)| {
            role.slot == slot && role.is_worker && !role.is_building && units.contains_key(*id)
        })
        .map(|(id, _)| *id)
        .ok_or_else(|| {
            format!(
                "lan_start: reason=race_worker_missing slot={} race={race:?}",
                slot.code()
            )
        })?;
    let hall = defs
        .town_hall_defs()
        .iter()
        .find(|id| units.contains_key(*id) && roles.get(*id).is_some_and(|role| role.slot == slot))
        .copied()
        .ok_or_else(|| {
            format!(
                "lan_start: reason=race_town_hall_missing slot={} race={race:?}",
                slot.code()
            )
        })?;
    Ok((hall, worker))
}

/// 按房间两席选族派生开局 `Spawn` 命令（帧 0 批按族装配入口）。
///
/// 席位与坐标 / 序号 / 数量口径与 `melee_start_commands` 完全一致，只把
/// `unit_def` 换成该席种族的冻结定义键；两端房间槽位经 TCP 同步、
/// 冻结定义与地图同源，故帧 0 批与 Ready 摘要同源（p26 / D2 / ADR 0005）。
pub fn melee_start_commands_with_races(
    parsed: &ParsedMap,
    defs: &FrozenDefinitions,
    races: &[Race; 2],
    handicaps: &[u8; 2],
) -> Result<Vec<Command>, String> {
    let ids = [
        race_start_ids(defs, races[0])?,
        race_start_ids(defs, races[1])?,
    ];
    for (seat, (hall_id, worker_id)) in ids.iter().enumerate() {
        for (label, id) in [("town_hall", hall_id), ("worker", worker_id)] {
            if !defs.units().contains_key(id) {
                return Err(format!(
                    "lan_start: reason=unit_def_not_in_definitions seat={seat} kind={label} def_id={id}"
                ));
            }
        }
    }
    assemble_start_commands(parsed, defs, &ids, &handicap_spawn_hp(handicaps)?)
}

/// 两席 `(主城, 农民)` 定义键 + 权威血量初值 → 同一套帧 0 批装配
/// （坐标 / 序号 / 数量同源；hp 只作用于本席开局实体，不新增权威字段）。
fn assemble_start_commands(
    parsed: &ParsedMap,
    defs: &FrozenDefinitions,
    ids: &[(DefId, DefId); 2],
    hps: &[i64; 2],
) -> Result<Vec<Command>, String> {
    let seats = collect_seats(parsed, defs)?;
    let seat_count = u32::try_from(seats.len())
        .map_err(|_| "lan_start: reason=seat_count_overflow".to_string())?;
    let sequence_end = seat_count
        .checked_mul(COMMANDS_PER_SEAT)
        .and_then(|span| MELEE_START_SEQUENCE_BASE.checked_add(span))
        .ok_or_else(|| "lan_start: reason=sequence_overflow".to_string())?;
    // 与 AI 席位 `SetAi` 序列段显式隔离（不同命令命名空间，仍作静态守卫）。
    if sequence_end >= super::lan_setup::SET_AI_SEQUENCE {
        return Err(format!(
            "lan_start: reason=sequence_segment_overlap end={sequence_end}"
        ));
    }

    let mut commands = Vec::with_capacity(seats.len() * COMMANDS_PER_SEAT as usize);
    for (seat_index, seat) in seats.iter().enumerate() {
        let (hall_id, worker_id) = ids[seat_index.min(ids.len() - 1)];
        let hp = hps[seat_index.min(hps.len() - 1)];
        let base = MELEE_START_SEQUENCE_BASE + seat_index as u32 * COMMANDS_PER_SEAT;
        let hall_x = SimFixed::from_raw(seat.x_raw);
        let hall_y = SimFixed::from_raw(seat.y_raw);
        commands.push(Command::new(
            Frame::new(0),
            seat.seat,
            base,
            spawn_kind(hall_x, hall_y, hp, hall_id, seat.facing),
        ));
        for (slot, &(dx, dy)) in WORKER_OFFSETS.iter().enumerate() {
            let x = offset_position(hall_x, dx)?;
            let y = offset_position(hall_y, dy)?;
            commands.push(Command::new(
                Frame::new(0),
                seat.seat,
                base + 1 + slot as u32,
                spawn_kind(x, y, hp, worker_id, seat.facing),
            ));
        }
    }
    Ok(commands)
}

#[cfg(test)]
#[path = "lan_start_tests.rs"]
mod tests;
