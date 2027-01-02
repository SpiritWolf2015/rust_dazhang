use super::*;

/// C17 D2：由 `chain.ability` 的等级真值与 `wave_field()` 派生每跳金额。
///
/// 按 `chain.source` / `chain.ability` 查既有权威等级与
/// `FrozenDefinitions.abilities()` 的 `levels`；缺表 / 无 `levels` /
/// 无波次真值（与 D1 同门控）返回 `None`，消费点 MUST 逐字节回落
/// `combat.chain_bounce_damage_per_tick` 常量的 C16 链。命中时复用
/// `settled_wave_amount_shaped()` 的 Q47.16 整数均分与建筑减伤，受益者数与
/// C15 `wave_settled_damage()` 同一 `wave_beneficiary_count()` 出口，
/// 建筑分类只取既有 `FactionUnitRole.is_building`。C31 B1 起按主消费点
/// 同口径接线运行时三乘子形状：波心几何由既有 `ZoneState` 稳定 `EntityId`
/// 序派生、目标最大生命与坐标由既有 `UnitState` 派生；缺表 / 未登记 code /
/// 中性夹具返回 `None`、逐字节回落 C30 链。纯只读派生、零新增权威字段 /
/// 帧阶段 / 独立随机源、不引 `f64` / 墙钟 / `tick(dt)` 秒制。
fn wave_hop_amount(
    defs: &FrozenDefinitions,
    gameplay: &WorldGameplayState,
    units: &BTreeMap<EntityId, UnitState>,
    chain: &ChainState,
) -> Option<i64> {
    let def = defs.abilities().get(&chain.ability)?;
    let learned = gameplay
        .abilities
        .ability_levels
        .get(&(chain.source, chain.ability))
        .copied()
        .unwrap_or(0);
    let level = crate::ability_targeting::learned_level_at(def, learned)?;
    // [取舍] 与 D1 预算同一 `wave_chain_field()` 真值门控；DataB 优先，
    // 槽位声明只决定动作类型与段数，每波金额只由 `damage_per_wave`
    // 给出。`chainFrom` 的 DataC（`data[2]`）是另一 code 的链式衰减
    // 语义，MUST NOT 与 Wave 混用。
    let field = crate::ability_wave_field::wave_chain_field(
        Some(level),
        defs.ability_system().constants.point_radius_raw,
    )?;
    let beneficiaries =
        super::combat::wave_beneficiary_count(&gameplay.abilities.zones, chain.ability);
    let is_building = units
        .get(&chain.target)
        .and_then(|unit| defs.faction_unit_roles().get(&unit.def_id))
        .is_some_and(|role| role.is_building);
    // C31 B1：每跳结算与主消费点同源接线，波心几何由既有 `ZoneState`
    // 按稳定 `EntityId` 序派生；缺表 / 未登记 code / 中性夹具返回
    // `None`，逐字节回落 C30 链（零新增权威字段 / 帧阶段）。
    let (center_x, center_y, target_radius) = super::combat::wave_center(
        &gameplay.abilities.zones,
        chain.ability,
        defs.ability_system().constants.point_radius_raw,
    );
    let shape = units.get(&chain.target).and_then(|unit| {
        crate::ability_wave_settlement_shapes::wave_settlement_shape(
            chain.ability,
            level,
            unit.max_hp,
            unit.x.raw().saturating_sub(center_x),
            unit.y.raw().saturating_sub(center_y),
            target_radius,
        )
    });
    Some(
        crate::ability_wave_field::settled_wave_amount_shaped(
            &field,
            beneficiaries,
            is_building,
            shape.as_ref(),
        )
        .max(0),
    )
}

impl RtsMatch {
    pub(super) fn enqueue_production(
        &mut self,
        producer: EntityId,
        unit_def: DefId,
        is_building: bool,
        player: u8,
    ) {
        if !self.is_actionable(producer, player) {
            return;
        }
        // R4.6 腐地建造约束（真参与结算）：复用既有
        // `Train { is_building: true }` 命令面，不新增命令变体 / 不碰协议。
        // 网格坐标由生产者权威坐标按 SCALE 整数除法派生（纯整数）；
        // 定义层 `requires_blight` 为真而目标格不在腐地集合时**真拒绝生产**
        // 并登记计数（非只登记），其余建筑不受腐地约束（R1.2 / R1.4）。
        if is_building {
            if let Some(unit) = self.units.get(&producer) {
                let cell_x = i32::try_from(unit.x.raw() / SCALE).unwrap_or(0);
                let cell_y = i32::try_from(unit.y.raw() / SCALE).unwrap_or(0);
                let blight_ok = self.defs.can_place_building(
                    unit_def,
                    &self.faction_mechanics.blight_cells,
                    cell_x,
                    cell_y,
                );
                // R4.6 建造占位校验（默认关闭，保持既有腐地-only 行为）：
                // 开关开启后目标格 MUST 地形可走且未被动态占地覆盖，否则
                // 真拒绝生产并登记计数；纯整数派生格坐标，不新增命令面。
                let placement_ok = if self.defs.melee_mechanisms().combat.build_placement_check {
                    let cell = GridCell::new(cell_x, cell_y);
                    self.world.is_walkable(cell)
                        && !self.obstacles.values().any(|area| area.contains(cell))
                } else {
                    true
                };
                if !blight_ok || !placement_ok {
                    let entry = self
                        .gameplay
                        .neutral_buildings
                        .placement_rejections
                        .entry(unit_def)
                        .or_insert(0);
                    *entry = entry.saturating_add(1);
                    return;
                }
            }
        }
        // v31：真值注入才启用的权威门控；三张表全空（中性夹具）时按既有
        // `is_actionable` 口径中性放行，MUST NOT 伪造费用 / 能力真值
        //（ADR 0004）。费用与人口只读校验，不在此扣费。
        if let Some(cost) = self.defs.unit_cost(unit_def) {
            let (gold, lumber, supply_used, supply_cap) = self
                .gameplay
                .players
                .get(&player)
                .map(|economy| {
                    (
                        economy.gold,
                        economy.lumber,
                        economy.supply_used,
                        economy.supply_cap,
                    )
                })
                .unwrap_or((0, 0, 0, 0));
            // 人口真值缺列（`supply_cap <= 0`，开局导出表无 `fmade`
            // 提供人口真值、属 `[待核]` 参考缺口）时显式中性放行人口门，
            // MUST NOT 把 0 当真实上限静默拒单；注入真值使
            // `supply_cap > 0` 后严格检查，不冻结编译期常量（ADR 0004）。
            // 与决策侧 `BuildBudget::can_afford` 同口径；资源门一字不动。
            let supply_gate =
                supply_cap > 0 && supply_used.saturating_add(cost.food_used.max(0)) > supply_cap;
            if gold < cost.gold_cost.max(0) || lumber < cost.lumber_cost.max(0) || supply_gate {
                return;
            }
            let producer_def = self
                .units
                .get(&producer)
                .map(|unit| unit.def_id)
                .unwrap_or(0);
            if !self.defs.production_options().is_empty()
                && !self.defs.can_produce(producer_def, unit_def)
            {
                return;
            }
            // 建筑未完工 MUST NOT 生产单位：同一发起者仍有进行中的施工
            // 占位（新 `Build` 路径）或既有建筑生产队列项
            //（`Train { is_building: true }` 路径）时显式拒单，
            // 不生成队列项、不改经济、不登记部分状态。
            let building_under_construction = self
                .gameplay
                .building_placements
                .active
                .values()
                .any(|placement| placement.worker == producer)
                || self.units.get(&producer).is_some_and(|unit| {
                    unit.gameplay.production.iter().any(|item| item.is_building)
                });
            if building_under_construction {
                return;
            }
        }
        // P8.5b：冻结 tier 需求链前置判据，未达 tier 显式拒绝、不生成队列项、
        // 不扣资源、不改变权威状态（MUST NOT 沿用「全量可训练」旧行为，C4）。
        if !self.tier_requirement_met(player, unit_def) {
            return;
        }
        let frames = self
            .defs
            .units()
            .get(&unit_def)
            .map(|def| def.train_frames)
            .unwrap_or(0);
        // v31：`Train { is_building: true }` 保留既有生产队列项（施工进度
        // 仍由 `advance_gameplay_timers` 逐帧递减 `remaining_frames`），
        // 但完工时经 `complete_production` → `complete_building_cell`
        // 走与 `Build` 相同的占地登记 / 指定格坐标口径，MUST NOT 再
        // 把产物堆在生产者坐标。
        if let Some(unit) = self.units.get_mut(&producer) {
            unit.gameplay.production.push(ProductionItem {
                unit_def,
                remaining_frames: frames.max(1),
                is_building,
            });
        }
        self.gameplay.players.entry(player).or_default();
    }

    pub(super) fn cancel_train(&mut self, producer: EntityId, index: u32) {
        if let Some(unit) = self.units.get_mut(&producer) {
            let index = index as usize;
            if index < unit.gameplay.production.len() {
                unit.gameplay.production.remove(index);
            }
        }
    }

    pub(super) fn research(&mut self, player: u8, upgrade: DefId) {
        // 伞 change 第 7 项：`upgrade_costs` 真值注入态走严格准入门，
        // 与决策侧 `ai_research_tier_rules::research_admission` 同源；
        // 缺需求链 / 缺前置 / 缺费用 / 重复研发 MUST 显式拒单，
        // 不生成队列项、不扣费、不产生部分写入（R4.1 / R3.2 / D2）。
        // 完全未注入真值的中性夹具沿用既有回落、逐字节不变。
        // 真值注入态以 `upgrade_costs` 非空为标记：任何 `Research` 都须
        // 命中双真值登记，未登记 ID 同样显式拒单、不回落到免费研发。
        let truth_injected = !self.defs.upgrade_costs().is_empty();
        let admission = crate::ai_research_tier_rules::ResearchAdmission {
            completed: self
                .gameplay
                .players
                .get(&player)
                .map(|economy| {
                    economy
                        .upgrades
                        .iter()
                        .filter(|entry| *entry.1)
                        .map(|(&def_id, _)| def_id)
                        .collect()
                })
                .unwrap_or_default(),
            in_progress: self
                .gameplay
                .players
                .get(&player)
                .and_then(|economy| economy.research.map(|(def_id, _)| def_id)),
            ..crate::ai_research_tier_rules::ResearchAdmission::default()
        };
        let charge = if truth_injected {
            // 既有权威 `tier_requirement_met` 先按当前主城等级复核需求链，
            // 再与决策侧同一真值准入门结算费用（同源校验、不旁路）。
            if !self.tier_requirement_met(player, upgrade) {
                return;
            }
            let candidate = crate::ai_research_tier_rules::research_admission(
                &self.defs,
                upgrade,
                self.current_town_hall_tier(player),
                self.gameplay
                    .players
                    .get(&player)
                    .map(|economy| economy.gold)
                    .unwrap_or(0),
                self.gameplay
                    .players
                    .get(&player)
                    .map(|economy| economy.lumber)
                    .unwrap_or(0),
                &admission,
            );
            match candidate {
                Some(candidate) => (candidate.gold_cost, candidate.lumber_cost),
                None => return,
            }
        } else {
            // P8.5b：冻结 tier 需求链前置判据，未达 tier 显式拒绝、
            // 不生成研究队列项、不改变权威状态（R4.4 / C4 / D4）。
            if !self.tier_requirement_met(player, upgrade) {
                return;
            }
            (0, 0)
        };
        let frames = self
            .defs
            .upgrades()
            .get(&upgrade)
            .map(|def| def.research_frames)
            .unwrap_or(0);
        let economy = self.gameplay.players.entry(player).or_default();
        // 按运行时真值扣费与登记在同一事务里完成；准入门已在上面以
        // 只读投影校验过足额，绝不半初始化权威经济。
        economy.gold -= charge.0;
        economy.lumber -= charge.1;
        economy.research = Some((upgrade, frames.max(1)));
    }

    /// P5 遗留 `BuyItem` 占位的收敛（R-1 / R9.3 / ADR 0005 §3）。
    ///
    /// 变体编码与 `hash_gameplay_command` 码 5 保留不动，但语义重写为
    /// **显式拒单**：MUST NOT 再写 `PlayerEconomy.gold` / 六格实例背包 /
    /// 商店库存或凭空建实例。购买的唯一事务入口是
    /// [`GameplayCommandKind::BuyFromShop`]（码 16）→ `submit_purchase`。
    /// 只登记一条 `Rejected` 事实，供只读表现层按 `Event.entity` 查表。
    pub(super) fn buy_item(&mut self, unit: EntityId, item: DefId, frame: Frame) {
        self.record_item_fact(
            frame,
            ItemShopFactKind::Rejected,
            unit,
            EntityId::NONE,
            u8::MAX,
            EntityId::NONE,
            0,
            item,
        );
        self.push_event(frame, unit, EventKind::ItemShopCommandRejected);
    }

    // -----------------------------------------------------------------------
    // P8.5d 物品 / 商店 / 回城卷轴：唯一事务命令面（R7 / R9.3 / Q5 / Q7）
    // -----------------------------------------------------------------------

    /// 登记一条确定性事实（稳定 `seq`；只读表现层按 `Event.entity` 查表）。
    pub(super) fn record_item_fact(
        &mut self,
        frame: Frame,
        kind: ItemShopFactKind,
        hero: EntityId,
        instance: EntityId,
        slot: u8,
        entity: EntityId,
        gold_delta: i64,
        shelf: u32,
    ) {
        let mut fact = ItemShopFact {
            seq: 0,
            frame: frame.value(),
            kind,
            hero,
            instance,
            slot,
            entity,
            gold_delta,
            shelf,
        };
        self.item_shop.push_fact(&mut fact);
    }

    /// 显式拒单：不扣费 / 不建实例 / 不改库存 / 不改背包，只登记拒单事实。
    pub(super) fn reject_item_command(&mut self, frame: Frame, hero: EntityId, shelf: u32) {
        self.record_item_fact(
            frame,
            ItemShopFactKind::Rejected,
            hero,
            EntityId::NONE,
            u8::MAX,
            EntityId::NONE,
            0,
            shelf,
        );
        self.push_event(frame, hero, EventKind::ItemShopCommandRejected);
    }

    /// 六格实例背包的只读 owned 拷贝；未登记视为空包。
    pub(super) fn item_bag(&self, hero: EntityId) -> ItemBag {
        self.item_shop.bags.get(&hero).copied().unwrap_or_default()
    }

    /// 整数坐标半径判据（`isqrt` 整数数学，MUST NOT 用 `f64` / 墙钟，ADR 0002 §1）。
    pub(super) fn within_radius(&self, entity: EntityId, x: i64, y: i64, radius: i64) -> bool {
        let Some(unit) = self.units.get(&entity) else {
            return false;
        };
        let dx = unit.x.raw().saturating_sub(x) as i128;
        let dy = unit.y.raw().saturating_sub(y) as i128;
        isqrt(dx * dx + dy * dy) <= i128::from(radius.max(0))
    }

    /// 拾取地面物品闭环（R1.1 / R7.2 / R7.5 / R13.6）。
    ///
    /// 实例以同一 `EntityId` 从 `ground_items` / `neutral` 迁移进六格背包，
    /// MUST NOT 新建实例或重置充能 / 冷却；第二次拾取因登记已移除而显式拒绝
    /// （幂等）。地面物品不是 `EntityStore` 实体，MUST NOT 进 `Move` 生成集合。
    pub(super) fn submit_pickup(
        &mut self,
        hero: EntityId,
        ground_item: EntityId,
        player: u8,
        frame: Frame,
    ) {
        if !self.is_actionable(hero, player) {
            self.reject_item_command(frame, hero, 0);
            return;
        }
        let Some(ground) = self.creep_camps.ground_items.get(&ground_item).cloned() else {
            self.reject_item_command(frame, hero, 0);
            return;
        };
        let ownerless = self.creep_camps.neutral.get(&ground_item)
            == Some(&NeutralCategory::GroundItemOwnerless);
        let instance_ok = self
            .creep_camps
            .item_instances
            .get(&ground.instance)
            .is_some_and(|instance| instance.holder.is_none() && instance.slot.is_none());
        let radius = self.defs.item_shop().constants.pickup_radius_raw;
        let bag = self.item_bag(hero);
        let Some(slot) = bag.first_free_slot() else {
            self.reject_item_command(frame, hero, 0);
            return;
        };
        if !ownerless || !instance_ok || !self.within_radius(hero, ground.x, ground.y, radius) {
            self.reject_item_command(frame, hero, 0);
            return;
        }
        // 迁移（不建新实例、不刷新充能冷却）。
        self.creep_camps.ground_items.remove(&ground_item);
        self.creep_camps.neutral.remove(&ground_item);
        if let Some(instance) = self.creep_camps.item_instances.get_mut(&ground.instance) {
            instance.holder = Some(hero);
            instance.slot = Some(slot);
        }
        let mut bag = bag;
        bag.set(slot, Some(ground.instance));
        self.item_shop.bags.insert(hero, bag);
        // 块三十五：永久宝物获得即把 ItemDef 属性修正落到持有英雄
        // 的既有权威态（消耗品留到 `submit_use_item` 使用时应用，
        // 类别互斥避免同一道具双重累加）。
        if self.defs.item_shop().item_category(ground.item_def) == Some(ItemCategory::Permanent) {
            self.apply_item_stat_mods(hero, ground.instance, ground.item_def);
        }
        self.record_item_fact(
            frame,
            ItemShopFactKind::Pickup,
            hero,
            ground.instance,
            slot,
            ground_item,
            0,
            ground.item_def,
        );
        self.push_event(frame, hero, EventKind::ItemPickedUp);
    }

    /// 商店购买费用提交事务（复用 `submit_*` 先例，R7.3 / R9.3）。
    ///
    /// 校验「距离 / 解冻 / 库存 / 黄金 / 背包空位」→ 精确扣费 → 冻结扣费
    /// 登记（`PurchaseCharge`）→ 帧阶段 `advance_purchases` 建实例 / 入包 /
    /// 库存递减；任一后续失败由 `refund_purchase` 精确退款、恢复库存、
    /// 不生成半实例。黄金只经本命令面写 `PlayerEconomy.gold`。
    pub(super) fn submit_purchase(
        &mut self,
        hero: EntityId,
        shop: u32,
        shelf_id: u32,
        player: u8,
        frame: Frame,
    ) {
        // R9 中立建筑交互（8 类）：复用既有 `BuyFromShop` 命令面作为交互
        // 入口（不新增命令变体 / 不碰联机协议 / 不改三版本号，R9.3）。
        // `shop` 取中立建筑实例索引、`shelf_id` 取服务码；命中已登记
        // 中立建筑时按定义层类别分发，否则回落既有货架购买路径（既有
        // P8.5d 行为零改动）。
        if let Some(building) =
            EntityId::new(NEUTRAL_BUILDING_ID_BASE.saturating_add(u64::from(shop)))
        {
            if self
                .gameplay
                .neutral_buildings
                .registered
                .contains_key(&building)
            {
                if let Some(service) =
                    NeutralService::from_code(u8::try_from(shelf_id).unwrap_or(0))
                {
                    self.interact_neutral_building(building, hero, service, player, frame);
                }
                return;
            }
        }
        let Some(shop_def) = self.defs.item_shop().shop(shop).cloned() else {
            self.reject_item_command(frame, hero, shelf_id);
            return;
        };
        let Some(shelf) = self.defs.item_shop().shelf(shelf_id).copied() else {
            self.reject_item_command(frame, hero, shelf_id);
            return;
        };
        let shop_registered = self.defs.item_shop().is_shop_def(shop);
        let in_shop = shop_def.shelf_ids.contains(&shelf_id);
        let unlocked = frame.value() >= shelf.unlock_frame;
        let radius_ok =
            self.within_radius(hero, shop_def.x, shop_def.y, shop_def.interact_radius_raw);
        let gold = self
            .gameplay
            .players
            .get(&player)
            .map(|economy| economy.gold)
            .unwrap_or(0);
        let stock = self.item_shop.stock.get(&shelf_id).copied().unwrap_or(0);
        let bag = self.item_bag(hero);
        let Some(slot) = bag.first_free_slot() else {
            self.reject_item_command(frame, hero, shelf_id);
            return;
        };
        if !self.is_actionable(hero, player)
            || !shop_registered
            || !in_shop
            || !unlocked
            || !radius_ok
            || gold < shelf.price
            || stock == 0
        {
            self.reject_item_command(frame, hero, shelf_id);
            return;
        }
        // 精确扣费（唯一写入路径）并冻结扣费登记。
        {
            let economy = self.gameplay.players.entry(player).or_default();
            economy.gold -= shelf.price;
        }
        let instance =
            EntityId::new(self.creep_camps.next_ground_item_id).unwrap_or(EntityId::NONE);
        self.creep_camps.next_ground_item_id =
            self.creep_camps.next_ground_item_id.saturating_add(1);
        let seq = self.item_shop.next_charge_seq;
        self.item_shop.next_charge_seq = seq.saturating_add(1);
        self.item_shop.charges.insert(
            seq,
            PurchaseCharge {
                owner: player,
                gold: shelf.price,
                hero,
                instance,
                slot,
                shelf: shelf_id,
                shop,
                frame: frame.value(),
            },
        );
    }

    /// 购买事务性退款：把冻结扣费精确回退到玩家经济，不生成半实例。
    pub(super) fn refund_purchase(&mut self, seq: u64, frame: Frame) {
        let Some(charge) = self.item_shop.charges.remove(&seq) else {
            return;
        };
        let economy = self.gameplay.players.entry(charge.owner).or_default();
        economy.gold = economy.gold.saturating_add(charge.gold);
        self.record_item_fact(
            frame,
            ItemShopFactKind::Rejected,
            charge.hero,
            EntityId::NONE,
            u8::MAX,
            EntityId::NONE,
            0,
            charge.shelf,
        );
        self.push_event(frame, charge.hero, EventKind::ItemShopCommandRejected);
    }

    /// 购买事务帧阶段：按稳定 `seq` 顺序提交或退款（R9.3 / ADR 0002 §3）。
    pub(super) fn advance_purchases(&mut self, frame: Frame) {
        let seqs: Vec<u64> = self.item_shop.charges.keys().copied().collect();
        for seq in seqs {
            let Some(charge) = self.item_shop.charges.get(&seq).copied() else {
                continue;
            };
            let shelf = self.defs.item_shop().shelf(charge.shelf).copied();
            let stock = self
                .item_shop
                .stock
                .get(&charge.shelf)
                .copied()
                .unwrap_or(0);
            let bag = self.item_bag(charge.hero);
            let slot_free = bag.slots.get(charge.slot as usize) == Some(&None);
            let instance_free = !self
                .creep_camps
                .item_instances
                .contains_key(&charge.instance);
            let hero_ok = self.is_actionable(charge.hero, charge.owner);
            let Some(shelf) = shelf else {
                self.refund_purchase(seq, frame);
                continue;
            };
            if !hero_ok || !slot_free || !instance_free || stock == 0 {
                self.refund_purchase(seq, frame);
                continue;
            }
            // 提交：建独立实例、入六格背包、库存递减（三者与黄金同帧生效）。
            self.creep_camps.item_instances.insert(
                charge.instance,
                ItemInstanceState {
                    item_def: shelf.item_def,
                    charges: shelf.charges,
                    cooldown_frames: shelf.cooldown_frames,
                    effect: shelf.effect,
                    holder: Some(charge.hero),
                    slot: Some(charge.slot),
                    applied_damage_mod: 0,
                    applied_hp_mod: 0,
                },
            );
            let mut bag = bag;
            bag.set(charge.slot, Some(charge.instance));
            self.item_shop.bags.insert(charge.hero, bag);
            // 块三十五：永久宝物购买完成（实例入包）即应用定义层属性修正。
            if self.defs.item_shop().item_category(shelf.item_def) == Some(ItemCategory::Permanent)
            {
                self.apply_item_stat_mods(charge.hero, charge.instance, shelf.item_def);
            }
            self.item_shop.stock.insert(charge.shelf, stock - 1);
            self.item_shop.charges.remove(&seq);
            self.record_item_fact(
                frame,
                ItemShopFactKind::Purchase,
                charge.hero,
                charge.instance,
                charge.slot,
                EntityId::new(shop_fixture_id(charge.shop)).unwrap_or(EntityId::NONE),
                -charge.gold,
                charge.shelf,
            );
            self.push_event(frame, charge.instance, EventKind::ItemPurchased);
        }
    }

    /// 使用道具「先验证有效再提交」（R7.5 / R7.6 / N5）。
    ///
    /// 充能 > 0 / 冷却到期 / 目标合法 / 定义层类别已登记；失败不扣次数。
    /// 效果只经既有 `EffectDef` 组合走共享结算服务，
    /// MUST NOT 执行 JASS / wtg VM（R7.6 / N5）。
    pub(super) fn submit_use_item(
        &mut self,
        hero: EntityId,
        instance_id: EntityId,
        target: EntityId,
        player: u8,
        frame: Frame,
    ) {
        if !self.is_actionable(hero, player) {
            self.reject_item_command(frame, hero, 0);
            return;
        }
        let bag = self.item_bag(hero);
        let Some(slot) = bag.slot_of(instance_id) else {
            self.reject_item_command(frame, hero, 0);
            return;
        };
        let Some(instance) = self.creep_camps.item_instances.get(&instance_id).cloned() else {
            self.reject_item_command(frame, hero, 0);
            return;
        };
        let target_ok = target == EntityId::NONE || self.is_alive(target);
        let category = self.defs.item_shop().item_category(instance.item_def);
        let portal_item = self.defs.item_shop().is_town_portal_item(instance.item_def);
        if instance.holder != Some(hero)
            || instance.charges == 0
            || instance.cooldown_frames != 0
            || !target_ok
            || category.is_none()
            || portal_item
        {
            self.reject_item_command(frame, hero, 0);
            return;
        }
        // 提交：道具效果链走既有结算服务，不携带技能运行态上下文。
        let effect_target = if target == EntityId::NONE {
            hero
        } else {
            target
        };
        // 块三十七：优先按对齐后的 `item_def` 查冻结定义表 `item_effects`
        // （R7.6 已注入 / 已对齐 / 已进哈希的通道），缺键回退实例自带
        // `effect`；synthetic 默认两者同值、既有行为逐字节不变（ADR 0002）。
        let canonical = self.defs.item_shop().canonical_item_def(instance.item_def);
        let effect = self
            .defs
            .item_shop()
            .item_effect(canonical)
            .unwrap_or(instance.effect);
        self.apply_effect(effect_target, &effect, None);
        // R6.4 / 块三十二：属性书永久加成按道具实例 `item_def` 查冻结登记，
        // 命中则给持有英雄应用（与英雄升级同构、作用既有权威字段）；
        // 未登记 / 默认空表时既有道具使用行为逐字节不变（ADR 0002）。
        if let Some(bonus) = self.defs.item_shop().tome_bonus(instance.item_def) {
            self.apply_tome_bonus(hero, bonus);
        }
        // 共享冷却按定义层实例组整数帧推进（同名多实例不共用充能）。
        let group = self.defs.item_shop().item_cooldown_group(instance.item_def);
        let group_frames = self
            .defs
            .item_shop()
            .constants
            .default_cooldown_frames
            .max(1);
        let held: Vec<EntityId> = bag.slots.iter().flatten().copied().collect();
        for held_id in held {
            let Some(held_instance) = self.creep_camps.item_instances.get_mut(&held_id) else {
                continue;
            };
            if self
                .defs
                .item_shop()
                .item_cooldown_group(held_instance.item_def)
                != group
            {
                continue;
            }
            held_instance.cooldown_frames = held_instance.cooldown_frames.max(group_frames);
        }
        let charges = instance.charges.saturating_sub(1);
        let consumable = category == Some(ItemCategory::Consumable);
        // 块三十五：消耗品 / 属性书类在使用时把 ItemDef 属性修正落到
        // 持有英雄（与 `tome_bonus` 同位置）；永久宝物在拾取 / 购买
        // 获得时已应用，类别互斥不重复累加。
        if consumable {
            self.apply_item_stat_mods(hero, instance_id, instance.item_def);
        }
        if charges == 0 && consumable {
            self.creep_camps.item_instances.remove(&instance_id);
            let mut bag = bag;
            bag.set(slot, None);
            self.item_shop.bags.insert(hero, bag);
        } else if let Some(state) = self.creep_camps.item_instances.get_mut(&instance_id) {
            state.charges = charges;
        }
        self.record_item_fact(
            frame,
            ItemShopFactKind::Use,
            hero,
            instance_id,
            slot,
            effect_target,
            0,
            instance.item_def,
        );
        self.push_event(frame, hero, EventKind::ItemUsed);
    }

    /// 丢弃道具回无主地面物品（R1.1 / R6.2 / R7.5）。
    ///
    /// 同一 `EntityId` 实例身份与剩余充能 / 冷却「转交也不能刷新」，
    /// 位置由英雄当前确定性整数坐标给出，重新登记 `ground_items` / `neutral`。
    pub(super) fn submit_drop(
        &mut self,
        hero: EntityId,
        instance_id: EntityId,
        player: u8,
        frame: Frame,
    ) {
        if !self.is_actionable(hero, player) {
            self.reject_item_command(frame, hero, 0);
            return;
        }
        let bag = self.item_bag(hero);
        let Some(slot) = bag.slot_of(instance_id) else {
            self.reject_item_command(frame, hero, 0);
            return;
        };
        let Some(instance) = self.creep_camps.item_instances.get(&instance_id).cloned() else {
            self.reject_item_command(frame, hero, 0);
            return;
        };
        if instance.holder != Some(hero) {
            self.reject_item_command(frame, hero, 0);
            return;
        }
        let (x, y) = self
            .units
            .get(&hero)
            .map(|unit| (unit.x.raw(), unit.y.raw()))
            .unwrap_or((0, 0));
        // 块三十六：丢弃 → 失去持有，按实例账本精确回退属性修正。
        self.revert_item_stat_mods(hero, instance_id);
        if let Some(state) = self.creep_camps.item_instances.get_mut(&instance_id) {
            state.holder = None;
            state.slot = None;
        }
        let mut bag = bag;
        bag.set(slot, None);
        self.item_shop.bags.insert(hero, bag);
        self.creep_camps.ground_items.insert(
            instance_id,
            GroundItemState {
                item_def: instance.item_def,
                camp: 0,
                x,
                y,
                instance: instance_id,
            },
        );
        self.creep_camps
            .neutral
            .insert(instance_id, NeutralCategory::GroundItemOwnerless);
        self.record_item_fact(
            frame,
            ItemShopFactKind::Discard,
            hero,
            instance_id,
            slot,
            instance_id,
            0,
            instance.item_def,
        );
        self.push_event(frame, hero, EventKind::ItemDiscarded);
    }

    /// 两英雄间移交同一实例；目标满包或源格不符显式拒绝（R6.2 / R7.5）。
    pub(super) fn submit_transfer(
        &mut self,
        from_hero: EntityId,
        to_hero: EntityId,
        instance_id: EntityId,
        player: u8,
        frame: Frame,
    ) {
        if !self.is_actionable(from_hero, player) || !self.is_actionable(to_hero, player) {
            self.reject_item_command(frame, from_hero, 0);
            return;
        }
        let source = self.item_bag(from_hero);
        let Some(source_slot) = source.slot_of(instance_id) else {
            self.reject_item_command(frame, from_hero, 0);
            return;
        };
        let Some(instance) = self.creep_camps.item_instances.get(&instance_id).cloned() else {
            self.reject_item_command(frame, from_hero, 0);
            return;
        };
        let target = self.item_bag(to_hero);
        let Some(target_slot) = target.first_free_slot() else {
            self.reject_item_command(frame, from_hero, 0);
            return;
        };
        if instance.holder != Some(from_hero) || from_hero == to_hero {
            self.reject_item_command(frame, from_hero, 0);
            return;
        }
        // 块三十六：移交源失去持有 → 按账本回退；目标获得持有 → 稍后
        // 成对应用（否则加成凭空消失；消耗品留到使用时、不提前应用）。
        self.revert_item_stat_mods(from_hero, instance_id);
        let mut source = source;
        let mut target = target;
        source.set(source_slot, None);
        target.set(target_slot, Some(instance_id));
        self.item_shop.bags.insert(from_hero, source);
        self.item_shop.bags.insert(to_hero, target);
        if let Some(state) = self.creep_camps.item_instances.get_mut(&instance_id) {
            state.holder = Some(to_hero);
            state.slot = Some(target_slot);
        }
        // 块三十六：目标获得持有 → 仅永久宝物按类别应用（与拾取 / 购买
        // 同款）；账本已被源回退清零，幂等不冲突。
        if self.defs.item_shop().item_category(instance.item_def) == Some(ItemCategory::Permanent) {
            self.apply_item_stat_mods(to_hero, instance_id, instance.item_def);
        }
        self.record_item_fact(
            frame,
            ItemShopFactKind::Transfer,
            from_hero,
            instance_id,
            target_slot,
            to_hero,
            0,
            instance.item_def,
        );
        self.push_event(frame, from_hero, EventKind::ItemTransferred);
    }

    /// 售卖道具（R7.4 / R9.3）：按实例移出六格背包，精确入账冻结回购价。
    pub(super) fn submit_sell(
        &mut self,
        hero: EntityId,
        instance_id: EntityId,
        shop: u32,
        player: u8,
        frame: Frame,
    ) {
        if !self.is_actionable(hero, player) {
            self.reject_item_command(frame, hero, 0);
            return;
        }
        // R7.4：回购比例与交互距离取自冻结定义注入值（未注入回落 SYNTHETIC_*）。
        // 交互距离判据由冻结商店表的整数坐标驱动，`within_radius` 用
        // `isqrt` 整数数学，MUST NOT 用 `f64` / 墙钟（ADR 0002 §1）。
        let mechanisms = self.defs.melee_mechanisms();
        let repurchase_ratio = mechanisms.repurchase_ratio_percent;
        let repurchase_radius = mechanisms.repurchase_interact_radius_raw;
        let shop_pos = self.defs.item_shop().shop(shop).map(|f| (f.x, f.y));
        let shop_ok = shop_pos.is_some() && self.defs.item_shop().is_shop_def(shop);
        let radius_ok =
            shop_pos.is_some_and(|(x, y)| self.within_radius(hero, x, y, repurchase_radius));
        let bag = self.item_bag(hero);
        let Some(slot) = bag.slot_of(instance_id) else {
            self.reject_item_command(frame, hero, shop);
            return;
        };
        let Some(instance) = self.creep_camps.item_instances.get(&instance_id).cloned() else {
            self.reject_item_command(frame, hero, shop);
            return;
        };
        // 成交价由注入的回购比例真正决定（不再是只登记进运行态）。
        let Some(price) = self
            .defs
            .item_shop()
            .effective_sell_price_with_ratio(instance.item_def, repurchase_ratio)
        else {
            self.reject_item_command(frame, hero, shop);
            return;
        };
        // P18 R7.4：距离外拒单不改资源 / 背包 / 实例（R9.3 / 显式拒单）。
        if !shop_ok || !radius_ok || instance.holder != Some(hero) {
            self.reject_item_command(frame, hero, shop);
            return;
        }
        // 实例移出背包并销毁（不残留可再售卖），黄金精确入账。
        // 块三十六：销毁前按实例账本精确回退属性修正（账本随实例消失）。
        self.revert_item_stat_mods(hero, instance_id);
        self.creep_camps.item_instances.remove(&instance_id);
        let mut bag = bag;
        bag.set(slot, None);
        self.item_shop.bags.insert(hero, bag);
        let economy = self.gameplay.players.entry(player).or_default();
        economy.gold = economy.gold.saturating_add(price);
        // P18 R7.4：固定回购比例 + 交互距离成交登记进权威运行态
        // （按稳定实例 EntityId，进哈希 / 快照 / `first_difference()` 四处）。
        self.melee_mechanisms.repurchases.insert(
            instance_id,
            RepurchaseRecord {
                price,
                ratio_percent: repurchase_ratio,
            },
        );
        self.record_item_fact(
            frame,
            ItemShopFactKind::Sell,
            hero,
            instance_id,
            slot,
            EntityId::new(shop_fixture_id(shop)).unwrap_or(EntityId::NONE),
            price,
            instance.item_def,
        );
        self.push_event(frame, hero, EventKind::ItemSold);
    }

    /// 按「友方主城分类」定义层数据驱动选稳定目标（结论 7 / R1.2）。
    /// 按稳定 `EntityId` 顺序取第一个存活、归属本族、被登记为主城分类的实体。
    pub(super) fn friendly_town_hall_target(&self, player: u8) -> Option<EntityId> {
        for (&entity, &def_id) in &self.item_shop.town_halls {
            if !self.defs.item_shop().is_town_hall_def(def_id) {
                continue;
            }
            if self
                .units
                .get(&entity)
                .is_some_and(|unit| unit.alive && unit.owner == player)
            {
                return Some(entity);
            }
        }
        None
    }

    /// 回城卷轴独立命令（R7.1 / 结论 7）：目标按友方主城分类选出，
    /// 无可用友方主城显式拒单、不扣次数；施法帧 / 目标 / 次数作独立
    /// 权威状态。单英雄传送，MUST NOT 与大法师 MassTeleport 群体传送混淆。
    pub(super) fn submit_town_portal(
        &mut self,
        hero: EntityId,
        instance_id: EntityId,
        player: u8,
        frame: Frame,
    ) {
        if !self.is_actionable(hero, player) {
            self.reject_item_command(frame, hero, 0);
            return;
        }
        let bag = self.item_bag(hero);
        let Some(slot) = bag.slot_of(instance_id) else {
            self.reject_item_command(frame, hero, 0);
            return;
        };
        let Some(instance) = self.creep_camps.item_instances.get(&instance_id).cloned() else {
            self.reject_item_command(frame, hero, 0);
            return;
        };
        let constants = self.defs.item_shop().constants;
        let uses = self.item_shop.portal_uses.get(&hero).copied().unwrap_or(0);
        let portal_item = self.defs.item_shop().is_town_portal_item(instance.item_def);
        if instance.holder != Some(hero)
            || !portal_item
            || instance.charges < constants.town_portal_charge_cost
            || instance.cooldown_frames != 0
            || uses >= constants.town_portal_max_uses
            || self.item_shop.casts.contains_key(&hero)
        {
            self.reject_item_command(frame, hero, 0);
            return;
        }
        let Some(target) = self.friendly_town_hall_target(player) else {
            // 无可用友方主城：显式拒单，不扣次数、不生成半传送状态。
            self.record_item_fact(
                frame,
                ItemShopFactKind::TownPortalCancel,
                hero,
                instance_id,
                slot,
                EntityId::NONE,
                0,
                instance.item_def,
            );
            self.push_event(frame, hero, EventKind::TownPortalCancelled);
            return;
        };
        let (target_x, target_y) = self
            .units
            .get(&target)
            .map(|unit| (unit.x.raw(), unit.y.raw()))
            .unwrap_or((0, 0));
        self.item_shop.casts.insert(
            hero,
            TownPortalCast {
                caster: hero,
                instance: instance_id,
                slot,
                target,
                target_x,
                target_y,
                start_frame: frame.value(),
                remaining_frames: constants.town_portal_cast_frames.max(1),
                total_frames: constants.town_portal_cast_frames.max(1),
            },
        );
        self.item_shop
            .portal_uses
            .insert(hero, uses.saturating_add(1));
        self.record_item_fact(
            frame,
            ItemShopFactKind::TownPortalStart,
            hero,
            instance_id,
            slot,
            target,
            0,
            instance.item_def,
        );
        self.push_event(frame, hero, EventKind::TownPortalStarted);
    }

    /// 回城施法取消 / 中断结算（R7.5）：清理施法状态、按冻结定义结算
    /// 次数与充能、不产生半传送位置。
    pub(super) fn cancel_town_portal(&mut self, hero: EntityId, frame: Frame) {
        let Some(cast) = self.item_shop.casts.remove(&hero) else {
            self.reject_item_command(frame, hero, 0);
            return;
        };
        let cost = self.defs.item_shop().constants.town_portal_charge_cost;
        self.consume_portal_charge(hero, &cast, cost);
        self.record_item_fact(
            frame,
            ItemShopFactKind::TownPortalCancel,
            hero,
            cast.instance,
            cast.slot,
            cast.target,
            0,
            0,
        );
        self.push_event(frame, hero, EventKind::TownPortalCancelled);
    }

    /// 按冻结定义扣回城卷轴充能；消耗品用完移除实例（R7.1 / R7.5）。
    pub(super) fn consume_portal_charge(
        &mut self,
        hero: EntityId,
        cast: &TownPortalCast,
        cost: u32,
    ) {
        let Some(instance) = self.creep_camps.item_instances.get(&cast.instance).cloned() else {
            return;
        };
        let charges = instance.charges.saturating_sub(cost);
        let consumable = self.defs.item_shop().item_category(instance.item_def)
            == Some(ItemCategory::Consumable);
        if charges == 0 && consumable {
            self.creep_camps.item_instances.remove(&cast.instance);
            let mut bag = self.item_bag(hero);
            bag.set(cast.slot, None);
            self.item_shop.bags.insert(hero, bag);
        } else if let Some(state) = self.creep_camps.item_instances.get_mut(&cast.instance) {
            state.charges = charges;
        }
    }

    /// 回城施法帧阶段：按稳定 `EntityId` 顺序递减整数帧；主城被毁 /
    /// 持有者被打断（阵亡 / 眩晕）显式取消；到 0 完成单英雄整数坐标传送。
    pub(super) fn advance_town_portals(&mut self, frame: Frame) {
        let heroes: Vec<EntityId> = self.item_shop.casts.keys().copied().collect();
        for hero in heroes {
            let Some(cast) = self.item_shop.casts.get(&hero).copied() else {
                continue;
            };
            let owner = self.units.get(&hero).map(|unit| unit.owner).unwrap_or(0);
            let target_ok = self
                .friendly_town_hall_target(owner)
                .is_some_and(|target| target == cast.target);
            let holder_ok = self.is_actionable(hero, owner);
            if !target_ok || !holder_ok {
                self.cancel_town_portal(hero, frame);
                continue;
            }
            let remaining = cast.remaining_frames.saturating_sub(1);
            if remaining != 0 {
                if let Some(state) = self.item_shop.casts.get_mut(&hero) {
                    state.remaining_frames = remaining;
                }
                continue;
            }
            // 完成：只在完成时写整数坐标，不产生半传送位置（R7.5）。
            self.item_shop.casts.remove(&hero);
            if let Some(unit) = self.units.get_mut(&hero) {
                unit.x = SimFixed::from_raw(cast.target_x);
                unit.y = SimFixed::from_raw(cast.target_y);
                unit.order = Order::Idle;
                unit.pending.clear();
                unit.goal = None;
                unit.path.clear();
                unit.path_index = 0;
                unit.blocked_frames = 0;
                unit.group = 0;
            }
            let cost = self.defs.item_shop().constants.town_portal_charge_cost;
            self.consume_portal_charge(hero, &cast, cost);
            self.record_item_fact(
                frame,
                ItemShopFactKind::TownPortalComplete,
                hero,
                cast.instance,
                cast.slot,
                cast.target,
                0,
                0,
            );
            self.push_event(frame, hero, EventKind::TownPortalCompleted);
        }
    }

    /// 系统级市场刷新通知入队（幂等由 `refresh_batches` 保证，R8.6 / Q6）。
    pub(super) fn submit_refresh_market(
        &mut self,
        shop: u32,
        batch: u32,
        player: u8,
        frame: Frame,
    ) {
        let registered =
            self.defs.item_shop().shop(shop).is_some() && self.defs.item_shop().is_shop_def(shop);
        if player != NEUTRAL_OWNER || !registered {
            self.reject_item_command(
                frame,
                EntityId::new(shop_fixture_id(shop)).unwrap_or(EntityId::NONE),
                shop,
            );
            return;
        }
        // 只入队，RNG 消费推迟到帧阶段按稳定顺序执行（ADR 0002 §3-4）。
        self.item_shop
            .pending_refreshes
            .insert((frame.value(), shop, batch));
    }

    /// 市场刷新帧阶段：复用 P8.5c match-owned 整数 LCG 事件驱动流
    /// （`rng_state` / `rng_draws` / `next_rng_seq`）+ 显式消费序列契约，
    /// 按稳定 `(frame, shop, batch)` 顺序消费，同一批次幂等不重复消费。
    pub(super) fn advance_market_refresh(&mut self, frame: Frame) {
        let due: Vec<(u64, u32, u32)> = self
            .item_shop
            .pending_refreshes
            .iter()
            .copied()
            .filter(|(scheduled, _, _)| *scheduled <= frame.value())
            .collect();
        for key in due {
            self.item_shop.pending_refreshes.remove(&key);
            let (scheduled, shop, batch) = key;
            if self.item_shop.refresh_batches.contains(&(shop, batch)) {
                continue; // 幂等：同批次已消费，不再消耗随机码。
            }
            let Some(shop_def) = self.defs.item_shop().shop(shop).cloned() else {
                continue;
            };
            // 复用同一 match-owned 整数 LCG 事件驱动流（seed 随快照）。
            let rng_before = self.creep_camps.rng_state;
            let rng_after = next_rng(rng_before);
            self.creep_camps.rng_state = rng_after;
            let seq = self.creep_camps.next_rng_seq;
            self.creep_camps.next_rng_seq = seq.saturating_add(1);
            let shelf_ids: Vec<u32> = shop_def.shelf_ids.iter().copied().collect();
            let picked = if shelf_ids.is_empty() {
                None
            } else {
                Some(shelf_ids[(rng_after % shelf_ids.len() as u64) as usize])
            };
            let picked_def =
                picked.and_then(|id| self.defs.item_shop().shelf(id).map(|s| s.item_def));
            self.creep_camps.rng_draws.insert(
                seq,
                RngDraw {
                    seq,
                    frame: scheduled,
                    creep: EntityId::new(shop_fixture_id(shop)).unwrap_or(EntityId::NONE),
                    table: shop,
                    set: batch,
                    rng_before,
                    rng_after,
                    roll: rng_after,
                    picked: picked_def,
                },
            );
            self.item_shop.refresh_draws.insert(
                seq,
                ShopRefreshDraw {
                    seq,
                    frame: scheduled,
                    shop,
                    batch,
                    rng_before,
                    rng_after,
                    roll: rng_after,
                    picked,
                },
            );
            self.item_shop.refresh_batches.insert((shop, batch));
            let count = self
                .item_shop
                .refresh_counts
                .get(&shop)
                .copied()
                .unwrap_or(0);
            self.item_shop
                .refresh_counts
                .insert(shop, count.saturating_add(1));
            // 刷新清单：按稳定货架 id 顺序把库存补到冻结上限（确定性整数）。
            for shelf_id in shelf_ids {
                if let Some(shelf) = self.defs.item_shop().shelf(shelf_id).copied() {
                    self.item_shop.stock.insert(shelf_id, shelf.stock_max);
                }
            }
            self.record_item_fact(
                frame,
                ItemShopFactKind::MarketRefresh,
                EntityId::NONE,
                EntityId::NONE,
                u8::MAX,
                EntityId::new(shop_fixture_id(shop)).unwrap_or(EntityId::NONE),
                0,
                shop,
            );
            self.push_event_raw(frame, shop_fixture_id(shop), EventKind::MarketRefreshed);
        }
    }

    /// P8.5d 帧阶段总入口：购买事务提交 / 回城施法 / 市场刷新按稳定顺序推进。
    pub(super) fn advance_item_shop(&mut self, frame: Frame) {
        // 阶段顺序固定：所有命令面在阶段 7 已完成提交，此处只执行效果链。
        self.advance_purchases(frame);
        self.advance_town_portals(frame);
        self.advance_market_refresh(frame);
    }

    /// P9 / Q4 族特色机制逐 tick 确定性结算（30 Hz 整数帧）。
    ///
    /// 结算前记录事实序号，结算后把新增事实按稳定 `seq` 顺序转成只读
    /// `EventKind` 事实事件供表现层消费；历史事件 MUST NOT 进权威哈希
    /// （ADR 0002 §5-6）。fog 可见性由 `fog_of_war` 权威态结算，本方法
    /// MUST NOT 把 fog 可见性写进 `faction_mechanics`（R10.5 / §0.3 T3）。
    pub(super) fn advance_faction_mechanics(&mut self, frame: Frame) {
        self.advance_faction_mechanics_frame(frame);
        self.advance_faction_mechanics_auras();
        self.advance_faction_mechanics_abilities();
        self.advance_faction_mechanics_moon_wells();
    }

    pub(super) fn advance_faction_mechanics_frame(&mut self, frame: Frame) {
        let before = self.faction_mechanics.next_fact_seq;
        let constants = *self.defs.faction_mechanics();
        self.faction_mechanics.settle(frame.value(), &constants);
        let after = self.faction_mechanics.next_fact_seq;
        let new_facts: Vec<(EntityId, FactionFactKind)> = self
            .faction_mechanics
            .facts
            .range(before..after)
            .map(|(_, fact)| (fact.entity, fact.kind))
            .collect();
        for (entity, kind) in new_facts {
            self.push_event(frame, entity, fact_event_kind(kind));
            // R1.5：金矿采集结算事实此前只登记事件、未落权威资源；注入
            // 开启后按金矿实体的拥有者把黄金写入既有 `PlayerEconomy.gold`
            // （默认 0 中性、既有行为逐字节不变）。
            if matches!(kind, FactionFactKind::MineSettled) {
                let per_settle = self.defs.melee_mechanisms().combat.mine_gold_per_settle;
                if per_settle > 0 {
                    let owner = self
                        .units
                        .get(&entity)
                        .map(|unit| unit.owner)
                        .unwrap_or(NEUTRAL_OWNER);
                    if owner != NEUTRAL_OWNER {
                        let economy = self.gameplay.players.entry(owner).or_default();
                        economy.gold = economy.gold.saturating_add(per_settle);
                    }
                }
            }
        }
        // R10.3：回血条件此前只累计 `RegenRecord.accumulated` 与登记事实，
        // 从未把恢复量写入单位生命值。注入开启后按本帧查表（`applies`
        // 与 `settle()` 同输入、确定性一致）把恢复写入既有权威字段
        // `UnitState.hp` 并封顶 `max_hp`（默认 0 中性、既有行为逐字节不变）。
        let regen_hp = self.defs.melee_mechanisms().combat.regen_hp_per_tick;
        if regen_hp > 0 {
            let phase = self.faction_mechanics.day_night.phase;
            let blight_present = !self.faction_mechanics.blight_cells.is_empty();
            let targets: Vec<EntityId> = self
                .faction_mechanics
                .regen
                .iter()
                .filter(|(_, record)| record.condition.applies(phase, blight_present))
                .map(|(&id, _)| id)
                .collect();
            for id in targets {
                if let Some(unit) = self.units.get_mut(&id) {
                    if unit.alive {
                        let cap = unit.max_hp;
                        unit.hp = unit.hp.saturating_add(regen_hp).min(cap);
                    }
                }
            }
        }
    }

    pub(super) fn advance_faction_mechanics_auras(&mut self) {
        // 块十三 R7.1 / R6：光环受益集 `aura_beneficiaries` 此前只由施法
        // 登记进权威状态 / 哈希 / 快照、从未被结算消费。注入开启后按稳定
        // `EntityId` 顺序给受益单位每帧写既有 `UnitState.hp` 与
        // `UnitGameplayState.mana` 并各自封顶（默认全 0 中性、既有行为
        // 逐字节不变）。同一单位出现在多个光环集时先去重再结算，避免
        // 重复施加；数值 `[待核]`、运行时读本机导出数据、不入库（ADR
        // 0001 / 0004），不新增权威字段 / 帧阶段。
        let combat = self.defs.melee_mechanisms().combat.clone();
        if combat.aura_regen_hp_per_tick > 0 || combat.aura_regen_mana_per_tick > 0 {
            let beneficiaries: BTreeSet<EntityId> = self
                .gameplay
                .abilities
                .aura_beneficiaries
                .values()
                .flat_map(|set| set.beneficiaries.iter().copied())
                .collect();
            for id in beneficiaries {
                if let Some(unit) = self.units.get_mut(&id) {
                    if unit.alive {
                        if combat.aura_regen_hp_per_tick > 0 {
                            let cap = unit.max_hp;
                            unit.hp = unit
                                .hp
                                .saturating_add(combat.aura_regen_hp_per_tick)
                                .min(cap);
                        }
                        if combat.aura_regen_mana_per_tick > 0 {
                            let cap = unit.gameplay.max_mana;
                            unit.gameplay.mana = unit
                                .gameplay
                                .mana
                                .saturating_add(combat.aura_regen_mana_per_tick)
                                .min(cap);
                        }
                    }
                }
            }
        }
        // 块十四 R5 / R6：区域状态 `zones` 此前只由施法登记进权威状态 /
        // 哈希 / 快照、逐帧只做过期移除，从未对受益单位产生持续效果。
        // 注入开启后按稳定 `EntityId` 顺序给 `zone.beneficiaries` 单位
        // 每帧写既有 `UnitState.hp`（伤害封底 1、恢复封顶 `max_hp`，
        // 默认全 0 中性、既有行为逐字节不变）。同一单位出现在多个区域
        // 时先去重；按施法时登记的受益集结算、非每帧重算区域几何，
        // 属 `[取舍]` 近似。伤害只落 HP、MUST NOT 绕过既有
        // `notify_creep_death` 单一死亡登记，故不触发击杀收益 / 掉落 /
        // 经验结算；数值 `[待核]`、不入库（ADR 0001 / 0004）。
        if combat.zone_damage_per_tick > 0 || combat.zone_regen_hp_per_tick > 0 {
            let targets: BTreeSet<EntityId> = self
                .gameplay
                .abilities
                .zones
                .values()
                .flat_map(|zone| zone.beneficiaries.iter().copied())
                .collect();
            for id in targets {
                if let Some(unit) = self.units.get_mut(&id) {
                    if unit.alive {
                        if combat.zone_damage_per_tick > 0 {
                            unit.hp = unit.hp.saturating_sub(combat.zone_damage_per_tick).max(1);
                        }
                        if combat.zone_regen_hp_per_tick > 0 {
                            let cap = unit.max_hp;
                            unit.hp = unit
                                .hp
                                .saturating_add(combat.zone_regen_hp_per_tick)
                                .min(cap);
                        }
                    }
                }
            }
        }
    }

    pub(super) fn advance_faction_mechanics_abilities(&mut self) {
        let combat = self.defs.melee_mechanisms().combat.clone();
        // 块二十三 R5 / R6：链式弹跳 `chains` 与点 / 范围 / 方向目标
        // `point_targets` 此前只由施法登记进权威状态 / 哈希 / 快照、逐帧
        // 仅做过期移除，从未对单位产生效果。注入开启后分别解析成稳定
        // `EntityId` 命中集合（去重），给存活单位每帧写既有 `UnitState.hp`
        // （伤害封底 1、默认全 0 中性、既有行为逐字节不变），两类伤害源
        // 各扣一次、同一单位可同时被两者命中。`chains` 直接命中
        // `chain.target`；`point_targets` 按目标形态分流：`Entity` 直命中、
        // `Point` / `Area` 用既有整数 `within_radius` 几何、`Direction`
        // 以施法者坐标为起点 + 注入半径近似（无点坐标，属 `[取舍]`）；
        // `Area` 自带 `radius_raw` 优先于注入回落值。伤害只落 HP、MUST NOT
        // 绕过既有 `notify_creep_death` 单一死亡登记，故不触发击杀收益 /
        // 掉落 / 经验结算；数值 `[待核]`、运行时读本机合法导出数据、
        // 不入库（ADR 0001 / 0004）、不新增权威字段 / 帧阶段。
        // C17 D2：链式扣血改由 `is_wave_frame(chain)` 的 30 Hz 整数帧
        // 整除关系门控，命中金额按 `wave_hop_amount()` 的 `wave_field()`
        // 真值派生；[取舍] 无真值 / 无 `levels` / 合成 fixture 时门恒开、
        // 金额回落既有 `combat.chain_bounce_damage_per_tick` 常量，
        // 逐字节回落 C16 链。`BTreeMap<EntityId, i64>` 以稳定链 ID 序
        // 首次命中去重、再按稳定 `EntityId` 序扣血，单一死亡登记口径不变。
        if combat.chain_bounce_damage_per_tick > 0 {
            let mut amounts: BTreeMap<EntityId, i64> = BTreeMap::new();
            for chain in self.gameplay.abilities.chains.values() {
                let truth = wave_hop_amount(&self.defs, &self.gameplay, &self.units, chain);
                let wave_frame =
                    truth.map_or(true, |_| crate::ability_wave_field::is_wave_frame(chain));
                if !wave_frame {
                    continue;
                }
                amounts
                    .entry(chain.target)
                    .or_insert(truth.unwrap_or(combat.chain_bounce_damage_per_tick));
            }
            for (id, amount) in amounts {
                if let Some(unit) = self.units.get_mut(&id) {
                    if unit.alive {
                        unit.hp = unit.hp.saturating_sub(amount).max(1);
                    }
                }
            }
        }
        if combat.point_target_damage_per_tick > 0 {
            let radius = combat.point_target_radius_raw.max(0);
            let mut targets: BTreeSet<EntityId> = BTreeSet::new();
            for point in self.gameplay.abilities.point_targets.values() {
                match point.target {
                    AbilityTargetKind::Entity(id) => {
                        targets.insert(id);
                    }
                    AbilityTargetKind::Point { x, y } | AbilityTargetKind::Area { x, y, .. } => {
                        let r = point.target.radius_raw(radius);
                        for &id in self.units.keys() {
                            if self.within_radius(id, x, y, r) {
                                targets.insert(id);
                            }
                        }
                    }
                    AbilityTargetKind::Direction { .. } => {
                        if let Some(caster) = self.units.get(&point.caster) {
                            let (cx, cy) = (caster.x.raw(), caster.y.raw());
                            for &id in self.units.keys() {
                                if self.within_radius(id, cx, cy, radius) {
                                    targets.insert(id);
                                }
                            }
                        }
                    }
                }
            }
            for id in targets {
                if let Some(unit) = self.units.get_mut(&id) {
                    if unit.alive {
                        unit.hp = unit
                            .hp
                            .saturating_sub(combat.point_target_damage_per_tick)
                            .max(1);
                    }
                }
            }
        }
        // 块二十四 R6：变身状态 `transformations` 此前只由施法登记进权威
        // 状态 / 哈希 / 快照、逐帧仅做过期移除，从未对单位产生效果。注入
        // 开启后按稳定 `EntityId` 序给变身单位写既有 `UnitState.hp`：
        // 伤害 = `state_code × transform_damage_per_state_code`（封底 1）、
        // 恢复 = `state_code × transform_regen_hp_per_state_code`（封顶
        // `max_hp`），两类效果各算一次、`state_code == 0` 的登记跳过，
        // 默认全 0 中性门控不进、既有行为逐字节不变。按 `state_code`
        // 分档属变身形态持续效果的结构近似 `[取舍]`、非原版变身属性
        // 切换语义；伤害只落 HP、MUST NOT 绕过既有 `notify_creep_death`
        // 单一死亡登记，故不触发击杀收益 / 掉落 / 经验结算；数值
        // `[待核]`、运行时读本机合法导出数据、不入库（ADR 0001 / 0004）、
        // 不新增权威字段 / 帧阶段。
        if combat.transform_damage_per_state_code > 0
            || combat.transform_regen_hp_per_state_code > 0
        {
            let states: Vec<(EntityId, u8)> = self
                .gameplay
                .abilities
                .transformations
                .iter()
                .map(|(&entity, state)| (entity, state.state_code))
                .collect();
            for (entity, state_code) in states {
                let code = i64::from(state_code);
                if code <= 0 {
                    continue;
                }
                let damage = code.saturating_mul(combat.transform_damage_per_state_code.max(0));
                let regen = code.saturating_mul(combat.transform_regen_hp_per_state_code.max(0));
                if let Some(unit) = self.units.get_mut(&entity) {
                    if unit.alive {
                        if damage > 0 {
                            unit.hp = unit.hp.saturating_sub(damage).max(1);
                        }
                        if regen > 0 {
                            let cap = unit.max_hp;
                            unit.hp = unit.hp.saturating_add(regen).min(cap);
                        }
                    }
                }
            }
        }
        // 块二十八 R6：被动 proc 订阅 `passive_procs` 此前只由施法登记进
        // 权威状态 / 哈希 / 快照、逐帧仅做过期移除与随机流登记，从未对单位
        // 产生持续效果。注入开启后按稳定 `(EntityId, DefId)` 序收集
        // `(订阅单位, random)` 二元组并去重（同一单位多订阅只算一次；
        // 确定性订阅与随机订阅各算一次），写既有 `UnitState.hp`：确定性
        // 订阅伤害（封底 1）、随机订阅恢复（封顶 `max_hp`）。默认全 0
        // 中性门控不进、既有行为逐字节不变；按 `random` 布尔分档属持续
        // 效果的结构近似 `[取舍]`、非原版被动 proc 触发语义。伤害只落
        // HP、MUST NOT 绕过既有 `notify_creep_death` 单一死亡登记，故不
        // 触发击杀收益 / 掉落 / 经验结算；数值 `[待核]`、运行时读本机
        // 合法导出数据、不入库（ADR 0001 / 0004）、不新增权威字段 / 帧阶段。
        if combat.passive_proc_damage_per_tick > 0
            || combat.passive_proc_random_regen_hp_per_tick > 0
        {
            let subscriptions: BTreeSet<(EntityId, bool)> = self
                .gameplay
                .abilities
                .passive_procs
                .iter()
                .map(|(&(unit, _), state)| (unit, state.random))
                .collect();
            for (id, random) in subscriptions {
                if let Some(unit) = self.units.get_mut(&id) {
                    if unit.alive {
                        if random && combat.passive_proc_random_regen_hp_per_tick > 0 {
                            let cap = unit.max_hp;
                            unit.hp = unit
                                .hp
                                .saturating_add(combat.passive_proc_random_regen_hp_per_tick)
                                .min(cap);
                        } else if !random && combat.passive_proc_damage_per_tick > 0 {
                            unit.hp = unit
                                .hp
                                .saturating_sub(combat.passive_proc_damage_per_tick)
                                .max(1);
                        }
                    }
                }
            }
        }
        // 块二十八 R6：Buff 分类登记 `buff_categories` 此前只由 BuffStat /
        // Stun 结算登记进权威状态 / 哈希 / 快照、由 RemoveBuffCategory 移除，
        // 从未对单位产生持续效果。注入开启后按稳定 `EntityId` 序，以
        // 「有效分类数」（排除 `BuffCategory::None`）为缩放系数写既有
        // `UnitState.hp`：伤害 = `有效分类数 × buff_category_damage_per_tick`
        // （封底 1）、恢复 = `有效分类数 × buff_category_regen_hp_per_tick`
        // （封顶 `max_hp`），两类效果各算一次；空集合 / 仅 `None` 分类不计入。
        // 默认全 0 中性门控不进、既有行为逐字节不变；按分类数缩放属持续
        // 效果的结构近似 `[取舍]`、非原版 Buff 语义。伤害只落 HP、MUST NOT
        // 绕过既有 `notify_creep_death` 单一死亡登记；数值 `[待核]`、运行时
        // 读本机合法导出数据、不入库（ADR 0001 / 0004）、不新增权威字段 /
        // 帧阶段。
        if combat.buff_category_damage_per_tick > 0 || combat.buff_category_regen_hp_per_tick > 0 {
            let entries: Vec<(EntityId, i64)> = self
                .gameplay
                .abilities
                .buff_categories
                .iter()
                .map(|(&id, categories)| {
                    let count = categories
                        .iter()
                        .filter(|category| **category != BuffCategory::None)
                        .count() as i64;
                    (id, count)
                })
                .filter(|(_, count)| *count > 0)
                .collect();
            for (id, count) in entries {
                let damage = count.saturating_mul(combat.buff_category_damage_per_tick.max(0));
                let regen = count.saturating_mul(combat.buff_category_regen_hp_per_tick.max(0));
                if let Some(unit) = self.units.get_mut(&id) {
                    if unit.alive {
                        if damage > 0 {
                            unit.hp = unit.hp.saturating_sub(damage).max(1);
                        }
                        if regen > 0 {
                            let cap = unit.max_hp;
                            unit.hp = unit.hp.saturating_add(regen).min(cap);
                        }
                    }
                }
            }
        }
    }

    pub(super) fn advance_faction_mechanics_moon_wells(&mut self) {
        // 块三十一 R10.3：月亮井存量消耗生命周期。开关 `moon_well_charges > 0`
        // 时，既有 `moon_wells` 值语义为「该井剩余存量份数」；按稳定
        // `EntityId` 序遍历每口井，逐帧消耗一份给井 owner 受伤存活友方恢复
        // 既有 `moon_well_restore` 量（封顶 `max_hp`），存量归零后不再恢复。
        // 默认 charges=0 时本段不进、既有行为逐字节不变（ADR 0002）。
        // 不新增权威字段 / 帧阶段 / 命令面 / proto / 快照形状 / 版本号。
        let charges = self.defs.melee_mechanisms().combat.moon_well_charges;
        let restore = self.defs.faction_mechanics().moon_well_restore.max(0);
        if charges > 0 && restore > 0 {
            let wells: Vec<EntityId> = self.faction_mechanics.moon_wells.keys().copied().collect();
            // 本帧已恢复的单位集合（局部、不进权威状态 / 哈希 / 快照）：
            // 同帧多口井按稳定 `EntityId` 序分散到不同受伤友方，避免同一
            // 单位被多口井重复恢复；每帧重新为空，确定性由稳定序保证。
            let mut restored: BTreeSet<EntityId> = BTreeSet::new();
            for well in wells {
                let remaining = self
                    .faction_mechanics
                    .moon_wells
                    .get(&well)
                    .copied()
                    .unwrap_or(0);
                if remaining <= 0 {
                    continue;
                }
                let owner = self
                    .units
                    .get(&well)
                    .map(|unit| unit.owner)
                    .unwrap_or(NEUTRAL_OWNER);
                // 按稳定 `EntityId` 序找第一个受伤存活友方（井自身不自我恢复、
                // 本帧已恢复过的单位跳过）。
                let mut target = None;
                for (&id, unit) in &self.units {
                    if id != well
                        && !restored.contains(&id)
                        && unit.alive
                        && unit.owner == owner
                        && unit.hp < unit.max_hp
                    {
                        target = Some(id);
                        break;
                    }
                }
                if let Some(id) = target {
                    if let Some(unit) = self.units.get_mut(&id) {
                        let cap = unit.max_hp;
                        unit.hp = unit.hp.saturating_add(restore).min(cap);
                    }
                    restored.insert(id);
                    self.faction_mechanics
                        .moon_wells
                        .insert(well, remaining - 1);
                }
            }
        }
    }

    /// 腐地扩张源登记（R4.6）：登记初始腐地格与扩张进度基准。
    /// 命令入口重新校验实体合法性（ADR 0002 §3 执行时复核）。
    pub(super) fn faction_seed_blight(
        &mut self,
        source: EntityId,
        cell_x: i32,
        cell_y: i32,
        frame: Frame,
    ) {
        self.faction_mechanics.blight_cells.insert((cell_x, cell_y));
        self.faction_mechanics.blight_progress.insert(source, 0);
        self.push_event(frame, source, EventKind::BlightSeeded);
    }

    /// 尸体登记（`:119`）：登记剩余衰减整数帧。命令未指定（0）时回退到
    /// 冻结常量的尸体衰减时长（合成 `[待核]` 值，数据驱动非白名单）。
    pub(super) fn faction_raise_corpse(
        &mut self,
        corpse: EntityId,
        decay_frames: u32,
        frame: Frame,
    ) {
        let fallback = self.defs.faction_mechanics().corpse_decay_frames.max(1);
        let frames = if decay_frames == 0 {
            fallback
        } else {
            decay_frames
        };
        self.faction_mechanics.corpses.insert(corpse, frames);
        self.push_event(frame, corpse, EventKind::CorpseRaised);
    }

    /// 食尸回血 / 召唤骷髅（`:119`）：消费已登记尸体并累计次数；
    /// 尸体未登记则显式拒绝、不静默降级。
    pub(super) fn faction_consume_corpse(
        &mut self,
        consumer: EntityId,
        corpse: EntityId,
        frame: Frame,
    ) {
        if self.faction_mechanics.corpses.remove(&corpse).is_some() {
            let counter = self
                .faction_mechanics
                .corpse_consumptions
                .entry(consumer)
                .or_insert(0);
            *counter = counter.saturating_add(1);
            // R1.5：食尸此前只累计次数 / 登记事件、未落权威生命值；注入
            // 开启后按可注入量给 consumer 恢复既有 `UnitState.hp` 并封顶
            // `max_hp`（默认 0 中性、既有行为逐字节不变）。
            let heal = self.defs.melee_mechanisms().combat.corpse_consume_hp;
            if heal > 0 {
                if let Some(unit) = self.units.get_mut(&consumer) {
                    if unit.alive {
                        let cap = unit.max_hp;
                        unit.hp = unit.hp.saturating_add(heal).min(cap);
                    }
                }
            }
            self.push_event(frame, consumer, EventKind::CorpseConsumed);
        } else {
            self.push_event(frame, consumer, EventKind::FactionMechanicRejected);
        }
    }

    /// 诅咒金矿绑定（R1.5）。
    pub(super) fn faction_haunt_mine(&mut self, mine: EntityId, frame: Frame) {
        self.faction_mechanics.mines.insert(
            mine,
            MineRecord {
                kind: MineKind::Haunted,
                progress_frames: 0,
            },
        );
        self.push_event(frame, mine, EventKind::GoldMineHaunted);
    }

    /// 缠绕金矿绑定（R1.5）。
    pub(super) fn faction_entangle_mine(&mut self, mine: EntityId, frame: Frame) {
        self.faction_mechanics.mines.insert(
            mine,
            MineRecord {
                kind: MineKind::Entangled,
                progress_frames: 0,
            },
        );
        self.push_event(frame, mine, EventKind::GoldMineEntangled);
    }

    /// 古树扎根 / 拔根状态切换（R1.2 定义层数据驱动）。
    pub(super) fn faction_set_ancient_root(
        &mut self,
        ancient: EntityId,
        rooted: bool,
        player: u8,
        frame: Frame,
    ) {
        if self.uses_rooted_building_rules() {
            if !self.is_actionable(ancient, player)
                || !self
                    .units
                    .get(&ancient)
                    .is_some_and(|unit| self.building_uprootable(unit.def_id) == Some(true))
            {
                return;
            }
            if rooted {
                // 本帧移动积分已完成，只撤销后续活动、追加订单和延迟群移。
                self.stop_unit(ancient);
                self.cancel_group_member(ancient);
            }
        }
        self.faction_mechanics
            .rooted_ancients
            .insert(ancient, rooted);
        self.push_event(frame, ancient, EventKind::AncientRootChanged);
    }

    /// 月亮井登记（R10.3）。命令未指定（0）时回退到冻结常量的月亮井
    /// 单次恢复量（合成 `[待核]` 值，数据驱动非白名单）。
    pub(super) fn faction_bind_moon_well(&mut self, well: EntityId, restore: i64, frame: Frame) {
        let fallback = self.defs.faction_mechanics().moon_well_restore;
        let amount = if restore == 0 { fallback } else { restore };
        // 块三十一 R10.3：存量模式开关开启时，既有 `moon_wells` 值语义切换
        // 为「该井剩余存量份数」，由 `advance_faction_mechanics` 逐帧消耗，
        // 不再在绑定时一次性恢复（消除「使用 / 存量消耗未承接」边界）。
        // 默认 charges=0 时走下列既有路径、既有行为逐字节不变（ADR 0002）。
        let charges = self.defs.melee_mechanisms().combat.moon_well_charges;
        if charges > 0 {
            self.faction_mechanics
                .moon_wells
                .insert(well, charges.max(0));
            self.push_event(frame, well, EventKind::MoonWellBound);
            return;
        }
        self.faction_mechanics.moon_wells.insert(well, amount);
        // R3.4 / R10.3：月亮井此前只登记恢复量 / 发事件、未落权威生命值；
        // 开关开启后按井 owner 给存活友方单位恢复既有 `UnitState.hp`
        // 并封顶 `max_hp`（默认关闭、既有行为逐字节不变）。使用命令面 /
        // 存量消耗未承接，属绑定触发一次的结构接线。
        let auto_restore = self.defs.melee_mechanisms().combat.moon_well_auto_restore;
        let owner = self
            .units
            .get(&well)
            .map(|unit| unit.owner)
            .unwrap_or(NEUTRAL_OWNER);
        if auto_restore && amount > 0 && owner != NEUTRAL_OWNER {
            let allies: Vec<EntityId> = self
                .units
                .iter()
                .filter(|(_, unit)| unit.alive && unit.owner == owner)
                .map(|(&id, _)| id)
                .collect();
            for id in allies {
                if let Some(unit) = self.units.get_mut(&id) {
                    let cap = unit.max_hp;
                    unit.hp = unit.hp.saturating_add(amount).min(cap);
                }
            }
        }
        self.push_event(frame, well, EventKind::MoonWellBound);
    }

    /// 隐身目标判定登记（R10.4 / S3，玩法机制，非 fog 可见性）。
    pub(super) fn faction_set_stealth(&mut self, unit: EntityId, cloaked: bool, frame: Frame) {
        let record = self.faction_mechanics.stealth.entry(unit).or_default();
        record.cloaked = cloaked;
        record.night_only = false;
        self.push_event(frame, unit, EventKind::StealthTargetChanged);
    }

    /// 反隐单位登记（R10.4）。
    pub(super) fn faction_register_detector(&mut self, unit: EntityId, frame: Frame) {
        self.faction_mechanics.detectors.insert(unit);
        self.push_event(frame, unit, EventKind::DetectorRegistered);
    }

    /// 夜间隐身候选登记 / 移除（S3）。
    pub(super) fn faction_set_night_cloak(&mut self, unit: EntityId, enabled: bool, frame: Frame) {
        if enabled {
            self.faction_mechanics.night_cloak.insert(unit);
            let record = self.faction_mechanics.stealth.entry(unit).or_default();
            record.night_only = true;
        } else {
            self.faction_mechanics.night_cloak.remove(&unit);
            if let Some(record) = self.faction_mechanics.stealth.get_mut(&unit) {
                record.night_only = false;
            }
        }
        self.push_event(frame, unit, EventKind::NightCloakChanged);
    }

    /// 视线阻挡机制输入登记（R5.6，MUST NOT 存 fog 可见性派生结果）。
    pub(super) fn faction_mark_sight_blocker(
        &mut self,
        blocker: EntityId,
        blocking: bool,
        frame: Frame,
    ) {
        if blocking {
            self.faction_mechanics.sight_blockers.insert(blocker);
        } else {
            self.faction_mechanics.sight_blockers.remove(&blocker);
        }
        self.push_event(frame, blocker, EventKind::SightBlockerChanged);
    }

    /// 野怪睡眠登记（R8.4）。
    pub(super) fn faction_set_creep_sleep(
        &mut self,
        creep: EntityId,
        sleeps_at_night: bool,
        frame: Frame,
    ) {
        self.faction_mechanics
            .creep_sleep
            .insert(creep, sleeps_at_night);
        self.push_event(frame, creep, EventKind::CreepSleepRegistered);
    }

    /// 回血条件定义层枚举登记（R10.3，非族名硬编码）。
    pub(super) fn faction_set_regen_condition(
        &mut self,
        unit: EntityId,
        condition: RegenCondition,
        frame: Frame,
    ) {
        self.faction_mechanics.regen.insert(
            unit,
            RegenRecord {
                condition,
                accumulated: 0,
            },
        );
        self.push_event(frame, unit, EventKind::RegenConditionChanged);
    }
}
