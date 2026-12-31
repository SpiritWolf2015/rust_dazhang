use super::*;
use crate::ability_aura_deep_effects::{
    AuraDeepLedger, AuraUnitView, aura_deep_plan, aura_state_flags,
};
use crate::ability_targeting::zone_radius_raw;
use crate::gameplay::AbilityLevelDef;

/// C13：取已学等级真值（与 C10 `level_at` 同口径，越界钳到 `levels` 范围）。
///
/// 只由既有 `defs.abilities()` 与 `gameplay.abilities.ability_levels` 派生，
/// 零新增权威运行态字段；返回值只借用冻结定义（ADR 0002）。
fn cast_level<'a>(
    defs: &'a FrozenDefinitions,
    gameplay: &WorldGameplayState,
    ability: DefId,
    caster: EntityId,
) -> Option<&'a AbilityLevelDef> {
    let learned = gameplay
        .abilities
        .ability_levels
        .get(&(caster, ability))
        .copied()
        .unwrap_or(0);
    defs.abilities()
        .get(&ability)
        .and_then(|def| crate::ability_targeting::learned_level_at(def, learned))
}

/// C13：施法掩码（无等级真值 / 缺表为 0，中性夹具恒放行）。
fn cast_targs_mask(
    defs: &FrozenDefinitions,
    gameplay: &WorldGameplayState,
    ability: DefId,
    caster: EntityId,
) -> u64 {
    cast_level(defs, gameplay, ability, caster).map_or(0, |level| level.targs_mask)
}

/// C13：两消费点共用的目标允许判据（纯派生，零新增权威运行态字段）。
///
/// 参数全部取自既有权威单位状态与冻结定义层分类；`mask == 0` 时恒放行，
/// 中性夹具逐字节回落 C12 链。只影响技能目标池 / beneficiaries，
/// MUST NOT 改 `Move` 命令可移动性过滤（R1.4）。
fn admitted_target(
    defs: &FrozenDefinitions,
    units: &BTreeMap<EntityId, UnitState>,
    caster: EntityId,
    candidate: EntityId,
    mask: u64,
) -> bool {
    if mask == 0 {
        return true;
    }
    let Some(caster_unit) = units.get(&caster) else {
        return true;
    };
    let Some(unit) = units.get(&candidate) else {
        return true;
    };
    let ally = caster_unit.owner == unit.owner;
    let hostile = !ally;
    let role = defs.faction_unit_roles().get(&unit.def_id);
    let is_hero = unit.gameplay.hero.is_some();
    // [取舍] 权威单位结构无 `is_flying` 字段，用定义层攻击类型码派生的
    // 飞行分类作最近判据，与 `unit_combat_codes` 同口径、不凭空造字段。
    let attack_code = defs.combat_type_codes(unit.def_id).map_or(
        (candidate.value() % LEGACY_TYPE_DERIVE_BASE as u64) as usize,
        |(attack, _)| attack as usize,
    );
    let is_flying = defs.melee_mechanisms().combat.is_flying(attack_code);
    crate::ability_targeting::target_admitted(
        mask,
        role,
        is_hero,
        is_flying,
        ally,
        hostile,
        candidate == caster,
    )
}

/// C13：由冻结定义、权威等级与单位状态派生已学等级和目标允许受益者集合。
///
/// 纯只读派生、零新增权威运行态字段；`mask == 0` 时 `admitted_target`
/// 恒放行，中性夹具逐字节回落 C12 链，与另两个 C13 消费点同源。
fn cast_truth<'a>(
    defs: &'a FrozenDefinitions,
    gameplay: &WorldGameplayState,
    units: &BTreeMap<EntityId, UnitState>,
    context: AbilityEffectContext,
) -> (Option<&'a AbilityLevelDef>, BTreeSet<EntityId>) {
    let level = cast_level(defs, gameplay, context.ability, context.caster);
    let mask = level.map_or(0, |level| level.targs_mask);
    let beneficiaries: BTreeSet<EntityId> = units
        .iter()
        .filter_map(|(&id, unit)| unit.alive.then_some(id))
        .filter(|&id| admitted_target(defs, units, context.caster, id, mask))
        .collect();
    (level, beneficiaries)
}

/// C15：由既有 `ZoneState.beneficiaries` 派生波次受益者数。
///
/// 按 `BTreeMap<EntityId, ZoneState>` 稳定键序取同技能区域的
/// `BTreeSet<EntityId>` 受益集并去重，纯只读派生、零新增权威运行态字段；
/// `Zone` 结算点写入该受益集，`Wave` / `AreaDamage` 两处伤害结算点经
/// 本文件级 helper 消费同一真值（同源且稳定序一致）。
pub(super) fn wave_beneficiary_count(
    zones: &BTreeMap<EntityId, ZoneState>,
    ability: DefId,
) -> usize {
    let mut ids = BTreeSet::new();
    for zone in zones.values() {
        if zone.ability == ability {
            ids.extend(zone.beneficiaries.iter().copied());
        }
    }
    ids.len()
}

/// C31 B1：由既有 `ZoneState` 按稳定 `EntityId` 序派生波心几何。
///
/// 波心取同技能首个区域（与 `apply_extended_ability_effect()` 的
/// `context.target.point()` / `zone_radius_raw()` 同源）的
/// `(x, y, radius_raw)`；无区域时回落到中性原点与冻结常量半径。
/// 纯只读派生、零新增权威运行态字段 / 帧阶段 / `f64` / 独立随机源，
/// 不触四处同步与三版本号。
pub(super) fn wave_center(
    zones: &BTreeMap<EntityId, ZoneState>,
    ability: DefId,
    fallback_radius: i64,
) -> (i64, i64, i64) {
    zones
        .values()
        .find(|zone| zone.ability == ability)
        .map_or((0, 0, fallback_radius.max(0)), |zone| {
            (zone.x, zone.y, zone.radius_raw.max(0))
        })
}

/// C15：三结算点同源的 `landWave` 均分 / 建筑减伤文件级 helper。
///
/// `WaveField` 只由既有等级真值派生，建筑分类只取既有
/// `FactionUnitRole.is_building`；无 `maxDamage` 声明 / 无受益者 / 缺表 /
/// 中性夹具由 `settled_wave_damage()` 逐字节回落 `effect.amount.max(0)`
/// （C11/C12 口径）。逐帧调度仍走既有 `EffectDef.duration_frames` 与
/// `ZoneState.remaining`（30 Hz 整数帧），不引 `tick(dt)` 秒制 / `f64` /
/// 独立随机源 / 新权威字段；本 helper 不进 `apply_ability_effect()` 函数体。
fn wave_settled_damage(
    defs: &FrozenDefinitions,
    units: &BTreeMap<EntityId, UnitState>,
    zones: &BTreeMap<EntityId, ZoneState>,
    effect: &EffectDef,
    level: Option<&AbilityLevelDef>,
    target: EntityId,
    ability: DefId,
    center: (i64, i64, i64),
) -> i64 {
    let field = level.map(|level| {
        crate::ability_wave_field::wave_field(
            level,
            defs.ability_system().constants.point_radius_raw,
        )
    });
    let beneficiaries = wave_beneficiary_count(zones, ability);
    let is_building = units
        .get(&target)
        .and_then(|unit| defs.faction_unit_roles().get(&unit.def_id))
        .is_some_and(|role| role.is_building);
    // C31 B1：形状只由既有权威状态（等级真值 / 单位坐标 / 最大生命 /
    // 波心几何）派生，零新增权威字段；缺表 / 未登记 code / 中性夹具
    // 返回 `None`，`shape=None` 分支逐字节回落 C30 链。
    let (center_x, center_y, target_radius) = center;
    let shape = level.and_then(|level| {
        let unit = units.get(&target)?;
        crate::ability_wave_settlement_shapes::wave_settlement_shape(
            ability,
            level,
            unit.max_hp,
            unit.x.raw().saturating_sub(center_x),
            unit.y.raw().saturating_sub(center_y),
            target_radius,
        )
    });
    crate::ability_wave_field::settled_wave_damage_shaped(
        field.as_ref(),
        effect.amount,
        beneficiaries,
        is_building,
        shape.as_ref(),
    )
}

/// C17 D1：`ChainState` 波次 / 跳跃预算的单一派生出口（文件级纯 helper）。
///
/// `Wave` 经 `wave_chain_field()` → `wave_field()` → `wave_schedule()`
/// 取波数 / 间隔，`ChainBounce` 经 `chain_hop_count()` 取 C10 `Chain`
/// 目标数、`duration_frames` 取效果段整数帧；两分支都由
/// `ability_wave_field.rs` 的纯函数折 30 Hz 预算，无第二套口径。
/// 无等级真值 / 缺表 / 合成 fixture MUST 逐字节回落 C16 链
/// （`chain_bounces.max(1)` / `zone_frames.max(1)`）。[取舍] 消费点取
/// 返回元组的 `.0` / `.1` 两次调用同一纯 helper，保持
/// `apply_ability_effect()` 既有 196 行代码预算；`ChainState` 结构 /
/// 四处同步 / `compute_defs_hash` 布局 / 三版本号一律不动。
fn wave_chain_budget(
    behavior: BehaviorKind,
    effect: &EffectDef,
    level: Option<&AbilityLevelDef>,
    constants: crate::ability_system::AbilitySystemConstants,
) -> (u32, u32) {
    let fallback = (constants.chain_bounces.max(1), constants.zone_frames.max(1));
    match behavior {
        BehaviorKind::Wave => {
            let Some(field) =
                crate::ability_wave_field::wave_chain_field(level, constants.point_radius_raw)
            else {
                return fallback;
            };
            crate::ability_wave_field::wave_chain_frames(&field, effect.duration_frames)
        }
        BehaviorKind::ChainBounce => {
            let Some(hops) = crate::ability_wave_field::chain_hop_count(level) else {
                return fallback;
            };
            crate::ability_wave_field::chain_hop_frames(hops, effect.duration_frames)
        }
        _ => fallback,
    }
}

impl RtsMatch {
    /// R6.4 / 块三十三：按敏捷（等级派生 `hero_attributes` + 属性书永久
    /// `StatMods.bonus_agi`）把攻击间隔基准整数帧缩短为实际间隔；
    /// `base == 0` 返回 0 表示不启用攻速门控、默认中性逐字节不变。
    /// 纯整数运算、无 f64 / 墙钟、不写权威状态（ADR 0002）。
    pub(super) fn attack_interval_frames(&self, attacker: EntityId) -> u32 {
        let combat = &self.defs.melee_mechanisms().combat;
        if combat.base_attack_interval_frames == 0 {
            return 0;
        }
        let Some(unit) = self.units.get(&attacker) else {
            return 0;
        };
        let level = unit.gameplay.hero.map(|hero| hero.level).unwrap_or(0);
        let (_, agility, _) = combat.hero_attributes(level);
        let agility = agility.saturating_add(unit.gameplay.stat_mods.bonus_agi);
        combat.attack_interval(agility)
    }

    /// R6.4 / 块三十三：攻速冷却门控。按本帧攻击对的稳定顺序、每个
    /// attacker 同帧只处理一次：`attack_cooldown_frames > 0` 递减并跳过；
    /// 归零则允许攻击、并把冷却重置为 `interval - 1`（使实际间隔恰为
    /// `interval` 个整数帧）。`interval <= 1` 时不写冷却、保持每帧可攻击。
    /// 默认中性由调用方短路、不进入本方法（ADR 0002）。
    pub(super) fn gate_attacks_by_cooldown(
        &mut self,
        attacks: &[(EntityId, EntityId)],
    ) -> Vec<(EntityId, EntityId)> {
        let mut ready = Vec::new();
        let mut seen: BTreeSet<EntityId> = BTreeSet::new();
        for &(attacker, target) in attacks {
            if !seen.insert(attacker) {
                continue;
            }
            let cooldown = self
                .units
                .get(&attacker)
                .map(|unit| unit.gameplay.attack_cooldown_frames)
                .unwrap_or(0);
            if cooldown > 0 {
                if let Some(unit) = self.units.get_mut(&attacker) {
                    unit.gameplay.attack_cooldown_frames = cooldown - 1;
                }
                continue;
            }
            let interval = self.attack_interval_frames(attacker);
            if interval > 1 {
                if let Some(unit) = self.units.get_mut(&attacker) {
                    unit.gameplay.attack_cooldown_frames = interval - 1;
                }
            }
            ready.push((attacker, target));
        }
        ready
    }

    pub(super) fn resolve_attacks(&mut self, frame: Frame, attacks: &[(EntityId, EntityId)]) {
        // R6.4 / 块三十三：攻速冷却门控只在注入基准间隔 > 0 时启用；
        // 默认中性走原 `attacks` 引用、零拷贝、既有逐帧结算逐字节不变。
        let gated: Vec<(EntityId, EntityId)>;
        let effective: &[(EntityId, EntityId)] = if self
            .defs
            .melee_mechanisms()
            .combat
            .base_attack_interval_frames
            > 0
        {
            gated = self.gate_attacks_by_cooldown(attacks);
            &gated
        } else {
            attacks
        };
        for &(attacker, target) in effective {
            // 存活复核：同帧先死者使后续针对它的攻击失效。
            if !self.is_alive(attacker) || !self.is_alive(target) {
                continue;
            }
            // R10.4 / R10.2：隐身且未被反隐揭示的目标 MUST NOT 被攻击
            // （默认中性关闭、既有行为逐字节不变）。`stealth` 登记隐身态、
            // `detected` 是既有反隐揭示判定结果（帧末结算产出、本帧消费
            // 上一帧值，确定性一致）；被揭示的目标仍可被攻击。
            if self.defs.melee_mechanisms().combat.stealth_blocks_attacks {
                let hidden = self
                    .faction_mechanics
                    .stealth
                    .get(&target)
                    .is_some_and(|record| record.cloaked)
                    && !self.faction_mechanics.detected.contains(&target);
                if hidden {
                    continue;
                }
            }
            let (damage, range, ax, ay) = {
                let unit = self.units.get(&attacker).expect("checked above");
                (
                    unit.attack_damage
                        .saturating_add(unit.gameplay.stat_mods.damage),
                    unit.attack_range.raw(),
                    unit.x.raw(),
                    unit.y.raw(),
                )
            };
            let (tx, ty) = {
                let unit = self.units.get(&target).expect("checked above");
                (unit.x.raw(), unit.y.raw())
            };
            let dx = tx.saturating_sub(ax);
            let dy = ty.saturating_sub(ay);
            let distance = isqrt((dx as i128) * (dx as i128) + (dy as i128) * (dy as i128));
            if distance > range as i128 {
                continue;
            }
            // R5.6 / R10.5：视线阻挡（默认半径 0 不启用、既有行为逐字节
            // 不变）。复用既有 `sight_blockers` 权威集合；按整数椭圆判定
            // 阻挡实体到攻守双方距离之和 <= 双方距离 + 注入半径时视为
            // 阻挡并跳过本次攻击（纯 `isqrt` 整数几何、稳定 EntityId 序、
            // 属结构近似、非原版视线射线算法）。
            let sight_radius = self.defs.melee_mechanisms().combat.sight_blocker_radius_raw;
            if sight_radius > 0 && !self.faction_mechanics.sight_blockers.is_empty() {
                let blockers: Vec<EntityId> = self
                    .faction_mechanics
                    .sight_blockers
                    .iter()
                    .copied()
                    .collect();
                let blocked = blockers.iter().any(|blocker| {
                    self.units.get(blocker).is_some_and(|unit| {
                        if !unit.alive {
                            return false;
                        }
                        let bdx = unit.x.raw().saturating_sub(ax) as i128;
                        let bdy = unit.y.raw().saturating_sub(ay) as i128;
                        let tdx = tx.saturating_sub(unit.x.raw()) as i128;
                        let tdy = ty.saturating_sub(unit.y.raw()) as i128;
                        let d_ab = isqrt(bdx * bdx + bdy * bdy);
                        let d_bt = isqrt(tdx * tdx + tdy * tdy);
                        d_ab.saturating_add(d_bt) <= distance.saturating_add(sight_radius as i128)
                    })
                });
                if blocked {
                    continue;
                }
            }
            // R5.3：攻击类型 × 护甲类型二维克制矩阵查表。类型码由稳定
            // `EntityId` 确定性派生（纯整数、零文件 IO、干净环境可构造）。
            // `damage_outcomes` 保留 p18 的二维查表**结构占位产出**登记
            // （`synthetic_damage_ratio()`，仅诊断、不冒充真值）；真实伤害改用
            // 冻结定义注入倍率（`melee_mechanisms()`，未注入取中性 100%、
            // 注入真值后以真值为准），并**乘入实际伤害结算**（不再只登记）：
            // `apply_effect` 用 `settled_damage`，改变受击方权威生命值。
            // 块三十 R5.3 完整按 DefId：攻击方攻击类型码与受击方护甲类型码
            // 各按自身 `UnitState.def_id` 查定义层类型码表，未命中回落稳定
            // EntityId 派生（码 0..3，命中矩阵前 4×4 原值），无导出表时
            // 既有伤害结算逐字节不变（ADR 0002 / R5.3 / §15 拍板行）。
            let (attack_code, _) = self.unit_combat_codes(attacker);
            let (_, armor_code) = self.unit_combat_codes(target);
            let damage_outcome =
                scale_damage_by_ratio(damage, synthetic_damage_ratio(attack_code, armor_code));
            let matrix_damage = scale_damage_by_ratio(
                damage,
                self.defs
                    .melee_mechanisms()
                    .damage_ratio(attack_code, armor_code),
            );
            // R6.4：英雄敏捷派生护甲 → 减伤（纯函数、不落权威状态）。
            // 只有英雄目标按等级派生；非英雄 / 默认中性恒 ratio=100，
            // 既有伤害结算逐字节不变（ADR 0002）。块三十二：等级派生敏捷
            // 叠加属性书永久敏捷加成（`stat_mods.bonus_agi` 权威账本），
            // 默认 bonus=0 与既有逐字节一致。
            let armor_ratio = self
                .units
                .get(&target)
                .and_then(|unit| {
                    unit.gameplay
                        .hero
                        .map(|state| (state.level, unit.gameplay.stat_mods.bonus_agi))
                })
                .map(|(level, bonus_agi)| {
                    self.defs
                        .melee_mechanisms()
                        .combat
                        .armor_damage_ratio_with_bonus(level, bonus_agi)
                })
                .unwrap_or(100);
            let settled_damage = scale_damage_by_ratio(matrix_damage, armor_ratio);
            self.melee_mechanisms
                .damage_outcomes
                .insert((attacker, target), damage_outcome);
            // 单一结算所有者：攻击不得绕过 Settlement 直接改权威生命值。
            let outcome = self.apply_effect(
                target,
                &EffectDef {
                    kind: EffectKind::Damage,
                    amount: settled_damage,
                    duration_frames: 0,
                },
                None,
            );
            let died = !self.is_alive(target);
            if died {
                self.settle_attack_death(attacker, target, frame);
            }
            if outcome == EffectOutcome::Applied {
                self.push_event(frame, target, EventKind::AttackHit);
            }
            if died {
                self.push_event(frame, target, EventKind::Died);
            }
            // R5.4 溅射 / 弹射：主目标结算后对附近敌人施加递减副伤害
            // （默认中性不触发、注入真值后生效，见 `apply_combat_effects`）。
            self.apply_combat_effects(attacker, target, settled_damage, frame);
        }
    }

    /// 单位被攻击致死的权威后处理（订单 / 路径清理 + 英雄死亡登记 +
    /// 野怪击杀通知）。从 `resolve_attacks` 主循环抽出，供 R5.4 溅射 /
    /// 弹射副伤害击杀时复用同一套登记，避免副目标死亡却漏登记造成状态
    /// 不一致（ADR 0002）。事件顺序仍由调用方保持（AttackHit → Died）。
    pub(super) fn settle_attack_death(
        &mut self,
        attacker: EntityId,
        target: EntityId,
        frame: Frame,
    ) {
        // 沿用现状语义：只清订单 / 路径、不删实体、不判负。
        if let Some(unit) = self.units.get_mut(&target) {
            unit.order = Order::Idle;
            unit.pending.clear();
            unit.goal = None;
            unit.path.clear();
            unit.path_index = 0;
            unit.blocked_frames = 0;
            unit.group = 0;
        }
        // 英雄阵亡登记：整数帧号 + 完整玩法运行态快照（等级 / 经验 /
        // 背包 / 技能登记 / 法力），不删实体、不判负（R6.3 / R11.2）。
        let hero_snapshot = self.units.get(&target).and_then(|unit| {
            unit.gameplay
                .hero
                .map(|_| (unit.gameplay.clone(), unit.owner, unit.max_hp))
        });
        if let Some((gameplay, owner, max_hp)) = hero_snapshot {
            self.register_hero_death(target, frame, gameplay, owner, max_hp);
        }
        // P8.5c：野怪死亡通知进共享结算服务（幂等，Q6 / tasks 4.2）。
        // 击杀方 owner 用于 R8.3 金币结算；MUST NOT 由表现层反写。
        if self.creep_camps.creeps.contains_key(&target) {
            let killer_owner = self
                .units
                .get(&attacker)
                .map(|unit| unit.owner)
                .unwrap_or(NEUTRAL_OWNER);
            self.notify_creep_death(target, attacker, killer_owner);
        }
        // R6.1：击杀敌方（非野怪）单位授予击杀方英雄基础经验（默认
        // `kill_unit_xp=0` 中性、既有行为逐字节不变）。野怪击杀经验由
        // `settle_creep_deaths` 单独结算，MUST NOT 在此重复授予；经验落
        // 在既有权威字段 `HeroState.xp`（已进哈希 / 快照，不新增字段）。
        let kill_xp = self.defs.melee_mechanisms().combat.kill_unit_xp;
        if kill_xp > 0 && !self.creep_camps.creeps.contains_key(&target) {
            let killer_owner = self
                .units
                .get(&attacker)
                .map(|unit| unit.owner)
                .unwrap_or(NEUTRAL_OWNER);
            if killer_owner != NEUTRAL_OWNER {
                let heroes: Vec<EntityId> = self
                    .units
                    .iter()
                    .filter(|(_, unit)| {
                        unit.alive && unit.owner == killer_owner && unit.gameplay.hero.is_some()
                    })
                    .map(|(&id, _)| id)
                    .collect();
                for hero in heroes {
                    if let Some(unit) = self.units.get_mut(&hero) {
                        if let Some(state) = unit.gameplay.hero.as_mut() {
                            state.xp = state.xp.saturating_add(kill_xp);
                        }
                    }
                }
            }
        }
    }

    /// R5.4 溅射 / 弹射副伤害结算（注入优先、默认中性）。
    ///
    /// 按攻击类型码查 [`CombatConstants::attack_mode`]：`Normal` 不触发、
    /// `Splash` 对主目标落点半径内全部敌方存活单位施加固定递减伤害、
    /// `Bounce` 按稳定 `EntityId` 顺序顺延前 N 个目标并逐级递减。副伤害
    /// 一律经 `apply_effect`（单一结算所有者）改变受击方权威生命值，
    /// 击杀复用 `settle_attack_death` 完整登记；默认中性时 mode 全
    /// `Normal`、半径 0、目标 0，既有行为逐字节不变（ADR 0002）。
    pub(super) fn apply_combat_effects(
        &mut self,
        attacker: EntityId,
        primary: EntityId,
        settled_damage: i64,
        frame: Frame,
    ) {
        if settled_damage <= 0 {
            return;
        }
        let (mode, radius, splash_falloff, bounce_targets, bounce_falloff) = {
            let combat = &self.defs.melee_mechanisms().combat;
            let (attack_code, _) = self.unit_combat_codes(attacker);
            (
                combat.attack_mode(attack_code),
                combat.splash_radius_raw,
                combat.splash_falloff_percent,
                combat.bounce_targets,
                combat.bounce_falloff_percent,
            )
        };
        let (limit, cx, cy) = match mode {
            AttackMode::Normal => return,
            AttackMode::Splash => {
                if radius <= 0 {
                    return;
                }
                (
                    usize::MAX,
                    self.units.get(&primary).map(|u| u.x.raw()).unwrap_or(0),
                    self.units.get(&primary).map(|u| u.y.raw()).unwrap_or(0),
                )
            }
            AttackMode::Bounce => {
                if bounce_targets == 0 || radius <= 0 {
                    return;
                }
                (
                    bounce_targets as usize,
                    self.units.get(&primary).map(|u| u.x.raw()).unwrap_or(0),
                    self.units.get(&primary).map(|u| u.y.raw()).unwrap_or(0),
                )
            }
        };
        let secondaries = self.collect_secondary_targets(attacker, primary, cx, cy, radius, limit);
        let mut damage = settled_damage;
        for secondary in secondaries {
            damage = match mode {
                AttackMode::Splash => scale_damage_by_ratio(settled_damage, splash_falloff),
                AttackMode::Bounce => scale_damage_by_ratio(damage, bounce_falloff),
                AttackMode::Normal => 0,
            };
            if damage <= 0 {
                continue;
            }
            let outcome = self.apply_effect(
                secondary,
                &EffectDef {
                    kind: EffectKind::Damage,
                    amount: damage,
                    duration_frames: 0,
                },
                None,
            );
            let died = !self.is_alive(secondary);
            if died {
                self.settle_attack_death(attacker, secondary, frame);
            }
            if outcome == EffectOutcome::Applied {
                self.push_event(frame, secondary, EventKind::AttackHit);
            }
            if died {
                self.push_event(frame, secondary, EventKind::Died);
            }
        }
    }

    /// 收集以 `(cx, cy)` 为圆心、半径内、敌方、存活、非攻击者非主目标的
    /// 单位，按稳定 `EntityId` 顺序取前 `limit` 个（BTreeMap 已有序）。
    /// 半径用 Q47.16 raw 平方距离比较（纯整数，与主攻击射程判据同源）。
    pub(super) fn collect_secondary_targets(
        &self,
        attacker: EntityId,
        primary: EntityId,
        cx: i64,
        cy: i64,
        radius_raw: i64,
        limit: usize,
    ) -> Vec<EntityId> {
        let attacker_owner = self
            .units
            .get(&attacker)
            .map(|u| u.owner)
            .unwrap_or(NEUTRAL_OWNER);
        let radius_sq = (radius_raw as i128).saturating_mul(radius_raw as i128);
        let mut out = Vec::new();
        for (&id, unit) in &self.units {
            if id == attacker || id == primary || !unit.alive || unit.owner == attacker_owner {
                continue;
            }
            let dx = (unit.x.raw().saturating_sub(cx)) as i128;
            let dy = (unit.y.raw().saturating_sub(cy)) as i128;
            let dist_sq = dx.saturating_mul(dx).saturating_add(dy.saturating_mul(dy));
            if dist_sq > radius_sq {
                continue;
            }
            out.push(id);
            if out.len() >= limit {
                break;
            }
        }
        out
    }

    /// R4.5 防御建筑自动索敌（注入开启、默认中性关闭）。
    ///
    /// `speed == 0 && attack_damage > 0` 的不移动且有攻击力的建筑按稳定
    /// `EntityId` 顺序在 `defense_acquisition_range_raw` 内查最近敌人，
    /// 产出的攻击对汇入本帧同一 `attacks` 序列、由 `resolve_attacks`
    /// 统一结算射程 / 伤害 / 死亡（单一结算所有者，ADR 0002）。
    pub(super) fn run_defense_ai(&mut self, attacks: &mut Vec<(EntityId, EntityId)>) {
        let (enabled, radius) = {
            let combat = &self.defs.melee_mechanisms().combat;
            (
                combat.defense_auto_engage,
                combat.defense_acquisition_range_raw,
            )
        };
        if !enabled || radius <= 0 {
            return;
        }
        let ids: Vec<EntityId> = self.units.keys().copied().collect();
        for tower in ids {
            let Some((ax, ay, owner)) = self
                .units
                .get(&tower)
                .filter(|u| u.alive && u.speed.raw() == 0 && u.attack_damage > 0)
                .map(|u| (u.x.raw(), u.y.raw(), u.owner))
            else {
                continue;
            };
            if let Some(enemy) = self.nearest_enemy(tower, owner, ax, ay, radius) {
                attacks.push((tower, enemy));
            }
        }
    }

    /// 既有 `Attack` 命令面的内部订单赋值，供 `apply` 与野怪 AI 共用（D3）。
    pub(super) fn order_attack(
        &mut self,
        attacker: EntityId,
        target: EntityId,
        attacks: &mut Vec<(EntityId, EntityId)>,
    ) {
        if let Some(unit) = self.units.get_mut(&attacker) {
            unit.pending.clear();
            unit.order = Order::Attack { target };
            unit.goal = None;
            unit.path.clear();
            unit.path_index = 0;
            unit.blocked_frames = 0;
            unit.group = 0;
        }
        attacks.push((attacker, target));
    }

    pub(super) fn push_event(&mut self, frame: Frame, entity: EntityId, kind: EventKind) {
        self.push_event_raw(frame, entity.value(), kind);
    }

    /// 供营地 id / 地面物品 id 这类非 `EntityStore` 实体发只读事实事件
    /// （`Event.entity` 是 `u64`，营地实例 id 与地面物品稳定 ID 段直接用）。
    pub(super) fn push_event_raw(&mut self, frame: Frame, entity: u64, kind: EventKind) {
        self.events.push(Event {
            frame: frame.value(),
            sequence: self.next_event_seq,
            entity,
            kind,
        });
        self.next_event_seq += 1;
    }

    /// 从 `UnitState` 构造结算视图；上限字段先复制，避免借用冲突。
    pub(super) fn make_vitals(unit: &mut UnitState) -> Vitals<'_> {
        let max_hp = unit.max_hp;
        Vitals {
            hp: &mut unit.hp,
            max_hp,
            alive: &mut unit.alive,
            mana: &mut unit.gameplay.mana,
            buffs: &mut unit.gameplay.buffs,
            stat_mods: &mut unit.gameplay.stat_mods,
        }
    }

    /// 块三十五 / 三十六：把道具定义的属性修正（`ItemDef.hp_mod` /
    /// `damage_mod`）沿块三十四对齐的 [`FrozenDefinitions::item_identity`]
    /// 查表，经结算服务落到持有英雄的既有权威态 `stat_mods`（与
    /// `apply_upgrade` / 属性书同款）。攻击结算读 `stat_mods.damage`、
    /// 治疗封顶读 `stat_mods.max_hp`，故真值注入后确实进入结算（ADR 0002）。
    /// 块三十六追加：按 `instance_id` 把实际生效值记进实例账本，账本非 0
    /// 时幂等跳过；未对齐 / 未注入定义或修正全 0 时不改动任何权威态、
    /// 账本保持 0（默认中性逐字节不变）。不再「不回退」——丢弃 / 售卖 /
    /// 移交源由 `revert_item_stat_mods` 按账本精确回退。
    pub(super) fn apply_item_stat_mods(
        &mut self,
        hero: EntityId,
        instance_id: EntityId,
        item_def: DefId,
    ) {
        // 账本非 0 表示已应用过，幂等跳过（重复拾取 / 移交不重复累加）。
        if self
            .creep_camps
            .item_instances
            .get(&instance_id)
            .is_some_and(|instance| {
                instance.applied_damage_mod != 0 || instance.applied_hp_mod != 0
            })
        {
            return;
        }
        let Some(def) = self.defs.item_identity(item_def) else {
            return;
        };
        if def.hp_mod == 0 && def.damage_mod == 0 {
            return;
        }
        {
            let Some(unit) = self.units.get_mut(&hero) else {
                return;
            };
            Settlement::apply_stat_mod(&mut Self::make_vitals(unit), def.damage_mod, def.hp_mod);
        }
        // 账本落实际生效值（上面已 return 的路径保持 0）。
        if let Some(instance) = self.creep_camps.item_instances.get_mut(&instance_id) {
            instance.applied_damage_mod = def.damage_mod;
            instance.applied_hp_mod = def.hp_mod;
        }
    }

    /// 块三十六：道具失去持有（丢弃 / 售卖 / 移交源）时按实例账本精确
    /// 回退属性修正并清零账本。账本为 0（未应用 / 中性 / 旧快照恢复）
    /// 时不改动任何权威态；混合累加账本只减该实例贡献，不动科技 / 属性书。
    /// 死亡不挂钩（道具移入 `death_bags` 未销毁、复活时 `stat_mods` 与
    /// 实例一并恢复，语义自洽）；消耗品用完实例销毁、属一次性永久加成。
    pub(super) fn revert_item_stat_mods(&mut self, hero: EntityId, instance_id: EntityId) {
        let Some(instance) = self.creep_camps.item_instances.get(&instance_id) else {
            return;
        };
        let (damage_mod, hp_mod) = (instance.applied_damage_mod, instance.applied_hp_mod);
        if damage_mod == 0 && hp_mod == 0 {
            return;
        }
        {
            let Some(unit) = self.units.get_mut(&hero) else {
                return;
            };
            Settlement::revert_stat_mod(&mut Self::make_vitals(unit), damage_mod, hp_mod);
        }
        if let Some(instance) = self.creep_camps.item_instances.get_mut(&instance_id) {
            instance.applied_damage_mod = 0;
            instance.applied_hp_mod = 0;
        }
    }

    /// 单个效果经统一结算服务落到目标；目标死亡后后续效果返回 `NoEffect`。
    /// P11 新增效果原语转入技能权威运行态目录，旧效果仍只经 `Settlement`。
    pub(super) fn apply_effect(
        &mut self,
        target: EntityId,
        effect: &EffectDef,
        context: Option<AbilityEffectContext>,
    ) -> EffectOutcome {
        if !matches!(
            effect.kind,
            EffectKind::Damage | EffectKind::Heal | EffectKind::BuffStat | EffectKind::Stun
        ) {
            let fallback = AbilityEffectContext {
                caster: target,
                ability: 0,
                target: AbilityTargetKind::Entity(target),
                player: 0,
                frame: 0,
            };
            return self.apply_ability_effect(target, effect, context.unwrap_or(fallback));
        }
        let Self {
            units, gameplay, ..
        } = self;
        let Some(unit) = units.get_mut(&target) else {
            return EffectOutcome::NoEffect;
        };
        let mut vitals = Self::make_vitals(unit);
        let outcome = match effect.kind {
            EffectKind::Damage => Settlement::damage(&mut vitals, effect.amount),
            EffectKind::Heal => Settlement::heal(&mut vitals, effect.amount),
            // BuffStat 经结算同时改属性修正并登记短期 Buff；Stun 登记眩晕 Buff。
            EffectKind::BuffStat => Settlement::stat_mod(&mut vitals, effect),
            EffectKind::Stun => Settlement::buff(&mut vitals, effect),
            _ => EffectOutcome::NoEffect,
        };
        if outcome == EffectOutcome::Applied
            && matches!(effect.kind, EffectKind::BuffStat | EffectKind::Stun)
        {
            gameplay
                .abilities
                .buff_categories
                .entry(target)
                .or_default()
                .insert(BuffCategory::from_effect_kind(effect.kind));
        }
        outcome
    }

    /// C2：新增的八种扩展原语，转交独立消费点以保持既有九分支逐字不变。
    fn is_extended_behavior(behavior: BehaviorKind) -> bool {
        matches!(
            behavior,
            BehaviorKind::Dispel
                | BehaviorKind::AreaDamage
                | BehaviorKind::Wave
                | BehaviorKind::Reveal
                | BehaviorKind::SummonUnit
                | BehaviorKind::Resurrect
                | BehaviorKind::Autocast
                | BehaviorKind::Channel
        )
    }

    /// P11 技能效果原语：按单一行为目录查表分派，只写技能权威运行态；
    /// 生命 / Buff 改写仍经 `Settlement`，不新增独立随机流。
    pub(super) fn apply_ability_effect(
        &mut self,
        target: EntityId,
        effect: &EffectDef,
        context: AbilityEffectContext,
    ) -> EffectOutcome {
        // C2：先按目录查表得到行为种类，扩展原语转交独立消费点，
        // 避免本函数体超出单函数代码预算且保持既有九分支逐字不变。
        let behavior = {
            let behavior_id = self
                .defs
                .abilities()
                .get(&context.ability)
                .map_or(0, |def| def.behavior);
            let Some(behavior) = self
                .defs
                .ability_system()
                .behaviors
                .dispatch_by_effect(effect.kind)
                .or_else(|| {
                    self.defs
                        .ability_system()
                        .behaviors
                        .dispatch_by_id(behavior_id)
                })
            else {
                return EffectOutcome::NoEffect;
            };
            behavior
        };
        if Self::is_extended_behavior(behavior) {
            return self.apply_extended_ability_effect(target, effect, context, behavior);
        }
        let Self {
            units,
            gameplay,
            defs,
            entities,
            ..
        } = self;
        let constants = defs.ability_system().constants;
        // C13：等级真值与目标允许掩码只由既有定义层 / 权威状态派生；
        // 无真值（mask == 0）时恒放行，中性夹具逐字节回落 C12 链。
        let (level, beneficiary_ids) = cast_truth(defs, gameplay, units, context);
        let runtime = &mut gameplay.abilities;

        if behavior == BehaviorKind::Summon {
            let Some(mut summoned) = units.get(&context.caster).cloned() else {
                return EffectOutcome::NoEffect;
            };
            let id = entities.spawn();
            summoned.owner = context.player;
            summoned.hp = constants.summon_hp.max(1);
            summoned.max_hp = summoned.hp;
            summoned.alive = true;
            summoned.order = Order::Idle;
            summoned.pending.clear();
            summoned.goal = None;
            summoned.path.clear();
            summoned.path_index = 0;
            summoned.blocked_frames = 0;
            summoned.group = 0;
            summoned.gameplay = UnitGameplayState::default();
            units.insert(id, summoned);
            runtime.summons.insert(
                id,
                SummonState {
                    summon: id,
                    owner: context.caster,
                    player: context.player,
                    ability: context.ability,
                    remaining: constants.summon_frames.max(1),
                },
            );
            return EffectOutcome::Applied;
        }

        let Some(unit) = units.get_mut(&target) else {
            return EffectOutcome::NoEffect;
        };
        let mut vitals = Self::make_vitals(unit);
        match behavior {
            BehaviorKind::Zone => {
                let id = EntityId::new(runtime.next_zone_id).unwrap_or(EntityId::NONE);
                runtime.next_zone_id = runtime.next_zone_id.saturating_add(1);
                if id == EntityId::NONE {
                    return EffectOutcome::NoEffect;
                }
                let (x, y) = context.target.point();
                // C13：点目标自带半径优先，等级 `area_raw` / `range_raw` 真值
                // 只在点目标未给半径时写入既有 `ZoneState.radius_raw`；
                // `remaining` 与 `beneficiaries` 结构逐字节不动。
                // C15：此处回退半径与 `WaveField.radius_raw` 同源（[取舍]），
                // 写入的 `beneficiaries` 稳定序供 `Wave` / `AreaDamage` 两处
                // 伤害结算点经 `wave_settled_damage()` 同源消费；本分支不
                // 结算伤害、不新增权威字段、不改整数帧调度。
                let radius_raw = zone_radius_raw(context.target, level, constants.point_radius_raw);
                let beneficiaries = beneficiary_ids.iter().copied().take(8).collect();
                runtime.zones.insert(
                    id,
                    ZoneState {
                        id,
                        source: context.caster,
                        ability: context.ability,
                        owner: context.player,
                        x,
                        y,
                        radius_raw,
                        remaining: constants.zone_frames.max(1),
                        beneficiaries,
                    },
                );
                EffectOutcome::Applied
            }
            BehaviorKind::Aura => {
                runtime.aura_beneficiaries.insert(
                    context.caster,
                    AuraBeneficiarySet {
                        source: context.caster,
                        ability: context.ability,
                        beneficiaries: beneficiary_ids,
                    },
                );
                EffectOutcome::Applied
            }
            BehaviorKind::PassiveProc => {
                runtime.passive_procs.insert(
                    (target, context.ability),
                    PassiveProcState {
                        subscribed_frame: context.frame,
                        remaining: u32::MAX,
                        random: false,
                    },
                );
                EffectOutcome::Applied
            }
            BehaviorKind::Transform => {
                runtime.transformations.insert(
                    target,
                    TransformState {
                        ability: context.ability,
                        state_code: effect.duration_frames as u8,
                        remaining: constants.transform_frames.max(1),
                    },
                );
                EffectOutcome::Applied
            }
            BehaviorKind::PointTarget => {
                runtime.point_targets.insert(
                    context.caster,
                    PointTargetState {
                        caster: context.caster,
                        ability: context.ability,
                        target: context.target,
                        frame: context.frame,
                    },
                );
                EffectOutcome::Applied
            }
            BehaviorKind::RemoveBuffCategory => {
                let Some(category) = BuffCategory::from_code(effect.amount as u8) else {
                    return EffectOutcome::NoEffect;
                };
                if category == BuffCategory::None {
                    return EffectOutcome::NoEffect;
                }
                let mut empty = false;
                if let Some(categories) = runtime.buff_categories.get_mut(&target) {
                    categories.remove(&category);
                    empty = categories.is_empty();
                }
                if empty {
                    runtime.buff_categories.remove(&target);
                }
                Settlement::remove_buff_category(&mut vitals, category)
            }
            BehaviorKind::ChainBounce => {
                let id = EntityId::new(runtime.next_chain_id).unwrap_or(EntityId::NONE);
                runtime.next_chain_id = runtime.next_chain_id.saturating_add(1);
                if id == EntityId::NONE {
                    return EffectOutcome::NoEffect;
                }
                runtime.chains.insert(
                    id,
                    ChainState {
                        id,
                        source: context.caster,
                        target: context.target.entity_or(target),
                        ability: context.ability,
                        bounces: wave_chain_budget(behavior, effect, level, constants).0,
                        remaining: wave_chain_budget(behavior, effect, level, constants).1,
                    },
                );
                // C12：逐跳真值取效果链携带的 `EffectDef.amount`（C10 Chain
                // 规则的定点衰减金额），不再用 `constants.chain_damage` 合成常量。
                Settlement::damage(&mut vitals, effect.amount.max(0))
            }
            BehaviorKind::RandomDraw => {
                runtime.passive_procs.insert(
                    (target, context.ability),
                    PassiveProcState {
                        subscribed_frame: context.frame,
                        remaining: u32::MAX,
                        random: true,
                    },
                );
                EffectOutcome::Applied
            }
            _ => EffectOutcome::NoEffect,
        }
    }

    /// C2 扩展原语的统一消费点：复用既有技能权威态字段与 `Settlement`，
    /// 零新增权威运行态字段、不改四处同步（ADR 0002 §5-8）。
    pub(super) fn apply_extended_ability_effect(
        &mut self,
        target: EntityId,
        effect: &EffectDef,
        context: AbilityEffectContext,
        behavior: BehaviorKind,
    ) -> EffectOutcome {
        let constants = self.defs.ability_system().constants;
        let ability = context.ability;
        let frame = context.frame;
        // C13：等级真值与目标允许掩码与 Zone 消费点同源；mask == 0 时恒放行，
        // 中性夹具逐字节回落 C12 链。
        let level = cast_level(&self.defs, &self.gameplay, ability, context.caster);
        let mask = level.map_or(0, |level| level.targs_mask);
        let runtime = &mut self.gameplay.abilities;
        match behavior {
            BehaviorKind::Dispel => {
                let Some(unit) = self.units.get_mut(&target) else {
                    return EffectOutcome::NoEffect;
                };
                let mut vitals = Self::make_vitals(unit);
                runtime.buff_categories.remove(&target);
                Settlement::remove_buff_category(&mut vitals, BuffCategory::Magic)
            }
            BehaviorKind::AreaDamage => {
                // C13：技能目标池判据与链入口同源；未命中不允许时不生成
                // Zone、不结算伤害（mask == 0 时恒放行）。非实体目标由
                // beneficiaries 侧承担，不把回落目标误当实体目标剔除。
                if matches!(context.target, AbilityTargetKind::Entity(_))
                    && !admitted_target(&self.defs, &self.units, context.caster, target, mask)
                {
                    return EffectOutcome::NoEffect;
                }
                let id = EntityId::new(runtime.next_zone_id).unwrap_or(EntityId::NONE);
                runtime.next_zone_id = runtime.next_zone_id.saturating_add(1);
                if id == EntityId::NONE {
                    return EffectOutcome::NoEffect;
                }
                let (x, y) = context.target.point();
                runtime.zones.insert(
                    id,
                    ZoneState {
                        id,
                        source: context.caster,
                        ability,
                        owner: context.player,
                        x,
                        y,
                        // C13：与 Zone 构造点同一区域半径真值合成口径。
                        radius_raw: crate::ability_targeting::zone_radius_raw(
                            context.target,
                            level,
                            constants.point_radius_raw,
                        ),
                        remaining: constants.zone_frames.max(1),
                        beneficiaries: BTreeSet::new(),
                    },
                );
                // C15：与 `Wave` 结算点同源的 `landWave` 均分 / 建筑减伤；
                // 无真值 / 中性夹具由 helper 逐字节回落 C14 链。
                let center = wave_center(&runtime.zones, ability, constants.point_radius_raw);
                let amount = wave_settled_damage(
                    &self.defs,
                    &self.units,
                    &runtime.zones,
                    effect,
                    level,
                    target,
                    ability,
                    center,
                );
                let Some(unit) = self.units.get_mut(&target) else {
                    return EffectOutcome::Applied;
                };
                Settlement::damage(&mut Self::make_vitals(unit), amount)
            }
            BehaviorKind::Wave => {
                // C13：与链入口 / AreaDamage 同一判据，只过滤技能目标池；
                // C15 起伤害金额改由同源 helper 派生（无真值时仍回落 C11 口径）。
                if matches!(context.target, AbilityTargetKind::Entity(_))
                    && !admitted_target(&self.defs, &self.units, context.caster, target, mask)
                {
                    return EffectOutcome::NoEffect;
                }
                let id = EntityId::new(runtime.next_chain_id).unwrap_or(EntityId::NONE);
                runtime.next_chain_id = runtime.next_chain_id.saturating_add(1);
                if id == EntityId::NONE {
                    return EffectOutcome::NoEffect;
                }
                runtime.chains.insert(
                    id,
                    ChainState {
                        id,
                        source: context.caster,
                        target: context.target.entity_or(target),
                        ability,
                        bounces: wave_chain_budget(behavior, effect, level, constants).0,
                        remaining: wave_chain_budget(behavior, effect, level, constants).1,
                    },
                );
                // C11：伤害取效果链携带的槽位真值，不再用合成常量；
                // 未注入 / 无 MetaData 槽位时该 amount 由既有派生路径给出。
                // C15：与 `AreaDamage` 结算点同源的 `WaveField` 真值派生，
                // 按既有区域受益者数均分并仅对建筑施加定点减伤。
                let center = wave_center(&runtime.zones, ability, constants.point_radius_raw);
                let amount = wave_settled_damage(
                    &self.defs,
                    &self.units,
                    &runtime.zones,
                    effect,
                    level,
                    target,
                    ability,
                    center,
                );
                let Some(unit) = self.units.get_mut(&target) else {
                    return EffectOutcome::Applied;
                };
                Settlement::damage(&mut Self::make_vitals(unit), amount)
            }
            BehaviorKind::Reveal => {
                runtime.point_targets.insert(
                    context.caster,
                    PointTargetState {
                        caster: context.caster,
                        ability,
                        target: context.target,
                        frame,
                    },
                );
                EffectOutcome::Applied
            }
            BehaviorKind::SummonUnit | BehaviorKind::Resurrect => {
                let Some(mut summoned) = self.units.get(&context.caster).cloned() else {
                    return EffectOutcome::NoEffect;
                };
                // C7：`UnitID` 派生键指定召唤单位定义，未登记时回落合成常量。
                let unit_def = effect.amount.clamp(0, i64::from(u32::MAX)) as DefId;
                let summoned_def = self.defs.units().get(&unit_def).copied();
                let id = self.entities.spawn();
                summoned.owner = context.player;
                summoned.hp = summoned_def.map_or(constants.summon_hp.max(1), |def| def.hp.max(1));
                summoned.max_hp = summoned.hp;
                summoned.alive = true;
                if let Some(def) = summoned_def {
                    summoned.attack_damage = def.damage;
                }
                summoned.order = Order::Idle;
                summoned.pending.clear();
                summoned.goal = None;
                summoned.path.clear();
                summoned.path_index = 0;
                summoned.blocked_frames = 0;
                summoned.group = 0;
                summoned.gameplay = UnitGameplayState::default();
                self.units.insert(id, summoned);
                runtime.summons.insert(
                    id,
                    SummonState {
                        summon: id,
                        owner: context.caster,
                        player: context.player,
                        ability,
                        remaining: constants.summon_frames.max(1),
                    },
                );
                EffectOutcome::Applied
            }
            BehaviorKind::Autocast => {
                runtime.passive_procs.insert(
                    (target, ability),
                    PassiveProcState {
                        subscribed_frame: frame,
                        remaining: u32::MAX,
                        random: false,
                    },
                );
                EffectOutcome::Applied
            }
            BehaviorKind::Channel => {
                runtime.transformations.insert(
                    target,
                    TransformState {
                        ability,
                        state_code: effect.duration_frames as u8,
                        remaining: constants.transform_frames.max(1),
                    },
                );
                EffectOutcome::Applied
            }
            _ => EffectOutcome::NoEffect,
        }
    }

    /// 法力费用提交事务：与效果执行链分离，失败不产生任何改动。
    pub(super) fn commit_mana_cost(&mut self, caster: EntityId, cost: i64) -> bool {
        let Some(unit) = self.units.get_mut(&caster) else {
            return false;
        };
        Settlement::commit_cost(&mut Self::make_vitals(unit), cost)
    }

    /// 技能效果链：顺序执行；目标中途死亡后由 `Settlement` 自然返回 `NoEffect`，
    /// 已提交的效果不回滚、不重复扣费。
    pub(super) fn apply_ability_effects(&mut self, context: AbilityEffectContext) {
        let target = context.target.entity_or(context.caster);
        // C13：目标允许判据在链入口与 beneficiaries 过滤处共用同一纯函数；
        // mask == 0 时恒放行，中性夹具逐字节回落 C12 链。点 / 范围 / 方向
        // 施法的目标池由 beneficiaries 侧承担（上游 `areaEffectAffects` 形状），
        // MUST NOT 把非实体目标的回落目标（施法者自身）误当实体目标剔除。
        let mask = cast_targs_mask(&self.defs, &self.gameplay, context.ability, context.caster);
        if matches!(context.target, AbilityTargetKind::Entity(_))
            && !admitted_target(&self.defs, &self.units, context.caster, target, mask)
        {
            return;
        }
        // C10：目标极性只由既有权威单位的 owner 与定义层分类表派生，
        // 不新增权威运行态字段；条件规则未激活时逐字节回落 C9 基础链。
        let caster_owner = self.units.get(&context.caster).map(|unit| unit.owner);
        let target_unit = self.units.get(&target);
        let ally = match (caster_owner, target_unit) {
            (Some(caster), Some(target)) => caster == target.owner,
            _ => false,
        };
        let hostile = caster_owner.is_some() && target_unit.is_some() && !ally;
        let undead = target_unit
            .and_then(|unit| self.defs.faction_unit_roles().get(&unit.def_id))
            .is_some_and(|role| role.is_undead);
        let effects = crate::ability_conditional::conditional_effects(
            &self.defs,
            &self.gameplay,
            context.ability,
            context.caster,
            crate::ability_conditional::CastPolarity {
                ally,
                hostile,
                undead,
            },
        );
        // M4：效果组合序列先按稳定码序经既有 `BehaviorCatalog` 分派并登记
        // 权威组合身份 / 分派计数 / R5 真值消费后的伤害 / 升级链快照，
        // 再由既有 `apply_effect()` 消费同一序列（唯一状态所有者写入）。
        let (attack_code, _) = self.unit_combat_codes(context.caster);
        let (_, armor_code) = self.unit_combat_codes(target);
        let ratio = self
            .defs
            .melee_mechanisms()
            .damage_ratio(attack_code, armor_code);
        let hero_level = self
            .units
            .get(&context.caster)
            .and_then(|unit| unit.gameplay.hero.map(|hero| hero.level))
            .unwrap_or(0);
        let skill_points = self
            .gameplay
            .abilities
            .hero_skill_points
            .get(&context.caster)
            .copied()
            .unwrap_or(0);
        let learned_level = self
            .gameplay
            .abilities
            .ability_levels
            .get(&(context.caster, context.ability))
            .copied()
            .unwrap_or(0);
        let learned_total: u32 = self
            .gameplay
            .abilities
            .ability_levels
            .iter()
            .filter(|((unit, _), _)| *unit == context.caster)
            .map(|(_, &level)| level)
            .sum();
        self.ability_effect.settle_composition(
            context.caster,
            context.ability,
            &effects,
            &self.defs.ability_system().behaviors,
            ratio,
            hero_level,
            skill_points,
            learned_level,
            learned_total,
            context.frame,
        );
        for effect in effects {
            self.apply_effect(target, &effect, Some(context));
        }
        // C24：最后 11 个固有盲区 code 的逐 code 分派形状承接。
        // 不改 `conditional_effects()` 等三函数体与签名，只在既有施法
        // 结算点单一追加；缺表 / 未登记 code / 中性夹具逐字节回落 C23 链。
        self.settle_cast_context_action(context);
        // C26：4 条逐 code 波次链规则组的权威波前派生，同一施法结算点
        // 单一追加；缺表 / 未登记 code / 中性夹具逐字节回落 C25 链，
        // 不改 `spellapi_effects()` / `conditional_effects()` 三函数体与签名。
        self.settle_wave_budget_front(context);
        // C27：`getUnit` · `hostile` · `lv` 深层判据 helper 与 6 条逐 code
        // 规则组在既有施法结算点单一追加、单一查表出口；不改
        // `spellapi_effects()` / `spellapi_rules_by_code()` /
        // `conditional_effects()` 三函数体与签名，缺表 / 未登记 code /
        // 中性夹具逐字节回落 C26 链。
        self.settle_deep_predicate(context);
    }

    /// C27：由 6 条逐 code 深层判据规则组 + 运行时注入真值 + 权威单位表
    /// 派生单条权威判据记录，挂 `DeepPredicateRuntimeState.records` 稳定键序。
    ///
    /// `getUnit` 等价的稳定 id 查表由既有 `UnitState` 以稳定 `EntityId` 序
    /// 投影（`team` 取 `owner` 同值、[取舍] 权威单位结构无独立 team 字段）；
    /// C28：联盟矩阵真值取权威运行态 `deep_predicates.alliance`（seed 在
    /// 脚本之前由冻结席位段与权威 owner 注入 grants + written 位图），
    /// 只有未写入的有向对才回落 `a.team !== b.team`（ADR 0004 不冻结）；
    /// 等级门在同一执行器内真读 `cast.hero_level`，门不通过显式失败。
    /// `is_hero` / `is_flying`
    /// 与 `admitted_target()` 同口径由权威状态与定义层分类派生；倍率 /
    /// 缺值保底 / 等级真值全取既有 `level.data[slot]` 与 `data_fixed[slot]`、
    /// 英雄等级取既有权威英雄态，不冻结进编译期默认常量。双门控与
    /// `semantic.value_slot` 派生口径在 `derive_deep_predicate()` 内复用，
    /// 无第二套查表口径、无 `.or_else` 绕过、不新增帧阶段或独立随机源。
    pub(super) fn settle_deep_predicate(&mut self, context: AbilityEffectContext) {
        let Some(def) = self.defs.abilities().get(&context.ability) else {
            return;
        };
        let target = context.target.entity_or(context.caster);
        let Some(target_unit) = self.units.get(&target) else {
            return;
        };
        let role = self.defs.faction_unit_roles().get(&target_unit.def_id);
        let is_hero = target_unit.gameplay.hero.is_some();
        let attack_code = self.defs.combat_type_codes(target_unit.def_id).map_or(
            (target.value() % LEGACY_TYPE_DERIVE_BASE as u64) as usize,
            |(attack, _)| attack as usize,
        );
        let is_flying = self.defs.melee_mechanisms().combat.is_flying(attack_code);
        let units = self
            .units
            .iter()
            .map(|(&id, unit)| {
                (
                    id,
                    crate::ability_deep_predicate_helpers::DeepUnitView {
                        id,
                        owner: unit.owner,
                        team: unit.owner,
                        neutral_passive: false,
                        alive: unit.alive,
                    },
                )
            })
            .collect();
        // C28 / D1：只读投影权威联盟矩阵（不再喂空矩阵中性夹具）。
        let alliance = self.deep_predicates.alliance.clone();
        let learned = self
            .gameplay
            .abilities
            .ability_levels
            .get(&(context.caster, context.ability))
            .copied()
            .unwrap_or(0);
        let rank = learned.max(1);
        let Some(level) = cast_level(&self.defs, &self.gameplay, context.ability, context.caster)
        else {
            return;
        };
        let hero_level = self
            .units
            .get(&context.caster)
            .and_then(|unit| {
                unit.gameplay
                    .hero
                    .as_ref()
                    .map(|hero| i64::from(hero.level))
            })
            .unwrap_or(0);
        let cast = crate::ability_deep_predicate_helpers::DeepPredicateCast {
            code: def.semantic_code,
            caster: context.caster,
            target,
            rank,
            hero_level,
            is_hero,
            is_flying,
            slot_fallback: level.data[2],
            factor_raw: level.data_fixed[3],
            required_level: level.data[6],
            level_skip: level.data[7],
        };
        let inputs = crate::ability_deep_predicate_helpers::DeepPredicateInputs {
            levels: &def.levels,
            units: Some(&units),
            alliance: &alliance,
            role,
            fallback_radius: self.defs.ability_system().constants.point_radius_raw,
        };
        let Some(record) =
            crate::ability_deep_predicate_helpers::derive_deep_predicate(&inputs, cast)
        else {
            return;
        };
        // C28 / D2：等级门在结算 / 学习入口被真实读取。`record` 的
        // `required_hero_level` 非 0 即该 code 走等级门（不再第二次查表），
        // 由 `check_level_gate()` 消费 `required_hero_level()` /
        // `learn_allowed()` / `downgrade_level()` 与权威 `cast.hero_level`；
        // 门不通过登记带英文 `reason=` 的显式失败并立即返回，
        // MUST NOT 静默降级为 `rank=1` / 空判据 / 用 clamped_rank 续跑。
        if record.required_hero_level > 0 {
            let gate_id = self.deep_predicates.level_gate.next_id;
            self.deep_predicates.level_gate.next_id = gate_id.saturating_add(1);
            match crate::ability_deep_predicate_helpers::check_level_gate(&cast) {
                Ok(decision) => {
                    self.deep_predicates
                        .level_gate
                        .decisions
                        .insert(gate_id, decision);
                }
                Err(error) => {
                    self.deep_predicates.level_gate.rejections.insert(
                        gate_id,
                        crate::ability_deep_predicate_helpers::DeepPredicateLevelRejection {
                            code: cast.code,
                            caster: cast.caster,
                            rank: cast.rank,
                            hero_level: cast.hero_level,
                            required_hero_level: record.required_hero_level,
                            reason_code: error.reason_code(),
                        },
                    );
                    return;
                }
            }
        }
        let id = self.deep_predicates.next_id;
        self.deep_predicates.next_id = id.saturating_add(1);
        self.deep_predicates.records.insert(id, record);
    }

    /// C26：由 4 条逐 code 波次链规则组 + 运行时注入的等级真值 + 施法
    /// `ctx` 派生权威波前对象，挂 `WaveFrontRuntimeState.fronts` 稳定键序。
    ///
    /// 双门控（`semantics_by_code()` 白名单 + `wave_chain_field()`
    /// declared 门控）与槽位配对语义在 `derive_wave_front()` 内复用，
    /// 无第二套查表口径；`cap` / 每体金额 / 半径 / 预算 / 距离 /
    /// 速度全由 `level.data[slot]` 运行时注入、不冻结（ADR 0004）。
    /// `ctx.targetId && !ctx.wave` 施法限定、`this.casting` 保存 / 恢复
    /// 与 `w.budget=ctx.wave.budget` 回写由 `WaveFront` 权威字段表达。
    pub(super) fn settle_wave_budget_front(&mut self, context: AbilityEffectContext) {
        let Some(def) = self.defs.abilities().get(&context.ability) else {
            return;
        };
        let code = def.semantic_code;
        let Some(level) =
            cast_level(&self.defs, &self.gameplay, context.ability, context.caster).copied()
        else {
            return;
        };
        let (x, y) = context.target.point();
        let (cx, cy) = self
            .units
            .get(&context.caster)
            .map(|unit| (unit.x.raw(), unit.y.raw()))
            .unwrap_or((0, 0));
        let rank = self
            .gameplay
            .abilities
            .ability_levels
            .get(&(context.caster, context.ability))
            .copied()
            .unwrap_or(0);
        let Some(front) = crate::ability_wave_budget_reentry::derive_wave_front(
            code,
            &level,
            context.ability,
            rank,
            context.caster.value(),
            cx,
            cy,
            x,
            y,
            self.defs.ability_system().constants.point_radius_raw,
            context.target.entity_or(context.caster).value(),
        ) else {
            return;
        };
        let id = self.wave_fronts.next_id;
        self.wave_fronts.next_id = id.saturating_add(1);
        self.wave_fronts.fronts.insert(id, front);
    }

    /// C24：按 `AbilityDef.semantic_code` 查逐 code 分派形状，把施法 `ctx`
    /// 三字段与已学等级槽位真值派生为整数帧权威时效记录。
    ///
    /// 槽位真值运行时读本机合法导出、不冻结（ADR 0004）；`remaining == 0`
    /// 不登记，让中性夹具逐字节回落 C23 链。目标字段只取既有
    /// `AbilityTargetKind` 的实体 / 点形状，不引 `getUnit` 等深层判据。
    pub(super) fn settle_cast_context_action(&mut self, context: AbilityEffectContext) {
        let Some(def) = self.defs.abilities().get(&context.ability) else {
            return;
        };
        let code = def.semantic_code;
        let Some(level) =
            cast_level(&self.defs, &self.gameplay, context.ability, context.caster).copied()
        else {
            return;
        };
        let (x, y) = context.target.point();
        let ctx = crate::ability_cast_context_actions::CastContext {
            target_id: context.target.entity_or(context.caster),
            x,
            y,
        };
        if let Some((key, record)) = crate::ability_cast_context_actions::derive_cast_context_action(
            code,
            level,
            ctx,
            context.caster,
        ) {
            self.gameplay.cast_actions.records.insert(key, record);
        }
    }

    /// 英雄技能学习 / 升级：技能点、等级与 6 级大招由冻结清单与运行态共同校验。
    pub(super) fn learn_ability(&mut self, hero: EntityId, ability: DefId, player: u8) {
        if !self.is_actionable(hero, player) {
            return;
        }
        let Some(entry) = self.defs.ability_system().abilities.get(ability).copied() else {
            return;
        };
        let Some(level) = self
            .units
            .get(&hero)
            .and_then(|unit| unit.gameplay.hero.map(|state| state.level))
        else {
            return;
        };
        // C5：按冻结清单的 `level_req` 数据驱动校验大招 / 普通技能等级需求，
        // 覆盖四族英雄大招与顺延项中立英雄大招，不引入分类白名单。
        if level < u32::from(entry.level_req) {
            return;
        }
        let key = (hero, ability);
        let learned = self
            .gameplay
            .abilities
            .ability_levels
            .get(&key)
            .copied()
            .unwrap_or(0);
        if learned >= u32::from(entry.levels) {
            return;
        }
        let points = self
            .gameplay
            .abilities
            .hero_skill_points
            .entry(hero)
            .or_insert(level.max(1));
        if *points == 0 {
            return;
        }
        *points -= 1;
        self.gameplay
            .abilities
            .ability_levels
            .insert(key, learned.saturating_add(1));
    }

    /// 英雄升级并累积技能点；本期不含 AI 自主升级 / 施法路径。
    pub(super) fn level_up_hero(&mut self, hero: EntityId, player: u8) {
        if !self.is_actionable(hero, player) {
            return;
        }
        // R6.1 等级上限门控（默认 u32::MAX 无上限、注入 10 即经典 1–10 级）。
        // 显式命令与经验自动升级共用同一上限，MUST NOT 出现越级英雄。
        let cap = self.defs.melee_mechanisms().combat.hero_level_cap;
        let level = self
            .units
            .get(&hero)
            .and_then(|unit| unit.gameplay.hero.map(|state| state.level))
            .unwrap_or(0);
        if level >= cap {
            return;
        }
        self.apply_hero_level_up(hero);
    }

    /// 英雄升一级：等级 / 技能点 + R6.4 属性成长（作用在既有权威字段，
    /// 不新增 `UnitState` 槽；`max_hp` / `hp` / `attack_damage` 进
    /// `hash_unit`，`mana` / `max_mana` 进 `UnitGameplayState::hash`，
    /// ADR 0002 四处同步无需改动）。显式命令与经验自动升级共用同一入口。
    pub(super) fn apply_hero_level_up(&mut self, hero: EntityId) {
        let (hp_gain, damage_gain, mana_gain) = {
            let combat = &self.defs.melee_mechanisms().combat;
            // R6.4：三属性按等级纯派生，单级成长换算到既有生命 / 法力
            // 字段（护甲不落权威状态、在结算时派生）；默认全 0 中性。
            let (attr_hp, attr_mana) = combat.attribute_growth_per_level();
            (
                combat.hero_hp_per_level.saturating_add(attr_hp),
                // 块十五 R6.4：力量成长经 `damage_per_str` 换算落进攻击
                // 伤害（默认 0 中性、既有只按 `hero_damage_per_level`
                // 成长的行为逐字节不变）。
                combat
                    .hero_damage_per_level
                    .saturating_add(combat.strength_damage_per_level()),
                combat.hero_mana_per_level.saturating_add(attr_mana),
            )
        };
        if let Some(unit) = self.units.get_mut(&hero) {
            if let Some(state) = unit.gameplay.hero.as_mut() {
                state.level = state.level.saturating_add(1);
            }
            unit.max_hp = unit.max_hp.saturating_add(hp_gain.max(0));
            unit.hp = unit.hp.saturating_add(hp_gain.max(0));
            unit.attack_damage = unit.attack_damage.saturating_add(damage_gain);
            unit.gameplay.mana = unit.gameplay.mana.saturating_add(mana_gain.max(0));
            unit.gameplay.max_mana = unit.gameplay.max_mana.saturating_add(mana_gain.max(0));
        }
        let points = self
            .gameplay
            .abilities
            .hero_skill_points
            .entry(hero)
            .or_insert(1);
        *points = points.saturating_add(1);
    }

    /// R6.4 / 块三十二：属性书永久加成，与 [`Self::apply_hero_level_up`]
    /// 同构——力量 / 智力的换算增量一次性落进既有权威字段
    /// （`max_hp` / `hp` / `attack_damage` / `mana` / `max_mana`），
    /// 敏捷 bonus 只登记在 `stat_mods` 权威账本、由护甲结算派生；
    /// 三属性原始加成同时记入 `stat_mods`，进状态哈希 / 快照 /
    /// `first_difference()`（ADR 0002）。默认中性（空登记）不调用本方法。
    pub(super) fn apply_tome_bonus(&mut self, hero: EntityId, bonus: TomeBonus) {
        let (hp_per_str, damage_per_str, mana_per_int) = {
            let combat = &self.defs.melee_mechanisms().combat;
            (
                combat.hp_per_str,
                combat.damage_per_str,
                combat.mana_per_int,
            )
        };
        let hp_gain = bonus.bonus_str.saturating_mul(hp_per_str).max(0);
        let damage_gain = bonus.bonus_str.saturating_mul(damage_per_str);
        let mana_gain = bonus.bonus_int.saturating_mul(mana_per_int).max(0);
        if let Some(unit) = self.units.get_mut(&hero) {
            {
                let mods = &mut unit.gameplay.stat_mods;
                mods.bonus_str = mods.bonus_str.saturating_add(bonus.bonus_str);
                mods.bonus_agi = mods.bonus_agi.saturating_add(bonus.bonus_agi);
                mods.bonus_int = mods.bonus_int.saturating_add(bonus.bonus_int);
            }
            unit.max_hp = unit.max_hp.saturating_add(hp_gain);
            unit.hp = unit.hp.saturating_add(hp_gain);
            unit.attack_damage = unit.attack_damage.saturating_add(damage_gain);
            unit.gameplay.mana = unit.gameplay.mana.saturating_add(mana_gain);
            unit.gameplay.max_mana = unit.gameplay.max_mana.saturating_add(mana_gain);
        }
    }

    /// 施法（玩家命令与 AI 共用入口）：同源校验 → 费用事务 → 运行态 / 效果链。
    /// 点 / 范围 / 方向目标与实体目标共用同一命令面，不新增 AI 决策源。
    pub(super) fn execute_cast(
        &mut self,
        caster: EntityId,
        ability: DefId,
        target: AbilityTargetKind,
        player: u8,
        frame: Frame,
    ) {
        if !self.is_actionable(caster, player) {
            return;
        }
        if let AbilityTargetKind::Entity(entity) = target {
            if !self.is_alive(entity) {
                return;
            }
        }
        let Some(def) = self.defs.abilities().get(&ability).cloned() else {
            return;
        };
        let on_cooldown = self
            .units
            .get(&caster)
            .and_then(|unit| unit.gameplay.cooldowns.get(&ability))
            .is_some();
        if on_cooldown || !self.commit_mana_cost(caster, def.mana_cost) {
            return;
        }
        if def.cooldown_frames > 0 {
            if let Some(unit) = self.units.get_mut(&caster) {
                unit.gameplay.cooldowns.insert(ability, def.cooldown_frames);
            }
        }
        let context = AbilityEffectContext {
            caster,
            ability,
            target,
            player,
            frame: frame.value(),
        };
        if def.cast_frames > 0 {
            if let Some(unit) = self.units.get_mut(&caster) {
                unit.gameplay.cast = Some(CastRuntime {
                    ability,
                    target: target.entity_or(caster),
                    remaining_frames: def.cast_frames,
                    channel: true,
                });
            }
            self.gameplay.abilities.pending_casts.insert(
                caster,
                PendingAbilityCast {
                    caster,
                    ability,
                    target,
                    player,
                    frame: frame.value(),
                },
            );
            if def.behavior != 0 {
                // C25：三解 side / radius / 整数帧时效由运行时注入的
                // 等级真值派生，不冻结进编译期默认常量（ADR 0004）。
                let (side, radius_raw, duration_frames) = aura_state_flags(def.levels.first());
                self.gameplay.auras.insert(
                    caster.value() as u32,
                    AuraState {
                        source: caster,
                        ability,
                        remaining: def.cast_frames,
                        side,
                        radius_raw,
                        duration_frames,
                    },
                );
            }
        } else {
            self.apply_ability_effects(context);
        }
    }

    /// C25：14 个 `AURA_BUFFS` 光环深层语义的每帧重算派生结算。
    ///
    /// 借上游 `applyAuras`:18081 → `auraSources`:18354-18372 →
    /// `recomputeStats` 逐 kind 派生 → `auraPassHeld`:18450-18460 的
    /// 「每帧重算、按组去重取最强、不叠加」形状：**整体覆盖**派生
    /// stat 账本（MUST NOT 每帧 `saturating_add` 到永久账本），
    /// `dot` 每帧伤害与短时 Buff 旗标均经 `Settlement` 单一所有者，
    /// 稳定 `EntityId` 序由 `BTreeMap` 与 `AuraDeepPlan` 稳定键保证。
    /// 缺表 / 未登记 code / 合成 fixture 计划为空，逐字节回落 C24 链；
    /// 不改 `step()` 阶段顺序、`Settlement` / `notify_creep_death`
    /// 单一死亡登记口径不变（本路径不新增死亡钩子）。
    pub(super) fn settle_aura_deep_effects(&mut self) {
        let auras: Vec<AuraState> = self.gameplay.auras.values().copied().collect();
        let units: Vec<AuraUnitView> = self
            .units
            .iter()
            .map(|(&id, unit)| AuraUnitView {
                id,
                owner: unit.owner,
                alive: unit.alive,
                x_raw: unit.x.raw(),
                y_raw: unit.y.raw(),
                weapon_ranged: unit.gameplay.weapon_ranged,
                max_hp: unit.max_hp.saturating_add(unit.gameplay.stat_mods.max_hp),
                max_mana: unit.gameplay.max_mana,
            })
            .collect();
        let plan = aura_deep_plan(
            &auras,
            &self.defs,
            &self.gameplay.abilities.ability_levels,
            &units,
        );
        // 每帧重算：无命中的单位回落中性账本，命中的单位取同组最强。
        for (&id, unit) in &mut self.units {
            unit.gameplay.stat_mods.aura_deep = plan
                .ledgers
                .get(&id)
                .copied()
                .unwrap_or(AuraDeepLedger::default());
            // 整数刷新时钟逐帧递减（30 Hz 整数帧，不用浮点 timeLeft）。
            for buff in &mut unit.gameplay.buffs {
                buff.refresh_frames = buff.refresh_frames.saturating_sub(1);
            }
        }
        for record in &plan.buffs {
            let Some(unit) = self.units.get_mut(&record.target) else {
                continue;
            };
            let mut vitals = Self::make_vitals(unit);
            Settlement::aura_deep_buff(
                &mut vitals,
                EffectKind::BuffStat,
                record.amount,
                record.duration_frames,
                record.refresh_frames,
                record.undispellable,
            );
        }
        // `dot` 每帧伤害走 `tickBuffs`:17391-17395 等价整数帧结算路径，
        // 金额由运行时注入真值派生、经 `Settlement` 单一所有者改写生命。
        for &(id, amount) in &plan.dots {
            if amount <= 0 {
                continue;
            }
            let Some(unit) = self.units.get_mut(&id) else {
                continue;
            };
            let mut vitals = Self::make_vitals(unit);
            Settlement::damage(&mut vitals, amount);
        }
    }
}
