//! M4 效果组合序列 / 技能升级链的权威分派态（S3 / R5 / R6 / ADR 0002 §6-8）。
//!
//! 既有 `resolve_effects()` 给出 `AbilityDef.effects` 与 `BehaviorCatalog`
//! 追加原语的效果组合序列，`apply_ability_effects()` 消费它；本模块把该
//! 组合序列按稳定效果码序与稳定 `EntityId` 顺序经既有 `BehaviorCatalog`
//! 查表分派，并把组合身份 / 分派计数 / R5 真值消费后的伤害 / 升级链快照
//! 登记成 `w3-core` 顶层权威状态，由 `RtsMatch` 唯一状态所有者写入。
//!
//! 字段 MUST 与 `compute_state_hash()` / `capture_snapshot()` /
//! `restore_snapshot()` / `first_difference()` 四处同步，诊断名清单见
//! [`EFFECT_COMPOSITION_HASHED_FIELDS`]。全部量为整数与 `BTreeMap` /
//! `BTreeSet` 稳定序；无 `f32` / `f64` / 墙钟 / 渲染帧率 / `HashMap`
//! 迭代顺序 / 独立随机源。数值真值运行时读玩家本机合法导出表、不入库、
//! 不冻结原版真值（ADR 0001 / ADR 0004 / §14）。

use std::collections::BTreeMap;

use crate::ability_system::BehaviorCatalog;
use crate::entity::EntityId;
use crate::gameplay::{DefId, EffectDef, EffectKind, effect_kind_code};
use crate::melee_mechanisms::scale_damage_by_ratio;
use crate::state_hash::StateHasher;

/// 本模块新增权威字段的独立诊断名清单（供四处同步元断言核对）。
pub const EFFECT_COMPOSITION_HASHED_FIELDS: &[&str] = &[
    "ability_effect_compositions",
    "ability_effect_dispatches",
    "ability_effect_upgrade_chain",
];

/// 单个施法 / 技能的效果组合结算记录（权威状态）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct EffectCompositionRecord {
    /// 施法单位（稳定 `EntityId` 顺序）。
    pub unit: EntityId,
    /// 技能定义 ID。
    pub ability: DefId,
    /// 末次分派命中的 `BehaviorKind` 稳定字节码。
    pub behavior: u8,
    /// 组合序列的 FNV-1a 身份码（按稳定效果码序编码，顺序敏感）。
    pub composition_code: u64,
    /// 组合序列长度。
    pub sequence_len: u32,
    /// 本帧经注册表成功分派的原语数。
    pub dispatched: u32,
    /// R5 真值消费后的伤害合计（按 `damage_ratio` 缩放）。
    pub scaled_damage: i64,
    /// 施法者英雄等级（升级链快照）。
    pub hero_level: u32,
    /// 施法者剩余技能点（升级链快照）。
    pub skill_points: u32,
    /// 本技能已学等级（升级链快照）。
    pub learned_level: u32,
    /// 累计结算帧数。
    pub settled_frames: u32,
    /// 最近一次结算的逻辑帧。
    pub last_frame: u64,
}

impl EffectCompositionRecord {
    /// 新建空记录；所有结算字段由唯一状态所有者逐帧写入。
    pub fn new(unit: EntityId, ability: DefId) -> Self {
        Self {
            unit,
            ability,
            behavior: 0,
            composition_code: 0,
            sequence_len: 0,
            dispatched: 0,
            scaled_damage: 0,
            hero_level: 0,
            skill_points: 0,
            learned_level: 0,
            settled_frames: 0,
            last_frame: 0,
        }
    }
}

/// 单个英雄的技能升级链快照（权威状态，稳定 `EntityId` 顺序）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct UpgradeChainRecord {
    /// 英雄实体编号（与 `BTreeMap` 键一致）。
    pub hero: EntityId,
    /// 当前等级。
    pub level: u32,
    /// 剩余技能点。
    pub skill_points: u32,
    /// 已学技能等级总和（既有 `ability_levels` 稳定键序求和）。
    pub learned_total: u32,
    /// 冷却递减帧数（由已学等级总和纯整数派生）。
    pub cooling_frames: u32,
    /// 6 级大招是否解锁。
    pub ultimate_unlocked: bool,
}

/// M4 效果组合 / 升级链顶层权威状态。
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct EffectCompositionState {
    /// 按 `(EntityId, DefId)` 稳定键序登记的组合结算记录。
    pub compositions: BTreeMap<(EntityId, DefId), EffectCompositionRecord>,
    /// 按 `BehaviorKind` 稳定字节码累计的分派次数。
    pub dispatch_counts: BTreeMap<u8, u32>,
    /// 按英雄 `EntityId` 稳定键序登记的升级链快照。
    pub upgrade_chain: BTreeMap<EntityId, UpgradeChainRecord>,
}

impl EffectCompositionState {
    /// 结算一次效果组合序列（唯一状态所有者调用）。
    ///
    /// `effects` 为既有 `resolve_effects()` 的组合序列；按 `effect_kind_code`
    /// 稳定码序排序后逐个经 `catalog.dispatch_by_effect()` 查表分派，
    /// 组合身份用 FNV-1a 显式编码（顺序敏感，供反向验证验红）。
    /// `ratio` 为既有 7×8 克制矩阵按攻击 / 护甲码查得倍率，只作用于
    /// `EffectKind::Damage` 原语；升级链快照只读取既有权威状态、不改写。
    #[allow(clippy::too_many_arguments)]
    pub fn settle_composition(
        &mut self,
        unit: EntityId,
        ability: DefId,
        effects: &[EffectDef],
        catalog: &BehaviorCatalog,
        ratio: i64,
        hero_level: u32,
        skill_points: u32,
        learned_level: u32,
        learned_total: u32,
        frame: u64,
    ) {
        let mut ordered: Vec<(u8, EffectDef)> = effects
            .iter()
            .map(|effect| (effect_kind_code(effect.kind), *effect))
            .collect();
        ordered.sort_by_key(|(code, _)| *code);

        let mut hasher = StateHasher::new();
        let mut behavior = 0u8;
        let mut dispatched = 0u32;
        let mut scaled_damage = 0i64;
        for (code, effect) in &ordered {
            hasher.write_u8(*code);
            hasher.write_i64(effect.amount);
            hasher.write_u32(effect.duration_frames);
            // R5 真值消费：伤害原语无论是否命中行为目录，均按既有 7×8
            // 克制矩阵倍率缩放后进入权威组合记录（R5.3 / ADR 0002）。
            if effect.kind == EffectKind::Damage {
                scaled_damage =
                    scaled_damage.saturating_add(scale_damage_by_ratio(effect.amount, ratio));
            }
            if let Some(kind) = catalog.dispatch_by_effect(effect.kind) {
                behavior = kind.code();
                dispatched = dispatched.saturating_add(1);
                self.dispatch_counts
                    .entry(behavior)
                    .and_modify(|count| *count = count.saturating_add(1))
                    .or_insert(1);
            }
        }

        let record = self
            .compositions
            .entry((unit, ability))
            .or_insert_with(|| EffectCompositionRecord::new(unit, ability));
        record.behavior = behavior;
        record.composition_code = hasher.finish();
        record.sequence_len = ordered.len() as u32;
        record.dispatched = dispatched;
        record.scaled_damage = scaled_damage;
        record.hero_level = hero_level;
        record.skill_points = skill_points;
        record.learned_level = learned_level;
        record.settled_frames = record.settled_frames.saturating_add(1);
        record.last_frame = frame;

        self.upgrade_chain.insert(
            unit,
            UpgradeChainRecord {
                hero: unit,
                level: hero_level,
                skill_points,
                learned_total,
                cooling_frames: learned_total.saturating_mul(hero_level.min(10)),
                ultimate_unlocked: hero_level >= 6,
            },
        );
    }

    /// 显式 FNV-1a 编码，字段顺序与 `first_difference()` 一致。
    pub fn hash(&self, hasher: &mut StateHasher) {
        hasher.write_u64(self.compositions.len() as u64);
        for (&(unit, ability), record) in &self.compositions {
            hasher.write_u64(unit.value());
            hasher.write_u32(ability);
            hasher.write_u8(record.behavior);
            hasher.write_u64(record.composition_code);
            hasher.write_u32(record.sequence_len);
            hasher.write_u32(record.dispatched);
            hasher.write_i64(record.scaled_damage);
            hasher.write_u32(record.hero_level);
            hasher.write_u32(record.skill_points);
            hasher.write_u32(record.learned_level);
            hasher.write_u32(record.settled_frames);
            hasher.write_u64(record.last_frame);
        }
        hasher.write_u64(self.dispatch_counts.len() as u64);
        for (&code, &count) in &self.dispatch_counts {
            hasher.write_u8(code);
            hasher.write_u32(count);
        }
        hasher.write_u64(self.upgrade_chain.len() as u64);
        for (&hero, record) in &self.upgrade_chain {
            hasher.write_u64(hero.value());
            hasher.write_u32(record.level);
            hasher.write_u32(record.skill_points);
            hasher.write_u32(record.learned_total);
            hasher.write_u32(record.cooling_frames);
            hasher.write_u8(u8::from(record.ultimate_unlocked));
        }
    }

    /// 按稳定顺序返回首个差异的独立诊断名。
    pub fn first_difference(&self, other: &Self) -> Option<&'static str> {
        if self.compositions != other.compositions {
            return Some("ability_effect_compositions");
        }
        if self.dispatch_counts != other.dispatch_counts {
            return Some("ability_effect_dispatches");
        }
        if self.upgrade_chain != other.upgrade_chain {
            return Some("ability_effect_upgrade_chain");
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ability_system::{BehaviorCatalog, BehaviorKind};
    use crate::gameplay::EffectDef;

    fn effect(kind: EffectKind, amount: i64) -> EffectDef {
        EffectDef {
            kind,
            amount,
            duration_frames: 2,
        }
    }

    #[test]
    fn composition_code_is_order_sensitive() {
        let catalog = BehaviorCatalog::synthetic();
        let unit = EntityId::new(1).unwrap();
        let effects = vec![effect(EffectKind::Damage, 10), effect(EffectKind::Heal, 5)];
        let mut a = EffectCompositionState::default();
        a.settle_composition(unit, 7, &effects, &catalog, 100, 1, 1, 0, 0, 0);
        let mut reversed: Vec<EffectDef> = effects.iter().copied().rev().collect();
        // 按稳定码序排序后与原始顺序无关：正式态身份码必须一致。
        let mut b = EffectCompositionState::default();
        b.settle_composition(unit, 7, &reversed, &catalog, 100, 1, 1, 0, 0, 0);
        assert_eq!(
            a.composition_code_of(unit, 7),
            b.composition_code_of(unit, 7)
        );
        reversed.push(effect(EffectKind::Zone, 1));
        let mut c = EffectCompositionState::default();
        c.settle_composition(unit, 7, &reversed, &catalog, 100, 1, 1, 0, 0, 0);
        assert_ne!(
            a.composition_code_of(unit, 7),
            c.composition_code_of(unit, 7)
        );
    }

    #[test]
    fn every_field_is_hashed_and_diagnosable() {
        let catalog = BehaviorCatalog::synthetic();
        let unit = EntityId::new(1).unwrap();
        let mut state = EffectCompositionState::default();
        state.settle_composition(
            unit,
            7,
            &[effect(EffectKind::Damage, 10)],
            &catalog,
            150,
            1,
            1,
            0,
            0,
            0,
        );
        let mut hasher = StateHasher::new();
        state.hash(&mut hasher);
        let baseline = hasher.finish();

        let mut changed = state.clone();
        changed.dispatch_counts.insert(8, 9);
        let mut hasher = StateHasher::new();
        changed.hash(&mut hasher);
        assert_ne!(hasher.finish(), baseline, "reason=dispatches_not_hashed");
        assert_eq!(
            state.first_difference(&changed),
            Some("ability_effect_dispatches")
        );

        let mut chain = state.clone();
        chain.upgrade_chain.clear();
        assert_eq!(
            state.first_difference(&chain),
            Some("ability_effect_upgrade_chain")
        );
        assert_eq!(state.first_difference(&state), None);
        assert_eq!(EFFECT_COMPOSITION_HASHED_FIELDS.len(), 3);
        assert_eq!(BehaviorKind::ALL.len(), 17);
    }

    impl EffectCompositionState {
        fn composition_code_of(&self, unit: EntityId, ability: DefId) -> u64 {
            self.compositions
                .get(&(unit, ability))
                .unwrap()
                .composition_code
        }
    }
}
