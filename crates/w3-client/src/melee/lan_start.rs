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
//! **装配层呈现对齐投影（诚实边界）**：`inject_map` 把导出坐标 1:1 冻结
//! （ADR 0004 §1），动态实体经 `scene.rs:20` 的 `world_to_f32(raw)=raw/65536`
//! 落在 ±8192 导出单位空间；而地形 / 树 / 标记按 `real_map.rs:40-44` 的
//! `WORLD_SCALE=2/128=1/64` 缩放、相机 `OPENING_PAN` 与 `input.rs:325-327`
//! 的 `freeze_point` 都在 ±128 静态世界空间。本模块对**全部**开局 Spawn
//! 命令在装配层做 `raw/64` 纯整数投影，使双方与静态场景 / 相机 / 鼠标同源。
//! 这是与 `inject_map` 的 1:1 冻结语义**不同的装配层口径**，不改 `w3-app`
//! 注入口径、不动 `content_hash`（`world.identity()` 只取静态世界身份）、
//! 不新增浮点→权威状态路径，也不冒充原版 / 1:1 复刻。

use w3_content::ParsedMap;
use w3_core::{Command, CommandKind, Frame, FrozenDefinitions, SimFixed};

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
const MELEE_START_SEQUENCE_BASE: u32 = 10_000;

/// 每席位农民相对起始点的确定性固定偏移（导出世界单位，稳定顺序）。
///
/// 纯编译期整数常量，无随机源、无墙钟、无 `HashMap` 迭代；偏移经冻结边界
/// 转成 `SimFixed` 后叠加，不新增 `f64` → 权威状态的路径（ADR 0004）。
///
/// **间距实算依据（表现层 `[待核]` 装配参数，不冒充经典开局规则）**：
/// 动态单位按 `scene.rs` 的 `MODEL_DISPLAY_SCALE × ENTITY_DISPLAY_SCALE`
/// = 2 放大，即 `gltf_to_world` 的 `s = MODEL_WORLD_SCALE × 2 = 1/32`。
/// 本机导出的 `peasant` glTF 实体 geoset 局部跨度约 `129 × 69`（离线量测），
/// 换算世界水平足迹约 `4.1 × 2.2`、保守半跨度 `3 × 2`；`town-hall`
/// 实体主体局部跨度约 `360 × 366`，世界足迹约 `11.5 × 11.5`、保守半跨度
/// `6 × 6`。旧偏移 `(256,0)…(384,±128)` 经 `raw/64` 只隔 4–6 世界单位，
/// 7 个实体互相穿插成「红白半透明碎片」。
///
/// 现偏移按 `64 导出单位 = 1 世界单位`（`COORDINATE_DIVISOR` 同口径）取
/// `(20,-10) (20,0) (20,10) (32,-10) (32,10)` 世界单位：同行农民横距
/// `12`、同列纵距 `10`（与既有 `setup.rs:63` 的 `LOCAL_SPREAD=10` 同量级），
/// 均严格大于农民半跨度之和 `6` / `4`；第一列与主城主体横距 `20` 也
/// 严格大于 `3 + 6`（留 11 世界单位间隙），主城与农民簇清晰可辨。
/// 判据与改坏验红见 `lan_start_tests.rs` 的 AABB 不交叠回归。
const WORKER_OFFSETS: [(i64, i64); 5] = [
    (1280, -640),
    (1280, 0),
    (1280, 640),
    (2048, -640),
    (2048, 640),
];

/// 每席位命令数：1 个主城 + `WORKER_OFFSETS` 个农民。
pub(crate) const COMMANDS_PER_SEAT: u32 = 1 + WORKER_OFFSETS.len() as u32;

/// 冻结坐标到静态世界空间的整数投影分母。
///
/// `64 = EXPORT_TILE_SIZE / WORLD_TILE_SIZE`（`real_map.rs:38-44` 的
/// `WORLD_SCALE=2/128=1/64` 的冻结整数倒数）；纯整数除法向零截断，量化
/// 残差为 1/1024 世界单位，不新增 `f64` 算术或第二条浮点→权威状态路径。
/// 口径由装配层单点决定、两端同源，MUST NOT 因平台或地图不同变化。
pub(super) const COORDINATE_DIVISOR: i64 = 64;

/// 与 `w3_app::inject::owner_to_player`（`inject.rs:1225`）同口径的席位投影。
fn owner_to_player(owner: i64) -> u8 {
    owner.clamp(0, u8::MAX as i64) as u8
}

/// 一个已冻结的起始点（装配层只读派生数据）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct StartSeat {
    player: u8,
    creation_number: i64,
    index: usize,
    x_raw: i64,
    y_raw: i64,
}

/// 收集并稳定排序所有 `sloc` 起始点；缺起始点 / 冻结失败 / 重复席位显式报错。
fn collect_seats(parsed: &ParsedMap) -> Result<Vec<StartSeat>, String> {
    let mut seats = Vec::new();
    for (index, placement) in parsed.units.iter().enumerate() {
        if placement.type_id != START_LOCATION_ID {
            continue;
        }
        let frozen_x = w3_app::freeze_f64(placement.position.x).map_err(|error| {
            format!("lan_start: reason=invalid_start_x index={index} error={error}")
        })?;
        let frozen_y = w3_app::freeze_f64(placement.position.y).map_err(|error| {
            format!("lan_start: reason=invalid_start_y index={index} error={error}")
        })?;
        seats.push(StartSeat {
            player: owner_to_player(placement.owner),
            creation_number: placement.creation_number,
            index,
            // `freeze_f64` 已完成 `f64 → SimFixed`；此后只有整数投影 / 叠加。
            x_raw: frozen_x.raw() / COORDINATE_DIVISOR,
            y_raw: frozen_y.raw() / COORDINATE_DIVISOR,
        });
    }
    if seats.is_empty() {
        return Err("lan_start: reason=missing_start_location type_id=sloc".into());
    }
    seats.sort_by_key(|seat| (seat.player, seat.creation_number, seat.index));
    for pair in seats.windows(2) {
        if pair[0].player == pair[1].player {
            return Err(format!(
                "lan_start: reason=duplicate_seat player={}",
                pair[0].player
            ));
        }
    }
    Ok(seats)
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

/// 把 `inject_map` 1:1 冻结的 `Spawn` 坐标统一投影到静态世界空间。
///
/// 只动 `CommandKind::Spawn` 的 `x` / `y`，`ExecuteFrame` / `PlayerId` /
/// `Sequence` / 其余冻结初值与 `unit_def` 原样保留；`arrival` 由 `w3-net`
/// 提交时分配，注入命令到此处 MUST 仍为 0，否则显式报错（不静默改写
/// ADR 0002 §3 的到达序号）。非 `Spawn` 命令不允许混入开局摆放段。
pub(super) fn project_spawn_coordinates(commands: &[Command]) -> Result<Vec<Command>, String> {
    let mut projected = Vec::with_capacity(commands.len());
    for (index, command) in commands.iter().enumerate() {
        if command.arrival() != 0 {
            return Err(format!(
                "lan_start: reason=unexpected_arrival index={index} arrival={}",
                command.arrival()
            ));
        }
        let CommandKind::Spawn {
            x,
            y,
            hp,
            speed,
            attack_damage,
            attack_range,
            unit_def,
        } = command.kind
        else {
            return Err(format!(
                "lan_start: reason=unexpected_command_kind index={index}"
            ));
        };
        projected.push(Command::new(
            command.execute_frame,
            command.player_id,
            command.sequence,
            CommandKind::Spawn {
                x: SimFixed::from_raw(x.raw() / COORDINATE_DIVISOR),
                y: SimFixed::from_raw(y.raw() / COORDINATE_DIVISOR),
                hp,
                speed,
                attack_damage,
                attack_range,
                unit_def,
            },
        ));
    }
    Ok(projected)
}

/// 生成一条与 `inject_map` 冻结常量同口径的 `Spawn` 命令体。
///
/// `hp` / `speed` / `attack_damage` / `attack_range` 沿用 `inject_map`
/// （`inject.rs:1268-1290`）的编译期常量，均为 `[待核]` 装配层占位值；
/// `unit_def` 只作 FNV 定义层身份登记，不做定义层速度 / 伤害投影（定义层
/// `spd` 为 Q47.16 raw 量级、建筑为 0，而 frame-0 `Spawn` 要求 `speed>0`）。
fn spawn_kind(x: SimFixed, y: SimFixed, unit_def: w3_core::DefId) -> CommandKind {
    CommandKind::Spawn {
        x,
        y,
        hp: 100,
        speed: SimFixed::from_int(3).expect("lan_start: reason=bounded_spawn_speed"),
        attack_damage: 10,
        attack_range: SimFixed::from_int(10).expect("lan_start: reason=bounded_spawn_range"),
        unit_def,
    }
}

/// 从 `sloc` 起始点派生双方开局 `Spawn` 命令。
///
/// 每席位 1 个主城（`definition_id("htow")`）+ 5 个农民
/// （`definition_id("hpea")`），`Frame::new(0)`、`PlayerId` 按起始点 owner
/// 投影、`Sequence` 落在独立固定段 `[10_000, 10_000 + 席位数 × 6)`。
/// 缺 `sloc` / 冻结失败 / DefId 不在 `FrozenDefinitions` 键集合内 MUST
/// 以英文 `key=value` 显式报错，不静默降级（ADR 0004 / p20 方案 B）。
pub fn melee_start_commands(
    parsed: &ParsedMap,
    defs: &FrozenDefinitions,
) -> Result<Vec<Command>, String> {
    let hall_id = w3_app::definition_id(TOWN_HALL_ID);
    let worker_id = w3_app::definition_id(WORKER_ID);
    for (key, id) in [(TOWN_HALL_ID, hall_id), (WORKER_ID, worker_id)] {
        if !defs.units().contains_key(&id) {
            return Err(format!(
                "lan_start: reason=unit_def_not_in_definitions key={key} def_id={id}"
            ));
        }
    }
    let seats = collect_seats(parsed)?;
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
        let base = MELEE_START_SEQUENCE_BASE + seat_index as u32 * COMMANDS_PER_SEAT;
        let hall_x = SimFixed::from_raw(seat.x_raw);
        let hall_y = SimFixed::from_raw(seat.y_raw);
        commands.push(Command::new(
            Frame::new(0),
            seat.player,
            base,
            spawn_kind(hall_x, hall_y, hall_id),
        ));
        for (slot, &(dx, dy)) in WORKER_OFFSETS.iter().enumerate() {
            let x = offset_position(hall_x, dx)?;
            let y = offset_position(hall_y, dy)?;
            commands.push(Command::new(
                Frame::new(0),
                seat.player,
                base + 1 + slot as u32,
                spawn_kind(x, y, worker_id),
            ));
        }
    }
    Ok(commands)
}

#[cfg(test)]
#[path = "lan_start_tests.rs"]
mod tests;
