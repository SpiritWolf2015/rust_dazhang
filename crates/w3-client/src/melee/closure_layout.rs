//! 可玩入口闭环接线的装配层布局派生（`p22-melee-playable-closure` / design D2）。
//!
//! 从本机导出的 `ParsedMap` 真实摆放、提交 `Spawn` 后 `RtsMatch::read_view()`
//! 读回的实体视图与当前对局 `FrozenDefinitions`，派生 `MeleeDriver` /
//! `AiScript` / `ClientApp::with_entity_defs` 所需的实体身份与表现层关联。
//!
//! 全部为装配层**只读**数据：MUST NOT 进权威状态 / 状态哈希 / 快照
//! （ADR 0002 §5 / R10.5）。`EntityId` 关联一律按冻结坐标 + `owner` 精确
//! 读回，MUST NOT 复现内核命令排序规则预测 ID、MUST NOT 硬编码合成开局 ID
//! （C7 / design D2 备选 2）。缺必需摆放 MUST 显式报错、不静默回退合成默认
//! （ADR 0004 / `openspec/config.yaml:45`）。
//!
//! 摆放坐标按 `COORDINATE_DIVISOR` 整数投影到玩法世界尺度，与
//! `w3_app::inject_map` 的冻结边界同源；否则派生实体的权威坐标会比
//! 帧 0 命令 / 相机 / 地形大 64 倍，读回关联必然失配。

use std::collections::BTreeMap;

use w3_content::{ParsedMap, UnitPlacement};
use w3_core::{DefId, EntityId, EntityView, FrozenDefinitions};

use super::lan_start::COORDINATE_DIVISOR;
use super::setup::{AI_PLAYER, AiLayout, LOCAL_PLAYER};

/// 各族主城 / 升级形态的 FourCC（melee 开局摆放的城镇大厅类）。
///
/// 分类**方法**参考 `real_map.rs::unit_marker`（`real_map.rs:191-208`），该处
/// 只区分金矿 / 出生点 / 中立建筑 / 通用建筑，主城 / 农民细分由本模块新增
/// （`critic` 规格门 R3）。
const TOWN_HALL_IDS: &[&str] = &[
    "htow", "hkee", "hcas", "ogre", "ostr", "ofrt", "unpl", "unp1", "unp2", "etol", "eate", "etoe",
];

/// 各族农民的 FourCC。
const WORKER_IDS: &[&str] = &["hpea", "opeo", "uaco", "ewsp"];

/// 金矿 FourCC（与 `real_map.rs::unit_marker` 一致）。
const GOLD_MINE_ID: &str = "ngol";

/// 摆放的粗粒度分类（装配层派生用，纯装配层 / 表现层数据）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PlacementKind {
    TownHall,
    Worker,
    GoldMine,
    Other,
}

fn classify(type_id: &str) -> PlacementKind {
    if type_id == GOLD_MINE_ID {
        return PlacementKind::GoldMine;
    }
    if TOWN_HALL_IDS.contains(&type_id) {
        return PlacementKind::TownHall;
    }
    if WORKER_IDS.contains(&type_id) {
        return PlacementKind::Worker;
    }
    PlacementKind::Other
}

/// 与 `w3_app::inject::owner_to_player`（`inject.rs:1225`）同口径的席位投影。
fn owner_to_player(owner: i64) -> u8 {
    owner.clamp(0, u8::MAX as i64) as u8
}

/// 摆放记录（冻结坐标 + 席位 + 分类），按稳定序参与读回关联。
#[derive(Clone, Copy)]
struct PlacementRef<'a> {
    placement: &'a UnitPlacement,
    index: usize,
    x: i64,
    y: i64,
    player: u8,
    kind: PlacementKind,
}

/// 一条「摆放 ↔ 读回实体」的精确关联。
struct Association<'a> {
    placement: &'a UnitPlacement,
    id: EntityId,
    x: i64,
    y: i64,
    player: u8,
    kind: PlacementKind,
}

/// 把每个摆放与 `read_view()` 读回的实体按冻结坐标 + `owner` 精确关联。
///
/// 同坐标 / 同席位的多摆放按 `(creation_number, 原始索引)` 稳定序，与读回
/// 实体按 `EntityId` 稳定序一一配对；数量不等 MUST 显式报错。不复现内核
/// 命令排序规则预测 ID（design D2 备选 2），只依赖提交后读回的真实视图。
fn associate<'a>(map: &'a ParsedMap, view: &[EntityView]) -> Result<Vec<Association<'a>>, String> {
    let mut refs = Vec::with_capacity(map.units.len());
    for (index, placement) in map.units.iter().enumerate() {
        // 与注入冻结边界同源的整数投影：摆放导出坐标 → 玩法世界尺度。
        let x = w3_app::freeze_f64(placement.position.x)
            .map_err(|error| {
                format!("closure layout: reason=invalid_x index={index} error={error}")
            })?
            .raw()
            / COORDINATE_DIVISOR;
        let y = w3_app::freeze_f64(placement.position.y)
            .map_err(|error| {
                format!("closure layout: reason=invalid_y index={index} error={error}")
            })?
            .raw()
            / COORDINATE_DIVISOR;
        refs.push(PlacementRef {
            placement,
            index,
            x,
            y,
            player: owner_to_player(placement.owner),
            kind: classify(&placement.type_id),
        });
    }
    refs.sort_by_key(|item| {
        (
            item.x,
            item.y,
            item.player,
            item.placement.creation_number,
            item.index,
        )
    });

    let mut associations = Vec::with_capacity(refs.len());
    let mut start = 0usize;
    while start < refs.len() {
        let key = (refs[start].x, refs[start].y, refs[start].player);
        let mut end = start + 1;
        while end < refs.len() && (refs[end].x, refs[end].y, refs[end].player) == key {
            end += 1;
        }
        let mut ids = view
            .iter()
            .filter(|entity| entity.x == key.0 && entity.y == key.1 && entity.owner == key.2)
            .map(|entity| {
                EntityId::new(entity.id).ok_or_else(|| {
                    format!("closure layout: reason=zero_entity_id index={}", entity.id)
                })
            })
            .collect::<Result<Vec<EntityId>, String>>()?;
        ids.sort_unstable();
        ids.dedup();
        if ids.len() != end - start {
            return Err(format!(
                "closure layout: reason=ambiguous_entity_match placements={} entities={} x={} y={} player={}",
                end - start,
                ids.len(),
                key.0,
                key.1,
                key.2
            ));
        }
        for (offset, id) in ids.into_iter().enumerate() {
            let item = refs[start + offset];
            associations.push(Association {
                placement: item.placement,
                id,
                x: item.x,
                y: item.y,
                player: item.player,
                kind: item.kind,
            });
        }
        start = end;
    }
    Ok(associations)
}

/// 装配层布局：真实摆放读回的实体身份 + 表现层定义关联。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClosureLayout {
    /// AI 席位主城（训练 / 施法施法者）。
    pub ai_hall: EntityId,
    /// AI 席位农民（采集命令主体）。
    pub ai_peasants: Vec<EntityId>,
    /// AI 席位采集目标金矿。
    pub ai_mine: EntityId,
    /// 本地席位主城（骚扰 / 技能目标）。
    pub local_hall: EntityId,
    /// 胜负检测的敌方主城（当前 1v1 即 AI 席位主城）。
    pub enemy_hall: EntityId,
    /// 表现层 `EntityId → DefId` 关联（`BTreeMap<u64, DefId>`，与
    /// `ClientApp::with_entity_defs`（`app.rs:325`）签名一致）。
    pub entity_defs: BTreeMap<u64, DefId>,
}

impl ClosureLayout {
    /// 从真实摆放 + 提交 `Spawn` 后读回的实体视图派生布局。
    ///
    /// `view` 是 `RtsMatch::read_view().entities`；`defs` 是当前对局
    /// `FrozenDefinitions`，用于把 `entity_defs` 限制在当前对局 FNV 键集合
    /// 内（`definition_id(type_id)` 只作表现层分类派生、不冒充权威关联，
    /// design D2 诚实边界）。任一必需摆放缺失 / 读回不唯一 MUST 显式报错。
    pub fn derive(
        map: &ParsedMap,
        view: &[EntityView],
        defs: &FrozenDefinitions,
    ) -> Result<Self, String> {
        let associations = associate(map, view)?;
        let mut local_halls = Vec::new();
        let mut ai_halls = Vec::new();
        let mut ai_peasants = Vec::new();
        let mut mines: Vec<(EntityId, (i64, i64))> = Vec::new();
        let mut entity_defs = BTreeMap::new();
        for association in associations {
            let def_id = w3_app::definition_id(&association.placement.type_id);
            // 只登记命中当前对局单位定义的 FNV 键：缺关联时 HUD / 命令卡
            // 沿用 `CommandCatalog::kind_of` 既有显式回退、不造假关联、不 panic。
            if defs.units().contains_key(&def_id) {
                entity_defs.insert(association.id.value(), def_id);
            }
            let slot = (association.id, (association.x, association.y));
            match association.kind {
                PlacementKind::TownHall if association.player == LOCAL_PLAYER => {
                    local_halls.push(slot);
                }
                PlacementKind::TownHall if association.player == AI_PLAYER => ai_halls.push(slot),
                PlacementKind::Worker if association.player == AI_PLAYER => {
                    ai_peasants.push(association.id);
                }
                PlacementKind::GoldMine => mines.push(slot),
                _ => {}
            }
        }
        if local_halls.len() != 1 || ai_halls.len() != 1 {
            return Err(format!(
                "closure layout: reason=town_halls_not_distinguishable local={} ai={}",
                local_halls.len(),
                ai_halls.len()
            ));
        }
        if ai_peasants.is_empty() {
            return Err("closure layout: reason=missing_ai_workers".into());
        }
        if mines.is_empty() {
            return Err("closure layout: reason=missing_gold_mine".into());
        }
        let (local_hall, _) = local_halls[0];
        let (ai_hall, ai_pos) = ai_halls[0];
        if local_hall == ai_hall {
            return Err("closure layout: reason=town_halls_not_distinguishable local=ai".into());
        }
        // 金矿按到 AI 主城冻结坐标的曼哈顿距离取最近，平局按稳定 ID 序。
        mines.sort_by_key(|&(id, (x, y))| {
            let distance = x
                .saturating_sub(ai_pos.0)
                .saturating_abs()
                .saturating_add(y.saturating_sub(ai_pos.1).saturating_abs());
            (distance, id)
        });
        Ok(Self {
            ai_hall,
            ai_peasants,
            ai_mine: mines[0].0,
            local_hall,
            enemy_hall: ai_hall,
            entity_defs,
        })
    }

    /// 投影成 `AiScript::from_definitions` 所需的 `AiLayout`。
    pub fn into_ai_layout(self) -> AiLayout {
        AiLayout {
            ai_hall: self.ai_hall,
            ai_peasants: self.ai_peasants,
            ai_mine: self.ai_mine,
            local_hall: self.local_hall,
        }
    }
}

#[cfg(test)]
#[path = "closure_layout_tests.rs"]
mod tests;
