//! AI 施法决策（C10 从 `sim_match_world.rs` 外置以守单文件代码预算，C11 补友敌池）。
//!
//! 复用既有 `run_ai` 接缝、决策周期与 `AiState.pending_tasks` 稳定键序；
//! 按全量动作 × 槽位表分离友敌池、整数 HP 比例评分选目标；内部 `Cast`
//! 命令不入队、不注入重放，零新增权威运行态字段（ADR 0002）。

use super::*;

impl RtsMatch {
    /// AI 施法决策，复用既有 `run_ai` 接缝与 `AiState.pending_tasks`。
    ///
    /// 按 `ability_levels` 稳定键序枚举 AI 席位已学技能；C11 按全量动作 ×
    /// 槽位表是否含 `Heal` / `BuffStat` 分离友敌池（友方按整数 HP 缺口比例
    /// 评分、稳定 `EntityId` 序破平局，敌对按稳定 `EntityId` 序）。法力 /
    /// 冷却 / 实体合法性走与 `execute_cast` 相同的门控，经
    /// `validate_gameplay_command` + `apply_gameplay` 发内部 `Cast`。内部命令
    /// 不入队、不注入重放；决策计数只写既有 `pending_tasks` 独立键基址，
    /// 零新增权威运行态字段（ADR 0002）。
    pub(super) fn run_ai_casting(&mut self, frame: Frame, target: u8) {
        const AI_CAST_TASK_KEY_BASE: u32 = 0x4000_0000;
        const AI_CAST_DECISION_LIMIT: usize = 8;
        let learned: Vec<(EntityId, DefId)> = self
            .gameplay
            .abilities
            .ability_levels
            .iter()
            .filter(|((caster, _), _)| {
                self.units
                    .get(caster)
                    .is_some_and(|unit| unit.alive && unit.owner == target)
            })
            .map(|((caster, ability), _)| (*caster, *ability))
            .collect();
        let mut applied = 0usize;
        for (index, (caster, ability)) in learned.iter().copied().enumerate() {
            if applied >= AI_CAST_DECISION_LIMIT {
                break;
            }
            let mana_cost = self.defs.abilities().get(&ability).map(|def| def.mana_cost);
            let Some(mana_cost) = mana_cost else {
                continue;
            };
            let Some(unit) = self.units.get(&caster) else {
                continue;
            };
            if unit.gameplay.cooldowns.contains_key(&ability) || unit.gameplay.mana < mana_cost {
                continue;
            }
            let friendly = self
                .defs
                .abilities()
                .get(&ability)
                .and_then(|def| {
                    crate::ability_code_semantics::action_slots_by_code(def.semantic_code)
                })
                .is_some_and(|entry| {
                    entry.actions.iter().any(|action| {
                        matches!(action.kind, EffectKind::Heal | EffectKind::BuffStat)
                    })
                });
            let target_id = if friendly {
                // 友方池：同席存活单位按整数 HP 缺口比例打分（最缺血优先），
                // 稳定 `EntityId` 序破平局；全为整数 / Q47.16 定点，无浮点。
                let mut pool: Vec<(EntityId, i64)> = self
                    .units
                    .iter()
                    .filter(|(_, unit)| unit.alive && unit.owner == target && unit.max_hp > 0)
                    .map(|(&id, unit)| {
                        let missing = unit.max_hp.saturating_sub(unit.hp).max(0);
                        (id, missing.saturating_mul(SCALE) / unit.max_hp)
                    })
                    .collect();
                pool.sort_by(|left, right| right.1.cmp(&left.1).then_with(|| left.0.cmp(&right.0)));
                pool.first().map(|(id, _)| *id).unwrap_or(caster)
            } else {
                self.units
                    .iter()
                    .find(|(_, unit)| unit.alive && unit.owner != target)
                    .map(|(&id, _)| id)
                    .unwrap_or(caster)
            };
            let command = GameplayCommand::new(
                frame,
                target,
                0,
                GameplayCommandKind::Cast {
                    caster,
                    ability,
                    target: target_id,
                },
            );
            if self.validate_gameplay_command(&command).is_err() {
                continue;
            }
            self.apply_gameplay(command, frame);
            let key = AI_CAST_TASK_KEY_BASE.saturating_add(index as u32);
            let count = self.gameplay.ai.pending_tasks.entry(key).or_insert(0);
            *count = count.saturating_add(1);
            applied = applied.saturating_add(1);
        }
    }
}
