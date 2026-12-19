//! P25 / D2 地图槽位稳定映射与本席装配（装配层只读派生）。
//!
//! 本机导出的 `units.yaml` 用原始 `owner` 表达经典地图槽号，`sloc` 是其中一个
//! 起始点摆放的 `typeId`；`w3_app::inject_map` 把 `owner` 经 `clamp(0,255)`
//! 直接投影成 Spawn 的 `PlayerId`，于是「槽 0」被内核当成 `NEUTRAL_OWNER`、
//! 「槽 1」被当成席 1，与 Relay 授予的 1/2 席完全错位（C2）。本模块在装配层
//! 把**恰好两个**合法原始槽按升序映射到席位 1、2，并只为确认为可玩槽的预放
//! 实体重映射 `PlayerId`；已明确中立的预放保留原归属，`sloc` 只作元数据、
//! MUST NOT 取得席位或进入权威 Spawn 的归属字段。
//!
//! 支持范围仅为当前经典双槽路径：`0` 起、最多 12 个可玩槽（本项目席位编号
//! 取舍，R12.1 只记经典最多 12 名玩家、不规定槽号起点），中立导出 owner
//! 为 `12..=15`。不在支持集合的值、未占用可玩槽、无法可靠分类或不能分辨的
//! 重叠起点一律在启动前以英文 `key=value` 显式失败，MUST NOT 当作中立后继续、
//! 不对所有 owner 整体平移或饱和、不回退为单槽对局（D2 / R1.1 / R12.1）。
//!
//! 本模块不持有 `RtsMatch`、不调用 `step()`、不新增权威状态字段；`sloc` 的
//! 原始浮点只经既有冻结边界 [`w3_app::freeze_f64`] 与静态世界整数投影
//! （`lan_start::COORDINATE_DIVISOR`）落在表现层坐标（ADR 0004）。席位 / 焦点
//! / 归属分类全是表现层只读派生，MUST NOT 进入 FNV-1a 状态哈希或
//! `SNAPSHOT_VERSION`（当前 24）快照（ADR 0002）。

use std::collections::{BTreeMap, BTreeSet};

use w3_content::{ParsedMap, UnitPlacement};
use w3_core::{Command, CommandKind, FactionSlot, FrozenDefinitions, NEUTRAL_OWNER, SimFixed};
use w3_net::melee::{SEAT_ONE, SEAT_TWO};

use super::lan_start::{COORDINATE_DIVISOR, START_LOCATION_ID, opening_view_pad};
use super::start_locations::project_sloc;

/// 经典可玩槽数量上限（0 起，故合法槽为 `0..PLAYABLE_SLOT_COUNT`）。
/// 本项目席位编号取舍，不是参考项目或经典规则里的槽号起点事实。
pub const PLAYABLE_SLOT_COUNT: i64 = 12;
/// 当前导出语义里已明确中立的最小 owner。
pub const NEUTRAL_OWNER_MIN: i64 = 12;
/// 当前导出语义里已明确中立的最大 owner。
pub const NEUTRAL_OWNER_MAX: i64 = 15;
/// 支持集合的 owner 上界（含）；超出即数值非法，不饱和、不猜测。
pub const SUPPORTED_OWNER_MAX: i64 = NEUTRAL_OWNER_MAX;

/// 一个原始起始点（装配层只读冻结数据）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct StartSlot {
    slot: i64,
    creation_number: i64,
    index: usize,
    x_raw: i64,
    y_raw: i64,
}

/// 单个原始摆放的归属分类（与 `ParsedMap.units` 同序）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlacementOwner {
    /// `sloc` 起始点：只作元数据，不进权威归属。
    StartLocation,
    /// 确认属于两个可玩槽之一，重映射到该席位。
    PlayableSeat(u8),
    /// 已明确中立的预放，保留原始 owner（不平移、不取得席位）。
    Neutral(u8),
}

/// 冻结席位映射与本席焦点。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SeatPlan {
    /// 原始槽 → 席位（升序两条，1 / 2）。
    seats: BTreeMap<i64, u8>,
    /// 原始摆放 → 归属分类，与 `ParsedMap.units` 逐项对应。
    owners: Vec<PlacementOwner>,
    /// 席位 → 起始点冻结投影坐标（静态世界空间 Q47.16 raw）。
    focuses: BTreeMap<u8, (SimFixed, SimFixed)>,
}

impl SeatPlan {
    /// 从既有 `ParsedMap.units` 的原始 `sloc` 读槽并验证，按原始槽升序映射 1/2。
    ///
    /// 先检查整数范围与槽合法性、恰好两个且唯一，再检查不能分辨的重叠起点、
    /// 预放归属冲突与冻结定义里的中立身份；`defs` 只用于「对照当前导出语义与
    /// 冻结定义」识别已明确中立的类型，不新增导出字段、不改冻结定义。
    pub fn from_map(parsed: &ParsedMap, defs: &FrozenDefinitions) -> Result<Self, String> {
        let mut slots = Vec::new();
        for (index, placement) in parsed.units.iter().enumerate() {
            let owner = placement.owner;
            if !(0..=SUPPORTED_OWNER_MAX).contains(&owner) {
                return Err(format!(
                    "lan_seats: reason=owner_out_of_supported_set index={index} owner={owner} supported=0..={SUPPORTED_OWNER_MAX}"
                ));
            }
            if placement.type_id != START_LOCATION_ID {
                continue;
            }
            if owner >= PLAYABLE_SLOT_COUNT {
                return Err(format!(
                    "lan_seats: reason=start_location_slot_invalid index={index} owner={owner} max_slot={PLAYABLE_SLOT_COUNT}"
                ));
            }
            // 两席落点 / 开局镜头焦点的单源冻结投影（D1 / ADR 0004）：
            // 与 `start_locations::EI_SLOC_WORLD`、地形 `WORLD_SCALE=1/64`、
            // 小地图归一化轴共用同一 WC3 X/Y 口径，不平移 `centerOffset`。
            let (focus_x, focus_y) = project_sloc(placement.position.x, placement.position.y)
                .map_err(|error| format!("lan_seats: {error} index={index}"))?;
            slots.push(StartSlot {
                slot: owner,
                creation_number: placement.creation_number,
                index,
                x_raw: focus_x.raw(),
                y_raw: focus_y.raw(),
            });
        }
        if slots.len() != 2 {
            return Err(format!(
                "lan_seats: reason=start_location_count_invalid count={} expected=2",
                slots.len()
            ));
        }
        slots.sort_by_key(|slot| (slot.slot, slot.creation_number, slot.index));
        if slots[0].slot == slots[1].slot {
            return Err(format!(
                "lan_seats: reason=duplicate_start_slot slot={}",
                slots[0].slot
            ));
        }
        // 不能分辨的重叠起点：冻结投影坐标相同或 creationNumber 相同。
        if (slots[0].x_raw, slots[0].y_raw) == (slots[1].x_raw, slots[1].y_raw)
            || slots[0].creation_number == slots[1].creation_number
        {
            return Err(format!(
                "lan_seats: reason=overlapping_start_location first={} second={}",
                slots[0].slot, slots[1].slot
            ));
        }
        let seats = BTreeMap::from([(slots[0].slot, SEAT_ONE), (slots[1].slot, SEAT_TWO)]);
        let focuses = BTreeMap::from([
            (
                SEAT_ONE,
                (
                    SimFixed::from_raw(slots[0].x_raw),
                    SimFixed::from_raw(slots[0].y_raw),
                ),
            ),
            (
                SEAT_TWO,
                (
                    SimFixed::from_raw(slots[1].x_raw),
                    SimFixed::from_raw(slots[1].y_raw),
                ),
            ),
        ]);

        let mut owners = Vec::with_capacity(parsed.units.len());
        let mut playable_positions: BTreeMap<(i64, i64), i64> = BTreeMap::new();
        for (index, placement) in parsed.units.iter().enumerate() {
            let owner = placement.owner;
            if placement.type_id == START_LOCATION_ID {
                owners.push(PlacementOwner::StartLocation);
                continue;
            }
            if let Some(&seat) = seats.get(&owner) {
                if is_neutral_definition(defs, placement) {
                    return Err(format!(
                        "lan_seats: reason=neutral_definition_ownership_conflict index={index} type_id={} owner={owner}",
                        placement.type_id
                    ));
                }
                let key = frozen_position(placement, index)?;
                if let Some(previous) = playable_positions.insert(key, owner) {
                    if previous != owner {
                        return Err(format!(
                            "lan_seats: reason=preplaced_ownership_conflict index={index} owner={owner} previous={previous}"
                        ));
                    }
                }
                owners.push(PlacementOwner::PlayableSeat(seat));
            } else if (NEUTRAL_OWNER_MIN..=NEUTRAL_OWNER_MAX).contains(&owner) {
                owners.push(PlacementOwner::Neutral(owner as u8));
            } else {
                // 未占用可玩槽：既非中立也非本局可玩席，不当作中立后继续。
                return Err(format!(
                    "lan_seats: reason=unclaimed_playable_owner index={index} owner={owner} slots={:?}",
                    seats.keys().collect::<Vec<_>>()
                ));
            }
        }
        Ok(Self {
            seats,
            owners,
            focuses,
        })
    }

    /// 原始槽 → 席位表（升序两条）。
    pub fn seats(&self) -> &BTreeMap<i64, u8> {
        &self.seats
    }

    /// 原始摆放 → 归属分类（与 `parsed.units` 同序）。
    pub fn owners(&self) -> &[PlacementOwner] {
        &self.owners
    }

    /// 席位对应的起始点冻结投影坐标（静态世界空间）。
    pub fn focus(&self, seat: u8) -> Option<(SimFixed, SimFixed)> {
        self.focuses.get(&seat).copied()
    }

    /// 席位对应的一次性开局镜头平移（表现层 `f32` 世界单位，纯只读派生）。
    ///
    /// 由同一冻结投影坐标 + `lan_start::opening_view_pad()` 给出，与
    /// `start_locations::opening_pan()` 的同源 pad 共用同一派生式：两席焦点
    /// 都是「本席 `sloc` 落点 + 同一 `WORKER_OFFSETS` 簇中心之半」，不来自
    /// CLI 标签、不来自镜头硬编码常量、不写死第二套偏移；缺 pad 会让农民
    /// 大半落在内容区之外（真窗口看不到 5 个农民的根因）。镜头参数
    /// MUST NOT 进权威状态 / 哈希 / 快照（R10.5 / ADR 0002）。
    pub fn camera_pan(&self, seat: u8) -> Option<[f32; 2]> {
        let (x, y) = self.focus(seat)?;
        let scale = w3_core::SCALE as f32;
        let pad = opening_view_pad();
        Some([
            x.raw() as f32 / scale + pad[0] as f32,
            y.raw() as f32 / scale + pad[1] as f32,
        ])
    }

    /// 只重映射确认为可玩槽的预放实体；中立归内核中立哨兵，`sloc` 只作元数据。
    ///
    /// 导出语义里的中立 owner（`12..=15`）只是**分类证据**；内核
    /// `NEUTRAL_OWNER` 为 0，且 `w3_net::melee::validate_opening_batch` 只
    /// 接受角色表席位或该哨兵，故中立预放在权威 Spawn 里保持中立身份
    /// （0），不取得席位、不被平移或饱和成可玩席（R1.1 / D2）。
    ///
    /// `commands` 必须是 `inject_map` 产出的稳定摆放批：每条 `Spawn` 的
    /// `Sequence == index + 1` 是与原始摆放配对**唯一**的稳定来源，不猜
    /// `EntityId` 起始值、不用速度占位猜模型或可移动性。其余冻结字段
    /// （`ExecuteFrame` / `Sequence` / 坐标 / `unit_def`）逐项原样保留，
    /// 只改 `PlayerId`；失败显式返回英文 `key=value` 原因，不静默降级。
    pub fn remap_spawns(
        &self,
        commands: &[Command],
        parsed: &ParsedMap,
    ) -> Result<Vec<Command>, String> {
        if self.owners.len() != parsed.units.len() {
            return Err(format!(
                "lan_seats: reason=placement_source_mismatch owners={} units={}",
                self.owners.len(),
                parsed.units.len()
            ));
        }
        let mut remapped = Vec::with_capacity(commands.len());
        for (index, command) in commands.iter().enumerate() {
            let placement_index = command
                .sequence
                .checked_sub(1)
                .and_then(|value| usize::try_from(value).ok())
                .ok_or_else(|| {
                    format!("lan_seats: reason=invalid_placement_sequence index={index}")
                })?;
            if placement_index >= parsed.units.len() {
                return Err(format!(
                    "lan_seats: reason=placement_index_out_of_range index={index} sequence={}",
                    command.sequence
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
                facing,
            } = command.kind
            else {
                return Err(format!(
                    "lan_seats: reason=unexpected_command_kind index={index}"
                ));
            };
            let player_id = match self.owners[placement_index] {
                PlacementOwner::StartLocation | PlacementOwner::Neutral(_) => NEUTRAL_OWNER,
                PlacementOwner::PlayableSeat(seat) => seat,
            };
            remapped.push(Command::new(
                command.execute_frame,
                player_id,
                command.sequence,
                CommandKind::Spawn {
                    x,
                    y,
                    hp,
                    speed,
                    attack_damage,
                    attack_range,
                    unit_def,
                    facing,
                },
            ));
        }
        // 稳定来源配对守卫：同一 sequence 不得指向不同摆放，且归属集合合法。
        let mut seen = BTreeSet::new();
        for command in &remapped {
            if !seen.insert(command.sequence) {
                return Err(format!(
                    "lan_seats: reason=duplicate_placement_sequence sequence={}",
                    command.sequence
                ));
            }
            if self.seats.values().any(|seat| seat == &command.player_id)
                || command.player_id == NEUTRAL_OWNER
                || self
                    .owners
                    .iter()
                    .any(|owner| owner == &PlacementOwner::Neutral(command.player_id))
            {
                continue;
            }
            return Err(format!(
                "lan_seats: reason=unmapped_authoritative_owner player_id={}",
                command.player_id
            ));
        }
        Ok(remapped)
    }

    /// 开局单位的可移动性走冻结 `UnitDef` 绑定（R1.4 / R13.6）。
    ///
    /// 只为本席位派生的 frame-0 命令按 `unit_def` 查冻结定义 `speed_raw`；
    /// 未登记定义显式按不可移动处理，动态产物仍走既有只读视图口径
    /// （`input::effective_movability`），MUST NOT 用视图 speed 覆盖本判据。
    /// p26 派生静态摆放先占 `EntityId` 1..=N，故 `derived_entity_count`
    /// 由内核实际派生段长度给出，帧 0 命令的实体 ID 从 `N+1` 起登记；
    /// 空派生段逐字节沿用旧 `index+1` 口径。派生实体本身不在本映射里，
    /// 仍由只读视图 speed 判据覆盖。返回的表现层只读映射 MUST NOT 进入
    /// 状态哈希 / 快照。
    pub fn opening_movability(
        &self,
        commands: &[Command],
        defs: &FrozenDefinitions,
        seat: u8,
        derived_entity_count: usize,
    ) -> BTreeMap<u64, bool> {
        let mut ordered: Vec<&Command> = commands.iter().collect();
        ordered.sort_by_key(|command| {
            (
                command.execute_frame.value(),
                command.player_id,
                command.sequence,
                command.arrival(),
            )
        });
        let mut map = BTreeMap::new();
        for (index, command) in ordered.iter().enumerate() {
            if command.player_id != seat {
                continue;
            }
            let CommandKind::Spawn { unit_def, .. } = command.kind else {
                continue;
            };
            let movable = defs
                .units()
                .get(&unit_def)
                .is_some_and(|unit| unit.speed_raw > 0);
            map.insert(derived_entity_count as u64 + index as u64 + 1, movable);
        }
        map
    }
}

/// 对照冻结定义识别明确中立的类型（只查登记类别，不用 rawcode 白名单 R1.2）。
fn is_neutral_definition(defs: &FrozenDefinitions, placement: &UnitPlacement) -> bool {
    let def_id = w3_app::definition_id(&placement.type_id);
    defs.neutral_building_kind(def_id).is_some()
        || defs
            .faction_role(def_id)
            .is_some_and(|role| role.slot == FactionSlot::Neutral)
}

/// 经既有冻结边界与整数投影给出摆放的稳定坐标键（不进权威状态）。
fn frozen_position(placement: &UnitPlacement, index: usize) -> Result<(i64, i64), String> {
    let x = w3_app::freeze_f64(placement.position.x).map_err(|error| {
        format!("lan_seats: reason=invalid_placement_x index={index} error={error}")
    })?;
    let y = w3_app::freeze_f64(placement.position.y).map_err(|error| {
        format!("lan_seats: reason=invalid_placement_y index={index} error={error}")
    })?;
    Ok((x.raw() / COORDINATE_DIVISOR, y.raw() / COORDINATE_DIVISOR))
}

#[cfg(test)]
#[path = "lan_seats_tests.rs"]
mod tests;
