use super::*;
use crate::ability_aura_broadcast::{aura_beneficiary_plan, aura_broadcast_effects};
use crate::ai_economy_rules::deposit_amount;

/// M6 只读派生：取玩法命令涉及的全部实体，用于「玩家命令仍有效」占位复核。
///
/// 对 [`GameplayCommandKind`] 穷尽匹配，新增变体由编译器强制登记，
/// MUST NOT 用通配分支静默放过携带 `EntityId` 的变体（R11.4 / ADR 0002 §5）。
/// 这是稳定序派生而非校验闸门，真正的实体合法性仍以
/// `validate_gameplay_entities` 穷尽匹配为准。
fn jass_gameplay_entities(kind: &GameplayCommandKind) -> Vec<EntityId> {
    match *kind {
        // 多实体变体：全部 `EntityId` 字段都算作被该命令占用，
        // MUST NOT 只取主实体而放过次实体（R11.4 / ADR 0002 §5）。
        GameplayCommandKind::Cast { caster, target, .. } => vec![caster, target],
        GameplayCommandKind::Gather { unit, mine, .. } => vec![unit, mine],
        GameplayCommandKind::ReviveHero { hero, altar, .. } => vec![hero, altar],
        GameplayCommandKind::PickupGroundItem {
            hero, ground_item, ..
        } => vec![hero, ground_item],
        GameplayCommandKind::UseItem {
            hero,
            instance,
            target,
            ..
        } => vec![hero, instance, target],
        GameplayCommandKind::DropItem { hero, instance, .. } => vec![hero, instance],
        GameplayCommandKind::TransferItem {
            from_hero,
            to_hero,
            instance,
            ..
        } => vec![from_hero, to_hero, instance],
        GameplayCommandKind::SellItem { hero, instance, .. } => vec![hero, instance],
        GameplayCommandKind::UseTownPortal { hero, instance, .. } => vec![hero, instance],
        GameplayCommandKind::ConsumeCorpse {
            consumer, corpse, ..
        } => vec![consumer, corpse],
        GameplayCommandKind::BuybackHero { hero, tavern, .. } => vec![hero, tavern],
        // v31：放置命令只带一个实体字段（工人），MUST 登记进稳定序派生。
        GameplayCommandKind::Build { worker, .. } => vec![worker],
        // v32：采木命令两个 `EntityId` 字段都算作被该命令占用。
        GameplayCommandKind::HarvestLumber { worker, tree } => vec![worker, tree],
        GameplayCommandKind::Train { producer, .. }
        | GameplayCommandKind::CancelTrain { producer, .. }
        | GameplayCommandKind::BuyItem { unit: producer, .. }
        | GameplayCommandKind::CancelRevive { hero: producer }
        | GameplayCommandKind::UpgradeTownHall {
            town_hall: producer,
            ..
        }
        | GameplayCommandKind::BuyFromShop { hero: producer, .. }
        | GameplayCommandKind::CancelTownPortal { hero: producer }
        | GameplayCommandKind::SeedBlight {
            source: producer, ..
        }
        | GameplayCommandKind::RaiseCorpse {
            corpse: producer, ..
        }
        | GameplayCommandKind::HauntGoldMine { mine: producer }
        | GameplayCommandKind::EntangleGoldMine { mine: producer }
        | GameplayCommandKind::SetAncientRoot {
            ancient: producer, ..
        }
        | GameplayCommandKind::BindMoonWell { well: producer, .. }
        | GameplayCommandKind::SetStealth { unit: producer, .. }
        | GameplayCommandKind::RegisterDetector { unit: producer }
        | GameplayCommandKind::SetNightCloak { unit: producer, .. }
        | GameplayCommandKind::MarkSightBlocker {
            blocker: producer, ..
        }
        | GameplayCommandKind::SetCreepSleep {
            creep: producer, ..
        }
        | GameplayCommandKind::SetRegenCondition { unit: producer, .. }
        | GameplayCommandKind::CastPoint {
            caster: producer, ..
        }
        | GameplayCommandKind::CastArea {
            caster: producer, ..
        }
        | GameplayCommandKind::CastDirection {
            caster: producer, ..
        }
        | GameplayCommandKind::LearnAbility { hero: producer, .. }
        | GameplayCommandKind::LevelUpHero { hero: producer } => vec![producer],
        GameplayCommandKind::Research { .. }
        | GameplayCommandKind::RegisterBehavior { .. }
        | GameplayCommandKind::SpawnWave { .. }
        | GameplayCommandKind::SetAi { .. }
        | GameplayCommandKind::Leave { .. }
        | GameplayCommandKind::SeedCreepCamp { .. }
        | GameplayCommandKind::RefreshMarket { .. } => Vec::new(),
    }
}

impl RtsMatch {
    /// DEPOSIT 端一次性入账：只对该档 AI 目标席按 [`FrozenDefinitions`]
    /// 冻结真值乘一次，仍穿既有 `upkeepShare` / `afterTax` 的 `R3.2`
    /// 维护费 / 税收；真人席、未注入档与非特权档逐字节中性（ADR 0004）。
    /// MUST NOT 改 pickup 携带量 / 矿点枯竭时程 / 迷雾权威态。
    fn ai_deposit_amount(&self, player: u8, post_tax_amount: i64) -> i64 {
        if !self.gameplay.ai.targets.contains(&player) {
            return post_tax_amount;
        }
        let Some(difficulty) = self.defs.ai_difficulty() else {
            return post_tax_amount;
        };
        deposit_amount(&self.defs, difficulty, post_tax_amount)
    }

    pub(super) fn gather(&mut self, unit: EntityId, player: u8, mine: EntityId) {
        if !self.is_actionable(unit, player) {
            return;
        }
        if let Some(state) = self.units.get_mut(&unit) {
            state.gameplay.gathered = state.gameplay.gathered.saturating_add(1);
        }
        // 块二十一 R1.5 / R3.3：先把定义层标量拷出，避免后续可变借用
        // `melee_mechanisms` 权威状态与 `defs` 不可变借用冲突
        // （`CombatConstants` 非 `Copy`）。默认 `gold_mine_max_workers = 0`
        // 或 `mine == EntityId::NONE` 时回落既有全局近似、逐字节不变。
        let (mine_enabled, initial, max_workers, per_tick, gold_base) = {
            let combat = &self.defs.melee_mechanisms().combat;
            (
                combat.gold_mine_max_workers > 0,
                combat.gold_mine_initial.max(0),
                combat.gold_mine_max_workers,
                combat.gold_mine_per_tick,
                combat.gather_gold_base,
            )
        };
        if mine_enabled && mine != EntityId::NONE {
            // 幂等绑定：同一采集单位重复投递命令不重复占用名额。
            self.melee_mechanisms
                .gold_mine_workers
                .entry(unit)
                .or_insert(mine);
            // 首次见到该金矿时按注入初值初始化剩余储量。
            self.melee_mechanisms
                .gold_mine_remaining
                .entry(mine)
                .or_insert(initial);
            // 按单个金矿分组统计活跃采集者（`BTreeMap` 迭代即稳定
            // `EntityId` 序），只有前 `max_workers` 个获收益、其余为 0。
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
                // 超上限 / 已耗尽：不产金；绑定与计数已登记、经济条目与
                // 既有路径一致总是存在，保证确定性与下游读取假设。
                let _ = self.gameplay.players.entry(player).or_default();
                return;
            }
            let tick = if per_tick > 0 { per_tick } else { gold_base };
            let gain = remaining.min(tick.max(0));
            self.melee_mechanisms
                .gold_mine_remaining
                .insert(mine, remaining - gain);
            // v34 R3.2：真值段注入税率时在同一入账路径按留存倍率折减一次，
            // 未注入逐字节不变（不引入第二套扣税路径，ADR 0004）。
            let supply_used = self
                .gameplay
                .players
                .get(&player)
                .map(|economy| economy.supply_used)
                .unwrap_or(0);
            let credited = self
                .defs
                .opening_upkeep_gold_percent(supply_used)
                .map_or(gain, |percent| scale_damage_by_ratio(gain, percent));
            let economy = self.gameplay.players.entry(player).or_default();
            economy.gold = economy.gold.saturating_add(credited);
            return;
        }
        // R3.2 维护费：按当前人口查档折减采金收益（注入优先、默认中性）。
        // R3.1 木材：`gather_lumber_base` 默认 0 中性，注入后采金同时产
        // 木材，落在既有权威字段 `PlayerEconomy.lumber`（已进哈希 / 快照）。
        // R3.3 采集效率：按稳定 `EntityId` 顺序统计该玩家活跃采集者，
        // 只有前 `max_parallel_gatherers` 个获收益、其余为 0——总收益封顶、
        // 超过上限不再提升效率（默认 0 表示不限、既有行为逐字节不变）；
        // 单个金矿分组未承接，属全局近似 `[取舍]`。
        let (gold_gain, lumber_gain) = {
            let combat = &self.defs.melee_mechanisms().combat;
            let supply_used = self
                .gameplay
                .players
                .get(&player)
                .map(|e| e.supply_used)
                .unwrap_or(0);
            let active_rank = self
                .units
                .iter()
                .filter(|(_, unit)| {
                    unit.alive && unit.owner == player && unit.gameplay.gathered > 0
                })
                .position(|(id, _)| *id == unit);
            let eligible = combat.max_parallel_gatherers <= 0
                || active_rank.is_some_and(|rank| (rank as i64) < combat.max_parallel_gatherers);
            if eligible {
                // R3.2 维护费档位：真值段优先、未注入沿用既有路径，
                // 两条采金分支均只折减一次、不重复扣税（ADR 0004）。
                let upkeep_percent = self
                    .defs
                    .opening_upkeep_gold_percent(supply_used)
                    .unwrap_or_else(|| combat.upkeep_percent(supply_used));
                let post_tax_gold = scale_damage_by_ratio(combat.gather_gold_base, upkeep_percent);
                (
                    // 三档倍率只在 DEPOSIT 入账乘一次，真值由冻结定义注入。
                    self.ai_deposit_amount(player, post_tax_gold),
                    // 查漏补缺 R3.2：木材此前完全不按维护费折减，与黄金 /
                    // 木材分别配置税率的结构不符；注入开启后按同一人口
                    // 档位查木材专用倍率（默认 100 中性、既有逐字节不变），
                    // 数值 `[待核]` 由本机导出注入、不入库。
                    scale_damage_by_ratio(
                        combat.gather_lumber_base.max(0),
                        combat.upkeep_lumber_percent(supply_used),
                    ),
                )
            } else {
                (0, 0)
            }
        };
        let economy = self.gameplay.players.entry(player).or_default();
        economy.gold = economy.gold.saturating_add(gold_gain);
        economy.lumber = economy.lumber.saturating_add(lumber_gain);
    }

    pub(super) fn register_behavior(&mut self, id: DefId, effect: EffectDef) {
        self.gameplay.behaviors.insert(
            id,
            BehaviorSpec {
                id,
                extra_effect: effect,
            },
        );
    }

    pub(super) fn spawn_wave(&mut self, id: u32, period: u32) {
        let period = period.max(1);
        self.gameplay.waves.insert(
            id,
            WaveState {
                period,
                remaining: period,
                count: 0,
            },
        );
    }

    /// AI 目标的合法性判据：明确、有效、非中立的可玩席。
    ///
    /// 排除中立哨兵；MUST 已有至少一个由开局 `Spawn` 确立的存活归属实体
    /// （未就绪目标拒绝）；经济条目若存在 MUST 活跃。MUST NOT 只用
    /// `gameplay.players.contains_key` 证明可玩，因为地图中立也可能有玩家
    /// 条目。中立登记的野怪 / 中立建筑与保留 ID 段都不算可玩席实体
    /// （R1.1 / R12.7 / ADR 0002 §3）。
    pub(super) fn is_playable_ai_target(&self, player: u8) -> bool {
        if player == NEUTRAL_OWNER {
            return false;
        }
        if self
            .gameplay
            .players
            .get(&player)
            .is_some_and(|economy| !economy.active)
        {
            return false;
        }
        self.units.iter().any(|(&id, unit)| {
            unit.alive
                && unit.owner == player
                && !self.creep_camps.neutral.contains_key(&id)
                && !self.gameplay.neutral_buildings.registered.contains_key(&id)
                && id.value() < GROUND_ITEM_ID_BASE
        })
    }

    /// `SetAi` 的唯一执行入口；`target` 来自外层 `GameplayCommand.player_id`。
    /// 开启时重新校验合法目标并把该席插入有序目标集合（幂等、不覆盖其它
    /// 目标）后重置共享日程；关闭只从集合移除该席，错席不动其它目标 /
    /// 日程 / 待处理状态（v30 多席权威态，不新增第二套启用真值）。
    pub(super) fn set_ai(&mut self, enabled: bool, target: u8, frame: Frame) {
        if !self.is_playable_ai_target(target) {
            return;
        }
        if enabled {
            self.gameplay.ai.targets.insert(target);
            // 定义层只读分派：仅在冻结难度注入且规则行已登记时派生周期与
            // 首帧日程；未注入态仍走既有 10 帧两行，逐字节不变（R12.7）。
            let period = super::difficulty_schedule::period_for(self.defs.ai_difficulty());
            self.gameplay.ai.decision_period = period;
            self.gameplay.ai.next_decision_frame = frame.value().saturating_add(u64::from(period));
        } else {
            self.gameplay.ai.targets.remove(&target);
        }
    }

    /// 离开 / House 销毁清理的唯一所有者，不产生竞争状态。
    pub(super) fn leave(&mut self, player: u8) {
        let economy = self.gameplay.players.entry(player).or_default();
        economy.active = false;
        economy.research = None;
    }

    /// 队列命令与 AI 共用的执行入口。
    // -----------------------------------------------------------------------
    // 四族建造约束 + 8 类中立建筑交互（R2 / R4.6 / R9）
    //
    // 全部经 apply_gameplay 命令面按冻结整数帧号稳定排序进入，MUST NOT
    // 新增绕过 step() 的旁路（R9.3）。判定一律查注入定义层与权威运行态，
    // MUST NOT 用建筑名 / DefId 数值 / rawcode 白名单（R1.2 / R9.1）。
    // 结算真改权威状态（生成单位 / 改 HP / 改资源 / 改位置 / 拒绝计数），
    // 非「只登记」。
    // -----------------------------------------------------------------------

    // 中立建筑登记改由 `FrozenDefinitions.neutral_building_instances` 定义层
    // 在 `create_with_definitions` 投影（无新增命令变体、不碰联机协议）；
    // R4.6 腐地建造约束接入既有 `Train { is_building: true }` →
    // `enqueue_production`；8 类交互复用既有 `BuyFromShop` 命令面分流。
    // 三者都不新增绕过 step() 的旁路（R9.3 / ADR 0002）。

    /// R9 中立建筑交互：8 类服务数据驱动分发，结算失败不登记事实。
    pub(super) fn interact_neutral_building(
        &mut self,
        building: EntityId,
        unit: EntityId,
        service: NeutralService,
        player: u8,
        frame: Frame,
    ) {
        // 1. 建筑 MUST 已登记；类别取权威登记（非命令注入）。
        let Some(record) = self
            .gameplay
            .neutral_buildings
            .registered
            .get(&building)
            .copied()
        else {
            return;
        };
        // 2. 定义层数据驱动：类别 MUST 支持该服务（R9.1，无 ID 特判）。
        if !record.kind.supports(service) {
            return;
        }
        // 3. 交互单位 MUST 存活且归属本玩家（复用既有 is_actionable）。
        if !self.is_actionable(unit, player) {
            return;
        }
        // 4. 距离判据：单位 MUST 在建筑交互半径内（整数 isqrt，无 f64）。
        if !self.within_neutral_radius(unit, record.x, record.y) {
            return;
        }
        // 招募单位定义 / 兑换恢复服务量均由注入的定义层实例段投影进权威
        // 登记（不从命令给、零真值硬编码，ADR 0001 / 0004）。
        let unit_def = record.provided_unit_def;
        let amount = record.service_amount;
        // 5. 按服务真结算，失败即拒单、不改权威状态、不登记事实。
        let settled = match service {
            NeutralService::RecruitHero
            | NeutralService::RecruitMercenary
            | NeutralService::PurchaseGoblin
            | NeutralService::RecruitDragon => {
                self.spawn_neutral_unit(building, service, unit_def, player, frame)
            }
            NeutralService::TradeResource => self.trade_at_market(unit, amount, player),
            NeutralService::RestoreFountain => self.restore_at_fountain(unit, amount),
            NeutralService::BoardTransport | NeutralService::UsePortal => {
                self.transfer_neutral_unit(unit, record.x, record.y)
            }
        };
        if !settled {
            return;
        }
        // 6. 幂等事实 + 交互计数（稳定 seq / EntityId 顺序，只读表现层消费）。
        let state = &mut self.gameplay.neutral_buildings;
        let entry = state.interactions.entry(building).or_insert(0);
        *entry = entry.saturating_add(1);
        state.record_fact(frame.value(), building, service);
    }

    /// 中立建筑交互半径判据（Q47.16 raw 整数域 isqrt，MUST NOT 用 f64）。
    pub(super) fn within_neutral_radius(&self, unit: EntityId, x: i64, y: i64) -> bool {
        let Some(state) = self.units.get(&unit) else {
            return false;
        };
        let dx = state.x.raw().saturating_sub(x) as i128;
        let dy = state.y.raw().saturating_sub(y) as i128;
        isqrt(dx * dx + dy * dy) <= i128::from(NEUTRAL_INTERACT_RADIUS_RAW)
    }

    /// 招募 / 购买类服务：从注入 `units` 定义查真实数值，**真生成单位**。
    ///
    /// 数值（HP / 速度 / 伤害 / 射程）全部来自冻结定义（阶段 1 真值注入
    /// 链路），缺定义显式拒绝、不臆造数值。产出单位归属交互玩家，
    /// 并登记进 `spawned` 权威运行态。
    pub(super) fn spawn_neutral_unit(
        &mut self,
        building: EntityId,
        service: NeutralService,
        unit_def: DefId,
        player: u8,
        frame: Frame,
    ) -> bool {
        let Some(record) = self
            .gameplay
            .neutral_buildings
            .registered
            .get(&building)
            .copied()
        else {
            return false;
        };
        let Some(def) = self.defs.units().get(&unit_def) else {
            return false;
        };
        let (hp, speed_raw, damage, range_raw) = (def.hp, def.speed_raw, def.damage, def.range_raw);
        if hp <= 0 {
            return false;
        }
        let id = self.entities.spawn();
        let mut new_unit = UnitState::new(
            unit_def,
            SimFixed::from_raw(record.x),
            SimFixed::from_raw(record.y),
            player,
            hp,
            SimFixed::from_raw(speed_raw),
            damage,
            SimFixed::from_raw(range_raw.max(0)),
            0,
        );
        new_unit.gameplay.mana = DEFAULT_UNIT_MANA;
        new_unit.gameplay.max_mana = DEFAULT_UNIT_MANA;
        self.insert_created_unit(id, new_unit);
        self.gameplay.neutral_buildings.spawned.insert(
            id,
            NeutralSpawnRecord {
                service,
                building,
                frame: frame.value(),
                unit_def,
            },
        );
        true
    }

    /// R9 市场：资源兑换**真改 `PlayerEconomy` 黄金 / 木材**（R9.3）。
    ///
    /// `amount <= 0` / 余额不足显式拒单（事务性，不改权威状态）。兑换
    /// 比率是 1:1 `[待核]` 合成常量、不冒充原版数值（ADR 0001 / 0004）；
    /// 真实比率由装配层从注入定义派生后经 `amount` 传入。
    pub(super) fn trade_at_market(&mut self, unit: EntityId, amount: i64, player: u8) -> bool {
        if amount <= 0 {
            return false;
        }
        {
            let economy = self.gameplay.players.entry(player).or_default();
            if economy.gold < amount {
                return false;
            }
            economy.gold -= amount;
            economy.lumber = economy.lumber.saturating_add(amount);
        }
        self.gameplay.neutral_buildings.trades.insert(
            unit,
            NeutralTradeRecord {
                gold_delta: -amount,
                lumber_delta: amount,
            },
        );
        true
    }

    /// R9 泉水：恢复**真改单位生命**（不超过 `max_hp`，整数域）。
    /// 死亡 / 非正恢复量 / 已满血显式拒单；累计恢复量进权威运行态。
    pub(super) fn restore_at_fountain(&mut self, unit: EntityId, amount: i64) -> bool {
        if amount <= 0 {
            return false;
        }
        let healed = {
            let Some(state) = self.units.get_mut(&unit) else {
                return false;
            };
            if !state.alive {
                return false;
            }
            let before = state.hp;
            state.hp = state.hp.saturating_add(amount).min(state.max_hp);
            state.hp.saturating_sub(before)
        };
        if healed <= 0 {
            return false;
        }
        let entry = self
            .gameplay
            .neutral_buildings
            .restored
            .entry(unit)
            .or_insert(0);
        *entry = entry.saturating_add(healed);
        true
    }

    /// R9 船坞 / 传送门：位置转移**真改单位坐标**（Q47.16 raw）。
    /// 目标 = 建筑坐标 + 合成偏移 `[待核]`；转移后清理订单 / 路径
    /// （与买活同语义），转移计数进权威运行态。
    pub(super) fn transfer_neutral_unit(&mut self, unit: EntityId, x: i64, y: i64) -> bool {
        {
            let Some(state) = self.units.get_mut(&unit) else {
                return false;
            };
            if !state.alive {
                return false;
            }
            state.x = SimFixed::from_raw(x.saturating_add(NEUTRAL_TRANSFER_OFFSET_RAW));
            state.y = SimFixed::from_raw(y);
            state.order = Order::Idle;
            state.pending.clear();
            state.goal = None;
            state.path.clear();
            state.path_index = 0;
            state.blocked_frames = 0;
            state.group = 0;
        }
        let entry = self
            .gameplay
            .neutral_buildings
            .transfers
            .entry(unit)
            .or_insert(0);
        *entry = entry.saturating_add(1);
        true
    }

    pub(super) fn apply_gameplay(&mut self, command: GameplayCommand, frame: Frame) {
        let player = command.player_id;
        match command.kind {
            GameplayCommandKind::Cast {
                caster,
                ability,
                target,
            } => self.execute_cast(
                caster,
                ability,
                AbilityTargetKind::Entity(target),
                player,
                frame,
            ),
            GameplayCommandKind::Train {
                producer,
                unit_def,
                is_building,
            } => self.enqueue_production(producer, unit_def, is_building, player),
            GameplayCommandKind::CancelTrain { producer, index } => {
                self.cancel_train(producer, index)
            }
            GameplayCommandKind::Research { upgrade } => self.research(player, upgrade),
            // P8.5d：旧 `BuyItem` 占位保留码 5，但显式拒单、不写权威购买状态。
            GameplayCommandKind::BuyItem { unit, item } => self.buy_item(unit, item, frame),
            // v35：统一采集往返入口；闭环门未启用时回落既有 `gather()` 中性路径。
            GameplayCommandKind::Gather { unit, mine } => {
                self.start_gold_gather(unit, player, mine)
            }
            GameplayCommandKind::RegisterBehavior { id, effect } => {
                self.register_behavior(id, effect)
            }
            GameplayCommandKind::SpawnWave { id, period } => self.spawn_wave(id, period),
            GameplayCommandKind::SetAi { enabled } => self.set_ai(enabled, player, frame),
            GameplayCommandKind::Leave { player } => self.leave(player),
            GameplayCommandKind::ReviveHero {
                hero,
                altar,
                altar_def,
            } => self.submit_revive(hero, altar, altar_def, player),
            GameplayCommandKind::CancelRevive { hero } => self.cancel_revive(hero, player),
            GameplayCommandKind::UpgradeTownHall {
                town_hall,
                town_hall_def,
                target_tier,
                cancel,
            } => self.apply_town_hall_upgrade(
                town_hall,
                town_hall_def,
                target_tier,
                cancel,
                player,
                frame,
            ),
            // P8.5c：frame-0 系统级营地装配命令（Q5 / D6），与击杀 / 掉落
            // 的 `step()` 内部被动系统解耦；同源校验在 `seed_creep_camp`。
            GameplayCommandKind::SeedCreepCamp { camp, script } => {
                self.seed_creep_camp(camp, script, player, frame)
            }
            // P8.5d：拾取 / 购买 / 使用 / 丢弃 / 移交 / 售卖 / 回城 / 刷新。
            // 全部经同一公开命令面按冻结整数帧号入队、同源校验、稳定排序。
            GameplayCommandKind::PickupGroundItem { hero, ground_item } => {
                self.submit_pickup(hero, ground_item, player, frame)
            }
            GameplayCommandKind::BuyFromShop { hero, shop, shelf } => {
                self.submit_purchase(hero, shop, shelf, player, frame)
            }
            GameplayCommandKind::UseItem {
                hero,
                instance,
                target,
            } => self.submit_use_item(hero, instance, target, player, frame),
            GameplayCommandKind::DropItem { hero, instance } => {
                self.submit_drop(hero, instance, player, frame)
            }
            GameplayCommandKind::TransferItem {
                from_hero,
                to_hero,
                instance,
            } => self.submit_transfer(from_hero, to_hero, instance, player, frame),
            GameplayCommandKind::SellItem {
                hero,
                instance,
                shop,
            } => self.submit_sell(hero, instance, shop, player, frame),
            GameplayCommandKind::UseTownPortal { hero, instance } => {
                self.submit_town_portal(hero, instance, player, frame)
            }
            GameplayCommandKind::CancelTownPortal { hero } => self.cancel_town_portal(hero, frame),
            GameplayCommandKind::RefreshMarket { shop, batch } => {
                self.submit_refresh_market(shop, batch, player, frame)
            }
            // P9 / Q2 / Q4 新增变体穷尽分发：每个变体 MUST 有独立分支，
            // 无遗漏默认放行（ADR 0002 §3 / Q5 / 反向验证形态①）。
            // 全部经同一公开命令面按冻结整数帧号稳定排序执行。
            GameplayCommandKind::SeedBlight {
                source,
                cell_x,
                cell_y,
            } => self.faction_seed_blight(source, cell_x, cell_y, frame),
            GameplayCommandKind::RaiseCorpse {
                corpse,
                decay_frames,
            } => self.faction_raise_corpse(corpse, decay_frames, frame),
            GameplayCommandKind::ConsumeCorpse { consumer, corpse } => {
                self.faction_consume_corpse(consumer, corpse, frame)
            }
            GameplayCommandKind::HauntGoldMine { mine } => self.faction_haunt_mine(mine, frame),
            GameplayCommandKind::EntangleGoldMine { mine } => {
                self.faction_entangle_mine(mine, frame)
            }
            GameplayCommandKind::SetAncientRoot { ancient, rooted } => {
                self.faction_set_ancient_root(ancient, rooted, player, frame)
            }
            GameplayCommandKind::BindMoonWell { well, restore } => {
                self.faction_bind_moon_well(well, restore, frame)
            }
            GameplayCommandKind::SetStealth { unit, cloaked } => {
                self.faction_set_stealth(unit, cloaked, frame)
            }
            GameplayCommandKind::RegisterDetector { unit } => {
                self.faction_register_detector(unit, frame)
            }
            GameplayCommandKind::SetNightCloak { unit, enabled } => {
                self.faction_set_night_cloak(unit, enabled, frame)
            }
            GameplayCommandKind::MarkSightBlocker { blocker, blocking } => {
                self.faction_mark_sight_blocker(blocker, blocking, frame)
            }
            GameplayCommandKind::SetCreepSleep {
                creep,
                sleeps_at_night,
            } => self.faction_set_creep_sleep(creep, sleeps_at_night, frame),
            GameplayCommandKind::SetRegenCondition { unit, condition } => {
                self.faction_set_regen_condition(unit, condition, frame)
            }
            // P11 新增变体穷尽分发：每个变体 MUST 有独立分支，无默认放行。
            // 全部经同一公开命令面按冻结整数帧号稳定排序执行。
            GameplayCommandKind::CastPoint {
                caster,
                ability,
                x,
                y,
            } => self.execute_cast(
                caster,
                ability,
                AbilityTargetKind::Point { x, y },
                player,
                frame,
            ),
            GameplayCommandKind::CastArea {
                caster,
                ability,
                x,
                y,
                radius_raw,
            } => self.execute_cast(
                caster,
                ability,
                AbilityTargetKind::Area { x, y, radius_raw },
                player,
                frame,
            ),
            GameplayCommandKind::CastDirection {
                caster,
                ability,
                dx,
                dy,
            } => self.execute_cast(
                caster,
                ability,
                AbilityTargetKind::Direction { dx, dy },
                player,
                frame,
            ),
            GameplayCommandKind::LearnAbility { hero, ability } => {
                self.learn_ability(hero, ability, player)
            }
            GameplayCommandKind::LevelUpHero { hero } => self.level_up_hero(hero, player),
            // P18 唯一新增变体穷尽分发：酒馆买活走独立结算路径，与祭坛
            // `ReviveHero` 的队列 / 满血满蓝参数分离（R6.3 / D4）。
            GameplayCommandKind::BuybackHero { hero, tavern } => {
                self.submit_buyback(hero, tavern, player, frame)
            }
            // v31 唯一新增变体穷尽分发：放置只带意图与整数格坐标，费用 /
            // 时间 / 前置 / 可放置性由 `start_building_placement` 按冻结真值
            // 推导，不新增帧阶段、不写回命令队列（ADR 0002 §3 / §6）。
            GameplayCommandKind::Build {
                worker,
                unit_def,
                cell_x,
                cell_y,
            } => self.start_building_placement(worker, unit_def, cell_x, cell_y, player),
            // v32 唯一新增变体穷尽分发：采木只带工人与资源点意图，
            // 资源点类别 / 携木量 / 往返帧由 `start_lumber_harvest`
            // 按冻结定义层判据与冻结真值推导（ADR 0002 §3 / §6 / ADR 0004）。
            GameplayCommandKind::HarvestLumber { worker, tree } => {
                self.start_lumber_harvest(worker, tree, player)
            }
        }
    }

    /// 事务性退款：把冻结扣费登记精确回退到玩家经济，移除队列项与费用登记，
    /// 死亡登记保留（恢复到「可再次复活」），不生成半复活实体、不重复扣费。
    /// refund 与 charge 同样通过 `PlayerEconomy` 与三组状态进入哈希 / 快照。
    pub(super) fn refund_revive(&mut self, hero: EntityId) {
        if let Some(charge) = self.revive.charges.remove(&hero) {
            let economy = self.gameplay.players.entry(charge.owner).or_default();
            economy.gold = economy.gold.saturating_add(charge.gold);
            economy.lumber = economy.lumber.saturating_add(charge.lumber);
        }
        self.revive.queue.remove(&hero);
    }

    /// 英雄阵亡登记：写入整数帧号 + 状态快照，并发事实事件。
    /// 若该英雄仍在复活队列中（再次死亡），先事务性退款再重新登记。
    pub(super) fn register_hero_death(
        &mut self,
        hero: EntityId,
        frame: Frame,
        gameplay: UnitGameplayState,
        owner: u8,
        max_hp: i64,
    ) {
        self.refund_revive(hero);
        // P8.5d：英雄阵亡时把六格定长实例背包移入 `death_bags`，
        // 按实例 `EntityId` 身份保留（充能 / 冷却不刷新），复活时逐项恢复
        // （R6.3 / R7.5）；MUST NOT 回退为 DefId 序列。
        if let Some(bag) = self.item_shop.bags.remove(&hero) {
            self.item_shop.death_bags.insert(hero, bag);
        }
        self.revive.deaths.insert(
            hero,
            HeroDeathRecord {
                death_frame: frame.value(),
                owner,
                gameplay,
                max_hp,
            },
        );
        self.push_event(frame, hero, EventKind::HeroDied);
    }

    /// 费用提交事务（与队列效果执行链分离）：校验定义层祭坛类别、实体存活 /
    /// 归属、死亡登记与资源充足，确定性扣减 gold / lumber，冻结扣费登记并入队。
    /// 任一校验不通过即显式拒绝（no-op），MUST NOT 静默降级为免费复活。
    pub(super) fn submit_revive(
        &mut self,
        hero: EntityId,
        altar: EntityId,
        altar_def: DefId,
        player: u8,
    ) {
        // 定义层类别驱动：非建筑名字符串白名单，任何被登记的 DefId 都可复活。
        if !self.defs.is_altar(altar_def) {
            return;
        }
        // 祭坛实体存活且归属本族。
        if !self
            .units
            .get(&altar)
            .is_some_and(|unit| unit.alive && unit.owner == player)
        {
            return;
        }
        // 英雄实体阵亡、归属本族、已登记死亡，且不在复活队列（不重复扣费）。
        let Some(unit) = self.units.get(&hero) else {
            return;
        };
        if unit.alive || unit.owner != player || unit.gameplay.hero.is_none() {
            return;
        }
        if self.revive.queue.contains_key(&hero) || !self.revive.deaths.contains_key(&hero) {
            return;
        }
        let level = self
            .revive
            .deaths
            .get(&hero)
            .and_then(|record| record.gameplay.hero.map(|state| state.level))
            .unwrap_or(1);
        let cost = self.defs.revive_cost(level);
        {
            let economy = self.gameplay.players.entry(player).or_default();
            // 资源不足显式拒绝：不改变任何权威状态，不免费复活。
            if economy.gold < cost.gold || economy.lumber < cost.lumber {
                return;
            }
            // 人口真值缺列（`supply_cap <= 0`，开局导出表无 `fmade`
            // 提供人口真值、属 `[待核]` 参考缺口）时与 `enqueue_production` /
            // `BuildBudget::can_afford` 同口径显式中性放行，注入真值使
            // `supply_cap > 0` 后严格检查，不冻结编译期常量（ADR 0004）。
            if economy.supply_cap > 0
                && economy.supply_used.saturating_add(cost.food) > economy.supply_cap
            {
                return;
            }
            // 冻结扣费：确定性扣减，退款以 charges 登记为精确逆运算依据。
            economy.gold -= cost.gold;
            economy.lumber -= cost.lumber;
        }
        self.revive.charges.insert(
            hero,
            ReviveCharge {
                owner: player,
                gold: cost.gold,
                lumber: cost.lumber,
            },
        );
        let frames = cost.frames.max(1);
        self.revive.queue.insert(
            hero,
            ReviveQueueItem {
                hero,
                altar,
                altar_def,
                owner: player,
                remaining_frames: frames,
                total_frames: frames,
                gold: cost.gold,
                lumber: cost.lumber,
            },
        );
    }

    /// 取消复活队列项并事务性退款（同源归属校验）。
    pub(super) fn cancel_revive(&mut self, hero: EntityId, player: u8) {
        let owner_matches = self
            .revive
            .queue
            .get(&hero)
            .is_some_and(|item| item.owner == player);
        if owner_matches {
            self.refund_revive(hero);
        }
    }

    /// 队列效果执行链（与费用提交事务分离）：按稳定 `EntityId` 顺序递减剩余
    /// 帧数；祭坛被毁 / 对局失败 / 登记丢失则事务性退款；到 0 恢复本体。
    pub(super) fn advance_revive_queue(&mut self, frame: Frame) {
        let ids: Vec<EntityId> = self.revive.queue.keys().copied().collect();
        for hero in ids {
            let Some(item) = self.revive.queue.get(&hero).cloned() else {
                continue;
            };
            let altar_ok = self
                .units
                .get(&item.altar)
                .is_some_and(|unit| unit.alive && unit.owner == item.owner);
            let player_active = self
                .gameplay
                .players
                .get(&item.owner)
                .map(|economy| economy.active)
                .unwrap_or(true);
            let registered = self.revive.deaths.contains_key(&hero)
                && self.units.get(&hero).is_some_and(|unit| !unit.alive);
            if !altar_ok || !registered || !player_active || self.gameplay.victory.resolved {
                self.refund_revive(hero);
                continue;
            }
            let remaining = item.remaining_frames.saturating_sub(1);
            if remaining == 0 {
                self.complete_revive(hero, &item, frame);
            } else if let Some(queue_item) = self.revive.queue.get_mut(&hero) {
                queue_item.remaining_frames = remaining;
            }
        }
    }

    /// 复活完成：恢复同一个英雄实体（同一 `EntityId`），MUST NOT `spawn()`
    /// 新实体、MUST NOT 得到 `hero=None` 空背包。等级 / 经验 / 技能登记
    /// 来自死亡登记快照，六格定长实例背包由 `ItemShopState.death_bags`
    /// 按实例 `EntityId` 逐项恢复（含剩余充能 / 冷却，R6.3 / R7.5）；
    /// 按冻结常量恢复生命 / 法力，改到祭坛位置。
    pub(super) fn complete_revive(&mut self, hero: EntityId, item: &ReviveQueueItem, frame: Frame) {
        let Some(death) = self.revive.deaths.remove(&hero) else {
            return;
        };
        self.revive.queue.remove(&hero);
        // 费用已消耗：移除扣费登记，不退款、不重复扣费。
        self.revive.charges.remove(&hero);
        let Some((altar_x, altar_y)) = self.units.get(&item.altar).map(|unit| (unit.x, unit.y))
        else {
            return;
        };
        let constants = *self.defs.revive_constants();
        let Some(unit) = self.units.get_mut(&hero) else {
            return;
        };
        unit.alive = true;
        unit.hp = restore_by_percent(death.max_hp, constants.hp_restore_percent);
        // 逐项恢复：hero.level / hero.xp、cooldowns（技能登记）、Buff 等。
        unit.gameplay = death.gameplay;
        unit.gameplay.mana =
            restore_by_percent(unit.gameplay.max_mana, constants.mana_restore_percent);
        // P8.5d：六格实例背包按实例 EntityId 逐项恢复，MUST NOT 回退为
        // `bag: Vec<DefId>` 的 DefId 序列；实例 holder / slot 同步回填。
        if let Some(bag) = self.item_shop.death_bags.remove(&hero) {
            for (slot, slot_instance) in bag.slots.iter().enumerate() {
                if let Some(instance_id) = slot_instance {
                    if let Some(instance) = self.creep_camps.item_instances.get_mut(instance_id) {
                        instance.holder = Some(hero);
                        instance.slot = Some(slot as u8);
                    }
                }
            }
            self.item_shop.bags.insert(hero, bag);
        }
        unit.x = altar_x;
        unit.y = altar_y;
        // 沿用阵亡时的订单 / 路径清理语义，不删实体、不判负。
        unit.order = Order::Idle;
        unit.pending.clear();
        unit.goal = None;
        unit.path.clear();
        unit.path_index = 0;
        unit.blocked_frames = 0;
        unit.group = 0;
        self.push_event(frame, hero, EventKind::Revived);
    }

    // -----------------------------------------------------------------------
    // P18 / R6.3 酒馆买活（祭坛复活与买活参数 / 命令分离，D1 / G4）
    // -----------------------------------------------------------------------

    /// 酒馆买活即时结算（与祭坛 `submit_revive` / `complete_revive` 分离）。
    ///
    /// 费用 / 时间读独立的 `BuybackConstants`「基数 + 等级系数 → 绝对上限」
    /// 公式（`i128` 中间量、整数截断、无浮点、上限处不越界无负值），
    /// MUST NOT 串用祭坛 `ReviveConstants` 的费用或 100% 恢复百分比；
    /// 买活英雄以半血无蓝入场，祭坛复活不受该参数影响（R6.3 / R9.3）。
    /// 校验失败显式拒单（no-op），不改变任何权威状态、不静默免费复活。
    pub(super) fn submit_buyback(
        &mut self,
        hero: EntityId,
        tavern: EntityId,
        player: u8,
        frame: Frame,
    ) {
        // 酒馆实体存活即可（可为中立建筑，合成占位不引入酒馆名 / rawcode
        // 白名单；R1.2 数据驱动）。英雄归属 / 阵亡登记在下方单独校验。
        let tavern_pos = self
            .units
            .get(&tavern)
            .filter(|unit| unit.alive)
            .map(|unit| (unit.x, unit.y));
        let Some((tavern_x, tavern_y)) = tavern_pos else {
            return;
        };
        // 英雄实体阵亡、归属本族、已登记死亡，且不在祭坛复活队列。
        let hero_ok = self.units.get(&hero).is_some_and(|unit| {
            !unit.alive && unit.owner == player && unit.gameplay.hero.is_some()
        });
        if !hero_ok
            || self.revive.queue.contains_key(&hero)
            || !self.revive.deaths.contains_key(&hero)
        {
            return;
        }
        let level = self
            .revive
            .deaths
            .get(&hero)
            .and_then(|record| record.gameplay.hero.map(|state| state.level))
            .unwrap_or(1);
        // 买活费用 / 时间 / 半血无蓝参数取自冻结定义注入值（未注入回落
        // SYNTHETIC_* 合成占位）；费用**真正扣费**、入场**真正按百分比设血蓝**。
        let mechanisms = self.defs.melee_mechanisms();
        let cost = mechanisms.buyback_cost(level);
        let hp_percent = mechanisms.buyback_hp_percent;
        let mana_percent = mechanisms.buyback_mana_percent;
        {
            let economy = self.gameplay.players.entry(player).or_default();
            if economy.gold < cost.gold || economy.lumber < cost.lumber {
                return;
            }
            economy.gold -= cost.gold;
            economy.lumber -= cost.lumber;
        }
        let Some(death) = self.revive.deaths.remove(&hero) else {
            return;
        };
        // 费用已消耗：清掉可能残留的祭坛扣费登记，不重复退款。
        self.revive.charges.remove(&hero);
        let Some(unit) = self.units.get_mut(&hero) else {
            return;
        };
        unit.alive = true;
        // 半血无蓝：只受独立的买活注入参数驱动（R6.3）。
        unit.hp = restore_by_percent(death.max_hp, hp_percent);
        unit.gameplay = death.gameplay;
        unit.gameplay.mana = restore_by_percent(unit.gameplay.max_mana, mana_percent);
        unit.x = tavern_x;
        unit.y = tavern_y;
        // 沿用阵亡时的订单 / 路径清理语义，不删实体、不判负。
        unit.order = Order::Idle;
        unit.pending.clear();
        unit.goal = None;
        unit.path.clear();
        unit.path_index = 0;
        unit.blocked_frames = 0;
        unit.group = 0;
        // P18：P8.5d 六格实例背包按实例 EntityId 身份恢复（同祭坛语义，
        // 与买活参数分离无关），不刷新充能 / 冷却。
        if let Some(bag) = self.item_shop.death_bags.remove(&hero) {
            for (slot, slot_instance) in bag.slots.iter().enumerate() {
                if let Some(instance_id) = slot_instance {
                    if let Some(instance) = self.creep_camps.item_instances.get_mut(instance_id) {
                        instance.holder = Some(hero);
                        instance.slot = Some(slot as u8);
                    }
                }
            }
            self.item_shop.bags.insert(hero, bag);
        }
        self.melee_mechanisms.buybacks.insert(
            hero,
            BuybackRecord {
                hp_percent,
                mana_percent,
                gold: cost.gold,
                lumber: cost.lumber,
                frames: cost.frames,
            },
        );
        self.push_event(frame, hero, EventKind::Revived);
    }

    // -----------------------------------------------------------------------
    // P8.5b 主城升级（D1 / D4 / Q2 / R-2）
    // -----------------------------------------------------------------------

    /// 玩家当前主城等级：按稳定 `EntityId` 顺序取本人存活主城实体的最高 tier，
    /// 未登记任何主城 tiers 时视为 T1。只读定义层类别 + tier 权威状态，
    /// 不查建筑名字符串 / 硬编码 DefId（R1.2 / R13.3 / D2）。
    pub(super) fn current_town_hall_tier(&self, player: u8) -> TownHallTier {
        let mut best = TownHallTier::T1;
        for (&entity, &tier) in &self.town_hall.tiers {
            if tier > best
                && self
                    .units
                    .get(&entity)
                    .is_some_and(|unit| unit.alive && unit.owner == player)
            {
                best = tier;
            }
        }
        best
    }

    /// 定义层 tier 需求链前置判据：某单位 / 科技 DefId 是否被当前主城等级解锁。
    /// 无需求登记（`None`）视为 T1 即可训练 / 研发；有需求则须当前 tier ≥ 需求。
    pub(super) fn tier_requirement_met(&self, player: u8, def_id: DefId) -> bool {
        match self.defs.tier_requirement(def_id) {
            Some(required) => self.current_town_hall_tier(player) >= required,
            None => true,
        }
    }

    /// 事务性退款：把冻结扣费登记精确回退到玩家经济，移除升级队列项与登记，
    /// 不产生半升级实体、不重复扣费。退款与扣费同样经 `PlayerEconomy` 与
    /// 三组权威状态进入哈希 / 快照（D4）。
    pub(super) fn refund_town_hall_upgrade(&mut self, town_hall: EntityId) {
        if let Some(charge) = self.town_hall.charges.remove(&town_hall) {
            let economy = self.gameplay.players.entry(charge.owner).or_default();
            economy.gold = economy.gold.saturating_add(charge.gold);
            economy.lumber = economy.lumber.saturating_add(charge.lumber);
        }
        self.town_hall.queue.remove(&town_hall);
    }

    /// 升级 / 取消升级命令面：按 `cancel` 分流两种动作（R-2 单命令参数表达）。
    /// 费用提交事务在本阶段完成，队列效果执行链在 `advance_town_hall_queue`
    /// 分离处理（主 gameplay-systems/spec.md:19）。
    pub(super) fn apply_town_hall_upgrade(
        &mut self,
        town_hall: EntityId,
        town_hall_def: DefId,
        target_tier: TownHallTier,
        cancel: bool,
        player: u8,
        frame: Frame,
    ) {
        if cancel {
            // 玩家主动取消：校验队列项归属后事务性退款并发事实事件。
            let owner_matches = self
                .town_hall
                .queue
                .get(&town_hall)
                .is_some_and(|item| item.owner == player);
            if owner_matches {
                self.refund_town_hall_upgrade(town_hall);
                self.push_event(frame, town_hall, EventKind::TownHallUpgradeCancelled);
            }
            return;
        }
        self.submit_town_hall_upgrade(town_hall, town_hall_def, target_tier, player, frame);
    }

    /// 升级费用提交事务：校验定义层主城类别、实体存活 / 归属、逐级递进、
    /// 无进行中升级、资源充足；确定性扣减 gold / lumber、冻结扣费登记并入队。
    /// 任一校验不通过即显式拒绝（no-op），MUST NOT 静默降级为免费升级。
    pub(super) fn submit_town_hall_upgrade(
        &mut self,
        town_hall: EntityId,
        town_hall_def: DefId,
        target_tier: TownHallTier,
        player: u8,
        frame: Frame,
    ) {
        // 定义层类别驱动：只查登记的类别集合，MUST NOT 用名字白名单 / 硬编码 id。
        if !self.defs.is_town_hall(town_hall_def) {
            return;
        }
        // 主城实体存活且归属本族。
        if !self
            .units
            .get(&town_hall)
            .is_some_and(|unit| unit.alive && unit.owner == player)
        {
            return;
        }
        // 无进行中升级（不重复扣费）。
        if self.town_hall.queue.contains_key(&town_hall) {
            return;
        }
        // 伞 change 第 7 项：真值注入态（`upgrade_costs` 非空）时，目标 tier
        // MUST 有冻结需求链登记的解锁项；空链 / 无解锁项显式拒单，
        // 不得把空需求链当恒 true 放行、不落部分写入（R4.1 / D2）。
        // 完全未注入真值的中性夹具沿用既有结算、逐字节不变。
        if !self.defs.upgrade_costs().is_empty()
            && !crate::ai_research_tier_rules::tier_chain_unlocks(&self.defs, target_tier)
        {
            return;
        }
        // 逐级递进：目标必须是当前登记 tier 的下一级（T1→T2→T3，禁止跳级）。
        let current = self
            .town_hall
            .tiers
            .get(&town_hall)
            .copied()
            .unwrap_or(TownHallTier::T1);
        if current.successor() != Some(target_tier) {
            return;
        }
        let Some(cost) = self.defs.town_hall_constants().cost(target_tier) else {
            return;
        };
        // 资源不足显式拒绝：先用只读 get 校验，绝不 `entry().or_default()`
        // 隐式创建玩家记录，确保「显式失败不产生权威状态漂移」。
        let affordable = self
            .gameplay
            .players
            .get(&player)
            .is_some_and(|economy| economy.gold >= cost.gold && economy.lumber >= cost.lumber);
        if !affordable {
            return;
        }
        {
            // 冻结扣费：确定性扣减，退款以 charges 登记为精确逆运算依据。
            let economy = self
                .gameplay
                .players
                .get_mut(&player)
                .expect("town_hall: reason=player_present_after_affordability_check");
            economy.gold -= cost.gold;
            economy.lumber -= cost.lumber;
        }
        self.town_hall.charges.insert(
            town_hall,
            TownHallUpgradeCharge {
                owner: player,
                gold: cost.gold,
                lumber: cost.lumber,
            },
        );
        let frames = cost.frames.max(1);
        self.town_hall.queue.insert(
            town_hall,
            TownHallUpgradeItem {
                town_hall,
                town_hall_def,
                owner: player,
                from_tier: current,
                target_tier,
                remaining_frames: frames,
                total_frames: frames,
                gold: cost.gold,
                lumber: cost.lumber,
            },
        );
        self.push_event(frame, town_hall, EventKind::TownHallUpgradeStarted);
    }

    /// 升级队列效果执行链（与费用提交事务分离）：按稳定 `EntityId` 顺序递减
    /// 剩余整数帧；主城被毁 / 对局失败 / 玩家失活 / 登记丢失则事务性退款；
    /// 到 0 完成 tier 递进，不生成半升级实体（D4）。
    pub(super) fn advance_town_hall_queue(&mut self, frame: Frame) {
        let ids: Vec<EntityId> = self.town_hall.queue.keys().copied().collect();
        for town_hall in ids {
            let Some(item) = self.town_hall.queue.get(&town_hall).cloned() else {
                continue;
            };
            let town_hall_ok = self
                .units
                .get(&town_hall)
                .is_some_and(|unit| unit.alive && unit.owner == item.owner);
            let player_active = self
                .gameplay
                .players
                .get(&item.owner)
                .map(|economy| economy.active)
                .unwrap_or(true);
            let charged = self.town_hall.charges.contains_key(&town_hall);
            if !town_hall_ok || !player_active || !charged || self.gameplay.victory.resolved {
                self.refund_town_hall_upgrade(town_hall);
                self.push_event(frame, town_hall, EventKind::TownHallUpgradeCancelled);
                continue;
            }
            let remaining = item.remaining_frames.saturating_sub(1);
            if remaining == 0 {
                self.complete_town_hall_upgrade(town_hall, &item, frame);
            } else if let Some(queue_item) = self.town_hall.queue.get_mut(&town_hall) {
                queue_item.remaining_frames = remaining;
            }
        }
    }

    /// 升级完成：同一主城实体的 tier 递进（MUST NOT `spawn` 新实体），
    /// 费用已消耗故移除扣费登记（不退款、不重复扣费），发完成事实事件。
    /// 解锁在同一确定性命令面立即生效（下一次 `Train` / `Research` 读新 tier）。
    pub(super) fn complete_town_hall_upgrade(
        &mut self,
        town_hall: EntityId,
        item: &TownHallUpgradeItem,
        frame: Frame,
    ) {
        self.town_hall.queue.remove(&town_hall);
        self.town_hall.charges.remove(&town_hall);
        self.town_hall.tiers.insert(town_hall, item.target_tier);
        self.push_event(frame, town_hall, EventKind::TownHallUpgradeCompleted);
    }

    /// 推进全部可保存运行态；完成项在稳定顺序下统一提交。
    /// `explicit_gatherers` 是阶段 7 已显式 `Gather` 的瞬时派生集合，
    /// 只供阶段 8 末尾的采金持续结算去重，不进权威状态 / 哈希 / 快照。
    pub(super) fn advance_gameplay_timers(
        &mut self,
        frame: Frame,
        explicit_gatherers: &BTreeSet<EntityId>,
    ) {
        let ids: Vec<EntityId> = self.units.keys().copied().collect();
        let mut finished_casts: Vec<(EntityId, DefId, EntityId)> = Vec::new();
        let mut finished_production: Vec<(EntityId, u8, DefId, bool)> = Vec::new();

        for &id in &ids {
            let Some(unit) = self.units.get_mut(&id) else {
                continue;
            };
            // 施法 / 引导完成。
            let cast_done = match unit.gameplay.cast.as_mut() {
                Some(cast) => {
                    cast.remaining_frames = cast.remaining_frames.saturating_sub(1);
                    (cast.remaining_frames == 0).then_some((cast.ability, cast.target))
                }
                None => None,
            };
            if let Some((ability, target)) = cast_done {
                unit.gameplay.cast = None;
                finished_casts.push((id, ability, target));
            }
            // 冷却递减。
            let cooldowns: Vec<DefId> = unit.gameplay.cooldowns.keys().copied().collect();
            for ability in cooldowns {
                let expired = unit
                    .gameplay
                    .cooldowns
                    .get_mut(&ability)
                    .is_some_and(|remaining| {
                        *remaining = remaining.saturating_sub(1);
                        *remaining == 0
                    });
                if expired {
                    unit.gameplay.cooldowns.remove(&ability);
                }
            }
            // Buff 到期。
            for buff in &mut unit.gameplay.buffs {
                buff.remaining = buff.remaining.saturating_sub(1);
            }
            unit.gameplay.buffs.retain(|buff| buff.remaining > 0);
            // 生产 / 建造队列。
            let owner = unit.owner;
            let mut produced = Vec::new();
            for item in &mut unit.gameplay.production {
                item.remaining_frames = item.remaining_frames.saturating_sub(1);
                if item.remaining_frames == 0 {
                    produced.push((item.unit_def, item.is_building));
                }
            }
            unit.gameplay
                .production
                .retain(|item| item.remaining_frames > 0);
            for (unit_def, is_building) in produced {
                finished_production.push((id, owner, unit_def, is_building));
            }
        }

        // 施法完成 → 效果链（统一结算，不重复扣费）。待定施法优先取
        // `pending_casts` 中的冻结目标形态，恢复快照后仍不重复施放。
        for (caster, ability, target) in finished_casts {
            let pending = self.gameplay.abilities.pending_casts.remove(&caster);
            let owner = self.units.get(&caster).map(|unit| unit.owner).unwrap_or(0);
            let context = match pending {
                Some(pending) => AbilityEffectContext {
                    caster,
                    ability: pending.ability,
                    target: pending.target,
                    player: pending.player,
                    frame: frame.value(),
                },
                None => AbilityEffectContext {
                    caster,
                    ability,
                    target: AbilityTargetKind::Entity(target),
                    player: owner,
                    frame: frame.value(),
                },
            };
            self.apply_ability_effects(context);
        }
        // 生产完成 → 生成单位（稳定 ID 顺序）。
        for (producer, owner, unit_def, is_building) in finished_production {
            self.complete_production(producer, owner, unit_def, is_building);
        }

        // 科技研究推进（按稳定玩家顺序）。
        let players: Vec<u8> = self.gameplay.players.keys().copied().collect();
        let mut completed_upgrades: Vec<(u8, DefId)> = Vec::new();
        for player in players {
            if let Some(economy) = self.gameplay.players.get_mut(&player) {
                if let Some((upgrade, remaining)) = economy.research {
                    let remaining = remaining.saturating_sub(1);
                    if remaining == 0 {
                        economy.research = None;
                        economy.upgrades.insert(upgrade, true);
                        completed_upgrades.push((player, upgrade));
                    } else {
                        economy.research = Some((upgrade, remaining));
                    }
                }
            }
        }
        for (player, upgrade) in completed_upgrades {
            self.apply_upgrade(player, upgrade);
        }

        // 波次与光环（稳定 ID 顺序）。
        let wave_ids: Vec<u32> = self.gameplay.waves.keys().copied().collect();
        for id in wave_ids {
            if let Some(wave) = self.gameplay.waves.get_mut(&id) {
                wave.remaining = wave.remaining.saturating_sub(1);
                if wave.remaining == 0 {
                    wave.remaining = wave.period;
                    wave.count = wave.count.saturating_add(1);
                }
            }
        }
        // C23：既有 `auras` 每帧消费点先按当前光环重算并广播，
        // `retain` 的剩余帧递减语义逐字节不变。
        self.broadcast_aura_buffs();
        self.gameplay.auras.retain(|_, aura| {
            aura.remaining = aura.remaining.saturating_sub(1);
            aura.remaining > 0
        });
        // C24：逐 code 分派形状派生的整数帧权威时效按稳定 `EntityId` 序
        // 每帧递减、到期移除；上游 `tick*` 只借「整数帧重算、不叠加」
        // 形状，不改 `step()` 既有阶段顺序、不新增帧阶段或独立随机源。
        self.gameplay.cast_actions.advance();
        // C26：`CastContext.wave` 预算重入的权威波前每帧消费点，追加在
        // 既有阶段 8 末尾（同一阶段、不新增帧阶段 / 独立随机源），既有
        // 波次 / 光环 / cast_actions 递减语义逐字节不变。
        self.advance_wave_fronts();
        // v31：施工占位每帧递减、完工在指定格坐标生成建筑实体；追加在
        // 既有阶段 8 末尾（同一阶段、不新增帧阶段 / 独立随机源），既有
        // 生产 / 波次 / 光环 / 波前递减语义逐字节不变。
        self.advance_building_placements();
        // v32：木材工人往返每帧递减、携木返回按冻结真值饱和入账
        // `PlayerEconomy.lumber`；追加在既有阶段 8 末尾（同一阶段、
        // 不新增帧阶段 / 独立随机源），既有施工推进语义不变。
        self.advance_lumber_harvest();
        // 采金持续结算：与 v32 采木往返对称，按稳定 `EntityId` 序对
        // `gathered > 0` 的在采工人复用既有 `gather()` 入账一次，追加在
        // 既有阶段 8 末尾（同一阶段、不新增帧阶段 / 独立随机源 / 第二个
        // `apply_gameplay`）；复用既有权威字段、不新增四处同步项。
        self.advance_gold_gathering(explicit_gatherers);
        // [取舍] v33 captain 作业推进不挂在本阶段：由 `step()` 阶段 5d
        // 的攻击汇入点推进，攻击对汇入阶段 6 的同一结算序列，避免本阶段
        // 二次调用 `resolve_attacks` 造成 `R6.4` 冷却双减与死亡通知延后。
        // 既有采木 / 施工 / 波前递减语义不变（ADR 0002）。
    }

    /// C23：以当前 `auras` 为唯一输入，每帧重算 14 类光环 Buff 广播。
    ///
    /// 派生与受益集计划交给定义层纯函数（稳定 `EntityId` 序），
    /// 本消费点只做 `Settlement` 对称结算。[取舍] 上游 `applyAuras`
    /// 每帧清 `auraKinds` / `auraPassHeld` 后重算、同 pass 不叠加，
    /// 本批用 `stat_mod` 登记 `duration_frames` 短期 Buff 后立即
    /// `revert_stat_mod` 对称回退永久 `stat_mods` 账本增量：净账本为 0、
    /// 不每帧 `saturating_add` 到永久账本，短期 Buff 由既有 `buffs`
    /// 到期递减自然清理。缺表 / 未登记 code / 合成 fixture 不派生，
    /// 逐字节回落 C22 链；C23 静态形状段不新增权威运行态字段、
    /// 不改阶段顺序（C25 深层段见 `settle_aura_deep_effects`）。
    pub(super) fn broadcast_aura_buffs(&mut self) {
        let auras: Vec<AuraState> = self.gameplay.auras.values().copied().collect();
        let derived =
            aura_broadcast_effects(&auras, &self.defs, &self.gameplay.abilities.ability_levels);
        let units: Vec<(EntityId, u8, bool)> = self
            .units
            .iter()
            .map(|(&id, unit)| (id, unit.owner, unit.alive))
            .collect();
        for (id, effect) in aura_beneficiary_plan(&derived, &units) {
            let Some(unit) = self.units.get_mut(&id) else {
                continue;
            };
            let mut vitals = Self::make_vitals(unit);
            if Settlement::stat_mod(&mut vitals, &effect) == EffectOutcome::Applied {
                Settlement::revert_stat_mod(&mut vitals, effect.amount, 0);
            }
        }
        // C25：既有每帧消费点末尾承接深层语义（同一阶段、不新增帧阶段 /
        // 独立随机源），既有广播链与 `retain` 递减语义逐字节不变。
        self.settle_aura_deep_effects();
    }

    /// 生产完成 → 生成单位（稳定 ID 顺序）。v31 起建筑产物走同一施工
    /// 占位 / 指定格坐标口径，MUST NOT 再堆在生产者坐标。
    pub(super) fn complete_production(
        &mut self,
        producer: EntityId,
        owner: u8,
        unit_def: DefId,
        is_building: bool,
    ) {
        let (x, y) = if is_building {
            let Some(cell) = self.complete_building_cell(producer, unit_def) else {
                return;
            };
            self.world.cell_center(GridCell::new(cell.0, cell.1))
        } else {
            self.units
                .get(&producer)
                .map(|unit| (unit.x, unit.y))
                .unwrap_or((SimFixed::ZERO, SimFixed::ZERO))
        };
        self.spawn_produced_unit(owner, unit_def, x, y, is_building);
    }

    pub(super) fn apply_upgrade(&mut self, player: u8, upgrade: DefId) {
        let Some(def) = self.defs.upgrades().get(&upgrade).copied() else {
            return;
        };
        let ids: Vec<EntityId> = self.units.keys().copied().collect();
        for id in ids {
            let Some(unit) = self.units.get_mut(&id) else {
                continue;
            };
            if unit.owner != player || !unit.alive {
                continue;
            }
            // 属性修正统一走结算服务，不直接改权威字段。
            Settlement::apply_stat_mod(&mut Self::make_vitals(unit), def.damage_mod, def.hp_mod);
        }
    }

    /// 胜负在既定帧阶段按稳定顺序只结算一次。
    pub(super) fn resolve_victory(&mut self, frame: Frame) {
        if self.gameplay.victory.resolved || self.gameplay.players.len() < 2 {
            return;
        }
        let active: Vec<u8> = self
            .gameplay
            .players
            .iter()
            .filter(|(_, economy)| economy.active)
            .map(|(player, _)| *player)
            .collect();
        // 房间队伍归属冻结常量：按阵营归并活跃玩家（同队共享胜负）。
        // 默认独立阵营时阵营数 == 活跃玩家数，既有判胜行为逐字节不变。
        let mechanisms = self.defs.melee_mechanisms();
        let mut alliances: BTreeMap<u16, usize> = BTreeMap::new();
        for &player in &active {
            *alliances
                .entry(mechanisms.alliance_key(player))
                .or_insert(0) += 1;
        }
        if alliances.len() == 1 {
            self.gameplay.victory = VictoryState {
                resolved: true,
                winner: Some(active[0]),
                resolved_frame: frame.value(),
            };
            return;
        }
        // R11.1：开关开启后按「摧毁对手全部建筑」判胜（默认关闭、既有
        // 「仅剩一个活跃玩家」判胜行为逐字节不变）。按稳定玩家序统计
        // 存活建筑（运行时权威 `speed == 0` 实体，`Spawn` 与
        // `complete_production` 同源）；无建筑玩家被淘汰，恰有一名玩家
        // 仍有建筑时判其胜（R11.4 只结算一次、稳定顺序）。
        if !self
            .defs
            .melee_mechanisms()
            .combat
            .victory_requires_buildings
        {
            return;
        }
        // 按阵营统计存活建筑（同队共享建筑存活，R11.1 / R11.4），
        // 默认独立阵营时与既有按玩家统计逐字节一致。
        let mut building_counts: BTreeMap<u16, usize> = BTreeMap::new();
        for &key in alliances.keys() {
            building_counts.insert(key, 0);
        }
        for unit in self.units.values() {
            if unit.alive && unit.speed.raw() == 0 {
                if let Some(count) = building_counts.get_mut(&mechanisms.alliance_key(unit.owner)) {
                    *count = count.saturating_add(1);
                }
            }
        }
        let survivors: Vec<u16> = building_counts
            .iter()
            .filter_map(|(&key, &count)| (count > 0).then_some(key))
            .collect();
        let eliminated = alliances.len().saturating_sub(survivors.len());
        if eliminated > 0 && survivors.len() == 1 {
            let winner = active
                .iter()
                .copied()
                .find(|player| mechanisms.alliance_key(*player) == survivors[0]);
            self.gameplay.victory = VictoryState {
                resolved: true,
                winner,
                resolved_frame: frame.value(),
            };
        }
    }

    /// 确定性 AI（v30 多目标）：唯一入口把稳定席位序编排外置以守单文件
    /// 代码预算。目标集合只作用于各目标席的仍空闲单位，不覆盖仍有效的
    /// 玩家命令；AI 命令经与玩家相同的 `validate_gameplay_command` 校验
    /// 入口，但绝不写回命令队列，因此完整重放只注入外部命令、不会双重
    /// 执行内部 AI 命令。按稳定 `EntityId` 顺序筛选，不影响中立野怪与
    /// 既有建筑防御，保留共享决策周期 / 日程与一次主随机流，不改帧阶段
    /// （R1.1 / R12.7 / ADR 0002）。
    pub(super) fn run_ai(&mut self, frame: Frame) {
        super::multi_target_pass::run_ai_targets(self, frame);
    }

    /// 单个目标席的既有决策链（v30 由外置编排按席位序逐个调用）。
    ///
    /// 共享日程在编排处只推进一次，本方法只消费既有 JASS / 决策编排 /
    /// 中性 `Gather` / `run_ai_casting` 接缝，命令不入队、不注入重放。
    pub(super) fn run_ai_decision_chain(&mut self, frame: Frame, target: u8) {
        // M6 / D3：注入脚本时改由整数 VM 的触发器事件 / 条件 / 动作决策，
        // 仍复用本接缝的日程、同源校验与「内部命令不入队」口径；缺源脚本
        // 时落到下面既有中性回落路径，逐字节不变。
        let scripts = self.defs.jass_scripts().clone();
        if !scripts.is_empty() {
            self.run_jass_ai(frame, target, &scripts);
            return;
        }

        // 注入态决策编排（形态①，外置以守代码预算）：六张形状表稳定序
        // 产出内部命令，逐条经既有校验门；`None` 态返回 false、整条路径
        // 不存在，下面既有中性 `Gather` 回落逐字节不变（R12.7 / ADR 0002）。
        if super::decision_pass::run_decision_pass(self, frame, target) {
            return;
        }

        let ids: Vec<EntityId> = self.units.keys().copied().collect();
        // 目标过滤同样走统一结算服务。
        let alive = Settlement::filter_targets(&ids, |id| self.is_alive(id));
        let idle: Vec<EntityId> = alive
            .into_iter()
            .filter(|id| {
                self.units
                    .get(id)
                    .is_some_and(|unit| unit.order == Order::Idle && unit.owner == target)
            })
            .collect();
        for id in idle {
            let command = GameplayCommand::new(
                frame,
                target,
                0,
                GameplayCommandKind::Gather {
                    unit: id,
                    mine: EntityId::NONE,
                },
            );
            // 与 `submit_gameplay_command` 共用同一校验入口，只是不入队、不注入重放。
            if self.validate_gameplay_command(&command).is_ok() {
                self.apply_gameplay(command, frame);
            }
        }
        self.run_ai_casting(frame, target);
    }

    /// M6 只读整数世界投影：稳定 `EntityId` 序 + 既有权威运行态。
    ///
    /// 三个实体表全由 `BTreeMap` 键序派生；`rng` 只读取既有 match-owned
    /// 主 LCG 当前值，不推进、不新增第二套随机流。玩家仍有效的命令
    /// 经同一订单执行器 / 玩法命令面保留，AI 决策 MUST NOT 覆盖。
    fn jass_world_view(&self, frame: Frame, target: u8) -> JassWorldView {
        let mut idle = Vec::new();
        let mut enemies = Vec::new();
        for (&id, unit) in &self.units {
            if !unit.alive {
                continue;
            }
            if unit.owner == target {
                if unit.order == Order::Idle && !self.jass_entity_reserved(id) {
                    idle.push(id.value());
                }
            } else {
                enemies.push(id.value());
            }
        }
        let tasks = &self.gameplay.ai.pending_tasks;
        JassWorldView {
            frame: frame.value(),
            rng: self.rng,
            target_player: target,
            active_players: self
                .gameplay
                .players
                .values()
                .filter(|economy| economy.active)
                .count() as u32,
            idle,
            enemies,
            creeps: self
                .creep_camps
                .creeps
                .keys()
                .map(|id| id.value())
                .collect(),
            cursor: jass_cursor(tasks),
            sequence: jass_sequence(tasks),
        }
    }

    /// 只读派生：该实体是否已被仍有效的玩家命令占用（非校验闸门）。
    fn jass_entity_reserved(&self, id: EntityId) -> bool {
        self.commands
            .pending()
            .iter()
            .any(|command| super::frame::order_executor_entity(&command.kind) == Some(id))
            || self
                .gameplay
                .commands
                .pending()
                .iter()
                .any(|command| jass_gameplay_entities(&command.kind).contains(&id))
    }

    /// M6 脚本决策：既有 `run_ai` 日程内按稳定触发序码只消费一个触发器。
    ///
    /// 事件 / 条件 / 动作三段由 `jass_evaluate_trigger` 数据驱动求值，
    /// 非法 / 无目标 / 错配原生函数显式拒单且不落任何部分写入；合法动作
    /// 只经 `validate_gameplay_command` + `apply_gameplay` 命令面真改权威
    /// 状态，内部命令不写回队列、不注入重放、不进联机 `CommandBatch`。
    /// 执行游标 / 消费序列 / 决策项登记进既有 `AiState.pending_tasks`，
    /// 兼作幂等哨兵：快照恢复后从 N+1 继续不重复消费 / 不重复执行。
    fn run_jass_ai(&mut self, frame: Frame, target: u8, scripts: &JassScriptDefinitions) {
        let view = self.jass_world_view(frame, target);
        for order in scripts.trigger_orders() {
            let key = jass_task_key(order);
            if order >= JASS_TASK_KEY_BASE || self.gameplay.ai.pending_tasks.contains_key(&key) {
                continue;
            }
            let Ok((calls, vm)) = jass_evaluate_trigger(scripts, order, &view) else {
                continue;
            };
            let mut applied = 0u32;
            for native_code in calls {
                let Ok(action) = jass_plan_action(scripts, native_code, order, &view) else {
                    continue;
                };
                let Some(kind) = jass_action_to_command(&action) else {
                    continue;
                };
                let command = GameplayCommand::new(frame, target, 0, kind);
                if self.validate_gameplay_command(&command).is_ok() {
                    self.apply_gameplay(command, frame);
                    applied = applied.saturating_add(1);
                }
            }
            if applied > 0 {
                jass_record_decision(
                    &mut self.gameplay.ai.pending_tasks,
                    order,
                    vm.cursor,
                    applied,
                );
            }
            break;
        }
    }

    /// owned 只读 VM 视图（表现层 / 诊断消费，MUST NOT 反写权威状态）。
    pub fn jass_vm_view(&self) -> JassVmView {
        jass_vm_view(self.defs.jass_scripts(), &self.gameplay.ai.pending_tasks)
    }

    /// 只读探测一个触发序码的登记 / 条件 / 动作计划，不写权威状态。
    ///
    /// 非法事件 / 条件 / 指令 / 错配原生函数 / 缺目标以
    /// `JassRejection` 显式拒单，供 CPU 判据核对「拒单不改权威状态」。
    pub fn probe_jass_trigger(&self, order: u32) -> Result<JassActionPlan, JassRejection> {
        // v30：只读投影按稳定席位序取首个目标；权威决策编排仍迭代全集合。
        let Some(target) = self.gameplay.ai.ai_target() else {
            return Err(JassRejection::MissingTrigger);
        };
        let view = self.jass_world_view(self.clock.current(), target);
        let scripts = self.defs.jass_scripts();
        let (calls, vm) = jass_evaluate_trigger(scripts, order, &view)?;
        let code = *calls.first().ok_or(JassRejection::NoTarget)?;
        let action = jass_plan_action(scripts, code, order, &view)?;
        Ok(JassActionPlan {
            order,
            behavior: action.behavior,
            argument: action.argument,
            operand: action.operand,
            entity: action.entity,
            target: action.target,
            cursor: vm.cursor,
            sequence: jass_sequence(&self.gameplay.ai.pending_tasks),
            calls,
        })
    }

    // -----------------------------------------------------------------------
    // P8.5c 野怪营地与掉落（Q1 / Q6 / Q7 / D1–D4 / R8.1–R8.6）
    // -----------------------------------------------------------------------

    /// 只读 owned 拷贝：野怪营地与掉落的全部权威状态（ADR 0002 §5）。
    /// 表现层可由本视图 + 事实事件 + `Snapshot.creep_camps` 派生 HUD，
    /// MUST NOT 反写。`Event` 不新增 payload 字段以免破坏下游字面量构造，
    /// `Event.entity` 携带营地 / 野怪 / 地面物品 id 供查表（Q5 / D6 / C9）。
    pub fn creep_camps(&self) -> CreepCampState {
        self.creep_camps.clone()
    }

    /// 共享结算服务的死亡通知入口（Q6 / tasks 4.2，幂等）。
    /// 同一野怪重复投递只登记一次，返回是否首次登记；使用当前整数逻辑
    /// 帧号，MUST NOT 接受外部帧号 / 墙钟 / 表现层随机源（ADR 0002 §2-4）。
    pub fn notify_creep_death(
        &mut self,
        creep: EntityId,
        killer: EntityId,
        killer_owner: u8,
    ) -> bool {
        if !self.creep_camps.creeps.contains_key(&creep) {
            return false;
        }
        if self.creep_camps.death_processed.contains(&creep)
            || self.creep_camps.pending_deaths.contains_key(&creep)
        {
            return false;
        }
        let frame = self.clock.current();
        self.creep_camps.pending_deaths.insert(
            creep,
            CreepDeathNotice {
                killer,
                killer_owner,
                frame: frame.value(),
            },
        );
        self.push_event(frame, creep, EventKind::CreepDied);
        true
    }

    /// frame-0 系统级确定性命令：按冻结 `CampScript` 装配营地与野怪（Q5 / Q7）。
    /// 同源校验：只接受 `NEUTRAL_OWNER`；冻结脚本 / 中立类别 / 掉落表数据
    /// 驱动，MUST NOT 用名字白名单或硬编码 DefId（R1.2 / R13.3 / tasks 2.3）。
    /// 野怪 MUST NOT 挂现有玩家 owner 下 spawn（R8.1 / Q7）。
    pub(super) fn seed_creep_camp(&mut self, camp: u32, script_id: u32, player: u8, frame: Frame) {
        if player != NEUTRAL_OWNER || camp == 0 || script_id == 0 {
            return;
        }
        // 幂等：重放 / 重复提交 MUST NOT 双重注入（R12.4 / tasks 6.1）。
        if self.creep_camps.camps.contains_key(&camp) {
            return;
        }
        let Some(script) = self.defs.camp_script(script_id).cloned() else {
            return;
        };
        if self.defs.drop_table(script.drop_table).is_none() {
            return;
        }
        // 定义层类别驱动：每个野怪 DefId 都必须登记为中立敌对且有单位定义。
        let mut spawn_defs = Vec::new();
        for &def_id in &script.creep_defs {
            let Some(def) = self.defs.units().get(&def_id).copied() else {
                return;
            };
            if !self.defs.is_creep(def_id) {
                return;
            }
            spawn_defs.push((def_id, def));
        }

        let mut members = BTreeSet::new();
        for (index, &(def_id, def)) in spawn_defs.iter().enumerate() {
            let (ox, oy) = FORMATION_OFFSETS[index % FORMATION_OFFSETS.len()];
            let x = SimFixed::from_raw(script.home_x.saturating_add(ox.saturating_mul(SCALE)));
            let y = SimFixed::from_raw(script.home_y.saturating_add(oy.saturating_mul(SCALE)));
            let id = self.entities.spawn();
            let mut unit = UnitState::new(
                def_id,
                x,
                y,
                NEUTRAL_OWNER,
                def.hp,
                SimFixed::from_raw(def.speed_raw),
                def.damage,
                SimFixed::from_raw(def.range_raw),
                0,
            );
            unit.gameplay.mana = def.mana;
            unit.gameplay.max_mana = def.mana;
            self.units.insert(id, unit);
            self.creep_camps.creeps.insert(
                id,
                CreepState {
                    camp,
                    def_id,
                    home_x: script.home_x,
                    home_y: script.home_y,
                    phase: LeashPhase::Idle,
                    target: None,
                },
            );
            self.creep_camps
                .neutral
                .insert(id, NeutralCategory::CreepHostile);
            members.insert(id);
            self.push_event(frame, id, EventKind::Spawned);
        }
        self.creep_camps.camps.insert(
            camp,
            CampState {
                script: script_id,
                tier: script.tier,
                home_x: script.home_x,
                home_y: script.home_y,
                members,
                cleared: false,
            },
        );
        self.push_event_raw(frame, u64::from(camp), EventKind::CreepCampSeeded);
    }

    /// 按稳定 `EntityId` 顺序找 home 锚点 `acquisitionRange` 内最近的玩家
    /// 单位（R8.1 对所有玩家敌对）。中性登记实体（其它野怪 / 地面物品）
    /// 不是目标，MUST NOT 依赖名字白名单（R1.2 / R13.3）。
    pub(super) fn nearest_creep_target(
        &self,
        creep: EntityId,
        home_x: i64,
        home_y: i64,
        range: i64,
    ) -> Option<EntityId> {
        let mut best: Option<(EntityId, i128)> = None;
        for (&id, unit) in &self.units {
            if id == creep || !unit.alive || self.creep_camps.neutral.contains_key(&id) {
                continue;
            }
            let dx = unit.x.raw().saturating_sub(home_x) as i128;
            let dy = unit.y.raw().saturating_sub(home_y) as i128;
            let distance = isqrt(dx * dx + dy * dy);
            if distance > range as i128 {
                continue;
            }
            let better = match best {
                None => true,
                Some((_, best_distance)) => distance < best_distance,
            };
            if better {
                best = Some((id, distance));
            }
        }
        best.map(|(id, _)| id)
    }

    /// 野怪 leash / 归巢 `IDLE / ENGAGED / RETURNING` 确定性重算（R8.5 / D3）。
    /// 复用既有 `Attack` 订单面（`order_attack`）与 `Move` 订单面（`assign_move`）
    /// 及 `run_ai` 每帧重算框架：内部命令不写回队列、不注入重放；
    /// `RETURNING` 途中不索敌 / 不反击，MUST NOT 无限追出营地（R8.5）。
    pub(super) fn run_creep_ai(&mut self, frame: Frame, attacks: &mut Vec<(EntityId, EntityId)>) {
        let constants = *self.defs.creep_constants();
        let period = u64::from(constants.ai_decision_period.max(1));
        // 稳定 `EntityId` 顺序重算（BTreeMap 键序，ADR 0002 §3）。
        let ids: Vec<EntityId> = self.creep_camps.creeps.keys().copied().collect();
        for id in ids {
            let Some(state) = self.creep_camps.creeps.get(&id).cloned() else {
                continue;
            };
            if !self.is_alive(id) {
                continue;
            }
            let Some((cx, cy)) = self.units.get(&id).map(|unit| (unit.x.raw(), unit.y.raw()))
            else {
                continue;
            };
            let dx = cx.saturating_sub(state.home_x) as i128;
            let dy = cy.saturating_sub(state.home_y) as i128;
            let home_distance = isqrt(dx * dx + dy * dy);

            // 决策点：与 `run_ai` 同构，只在整数帧周期重算路径，
            // 其余帧沿用既有订单，不写回命令队列、不注入重放。
            let decision = frame.value() % period == 0;
            // R8.4 夜间睡眠：开关开启后 `sleeping_creeps` 集合内野怪
            // MUST NOT 主动索敌 / 下发攻击对（默认中性关闭、既有行为逐字节
            // 不变）。集合由既有昼夜结算帧末阶段更新、AI 下一帧消费，
            // 确定性一致；归巢状态机不受影响。
            let sleeping = self
                .defs
                .melee_mechanisms()
                .combat
                .creep_sleep_blocks_attacks
                && self.faction_mechanics.sleeping_creeps.contains(&id);
            match state.phase {
                LeashPhase::Idle => {
                    let found = if sleeping {
                        None
                    } else {
                        self.nearest_creep_target(
                            id,
                            state.home_x,
                            state.home_y,
                            constants.acquisition_range_raw,
                        )
                    };
                    if let Some(target) = found {
                        if let Some(creep) = self.creep_camps.creeps.get_mut(&id) {
                            creep.phase = LeashPhase::Engaged;
                            creep.target = Some(target);
                        }
                        // 追击复用既有 `Move` 命令面，攻击复用既有
                        // `resolve_attacks` 结算面（`attacks` 队列）。
                        if decision {
                            self.chase_target(id, target);
                        }
                        attacks.push((id, target));
                        self.push_event(frame, id, EventKind::CreepEngaged);
                    }
                }
                LeashPhase::Engaged => {
                    let leash_exceeded = home_distance > constants.leash_radius_raw as i128;
                    let target_ok = state.target.is_some_and(|target| {
                        self.is_alive(target) && !self.creep_camps.neutral.contains_key(&target)
                    });
                    if leash_exceeded || !target_ok {
                        // 越界或目标失效：停止追击，切 RETURNING 归巢。
                        if let Some(creep) = self.creep_camps.creeps.get_mut(&id) {
                            creep.phase = LeashPhase::Returning;
                            creep.target = None;
                        }
                        self.assign_move(
                            id,
                            SimFixed::from_raw(state.home_x),
                            SimFixed::from_raw(state.home_y),
                            0,
                        );
                        self.push_event(frame, id, EventKind::CreepLeashReturning);
                    } else if let Some(target) = state.target {
                        // 每帧确定性重算：决策点重算追击路径，攻击对汇入
                        // 本帧同一结算序列（不新设 AI × lockstep 架构）。
                        // 睡眠野怪不追击、不下发攻击（R8.4）。
                        if !sleeping {
                            if decision {
                                self.chase_target(id, target);
                            }
                            attacks.push((id, target));
                        }
                    }
                }
                LeashPhase::Returning => {
                    // P18 R8.5：归巢判据由冻结 `[待核]` 合成常量
                    // `return_threshold_raw` / `leash_radius_raw` 驱动，
                    // 越界即 RETURNING、回 home 阈值内恢复 IDLE，
                    // MUST NOT 无限追出营地；三级状态机为权威运行态按
                    // 稳定 EntityId 顺序进哈希 / 快照 / `first_difference()`。
                    if home_distance <= constants.return_threshold_raw as i128 {
                        if let Some(creep) = self.creep_camps.creeps.get_mut(&id) {
                            creep.phase = LeashPhase::Idle;
                            creep.target = None;
                        }
                        // 归巢完成计数（按稳定 EntityId，进 P18 新增顶层
                        // 权威运行态，四处同步，供逐帧哈希 / 快照一致性验证）。
                        let count = self.melee_mechanisms.leash_returns.entry(id).or_insert(0);
                        *count = count.saturating_add(1);
                        self.stop_unit(id);
                        self.push_event(frame, id, EventKind::CreepLeashReturned);
                    } else if frame.value() % period == 0 {
                        // 归巢途中不索敌 / 不反击，只确定性重算路径。
                        self.assign_move(
                            id,
                            SimFixed::from_raw(state.home_x),
                            SimFixed::from_raw(state.home_y),
                            0,
                        );
                    }
                }
            }
        }
    }

    /// 追击：复用既有 `Move` 命令面（`assign_move`）向目标重算路径（D3）。
    pub(super) fn chase_target(&mut self, creep: EntityId, target: EntityId) {
        let Some((x, y)) = self.units.get(&target).map(|unit| (unit.x, unit.y)) else {
            return;
        };
        self.assign_move(creep, x, y, 0);
    }

    /// 共享结算服务：按稳定 `EntityId` 顺序只结算一次击杀收益与掉落
    /// （R6.1 经验 / R6.5 分摊两环节 / R8.3 金币 / R7.2 掉落 / R8.6 随机码）。
    /// 掉落随机码复用 match-owned 整数 LCG（独立事件驱动流，由 `seed` 派生），
    /// 每个互斥 set 恰好消费一次、至多掉一件；消费序列显式进权威状态
    /// （Q6 / tasks 4.1-4.3 / D2 / D4）。
    pub(super) fn settle_creep_deaths(&mut self, frame: Frame) {
        // 自动巡检：法术击杀 / 直接置死的野怪也进幂等登记（稳定 ID 顺序）。
        let creep_ids: Vec<EntityId> = self.creep_camps.creeps.keys().copied().collect();
        for id in creep_ids {
            if !self.is_alive(id)
                && !self.creep_camps.death_processed.contains(&id)
                && !self.creep_camps.pending_deaths.contains_key(&id)
            {
                let current = self.clock.current();
                self.creep_camps.pending_deaths.insert(
                    id,
                    CreepDeathNotice {
                        killer: EntityId::NONE,
                        killer_owner: NEUTRAL_OWNER,
                        frame: current.value(),
                    },
                );
                // 法术击杀 / 生命值直接归零也发同一事实事件，供只读表现层
                // 消费（以 `CreepDied` 解耦掉落服务，tasks 4.2）。
                self.push_event(frame, id, EventKind::CreepDied);
            }
        }
        // 按稳定 `EntityId` 顺序消费（BTreeMap 键序）。
        let pending: Vec<(EntityId, CreepDeathNotice)> = self
            .creep_camps
            .pending_deaths
            .iter()
            .map(|(&id, &notice)| (id, notice))
            .collect();
        for (creep, notice) in pending {
            self.settle_pending_creep_death(frame, creep, notice);
        }
        // R6.1 升级触发：整轮结算按注入阈值得到的最终档位**门控升级**，
        // 把 `HeroState.level` 抬到该档位（不降级、不跳过既有 `LevelUpHero`
        // 命令面）。按稳定 EntityId 顺序遍历，纯整数、进权威状态哈希。
        // 块三：注入 `hero_auto_level` 开启时逐档走 `apply_hero_level_up`
        // （等级 + 技能点 + R6.4 属性成长）并钳到 `hero_level_cap`；
        // 未注入（默认中性）保持既有 `level = max(tier)` 行为逐字节不变
        // （ADR 0002 / p18 既有语义）。
        let level_gates: Vec<(EntityId, u32)> = self
            .melee_mechanisms
            .hero_tiers
            .iter()
            .map(|(&hero, &tier)| (hero, tier))
            .collect();
        let (auto_level, cap) = {
            let combat = &self.defs.melee_mechanisms().combat;
            (combat.hero_auto_level, combat.hero_level_cap)
        };
        for (hero, tier) in level_gates {
            if !auto_level {
                // 既有 p18 行为：只抬等级到档位、不改技能点 / 属性 / 上限。
                if let Some(unit) = self.units.get_mut(&hero) {
                    if let Some(state) = unit.gameplay.hero.as_mut() {
                        state.level = state.level.max(tier);
                    }
                }
                continue;
            }
            let target = tier.min(cap);
            let level = self
                .units
                .get(&hero)
                .and_then(|unit| unit.gameplay.hero.map(|state| state.level))
                .unwrap_or(0);
            if level >= target {
                continue;
            }
            // 有界步进：档位由冻结阈值表派生、本身有限；再钳 64 防极端注入。
            let steps = (target - level).min(64);
            for _ in 0..steps {
                self.apply_hero_level_up(hero);
            }
        }

        // 营地全清标记（R11.5 / R12.4 重开无残留的正向判据）。
        let camp_ids: Vec<u32> = self.creep_camps.camps.keys().copied().collect();
        for camp_id in camp_ids {
            let all_dead = self
                .creep_camps
                .camps
                .get(&camp_id)
                .is_some_and(|camp| camp.members.iter().all(|id| !self.is_alive(*id)));
            if let Some(camp) = self.creep_camps.camps.get_mut(&camp_id) {
                camp.cleared = all_dead;
            }
        }
    }

    pub(super) fn settle_pending_creep_death(
        &mut self,
        frame: Frame,
        creep: EntityId,
        notice: CreepDeathNotice,
    ) {
        if self.creep_camps.death_processed.contains(&creep) {
            self.creep_camps.pending_deaths.remove(&creep);
            return;
        }
        self.creep_camps.death_processed.insert(creep);

        let Some(state) = self.creep_camps.creeps.get(&creep).cloned() else {
            self.creep_camps.pending_deaths.remove(&creep);
            return;
        };
        let Some(camp) = self.creep_camps.camps.get(&state.camp).cloned() else {
            self.creep_camps.pending_deaths.remove(&creep);
            return;
        };
        let Some(script) = self.defs.camp_script(camp.script).cloned() else {
            self.creep_camps.pending_deaths.remove(&creep);
            return;
        };
        let constants = *self.defs.creep_constants();
        let (death_x, death_y) = self
            .units
            .get(&creep)
            .map(|unit| (unit.x.raw(), unit.y.raw()))
            .unwrap_or((camp.home_x, camp.home_y));

        // R6.5 第一环节：进入分摊集合（范围 + 存活 + 己方英雄，稳定顺序）。
        let mut xp_candidates = BTreeSet::new();
        for (&id, unit) in &self.units {
            if !unit.alive || unit.owner != notice.killer_owner || unit.gameplay.hero.is_none() {
                continue;
            }
            let dx = unit.x.raw().saturating_sub(death_x) as i128;
            let dy = unit.y.raw().saturating_sub(death_y) as i128;
            if isqrt(dx * dx + dy * dy) <= constants.xp_share_radius_raw as i128 {
                xp_candidates.insert(id);
            }
        }
        // 机制常量取自冻结定义注入值（未注入回落 SYNTHETIC_* 合成占位）。
        // 克隆一份避免与后续 &mut self 的借用冲突；全为纯整数、无浮点。
        let mechanisms = self.defs.melee_mechanisms().clone();
        // R8.2 营地分级收益：按冻结营地档位缩放经验 / 金币（默认 0%
        // 中性时 `script.xp` / `script.gold` 原值逐字节不变）；缩放同时
        // 落到登记与入账两端，注入生效时确实改变权威状态（不新增字段、
        // 不改快照形状，ADR 0002）。
        let (scaled_xp, scaled_gold) =
            mechanisms
                .combat
                .tier_reward(script.tier, script.xp, script.gold);
        // P18 三类经验机制（R6.1 / R6.5）生产结算路径消费者：
        // 建筑击杀布尔开关、召唤物击杀折减因子、按英雄等级分档递减的
        // 经验因子查表（注入优先）。「集合内均分入账」的数值语义由
        // p17 锁定（`verified_mechanisms.rs`）：分档因子以集合统一因子
        // 乘入每个英雄的 share，不破坏均分、但注入首档因子非 100 时
        // 结算结果确实变化（真值参与结算而非只登记）。
        let killer_is_building = notice.killer != EntityId::NONE
            && self
                .units
                .get(&notice.killer)
                .is_some_and(|unit| unit.speed.raw() == 0);
        let killer_is_summon = notice.killer != EntityId::NONE
            && self.gameplay.abilities.summons.contains_key(&notice.killer);
        // 查漏补缺 R6.5：此前两项取编译期合成常量、本机导出真值
        // 进不来；改由 `ConstantsPatch` 注入的冻结常量读取（缺省时
        // 回落合成中性值、既有行为逐字节不变），让真值参与结算。
        let building_switch = mechanisms.combat.building_kill_xp_switch;
        let summon_factor_percent = if killer_is_summon {
            mechanisms.combat.summon_kill_xp_factor
        } else {
            100
        };
        // 「进入分摊集合」与「经验入账」两环节分离：按稳定 EntityId
        // 顺序对候选集合查等级分档递减因子（不改集合、不改均分数值）。
        let mut tier_factors = BTreeMap::new();
        for &hero in &xp_candidates {
            let level = self
                .units
                .get(&hero)
                .and_then(|unit| unit.gameplay.hero.map(|state| state.level))
                .unwrap_or(0);
            tier_factors.insert(hero, mechanisms.hero_level_xp_factor(level));
        }
        // 机制调整后经验池：先由建筑击杀布尔开关门控，再按召唤物折减
        // 因子缩放；`i128` 中间量、整数截断、无浮点（ADR 0002 §1）。
        let base_total =
            i128::from(scaled_xp.max(0)) * i128::from(constants.hero_level_xp_factor.max(0)) / 100;
        let gated_total = if building_switch == 0 && killer_is_building {
            0
        } else {
            base_total
        };
        let adjusted_xp_total = (gated_total * i128::from(summon_factor_percent.max(0)) / 100)
            .clamp(0, i128::from(i64::MAX)) as i64;

        // R6.5 第二环节：实际入账（整数分摊，不反写表现层）。
        // 2026-11-26 按 `WC3-MELEE-RULES.md §14` 核对：满级英雄参与分摊
        // （见 §15）；默认中性保持集合内统一均分入账（p17 锁定语义）。
        // 块十二：注入 `xp_settlement_gate` 后改用 `xp_settlements` 登记的
        // `adjusted_xp_total`（R6.1 建筑门控 + 召唤物折减）作入账基数；
        // 注入 `xp_per_hero_tier_factor` 后按每个英雄自身等级的
        // `tier_factors` 乘入各自 share（不再是均分）。两开关默认关闭时
        // 既有 `total` / 统一首档因子路径逐字节不变（ADR 0002）。
        let mut xp_credited = BTreeMap::new();
        let count = xp_candidates.len() as i64;
        if count > 0 {
            let total = scaled_xp.saturating_mul(constants.hero_level_xp_factor) / 100;
            let credit_base = if mechanisms.combat.xp_settlement_gate {
                adjusted_xp_total
            } else {
                total
            };
            let even_share = credit_base / count;
            for &hero in &xp_candidates {
                let factor = if mechanisms.combat.xp_per_hero_tier_factor {
                    tier_factors.get(&hero).copied().unwrap_or(100)
                } else {
                    mechanisms.hero_level_xp_factor(1)
                };
                let share = (i128::from(even_share) * i128::from(factor.max(0)) / 100)
                    .clamp(0, i128::from(i64::MAX)) as i64;
                if let Some(unit) = self.units.get_mut(&hero) {
                    if let Some(state) = unit.gameplay.hero.as_mut() {
                        state.xp = state.xp.saturating_add(share);
                    }
                }
                xp_credited.insert(hero, share);
            }
        }
        // R6.1 经验阈值分档：按注入阈值（未注入回落 SYNTHETIC_*）从入账
        // 后的累计经验确定档位，按稳定 EntityId 顺序登记。默认阈值下档位
        // 与既有 `synthetic_level_tier` 一致；注入不同阈值时档位确实变化。
        // 升级触发（把 `HeroState.level` 抬到该档位）在整轮结算结束后统一
        // 应用，避免逐野怪结算中途改等级影响 `tier_factors` 查表口径。
        for &hero in &xp_candidates {
            let tier = self
                .units
                .get(&hero)
                .and_then(|unit| {
                    unit.gameplay
                        .hero
                        .map(|state| mechanisms.level_tier(state.xp))
                })
                .unwrap_or(1);
            self.melee_mechanisms.hero_tiers.insert(hero, tier);
        }
        // 三类机制结算登记（按稳定 EntityId = 被击杀野怪，确定性幂等：
        // `death_processed` 保证每只野怪只结算一次）。
        self.melee_mechanisms.xp_settlements.insert(
            creep,
            XpSettlementRecord {
                // 查漏补缺：注入开关是 i64 域，登记记录沿用既有 u8，
                // 越界钳到 0 / 255（无效注入不产生异常分支）。
                building_switch: building_switch.clamp(0, i64::from(u8::MAX)) as u8,
                summon_factor_percent,
                tier_factors,
                adjusted_xp_total,
            },
        );

        // R8.3 金币给击杀方（MUST NOT 由表现层反写 `PlayerEconomy.gold`）。
        let gold = if notice.killer_owner == NEUTRAL_OWNER {
            0
        } else {
            scaled_gold
        };
        if gold != 0 {
            let economy = self
                .gameplay
                .players
                .entry(notice.killer_owner)
                .or_default();
            economy.gold = economy.gold.saturating_add(gold);
        }

        // R7.2 / R8.6 掉落：每个互斥 set 恰好一次随机码消费、至多一件。
        // 块十七 R8.2 掉落梯度：注入 `tier_drop_unlock_step` 开启后按冻结
        // 营地脚本的 `tier` 只取 `set_id` 稳定键序最前的 `tier × step`
        // 个互斥组，低档营地跳过高梯度组（不消费其随机码、不登记
        // `RngDraw`、不掉落）；默认 0 中性时 `tier_drop_set_limit` 返回
        // `None`、`is_some_and` 恒 false、所有 set 照常抽取，既有行为
        // 逐字节不变。数值 `[待核]`、运行时读本机合法导出数据、不入库
        // （ADR 0001 / 0004）；属颜色 / 分级掉落梯度的 `[取舍]` 近似。
        let drops = self.roll_creep_drops(frame, creep, death_x, death_y);

        self.creep_camps.kill_rewards.insert(
            creep,
            KillReward {
                creep,
                camp: state.camp,
                frame: frame.value(),
                killer: notice.killer,
                killer_owner: notice.killer_owner,
                xp_candidates,
                xp_credited,
                gold,
                drops,
            },
        );
        self.creep_camps.pending_deaths.remove(&creep);
    }

    pub(super) fn roll_creep_drops(
        &mut self,
        frame: Frame,
        creep: EntityId,
        death_x: i64,
        death_y: i64,
    ) -> Vec<EntityId> {
        let Some(state) = self.creep_camps.creeps.get(&creep).cloned() else {
            return Vec::new();
        };
        let Some(camp) = self.creep_camps.camps.get(&state.camp).cloned() else {
            return Vec::new();
        };
        let Some(script) = self.defs.camp_script(camp.script).cloned() else {
            return Vec::new();
        };
        let constants = *self.defs.creep_constants();
        let table = self.defs.drop_table(script.drop_table).cloned();
        let mechanisms = self.defs.melee_mechanisms().clone();
        let mut drops = Vec::new();
        let drop_limit = mechanisms.combat.tier_drop_set_limit(script.tier);
        if let Some(table) = table {
            for (set_index, (&set_id, set)) in table.sets.iter().enumerate() {
                if drop_limit.is_some_and(|limit| set_index >= limit) {
                    break;
                }
                let total_weight = set.total_weight();
                let rng_before = self.creep_camps.rng_state;
                let rng_after = next_rng(rng_before);
                self.creep_camps.rng_state = rng_after;
                let roll = if total_weight == 0 {
                    0
                } else {
                    rng_after % total_weight
                };
                let mut picked = None;
                let mut cumulative = 0u64;
                for (&item_def, &weight) in &set.entries {
                    cumulative = cumulative.saturating_add(u64::from(weight));
                    if roll < cumulative && self.defs.is_ground_item(item_def) {
                        picked = Some(item_def);
                        break;
                    }
                }
                let seq = self.creep_camps.next_rng_seq;
                self.creep_camps.next_rng_seq = seq.saturating_add(1);
                if let Some(item_def) = picked {
                    let ground_id = self.creep_camps.next_ground_item_id;
                    self.creep_camps.next_ground_item_id = ground_id.saturating_add(1);
                    let instance = EntityId::new(ground_id).unwrap_or(EntityId::NONE);
                    let effect = table.effects.get(&item_def).copied().unwrap_or(EffectDef {
                        kind: EffectKind::BuffStat,
                        amount: 0,
                        duration_frames: 0,
                    });
                    self.creep_camps.ground_items.insert(
                        instance,
                        GroundItemState {
                            item_def,
                            camp: state.camp,
                            x: death_x,
                            y: death_y,
                            instance,
                        },
                    );
                    // R7.5：同名道具每个实例独立充能 / 冷却；R7.6：效果
                    // 走既有 `EffectDef`，MUST NOT 引入 JASS VM。
                    self.creep_camps.item_instances.insert(
                        instance,
                        ItemInstanceState {
                            item_def,
                            charges: constants.item_charges,
                            cooldown_frames: constants
                                .item_cooldown_frames
                                .saturating_add((roll % 4) as u32),
                            effect,
                            // P8.5d：掉落实例初始无主、无槽位（R1.1 / Q7）。
                            holder: None,
                            slot: None,
                            applied_damage_mod: 0,
                            applied_hp_mod: 0,
                        },
                    );
                    self.creep_camps
                        .neutral
                        .insert(instance, NeutralCategory::GroundItemOwnerless);
                    self.push_event_raw(frame, ground_id, EventKind::ItemDropped);
                    drops.push(instance);
                }
                self.creep_camps.rng_draws.insert(
                    seq,
                    RngDraw {
                        seq,
                        frame: frame.value(),
                        creep,
                        table: script.drop_table,
                        set: set_id,
                        rng_before,
                        rng_after,
                        roll,
                        picked,
                    },
                );
            }
        }
        drops
    }

    /// 物品实例共享冷却按稳定 `EntityId` 顺序逐帧推进（R7.5 独立状态）。
    /// P8.5c 起覆盖地面物品，P8.5d 起同样覆盖六格背包内的持有实例
    /// （整数帧、无 `float` / 墙钟）；地面位置永不变化（R1.4），
    /// 且地面物品不是 `EntityStore` 实体。
    pub(super) fn advance_ground_items(&mut self) {
        for instance in self.creep_camps.item_instances.values_mut() {
            instance.cooldown_frames = instance.cooldown_frames.saturating_sub(1);
        }
    }
}
