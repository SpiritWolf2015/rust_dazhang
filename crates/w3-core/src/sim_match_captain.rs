//! v33 captain 权威态的唯一结算点（`sim_match` 子模块，外置以守单文件代码预算）。
//!
//! 只读对照 K1 `openwar3/src/ai/index.ts:272-404`（`attackPass` / `pickTarget`
//! 与 `captainHeld`）、K2 `rts_kernel_cs` `docs/MOVEMENT.md` / `docs/NAVIGATION.md`
//! / `docs/FRAMEWORK.md`（编队落点 / 网格 A* / 帧阶段与只读视图契约，
//! 其 `double` 路线与「不承诺跨平台确定性」不采用）、K3
//! `openwar3/docs/melee-ai.md:246-263,509-522` + `WC3-MELEE-RULES.md:59,231`
//! （敌方扩张 / 塔的只读知识门）、K4 `vera20k` `src/net/`（全状态哈希 /
//! 帧编排对照，ADR 0002 / 0005 为准）。业务规则 `R12.7` / `R12.2` / `R1.4`
//! / `R10.5` / `S1`。
//!
//! 本模块是 `WorldGameplayState.captains` 的唯一写入点：决策由
//! `ai_decision_pass.rs` 的六段稳定 pass 产出纯函数计划，经既有
//! `validate_gameplay_command` + `apply_gameplay` 同一门应用其余玩法命令；
//! captain 订单走既有 `assign_move` / `chase_target` / `order_attack`
//! 内部接缝（与 `run_creep_ai` 同构），不入队 / 不注入重放 / 不进联机
//! `CommandBatch`。`bypassFog` 只作基于 `R10.5` 权威迷雾分槽的**只读
//! 知识门**，MUST NOT 反写迷雾权威态或另立第二套网格。
//! [取舍] 作业推进挂在 `step()` 既有阶段 5 的攻击汇入点（5d，与 5a–5c
//! 同族），产出的攻击对汇入本帧同一 `attacks` 序列、由阶段 6 的
//! `resolve_attacks` 每帧唯一结算一次：挂在阶段 8 末尾会二次调用
//! `resolve_attacks`，使 `R6.4` 的 `gate_attacks_by_cooldown` 同帧双减
//! 冷却、并把野怪死亡通知推迟到下一帧的 6b。不新增独立随机流 / 命令
//! 排序键 / 权威字段；金矿 / 树木 / 建筑 / 资源点 MUST NOT 响应
//! `Move`（R1.4，由 `movable_selection` / `movable_landings` 同源判据保证）。

use super::*;
use crate::ai_build_array_rules::attack_period_frames;
use crate::ai_captain_state::CaptainGroup;
use crate::ai_captain_state_rules::{
    CaptainPhase, LadderBuckets, LadderCandidate, LadderKnowledge, bypass_fog_admits,
    expansion_is_known, next_phase, phase_frames, stable_candidates,
};
use crate::ai_insane_rules::{InsanePrivilege, KNOWLEDGE_QUESTIONS, KnowledgeQuestion, knows_gate};
use crate::faction_mechanics::DayNightPhase;
use crate::fog_of_war::FogSlot;

/// 塔保护判定的整数半径（Q47.16 raw）`[待核]`；合成原创整数，非导出事实。
const CAPTAIN_TOWER_RADIUS_RAW: i64 = 6 * SCALE;
/// 己方扩张附近野怪的判定半径（Q47.16 raw）`[待核]`。
const CAPTAIN_EXPANSION_CAMP_RADIUS_RAW: i64 = 20 * SCALE;
/// 英雄需要经验 / 等级窗口的合成原创整数形状 `[待核]`。
const CAPTAIN_HERO_EXP_LEVEL: u32 = 4;
const CAPTAIN_HERO_WINDOW_LEVEL: u32 = 6;
/// 营地主要 / 次要分级的合成原创整数形状 `[待核]`。
const CAPTAIN_MAJOR_CAMP_TIER: u8 = 2;

/// 每个候选桶按稳定 `PlayerId` / `EntityId` / `DefId` 序重排（无迭代序隐患）。
fn sort_buckets(buckets: &mut LadderBuckets) {
    buckets.needs_exp = stable_candidates(std::mem::take(&mut buckets.needs_exp));
    buckets.deny_expansion = stable_candidates(std::mem::take(&mut buckets.deny_expansion));
    buckets.base_assault = stable_candidates(std::mem::take(&mut buckets.base_assault));
    buckets.creep_window = stable_candidates(std::mem::take(&mut buckets.creep_window));
    buckets.major_camp = stable_candidates(std::mem::take(&mut buckets.major_camp));
    buckets.small_camp = stable_candidates(std::mem::take(&mut buckets.small_camp));
    buckets.base_fallback = stable_candidates(std::mem::take(&mut buckets.base_fallback));
}

/// 决策编排消费的 captain owned 只读投影（不反写权威状态）。
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub(super) struct CaptainDecisionView {
    /// 当前 captain 相位（权威态只读拷贝）。
    pub phase: CaptainPhase,
    /// 六级 ladder + 兜底项候选桶（稳定序）。
    pub buckets: LadderBuckets,
    /// 只读知识门输入。
    pub knowledge: LadderKnowledge,
    /// 当前是否已有可出动成员。
    pub has_members: bool,
}

impl RtsMatch {
    /// 只读派生 captain 决策投影：权威单位 / 营地 / 迷雾分槽 / 冻结定义层
    /// 判据全按稳定键序枚举，不推进 RNG、不写任何权威字段。
    pub(super) fn captain_decision_view(&self, target: u8) -> CaptainDecisionView {
        let difficulty = self.defs.ai_difficulty();
        // `bypassFog` 只作只读知识门：两问 MUST 全部经 `privileges` +
        // `knows_gate` 精确查表命中 `Insane`，任一问越界即不授予；结论只
        // 消费 `R10.5` 按玩家视角分槽的权威迷雾状态，MUST NOT 反写网格。
        let gate_questions: &[KnowledgeQuestion] =
            knows_gate(InsanePrivilege::BypassFog).unwrap_or(&[]);
        let mut knowledge = LadderKnowledge {
            bypass_fog: difficulty.is_some_and(|tier| {
                KNOWLEDGE_QUESTIONS
                    .iter()
                    .all(|&question| gate_questions.contains(&question))
                    && KNOWLEDGE_QUESTIONS
                        .iter()
                        .all(|&question| bypass_fog_admits(tier, question))
            }),
            daylight: self.faction_mechanics.day_night.phase == DayNightPhase::Day,
            ..LadderKnowledge::default()
        };
        let fog = self.fog_of_war.slot(target);
        let mut buckets = LadderBuckets::default();
        let mut enemy_towers: Vec<(u8, i64, i64)> = Vec::new();
        let mut enemy_town_halls: Vec<LadderCandidate> = Vec::new();
        let mut rally = (0i64, 0i64);
        let mut rally_found = false;

        // `self.units` 是 `BTreeMap<EntityId, _>`，天然稳定 `EntityId` 顺序。
        for (&id, unit) in &self.units {
            if !unit.alive {
                continue;
            }
            let (x, y) = (unit.x.raw(), unit.y.raw());
            let visible = fog.is_some_and(|slot| slot.is_visible(x, y));
            let candidate = LadderCandidate {
                player: unit.owner,
                entity: id,
                def_id: unit.def_id,
                camp: 0,
                visible,
                tower_protected: false,
            };
            let is_building = self
                .defs
                .faction_role(unit.def_id)
                .is_some_and(|role| role.is_building);
            if unit.owner == target {
                if !rally_found {
                    rally = (x, y);
                    rally_found = true;
                }
                if self.defs.is_town_hall(unit.def_id) {
                    rally = (x, y);
                    rally_found = true;
                }
                if let Some(level) = unit.gameplay.hero.map(|hero| hero.level) {
                    knowledge.hero_needs_exp |= level < CAPTAIN_HERO_EXP_LEVEL;
                    knowledge.hero_level_window |= level <= CAPTAIN_HERO_WINDOW_LEVEL;
                }
                let (attack_code, _) = self.unit_combat_codes(id);
                knowledge.siege_or_air |=
                    self.defs.melee_mechanisms().combat.is_flying(attack_code)
                        || (unit.attack_damage > 0 && is_building);
                continue;
            }
            if unit.owner == NEUTRAL_OWNER {
                continue;
            }
            if self.defs.is_town_hall(unit.def_id) {
                enemy_town_halls.push(candidate);
            } else if is_building && unit.speed.raw() == 0 && unit.attack_damage > 0 {
                enemy_towers.push((unit.owner, x, y));
            }
        }
        // 敌方主城：按稳定 (PlayerId, EntityId) 序取每席首个作为主基地，
        // 其余按「扩张」进入第二层；塔保护由权威坐标平方半径纯整数判定。
        let mut main_halls: BTreeMap<u8, EntityId> = BTreeMap::new();
        for &candidate in &enemy_town_halls {
            main_halls
                .entry(candidate.player)
                .or_insert(candidate.entity);
        }
        for &candidate in &enemy_town_halls {
            let (tx, ty) = self
                .units
                .get(&candidate.entity)
                .map(|unit| (unit.x.raw(), unit.y.raw()))
                .unwrap_or((0, 0));
            let tower_protected = enemy_towers.iter().any(|&(owner, x, y)| {
                owner == candidate.player
                    && (x.saturating_sub(tx) as i128).pow(2) + (y.saturating_sub(ty) as i128).pow(2)
                        <= (CAPTAIN_TOWER_RADIUS_RAW as i128).pow(2)
            });
            let mut expansion = candidate;
            expansion.tower_protected = tower_protected;
            let is_main = main_halls
                .get(&candidate.player)
                .is_some_and(|entity| *entity == candidate.entity);
            if !is_main {
                buckets.deny_expansion.push(expansion);
            }
            buckets.base_assault.push(candidate);
            buckets.base_fallback.push(candidate);
        }
        // 营地可见性 MUST 取目标席位（决策方）的 `R10.5` 权威分槽，
        // 不取野怪 / 中立席位的 `unit.owner`；`bypassFog` 只放宽只读知识门。
        self.fill_camp_buckets(&mut buckets, rally, fog, &knowledge);
        sort_buckets(&mut buckets);
        let group = self.gameplay.captains.groups.get(&target);
        CaptainDecisionView {
            phase: group.map(|state| state.phase).unwrap_or_default(),
            buckets,
            knowledge,
            has_members: group.is_some_and(|state| !state.members.is_empty()),
        }
    }

    /// 野怪营地候选：只读 `creep_camps.camps` 稳定营地 id 序 + 冻结分级，
    /// 成员取稳定 `EntityId` 序首个存活者，位置取营地 home 锚点。
    ///
    /// `fog` 是决策目标席位的 `R10.5` 权威分槽只读借用，由唯一状态所有者
    /// 在 `captain_decision_view` 取一次；[取舍] 营地候选与敌方扩张共用
    /// `expansion_is_known` 同一只读知识门，使 `visible` 真读目标席位且
    /// 被 ladder 真实消费（`tower_protected` 恒 false 不参与第二问）。
    /// `bypassFog` 只放宽知识判据，MUST NOT 反写迷雾权威态或另立第二套网格。
    fn fill_camp_buckets(
        &self,
        buckets: &mut LadderBuckets,
        rally: (i64, i64),
        fog: Option<&FogSlot>,
        knowledge: &LadderKnowledge,
    ) {
        for (&camp_id, camp) in &self.creep_camps.camps {
            if camp.cleared {
                continue;
            }
            let Some(&entity) = camp.members.iter().find(|id| self.is_alive(**id)) else {
                continue;
            };
            let Some(unit) = self.units.get(&entity) else {
                continue;
            };
            let dx = (camp.home_x.saturating_sub(rally.0)) as i128;
            let dy = (camp.home_y.saturating_sub(rally.1)) as i128;
            let near_home = dx * dx + dy * dy
                <= (CAPTAIN_EXPANSION_CAMP_RADIUS_RAW as i128)
                    * (CAPTAIN_EXPANSION_CAMP_RADIUS_RAW as i128);
            let candidate = LadderCandidate {
                player: unit.owner,
                entity,
                def_id: unit.def_id,
                camp: camp_id,
                visible: fog.is_some_and(|slot| slot.is_visible(camp.home_x, camp.home_y)),
                tower_protected: false,
            };
            if !expansion_is_known(&candidate, knowledge) {
                continue;
            }
            if near_home {
                buckets.needs_exp.push(candidate);
            }
            buckets.creep_window.push(candidate);
            if camp.tier >= CAPTAIN_MAJOR_CAMP_TIER {
                buckets.major_camp.push(candidate);
            } else {
                buckets.small_camp.push(candidate);
            }
        }
    }

    /// 归巢落点：按稳定 `EntityId` 序取己方主城，无主城时取首个存活己方实体。
    fn captain_rally(&self, target: u8) -> (i64, i64) {
        let mut fallback = (0, 0);
        for unit in self.units.values() {
            if !unit.alive || unit.owner != target {
                continue;
            }
            if self.defs.is_town_hall(unit.def_id) {
                return (unit.x.raw(), unit.y.raw());
            }
            if fallback == (0, 0) {
                fallback = (unit.x.raw(), unit.y.raw());
            }
        }
        fallback
    }

    /// 决策计划落地：重新校验存活 / 归属，按 `R1.4` 同源判据筛出可移动
    /// 成员，登记 captain 权威态并触发一次编组。仅由六段稳定 pass 的
    /// 波次段经既有内部接缝调用，MUST NOT 写回命令队列 / 注入重放。
    pub(super) fn apply_captain_plan(
        &mut self,
        target: u8,
        step_code: u8,
        ladder_target: EntityId,
    ) {
        if self.defs.ai_difficulty().is_none() || !self.is_playable_ai_target(target) {
            return;
        }
        // 执行时重新校验存活与归属；接收不等于执行成功（ADR 0002 §3）。
        if !self
            .units
            .get(&ladder_target)
            .is_some_and(|unit| unit.alive && unit.owner != target)
        {
            return;
        }
        let owned: Vec<EntityId> = self
            .units
            .iter()
            .filter(|(_, unit)| unit.alive && unit.owner == target)
            .map(|(&id, _)| id)
            .collect();
        let members = self.movable_selection(&owned);
        if members.is_empty() {
            return;
        }
        let (rally_x, rally_y) = self.captain_rally(target);
        let group = self
            .gameplay
            .captains
            .groups
            .entry(target)
            .or_insert_with(|| CaptainGroup::new(target, rally_x, rally_y));
        group.rally_x = rally_x;
        group.rally_y = rally_y;
        group.members = members.into_iter().collect();
        group.target = Some(ladder_target);
        group.ladder_step = step_code;
        if group.phase == CaptainPhase::Held {
            group.phase = CaptainPhase::Assemble;
            group.remaining_frames = phase_frames(CaptainPhase::Assemble);
            group.waves = group.waves.saturating_add(1);
        }
    }

    /// 编组落点：复用既有 `movable_landings` 的稳定 `EntityId` 序 + 编队
    /// 偏移表（K2），落 `assign_move` 内部接缝；建筑 / 资源点 MUST NOT 入选。
    fn captain_formation_orders(&mut self, members: &[EntityId], goal: (i64, i64), group: u32) {
        let landings = self.movable_landings(
            members,
            (SimFixed::from_raw(goal.0), SimFixed::from_raw(goal.1)),
        );
        for (id, (x, y)) in landings {
            self.assign_move(id, x, y, group);
        }
    }

    /// 每帧权威作业推进：整数帧时钟、四态迁移、按稳定序编组出动 /
    /// 进攻 / 撤退；不新增随机流 / 排序键 / 权威字段。
    ///
    /// [取舍] 挂在 `step()` 阶段 5d 的攻击汇入点，攻击对只追加到本帧
    /// 同一 `attacks` 序列，由阶段 6 的 `resolve_attacks` 唯一结算，
    /// MUST NOT 在此二次调用结算面（否则 `R6.4` 冷却门控同帧双减、
    /// 野怪 `pending_deaths` 延后一帧）。
    pub(super) fn advance_captain_waves(
        &mut self,
        frame: Frame,
        attacks: &mut Vec<(EntityId, EntityId)>,
    ) {
        let players: Vec<u8> = self.gameplay.captains.groups.keys().copied().collect();
        let order_tick = u64::from(attack_period_frames().max(1) / 6).max(1);
        for player in players {
            let Some(group) = self.gameplay.captains.groups.get(&player).cloned() else {
                continue;
            };
            // 稳定 `EntityId` 序 + 既有 `is_actionable` / R1.4 同源可移动判据。
            let owned: Vec<EntityId> = group.members.iter().copied().collect();
            let members = self.movable_selection(&owned);
            let actionable: Vec<EntityId> = members
                .into_iter()
                .filter(|id| self.is_actionable(*id, player))
                .collect();
            let target_alive = group.target.is_some_and(|target| self.is_alive(target));
            let remaining = group.remaining_frames.saturating_sub(1);
            let boundary = remaining == 0;
            // 进攻相位整数帧时钟耗尽即撤退归巢（上游 `tickIdle` 复原
            // 语义），目标失效 / 编组被歼亦立即撤退；不读墙钟或浮点秒。
            let retreat_required = !target_alive
                || actionable.is_empty()
                || (boundary && group.phase == CaptainPhase::Attack);
            let mut next = group.clone();
            next.remaining_frames = remaining;
            if boundary {
                let after = next_phase(
                    group.phase,
                    !actionable.is_empty(),
                    target_alive,
                    retreat_required,
                );
                next.phase = after;
                next.remaining_frames = phase_frames(after);
                if group.phase == CaptainPhase::Attack && after == CaptainPhase::Retreat {
                    next.retreats = next.retreats.saturating_add(1);
                }
                if after == CaptainPhase::Held {
                    next.target = None;
                    next.ladder_step = 0;
                    next.members.clear();
                }
            }
            let tick_due = frame.value() % order_tick == 0;
            if boundary || (next.phase == CaptainPhase::Attack && tick_due) {
                match next.phase {
                    CaptainPhase::Held => {
                        for &id in &actionable {
                            self.stop_unit(id);
                        }
                    }
                    CaptainPhase::Assemble | CaptainPhase::Retreat => {
                        self.captain_formation_orders(
                            &actionable,
                            (group.rally_x, group.rally_y),
                            u32::from(player),
                        );
                    }
                    CaptainPhase::Attack => {
                        if let Some(target) = group.target.filter(|_| target_alive) {
                            for &id in &actionable {
                                if self.captain_in_attack_range(id, target) {
                                    self.order_attack(id, target, attacks);
                                } else {
                                    self.chase_target(id, target);
                                }
                            }
                        }
                    }
                }
            }
            if let Some(state) = self.gameplay.captains.groups.get_mut(&player) {
                *state = next;
            }
        }
    }

    /// 整数平方距离射程判据（与 `resolve_attacks` 同源，不含浮点）。
    fn captain_in_attack_range(&self, attacker: EntityId, target: EntityId) -> bool {
        let (Some(a), Some(t)) = (self.units.get(&attacker), self.units.get(&target)) else {
            return false;
        };
        let dx = t.x.raw().saturating_sub(a.x.raw()) as i128;
        let dy = t.y.raw().saturating_sub(a.y.raw()) as i128;
        dx * dx + dy * dy <= (a.attack_range.raw() as i128).pow(2)
    }
}
