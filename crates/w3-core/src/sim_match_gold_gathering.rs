//! 采金持续结算与往返闭环的权威辅助点（`sim_match` 子模块）。
//!
//! 与 v32 `advance_lumber_harvest()` 对称：挂在既有 `advance_gameplay_timers`
//! 阶段 8 末尾，复用既有权威字段（`UnitGameplayState.gathered` /
//! `MeleeMechanismsState.gold_mine_workers` / `gold_mine_remaining` /
//! `PlayerEconomy.gold`），**不新增第二套金矿状态机**：注入开局经济真值且
//! 存在完工主城时，`Gather` 登记进 `LumberHarvestState.workers` 共用
//! `sim_match_lumber_harvest.rs` 的四相位往返结算；未注入逐字节沿用既有
//! `gather()` 与逐帧补结算（ADR 0002 §2-8 / ADR 0004）。
//! `gather()` 仍是唯一直接入账路径：先按稳定 `EntityId` 序（`BTreeMap`
//! 迭代）拷出在采工人快照与 `gathered` 判据，再逐个调用既有入账逻辑；调用后
//! 把 `gathered` 恢复成快照值，使该字段仍只计「显式命令次数」。
//! 不读墙钟 / 渲染帧率、不消费主 LCG、不引入 `f64` / `HashMap` 迭代顺序。

use super::*;
use crate::lumber_harvest::{LumberPhase, LumberWorker};

impl RtsMatch {
    /// 实体是否为开启采集往返闭环时可识别的存活金矿资源点（数据驱动判据，
    /// 无名字 / rawcode 白名单）。
    ///
    /// 闭环启用门取 [`Self::roundtrip_enabled`]（开局经济真值注入），类别由
    /// 冻结角色表（中立建筑）+ 非木材资源 / 非主城共同判定；MUST NOT 再把
    /// `gold_mine_initial > 0` 当作必需门：本机合法导出表无单矿储量真值列
    /// （ADR 0004 `[待核]` 缺口），该常量中性为 0 时若继续拦截，真实开局会
    /// 把 `Gather` 回落成「一条命令 +1 金」的一次性入账、采金闭环不开。
    /// 未注入开局经济真值的合成夹具仍从 `gather()` 既有中性路径结算。
    pub(super) fn is_gold_mine_entity(&self, entity: EntityId) -> bool {
        if entity == EntityId::NONE || !self.roundtrip_enabled() {
            return false;
        }
        self.units.get(&entity).is_some_and(|unit| {
            unit.alive
                && !self.defs.is_lumber_resource(unit.def_id)
                && !self.defs.is_town_hall(unit.def_id)
                && self.defs.faction_role(unit.def_id).is_some_and(|role| {
                    role.is_building && role.slot == crate::ability_system::FactionSlot::Neutral
                })
        })
    }

    /// 单矿初始储量：注入真值优先；未注入时取该金矿实体的权威生命值
    /// （由本机合法导出地图 / 单位表投影，属既有权威状态，不冻结编译期
    /// 经典数值，ADR 0004）。储量归零后停发携金，不凭空生成收益。
    fn gold_mine_reserve(&self, mine: EntityId) -> i64 {
        let injected = self.defs.melee_mechanisms().combat.gold_mine_initial;
        if injected > 0 {
            return injected;
        }
        self.units
            .get(&mine)
            .map(|unit| unit.hp.max(0))
            .unwrap_or(0)
    }

    /// `Gather` 命令的唯一事务入口：闭环启用门成立时登记进唯一的
    /// `LumberHarvestState.workers`（趋近金矿 → 采集扣储量 → 携金送回
    /// 完工主城 → 按维护费税率入账），否则回落既有 `gather()` 中性路径。
    pub(super) fn start_gold_gather(&mut self, unit: EntityId, player: u8, mine: EntityId) {
        let dropoff = if self.roundtrip_enabled()
            && mine != EntityId::NONE
            && self.is_gold_mine_entity(mine)
            && self.is_movable_entity(unit)
            && self.is_actionable(unit, player)
        {
            self.resolve_dropoff(player)
        } else {
            None
        };
        let Some(dropoff) = dropoff else {
            self.gather(unit, player, mine);
            return;
        };
        self.melee_mechanisms
            .gold_mine_workers
            .entry(unit)
            .or_insert(mine);
        let reserve = self.gold_mine_reserve(mine);
        self.melee_mechanisms
            .gold_mine_remaining
            .entry(mine)
            .or_insert(reserve);
        if let Some(state) = self.units.get_mut(&unit) {
            state.gameplay.gathered = state.gameplay.gathered.saturating_add(1);
        }
        let remaining_frames = self.roundtrip_trip_frames(unit, mine);
        self.gameplay.lumber_harvest.workers.insert(
            unit,
            LumberWorker {
                tree: mine,
                carried_lumber: 0,
                remaining_frames,
                phase: LumberPhase::ToTree,
                dropoff,
                carried_gold: 0,
                is_gold: true,
            },
        );
    }

    /// 采集帧按既有单矿名额 / 储量真值扣减 `gold_mine_remaining` 并返回
    /// 本趟未税携金量；与 `gather()` 的矿点分支同源、不重复扣储量。
    pub(super) fn gold_trip_gain(&mut self, unit: EntityId, mine: EntityId, player: u8) -> i64 {
        let (initial, max_workers, per_tick, gold_base) = {
            let combat = &self.defs.melee_mechanisms().combat;
            // 单矿并行名额真值缺列（0）时与 `max_parallel_gatherers` 同口径
            // 视为不限；注入正值时仍严格按名额截断，不冻结经典真值（ADR 0004）。
            (
                self.gold_mine_reserve(mine),
                if combat.gold_mine_max_workers > 0 {
                    combat.gold_mine_max_workers
                } else {
                    i64::MAX
                },
                combat.gold_mine_per_tick,
                combat.gather_gold_base,
            )
        };
        self.melee_mechanisms
            .gold_mine_remaining
            .entry(mine)
            .or_insert(initial);
        let eligible = self
            .units
            .iter()
            .filter(|(_, u)| u.alive && u.owner == player && u.gameplay.gathered > 0)
            .filter(|(id, _)| self.melee_mechanisms.gold_mine_workers.get(*id) == Some(&mine))
            .map(|(id, _)| *id)
            .position(|id| id == unit)
            .is_some_and(|rank| (rank as i64) < max_workers);
        let remaining = self
            .melee_mechanisms
            .gold_mine_remaining
            .get(&mine)
            .copied()
            .unwrap_or(0);
        if !eligible || remaining <= 0 {
            return 0;
        }
        let tick = if per_tick > 0 { per_tick } else { gold_base };
        let gain = remaining.min(tick.max(0));
        self.melee_mechanisms
            .gold_mine_remaining
            .insert(mine, remaining - gain);
        gain
    }

    /// R3.2 本局维护费留存百分数：真值段优先、未注入税率时 100 中性
    /// （与 `gather()` 矿点分支同口径，同一趟只折减一次、不重复扣税）。
    fn gold_upkeep_percent(&self, player: u8) -> i64 {
        let supply_used = self
            .gameplay
            .players
            .get(&player)
            .map(|economy| economy.supply_used)
            .unwrap_or(0);
        self.defs
            .opening_upkeep_gold_percent(supply_used)
            .unwrap_or(100)
    }

    /// 送回完工主城时一次性入账：携金按本局维护费税率折减后写入
    /// `PlayerEconomy.gold`，不触碰其它经济字段。
    pub(super) fn gold_deposit(&mut self, player: u8, carried_gold: i64) {
        let credited = scale_damage_by_ratio(carried_gold, self.gold_upkeep_percent(player));
        let economy = self.ensure_player_economy(player);
        economy.gold = economy.gold.saturating_add(credited);
    }

    /// 每帧对「正在采金且未进入统一往返闭环的工人」持续结算一次
    /// （与 v32 采木往返对称）。
    ///
    /// 判据只取 `unit.alive && unit.gameplay.gathered > 0`：`gathered` 是
    /// 既有权威态，`Gather` 命令执行一次即置位，之后 AI 不再重复下令，
    /// 本推进点因此把「命令一次性入账」补成「逐帧持续入账」。
    /// `mine` 取 `melee_mechanisms.gold_mine_workers` 的既有绑定，缺失时
    /// 用 `EntityId::NONE` 走 `gather()` 既有全局近似分支；绑定态继续按
    /// 单矿名额 / 储量真值结算，MUST NOT 另立第二套入账路径。
    /// `explicit_gatherers` 为阶段 7 已显式下令的瞬时集合，用于避免同帧
    /// 二次入账（与「每帧显式 `Gather` 命令」基准逐字节一致）。
    ///
    /// 启用门与三档 AI 决策编排同源：`defs.ai_difficulty()` 未注入时
    /// 既有中性 `run_ai` 回落仍每决策帧给空闲工人重新下发 `Gather`，
    /// 不存在「已绑定工人不再重复下令」的停摆，故本推进点整体回落、
    /// 合成夹具与既有回放逐字节不变（ADR 0004 默认中性）。注入态
    /// （真机联机 / EI 实跑）才逐帧补结算，不新增权威字段 / 帧阶段。
    pub(super) fn advance_gold_gathering(&mut self, explicit_gatherers: &BTreeSet<EntityId>) {
        if self.defs.ai_difficulty().is_none() {
            return;
        }
        // 先拷出稳定序快照，避免 `gather()` 的可变借用与遍历冲突；
        // 已登记闭环往返态的工人由 `advance_lumber_harvest()` 独占入账。
        let workers: Vec<(EntityId, u8, EntityId, i64)> = self
            .units
            .iter()
            .filter(|&(&id, unit)| {
                unit.alive
                    && unit.gameplay.gathered > 0
                    && !explicit_gatherers.contains(&id)
                    && !self.gameplay.lumber_harvest.workers.contains_key(&id)
            })
            .map(|(&id, unit)| {
                let mine = self
                    .melee_mechanisms
                    .gold_mine_workers
                    .get(&id)
                    .copied()
                    .unwrap_or(EntityId::NONE);
                (id, unit.owner, mine, unit.gameplay.gathered)
            })
            .collect();
        for (id, owner, mine, gathered) in workers {
            // 唯一入账路径仍是 `gather()`；其开头 `gathered += 1` 是
            // 「命令执行一次」的计数语义，持续结算不是新命令，故在调用后
            // 把该既有字段恢复成调用前的快照值。判据仍为 `gathered > 0`，
            // 决策 / 观察层用该计数推断下令次数时逐字节中性，且没有新增
            // 第二套入账路径（ADR 0002 §6-8）。
            self.gather(id, owner, mine);
            if let Some(unit) = self.units.get_mut(&id) {
                unit.gameplay.gathered = gathered;
            }
        }
    }
}
