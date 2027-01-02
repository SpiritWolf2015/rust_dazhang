use super::*;
use crate::gameplay_architecture::{
    DefinitionTables, LayeredView, OrderPhase, OrderTarget, order_skeleton_phases, order_target,
};

impl RtsMatch {
    /// 构造注入冻结定义后的 `C*Data` 分层查表只读视图（单位 / 技能 / 物品 /
    /// 升级 / 玩家五张表）。只读借用 `defs`、不复制权威状态、无运行期热更新，
    /// 不构成第二状态所有者（W/CSimulation 构造注入语义的 clean-room 承接）。
    pub fn definition_tables(&self) -> DefinitionTables<'_> {
        DefinitionTables::new(&self.defs)
    }

    /// widget → unit → player 三层字段分层的 owned 只读投影。
    ///
    /// 由 `read_view()` / `capture_snapshot()` / `definition_tables()` 派生，
    /// 表现层只能消费 owned 拷贝，MUST NOT 反写权威状态（ADR 0002 §5）。
    pub fn layered_view(&self) -> LayeredView {
        let view = self.read_view();
        let snapshot = self.capture_snapshot();
        LayeredView::derive(&self.definition_tables(), &view, &snapshot)
    }

    /// 订单 / 行为状态机骨架的帧内相位序列（纯只读常量，不推进帧）。
    pub fn order_skeleton(&self) -> [OrderPhase; 5] {
        order_skeleton_phases()
    }

    /// 订单目标的只读派生（`COrder` 目标类型语义）。
    pub fn order_skeleton_target(&self, kind: &CommandKind) -> OrderTarget {
        order_target(kind)
    }

    /// 混合选中集合的 R1 可移动性过滤（定义层数据驱动，稳定 `EntityId` 顺序）。
    ///
    /// 只读派生，供输入翻译层生成 `Move` 命令；金矿 / 树木 / 主基地等
    /// 建筑与资源点 MUST NOT 出现在结果中（R1.1 / R1.2 / R1.4 / R9.1 / R13.6）。
    pub fn movable_selection(&self, selection: &[EntityId]) -> Vec<EntityId> {
        let tables = self.definition_tables();
        self.layered_view().movable_selection(&tables, selection)
    }

    /// 过滤后集合的稳定落点（与生产 `formation_slot` 同源，稳定 `EntityId` 顺序）。
    pub fn movable_landings(
        &self,
        selection: &[EntityId],
        goal: (SimFixed, SimFixed),
    ) -> Vec<(EntityId, (SimFixed, SimFixed))> {
        let tables = self.definition_tables();
        self.layered_view()
            .movable_landings(&tables, selection, goal, self.world.cell_size())
    }

    /// P11 技能系统逐帧结算：按稳定 ID 顺序递减运行态，并从本帧唯一主 LCG
    /// 后继状态派生随机消费记录。此函数不推进 `self.rng`，不新增独立随机流。
    pub(super) fn advance_ability_system(&mut self, frame: Frame, rng_before: u64, rng_after: u64) {
        // `runtime` 借 `gameplay.abilities`、`expired_units` 借 `self.units`
        // 是不同字段，解构分离借用；`RtsMatch` 仍是唯一权威写入者。
        let Self {
            defs,
            gameplay,
            units,
            ..
        } = self;
        let constants = defs.ability_system().constants;
        let runtime = &mut gameplay.abilities;

        let zone_ids: Vec<EntityId> = runtime.zones.keys().copied().collect();
        for id in zone_ids {
            let expired = runtime.zones.get_mut(&id).is_some_and(|zone| {
                zone.remaining = zone.remaining.saturating_sub(1);
                zone.remaining == 0
            });
            if expired {
                runtime.zones.remove(&id);
            }
        }

        // 块二十九 R6：召唤物寿命结束的生命周期闭环。此前 summon 到期仅
        // 从 `runtime.summons` 移除登记，召唤实体本身仍以 `alive == true`
        // 留在 `units` / `entities` 里继续移动、被索敌、被计入存活（幽灵
        // 单位缺陷）。到期时按稳定 `EntityId` 序把该实体标记为不可操作：
        // 写既有权威字段 `alive = false` 并清订单 / 路径（复用
        // `Settlement::damage` 致死与 `settle_attack_death` 清理的形状），
        // `EntityStore` 不删实体、不判负、不触发击杀收益 / 掉落 / 经验 /
        // 英雄复活 / 野怪死亡通知（自然到期不是被击杀、MUST NOT 走结算
        // 服务）。`alive` 是既有权威字段（已进状态哈希与快照），本块不
        // 新增权威字段 / 帧阶段 / proto / 快照形状 / 状态哈希参与字段，
        // 四处同步无需改动、三版本号仍 13；默认行为即闭环，既有「到期
        // 仍存活」缺陷被修正，数值 `[待核]` 无关、不入库（ADR 0001 / 0004）。
        let summon_ids: Vec<EntityId> = runtime.summons.keys().copied().collect();
        let mut expired_summon_ids: Vec<EntityId> = Vec::new();
        for id in summon_ids {
            let expired = runtime.summons.get_mut(&id).is_some_and(|summon| {
                summon.remaining = summon.remaining.saturating_sub(1);
                summon.remaining == 0
            });
            if expired {
                runtime.summons.remove(&id);
                expired_summon_ids.push(id);
            }
        }
        for id in expired_summon_ids {
            if let Some(unit) = units.get_mut(&id) {
                if unit.alive {
                    unit.alive = false;
                    unit.order = Order::Idle;
                    unit.pending.clear();
                    unit.goal = None;
                    unit.path.clear();
                    unit.path_index = 0;
                    unit.blocked_frames = 0;
                    unit.group = 0;
                }
            }
        }

        let transform_ids: Vec<EntityId> = runtime.transformations.keys().copied().collect();
        for id in transform_ids {
            let expired = runtime.transformations.get_mut(&id).is_some_and(|state| {
                state.remaining = state.remaining.saturating_sub(1);
                state.remaining == 0
            });
            if expired {
                runtime.transformations.remove(&id);
            }
        }

        // C17 D2：本循环仍是 `chains` 唯一帧钟，保持既有 `remaining`
        // 逐帧 `saturating_sub(1)` 与过期移除语义、不改四处同步。
        // 「该帧是否为一波 / 一跳」由 `ability_wave_field::is_wave_frame()`
        // 以本帧递减前的 `bounces` / `remaining` 30 Hz 整数整除关系判定，
        // 消费点在 `advance_faction_mechanics_abilities()`（本帧阶段 8f，
        // 早于本阶段 8g），两处共用同一纯函数、不新增权威字段 / 帧阶段 /
        // 独立随机源，不引 `tick(dt)` 浮点秒制（ADR 0002）。
        let chain_ids: Vec<EntityId> = runtime.chains.keys().copied().collect();
        for id in chain_ids {
            let expired = runtime.chains.get_mut(&id).is_some_and(|chain| {
                chain.remaining = chain.remaining.saturating_sub(1);
                chain.remaining == 0
            });
            if expired {
                runtime.chains.remove(&id);
            }
        }

        let proc_keys: Vec<(EntityId, DefId)> = runtime.passive_procs.keys().copied().collect();
        let mut random_requests = Vec::new();
        for key in proc_keys {
            let mut expired = false;
            let mut random = false;
            if let Some(state) = runtime.passive_procs.get_mut(&key) {
                if state.remaining != u32::MAX {
                    state.remaining = state.remaining.saturating_sub(1);
                    expired = state.remaining == 0;
                }
                random = state.random;
            }
            if expired {
                runtime.passive_procs.remove(&key);
            } else if random {
                random_requests.push(key);
            }
        }

        for (unit, ability) in random_requests {
            let has_random = defs.abilities().get(&ability).is_some_and(|def| {
                def.effects
                    .iter()
                    .any(|effect| effect.kind == EffectKind::RandomDraw)
            });
            if !has_random {
                continue;
            }
            let seq = runtime.next_rng_seq;
            let mixed = mix_ability_rng(rng_after, constants.rng_mix_salt, seq, ability);
            let roll = mixed % constants.proc_modulus.max(1);
            runtime.rng_draws.insert(
                seq,
                AbilityRngDraw {
                    seq,
                    frame: frame.value(),
                    unit,
                    ability,
                    rng_before,
                    rng_after,
                    roll,
                    behavior: BehaviorKind::RandomDraw,
                },
            );
            runtime.next_rng_seq = seq.saturating_add(1);
        }
    }

    pub fn read_view(&self) -> WorldView {
        let units = &self.units;
        WorldView {
            tick: self.clock.current().value(),
            rng: self.rng,
            entities: self
                .entities
                .iter()
                .map(|id| {
                    let unit = units.get(&id).expect("every live entity has state");
                    EntityView {
                        id: id.value(),
                        x: unit.x.raw(),
                        y: unit.y.raw(),
                        facing: unit.facing.raw(),
                        speed: unit.speed.raw(),
                        hp: unit.hp,
                        owner: unit.owner,
                        alive: unit.alive,
                        has_target: unit.goal.is_some(),
                    }
                })
                .collect(),
        }
    }

    pub fn drain_events(&mut self) -> Vec<Event> {
        // 事件序号在取出后刻意不重置。
        std::mem::take(&mut self.events)
    }

    pub fn compute_state_hash(&self) -> u64 {
        let mut hasher = StateHasher::new();
        hasher.write_u64(self.clock.current().value());
        hasher.write_u64(self.rng);
        hasher.write_u64(self.entities.next_id());
        hasher.write_u64(self.commands.next_arrival());
        hasher.write_u64(self.next_event_seq);
        hasher.write_u64(self.config.seed);
        hasher.write_u64(self.config.content_hash);
        hasher.write_u32(self.config.logic_fps);
        hasher.write_u64(self.world.identity());

        let units = &self.units;
        hasher.write_u64(self.entities.len() as u64);
        // C25：新增单位侧权威字段（BuffInstance 两旗标 / StatMods.aura_deep
        // 九类账本 / weapon_ranged）经 `hash_unit` → `UnitGameplayState::hash`
        // 显式小端编码进同一条 FNV-1a 链；光环侧三字段经
        // `self.gameplay.hash` 的 `auras` 段进入（ADR 0002 四处同步）。
        for id in self.entities.iter() {
            hasher.write_u64(id.value());
            hash_unit(
                &mut hasher,
                units.get(&id).expect("every live entity has state"),
            );
        }

        hasher.write_u64(self.obstacles.len() as u64);
        for (&id, area) in &self.obstacles {
            hasher.write_u64(id);
            hasher.write_i64(area.x as i64);
            hasher.write_i64(area.y as i64);
            hasher.write_i64(area.w as i64);
            hasher.write_i64(area.h as i64);
        }

        hasher.write_u64(self.group_plans.len() as u64);
        for (&group, plan) in &self.group_plans {
            hasher.write_u32(group);
            hasher.write_i64(plan.goal.0.raw());
            hasher.write_i64(plan.goal.1.raw());
            hasher.write_u64(plan.members.len() as u64);
            for id in &plan.members {
                hasher.write_u64(id.value());
            }
            hasher.write_u64(plan.slots.len() as u64);
            for &(x, y) in &plan.slots {
                hasher.write_i64(x.raw());
                hasher.write_i64(y.raw());
            }
            hasher.write_u64(plan.progress as u64);
        }

        hasher.write_u64(self.commands.pending().len() as u64);
        for command in self.commands.pending() {
            hash_command(&mut hasher, command);
        }
        // P5：冻结定义的内容哈希与全部玩法运行态进入权威状态哈希。
        // P11：技能系统全部权威运行态经 WorldGameplayState::hash 进入；
        // P13：顺延项全量技能系统七字段也由 WorldGameplayState::hash
        // 接入同一条 FNV-1a 链，定义层技能常量仍只以内容哈希身份出现。
        hasher.write_u64(self.defs.content_hash());
        // v30：AI 目标集合（显式长度 + BTreeSet 稳定席位序）、日程、周期
        // 与待处理状态经本容器进入同一条 FNV-1a 链，字段顺序与
        // AiState::first_difference 一致；漏接任一目标 MUST 在反向验证验红。
        // v31：施工占位（剩余整数帧 / 归属 / 坐标）与已完工占地由
        // WorldGameplayState::hash → BuildingPlacementState::hash 接入同一条
        // 链，漏接任一字段 MUST 在反向验证中验红。
        // v32：木材工人往返（资源点 / 携木量 / 整数帧 / 相位）与拒单
        // 计数由 LumberHarvestState::hash 接入同一条链；v35 再追加
        // `dropoff` / `carried_gold` / `is_gold` 与新往返相位编码。
        // v33：captain 编组 / 进攻 / 撤退（相位 / ladder 目标 / 阶梯码 /
        // 成员 / 归巢落点 / 整数帧 / 波次 / 撤退计数）由
        // CaptainState::hash 接入同一条链，漏接任一字段 MUST 验红。
        self.gameplay.hash(&mut hasher);
        // P8.5a：英雄复活三组权威状态（死亡登记 / 队列 / 费用）必须进入哈希。
        self.revive.hash(&mut hasher);
        // P8.5b：主城升级三组权威状态（等级 / 升级队列 / 费用登记）必须进入哈希。
        self.town_hall.hash(&mut hasher);
        // P8.5c：野怪 / 营地 / 中立归属 / 地面物品 / 实例 / 收益 /
        // 确定性随机码消费序列全部权威状态必须进入哈希（Q1 / D5）。
        self.creep_camps.hash(&mut hasher);
        // P8.5d：六格定长实例背包 / 复活死亡背包 / 事实 / 库存 / 刷新 /
        // 回城传送 / 消费序列 / 购买扣费登记全部权威状态必须进入哈希
        // （Q4 / Q7 / D1 / D5 / ADR 0002 §6）。
        self.item_shop.hash(&mut hasher);
        // P9 / Q2 / Q4：族特色机制顶层权威状态（腐地 / 尸体 / 金矿 /
        // 古树 / 昼夜相位 / 隐身目标判定 / 月亮井 / 缠绕金矿 / 夜间隐身
        // + Q4 全量结算态）必须进入哈希；全落 BTreeMap / BTreeSet、
        // 按稳定 EntityId 顺序遍历（ADR 0002 §6 / CODEBUDDY.md §5）。
        self.faction_mechanics.hash(&mut hasher);
        // P18：全量 Melee 机制顶层权威运行态（三类经验机制结算 / 阈值分档 /
        // 克制矩阵查表 / 买活 / 回购 / leash 归巢计数）必须进入哈希；
        // 六字段经 `MeleeMechanismsState::hash` 按稳定 EntityId 顺序编码，
        // 漏接任一字段 MUST 在反向验证中验红（ADR 0002 §6 / D1 / D5）。
        self.melee_mechanisms.hash(&mut hasher);
        // p26 / D1 / D2：派生身份与稳定 `EntityId` 生成顺序 MUST 进入同一
        // 条 FNV-1a 链；派生实体本身已由上面的 `hash_unit` 覆盖。漏接本段
        // 在反向验证中按「只差派生状态的两状态对照」验红。
        self.static_placement.hash(&mut hasher);
        // M2：逐实体相位 / 当前行为 / 队列长度与玩家分槽 MUST 进入同一
        // 条 FNV-1a 链；漏接任一字段在反向验证中验红（ADR 0002 §6）。
        self.order_behavior.hash(&mut hasher);
        // M3：迷雾 / 视野按玩家视角分槽的三态网格 / 当前可见集合 MUST 进入
        // 同一条 FNV-1a 链；漏接任一字段在反向验证中验红（R10.5 / ADR 0002 §6）。
        self.fog_of_war.hash(&mut hasher);
        // M4：效果组合身份 / 分派计数 / 升级链快照 MUST 进入同一条
        // FNV-1a 链；漏接任一字段在反向验证中验红（S3 / R5 / R6 / ADR 0002 §6）。
        self.ability_effect.hash(&mut hasher);
        // C26：权威波前运行态（Q47.16 几何 / 剩余额度 / 稳定 `EntityId`
        // 序 `hit` / 下一波前 ID / 嵌套重入施法态）MUST 进入同一条
        // FNV-1a 链；漏接任一字段在反向验证中验红（ADR 0002 §6）。
        self.wave_fronts.hash(&mut hasher);
        // C27：深层判据权威运行态（逐 code 记录 / Q47.16 金额 / 等级门 /
        // 有向敌我命中段 / KIND 与 ALLEGIANCE 分层结论 / 下一记录 ID）
        // MUST 进入同一条 FNV-1a 链；漏接任一字段在反向验证中验红。
        // C28：同一容器新增的联盟矩阵（grants + written）与等级门
        // 裁决 / 显式失败登记经 `DeepPredicateRuntimeState::hash` 的
        // 显式小端编码一起进入，四处同步不另立第二套持久态。
        self.deep_predicates.hash(&mut hasher);
        hasher.finish()
    }

    /// 返回首个出现差异的字段名，用于 desync 诊断。
    /// 比较顺序稳定，因此报告结果可复现。
    pub fn first_difference(&self, other: &Self) -> Option<&'static str> {
        if self.clock.current() != other.clock.current() {
            return Some("tick");
        }
        if self.rng != other.rng {
            return Some("rng");
        }
        if self.entities.next_id() != other.entities.next_id() {
            return Some("next_entity_id");
        }
        if self.commands.next_arrival() != other.commands.next_arrival() {
            return Some("next_arrival");
        }
        if self.next_event_seq != other.next_event_seq {
            return Some("next_event_seq");
        }
        if self.config.seed != other.config.seed {
            return Some("seed");
        }
        if self.config.content_hash != other.config.content_hash {
            return Some("content_hash");
        }
        if self.config.logic_fps != other.config.logic_fps {
            return Some("logic_fps");
        }
        if self.world.identity() != other.world.identity() {
            return Some("world_identity");
        }
        if self.entities.iter().collect::<Vec<_>>() != other.entities.iter().collect::<Vec<_>>() {
            return Some("entities");
        }
        for id in self.entities.iter() {
            let mine = self.units.get(&id);
            let theirs = other.units.get(&id);
            if mine == theirs {
                continue;
            }
            // C25：新增单位侧权威字段按稳定 `EntityId` 序返回独立诊断名，
            // 漏接任一字段 MUST 在反向验证中验红；其余字段回落 "units"。
            if let (Some(mine), Some(theirs)) = (mine, theirs) {
                if mine.gameplay.stat_mods.aura_deep != theirs.gameplay.stat_mods.aura_deep {
                    return Some("aura_deep_ledger");
                }
                if mine.gameplay.buffs != theirs.gameplay.buffs {
                    return Some("aura_deep_buffs");
                }
                if mine.gameplay.weapon_ranged != theirs.gameplay.weapon_ranged {
                    return Some("weapon_ranged");
                }
            }
            return Some("units");
        }
        if self.obstacles != other.obstacles {
            return Some("obstacles");
        }
        if self.group_plans != other.group_plans {
            return Some("group_plans");
        }
        if self.commands.pending() != other.commands.pending() {
            return Some("pending_commands");
        }
        if self.defs != other.defs {
            return Some("frozen_definitions");
        }
        // P11：技能系统字段由 WorldGameplayState::first_difference 按同一
        // 稳定顺序返回，漏接任一新权威字段 MUST 在反向验证中验红。
        // P13：顺延项全量技能系统七字段也经同一稳定顺序返回首个差异字段。
        // v30：AI 目标集合 / 日程 / 周期 / 待处理状态经本容器按同一稳定
        // 顺序返回独立诊断名（ai_targets 等），漏接任一字段 MUST 验红。
        // v31：building_placements / building_occupied_cells 两个独立诊断名
        // 经同一容器返回，漏接 MUST 验红。
        // v32：lumber_carried 等采木权威态独立诊断名同容器返回；
        // v35：lumber_harvest_dropoffs / lumber_carried_gold /
        // lumber_harvest_resource_kind 同容器返回。
        // v33：captain_phases 等九枚独立诊断名同容器返回。
        if let Some(field) = self.gameplay.first_difference(&other.gameplay) {
            return Some(field);
        }
        // P8.5a：三组复活权威状态按同一稳定顺序定位首个差异字段。
        if let Some(field) = self.revive.first_difference(&other.revive) {
            return Some(field);
        }
        // P8.5b：三组主城升级权威状态按同一稳定顺序定位首个差异字段。
        if let Some(field) = self.town_hall.first_difference(&other.town_hall) {
            return Some(field);
        }
        // P8.5c：野怪营地与掉落全部权威状态按同一稳定顺序定位首个差异字段。
        if let Some(field) = self.creep_camps.first_difference(&other.creep_camps) {
            return Some(field);
        }
        // P8.5d：物品 / 商店 / 回城全部权威状态按同一稳定顺序定位首个差异字段。
        if let Some(field) = self.item_shop.first_difference(&other.item_shop) {
            return Some(field);
        }
        // P9 / Q2 / Q4：族特色机制顶层权威状态按同一稳定顺序定位首个差异
        // 字段（ADR 0002 §6）。新增字段 MUST 同步接入本处 / 哈希 / 快照 /
        // 恢复（CODEBUDDY.md §5 硬门禁）。
        if let Some(field) = self
            .faction_mechanics
            .first_difference(&other.faction_mechanics)
        {
            return Some(field);
        }
        // P18：全量 Melee 机制顶层权威运行态按同一稳定顺序定位首个差异
        // 字段（六字段独立诊断名），漏接任一字段 MUST 在反向验证中验红
        // （ADR 0002 §6 / CODEBUDDY.md §5 / D1 / D5）。
        if let Some(field) = self
            .melee_mechanisms
            .first_difference(&other.melee_mechanisms)
        {
            return Some(field);
        }
        // p26 / D1 / D2：派生身份与稳定生成顺序按同一稳定顺序返回独立
        // 诊断名（`static_placement_identity` / `static_placement_entities`），
        // 漏接任一字段 MUST 在反向验证中验红（ADR 0002 §6）。
        if let Some(field) = self
            .static_placement
            .first_difference(&other.static_placement)
        {
            return Some(field);
        }
        // M2：行为状态机 / 玩家分槽 / 提交校验结论按同一稳定顺序返回
        // 独立诊断名（`order_behavior_units` / `order_behavior_slots` /
        // `order_behavior_submission_checks`）。
        if let Some(field) = self.order_behavior.first_difference(&other.order_behavior) {
            return Some(field);
        }
        // M3：迷雾分槽 / 三态网格 / 当前可见集合按同一稳定顺序返回独立
        // 诊断名（`fog_of_war_slots` / `fog_of_war_cells` /
        // `fog_of_war_visible`），漏接任一字段 MUST 在反向验证中验红。
        if let Some(field) = self.fog_of_war.first_difference(&other.fog_of_war) {
            return Some(field);
        }
        // M4：效果组合 / 分派计数 / 升级链按同一稳定顺序返回独立诊断名
        // （`ability_effect_compositions` / `ability_effect_dispatches` /
        // `ability_effect_upgrade_chain`），漏接任一字段 MUST 验红。
        if let Some(field) = self.ability_effect.first_difference(&other.ability_effect) {
            return Some(field);
        }
        // C26：权威波前运行态按同一稳定顺序返回独立诊断名
        // （`wave_fronts` / `wave_front_next_id` / `wave_front_casting`），
        // 漏接任一字段 MUST 在反向验证中验红（ADR 0002 §6）。
        if let Some(field) = self.wave_fronts.first_difference(&other.wave_fronts) {
            return Some(field);
        }
        // C27：深层判据权威运行态按同一稳定顺序返回独立诊断名
        // （`deep_predicate_records` / `deep_predicate_next_id`），
        // 漏接任一字段 MUST 在反向验证中验红（ADR 0002 §6）。
        if let Some(field) = self
            .deep_predicates
            .first_difference(&other.deep_predicates)
        {
            return Some(field);
        }
        None
    }

    pub fn capture_snapshot(&self) -> Snapshot {
        let units = &self.units;
        Snapshot {
            version: SNAPSHOT_VERSION,
            sim_version: SIM_VERSION,
            seed: self.config.seed,
            content_hash: self.config.content_hash,
            defs_hash: self.defs.content_hash(),
            logic_fps: self.config.logic_fps,
            tick: self.clock.current().value(),
            rng: self.rng,
            next_entity_id: self.entities.next_id(),
            alive_entities: self.entities.iter().map(|id| id.value()).collect(),
            positions: self
                .entities
                .iter()
                .map(|id| {
                    let unit = units.get(&id).expect("every live entity has state");
                    PositionRecord {
                        entity: id.value(),
                        // 块三十：def_id 是权威运行态，进快照（ADR 0002 §6）。
                        def_id: unit.def_id,
                        x: unit.x.raw(),
                        y: unit.y.raw(),
                        facing: unit.facing.raw(),
                        speed: unit.speed.raw(),
                        hp: unit.hp,
                        max_hp: unit.max_hp,
                        owner: unit.owner,
                        attack_damage: unit.attack_damage,
                        attack_range: unit.attack_range.raw(),
                        turn_rate: unit.turn_rate,
                        alive: unit.alive,
                        order: order_record(unit.order),
                        pending: unit
                            .pending
                            .iter()
                            .map(|order| order_record(*order))
                            .collect(),
                        goal: unit.goal.map(|(x, y)| (x.raw(), y.raw())),
                        path: unit.path.iter().map(|&(x, y)| (x.raw(), y.raw())).collect(),
                        path_index: unit.path_index as u32,
                        blocked_frames: unit.blocked_frames,
                        group: unit.group,
                        // C25：整体克隆含新增 BuffInstance 两旗标 /
                        // StatMods.aura_deep 九类账本 / weapon_ranged，
                        // 与 compute_state_hash / restore_snapshot /
                        // first_difference 四处同步（ADR 0002 §6-8）。
                        gameplay: unit.gameplay.clone(),
                    }
                })
                .collect(),
            pending_commands: self.commands.pending().to_vec(),
            next_arrival: self.commands.next_arrival(),
            next_event_seq: self.next_event_seq,
            world_identity: self.world.identity(),
            obstacles: self
                .obstacles
                .iter()
                .map(|(&id, area)| ObstacleRecord {
                    id,
                    x: area.x,
                    y: area.y,
                    w: area.w,
                    h: area.h,
                })
                .collect(),
            group_plans: self
                .group_plans
                .iter()
                .map(|(&group, plan)| GroupPlanRecord {
                    group,
                    goal: (plan.goal.0.raw(), plan.goal.1.raw()),
                    members: plan.members.iter().map(|id| id.value()).collect(),
                    slots: plan
                        .slots
                        .iter()
                        .map(|&(x, y)| (x.raw(), y.raw()))
                        .collect(),
                    progress: plan.progress as u32,
                })
                .collect(),
            defs: self.defs.clone(),
            // P11：帧 N 提交后的 Snapshot.gameplay 必须含技能权威运行态
            // （zone / 召唤 / 光环受益集 / 被动 proc / 变身 / buff 分类 /
            // 链接 / `rng_draws` / 进行中施法），恢复后从 N+1 继续。
            // v30（2027-01-01 多 AI 目标）：帧 N 提交后的完整状态 MUST 含
            // AiState 的零 / 一 / 两个有序目标、共享决策日程与待处理状态；
            // 整体 clone 与 restore_snapshot 对称，漏接第二目标 MUST 验红。
            // C25：整体 clone 含 AuraState 三解 side / Q47.16 raw 半径 /
            // 整数帧时效，四处同步（ADR 0002 §6-8）。
            // v31：帧 N 提交后的 Snapshot.gameplay MUST 含 building_placements
            // 的施工占位与已完工占地；整体 clone 与 restore_snapshot 对称，
            // 漏接任一字段 MUST 在反向验证中验红（ADR 0002 §6-8）。
            // v32：同一次整体 clone 同时含 lumber_harvest 的木材工人往返与
            // 拒单计数，恢复后逐帧哈希与销毁前一致、不重复入账。
            // v35：整体 clone 亦含金 / 木统一往返的完工主城送回点、携金量、
            // 资源类别与采集 / 送回相位，恢复后不重复扣储量或重复入账。
            // v33：同一次整体 clone 亦含 captains 的编组 / 进攻 / 撤退
            // 权威态，恢复后逐帧哈希与销毁前一致、不重复出动。
            gameplay: self.gameplay.clone(),
            revive: self.revive.clone(),
            town_hall: self.town_hall.clone(),
            // P8.5c：帧 N 提交后的完整状态必须含野怪营地与掉落权威状态
            // （含事件驱动随机流状态与消费序列，ADR 0002 §6-8 / Q6）。
            creep_camps: self.creep_camps.clone(),
            // P8.5d：帧 N 提交后的完整状态必须含六格实例背包 / 复活死亡背包 /
            // 事实 / 库存 / 刷新 / 回城传送 / 消费序列 / 购买扣费登记，
            // 恢复后从 N+1 继续不残留、不重复购买或刷新（ADR 0002 §6-8 / R11.5）。
            item_shop: self.item_shop.clone(),
            // P9 / Q2 / Q4：帧 N 提交后的完整状态 MUST 含族特色机制顶层
            // 权威状态（由 SNAPSHOT_VERSION = 11 定义的 Snapshot 顶层字段），
            // 恢复后从 N+1 继续不残留、不重复结算（ADR 0002 §6-8）。
            faction_mechanics: self.faction_mechanics.clone(),
            // P18：帧 N 提交后的完整状态 MUST 含全量 Melee 机制顶层权威
            // 运行态（六字段全落 BTreeMap 稳定序），恢复后从 N+1 继续
            // 不残留、不重复结算（ADR 0002 §6-8 / D1 / D5 / R12.4）。
            melee_mechanisms: self.melee_mechanisms.clone(),
            // P13：顶层字段与 Snapshot.gameplay.ability_roster 镜像一致，
            // 恢复时两处不一致 MUST 明确拒绝，避免半初始化权威状态。
            ability_roster: self.gameplay.ability_roster.clone(),
            // p26 / D1 / D2：帧 N 提交后的完整状态 MUST 含派生身份与
            // 稳定生成顺序，恢复后从 N+1 继续、不重复派生实体。
            static_placement: self.static_placement.clone(),
            // M2 / D1 / D3：帧 N 提交后的完整状态 MUST 含逐实体相位 /
            // 当前行为 / 队列长度与玩家分槽，恢复后从 N+1 继续。
            order_behavior: self.order_behavior.clone(),
            // M3 / D1：帧 N 提交后的完整状态 MUST 含迷雾分槽权威态，恢复后
            // 从 N+1 继续、不重复降级 / 揭示、不丢失已探索层（ADR 0002 §6-8）。
            fog_of_war: self.fog_of_war.clone(),
            // M4 / D1：帧 N 提交后的完整状态 MUST 含效果组合分派权威态，
            // 恢复后从 N+1 继续、不重复累计分派与升级链快照。
            ability_effect: self.ability_effect.clone(),
            // C26 / v27：帧 N 提交后的完整状态 MUST 含权威波前运行态，
            // 与 compute_state_hash / first_difference / restore_snapshot
            // 四处同步（ADR 0002 §6-8）。
            wave_fronts: self.wave_fronts.clone(),
            // C27 / v28：帧 N 提交后的完整状态 MUST 含深层判据权威运行态，
            // 与 compute_state_hash / first_difference / restore_snapshot
            // 四处同步（ADR 0002 §6-8）。C28 / v29：含真实联盟矩阵与
            // 等级门裁决 / 显式失败登记，逐帧哈希与恢复后一致。
            deep_predicates: self.deep_predicates.clone(),
        }
    }

    /// 从帧边界快照重建对局。历史事件不会被重放，只恢复事件序号计数器。
    /// 调用方须提供与快照身份一致的冻结世界。
    pub fn restore_snapshot(
        snapshot: Snapshot,
        world: StaticWorld,
        expected_content_hash: u64,
    ) -> Result<Self, SnapshotError> {
        if snapshot.version != SNAPSHOT_VERSION {
            return Err(SnapshotError::UnsupportedVersion {
                found: snapshot.version,
            });
        }
        if snapshot.sim_version != SIM_VERSION {
            return Err(SnapshotError::SimVersionMismatch {
                found: snapshot.sim_version,
                expected: SIM_VERSION,
            });
        }
        if snapshot.content_hash != expected_content_hash {
            return Err(SnapshotError::ContentMismatch);
        }
        // 冻结定义的内容哈希进快照头；定义被替换或篡改时明确拒绝，
        // 不产生「哈希相同而定义不同」的半初始化对局。
        if snapshot.defs_hash != snapshot.defs.content_hash() {
            return Err(SnapshotError::DefsMismatch);
        }
        if snapshot.world_identity != world.identity() {
            return Err(SnapshotError::WorldMismatch);
        }
        // P13：顶层字段与 Snapshot.gameplay 镜像 MUST 一致；任一侧漏写或
        // 被抹去都按明确错误拒绝，不静默恢复半初始化技能权威运行态。
        if snapshot.ability_roster != snapshot.gameplay.ability_roster {
            return Err(SnapshotError::AbilityRosterMismatch);
        }
        // p26 / D1 / D2：按冻结身份重算期望派生状态。只改一个身份字段、
        // 抹掉派生身份 / 生成顺序、或塞入不存在的派生实体，都在帧 0 前
        // 以 DerivedPlacementMismatch 明确拒绝，不静默回退为默认静态世界。
        let expected_derivation = StaticPlacementDerivation::expected(
            snapshot.defs_hash,
            snapshot.content_hash,
            snapshot.seed,
            snapshot.world_identity,
            snapshot.defs.static_placements().len(),
        );
        if snapshot.static_placement != expected_derivation {
            return Err(SnapshotError::DerivedPlacementMismatch);
        }

        let config = MatchConfig {
            seed: snapshot.seed,
            logic_fps: snapshot.logic_fps,
            content_hash: snapshot.content_hash,
        };
        let entities = EntityStore::restore(snapshot.next_entity_id, &snapshot.alive_entities);
        // 派生生成顺序里的每个实体 MUST 在存活集合中，否则恢复出的派生
        // 状态与实体集合互相矛盾，按同一错误显式拒绝。
        for &value in &snapshot.static_placement.entity_ids {
            let id = EntityId::new(value).ok_or(SnapshotError::DerivedPlacementMismatch)?;
            if !entities.contains(id) {
                return Err(SnapshotError::DerivedPlacementMismatch);
            }
        }

        let mut units = BTreeMap::new();
        for record in snapshot.positions {
            let id =
                EntityId::new(record.entity).ok_or(SnapshotError::UnknownEntity(record.entity))?;
            if !entities.contains(id) {
                return Err(SnapshotError::UnknownEntity(record.entity));
            }
            units.insert(
                id,
                UnitState {
                    // 块三十：def_id 从快照恢复，与 capture_snapshot 对称（ADR 0002 §6）。
                    def_id: record.def_id,
                    x: SimFixed::from_raw(record.x),
                    y: SimFixed::from_raw(record.y),
                    facing: Angle::from_raw(record.facing),
                    speed: SimFixed::from_raw(record.speed),
                    hp: record.hp,
                    max_hp: record.max_hp,
                    owner: record.owner,
                    attack_damage: record.attack_damage,
                    attack_range: SimFixed::from_raw(record.attack_range),
                    turn_rate: record.turn_rate,
                    alive: record.alive,
                    order: order_from_record(record.order),
                    pending: record
                        .pending
                        .iter()
                        .map(|order| order_from_record(*order))
                        .collect(),
                    goal: record
                        .goal
                        .map(|(x, y)| (SimFixed::from_raw(x), SimFixed::from_raw(y))),
                    path: record
                        .path
                        .iter()
                        .map(|&(x, y)| (SimFixed::from_raw(x), SimFixed::from_raw(y)))
                        .collect(),
                    path_index: record.path_index as usize,
                    blocked_frames: record.blocked_frames,
                    group: record.group,
                    // C25：从快照整体恢复单位侧新增权威字段，与快照捕获、
                    // 状态哈希、差异诊断三处共同构成四处同步（ADR 0002 §6-8）。
                    gameplay: record.gameplay.clone(),
                },
            );
        }
        if units.len() != entities.len() {
            return Err(SnapshotError::MissingMotion);
        }

        let obstacles: DynamicObstacles = snapshot
            .obstacles
            .iter()
            .map(|record| {
                (
                    record.id,
                    GridArea {
                        x: record.x,
                        y: record.y,
                        w: record.w,
                        h: record.h,
                    },
                )
            })
            .collect();
        let mut group_plans = BTreeMap::new();
        for record in &snapshot.group_plans {
            // 槽位与成员必须一一对应，进度不得越界，否则后续规划会越界访问。
            if record.slots.len() != record.members.len()
                || record.progress as usize > record.members.len()
            {
                return Err(SnapshotError::MalformedGroupPlan);
            }
            let mut members = Vec::with_capacity(record.members.len());
            for &value in &record.members {
                let id = EntityId::new(value).ok_or(SnapshotError::UnknownEntity(value))?;
                if !entities.contains(id) {
                    return Err(SnapshotError::UnknownEntity(value));
                }
                members.push(id);
            }
            group_plans.insert(
                record.group,
                GroupPlan {
                    goal: (
                        SimFixed::from_raw(record.goal.0),
                        SimFixed::from_raw(record.goal.1),
                    ),
                    members,
                    slots: record
                        .slots
                        .iter()
                        .map(|&(x, y)| (SimFixed::from_raw(x), SimFixed::from_raw(y)))
                        .collect(),
                    progress: record.progress as usize,
                },
            );
        }

        // P13：以 Snapshot 顶层字段为权威副本回填 WorldGameplayState 镜像，
        // 恢复后 compute_state_hash / first_difference / 后续逐帧推进一致。
        // v30：AiState 的有序目标集合、共享日程、周期与待处理状态从
        // Snapshot.gameplay 整体恢复，按 next_decision_frame 继续、无重复
        // 决策，恢复后两个目标都仍被 run_ai 编排（四处同步）。
        // v31：building_placements 的施工占位（含剩余整数帧）与已完工
        // 占地随同一次整体 clone 恢复，与状态哈希 / 捕获 / first_difference
        // 四处同步，恢复后逐帧哈希与销毁前一致、不重复施工或生成实体。
        // v32：lumber_harvest 的携木量 / 相位 / 剩余帧 / 目标随同一次
        // 整体 clone 恢复，恢复后不重复入账 `PlayerEconomy.lumber`。
        // v35：送回点 / 携金量 / 资源类别与采集 / 送回相位随同一次整体
        // clone 恢复，恢复后不重复扣 `gold_mine_remaining` 或重复入账。
        // v33：captains 的四态相位 / ladder 目标 / 成员 / 整数帧 / 波次
        // 随同一次整体 clone 恢复，恢复后不重复编组或结算相位。
        let mut gameplay = snapshot.gameplay.clone();
        gameplay.ability_roster = snapshot.ability_roster.clone();

        Ok(Self {
            config,
            clock: FrameClock::at(Frame::new(snapshot.tick), snapshot.logic_fps),
            entities,
            units,
            commands: CommandQueue::restore(snapshot.next_arrival, snapshot.pending_commands),
            world,
            obstacles,
            group_plans,
            rng: snapshot.rng,
            events: Vec::new(),
            next_event_seq: snapshot.next_event_seq,
            defs: snapshot.defs.clone(),
            // P11 / P13：头部校验通过后恢复完整 `WorldGameplayState`，
            // 技能权威运行态与新增七字段逐帧哈希与销毁前一致。
            // C25：`AuraState` 三新增字段随整体 clone 恢复，四处同步。
            gameplay,
            revive: snapshot.revive.clone(),
            town_hall: snapshot.town_hall.clone(),
            creep_camps: snapshot.creep_camps.clone(),
            item_shop: snapshot.item_shop.clone(),
            // P9 / Q2 / Q4：从 v11 快照恢复族特色机制顶层权威状态，
            // 逐帧哈希与销毁前一致（ADR 0002 §6-8 / Q3）。
            faction_mechanics: snapshot.faction_mechanics.clone(),
            // P18：从快照恢复全量 Melee 机制顶层权威运行态，四处同步，
            // 逐帧哈希与销毁前一致（ADR 0002 §6-8 / D1 / D3）。
            melee_mechanisms: snapshot.melee_mechanisms.clone(),
            // p26：从 v19 快照恢复派生身份与稳定生成顺序，四处同步、
            // 逐帧哈希与销毁前一致、不重复派生实体（ADR 0002 §6-8）。
            static_placement: snapshot.static_placement.clone(),
            // M2：从 v25 快照恢复逐实体相位 / 当前行为 / 队列长度与
            // 玩家分槽，四处同步、逐帧哈希与销毁前一致。
            order_behavior: snapshot.order_behavior.clone(),
            // M3：从 v25 快照恢复迷雾分槽权威态，四处同步、逐帧哈希与
            // 销毁前一致、不重复累积已探索层（ADR 0002 §6-8 / R10.5）。
            fog_of_war: snapshot.fog_of_war.clone(),
            // M4：从 v25 快照恢复效果组合分派权威态，四处同步、
            // 逐帧哈希与销毁前一致、不重复累计。
            ability_effect: snapshot.ability_effect.clone(),
            // C26 / v27：从快照恢复权威波前运行态，四处同步、逐帧哈希
            // 与销毁前一致、不跨波重置预算、不重复消费额度。
            wave_fronts: snapshot.wave_fronts.clone(),
            // C27 / v28：从快照恢复深层判据权威运行态，四处同步、逐帧
            // 哈希与销毁前一致、不重复登记判据记录。C28 / v29：真实
            // 联盟矩阵与等级门登记随同一顶层字段恢复，不重播 seed。
            deep_predicates: snapshot.deep_predicates.clone(),
        })
    }
}
