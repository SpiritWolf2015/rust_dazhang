//! 确定性、与引擎无关的 RTS 模拟内核（P0 骨架 + P2 竖切）。
//!
//! 本 crate 独占权威模拟状态，不依赖渲染、UI、音频、网络、文件加载或墙钟时间。
//!
//! 确定性契约（见 `docs/decisions/0002-determinism.md`）：
//! - 所有权威状态数学只使用 [`fixed::SimFixed`] 整数运算。
//! - 对局按整数逻辑帧推进，调用方不能传入 delta。
//! - 命令按帧冻结后以稳定顺序执行。
//! - 状态哈希使用显式字节编码与稳定 ID 顺序。
//! - 随机流由对局独占，并写入每一份快照。
//!
//! P2 追加（见 `docs/decisions/0004-frozen-coordinates.md`）：冻结的静态
//! 世界由 app 层注入；朝向 / 坡度 / 寻路全部使用整数数学，不引入浮点
//! 超越函数或外部依赖。
//!
//! 公共入口对应内核契约：`create`、`submit_command`、`step`、`read_view`、
//! `drain_events`、`capture_snapshot`、`restore_snapshot`、
//! `compute_state_hash`、`first_difference`。

pub mod ability_admission_rules;
pub mod ability_ai_casting_rules;
pub mod ability_aura_broadcast;
pub mod ability_aura_deep_effects;
pub mod ability_cast_context_actions;
pub mod ability_code_semantics;
pub mod ability_conditional;
pub mod ability_deep_predicate_helpers;
pub mod ability_dispel_rules;
pub mod ability_effect;
pub mod ability_field_scheduling_rules;
pub mod ability_four_race_regression_rules;
pub mod ability_hero_leveling_rules;
pub mod ability_item_shop_rules;
pub mod ability_milestone_closure_rules;
pub mod ability_passive_rules;
pub mod ability_runtime;
pub mod ability_semantics;
pub mod ability_spellapi_rules;
pub mod ability_summon_rules;
pub mod ability_system;
pub mod ability_targeting;
pub mod ability_wave_budget_reentry;
pub mod ability_wave_field;
pub mod ability_wave_settlement_shapes;
pub mod ai_build_array_rules;
pub mod ai_build_order_rules;
pub mod ai_captain_rules;
pub mod ai_captain_state;
pub mod ai_captain_state_rules;
pub mod ai_casting_rules;
pub mod ai_difficulty_behavior;
pub mod ai_difficulty_rules;
pub mod ai_economy_rules;
pub mod ai_hero_training_rules;
pub mod ai_insane_rules;
pub mod ai_race_profiles;
pub mod ai_research_tier_rules;
pub mod ai_worker_assignment_rules;
pub mod angle;
pub mod building_placement;
pub mod command;
pub mod creep;
pub mod effect_kind;
pub mod entity;
pub mod faction_mechanics;
pub mod faction_neutral;
pub mod fixed;
pub mod fog_of_war;
pub mod frame;
pub mod gameplay;
pub mod gameplay_architecture;
pub mod item_shop;
pub mod jass_vm;
pub mod lumber_harvest;
pub mod melee_mechanisms;
pub mod nav;
pub mod opening_economy;
pub mod order_behavior;
pub mod sim_match;
pub mod snapshot;
pub mod state_hash;
pub mod static_placement;
pub mod world;

pub use ability_admission_rules::{ADMISSION_STAGES, AdmissionStage, admission_stage};
pub use ability_ai_casting_rules::{AI_CAST_PHASES, AiCastPhase, cast_phase};
pub use ability_aura_broadcast::{
    AURA_BUFF_SEMANTICS, AuraBuffKind, AuraBuffSemantic, aura_beneficiary_plan,
    aura_broadcast_effect, aura_broadcast_effects, aura_buff_semantic,
};
pub use ability_aura_deep_effects::{
    AURA_DEEP_EFFECT_RULES, AURA_FRACTIONAL_BITS, AURA_SIDE_FRIENDLY_FLAG, AURA_SIDE_HOSTILE_FLAG,
    AuraDeepAmount, AuraDeepBuff, AuraDeepLedger, AuraDeepPlan, AuraDeepRule, AuraSide,
    AuraStatKind, AuraUnitView, aura_deep_amount, aura_deep_plan, aura_deep_rule, aura_group_key,
    aura_side_allows, aura_side_code, aura_side_from_flags, aura_stat_kind_code,
    aura_state_first_difference, aura_state_flags, decode_aura_side, q47_mul, strongest_value,
    weapon_matches, within_aura_radius,
};
pub use ability_cast_context_actions::{
    CAST_CONTEXT_ACTIONS, CastActionRecord, CastActionRuntimeState, CastContext, CastContextAction,
    CastContextActionKind, CastTargetField, cast_action_code, cast_context_action,
    derive_cast_context_action,
};
pub use ability_code_semantics::{
    ActionSlot, CODE_ACTION_SLOTS, CodeActionSlots, action_slots_by_code,
};
pub use ability_conditional::{
    CONDITIONAL_RULES, CastPolarity, ConditionalRule, behavior_mask, conditional_effects,
    conditional_rule, resolve_effects, resolve_effects_with_semantics,
};
pub use ability_deep_predicate_helpers::{
    AllianceMatrix, DEEP_PREDICATE_FRACTIONAL_BITS, DEEP_PREDICATE_RULES, DeepPredicateCast,
    DeepPredicateError, DeepPredicateInputs, DeepPredicateLevelDecision,
    DeepPredicateLevelGateState, DeepPredicateLevelRejection, DeepPredicateRecord,
    DeepPredicateRule, DeepPredicateRuntimeState, DeepUnitTable, DeepUnitView, HostileStage,
    HostileVerdict, MISSING_SLOT, TargetAllowedVerdict, allegiance_admits, check_level_gate, d,
    decode_hostile_stage, deep_predicate_rule, deep_q47_mul, derive_deep_predicate,
    downgrade_level, get_unit, hostile, hostile_stage_code, learn_allowed, lv, required_hero_level,
    target_allowed_chain, targs_admit,
};
pub use ability_dispel_rules::{
    DISPEL_CALL_SITES, DISPEL_CODES, DispelSurvivor, is_dispel_call_site, is_dispel_code,
    survives_dispel,
};
pub use ability_effect::{
    EFFECT_COMPOSITION_HASHED_FIELDS, EffectCompositionRecord, EffectCompositionState,
    UpgradeChainRecord,
};
pub use ability_field_scheduling_rules::{FIELD_TICK_SHAPES, FieldTickShape, field_tick_shape};
pub use ability_four_race_regression_rules::{RACE_REGRESSION_SLOTS, RaceSlot, race_slot};
pub use ability_hero_leveling_rules::{LEVELING_SHAPES, LevelingShape, leveling_shape};
pub use ability_item_shop_rules::{ITEM_DISPATCH_SHAPES, ItemDispatchShape, item_dispatch_shape};
pub use ability_milestone_closure_rules::{CLOSURE_STAGES, ClosureStage, closure_stage};
pub use ability_passive_rules::{PASSIVE_SHAPES, PassiveShape, passive_shape};
pub use ability_runtime::{
    ABILITY_ROSTER_HASHED_FIELDS, AbilityCastRecord, AbilityRosterRuntimeState,
};
pub use ability_spellapi_rules::{
    SPELLAPI_PRIMITIVE_RULES, SpellApiAction, SpellApiPrimitiveRule, spellapi_effects,
    spellapi_rule, spellapi_rules_by_code,
};
pub use ability_summon_rules::{SUMMON_RULES, SummonRule, SummonShape, is_many, summon_shape};
pub use ability_system::*;
pub use ability_targeting::{
    AREA_WAVE_RULES, AreaWaveRule, RuleTruthShape, SHARED_HANDLER_FROST_ARMOR, SHARED_HANDLER_NONE,
    SHARED_HANDLER_SHAPES, SHARED_HANDLER_STORM_BOLT, SHARED_HANDLER_THUNDER_CLAP,
    SharedHandlerShape, TARGS_WORD_BITS, TargetWord, admits, allows, area_radius_raw,
    area_wave_rule, declared_area_raw, has_targs_word, learned_level_at, rule_active,
    rule_truth_shape, shared_handler_shape, shared_handler_shape_active, shared_rule_shape,
    target_admitted, targs_word_bit, wave_schedule, zone_radius_raw,
};
pub use ability_wave_budget_reentry::{
    WAVE_BUDGET_REENTRY_RULES, WAVE_FRACTIONAL_BITS, WaveBudgetRule, WaveFront,
    WaveFrontRuntimeState, derive_wave_front, spend_wave_budget, wave_allowance, wave_budget_rule,
    wave_cast_guard, wave_front_center, wave_front_geometry, wave_front_step, wave_q47_mul,
    within_wave_sweep,
};
pub use ability_wave_field::{
    WaveField, chain_hop_count, chain_hop_frames, is_wave_frame, settled_wave_amount,
    settled_wave_amount_shaped, settled_wave_damage, settled_wave_damage_shaped, wave_chain_field,
    wave_chain_frames, wave_field, wave_radius_fallback,
};
pub use ability_wave_settlement_shapes::{
    WAVE_SETTLEMENT_SHAPE_RULES, WaveRing, WaveSettlementRule, WaveSettlementShape, wave_half_ring,
    wave_settlement_rule, wave_settlement_shape, wave_shaped_amount,
};
pub use ai_captain_state::{CAPTAIN_HASHED_FIELDS, CaptainGroup, CaptainState};
pub use ai_difficulty_rules::{
    AiDifficulty, DIFFICULTY_RULES, DifficultyRule, MELEE_INSANE, MELEE_NEWBIE, MELEE_NORMAL,
    difficulty_code, difficulty_rule, engine_privilege, script_guard,
};
pub use angle::{ANGLE_SCALE, Angle, slope_speed_scale};
pub use building_placement::{
    BUILD_PLACEMENT_HASHED_FIELDS, BuildingPlacement, BuildingPlacementState,
};
pub use command::{Command, CommandError, CommandKind, CommandQueue};
pub use creep::{
    CREEP_RNG_SALT, CampScript, CampState, CreepCampState, CreepConstants, CreepDeathNotice,
    CreepState, DropSet, DropTable, GROUND_ITEM_ID_BASE, GroundItemState, ItemInstanceState,
    KillReward, LeashPhase, MECHANISM_BUILDING_XP_SWITCH, MECHANISM_HERO_LEVEL_XP_TIERS,
    MECHANISM_SUMMON_XP_FACTOR, NEUTRAL_OWNER, NeutralCategory, RngDraw, SYNTHETIC_CREEP_CONSTANTS,
    synthetic_hero_level_xp_factor,
};
pub use entity::{EntityId, EntityStore};
pub use faction_mechanics::{
    DayNightClock, DayNightPhase, FACTION_HASHED_FIELDS, FactionFact, FactionFactKind,
    FactionMechanicsConstants, FactionMechanicsState, MineKind, MineRecord, RegenCondition,
    RegenRecord, SYNTHETIC_FACTION_MECHANICS, StealthRecord,
};
pub use faction_neutral::{
    FactionUnitRole, NEUTRAL_BUILDING_ID_BASE, NEUTRAL_HASHED_FIELDS, NEUTRAL_INTERACT_RADIUS_RAW,
    NEUTRAL_TRANSFER_OFFSET_RAW, NeutralBuildingInstance, NeutralBuildingKind,
    NeutralBuildingRecord, NeutralBuildingState, NeutralFact, NeutralService, NeutralSpawnRecord,
    NeutralTradeRecord, hash_faction_unit_roles, hash_neutral_building_categories,
    hash_neutral_building_instances,
};
pub use fixed::{FRACTIONAL_BITS, FixedError, SCALE, SimFixed, isqrt};
pub use fog_of_war::{
    FOG_CELL_SPAN_RAW, FOG_GRID_SIDE, FOG_HALF_EXTENT_RAW, FOG_HASHED_FIELDS, FOG_SIGHT_DAY_RAW,
    FOG_SIGHT_NIGHT_RAW, FogCell, FogOfWarState, FogSlot,
};
pub use frame::{Frame, FrameClock};
pub use gameplay::{
    ABILITY_BEHAVIOR_BITS, AbilityDef, AbilityLevelDef, AiState, AuraState, BehaviorSpec,
    BuffInstance, CONTENT_HASH_SCHEMA, CastRuntime, DefId, DefinitionError, DifficultyBonusDef,
    EffectDef, EffectKind, EffectOutcome, FrozenDefinitions, GameplayCommand, GameplayCommandError,
    GameplayCommandKind, GameplayCommandQueue, HeroDeathRecord, HeroReviveState, HeroState,
    ItemDef, PlayerEconomy, PlayerId, ProductionItem, ReviveCharge, ReviveConstants, ReviveCost,
    ReviveQueueItem, SYNTHETIC_REVIVE_CONSTANTS, SYNTHETIC_TOWN_HALL_CONSTANTS, StatMods,
    TownHallConstants, TownHallCost, TownHallTier, TownHallUpgradeCharge, TownHallUpgradeItem,
    TownHallUpgradeState, UnitCostDef, UnitDef, UnitGameplayState, UpgradeCostDef, UpgradeDef,
    VictoryState, WaveState, WorldGameplayState, decode_effect_kind, effect_kind_code,
    restore_by_percent,
};
pub use gameplay_architecture::{
    DefinitionLayerCounts, DefinitionTables, LAYER_FORMATION_OFFSETS, LAYERED_HASHED_FIELDS,
    LayeredView, ORDER_SKELETON_PHASES, OrderExecutorCheck, OrderPhase, OrderTarget, PlayerTier,
    UnitTier, WidgetTier, formation_slot, order_phase_advance, order_skeleton_phases, order_target,
};
pub use item_shop::{
    BAG_SLOTS, ItemBag, ItemCategory, ItemShopConstants, ItemShopDefinitions, ItemShopFact,
    ItemShopFactKind, ItemShopState, PurchaseCharge, SHOP_FIXTURE_ID_BASE,
    SYNTHETIC_ITEM_SHOP_CONSTANTS, ShopFixture, ShopRefreshDraw, ShopShelf, TomeBonus,
    TownPortalCast, shop_fixture_id, synthetic_item_shop_definitions,
};
pub use jass_vm::{
    BEHAVIOR_ATTACK, BEHAVIOR_BUILD, BEHAVIOR_CLEAR_CAMP, BEHAVIOR_COMBAT, BEHAVIOR_SETTLE,
    BEHAVIOR_TRAIN, COND_ALWAYS, COND_CURSOR_AT_LEAST, COND_HAS_CREEP, COND_HAS_ENEMY,
    COND_HAS_IDLE, COND_RNG_THRESHOLD, COND_SEQUENCE_AT_LEAST, EVENT_CREEP_CAMP,
    EVENT_DECISION_FRAME, EVENT_ENEMY_VISIBLE, EVENT_IDLE_ENTITY, EVENT_PLAYERS_ACTIVE,
    JASS_BEHAVIORS, JASS_CURSOR_KEY, JASS_REGISTER_COUNT, JASS_SCRIPT_SCHEMA, JASS_SEQUENCE_KEY,
    JASS_STEP_BUDGET, JASS_TASK_KEY_BASE, JassAction, JassActionPlan, JassInstruction, JassNative,
    JassRejection, JassScriptDefinitions, JassTrigger, JassVm, JassVmView, JassWorldView, OP_ADD,
    OP_CALL, OP_CONST, OP_HALT, OP_JUMP_IF_FALSE, OP_TEST, hash_jass_scripts,
    jass_action_to_command, jass_condition_matches, jass_consumed_orders, jass_cursor,
    jass_evaluate_trigger, jass_event_matches, jass_plan_action, jass_record_decision,
    jass_sequence, jass_task_key, jass_vm_view,
};
pub use lumber_harvest::{
    LUMBER_HARVEST_HASHED_FIELDS, LumberHarvestState, LumberPhase, LumberWorker,
};
pub use melee_mechanisms::{
    ARMOR_TYPE_COUNT, ATTACK_TYPE_COUNT, AttackMode, BuybackConstants, BuybackCost, BuybackRecord,
    CombatConstants, LEGACY_TYPE_DERIVE_BASE, MeleeMechanismsConstants, MeleeMechanismsState,
    RepurchaseRecord, SYNTHETIC_BUYBACK_CONSTANTS, SYNTHETIC_BUYBACK_HP_PERCENT,
    SYNTHETIC_BUYBACK_MANA_PERCENT, SYNTHETIC_DAMAGE_MATRIX, SYNTHETIC_HERO_XP_THRESHOLDS,
    SYNTHETIC_REPURCHASE_INTERACT_RADIUS_RAW, SYNTHETIC_REPURCHASE_RATIO_PERCENT,
    XpSettlementRecord, buyback_cost, scale_damage_by_ratio, synthetic_damage_ratio,
    synthetic_level_tier, synthetic_xp_threshold,
};
pub use nav::{DEFAULT_NODE_BUDGET, DynamicObstacles, GridArea};
pub use opening_economy::{
    DEFS_OPENING_ECONOMY_TAIL_TAG, OpeningEconomyDef, hash_defs_opening_tail,
};
pub use order_behavior::{
    ORDER_BEHAVIOR_HASHED_FIELDS, OrderBehaviorRuntimeState, PathfindingSlotState,
    SLOT_PLAN_BUDGET, SUBMISSION_ACCEPTED, SUBMISSION_REJECTED, UnitBehaviorRecord, phase_code,
};
pub use sim_match::{EntityView, Event, EventKind, MatchConfig, RtsMatch, WorldView};
pub use snapshot::{
    GroupPlanRecord, ObstacleRecord, OrderRecord, PositionRecord, SIM_VERSION, SNAPSHOT_VERSION,
    Snapshot, SnapshotError,
};
pub use state_hash::StateHasher;
pub use static_placement::{
    STATIC_PLACEMENT_SCHEMA, StaticPlacement, StaticPlacementDerivation, hash_static_placements,
    static_placement_identity,
};
pub use world::{GridCell, StaticWorld};
