//! 只读战斗表现反馈投影（技能光环 / 弹道 / 命中反馈）。
//!
//! 只消费只读 [`Snapshot`] 与事实 [`Event`] 拷贝：
//! - 光环来自 `Snapshot.gameplay.auras`；
//! - 弹道 / 施法线来自 `PositionRecord.gameplay.cast` 与 `EventKind::AttackHit`
//!   的事实事件；
//! - 命中反馈来自 `EventKind::AttackHit` / `ItemUsed` / `TownPortalCompleted`
//!   等事实事件。
//!
//! 全部为表现层只读派生，MUST NOT 进入权威状态、FNV-1a 状态哈希或快照
//! （ADR 0002 §5 / R6.1 / R6.4 / `melee-presentation-parity` spec）。

use std::collections::BTreeMap;

use w3_core::{DefId, Event, EventKind, Snapshot};

/// 技能光环只读投影（世界坐标单位为表现层 `f32`，不进哈希）。
#[derive(Clone, Debug, PartialEq)]
pub struct AuraRingView {
    pub source: u64,
    pub ability: DefId,
    pub remaining_frames: u32,
    /// 世界半径（由 Q47.16 `radius_raw / 65536` 派生，仅表现层使用）。
    pub radius_world: f32,
}

/// 弹道 / 施法连线只读投影。
#[derive(Clone, Debug, PartialEq)]
pub struct ProjectileView {
    pub source: u64,
    pub target: u64,
    pub ability: DefId,
    pub remaining_frames: u32,
}

/// 命中 / 事件反馈只读投影（锚定世界坐标的实体编号）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HitFeedbackView {
    pub entity: u64,
    pub kind: EventKind,
    pub frame: u64,
    pub sequence: u64,
}

/// 一帧战斗反馈投影（纯表现层）。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CombatFeedbackView {
    pub auras: Vec<AuraRingView>,
    pub projectiles: Vec<ProjectileView>,
    pub hits: Vec<HitFeedbackView>,
    /// 本批次事实事件总数（只读计数，不进哈希）。
    pub event_count: usize,
}

impl CombatFeedbackView {
    /// 从只读快照与事实事件拷贝派生战斗反馈；不读取任何可变句柄。
    pub fn derive(snapshot: &Snapshot, events: &[Event]) -> Self {
        let positions: BTreeMap<u64, &w3_core::PositionRecord> = snapshot
            .positions
            .iter()
            .map(|record| (record.entity, record))
            .collect();
        let auras = snapshot
            .gameplay
            .auras
            .values()
            .map(|aura| AuraRingView {
                source: aura.source.value(),
                ability: aura.ability,
                remaining_frames: aura.remaining,
                radius_world: (aura.radius_raw as f32) / 65536.0,
            })
            .collect();
        let projectiles = positions
            .values()
            .filter_map(|record| {
                let cast = record.gameplay.cast.as_ref()?;
                Some(ProjectileView {
                    source: record.entity,
                    target: cast.target.value(),
                    ability: cast.ability,
                    remaining_frames: cast.remaining_frames,
                })
            })
            .collect();
        let hits = events
            .iter()
            .filter(|event| is_feedback_event(event.kind))
            .map(|event| HitFeedbackView {
                entity: event.entity,
                kind: event.kind,
                frame: event.frame,
                sequence: event.sequence,
            })
            .collect();
        Self {
            auras,
            projectiles,
            hits,
            event_count: events.len(),
        }
    }

    /// 是否为空投影（无光环 / 弹道 / 命中事实）。
    pub fn is_empty(&self) -> bool {
        self.auras.is_empty() && self.projectiles.is_empty() && self.hits.is_empty()
    }
}

/// 事实事件是否产生可见的战斗反馈（只读判定，不修改事件流）。
pub fn is_feedback_event(kind: EventKind) -> bool {
    matches!(
        kind,
        EventKind::AttackHit
            | EventKind::ItemUsed
            | EventKind::TownPortalCompleted
            | EventKind::TownPortalStarted
            | EventKind::DayNightPhaseChanged
            | EventKind::StealthRevealed
            | EventKind::BlightExpanded
    )
}

#[cfg(test)]
#[path = "combat_feedback_tests.rs"]
mod tests;
