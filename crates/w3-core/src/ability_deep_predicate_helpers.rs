//! C27：`SpellApi` 深层判据 helper（`getUnit` · `hostile` · `lv`）与编译期判据规则组。
//!
//! 本模块按 `openwar3`（MIT，固定提交 `f66d2830`）实测的**实现结构**用 Rust
//! 重写等价功能（ADR 0001 2026-12-26 复核记录：引擎自研逻辑代码属 Original
//! code，四字符 rawcode 仅是分派键），五个参考项目只读、不复制代码。
//! 逐锚登记（上游路径:行号，均由 `git show f66d2830:<path>` 实测）：
//! - `src/sim/spells.ts:36,38,41,43,47,52,56`：`SpellApi` 接口成员
//!   `getUnit(id)` / `hostile(a,b)` / `ally` / `undead` / `admits` / `allows`；
//!   `:738` `Handler`、`:1696` `SPELL_HANDLERS: Record<string, Handler>`、
//!   `:870-873` `d(lvl,i,def=0)` 读 DataA..I、`:5100-5102`
//!   `lv(def,rank)=levelData[min(rank,len)-1]`、`:852` `dur`、
//!   `:1110-1112` `enemiesInArea`、`:1116-1119` `alliesInArea`、
//!   `:1124-1141` `lineTargets`、`:1150-1172` `chainFrom` 只借分层形状。
//! - `src/sim/world.ts:24544-24552`：`getUnit→units.get(id)`、
//!   `hostile→this.hostile`、`admits→targsAdmit`、`allows→allegianceAdmits`；
//!   `:1795` `HostileSide`、`:1796` `jassOwnerOf`、
//!   `:15514-15534` `hostile` 方法本体、`:15532-15533`
//!   `const passive = this.playerPassive(a, b); return passive !== null ?
//!   !passive : a.team !== b.team;`、`:15565-15567` `playerPassive` 定义、
//!   `:15846-15850` `allied`、`:18755-18759` `undeadClassified`、
//!   `:18784-18788` `targsAdmit`、`:18797` `private targetAllowed`、
//!   `:18802` 转调 `targetAllowedAfterKind`、`:18808`
//!   `private targetAllowedAfterKind`、`:18822`
//!   `if (this.hostile(caster, target))` 消费点、`:18848-18853`
//!   `allegianceAdmits`、`:23114` `areaEffectAffects`、
//!   `:20801-20840` `applySpellEffect`（`:20802` 取 handler、`:20837`
//!   调 `handler(this.spellApi, caster, d, Math.max(1, rank), ctx)`）、
//!   `:21841` 学技能门、`:22134` 降级钳制；
//!   `src/sim/targeting.ts:47-99` `targsKindError` 只管种类；
//!   `src/data/abilities.ts:110` `targetFlagSet` 归一缓存、`:1397`
//!   `AbilityRegistry`、`:1630` `loadAbilityRegistry`、`:1969-1971`
//!   `requiredHeroLevel`；`src/ai/casting.ts:605-620` AI 侧 clamp。
//! - `WarsmashModEngine`（AGPLv3，仅借鉴语义、禁止复制代码）
//!   `JassNative510_IsUnitEnemy.java:257`、`CommonEnvironment.java:933-936`、
//!   `ABConditionIsUnitEnemy.java:12,20-27` 的「玩家联盟矩阵 PASSIVE 的否定」
//!   与 `playerPassive` 有向裁决互为印证，不取其语义取值。
//!
//! 分层链（D1 / D2）：稳定 id 查表 → 三段有向敌我原语 → KIND 种类层 →
//! ALLEGIANCE 联盟层 → 等级 clamp 与 `d()` NaN 安全槽位读，构成
//! 「联盟矩阵 → 敌我 → 目标允许」链路；单一查表出口、无 `.or_else` 绕过，
//! 既有 `ability_targeting.rs` / `EffectDef` 组合不变。算术一律
//! `SimFixed` Q47.16 整数（`i64` 乘后 `>>16`，`i128` 中间量），零 `f64` /
//! `HashMap` / 墙钟 / 独立随机源 / IO；不引 `api.rng()`（`spells.ts:37`）、
//! `tick(dt)` 浮点秒制（`world.ts:25873`）、`Math.hypot`
//! （`:4751,5536,20683`）、`emitEffect`（`spells.ts:199,1495`；
//! `world.ts:24655`）表现层、`this.casting` 全局可变态、`ctx.wave`
//! 对象重入预算（C26 已展平承接）、TS `Map` / `SimUnit` 引用、JASS VM /
//! SLK 覆盖 / 明文词表真值 / 新依赖。
//!
//! 编译期静态表按 C9 先例不进 `compute_defs_hash` / 内容身份（已知限制）；
//! 新增权威运行态 `DeepPredicateRuntimeState` 作为 `Snapshot` 新顶层字段，
//! 进 `compute_state_hash` / 由 `SNAPSHOT_VERSION` 定义的快照 /
//! `restore_snapshot` / `first_difference()` 四处同步（ADR 0002 §6-8）。
//! 槽位真值 / 倍率 / 半径 / 等级数值 MUST 运行时读本机合法导出表注入，
//! 沿用 `level.data[slot]` 与既有 `AbilitySemantic.value_slot` 派生口径、
//! 不冻结进编译期默认常量（ADR 0004）；`d()` 保底 /
//! `POLARITY_DAMAGE_SHARE` / `CREEP_HERO_RESIST_LEVEL` /
//! `HeroAbilityLevelSkip` 一类数值真值属 [待核]，由本机合法
//! `Units/AbilityData.slk` / `AbilityMetaData.slk` / `MiscGame` 导出与真
//! 客户端核对，不据上游自述充作本项目已验证事实。
//!
//! 本批属**已知限制收口、不是新增 code 承接**：规则组按 code 字面量升序、
//! 逐条唯一、全在 213 真 code 白名单内；不扩展
//! `SPELLAPI_PRIMITIVE_RULES` 244 条 / 188 code、不改 `SpellApiAction`
//! 37 变体 / `EffectKind` 码表与 `effect_kind_code()` 码 0–20、
//! 不升级三态「部分落地」、244 条 ≠ 213 code 不冒充逐项对齐、
//! 「剩 0 个固有盲区」结论不变。
//!
//! C28 接入运行链（`ability-predicate-runtime-wiring`，D1 / D2）：
//! `AllianceMatrix` 升为权威运行态，按 `openwar3/src/sim/alliances.ts:61-67`
//! 的 grants + written 位图形状区分「未写入 / 明确拒绝」，`player_passive()`
//! 的 `Option<bool>` 二分、`hostile()` 三段命中段与 `HostileStage` 码 0–2
//! 一字不动；矩阵由 `seed_before_script()` 在 `create_with_definitions()`
//! 内按冻结席位段与权威单位 owner 稳定序注入（等价
//! `src/game/rts.ts:2288-2293` 的 seed 早于地图脚本），不取
//! `jassOwnerOf`（`world.ts:1796-1803`）的中立槽数值真值。`get` 对
//! `source===other` 恒真（`alliances.ts:98-102`）以 `(a,a)` 自身 PASSIVE
//! 行承接，Neutral Hostile 只是普通玩家行（`world.ts:15540-15560`），
//! 「creeps 不互殴」不被写成特殊分支。
//! 等级门 `check_level_gate()` 在固定帧阶段唯一执行器
//! `settle_deep_predicate()` 内被真实读取：消费
//! `required_hero_level()` / `learn_allowed()` / `downgrade_level()`，
//! 门不通过返回带英文 `reason=` 的 `Err`（`DeepPredicateError` 同族）
//! 并登记显式失败，MUST NOT 静默降级。真值 `[待核]` 运行时注入、
//! 不冻结进编译期常量（ADR 0004）。矩阵与等级门裁决全为整数 / 布尔 /
//! `BTreeMap` 稳定键序，随既有 `DeepPredicateRuntimeState` 进四处同步，
//! 无不可序列化闭包 / 回调表 / `HashMap` / `f64` / 墙钟 / 独立随机源 / IO。
//! 订正后链顺序（`openwar3`，只读参照）：`targetError`
//! （`world.ts:18622-18648`）→ `targetAllowedAfterKind`（`:18808`，
//! `:18810` KIND 先、`:18818-18821` 短路、`:18822` hostile）→
//! `allegianceAdmits`（`:18848-18852`）；`targsAdmit` 只问 KIND
//! （`targeting.ts:45-47`、`world.ts:18784-18787`），MUST NOT 写成
//! 四类单向串行判据或把两类掩码混用。

use std::collections::{BTreeMap, BTreeSet};

use crate::ability_semantics::{code_id, semantics_by_code};
use crate::ability_targeting::{admits, allows};
use crate::ability_wave_field::wave_chain_field;
use crate::entity::EntityId;
use crate::faction_neutral::FactionUnitRole;
use crate::gameplay::{AbilityLevelDef, DefId};
use crate::state_hash::StateHasher;

/// Q47.16 定点小数位（`SimFixed` 同域，乘法后右移位数）。
pub const DEEP_PREDICATE_FRACTIONAL_BITS: u32 = 16;

/// 整数等价的「缺值 / NaN」哨兵：上游 `Number.isNaN(v) ? def : v`
/// （`spells.ts:870-873`）在 `i64` 域无 NaN，以本哨兵承接缺值回落。
/// 不是数值真值、不进编译期默认常量（ADR 0004）。
pub const MISSING_SLOT: i64 = i64::MIN;

/// 显式失败原因（英文结构化 `reason=`，不静默降级为默认判据）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DeepPredicateError {
    /// 单位表缺失（等价 `units` 未注入，MUST NOT 当成空表放行）。
    MissingUnitTable,
    /// 稳定 id 查表未命中（等价 `units.get(id)` 返回 undefined）。
    UnknownUnit,
    /// 实体已不存活，执行时重新校验存活（ADR 0002）。
    InactiveUnit,
    /// 英雄等级未达 `requiredHeroLevel`（学技能门 `world.ts:21841`）。
    HeroLevelRequirement { required: i64, actual: i64 },
}

impl DeepPredicateError {
    /// 返回结构化英文诊断串。
    pub fn reason(self) -> &'static str {
        match self {
            Self::MissingUnitTable => "reason=missing_unit_table",
            Self::UnknownUnit => "reason=unknown_unit",
            Self::InactiveUnit => "reason=inactive_unit",
            Self::HeroLevelRequirement { .. } => "reason=hero_level_requirement",
        }
    }

    /// 稳定原因码（进权威失败登记，不新增变体即不改码）。
    pub fn reason_code(self) -> u8 {
        match self {
            Self::MissingUnitTable => 0,
            Self::UnknownUnit => 1,
            Self::InactiveUnit => 2,
            Self::HeroLevelRequirement { .. } => 3,
        }
    }

    /// 英文结构化诊断串（日志 / 断言消息，禁止中文）。
    pub fn diagnose(self) -> String {
        match self {
            Self::HeroLevelRequirement { required, actual } => {
                format!("reason=hero_level_requirement required={required} actual={actual}")
            }
            other => other.reason().to_owned(),
        }
    }
}

/// `HostileSide` 的等价权威形状（`world.ts:1795`）。
///
/// `owner` 取既有权威 `UnitState.owner`；`team` 由冻结定义层 / 运行时注入
/// 的玩家归属派生（权威单位结构无独立 team 字段，本批取 owner 同值）；
/// `neutral_passive` 只登记语义形状、不取数值真值。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct DeepUnitView {
    pub id: EntityId,
    pub owner: u8,
    pub team: u8,
    pub neutral_passive: bool,
    pub alive: bool,
}

/// 稳定 `EntityId` 序的单位表（替代 TS `Map` / `SimUnit` 引用）。
pub type DeepUnitTable = BTreeMap<EntityId, DeepUnitView>;

/// 玩家联盟矩阵（**有向**，等价 `playerPassive(a,b)` `:15565-15567`）。
///
/// 键为有序对 `(a.owner, b.owner)`；真值由运行时注入、不冻结进编译期
/// 常量（ADR 0004）。空矩阵表示无联盟裁决、回落 `a.team !== b.team`。
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct AllianceMatrix {
    /// grants 位图：有向裁决的 PASSIVE 位，`BTreeMap` 稳定键序。
    grants: BTreeMap<(u8, u8), bool>,
    /// written 位图：该有向对是否已显式写入裁决，稳定键序。
    written: BTreeSet<(u8, u8)>,
}

impl AllianceMatrix {
    /// 注入单条有向联盟裁决（真值来自调用方运行时数据）。
    pub fn with_passive(a: u8, b: u8, passive: bool) -> Self {
        let mut matrix = Self::default();
        matrix.set_passive(a, b, passive);
        matrix
    }

    /// 就地写入单条有向裁决：同时置 grants 位与 written 位。
    pub fn set_passive(&mut self, a: u8, b: u8, passive: bool) {
        self.grants.insert((a, b), passive);
        self.written.insert((a, b));
    }

    /// 只写 grants 位、不置 written 位（`alliances.ts:61-67` 位图形状）。
    /// 未写入即 `player_passive()` 返回 `None`，`hostile()` 回落 team。
    pub fn set_grant(&mut self, a: u8, b: u8, passive: bool) {
        self.grants.insert((a, b), passive);
    }

    /// 读 grants 位（不检查 written 位）。
    pub fn grant(&self, a: u8, b: u8) -> Option<bool> {
        self.grants.get(&(a, b)).copied()
    }

    /// 读 written 位图；未写入与「明确拒绝」由此二分。
    pub fn is_written(&self, a: u8, b: u8) -> bool {
        self.written.contains(&(a, b))
    }

    /// 有向查表：MUST NOT 回落 `(b,a)`，否则 `hostile` 退化为无向比较；
    /// `None` = 未写入（team 回落），`Some(passive)` = 明确裁决。
    pub fn player_passive(&self, a: u8, b: u8) -> Option<bool> {
        if !self.is_written(a, b) {
            return None;
        }
        Some(self.grant(a, b).unwrap_or(false))
    }

    /// seed-before-script 注入：按运行时给出的有向 triples 稳定写入全部
    /// grants + written 位，无闭包 / 无回调表 / 无冻结数值真值。
    pub fn seed_before_script(grants: &[(u8, u8, bool)]) -> Self {
        let mut matrix = Self::default();
        for &(a, b, passive) in grants {
            matrix.set_passive(a, b, passive);
        }
        matrix
    }

    /// 已显式写入的有向裁决条数（稳定键序，供诊断与测试）。
    pub fn len(&self) -> usize {
        self.written.len()
    }

    /// grants 位图条数（可与 `len()` 不等，用于位图形状复核）。
    pub fn grants_len(&self) -> usize {
        self.grants.len()
    }

    /// 是否为空矩阵（无裁决 → team 回落）。
    pub fn is_empty(&self) -> bool {
        self.written.is_empty()
    }

    /// 进 `compute_state_hash()` 的显式小端字节编码（grants + written）。
    pub fn hash(&self, hasher: &mut StateHasher) {
        hasher.write_u64(self.grants.len() as u64);
        for (&(a, b), &passive) in &self.grants {
            hasher.write_u8(a);
            hasher.write_u8(b);
            hasher.write_u8(u8::from(passive));
        }
        hasher.write_u64(self.written.len() as u64);
        for &(a, b) in &self.written {
            hasher.write_u8(a);
            hasher.write_u8(b);
        }
    }

    /// 首个差异字段的稳定诊断名。
    pub fn first_difference(&self, other: &Self) -> Option<&'static str> {
        if self.grants != other.grants {
            return Some("deep_predicate_alliance_grants");
        }
        if self.written != other.written {
            return Some("deep_predicate_alliance_written");
        }
        None
    }
}

/// `hostile(a,b)` 三段判据的命中段（`:15514-15534`）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum HostileStage {
    /// `neutralPassive` 短路，直接不敌对。
    NeutralPassive,
    /// `playerPassive(a,b)` 联盟矩阵有向裁决。
    AllianceMatrix,
    /// 回落 `a.team !== b.team`（`:15532-15533`）。
    TeamFallback,
}

/// `HostileStage` 的稳定码（进 FNV-1a 显式字节编码）。
pub fn hostile_stage_code(stage: HostileStage) -> u8 {
    match stage {
        HostileStage::NeutralPassive => 0,
        HostileStage::AllianceMatrix => 1,
        HostileStage::TeamFallback => 2,
    }
}

/// `HostileStage` 码的稳定解码（0–2，不新增码）。
pub fn decode_hostile_stage(code: u8) -> Option<HostileStage> {
    match code {
        0 => Some(HostileStage::NeutralPassive),
        1 => Some(HostileStage::AllianceMatrix),
        2 => Some(HostileStage::TeamFallback),
        _ => None,
    }
}

/// `hostile(a,b)` 的裁决结果：布尔结论 + 命中段，便于诊断与四处同步。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct HostileVerdict {
    pub hostile: bool,
    pub stage: HostileStage,
}

/// `getUnit(id)` 等价：稳定 id 查表、**缺表显式失败不静默降级**
/// （`world.ts:24544-24552`）。
///
/// `None` 表 / 未命中 id / 已死亡实体一律返回带英文 `reason=` 的
/// `Err`，MUST NOT 回落成空判据或默认单位；执行点重新校验存活与归属
/// （ADR 0002）。
pub fn get_unit(
    units: Option<&DeepUnitTable>,
    id: EntityId,
) -> Result<&DeepUnitView, DeepPredicateError> {
    let table = units.ok_or(DeepPredicateError::MissingUnitTable)?;
    let unit = table.get(&id).ok_or(DeepPredicateError::UnknownUnit)?;
    if !unit.alive {
        return Err(DeepPredicateError::InactiveUnit);
    }
    Ok(unit)
}

/// `hostile(a,b)` 三段**有向**判据（`:15514-15534`、`:15532-15533`）。
///
/// ① `neutralPassive` 短路 → ② `playerPassive(a,b)` 联盟矩阵有向裁决
/// （`Some(passive)` → `!passive`）→ ③ 回落 `a.team !== b.team`。
/// MUST NOT 静默吞掉联盟矩阵结论、MUST NOT 退化为无向 team 比较；
/// `WarsmashModEngine` 的「PASSIVE 否定」只作语义旁证、不复制代码。
pub fn hostile(a: &DeepUnitView, b: &DeepUnitView, alliance: &AllianceMatrix) -> HostileVerdict {
    if a.neutral_passive || b.neutral_passive {
        return HostileVerdict {
            hostile: false,
            stage: HostileStage::NeutralPassive,
        };
    }
    if let Some(passive) = alliance.player_passive(a.owner, b.owner) {
        return HostileVerdict {
            hostile: !passive,
            stage: HostileStage::AllianceMatrix,
        };
    }
    HostileVerdict {
        hostile: a.team != b.team,
        stage: HostileStage::TeamFallback,
    }
}

/// KIND 种类层：`targsAdmit`（`:18784-18788`）→ `targsKindError`
/// （`targeting.ts:47-99`，只管种类）。
///
/// 复用既有 `admits()` 单一出口，**只**消费种类旗标，不引入敌我 /
/// 联盟结论、不把 `d()` 槽位错配到 ALLEGIANCE 层。
pub fn targs_admit(
    mask: u64,
    role: Option<&FactionUnitRole>,
    is_hero: bool,
    is_flying: bool,
) -> bool {
    admits(mask, role, is_hero, is_flying)
}

/// ALLEGIANCE 联盟层：`allegianceAdmits`（`:18848-18853`），只管联盟。
///
/// `:18822` 的 `if (this.hostile(caster, target))` 消费点在此承接：
/// `ally` 取 `hostile` 结论的否定（`allied:15846-15850`），连同
/// `is_self` 交既有 `allows()` 单一出口；复用 `allows` 掩码口径，
/// 不另立第二套查表。
pub fn allegiance_admits(
    mask: u64,
    caster: &DeepUnitView,
    target: &DeepUnitView,
    verdict: HostileVerdict,
) -> bool {
    allows(
        mask,
        !verdict.hostile,
        verdict.hostile,
        caster.id == target.id,
    )
}

/// 「联盟矩阵 → 敌我 → 目标允许」链路的分层结论。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct TargetAllowedVerdict {
    pub hostile: HostileVerdict,
    pub kind_admitted: bool,
    pub allegiance_admitted: bool,
    pub allowed: bool,
}

/// 单一查表出口的分层链：`getUnit` → `hostile` → `targsAdmit`（KIND）
/// → `allegianceAdmits`（ALLEGIANCE）。
///
/// `:18797` `private targetAllowed` / `:18802` 转调 / `:18808`
/// `private targetAllowedAfterKind` 的分层形状在此如实承接；缺表显式失败
/// 经 `Err` 上抛，消费点不登记权威态、逐字节回落 C26 链。
pub fn target_allowed_chain(
    units: Option<&DeepUnitTable>,
    alliance: &AllianceMatrix,
    caster: EntityId,
    target: EntityId,
    kind_mask: u64,
    allegiance_mask: u64,
    role: Option<&FactionUnitRole>,
    is_hero: bool,
    is_flying: bool,
) -> Result<TargetAllowedVerdict, DeepPredicateError> {
    let a = get_unit(units, caster)?;
    let b = get_unit(units, target)?;
    let hostile = hostile(a, b, alliance);
    let kind_admitted = targs_admit(kind_mask, role, is_hero, is_flying);
    let allegiance_admitted = allegiance_admits(allegiance_mask, a, b, hostile);
    Ok(TargetAllowedVerdict {
        hostile,
        kind_admitted,
        allegiance_admitted,
        allowed: kind_admitted && allegiance_admitted,
    })
}

/// `lv(def,rank)=levelData[min(rank,len)-1]`（`spells.ts:5100-5102`）。
///
/// **1-based、越界钳制**：`rank==0` 按 `:20837` `Math.max(1,rank)`
/// 取首级，`rank>len` 钳到末级；空等级表显式返回 `None`。
pub fn lv(levels: &[AbilityLevelDef], rank: u32) -> Option<&AbilityLevelDef> {
    if levels.is_empty() {
        return None;
    }
    let index = (rank.max(1) as usize).min(levels.len()) - 1;
    levels.get(index)
}

/// `d(lvl,i,def=0)` 的 NaN 安全槽位读（`:870-873`，DataA..I）。
///
/// 越界 / 缺值（[`MISSING_SLOT`]）回落到运行时注入的 `fallback`；
/// 槽位真值与保底数值 MUST 运行时注入、不冻结（ADR 0004）。
pub fn d(level: &AbilityLevelDef, index: u8, fallback: i64) -> i64 {
    let value = level
        .data
        .get(index as usize)
        .copied()
        .unwrap_or(MISSING_SLOT);
    if value == MISSING_SLOT {
        fallback
    } else {
        value
    }
}

/// `requiredHeroLevel=max(1,reqLevel)+levelSkip*(rank-1)`
/// （`openwar3/src/data/abilities.ts:1969-1971`）。
///
/// `reqLevel` / `levelSkip` 为运行时注入的等级真值（不冻结）；
/// `rank` 按 1-based 钳制，整数饱和运算不引浮点。
pub fn required_hero_level(req_level: i64, level_skip: i64, rank: u32) -> i64 {
    let base = req_level.max(1);
    let steps = i64::from(rank.max(1).saturating_sub(1));
    base.saturating_add(level_skip.saturating_mul(steps))
}

/// 学技能门消费点（`:21841`）：英雄等级 MUST 达到
/// `requiredHeroLevel(def, ab.level + 1)`。
pub fn learn_allowed(hero_level: i64, req_level: i64, level_skip: i64, rank: u32) -> bool {
    hero_level >= required_hero_level(req_level, level_skip, rank)
}

/// 降级钳制消费点（`:22134`；AI 侧 clamp `casting.ts:605-620`）：
/// 从高到低逐级降到等级门允许的等级，1-based 下界为 0（未学）。
pub fn downgrade_level(level: u32, hero_level: i64, req_level: i64, level_skip: i64) -> u32 {
    let mut current = level;
    while current > 0 && !learn_allowed(hero_level, req_level, level_skip, current) {
        current -= 1;
    }
    current
}

/// Q47.16 定点乘（`i64` 乘后 `>>16`，`i128` 中间量防溢出）。
pub fn deep_q47_mul(a: i64, b: i64) -> i64 {
    let product = (a as i128).saturating_mul(b as i128);
    (product >> DEEP_PREDICATE_FRACTIONAL_BITS).clamp(i64::MIN as i128, i64::MAX as i128) as i64
}

/// 单条逐 code 深层判据规则：只登记**判据形状 / 门控标记**，
/// 不登记 cap / 倍率 / 半径 / 等级数值真值（ADR 0004 运行时注入）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct DeepPredicateRule {
    pub code: DefId,
    /// 需要 `getUnit(id)` 稳定 id 查表（`:24544-24552`）。
    pub lookup_target: bool,
    /// 需要 `hostile(a,b)` 三段有向判据（`:15514-15534`）。
    pub directed_hostile: bool,
    /// 走 `targsAdmit` / `targsKindError` 种类层（`:18784-18788`）。
    pub kind_gate: bool,
    /// 走 `allegianceAdmits` 联盟层（`:18848-18853`）。
    pub allegiance_gate: bool,
    /// 需要 `lv` / `requiredHeroLevel` 等级门（`:21841` / `:22134`）。
    pub level_gate: bool,
}

/// 6 条逐 code 深层判据规则组（按 code 字面量升序、逐条唯一、全在
/// 213 真 code 白名单内：`ACbf AHtb AHtc AOsh AUcs AUim`）。
///
/// `SPELLAPI_PRIMITIVE_RULES` 244 条 / 188 code 与 `SpellApiAction`
/// 37 变体逐字保留、不新增 `EffectKind` 码与 proto 变体；本表是
/// **本项目编译期静态表**（`git grep -n "SPELLAPI_PRIMITIVE_RULES"
/// f66d2830 -- src/` 为空），按 C9 先例不进 `compute_defs_hash`。
pub const DEEP_PREDICATE_RULES: &[DeepPredicateRule] = &[
    // [取舍] `ACbf` 与 `ANbf` 经 `breath()` 共享（`spells.ts:902-927,
    // 2445,2456`）；`lv(def,rank)` `:5100-5102` 与 `d(lvl,i,def=0)`
    // `:870-873` 读等级真值，`api.hostile` 经 `enemiesInArea`
    // `:1110-1112` 过滤目标，等级数值运行时注入、不冻结。
    DeepPredicateRule {
        code: code_id("ACbf"),
        lookup_target: true,
        directed_hostile: true,
        kind_gate: true,
        allegiance_gate: true,
        level_gate: true,
    },
    // [取舍] `AHtb` 为 Storm Bolt 共享 handler 形状
    // （`ability_targeting.rs` `SHARED_HANDLER_STORM_BOLT`）；
    // `getUnit(ctx.targetId)` 与 `api.hostile(caster, target)` 经
    // `world.ts:24544-24552` / `:18822` 消费，属目标查找 + 敌我裁决，
    // 不引 TS `Map` / `SimUnit` 引用。
    DeepPredicateRule {
        code: code_id("AHtb"),
        lookup_target: true,
        directed_hostile: true,
        kind_gate: true,
        allegiance_gate: true,
        level_gate: false,
    },
    // [取舍] `AHtc` 为 Thunder Clap 共享形状
    // （`ability_targeting.rs` `SHARED_HANDLER_THUNDER_CLAP`）；
    // `enemiesInArea`:1110-1112 只借分层形状，ALLEGIANCE 层由
    // `allegianceAdmits`:18848-18853 独立承接、不与 KIND 混用。
    DeepPredicateRule {
        code: code_id("AHtc"),
        lookup_target: true,
        directed_hostile: true,
        kind_gate: true,
        allegiance_gate: true,
        level_gate: false,
    },
    // [取舍] `AOsh` 冲击波（`spells.ts:2352-2357,2363`）按
    // `lv(def,rank)` 取等级数据、按 `d()` 取槽位金额；等级门消费点
    // `world.ts:21841` / `:22134` 的 clamp 只借形状、不冻结真值。
    DeepPredicateRule {
        code: code_id("AOsh"),
        lookup_target: true,
        directed_hostile: true,
        kind_gate: true,
        allegiance_gate: true,
        level_gate: true,
    },
    // [取舍] `AUcs`（`spells.ts:2373-2380,2386`）同走 `d()`:870-873
    // 的 DataA..I 槽位读与缺值回落；`emitEffect` 表现派生不承接。
    DeepPredicateRule {
        code: code_id("AUcs"),
        lookup_target: true,
        directed_hostile: true,
        kind_gate: false,
        allegiance_gate: true,
        level_gate: true,
    },
    // [取舍] `AUim` 在 213 白名单内、C26 已登记「不读 `ctx.wave`、
    // 无预算」；本批只承接 `getUnit` 稳定 id 查表与 `hostile` 有向
    // 裁决形状，不新增预算 / 波前 / 第二套查表口径。
    DeepPredicateRule {
        code: code_id("AUim"),
        lookup_target: true,
        directed_hostile: true,
        kind_gate: false,
        allegiance_gate: false,
        level_gate: false,
    },
];

/// 单一查表出口：按 `code` 分派键取逐 code 深层判据形状。
///
/// 缺表 / 未登记 code（不在 213 真 code 白名单）/ 合成 fixture 返回
/// `None`，由既有消费点逐字节回落 C26 链，不让未登记 code 也承接。
pub fn deep_predicate_rule(code: DefId) -> Option<&'static DeepPredicateRule> {
    DEEP_PREDICATE_RULES.iter().find(|rule| rule.code == code)
}

/// 施法 `ctx` 的等价整数输入（真值全为运行时注入、不冻结）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct DeepPredicateCast {
    pub code: DefId,
    pub caster: EntityId,
    pub target: EntityId,
    pub rank: u32,
    pub hero_level: i64,
    pub is_hero: bool,
    pub is_flying: bool,
    /// `d()` 缺值回落（运行时注入，不冻结上游保底真值）。
    pub slot_fallback: i64,
    /// Q47.16 倍率真值（运行时注入，不冻结）。
    pub factor_raw: i64,
    /// `reqLevel` 等级真值（运行时注入，不冻结）。
    pub required_level: i64,
    /// `HeroAbilityLevelSkip` 等级真值（运行时注入，不冻结）。
    pub level_skip: i64,
}

/// 冻结定义 / 权威状态的只读输入视图（不持有可变引用）。
pub struct DeepPredicateInputs<'a> {
    /// 等级数据（`lv(def,rank)` 的 `levelData`）。
    pub levels: &'a [AbilityLevelDef],
    /// 稳定 `EntityId` 序单位表；`None` 等价缺表显式失败。
    pub units: Option<&'a DeepUnitTable>,
    /// 运行时注入的有向联盟矩阵（空矩阵 → team 回落）。
    pub alliance: &'a AllianceMatrix,
    /// 目标定义层分类（KIND 层，等价 `FactionUnitRole`）。
    pub role: Option<&'a FactionUnitRole>,
    /// 与 `spellapi_effects()` 双门控同族的 declared 门控回退半径。
    pub fallback_radius: i64,
}

/// 单条权威深层判据记录：全部为整数 / 布尔 / 稳定 `EntityId`。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct DeepPredicateRecord {
    pub code: DefId,
    pub caster: EntityId,
    pub target: EntityId,
    pub rank: u32,
    /// 沿用既有 `AbilitySemantic.value_slot` 派生的 `d()` 槽位。
    pub data_slot: u8,
    /// Q47.16 金额（`d()` 值乘运行时注入倍率）。
    pub amount_raw: i64,
    /// `requiredHeroLevel` 整数输出（等级门 clamp 同一来源）。
    pub required_hero_level: i64,
    pub hostile: bool,
    pub hostile_stage: HostileStage,
    pub kind_admitted: bool,
    pub allegiance_admitted: bool,
    pub allowed: bool,
}

/// 等级门裁决（结算 / 学习入口的真实读取结果，整数与稳定 `EntityId`）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct DeepPredicateLevelDecision {
    pub code: DefId,
    pub caster: EntityId,
    pub rank: u32,
    /// `cast.hero_level`，来自权威英雄态。
    pub hero_level: i64,
    /// `required_hero_level()` 的整数输出。
    pub required_hero_level: i64,
    /// `downgrade_level()` 的 1-based 钳制结果（只登记，不静默续跑）。
    pub clamped_rank: u32,
}

/// 等级门显式失败登记（不静默降级为 `rank=1` 或空判据）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct DeepPredicateLevelRejection {
    pub code: DefId,
    pub caster: EntityId,
    pub rank: u32,
    pub hero_level: i64,
    pub required_hero_level: i64,
    /// `DeepPredicateError::reason_code()` 稳定码。
    pub reason_code: u8,
}

/// 等级门权威运行态：稳定 `BTreeMap` 键序、无第二套查表口径。
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct DeepPredicateLevelGateState {
    pub decisions: BTreeMap<u32, DeepPredicateLevelDecision>,
    pub rejections: BTreeMap<u32, DeepPredicateLevelRejection>,
    pub next_id: u32,
}

impl DeepPredicateLevelGateState {
    /// 显式小端字节编码，字段顺序与 `first_difference()` 一致。
    pub fn hash(&self, hasher: &mut StateHasher) {
        hasher.write_u64(self.decisions.len() as u64);
        for (&id, decision) in &self.decisions {
            hasher.write_u32(id);
            hasher.write_u32(decision.code);
            hasher.write_u64(decision.caster.value());
            hasher.write_u32(decision.rank);
            hasher.write_i64(decision.hero_level);
            hasher.write_i64(decision.required_hero_level);
            hasher.write_u32(decision.clamped_rank);
        }
        hasher.write_u64(self.rejections.len() as u64);
        for (&id, rejection) in &self.rejections {
            hasher.write_u32(id);
            hasher.write_u32(rejection.code);
            hasher.write_u64(rejection.caster.value());
            hasher.write_u32(rejection.rank);
            hasher.write_i64(rejection.hero_level);
            hasher.write_i64(rejection.required_hero_level);
            hasher.write_u8(rejection.reason_code);
        }
        hasher.write_u32(self.next_id);
    }

    /// 首个差异字段的稳定诊断名。
    pub fn first_difference(&self, other: &Self) -> Option<&'static str> {
        if self.decisions != other.decisions {
            return Some("deep_predicate_level_decisions");
        }
        if self.rejections != other.rejections {
            return Some("deep_predicate_level_rejections");
        }
        if self.next_id != other.next_id {
            return Some("deep_predicate_level_next_id");
        }
        None
    }
}

/// 等级门结算入口：`requiredHeroLevel` / `learnAllowed` / `downgradeLevel`
/// 三处真读 `cast.hero_level`（`world.ts:21841` / `:22134` 形状）。
///
/// 门不通过返回带英文 `reason=` 的 `Err`，消费点 MUST 显式登记失败并
/// 返回、MUST NOT 把 `clamped_rank` 当作静默降级后的继续施法等级。
pub fn check_level_gate(
    cast: &DeepPredicateCast,
) -> Result<DeepPredicateLevelDecision, DeepPredicateError> {
    let required = required_hero_level(cast.required_level, cast.level_skip, cast.rank);
    let clamped_rank = downgrade_level(
        cast.rank,
        cast.hero_level,
        cast.required_level,
        cast.level_skip,
    );
    let decision = DeepPredicateLevelDecision {
        code: cast.code,
        caster: cast.caster,
        rank: cast.rank,
        hero_level: cast.hero_level,
        required_hero_level: required,
        clamped_rank,
    };
    if !learn_allowed(
        cast.hero_level,
        cast.required_level,
        cast.level_skip,
        cast.rank,
    ) {
        return Err(DeepPredicateError::HeroLevelRequirement {
            required,
            actual: cast.hero_level,
        });
    }
    Ok(decision)
}

/// C27 新增权威运行态：挂在 `Snapshot` 顶层字段，随
/// `compute_state_hash` / 快照 / `restore_snapshot` /
/// `first_difference()` 四处同步（ADR 0002 §6-8）。
///
/// `records` 用 `BTreeMap<u32, DeepPredicateRecord>` 稳定键序，
/// 记录内 `caster` / `target` 为稳定 `EntityId`；无独立随机源、
/// 无新增帧阶段、不改 `step()` 既有阶段顺序。
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct DeepPredicateRuntimeState {
    pub records: BTreeMap<u32, DeepPredicateRecord>,
    pub next_id: u32,
    /// C28：seed-before-script 注入的有向联盟矩阵权威真值（grants + written）。
    pub alliance: AllianceMatrix,
    /// C28：等级门裁决与显式失败登记（进四处同步）。
    pub level_gate: DeepPredicateLevelGateState,
}

impl DeepPredicateRuntimeState {
    /// 进 `compute_state_hash()` 的 FNV-1a 链：显式小端字节编码，
    /// 字段顺序与 `first_difference()` 一致，漏接任一字段 MUST 验红。
    pub fn hash(&self, hasher: &mut StateHasher) {
        hasher.write_u64(self.records.len() as u64);
        for (&id, record) in &self.records {
            hasher.write_u32(id);
            hasher.write_u32(record.code);
            hasher.write_u64(record.caster.value());
            hasher.write_u64(record.target.value());
            hasher.write_u32(record.rank);
            hasher.write_u8(record.data_slot);
            hasher.write_i64(record.amount_raw);
            hasher.write_i64(record.required_hero_level);
            hasher.write_u8(u8::from(record.hostile));
            hasher.write_u8(hostile_stage_code(record.hostile_stage));
            hasher.write_u8(u8::from(record.kind_admitted));
            hasher.write_u8(u8::from(record.allegiance_admitted));
            hasher.write_u8(u8::from(record.allowed));
        }
        hasher.write_u32(self.next_id);
        // C28：真实联盟矩阵与等级门运行态进同一条 FNV-1a 链（四处同步）。
        self.alliance.hash(hasher);
        self.level_gate.hash(hasher);
    }

    /// 首个差异字段的稳定诊断名（ADR 0002 §5）。
    pub fn first_difference(&self, other: &Self) -> Option<&'static str> {
        if self.records != other.records {
            return Some("deep_predicate_records");
        }
        if self.next_id != other.next_id {
            return Some("deep_predicate_next_id");
        }
        // C28：矩阵 / 等级门权威字段按命名 owner 清单定位首个差异。
        if let Some(field) = self.alliance.first_difference(&other.alliance) {
            return Some(field);
        }
        if let Some(field) = self.level_gate.first_difference(&other.level_gate) {
            return Some(field);
        }
        None
    }
}

/// 由逐 code 规则组 + 运行时注入真值 + 权威单位表派生单条权威记录。
///
/// **双门控**（与 `spellapi_effects()` 同族、单一查表出口、无
/// `.or_else` 绕过）：`deep_predicate_rule()` 的静态表命中 +
/// `semantics_by_code()` 的 213 白名单，再叠加 `wave_chain_field()`
/// declared 门控；缺表 / 未登记 code / 缺真值 / 缺单位（显式失败）/
/// 中性夹具返回 `None` 逐字节回落 C26 链。槽位沿用既有
/// `AbilitySemantic.value_slot` 派生口径，倍率 / 保底 / 等级数值全由
/// 参数注入、不冻结进编译期默认常量（ADR 0004）。
pub fn derive_deep_predicate(
    inputs: &DeepPredicateInputs<'_>,
    cast: DeepPredicateCast,
) -> Option<DeepPredicateRecord> {
    let rule = deep_predicate_rule(cast.code)?;
    let semantic = semantics_by_code(cast.code)?;
    let level = lv(inputs.levels, cast.rank)?;
    wave_chain_field(Some(level), inputs.fallback_radius)?;
    let allowed = target_allowed_chain(
        inputs.units,
        inputs.alliance,
        cast.caster,
        cast.target,
        if rule.kind_gate { level.targs_mask } else { 0 },
        if rule.allegiance_gate {
            level.targs_mask
        } else {
            0
        },
        inputs.role,
        cast.is_hero,
        cast.is_flying,
    )
    .ok()?;
    let data_slot = semantic.value_slot.min(8) as u8;
    let amount_raw = deep_q47_mul(d(level, data_slot, cast.slot_fallback), cast.factor_raw);
    let hero_requirement = if rule.level_gate {
        required_hero_level(cast.required_level, cast.level_skip, cast.rank)
    } else {
        0
    };
    Some(DeepPredicateRecord {
        code: cast.code,
        caster: cast.caster,
        target: cast.target,
        rank: cast.rank,
        data_slot,
        amount_raw,
        required_hero_level: hero_requirement,
        hostile: allowed.hostile.hostile,
        hostile_stage: allowed.hostile.stage,
        kind_admitted: allowed.kind_admitted,
        allegiance_admitted: allowed.allegiance_admitted,
        allowed: allowed.allowed,
    })
}
