use super::*;
use crate::gameplay_architecture::{OrderExecutorCheck, OrderPhase, OrderTarget};

/// 取命令的订单执行器校验目标实体（纯派生，不含实体状态判据）。
pub(super) fn order_executor_entity(kind: &CommandKind) -> Option<EntityId> {
    match *kind {
        CommandKind::Move { entity, .. }
        | CommandKind::Stop { entity }
        | CommandKind::HoldPosition { entity }
        | CommandKind::Patrol { entity, .. }
        | CommandKind::AttackMove { entity, .. } => Some(entity),
        CommandKind::Attack { attacker, .. } => Some(attacker),
        _ => None,
    }
}

/// M2 相位 2「目标解析」的只读派生（由权威 `Order` 映射，不写状态）。
fn order_target_of(order: Order) -> OrderTarget {
    match order {
        Order::Move { x, y, .. } | Order::AttackMove { x, y, .. } => OrderTarget::Point { x, y },
        Order::Patrol {
            x,
            y,
            anchor_x,
            anchor_y,
            leg,
            ..
        } => {
            if leg {
                OrderTarget::Point { x, y }
            } else {
                OrderTarget::Point {
                    x: anchor_x,
                    y: anchor_y,
                }
            }
        }
        Order::AttackMoveEngaged { target, .. } | Order::Attack { target } => {
            OrderTarget::Widget { id: target }
        }
        Order::Idle | Order::Stop | Order::HoldPosition => OrderTarget::None,
    }
}

impl RtsMatch {
    /// R5.3 完整按 DefId：查单位权威运行态 `UnitState.def_id` → 定义层
    /// `unit_type_codes` 表命中返回真值 `(攻击类型码, 护甲类型码)`；未命中
    /// （含 `def_id == 0` / 空表）回落 `EntityId % LEGACY_TYPE_DERIVE_BASE`
    /// 稳定派生（码 0..3，命中 7×8 矩阵前 4×4 原值），保证无本机导出表时
    /// 既有寻路 / 移动 / 攻击 / 战斗效果四处结算逐字节不变（ADR 0002 / R5.3）。
    /// 真值码返回后由 `damage_ratio` / `is_flying` / `attack_mode` 各自钳到
    /// 维度内，纯整数、零文件 IO、干净环境可构造、不引入浮点。
    pub(super) fn unit_combat_codes(&self, entity: EntityId) -> (usize, usize) {
        let def_id = self.units.get(&entity).map(|unit| unit.def_id).unwrap_or(0);
        if let Some((attack, armor)) = self.defs.combat_type_codes(def_id) {
            return (attack as usize, armor as usize);
        }
        let legacy = (entity.value() % LEGACY_TYPE_DERIVE_BASE as u64) as usize;
        (legacy, legacy)
    }

    /// 用默认开放世界创建对局（无导航地图的轻量入口）。
    pub fn create(config: MatchConfig) -> Self {
        Self::create_with_world(config, StaticWorld::default())
    }

    /// 由 app 层注入冻结地图数据；`w3-core` 不读取文件、不依赖内容层。
    pub fn create_with_world(config: MatchConfig, world: StaticWorld) -> Self {
        // P8.5c：事件驱动掉落流由 `seed` 经同一整数 LCG 域分隔派生（Q6）。
        // 主流 `rng` 仍每帧恰好消耗一次（ADR 0002 §4），掉落流只在死亡
        // 事件按稳定 `EntityId` 顺序消费，流状态随快照恢复。
        let mut creep_camps = CreepCampState::default();
        creep_camps.rng_state = next_rng(config.seed ^ CREEP_RNG_SALT);
        creep_camps.next_ground_item_id = GROUND_ITEM_ID_BASE;
        // p26 / D1：默认世界入口无注入定义，派生身份仍由同一冻结输入
        // （空定义内容哈希 / content_hash / seed / 世界身份）确定；静态摆放
        // 表为空，故 `entity_ids` 为空、既有实体 / 随机流逐字节不变。
        let static_placement = StaticPlacementDerivation::expected(
            FrozenDefinitions::empty().content_hash(),
            config.content_hash,
            config.seed,
            world.identity(),
            0,
        );
        Self {
            config,
            clock: FrameClock::new(config.logic_fps),
            entities: EntityStore::new(),
            units: BTreeMap::new(),
            commands: CommandQueue::new(),
            world,
            obstacles: BTreeMap::new(),
            group_plans: BTreeMap::new(),
            rng: config.seed,
            events: Vec::new(),
            next_event_seq: 0,
            defs: FrozenDefinitions::empty(),
            gameplay: WorldGameplayState::default(),
            revive: HeroReviveState::default(),
            town_hall: TownHallUpgradeState::default(),
            creep_camps,
            item_shop: ItemShopState::default(),
            faction_mechanics: FactionMechanicsState::default(),
            // P18：机制全量顶层权威运行态以空容器初始化，重开无残留
            // （R11.5 / R12.4 / ADR 0002 §6-8）。
            melee_mechanisms: MeleeMechanismsState::default(),
            static_placement,
            // M2：逐帧行为状态机与玩家分槽以空容器初始化，联机两端一致。
            order_behavior: OrderBehaviorRuntimeState::default(),
            // M3：迷雾 / 视野分槽权威态以空容器初始化，首帧由稳定单位序建槽。
            fog_of_war: FogOfWarState::default(),
            // M4：效果组合分派态以空容器初始化，联机两端一致。
            ability_effect: EffectCompositionState::default(),
            // C26：权威波前运行态以空容器初始化，联机两端一致；
            // 缺表 / 未登记 code / 中性夹具逐字节回落 C25 链。
            wave_fronts: crate::ability_wave_budget_reentry::WaveFrontRuntimeState::default(),
            // C27：深层判据权威运行态以空容器初始化，联机两端一致；
            // 缺表 / 未登记 code / 中性夹具逐字节回落 C26 链。
            deep_predicates:
                crate::ability_deep_predicate_helpers::DeepPredicateRuntimeState::default(),
        }
    }

    /// 注入冻结内容定义；创建后不提供任何运行期热更新入口。
    pub fn create_with_definitions(
        config: MatchConfig,
        world: StaticWorld,
        defs: FrozenDefinitions,
    ) -> Self {
        let mut sim = Self::create_with_world(config, world);
        // P8.5d：商店库存初值来自冻结货架清单（权威状态初值，非定义层本身）。
        let item_shop_defs = defs.item_shop().clone();
        sim.item_shop.initialize_stock(&item_shop_defs);
        // 四族角色 / 8 类中立建筑：定义层实例段投影成权威运行态初值
        // （无主、不可移动，联机两端一致、进 defs_hash，R9.1 / R1.4 /
        // ADR 0004）。与 item_shop 初值同精神：定义层内容 → 权威运行态。
        sim.gameplay.neutral_buildings.initialize_from_definitions(
            defs.neutral_building_instances(),
            defs.neutral_building_categories(),
        );
        sim.defs = defs;
        // p26 / D1：定义层内容 → 权威运行态初值投影的自然落点。静态预放
        // 不再全量 `Spawn` 上行，改由同一冻结身份在创建时本地派生；派生
        // 实体经既有 `UnitState::new` 落地，不消耗主 LCG / 不写命令队列 /
        // 不产生历史事件，30 Hz、Q47.16 与稳定排序键一字不动。
        sim.derive_static_placements();
        // R10.2 开局相位：定义层冻结常量投影成昼夜时钟权威运行态初值
        // （与 `initialize_stock` / `initialize_from_definitions` 同精神，
        // 定义层内容 → 权威运行态初值）。默认偏移 0 派生白昼起点
        // `Day / 0 / 0`、既有行为逐字节不变；注入真值后由既有 `settle()`
        // 逐帧增量逻辑推进，首次入夜 / 夜间隐身 / 野怪睡眠 / 回血条件
        // 真正按开局相位发生。数值 `[待核]`、运行时读本机合法导出数据、
        // 不入库（ADR 0001 / 0004）。
        sim.faction_mechanics.day_night = sim.defs.faction_mechanics().opening_day_night();
        // 开局玩家经济人口初值投影（与 `initialize_stock` /
        // `initialize_from_definitions` / `day_night` 同精神：定义层冻结
        // 真值 → 权威运行态初值）。静态预放实体已由上一行之前的
        // `derive_static_placements()` 落地进 `self.units`，此处按稳定
        // `EntityId` 序把 `unit_costs` 的 `fmade` / `fused` 真值累加进
        // 既有 `PlayerEconomy.supply_cap` / `supply_used`；首次建槽时
        // `ensure_player_economy` 一并投影开局金木真值一次。无静态预放、全由
        // 帧零 `Spawn` 创建实体的路径由 `project_spawned_unit_economy` 承接。
        // 只投影一次、不每帧重算、不与完工建筑增量路径叠加，缺表时
        // 逐字节中性（ADR 0001 / 0002 / 0004 / R3.1 / R3.2）。
        sim.initialize_player_economy();
        // C28 / D1：seed-before-script 注入时序。此调用在冻结定义注入、
        // 静态摆放派生之后、对局返回（首个 `step()` / 地图脚本类比）之前，
        // 等价 `openwar3/src/game/rts.ts:2288-2293`（seed 早于脚本）与
        // `:2303-2304` 的登记形状；恢复路径只从快照取回矩阵、不重播注入。
        sim.seed_deep_alliance();
        sim
    }

    /// C28 / D1：由冻结席位段与权威单位 owner 稳定序注入有向联盟矩阵。
    ///
    /// 玩家槽位取冻结 `MeleeMechanismsConstants.player_teams` 的索引
    /// （席位 1..=2）与已派生权威单位 / 静态摆放的 owner，`BTreeSet`
    /// 去重升序；每个有序对按 `are_allies(a,b)` 写入 grants + written
    /// 位图，`(a,a)` 自身恒真承接 `alliances.ts:98-102` 的
    /// 「creeps 不互殴」，Neutral Hostile 只是普通玩家行、不设特殊分支。
    /// 全为整数 / 布尔 / 稳定键序，无闭包 / 回调表 / `f64` / 墙钟 /
    /// 独立随机源 / IO；中立槽与联盟真值不冻结进编译期常量（ADR 0004）。
    fn seed_deep_alliance(&mut self) {
        let mut slots = BTreeSet::new();
        for (index, _) in self.defs.melee_mechanisms().player_teams.iter().enumerate() {
            slots.insert(u8::try_from(index + 1).unwrap_or(u8::MAX));
        }
        for unit in self.units.values() {
            slots.insert(unit.owner);
        }
        for placement in self.defs.static_placements().values() {
            slots.insert(placement.owner);
        }
        let slots: Vec<u8> = slots.into_iter().collect();
        let mechanisms = self.defs.melee_mechanisms();
        let mut grants = Vec::with_capacity(slots.len().saturating_mul(slots.len()));
        for &a in &slots {
            for &b in &slots {
                grants.push((a, b, mechanisms.are_allies(a, b)));
            }
        }
        self.deep_predicates.alliance =
            crate::ability_deep_predicate_helpers::AllianceMatrix::seed_before_script(&grants);
    }

    /// 由冻结身份与冻结静态世界派生静态摆放实体（仅创建路径调用一次）。
    ///
    /// 输入全为整数与稳定顺序：冻结定义内容哈希、`content_hash`、seed、
    /// 世界身份与按索引排序的静态摆放登记段；`BTreeMap` 迭代顺序即稳定
    /// 来源顺序，`EntityStore::spawn` 依次给出稳定 `EntityId` 生成顺序。
    /// 生命 / 法力 / 速度 / 伤害 / 射程取冻结 `UnitDef`，格坐标经
    /// `StaticWorld::cell_center` 换算成 Q47.16 整数坐标；`owner` 与
    /// `alive` 由 `UnitState::new` 一并确立。缺定义 / 非正生命 / 生成顺序
    /// 不符以英文结构化 `reason=` 显式失败，MUST NOT 静默降级。
    fn derive_static_placements(&mut self) {
        let placements: Vec<StaticPlacement> =
            self.defs.static_placements().values().copied().collect();
        self.static_placement = StaticPlacementDerivation::expected(
            self.defs.content_hash(),
            self.config.content_hash,
            self.config.seed,
            self.world.identity(),
            placements.len(),
        );
        for (slot, placement) in placements.iter().enumerate() {
            let Some(def) = self.defs.units().get(&placement.def_id).copied() else {
                panic!(
                    "reason=static_placement_unknown_def slot={slot} def_id={}",
                    placement.def_id
                );
            };
            if def.hp <= 0 {
                panic!(
                    "reason=static_placement_invalid_hp slot={slot} def_id={} hp={}",
                    placement.def_id, def.hp
                );
            }
            let (x, y) = self
                .world
                .cell_center(GridCell::new(placement.cell_x, placement.cell_y));
            let id = self.entities.spawn();
            if self.static_placement.entity_ids.get(slot) != Some(&id.value()) {
                panic!(
                    "reason=static_placement_id_order_mismatch slot={slot} entity={}",
                    id.value()
                );
            }
            let mut unit = UnitState::new(
                placement.def_id,
                x,
                y,
                placement.owner,
                def.hp,
                SimFixed::from_raw(def.speed_raw),
                def.damage,
                SimFixed::from_raw(def.range_raw.max(0)),
                0,
            );
            unit.gameplay.mana = def.mana;
            unit.gameplay.max_mana = def.mana;
            self.insert_created_unit(id, unit);
        }
    }

    /// 静态摆放派生身份与稳定生成顺序的只读 owned 拷贝（ADR 0002 §5）。
    /// 表现层只能消费 owned 投影，MUST NOT 反写权威状态；与
    /// `compute_state_hash()` / `Snapshot.static_placement` /
    /// `first_difference()` / `restore_snapshot()` 四处同步一致。
    pub fn static_placement_state(&self) -> StaticPlacementDerivation {
        self.static_placement.clone()
    }

    /// 冻结定义的只读视图。
    pub fn definitions(&self) -> &FrozenDefinitions {
        &self.defs
    }

    /// P8.5d 物品 / 商店 / 回城权威状态的只读 owned 拷贝（只读投影）。
    pub fn item_shop_state(&self) -> ItemShopState {
        self.item_shop.clone()
    }

    /// P9 / Q2 / Q4 族特色机制权威状态的只读 owned 拷贝（只读投影）。
    /// 表现层只能消费 owned 投影，MUST NOT 反写权威状态（ADR 0002 §5）；
    /// fog 可见性由 [`Self::fog_of_war_state`] 单独投影，MUST NOT 混入
    /// 本投影（R10.5 / §0.3 T3）。
    pub fn faction_mechanics_state(&self) -> FactionMechanicsState {
        self.faction_mechanics.clone()
    }

    /// P11 技能系统权威运行态的只读 owned 拷贝（只读投影）。
    /// 表现层只能消费 owned 投影，MUST NOT 反写权威状态（ADR 0002 §5）。
    pub fn ability_system_state(&self) -> AbilitySystemState {
        self.gameplay.abilities.clone()
    }

    /// P13 顺延项全量技能系统权威运行态的只读 owned 拷贝（只读投影）。
    /// 表现层只能消费 owned 投影，MUST NOT 反写权威状态（ADR 0002 §5）；
    /// 七字段与 `compute_state_hash` / `Snapshot.ability_roster` /
    /// `first_difference()` / `restore_snapshot` 四处同步一致。
    pub fn ability_roster_state(&self) -> AbilityRosterRuntimeState {
        self.gameplay.ability_roster.clone()
    }

    /// 四族建造约束 + 8 类中立建筑权威运行态的只读 owned 拷贝。
    ///
    /// 只读投影，供表现层只读消费（R10.5），MUST NOT 反写权威状态；
    /// 与 `compute_state_hash` / `first_difference` / `Snapshot.gameplay`
    /// 四处同步（ADR 0002 §6-8 / CODEBUDDY.md §5）。
    pub fn neutral_building_state(&self) -> NeutralBuildingState {
        self.gameplay.neutral_buildings.clone()
    }

    /// P18 全量 Melee 机制顶层权威运行态的只读 owned 拷贝（只读投影）。
    /// 表现层只能消费 owned 投影，MUST NOT 反写权威状态（ADR 0002 §5）；
    /// 六字段与 `compute_state_hash` / `Snapshot.melee_mechanisms` /
    /// `first_difference()` 四处同步一致（D1 / D5）。
    pub fn melee_mechanisms_state(&self) -> MeleeMechanismsState {
        self.melee_mechanisms.clone()
    }

    pub fn config(&self) -> MatchConfig {
        self.config
    }

    /// 只读派生：返回指定玩家的权威资源快照 `(gold, supply_used)`，供
    /// 表现层 HUD 显示与 R3.2 维护费回归观测。返回值是整数拷贝、修改它
    /// 不影响模拟；不新增权威状态字段、不进状态哈希（ADR 0002）。
    pub fn player_resources(&self, player: u8) -> Option<(i64, i64)> {
        self.gameplay
            .players
            .get(&player)
            .map(|economy| (economy.gold, economy.supply_used))
    }

    /// M2 逐帧行为状态机与玩家分槽的只读 owned 投影（ADR 0002 §5）。
    ///
    /// 表现层只能消费拷贝，MUST NOT 反写权威状态；与
    /// `compute_state_hash()` / `Snapshot.order_behavior` /
    /// `first_difference()` / `restore_snapshot()` 四处同步一致。
    pub fn order_behavior_state(&self) -> OrderBehaviorRuntimeState {
        self.order_behavior.clone()
    }

    /// M3 迷雾 / 视野分槽权威态的只读 owned 投影（ADR 0002 §5 / R10.5）。
    ///
    /// 表现层只能消费拷贝，MUST NOT 反写权威状态或另立第二套网格；与
    /// `compute_state_hash()` / `Snapshot.fog_of_war` /
    /// `first_difference()` / `restore_snapshot()` 四处同步一致。
    pub fn fog_of_war_state(&self) -> FogOfWarState {
        self.fog_of_war.clone()
    }

    /// M4 效果组合 / 升级链权威态的只读 owned 投影（ADR 0002 §5）。
    ///
    /// 表现层只能消费拷贝，MUST NOT 反写权威状态；与
    /// `compute_state_hash()` / `Snapshot.ability_effect` /
    /// `first_difference()` / `restore_snapshot()` 四处同步一致。
    pub fn ability_effect_state(&self) -> EffectCompositionState {
        self.ability_effect.clone()
    }

    pub fn submit_command(&mut self, command: Command) -> Result<u64, CommandError> {
        if command.execute_frame.value() < self.clock.current().value() {
            return Err(CommandError::FrameInPast);
        }
        // M2 订单执行器归属校验（第一次，提交时）：对**当前已存在**的实体
        // 做只读资格判定，结论登记进权威 `order_behavior.submission_checks`
        // （进四处同步）；实体尚未生成则放行，由执行帧第二次校验兜底。
        // 接收 MUST NOT 等同于执行成功（R1.3 / R1.4 / R13.6 / D2）。
        if let Some(entity) = order_executor_entity(&command.kind) {
            if self.entities.contains(entity) {
                let check = self.order_executor_check(entity, command.player_id, &command.kind);
                self.order_behavior.record_submission_check(entity, check);
            }
        }
        self.commands.submit(command)
    }

    /// 玩家与 AI 命令共用的校验入口（帧窗口 + 实体合法性）。
    pub(super) fn validate_gameplay_command(
        &self,
        command: &GameplayCommand,
    ) -> Result<(), GameplayCommandError> {
        if command.execute_frame.value() < self.clock.current().value() {
            return Err(GameplayCommandError::FrameInPast);
        }
        validate_gameplay_entities(&command.kind)
    }

    /// 玩家与 AI 共用的玩法命令提交入口（与 `submit_command` 同源校验）。
    pub fn submit_gameplay_command(
        &mut self,
        command: GameplayCommand,
    ) -> Result<u64, GameplayCommandError> {
        self.validate_gameplay_command(&command)?;
        self.gameplay.commands.submit(command)
    }

    /// 完整推进一个逻辑帧；不接受调用方传入的 delta，也不读取墙钟。
    pub fn step(&mut self) {
        let frame = self.clock.current();

        // 0. M2 玩家分槽：每帧开头清空各槽的当帧工作量，槽位顺序
        //    由 BTreeMap<u8, _> 稳定保持（D3 / ADR 0002 §2-3）。
        self.order_behavior.reset_frame_work();

        // 1. 冻结本帧命令，按稳定顺序执行。
        let due = self.commands.freeze_frame(frame);
        let mut attacks = Vec::new();
        let mut group_requests: BTreeMap<u32, Vec<(EntityId, SimFixed, SimFixed)>> =
            BTreeMap::new();
        let mut obstacles_changed = false;
        for command in due {
            self.apply(
                command,
                frame,
                &mut attacks,
                &mut group_requests,
                &mut obstacles_changed,
            );
        }

        // 2. 同帧群体移动聚类，按稳定 ID 排序后进入规划队列。
        for (group, mut members) in group_requests {
            members.sort_by_key(|(id, _, _)| *id);
            self.enqueue_group(group, members);
        }

        // 3. 动态占地变化 → 在途单位确定性重规划。
        if obstacles_changed {
            self.replan_all();
        }

        // 4. 群体规划按固定工作量推进，每帧最多提交一个作业。
        self.advance_group_plans();

        // 5. 移动积分（转向 / 坡度 / 到达 / 拥堵）。
        self.advance_motions(frame);

        // 5a. P19 三命令确定性自动索敌 / 交战（R13.2 / ADR 0002 §2-3）：
        //     `HoldPosition` 原地反击、`AttackMove` 遇敌停下交战 / 目标消失
        //     恢复行军、`Patrol` 往返途中反击。稳定 EntityId 顺序、纯整数
        //     平方距离、无墙钟 / 无 f64 / 无独立随机源，产出的攻击对汇入
        //     阶段 6 的同一结算序列（不写回命令队列、不注入重放）。
        self.resolve_command_engagements(&mut attacks);

        // 5b. P8.5c 野怪 leash / 归巢 AI：复用既有 `Attack` / `Move` 命令面与
        //     `run_ai` 确定性重算框架，内部命令不写回队列、不注入重放，
        //     产出的攻击对汇入本帧同一结算序列（R8.5 / D3）。
        self.run_creep_ai(frame, &mut attacks);

        // 5c. R4.5 防御建筑自动索敌（注入开启、默认中性关闭）：`speed == 0`
        //     且有攻击力的建筑按稳定 EntityId 顺序在索敌半径内查最近敌人，
        //     产出的攻击对汇入本帧同一结算序列，复用 `resolve_attacks`
        //     统一结算射程 / 伤害 / 死亡（不新增权威字段，ADR 0002）。
        self.run_defense_ai(&mut attacks);

        // 5d. v33 captain 四态机 / 编组、进攻、撤退权威态作业推进：整数帧
        //     时钟与既有内部接缝同族于 5a–5c，产出的攻击对汇入本帧同一
        //     `attacks` 序列，由阶段 6 的 `resolve_attacks` 每帧唯一结算
        //     一次（R6.4 冷却门控不双减、野怪死亡通知不延后一帧）。
        //     MUST NOT 在阶段 8 再次推进或二次调用结算面（ADR 0002）。
        self.advance_captain_waves(frame, &mut attacks);

        // 6. 同帧攻击结算，按稳定顺序、带存活复核。
        self.resolve_attacks(frame, &attacks);

        // 6b. P8.5c 共享结算服务：按稳定 `EntityId` 顺序只结算一次击杀收益
        //     与掉落（R6.1 / R6.5 / R8.3 / R7.2 / R8.6）。
        self.settle_creep_deaths(frame);

        // 7. 冻结本帧玩法命令并执行（费用事务提交 + 效果链，统一结算）。
        let due_gameplay = self.gameplay.commands.freeze_frame(frame);
        // 采金持续结算的本帧瞬时判据：阶段 7 已显式 `Gather` 的工人由阶段 8
        // 跳过，避免同帧二次入账，从而与「每帧显式 Gather 命令」基准一致。
        // 该 `BTreeSet` 是阶段内派生、不进权威状态 / 哈希 / 快照 / 命令排序。
        let mut explicit_gatherers = BTreeSet::new();
        for command in due_gameplay {
            if let GameplayCommandKind::Gather { unit, .. } = command.kind {
                explicit_gatherers.insert(unit);
            }
            self.apply_gameplay(command, frame);
        }

        // 8. 推进玩法运行态（施法 / 引导、冷却、Buff 到期、光环 / 波次、生产 / 研究）。
        self.advance_gameplay_timers(frame, &explicit_gatherers);

        // 8b. 推进祭坛复活队列效果链（费用提交事务在阶段 7 已完成，此处仅执行
        //     剩余帧递减 / 事务性退款 / 恢复本体，两者分离见主 gameplay-systems/spec.md:19）。
        self.advance_revive_queue(frame);

        // 8c. 推进主城升级队列效果链（费用提交事务同样在阶段 7 完成，此处仅执行
        //     剩余帧递减 / 事务性退款 / tier 递进，两者分离见主 gameplay-systems/spec.md:19）。
        self.advance_town_hall_queue(frame);

        // 8d. P8.5c 地面物品实例冷却逐帧推进（R7.5 独立状态，位置不变）。
        //     P8.5d 起持有实例的共享冷却按同一整数帧推进（R7.5）。
        self.advance_ground_items();

        // 8e. P8.5d 物品 / 商店 / 回城卷轴帧阶段：购买事务提交 / 回城施法 /
        //     市场刷新，按稳定顺序执行；费用提交事务在阶段 7 已完成（D2 / D4）。
        self.advance_item_shop(frame);

        // 8f. P9 / Q4 族特色机制帧阶段：按 30 Hz 整数帧逐 tick 查表结算
        //     昼夜循环全量 / 腐地扩张 / 尸体衰减 / 金矿采集 / R10.3 回血 /
        //     隐身反隐 / 夜间隐身 / 野怪睡眠（Q2 / Q4 / ADR 0002 §2-3）。
        //     结算由冻结常量 + 整数帧 + 稳定 EntityId 顺序确定性派生，
        //     无墙钟 / 无 f64 / 无 HashMap 迭代顺序 / 无表现层独立随机源。
        //     本阶段产出的权威昼夜相位供 12b 迷雾揭示半径消费（R10.2）。
        self.advance_faction_mechanics(frame);

        // 8g. P11 技能系统帧阶段：先取本帧唯一主 LCG 后继状态，供 zone /
        //     召唤 / 光环 / proc / 变身 / 链接 / `rng_draws` 按冻结常量
        //     与稳定 EntityId 顺序结算。此处不推进 `self.rng`，阶段 11
        //     才提交唯一一次主 LCG 消费；技能随机只从该后继状态派生，
        //     MUST NOT 新增 per-skill 独立流（ADR 0002 §4）。
        let rng_before = self.rng;
        let rng_after = next_rng(rng_before);
        self.advance_ability_system(frame, rng_before, rng_after);

        // 9. 胜负判定：既定帧阶段、稳定顺序、只结算一次。
        self.resolve_victory(frame);

        // 10. 确定性 AI：每帧重算，内部命令不写回命令队列、不注入重放。
        self.run_ai(frame);

        // 11. 每帧恰好消费一次随机流；该流属于权威状态（主 LCG 主流，
        //     与事件驱动掉落流 `creep_camps.rng_state` 分离，ADR 0002 §4）。
        self.rng = rng_after;

        // 12a. M2 逐帧行为状态机：按稳定 `EntityId` 顺序每帧推进一个
        //      固定相位，行为切换只由唯一状态所有者写入；`FrameAdvance`
        //      相位与下面的 `clock.advance()` 同帧对齐（D1 / R13）。
        self.advance_order_behaviors(frame);

        // 12b. M3 迷雾 / 视野权威态：按玩家视角分槽，每帧固定工作量、稳定
        //      `EntityId` 顺序结算降级 / 揭示 / 已探索层单调累积；昼夜半径
        //      只取 8f 已结算的权威相位，不读墙钟 / 渲染帧率（R10.5 / ADR 0002）。
        self.advance_fog_of_war();

        // 12. 提交本帧。
        self.clock.advance();
    }

    /// M3 迷雾 / 视野分槽权威态的逐帧结算（唯一状态所有者调用）。
    ///
    /// 输入只取本帧权威单位运行态与权威昼夜相位：`self.units` 是
    /// `BTreeMap<EntityId, _>`，天然稳定 `EntityId` 顺序；槽位由
    /// `FogOfWarState` 的 `BTreeMap<u8, _>` 稳定键序维护。不新增帧阶段 /
    /// 排序键 / 命令变体，不扩展 `WorldView` / `EntityView`（D1 / D4）。
    fn advance_fog_of_war(&mut self) {
        let units: Vec<(EntityId, i64, i64, u8)> = self
            .units
            .iter()
            .filter(|(_, unit)| unit.alive)
            .map(|(&id, unit)| (id, unit.x.raw(), unit.y.raw(), unit.owner))
            .collect();
        self.fog_of_war
            .settle_frame(&units, self.faction_mechanics.day_night.phase);
    }

    /// M2 相位序列推进（每实体每帧恰好一格）与 `BehaviorBegin` 行为同步。
    ///
    /// 相位 1「归属校验」在此只做只读复核：越权 / 死亡 / 眩晕实体相位
    /// 停滞、不触发行为切换、不写入部分状态；其余可行动实体每帧恰好
    /// 前进一格。相位 2「目标」由 `order_target` 纯派生；相位 3
    /// 「BehaviorBegin」把当前行为与队列长度同步进权威记录；相位 4/5
    /// 由 `advance` 按固定序列推进（R1.3 / R13 / ADR 0002）。
    pub(super) fn advance_order_behaviors(&mut self, frame: Frame) {
        let tick = frame.value();
        let ids: Vec<EntityId> = self.units.keys().copied().collect();
        for id in ids {
            let Some(unit) = self.units.get(&id) else {
                continue;
            };
            if !self.is_actionable(id, unit.owner) {
                continue;
            }
            let phase = self
                .order_behavior
                .units
                .get(&id)
                .map(|record| record.phase)
                .unwrap_or(OrderPhase::OwnershipCheck);
            // 目标解析相位是纯派生，不读墙钟、不写权威状态。
            if phase == OrderPhase::Target {
                let _ = order_target_of(unit.order);
            }
            if phase == OrderPhase::BehaviorBegin {
                self.order_behavior.begin_behavior(
                    id,
                    order_record(unit.order),
                    unit.pending.len() as u32,
                    tick,
                );
            } else {
                self.order_behavior.advance(id, tick);
            }
        }
    }

    pub(super) fn apply(
        &mut self,
        command: Command,
        frame: Frame,
        attacks: &mut Vec<(EntityId, EntityId)>,
        group_requests: &mut BTreeMap<u32, Vec<(EntityId, SimFixed, SimFixed)>>,
        obstacles_changed: &mut bool,
    ) {
        // M2 订单执行器归属校验（第二次，目标帧执行）：提交时通过不代表
        // 目标帧仍可执行，存活 / 归属 / 眩晕 / 可移动性在此统一重新校验；
        // 失败直接丢弃、不留下部分状态变更。判据集中在唯一入口，各命令
        // 分支不再散落重复校验（R1.3 / R1.4 / R13.6 / D2）。
        if let Some(entity) = order_executor_entity(&command.kind) {
            if self.order_executor_check(entity, command.player_id, &command.kind)
                == OrderExecutorCheck::Rejected
            {
                return;
            }
        }
        match command.kind {
            CommandKind::Noop => {}
            CommandKind::Spawn {
                x,
                y,
                hp,
                speed,
                attack_damage,
                attack_range,
                unit_def,
                facing,
            } => {
                let id = self.entities.spawn();
                let mut unit = UnitState::new(
                    unit_def,
                    x,
                    y,
                    command.player_id,
                    hp,
                    speed,
                    attack_damage,
                    attack_range,
                    facing,
                );
                unit.gameplay.mana = DEFAULT_UNIT_MANA;
                unit.gameplay.max_mana = DEFAULT_UNIT_MANA;
                self.insert_created_unit(id, unit);
                // 帧零 Spawn 开局路径（静态摆放表为空时）在此首次建立玩家经济并
                // 投影开局金木与人口真值；后续训练 / 完工产物不重复发放（R3.1/R3.2）。
                self.project_spawned_unit_economy(id, command.player_id);
                self.push_event(frame, id, EventKind::Spawned);
            }
            CommandKind::Move {
                entity,
                x,
                y,
                group,
                append,
            } => {
                // 相位 1「归属校验」已由本帧入口的订单执行器统一完成；
                // 相位 2「目标」由 order_skeleton_target 派生，相位 3/4
                // 「行为 begin / update」落在 assign_move / advance_motions，
                // 相位 5「帧计数递增」落在 clock.advance()，全部处于既有
                // 30 Hz 整数帧与稳定排序内（R12.2 / R12.7 / R11.4）。
                let _order_target = self.order_skeleton_target(&command.kind);
                if append {
                    if let Some(unit) = self.units.get_mut(&entity) {
                        if unit.pending.len() < MAX_PENDING_ORDERS {
                            unit.pending.push(Order::Move { x, y, group });
                        }
                    }
                    return;
                }
                if group != 0 {
                    // 旧订单继续，直到规划提交；不立即改变路径。
                    group_requests
                        .entry(group)
                        .or_default()
                        .push((entity, x, y));
                } else {
                    self.assign_move(entity, x, y, 0);
                }
            }
            CommandKind::Stop { entity } => {
                self.stop_unit(entity);
                self.push_event(frame, entity, EventKind::Stopped);
            }
            // P19 三命令：`HoldPosition` 与 `Stop` 语义分离（R13.2:280），
            // 三者都由入口统一复用 `is_actionable` + `is_movable_entity`
            // 的 R1.4 分层可移动性过滤（冻结角色、速度与根态，非白名单）。
            CommandKind::HoldPosition { entity } => {
                self.stop_unit(entity);
                if let Some(unit) = self.units.get_mut(&entity) {
                    unit.order = Order::HoldPosition;
                }
                self.push_event(frame, entity, EventKind::Stopped);
            }
            CommandKind::Patrol {
                entity,
                x,
                y,
                group,
                append,
            } => {
                // 锚点 = 下达命令时单位的当前位置（权威只读，非表现层输入）。
                let (anchor_x, anchor_y) = self
                    .units
                    .get(&entity)
                    .map(|unit| (unit.x, unit.y))
                    .unwrap_or((x, y));
                let order = Order::Patrol {
                    x,
                    y,
                    anchor_x,
                    anchor_y,
                    group,
                    leg: true,
                };
                if append {
                    if let Some(unit) = self.units.get_mut(&entity) {
                        if unit.pending.len() < MAX_PENDING_ORDERS {
                            unit.pending.push(order);
                        }
                    }
                    return;
                }
                self.assign_order(entity, order);
            }
            CommandKind::AttackMove {
                entity,
                x,
                y,
                group,
                append,
            } => {
                let order = Order::AttackMove { x, y, group };
                if append {
                    if let Some(unit) = self.units.get_mut(&entity) {
                        if unit.pending.len() < MAX_PENDING_ORDERS {
                            unit.pending.push(order);
                        }
                    }
                    return;
                }
                self.assign_order(entity, order);
            }
            CommandKind::Attack { attacker, target } => {
                // 攻击者归属 / 眩晕由入口统一校验；目标存活属相位 2 目标解析。
                if !self.is_alive(target) {
                    return;
                }
                // P8.5c：玩家命令与野怪 AI 共用同一订单赋值路径（复用既有
                // `Attack` 命令面，不新设 AI × lockstep 架构，D3）。
                self.order_attack(attacker, target, attacks);
            }
            CommandKind::SetObstacle { id, x, y, w, h } => {
                let area = GridArea { x, y, w, h };
                if !self.obstacle_in_bounds(area) {
                    return;
                }
                self.obstacles.insert(id, area);
                let slot = self.order_behavior.slot_mut(command.player_id);
                slot.obstacle_edits = slot.obstacle_edits.saturating_add(1);
                *obstacles_changed = true;
            }
            CommandKind::RemoveObstacle { id } => {
                if self.obstacles.remove(&id).is_some() {
                    let slot = self.order_behavior.slot_mut(command.player_id);
                    slot.obstacle_edits = slot.obstacle_edits.saturating_add(1);
                    *obstacles_changed = true;
                }
            }
        }
    }

    /// 订单骨架相位 1「归属校验」（`CPlayerUnitOrderExecutor` 语义）。
    ///
    /// 复用既有 `is_actionable`（存活 / 归属匹配 / 眩晕 / 中立登记 / 保留段），
    /// 校验通过才进入相位 2「目标」；只读判据，不新增权威状态、不改帧相位、
    /// 不引入 delta / 墙钟 / 渲染帧率（R1.4 / R12.2 / R12.7 / ADR 0002 §3）。
    pub(super) fn order_ownership_phase(
        &self,
        entity: EntityId,
        player_id: u8,
    ) -> Option<OrderPhase> {
        if self.is_actionable(entity, player_id) {
            Some(OrderPhase::Target)
        } else {
            None
        }
    }

    /// M2 订单执行器归属校验：定义层资格 + 运行时权威判据，不用白名单。
    ///
    /// `is_actionable` 覆盖存活 / 归属 / 眩晕 / 中立登记；移动类命令再由
    /// `is_movable_entity` 覆盖 R1.4 的不可移动建筑与资源点。通过只表示
    /// 可进入目标解析相位，MUST NOT 等同于订单执行成功
    /// （R1.3 / R1.4 / R13.6 / D2）。
    pub(super) fn order_executor_check(
        &self,
        entity: EntityId,
        player_id: u8,
        kind: &CommandKind,
    ) -> OrderExecutorCheck {
        if self.order_ownership_phase(entity, player_id).is_none() {
            return OrderExecutorCheck::Rejected;
        }
        if matches!(
            *kind,
            CommandKind::Move { .. }
                | CommandKind::HoldPosition { .. }
                | CommandKind::Patrol { .. }
                | CommandKind::AttackMove { .. }
        ) && !self.is_movable_entity(entity)
        {
            return OrderExecutorCheck::Rejected;
        }
        OrderExecutorCheck::Accepted(OrderPhase::Target)
    }

    pub(super) fn is_alive(&self, entity: EntityId) -> bool {
        self.entities.contains(entity) && self.units.get(&entity).is_some_and(|unit| unit.alive)
    }

    /// 可操作校验：存活、归属匹配，且未被眩晕（`Stun` Buff 仍在生效）。
    ///
    /// P8.5c：中立登记的野怪 / 地面物品 MUST NOT 响应任何玩家命令
    /// （R1.4 / R8.1 / Q7，消除 `player_id == 0` 旁路）。野怪 AI 走
    /// `run_creep_ai` 复用的 `order_attack` / `assign_move` 内部路径，
    /// 不经 `is_actionable`。地面物品不是 `EntityStore` 实体，天然不
    /// 出现在 `Move` 生成集合、位置不变。
    /// P8.5d：商店是定义层货架表（非中立建筑实体），其稳定标识与地面
    /// 物品同属 `GROUND_ITEM_ID_BASE` 以上的保留段，MUST NOT 生成 `Move`
    /// （R1.1 / R1.4 / R9.1 / R13.6），不借只读视图投影放松旁路门禁。
    pub(super) fn is_actionable(&self, entity: EntityId, player_id: u8) -> bool {
        if self.creep_camps.neutral.contains_key(&entity) {
            return false;
        }
        // R9.1 / R1.4：已登记中立建筑 MUST NOT 响应任何玩家命令（含 Move）。
        // 保留 ID 段由下面的 `GROUND_ITEM_ID_BASE` 检查覆盖，这里再按权威
        // 登记集合显式兜底，不依赖 ID 数值分段（数据驱动、无白名单）。
        if self
            .gameplay
            .neutral_buildings
            .registered
            .contains_key(&entity)
        {
            return false;
        }
        if entity.value() >= GROUND_ITEM_ID_BASE {
            return false;
        }
        self.entities.contains(entity)
            && self.units.get(&entity).is_some_and(|unit| {
                unit.alive
                    && unit.owner == player_id
                    && !unit
                        .gameplay
                        .buffs
                        .iter()
                        .any(|buff| buff.kind == EffectKind::Stun && buff.remaining > 0)
            })
    }

    pub(super) fn uses_rooted_building_rules(&self) -> bool {
        self.defs
            .melee_mechanisms()
            .combat
            .rooted_ancients_block_move
    }

    /// 只在冻结角色确认为建筑时返回其拔根标记（R1.2）。
    pub(super) fn building_uprootable(&self, def_id: DefId) -> Option<bool> {
        self.defs
            .faction_role(def_id)
            .filter(|role| role.is_building)
            .map(|role| role.uprootable)
    }

    /// 生成实体时从冻结角色初始化建筑速度和根态（R1.2 / R1.4）。
    pub(super) fn insert_created_unit(&mut self, entity: EntityId, mut unit: UnitState) {
        if self.uses_rooted_building_rules() {
            match self.building_uprootable(unit.def_id) {
                Some(true) => {
                    self.faction_mechanics.rooted_ancients.insert(entity, true);
                }
                Some(false) => unit.speed = SimFixed::ZERO,
                None => {}
            }
        }
        self.units.insert(entity, unit);
    }

    /// 只读查询实体当前的移动能力（R1.2 / R1.4），不替代命令归属校验。
    /// 实体须存活且有运行时移速；启用建筑规则时，普通建筑和扎根古树不可移动。
    /// 关闭规则时仍按既有速度判据，不改变合成对局的权威状态。
    pub fn is_movable_entity(&self, entity: EntityId) -> bool {
        self.entities.contains(entity)
            && self.units.get(&entity).is_some_and(|unit| {
                if !unit.alive || unit.speed.raw() == 0 {
                    return false;
                }
                if !self.uses_rooted_building_rules() {
                    return true;
                }
                match self.building_uprootable(unit.def_id) {
                    Some(true) => {
                        self.faction_mechanics.rooted_ancients.get(&entity) == Some(&false)
                    }
                    Some(false) => false,
                    None => true,
                }
            })
    }

    pub(super) fn obstacle_in_bounds(&self, area: GridArea) -> bool {
        let width = self.world.width() as i64;
        let height = self.world.height() as i64;
        area.x >= 0
            && area.y >= 0
            && area.x as i64 + area.w as i64 <= width
            && area.y as i64 + area.h as i64 <= height
    }

    pub(super) fn stop_unit(&mut self, entity: EntityId) {
        if let Some(unit) = self.units.get_mut(&entity) {
            unit.order = Order::Stop;
            unit.pending.clear();
            unit.goal = None;
            unit.path.clear();
            unit.path_index = 0;
            unit.blocked_frames = 0;
            unit.group = 0;
            // 停住单位不参与移动积分，也不会被其它单位推移。
        }
    }

    /// 设定移动意图并尝试寻路；失败时保留空路径，由拥堵逻辑累计。
    pub(super) fn assign_move(&mut self, entity: EntityId, x: SimFixed, y: SimFixed, group: u32) {
        self.assign_order(entity, Order::Move { x, y, group });
    }

    /// 设定任意「带行军目标」的订单并寻路（P19 三命令与既有 `Move` 共用）。
    ///
    /// `order_move_goal` 返回 `None` 的订单（`HoldPosition` / `Stop` /
    /// `Attack` / `AttackMoveEngaged`）不参与移动积分，本方法对它们零效果。
    /// 三命令的 `group` 字段进命令 / 订单 / 哈希 / 快照 / 线格式，但按单实体
    /// 直接下发（群体落点规划是既有 `Move` 专属能力，本 change 不扩展它）。
    pub(super) fn assign_order(&mut self, entity: EntityId, order: Order) {
        let Some((x, y, group)) = order_move_goal(&order) else {
            return;
        };
        if !self.is_alive(entity) {
            return;
        }
        if let Some(unit) = self.units.get_mut(&entity) {
            unit.pending.clear();
            unit.order = order;
            unit.goal = Some((x, y));
            unit.path.clear();
            unit.path_index = 0;
            unit.blocked_frames = 0;
            unit.group = group;
        }
        self.prepare_move(entity, x, y, group);
    }

    /// 从当前位置到目标重新寻路，转成世界坐标路点（末段为精确目标）。
    pub(super) fn prepare_move(&mut self, entity: EntityId, x: SimFixed, y: SimFixed, _group: u32) {
        let Some((start_cell, goal_cell)) = self.units.get(&entity).map(|unit| {
            (
                self.world.world_to_cell(unit.x, unit.y),
                self.world.world_to_cell(x, y),
            )
        }) else {
            return;
        };
        // R5.6 / R5.3：攻击类型码按 `UnitState.def_id` 查定义层类型码表，
        // 未命中回落稳定 EntityId 派生（码 0..3）；查冻结定义判空中单位，
        // 无导出表时全地面、行为与既有逐字节一致。
        let (attack_code, _) = self.unit_combat_codes(entity);
        let flying = self.defs.melee_mechanisms().combat.is_flying(attack_code);
        let Some(cells) = nav::find_path(
            &self.world,
            &self.obstacles,
            start_cell,
            goal_cell,
            DEFAULT_NODE_BUDGET,
            flying,
        ) else {
            let unit = self.units.get_mut(&entity).expect("checked above");
            unit.path.clear();
            unit.path_index = 0;
            return;
        };
        let mut waypoints: Vec<(SimFixed, SimFixed)> = cells
            .iter()
            .skip(1)
            .map(|&cell| self.world.cell_center(cell))
            .collect();
        waypoints.push((x, y));
        let unit = self.units.get_mut(&entity).expect("checked above");
        unit.path = waypoints;
        unit.path_index = 0;
    }

    pub(super) fn enqueue_group(
        &mut self,
        group: u32,
        members: Vec<(EntityId, SimFixed, SimFixed)>,
    ) {
        if members.is_empty() {
            return;
        }
        let goal = (members[0].1, members[0].2);
        let ids: Vec<EntityId> = members.iter().map(|(id, _, _)| *id).collect();
        let cell_size = self.world.cell_size();
        let slots: Vec<(SimFixed, SimFixed)> = (0..ids.len())
            .map(|index| formation_slot(index, goal, cell_size))
            .collect();
        self.group_plans.insert(
            group,
            GroupPlan {
                goal,
                members: ids,
                slots,
                progress: 0,
            },
        );
    }

    /// 取消指定实体尚未提交的群移，不重排余员的目标槽位（R1.2 / R1.4）。
    pub(super) fn cancel_group_member(&mut self, entity: EntityId) {
        self.group_plans.retain(|_, plan| {
            let mut index = 0;
            let mut removed_prepared = 0;
            plan.slots.retain(|_| {
                let keep = plan.members[index] != entity;
                removed_prepared += usize::from(!keep && index < plan.progress);
                index += 1;
                keep
            });
            plan.members.retain(|&member| member != entity);
            // 已完成的工作只扣掉被移除的前缀槽，其余进度与目标不变。
            plan.progress -= removed_prepared;
            !plan.members.is_empty()
        });
    }

    /// M2 碰撞 / 寻路玩家分槽：按稳定 group 键序推进群体规划，把每作业的
    /// 固定工作量与提交数归并到由首成员归属派生的 `PlayerId` 槽位
    /// （槽位容器 `BTreeMap<u8, _>` 天然稳定序）。规划工作量 / 提交作业数
    /// 进入权威 `order_behavior`；既有每作业预算、每帧最多提交一个作业与
    /// 稳定 group 顺序不变，不破坏 `pathfinding` 三条契约
    /// （D3 / R5 / R13 / ADR 0002 §2-3）。
    pub(super) fn advance_group_plans(&mut self) {
        let mut committed = None;
        let group_ids: Vec<u32> = self.group_plans.keys().copied().collect();
        for group in group_ids {
            let player = self
                .group_plans
                .get(&group)
                .and_then(|plan| plan.members.first())
                .and_then(|id| self.units.get(id))
                .map(|unit| unit.owner)
                .unwrap_or(0);
            let remaining = {
                let plan = self.group_plans.get(&group).expect("key from keys()");
                plan.members.len().saturating_sub(plan.progress)
            };
            let work = remaining.min(PLAN_BUDGET).min(SLOT_PLAN_BUDGET as usize);
            let done = {
                let plan = self.group_plans.get_mut(&group).expect("key from keys()");
                plan.progress += work;
                plan.progress >= plan.members.len()
            };
            let slot = self.order_behavior.slot_mut(player);
            slot.plan_work = slot.plan_work.saturating_add(work as u32);
            if done && committed.is_none() {
                committed = Some(group);
            }
        }
        if let Some(group) = committed {
            let plan = self.group_plans.remove(&group).expect("committed key");
            let player = plan
                .members
                .first()
                .and_then(|id| self.units.get(id))
                .map(|unit| unit.owner)
                .unwrap_or(0);
            let slot = self.order_behavior.slot_mut(player);
            slot.plans_committed = slot.plans_committed.saturating_add(1);
            for (index, &id) in plan.members.iter().enumerate() {
                // 延迟期间可能已扎根或死亡；提交前重查，不影响其余成员。
                if !self.is_movable_entity(id) {
                    continue;
                }
                let (x, y) = plan.slots[index];
                self.assign_move(id, x, y, group);
            }
        }
    }

    pub(super) fn replan_all(&mut self) {
        let ids: Vec<EntityId> = self.units.keys().copied().collect();
        for id in ids {
            let Some(unit) = self.units.get(&id) else {
                continue;
            };
            if !unit.alive {
                continue;
            }
            let Some((x, y, group)) = order_move_goal(&unit.order) else {
                continue;
            };
            self.prepare_move(id, x, y, group);
        }
    }

    pub(super) fn advance_motions(&mut self, frame: Frame) {
        let ids: Vec<EntityId> = self.units.keys().copied().collect();
        let fps = SimFixed::from_int(self.config.logic_fps as i64).unwrap_or(SimFixed::ONE);

        // 阶段 A：每单位每帧最多激活一个待执行订单（拥堵失败续队列）。
        for &id in &ids {
            let next = {
                let Some(unit) = self.units.get_mut(&id) else {
                    continue;
                };
                if unit.alive && unit.order == Order::Idle && !unit.pending.is_empty() {
                    Some(unit.pending.remove(0))
                } else {
                    None
                }
            };
            if let Some(next) = next {
                self.assign_order(id, next);
            }
        }

        // 阶段 B：按稳定 EntityId 顺序逐帧积分（P19：所有带行军目标的
        // 订单——Move / AttackMove / Patrol——共用同一积分路径）。
        let mut finished: Vec<(EntityId, bool)> = Vec::new();
        for &id in &ids {
            let snapshot = {
                let Some(unit) = self.units.get(&id) else {
                    continue;
                };
                if !unit.alive || order_move_goal(&unit.order).is_none() {
                    continue;
                }
                (
                    unit.x,
                    unit.y,
                    unit.speed,
                    unit.turn_rate,
                    unit.facing,
                    unit.path.clone(),
                    unit.path_index,
                    unit.blocked_frames,
                )
            };
            let (mut x, mut y, speed, turn_rate, facing, path, mut path_index, blocked_frames) =
                snapshot;

            // 拥堵检测：当前格被动态障碍覆盖或无有效路径 → 停下累计。
            // R5.6 / R5.3：攻击类型码按 `UnitState.def_id` 查定义层类型码表，
            // 未命中回落稳定 EntityId 派生；空中单位忽略动态占地、只保留
            // 无路径判据，无导出表时全地面、既有拥堵行为逐字节不变（ADR 0002）。
            let (attack_code, _) = self.unit_combat_codes(id);
            let flying = self.defs.melee_mechanisms().combat.is_flying(attack_code);
            let current_cell = self.world.world_to_cell(x, y);
            let obstructed = !flying
                && self
                    .obstacles
                    .values()
                    .any(|area| area.contains(current_cell));
            if obstructed || path.is_empty() {
                let blocked = blocked_frames.saturating_add(1);
                if let Some(unit) = self.units.get_mut(&id) {
                    unit.blocked_frames = blocked;
                }
                if blocked >= CONGESTION_TIMEOUT_FRAMES {
                    finished.push((id, false));
                }
                continue;
            }
            if let Some(unit) = self.units.get_mut(&id) {
                unit.blocked_frames = 0;
            }

            if path_index >= path.len() {
                finished.push((id, true));
                continue;
            }

            // 本帧只转向一次；多段共享同一位移预算与倍率。
            let (tx, ty) = path[path_index];
            let dx = tx.raw().saturating_sub(x.raw());
            let dy = ty.raw().saturating_sub(y.raw());
            let dist = isqrt((dx as i128) * (dx as i128) + (dy as i128) * (dy as i128));
            if dist == 0 {
                path_index += 1;
                if let Some(unit) = self.units.get_mut(&id) {
                    unit.path_index = path_index;
                }
                if path_index >= path.len() {
                    finished.push((id, true));
                }
                continue;
            }
            let desired = Angle::from_direction(dx, dy);
            let new_facing = facing.turn_towards(desired, turn_rate);
            let turn_scale = new_facing.turn_speed_scale(desired);
            let from_cell = self.world.world_to_cell(x, y);
            let to_cell = self.world.world_to_cell(tx, ty);
            let from_height = self.world.height_at(from_cell).raw();
            let to_height = self.world.height_at(to_cell).raw();
            let rise = to_height.saturating_sub(from_height);
            let slope_scale =
                slope_speed_scale(SimFixed::from_raw(rise), SimFixed::from_raw(dist as i64));
            let scale = turn_scale.checked_mul(slope_scale).unwrap_or(SimFixed::ONE);
            let per_frame = speed.checked_div(fps).unwrap_or(SimFixed::ZERO);
            let mut budget = per_frame.checked_mul(scale).unwrap_or(SimFixed::ZERO).raw() as i128;

            while budget > 0 && path_index < path.len() {
                let (tx, ty) = path[path_index];
                let dx = tx.raw().saturating_sub(x.raw());
                let dy = ty.raw().saturating_sub(y.raw());
                let d = isqrt((dx as i128) * (dx as i128) + (dy as i128) * (dy as i128));
                if d == 0 {
                    path_index += 1;
                    continue;
                }
                if budget >= d {
                    x = SimFixed::from_raw(tx.raw());
                    y = SimFixed::from_raw(ty.raw());
                    path_index += 1;
                    budget -= d;
                } else {
                    let nx = x.raw().saturating_add(((dx as i128) * budget / d) as i64);
                    let ny = y.raw().saturating_add(((dy as i128) * budget / d) as i64);
                    x = SimFixed::from_raw(nx);
                    y = SimFixed::from_raw(ny);
                    budget = 0;
                }
            }

            if let Some(unit) = self.units.get_mut(&id) {
                unit.x = x;
                unit.y = y;
                unit.facing = new_facing;
                unit.path_index = path_index;
            }
            if path_index >= path.len() {
                finished.push((id, true));
            }
        }

        for (id, success) in finished {
            self.finish_order(id, frame, success);
        }
    }

    pub(super) fn finish_order(&mut self, entity: EntityId, frame: Frame, success: bool) {
        // P19 / R13.2:273：巡逻到达一端 MUST 翻转 leg 并重新寻路到另一端，
        // MUST NOT 退化为 `Order::Idle`（两点往返是持续订单）。
        let patrol = match self.units.get(&entity).map(|unit| unit.order) {
            Some(Order::Patrol {
                x,
                y,
                anchor_x,
                anchor_y,
                group,
                leg,
            }) => Some((x, y, anchor_x, anchor_y, group, !leg)),
            _ => None,
        };
        if let Some((x, y, anchor_x, anchor_y, group, leg)) = patrol {
            let order = Order::Patrol {
                x,
                y,
                anchor_x,
                anchor_y,
                group,
                leg,
            };
            self.assign_order(entity, order);
            self.push_event(frame, entity, EventKind::Arrived);
            return;
        }
        if let Some(unit) = self.units.get_mut(&entity) {
            unit.order = Order::Idle;
            unit.goal = None;
            unit.path.clear();
            unit.path_index = 0;
            unit.blocked_frames = 0;
            unit.group = 0;
        }
        let kind = if success {
            EventKind::Arrived
        } else {
            EventKind::MoveFailed
        };
        self.push_event(frame, entity, kind);
        // 待执行订单保留，下一帧阶段 A 激活，避免同帧重复发放运动预算。
    }

    /// 返回半径内最近的敌方存活单位（稳定顺序：平方距离 → `EntityId`）。
    ///
    /// 纯 `i128` 整数运算、无 `f64`、无 `HashMap` 迭代顺序、无墙钟；敌对
    /// 判据是 `owner` 不同（含中立野怪对所有玩家敌对，R8.1），MUST NOT
    /// 用单位名 / `DefId` 白名单（R1.2）。索敌半径是编译期合成原创整数
    /// `[待核]`、不冒充原版（ADR 0001 / 0004）。
    pub(super) fn nearest_enemy(
        &self,
        self_id: EntityId,
        owner: u8,
        ax: i64,
        ay: i64,
        radius_raw: i64,
    ) -> Option<EntityId> {
        let radius_sq = (radius_raw as i128).saturating_mul(radius_raw as i128);
        let mechanisms = self.defs.melee_mechanisms();
        let mut best: Option<(i128, u64, EntityId)> = None;
        for (&id, unit) in &self.units {
            // 房间队伍归属冻结常量：同阵营单位不是索敌目标（友军不交战）；
            // 默认独立阵营与既有「owner 不同即敌对」逐字节一致（ADR 0002）。
            if id == self_id || !unit.alive || mechanisms.are_allies(owner, unit.owner) {
                continue;
            }
            let dx = (unit.x.raw().saturating_sub(ax)) as i128;
            let dy = (unit.y.raw().saturating_sub(ay)) as i128;
            let dist_sq = dx.saturating_mul(dx).saturating_add(dy.saturating_mul(dy));
            if dist_sq > radius_sq {
                continue;
            }
            let key = (dist_sq, id.value());
            let better = match best {
                None => true,
                Some((best_dist, best_id, _)) => key < (best_dist, best_id),
            };
            if better {
                best = Some((dist_sq, id.value(), id));
            }
        }
        best.map(|(_, _, id)| id)
    }

    /// P19 三命令的确定性自动索敌 / 交战结算（R13.2 / R13.6）。
    ///
    /// 固定帧阶段（阶段 5a）、按稳定 `EntityId` 顺序遍历 `BTreeMap`，
    /// 产出的攻击对汇入本帧同一 `attacks` 序列，交由既有 `resolve_attacks`
    /// 统一结算射程 / 伤害 / 死亡（单一结算所有者，ADR 0002）。
    /// 订单切换（交战 / 恢复行军）是权威状态变更，经 `hash_order` 进
    /// 状态哈希、`order_record` 进快照，MUST NOT 由表现层反写。
    pub(super) fn resolve_command_engagements(&mut self, attacks: &mut Vec<(EntityId, EntityId)>) {
        let ids: Vec<EntityId> = self.units.keys().copied().collect();
        let mut transitions: Vec<(EntityId, Order)> = Vec::new();
        for &id in &ids {
            let Some(unit) = self.units.get(&id) else {
                continue;
            };
            if !unit.alive {
                continue;
            }
            let (owner, ax, ay, attack_range) = (
                unit.owner,
                unit.x.raw(),
                unit.y.raw(),
                unit.attack_range.raw(),
            );
            match unit.order {
                // 保持位置：钉在原地、不追击，只对攻击射程内敌人反击。
                Order::HoldPosition => {
                    if let Some(target) = self.nearest_enemy(id, owner, ax, ay, attack_range) {
                        attacks.push((id, target));
                    }
                }
                // 攻击移动行军中：发现警戒范围内敌人即停下转入交战订单。
                Order::AttackMove { x, y, group } => {
                    if let Some(target) =
                        self.nearest_enemy(id, owner, ax, ay, COMMAND_ENGAGE_RANGE_RAW)
                    {
                        transitions.push((
                            id,
                            Order::AttackMoveEngaged {
                                x,
                                y,
                                group,
                                target,
                            },
                        ));
                        attacks.push((id, target));
                    }
                }
                // 交战中：目标存活则持续交战，死亡 / 消失则恢复原行军目标。
                Order::AttackMoveEngaged {
                    x,
                    y,
                    group,
                    target,
                } => {
                    if self.is_alive(target) {
                        attacks.push((id, target));
                    } else {
                        transitions.push((id, Order::AttackMove { x, y, group }));
                    }
                }
                // 巡逻往返途中对警戒范围内敌人反击，订单保持不变（leg
                // 翻转只在 `finish_order` 的到达事件处发生）。
                Order::Patrol { .. } => {
                    if let Some(target) =
                        self.nearest_enemy(id, owner, ax, ay, COMMAND_ENGAGE_RANGE_RAW)
                    {
                        attacks.push((id, target));
                    }
                }
                Order::Idle | Order::Stop | Order::Move { .. } | Order::Attack { .. } => {}
            }
        }
        for (id, order) in transitions {
            match order {
                // 恢复行军：复用 `assign_order` 重新寻路到原目标点。
                Order::AttackMove { .. } => self.assign_order(id, order),
                // 转入交战：清路径 / 目标，钉在原地交战（不移动）。
                Order::AttackMoveEngaged { .. } => {
                    if let Some(unit) = self.units.get_mut(&id) {
                        unit.order = order;
                        unit.goal = None;
                        unit.path.clear();
                        unit.path_index = 0;
                        unit.blocked_frames = 0;
                    }
                }
                _ => {}
            }
        }
    }
}
