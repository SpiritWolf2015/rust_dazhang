//! 四族帧 0 布阵的定点几何（R1.1 / R4.1 / R11.5 / R12.7 / ADR 0002）。

use w3_content::ParsedMap;
use w3_content::melee_opening::{OpeningParameters, PARAMETER_SCALE};
use w3_core::{ANGLE_SCALE, SimFixed, isqrt};

use super::defs::Race;
use super::lan_seats::{PlacementOwner, SeatPlan};
use super::lan_start::COORDINATE_DIVISOR;
use super::start_locations::project_sloc;

type Point = [i64; 2];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum OpeningRole {
    Base,
    Worker,
    Fighter,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct OpeningPosition {
    pub(super) role: OpeningRole,
    pub(super) key: &'static str,
    pub(super) point: Point,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct SeatGeometry {
    pub(super) focus: Point,
    pub(super) facing: i64,
    pub(super) positions: Vec<OpeningPosition>,
}

/// 仅采用经过 SeatPlan 确认为中立的原始金矿摆放坐标。
pub(super) fn neutral_mines(parsed: &ParsedMap, seats: &SeatPlan) -> Result<Vec<Point>, String> {
    parsed
        .units
        .iter()
        .zip(seats.owners())
        .filter(|(unit, owner)| {
            unit.type_id == "ngol" && matches!(owner, PlacementOwner::Neutral(_))
        })
        .map(|(unit, _)| {
            let (x, y) = project_sloc(unit.position.x, unit.position.y)?;
            Ok([x.raw(), y.raw()])
        })
        .collect()
}

fn raw(value: i64) -> i64 {
    // 参数范围在内容层已校验，乘法小于 i64 上界；与原地图同一 /64 投影。
    value * SimFixed::ONE.raw() / (PARAMETER_SCALE * COORDINATE_DIVISOR)
}

fn closest(start: Point, mines: &[Point], radius: i64) -> Option<Point> {
    let radius = i128::from(radius);
    mines
        .iter()
        .filter_map(|&mine| {
            let dx = i128::from(mine[0]) - i128::from(start[0]);
            let dy = i128::from(mine[1]) - i128::from(start[1]);
            if dx.abs() > radius || dy.abs() > radius {
                return None;
            }
            // 比较前先剔除超半径差值，平方和有界；元组序同时固定等距 X/Y。
            let distance = dx * dx + dy * dy;
            (distance <= radius * radius).then_some((distance, mine))
        })
        .min()
        .and_then(|(distance, mine)| (distance != 0).then_some(mine))
}

fn add(origin: Point, offset: Point) -> Result<Point, String> {
    let x = origin[0].checked_add(offset[0]);
    let y = origin[1].checked_add(offset[1]);
    match (x, y) {
        (Some(x), Some(y)) => Ok([x, y]),
        _ => Err("melee opening: reason=coordinate_overflow".into()),
    }
}

fn project(from: Point, toward: Point, distance: i64, clip: Option<i64>) -> Result<Point, String> {
    // 调用方只传最近矿与起点，且最近矿已经过有界非零距离校验。
    let dx = i128::from(toward[0]) - i128::from(from[0]);
    let dy = i128::from(toward[1]) - i128::from(from[1]);
    let norm = isqrt(dx * dx + dy * dy);
    let axis = |delta: i128| {
        let value = (i128::from(distance) * delta / norm) as i64;
        clip.map_or(value, |radius| value.clamp(-radius, radius))
    };
    add(from, [axis(dx), axis(dy)])
}

pub(super) fn geometry(
    params: &OpeningParameters,
    start: Point,
    mines: &[Point],
    race: Race,
) -> Result<SeatGeometry, String> {
    macro_rules! race_parts {
        ($r:ident) => {
            (
                &params.$r.mine_offsets[..],
                &params.$r.south_offsets[..],
                params.$r.worker_distance,
                params.$r.south_distance,
            )
        };
    }
    let ((mine_offsets, south_offsets, worker_distance, south_distance), base, worker) = match race
    {
        Race::Human => (race_parts!(human), "htow", "hpea"),
        Race::Orc => (race_parts!(orc), "ogre", "opeo"),
        Race::Undead => (race_parts!(undead), "unpl", "uaco"),
        Race::NightElf => (race_parts!(night_elf), "etol", "ewsp"),
        // 随机族 MUST 在装配前经冻结 seed 解析，不静默回落人族布阵。
        Race::Random => return Err("melee opening: reason=unresolved_random_race".into()),
    };
    let mine = closest(start, mines, raw(params.search_radius));
    let mut base_point = start;
    let (focus, offsets) = match mine {
        Some(mine) => {
            let clip = if race == Race::NightElf {
                let layout = &params.night_elf_geometry;
                base_point = project(
                    mine,
                    start,
                    raw(layout.base_distance),
                    Some(raw(layout.base_clip)),
                )?;
                Some(raw(layout.worker_clip))
            } else {
                None
            };
            (
                project(mine, start, raw(worker_distance), clip)?,
                mine_offsets,
            )
        }
        None => (add(start, [0, -raw(south_distance)])?, south_offsets),
    };
    let mut positions = vec![OpeningPosition {
        role: OpeningRole::Base,
        key: base,
        point: base_point,
    }];
    if let (Race::Undead, Some(mine)) = (race, mine) {
        let ghoul = &params.undead_ghoul;
        let anchor = project(start, mine, raw(ghoul.distance), None)?;
        positions.push(OpeningPosition {
            role: OpeningRole::Fighter,
            key: "ugho",
            point: add(anchor, ghoul.mine_offset.map(raw))?,
        });
    }
    for &offset in offsets {
        positions.push(OpeningPosition {
            role: OpeningRole::Worker,
            key: worker,
            point: add(focus, offset.map(raw))?,
        });
    }
    if race == Race::Undead && mine.is_none() {
        positions.push(OpeningPosition {
            role: OpeningRole::Fighter,
            key: "ugho",
            point: add(focus, params.undead_ghoul.south_offset.map(raw))?,
        });
    }
    let full_turn = 360 * PARAMETER_SCALE;
    let facing = (params.facing_degrees * ANGLE_SCALE + full_turn / 2) / full_turn % ANGLE_SCALE;
    Ok(SeatGeometry {
        focus,
        facing,
        positions,
    })
}

/// 经典开局批与同一布阵给出的本席镜头和逻辑模型键。
pub struct ClassicOpening {
    /// 交给联机封帧或本地开发窗口的唯一帧 0 批。
    pub batch: super::lan_setup::LanOpening,
    /// 开局命令的 (席位, 序号) → 源 FourCC；静态摆放仍用自身来源。
    pub keys: std::collections::BTreeMap<(u8, u32), &'static str>,
    focuses: [[i64; 2]; 2],
}

impl ClassicOpening {
    /// 只读绝对焦点；客户端统一换算成相对地形中心的平移。
    pub fn focus(&self, seat: u8) -> [f32; 2] {
        self.focuses[usize::from(seat - 1)].map(|raw| raw as f32 / SimFixed::ONE.raw() as f32)
    }
}

/// LAN 菜单、CLI 与真实开发夹具共同使用的帧 0 派生。
pub fn assemble(
    parsed: &ParsedMap,
    injection: &w3_app::Injection,
    params: &OpeningParameters,
    races: [Race; 2],
    handicaps: [u8; 2],
    ai_targets: &[u8],
) -> Result<ClassicOpening, String> {
    use w3_core::{Command, CommandKind, Frame};
    // 装配边界：下游按族查表只接受四族，Random 必须提前解析后传入。
    for (index, race) in races.iter().enumerate() {
        if *race == Race::Random {
            return Err(format!(
                "melee opening: reason=unresolved_random_race seat={}",
                index + 1
            ));
        }
    }
    let defs = &injection.definitions;
    let plan = SeatPlan::from_map(parsed, defs)?;
    let mines = neutral_mines(parsed, &plan)?;
    let caps = super::lan_start::handicap_spawn_hp(&handicaps)?;
    let mut commands = Vec::new();
    let mut keys = std::collections::BTreeMap::new();
    let mut focuses = [[0; 2]; 2];
    for seat in [1, 2] {
        let index = usize::from(seat - 1);
        let (x, y) = plan.focus(seat).expect("reason=validated_seat_has_start");
        let layout = geometry(params, [x.raw(), y.raw()], &mines, races[index])?;
        focuses[index] = layout.focus;
        for (offset, entry) in layout.positions.iter().enumerate() {
            let sequence =
                super::lan_start::MELEE_START_SEQUENCE_BASE + (index * 6 + offset) as u32;
            let unit_def = w3_app::definition_id(entry.key);
            let unit = defs.units().get(&unit_def).ok_or_else(|| {
                format!("melee opening: reason=missing_definition key={}", entry.key)
            })?;
            let role = defs
                .faction_unit_roles()
                .get(&unit_def)
                .ok_or_else(|| format!("melee opening: reason=missing_role key={}", entry.key))?;
            if role.is_building != (entry.role == OpeningRole::Base)
                || role.is_worker != (entry.role == OpeningRole::Worker)
            {
                return Err(format!(
                    "melee opening: reason=invalid_role key={}",
                    entry.key
                ));
            }
            let [x, y] = entry.point.map(SimFixed::from_raw);
            // 帧 0 的 Spawn 验证要求正速度；普通建筑的运行态由冻结类别归零。
            let speed = SimFixed::from_raw(unit.speed_raw.max(1));
            let hp = (i128::from(unit.hp) * i128::from(caps[index]) / 100) as i64;
            if hp <= 0 {
                return Err(format!(
                    "melee opening: reason=invalid_life key={}",
                    entry.key
                ));
            }
            commands.push(Command::new(
                Frame::new(0),
                seat,
                sequence,
                CommandKind::Spawn {
                    x,
                    y,
                    hp,
                    speed,
                    attack_damage: unit.damage,
                    attack_range: SimFixed::from_raw(unit.range_raw),
                    unit_def,
                    facing: layout.facing,
                },
            ));
            keys.insert((seat, sequence), entry.key);
        }
    }
    let batch = super::lan_setup::LanOpening::from_start_commands(
        injection, parsed, defs, ai_targets, 0, commands,
    )?;
    Ok(ClassicOpening {
        batch,
        keys,
        focuses,
    })
}

#[cfg(test)]
#[path = "classic_opening_tests.rs"]
mod tests;
