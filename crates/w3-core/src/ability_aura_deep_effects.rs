//! C25：14 个 `AURA_BUFFS` 光环的逐 code 深层语义规则组与派生 stat 账本。
//!
//! 上游 `openwar3`（MIT，固定提交 `f66d2830`）`src/sim/spells.ts`
//! 的 `AURA_BUFFS`（`:5288-5355`）是运行时 `Record<string,(lvl)=>AuraEffect[]>`
//! 分派（`world.ts::applyAuras` `:18093` 的 `AURA_BUFFS[ab.code]`），
//! 14 个光环不在 `SPELL_HANDLERS`（`spells.ts:1696`）。C23 只承接了这
//! 14 类的**静态形状**；本模块承接其深层语义：光环 kind、主槽 / 双列
//! 次槽、`rangedOnly` / `meleeOnly` / `undispellable` / `duration` /
//! `pctOfMax` 标记、敌我三解 side 形状，以及 armor / manaRegen /
//! 生命恢复 / 加速 / 伤害百分比 / 吸血 / 荆棘 / 持续伤害 / 按上限
//! 恢复等九类派生 stat 账本（上游 `recomputeStats` 逐 kind 派生：
//! `world.ts:16425-16426,16449,16483,16563,16603,16609,16612,16629`）。
//!
//! `AuraEffect` 8 字段（kind / value / value2? / rangedOnly? / meleeOnly? /
//! duration? / pctOfMax? / undispellable?，`spells.ts:5261-5283`）与
//! `BuffKind`（`world.ts:729-742`）、`d(lvl,i,def=0)`（`:870-873`）、
//! `lv(def,rank)`（`:5100-5102`）逐条登记在 14 条中文注释中；槽位真值 /
//! 倍率 / radius / duration 一律运行时读玩家本机合法导出表注入、不冻结
//! 进编译期默认常量（ADR 0004），派生沿用 `level.data[slot]` /
//! `level.data_fixed[slot]` 与既有 `AbilitySemantic.value_slot` 口径。
//!
//! 受益集判据与每帧结算只借上游形状、不借鉴其数值路线：`radius` 用整数
//! 平方比较（`r2=radius*radius`:18139 / `dx*dx+dy*dy>r2`:18159-18161），
//! MUST NOT 引 `Math.hypot`（`world.ts:4751,5536`）/ `Infinity` 半径；
//! 敌我三解 side 由既有 `targs_mask` 旗标派生（`auraSide`:18327-18339、
//! `targetAllowed`:18797）；`rangedOnly`:18171 / `meleeOnly`:18176,:18264-18267
//! 由权威武器标记判定（`ranged=!!t.weapon?.ranged`:18168）；`pctOfMax`
//! 时 `value=e.value*(manaRegen?t.maxMana:t.maxHp)`:18179 由目标
//! `max_hp` / `max_mana` 参与 Q47.16 定点乘算；`undispellable` / duration /
//! aura-TTL 由 `BuffInstance` 旗标与整数刷新时钟承接（`survivesDispel`:
//! `spells.ts:1384-1385`、`AURA_TICK`:3911 / `AURA_REFRESH`:3916），
//! `timeLeft` MUST NOT 用浮点。同组多源同帧取 max（`auraPassHeld`:
//! 18450-18460、`auraGroup="${code}:${kind}"`:18314）、`dot` 每帧伤害
//! 走 `tickBuffs`:17391-17395 等价整数帧结算路径。
//!
//! **不借鉴**：`api.rng()`（`spells.ts:37`）独立随机流 / `tick(dt)`
//! 浮点秒制（`world.ts:25873`）/ `auraClock -= dt`（`:26136-26138`）/
//! `emitEffect`（`spells.ts:199,1495`）表现层 / `getUnit` · `hostile` ·
//! `lv` 深层判据 / `ctx.wave` 预算重入（`:726-727`）/ TS 源文件 /
//! 依赖或子模块。四字符 code 是引擎自研逻辑的分派键（Original code，
//! ADR 0001 2026-12-26 复核记录），不是暴雪资产。
//!
//! 编译期静态表按 C9 先例不进 `compute_defs_hash` / 内容身份，也不直接
//! 进状态哈希 / 快照（已知限制）；深层结算派生出的权威字段由
//! `WorldGameplayState` / `UnitGameplayState` 承接并进四处同步（ADR 0002）。
//! 零 IO / 零 `f32`·`f64` / 零 `HashMap` / 零墙钟 / 零独立随机源，
//! 30 Hz 整数帧、`SimFixed` Q47.16 与 FNV-1a 显式字节编码不变。

use std::collections::BTreeMap;

use crate::ability_semantics::code_id;
use crate::ability_targeting::learned_level_at;
use crate::entity::EntityId;
use crate::gameplay::{AbilityLevelDef, DefId, FrozenDefinitions};
use crate::state_hash::StateHasher;

/// Q47.16 小数位数（与 `fixed::FRACTIONAL_BITS` 同值，避免第二套口径）。
pub const AURA_FRACTIONAL_BITS: u32 = 16;

/// 派生 stat 种类（九类，只用于权威态显式字节编码与账本分槽，
/// **不是** `EffectKind` 码、不改 `effect_kind_code()` 码 0–20）。
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum AuraStatKind {
    /// 护甲加成（`world.ts:16425-16426`）。
    Armor,
    /// 法力恢复速率（`:16603`）。
    ManaRegen,
    /// 生命恢复速率（`:16609`）。
    HpRegen,
    /// 移速 + 攻速倍率（`:16563` / `:16449`）。
    Haste,
    /// 伤害百分比（乘法非加法，`damage=base*(1+damagePct)`:16483）。
    DamagePct,
    /// 吸血（`:16612`）。
    Lifesteal,
    /// 荆棘反伤（`:16629`）。
    Thorns,
    /// 持续伤害（`tickBuffs`:17391-17395）。
    Dot,
    /// 按最大生命 / 法力百分比恢复（`:18179`）。
    PctOfMax,
}

/// 派生 stat 种类的稳定整数码（仅权威态字节编码，不新增 `EffectKind` 码）。
pub fn aura_stat_kind_code(kind: AuraStatKind) -> u8 {
    match kind {
        AuraStatKind::Armor => 0,
        AuraStatKind::ManaRegen => 1,
        AuraStatKind::HpRegen => 2,
        AuraStatKind::Haste => 3,
        AuraStatKind::DamagePct => 4,
        AuraStatKind::Lifesteal => 5,
        AuraStatKind::Thorns => 6,
        AuraStatKind::Dot => 7,
        AuraStatKind::PctOfMax => 8,
    }
}

/// 敌我三解 side（上游 `auraSide`:18327-18339 由 `targs1` 旗标三解）。
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum AuraSide {
    /// 只作用同阵营（友方光环默认形状）。
    Friendly,
    /// 只作用异阵营（`Aapl` 唯一 hostile）。
    Hostile,
    /// 友敌皆可（`auraSide` 三解的第三支）。
    Both,
}

/// 三解 side 的稳定整数码（挂 `AuraState.side` 权威字段）。
pub fn aura_side_code(side: AuraSide) -> u8 {
    match side {
        AuraSide::Friendly => 0,
        AuraSide::Hostile => 1,
        AuraSide::Both => 2,
    }
}

/// 由稳定整数码解码三解 side；未知码显式拒绝、不静默回落。
pub fn decode_aura_side(code: u8) -> Option<AuraSide> {
    Some(match code {
        0 => AuraSide::Friendly,
        1 => AuraSide::Hostile,
        2 => AuraSide::Both,
        _ => return None,
    })
}

/// 由既有 `targs_mask` 旗标派生三解 side（`auraSide`:18327-18339、
/// `targetAllowed`:18797）；两旗标同置或同缺时为 `Both`，不引新真值表。
pub const AURA_SIDE_FRIENDLY_FLAG: u64 = 1 << 0;
pub const AURA_SIDE_HOSTILE_FLAG: u64 = 1 << 1;

/// 三解 side 的旗标派生（纯函数、零 IO）。
pub fn aura_side_from_flags(targs_mask: u64) -> AuraSide {
    let friendly = targs_mask & AURA_SIDE_FRIENDLY_FLAG != 0;
    let hostile = targs_mask & AURA_SIDE_HOSTILE_FLAG != 0;
    match (friendly, hostile) {
        (true, false) => AuraSide::Friendly,
        (false, true) => AuraSide::Hostile,
        _ => AuraSide::Both,
    }
}

/// 三解 side 的存活受益判据（纯函数、按稳定 `EntityId` 序调用）。
pub fn aura_side_allows(side: AuraSide, same_owner: bool) -> bool {
    match side {
        AuraSide::Friendly => same_owner,
        AuraSide::Hostile => !same_owner,
        AuraSide::Both => true,
    }
}

/// 单条逐 code 深层语义规则组（只登记形状与标记，不冻结数值真值）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct AuraDeepRule {
    /// 四字符 code 分派键（`AURA_BUFFS[ab.code]`，`world.ts:18093`）。
    pub code: DefId,
    /// `AuraEffect.kind` 对应的派生 stat 账本种类。
    pub stat: AuraStatKind,
    /// 上游 `d(lvl,i)` 主槽（`level.data[slot]` 运行时注入）。
    pub value_slot: u8,
    /// 双列 value2 次槽（0 表示无双列，1 表示 `data[1]`）。
    pub secondary_slot: u8,
    /// 双 effect 的次种类（`AUau` haste + hpRegen 两条 effect）。
    pub secondary_stat: Option<AuraStatKind>,
    /// 三解 side 形状（`Aapl` 为唯一 hostile）。
    pub side: AuraSide,
    /// `AuraEffect.rangedOnly`（`:5298`）。
    pub ranged_only: bool,
    /// `AuraEffect.meleeOnly`（`:5300-5307` 的 `meleeAttacker` 形状）。
    pub melee_only: bool,
    /// `AuraEffect.undispellable`（`survivesDispel`:1384-1385）。
    pub undispellable: bool,
    /// `AuraEffect.duration`（`Aapl` 的 d(0,120) 时长形状）。
    pub duration: bool,
    /// `AuraEffect.pctOfMax`（`:18179` 需目标 `max_hp` / `max_mana`）。
    pub pct_of_max: bool,
    /// `pctOfMax` 以 `max_mana` 为基数（`Aarm`），否则以 `max_hp` 为基数。
    pub pct_of_max_mana: bool,
}

/// 14 条逐 code 深层语义规则组（按 code 字面量升序、逐条唯一、全在
/// 213 真 code 白名单内）。逐条中文注释登记上游 `AuraEffect` 8 字段 /
/// `BuffKind` / 主槽 / 双列次槽 / 标记与 `AURA_BUFFS` 行锚；全部走
/// `AURA_BUFFS[ab.code]` 分派、不在 `SPELL_HANDLERS`:1696。
pub const AURA_DEEP_EFFECT_RULES: &[AuraDeepRule] = &[
    // [取舍] `AEah` thorns（`spells.ts:5308`）：kind=thorns、主槽 0，
    // 无 value2 / rangedOnly / meleeOnly / duration / pctOfMax /
    // undispellable 标记；对应 `world.ts:16629` 荆棘反伤账本。
    AuraDeepRule {
        code: code_id("AEah"),
        stat: AuraStatKind::Thorns,
        value_slot: 0,
        secondary_slot: 0,
        secondary_stat: None,
        side: AuraSide::Friendly,
        ranged_only: false,
        melee_only: false,
        undispellable: false,
        duration: false,
        pct_of_max: false,
        pct_of_max_mana: false,
    },
    // [取舍] `AEar` damagePct `rangedOnly`（`:5298`）：kind=damagePct、
    // 主槽 0，只作用带权威远程武器标记的受益者（`:18171`）。
    AuraDeepRule {
        code: code_id("AEar"),
        stat: AuraStatKind::DamagePct,
        value_slot: 0,
        secondary_slot: 0,
        secondary_stat: None,
        side: AuraSide::Friendly,
        ranged_only: true,
        melee_only: false,
        undispellable: false,
        duration: false,
        pct_of_max: false,
        pct_of_max_mana: false,
    },
    // [取舍] `AHab` manaRegen d(0,0.75)（`:5290`）：kind=manaRegen、
    // 主槽 0，对应 `world.ts:16603` 定点每秒速率，真值运行时注入。
    AuraDeepRule {
        code: code_id("AHab"),
        stat: AuraStatKind::ManaRegen,
        value_slot: 0,
        secondary_slot: 0,
        secondary_stat: None,
        side: AuraSide::Friendly,
        ranged_only: false,
        melee_only: false,
        undispellable: false,
        duration: false,
        pct_of_max: false,
        pct_of_max_mana: false,
    },
    // [取舍] `AHad` armor d(0,1.5)（`:5289`）：kind=armor、主槽 0，
    // 对应 `world.ts:16425-16426` 的 `bonusArmor` 派生账本。
    AuraDeepRule {
        code: code_id("AHad"),
        stat: AuraStatKind::Armor,
        value_slot: 0,
        secondary_slot: 0,
        secondary_stat: None,
        side: AuraSide::Friendly,
        ranged_only: false,
        melee_only: false,
        undispellable: false,
        duration: false,
        pct_of_max: false,
        pct_of_max_mana: false,
    },
    // [取舍] `AOac` damagePct（`:5299`）：kind=damagePct、主槽 0，
    // 无武器门控，对应 `damage=base*(1+damagePct)`:16483。
    AuraDeepRule {
        code: code_id("AOac"),
        stat: AuraStatKind::DamagePct,
        value_slot: 0,
        secondary_slot: 0,
        secondary_stat: None,
        side: AuraSide::Friendly,
        ranged_only: false,
        melee_only: false,
        undispellable: false,
        duration: false,
        pct_of_max: false,
        pct_of_max_mana: false,
    },
    // [取舍] `AOae` haste 双列 d(0,0.1) + d(1,0.05)（`:5293`）：
    // 主槽 0 派生移速（`:16563`）、次槽 1 派生攻速 IAS（`:16449`）。
    AuraDeepRule {
        code: code_id("AOae"),
        stat: AuraStatKind::Haste,
        value_slot: 0,
        secondary_slot: 1,
        secondary_stat: None,
        side: AuraSide::Friendly,
        ranged_only: false,
        melee_only: false,
        undispellable: false,
        duration: false,
        pct_of_max: false,
        pct_of_max_mana: false,
    },
    // [取舍] `AUau` haste + hpRegen 两条 effect（`:5294-5297`）：
    // 主槽 0 为 haste、次槽 1 的 value2 走 `HpRegen` 次种类（`:16609`）。
    AuraDeepRule {
        code: code_id("AUau"),
        stat: AuraStatKind::Haste,
        value_slot: 0,
        secondary_slot: 1,
        secondary_stat: Some(AuraStatKind::HpRegen),
        side: AuraSide::Friendly,
        ranged_only: false,
        melee_only: false,
        undispellable: false,
        duration: false,
        pct_of_max: false,
        pct_of_max_mana: false,
    },
    // [取舍] `AUav` lifesteal `meleeOnly`（`:5300-5307`）：kind=lifesteal、
    // 主槽 0，只作用近战受益者（`meleeAttacker`:18176,:18264-18267），
    // 对应 `world.ts:16612` 吸血战斗结算分支。
    AuraDeepRule {
        code: code_id("AUav"),
        stat: AuraStatKind::Lifesteal,
        value_slot: 0,
        secondary_slot: 0,
        secondary_stat: None,
        side: AuraSide::Friendly,
        ranged_only: false,
        melee_only: true,
        undispellable: false,
        duration: false,
        pct_of_max: false,
        pct_of_max_mana: false,
    },
    // [取舍] `Aabr` hpRegen `pctOfMax`（`:5337`）：按目标 `max_hp`
    // 参与 Q47.16 定点乘算（`:18179`），真值运行时注入不冻结。
    AuraDeepRule {
        code: code_id("Aabr"),
        stat: AuraStatKind::PctOfMax,
        value_slot: 0,
        secondary_slot: 0,
        secondary_stat: None,
        side: AuraSide::Friendly,
        ranged_only: false,
        melee_only: false,
        undispellable: false,
        duration: false,
        pct_of_max: true,
        pct_of_max_mana: false,
    },
    // [取舍] `Aakb` damagePct（`:5309`）：kind=damagePct、主槽 0，
    // 无武器门控，乘法派生而非加法叠加。
    AuraDeepRule {
        code: code_id("Aakb"),
        stat: AuraStatKind::DamagePct,
        value_slot: 0,
        secondary_slot: 0,
        secondary_stat: None,
        side: AuraSide::Friendly,
        ranged_only: false,
        melee_only: false,
        undispellable: false,
        duration: false,
        pct_of_max: false,
        pct_of_max_mana: false,
    },
    // [取舍] `Aapl` dot（`:5310-5317`）：唯一 hostile、主槽 1
    // （d(0,120) 是 duration 槽）、`undispellable` + `duration` 双标记，
    // 每帧伤害走 `tickBuffs`:17391-17395 等价整数帧结算路径。
    AuraDeepRule {
        code: code_id("Aapl"),
        stat: AuraStatKind::Dot,
        value_slot: 1,
        secondary_slot: 0,
        secondary_stat: None,
        side: AuraSide::Hostile,
        ranged_only: false,
        melee_only: false,
        undispellable: true,
        duration: true,
        pct_of_max: false,
        pct_of_max_mana: false,
    },
    // [取舍] `Aarm` manaRegen `pctOfMax`（`:5338`）：按目标 `max_mana`
    // 参与定点乘算，与 `Aabr` / `Aoar` 的 `max_hp` 基数分支相对。
    AuraDeepRule {
        code: code_id("Aarm"),
        stat: AuraStatKind::PctOfMax,
        value_slot: 0,
        secondary_slot: 0,
        secondary_stat: None,
        side: AuraSide::Friendly,
        ranged_only: false,
        melee_only: false,
        undispellable: false,
        duration: false,
        pct_of_max: true,
        pct_of_max_mana: true,
    },
    // [取舍] `Aasl` haste 或 slow 符号分支 d(0,-0.6) / d(1,0)
    // （`:5348-5354`）：主槽 0 + 双列次槽 1，金额为负表示减速，
    // 同组取最强按符号绝对值判定。
    AuraDeepRule {
        code: code_id("Aasl"),
        stat: AuraStatKind::Haste,
        value_slot: 0,
        secondary_slot: 1,
        secondary_stat: None,
        side: AuraSide::Friendly,
        ranged_only: false,
        melee_only: false,
        undispellable: false,
        duration: false,
        pct_of_max: false,
        pct_of_max_mana: false,
    },
    // [取舍] `Aoar` hpRegen `pctOfMax`（`:5336`）：按目标 `max_hp`
    // 参与定点乘算，与 `Aabr` 同基数分支。
    AuraDeepRule {
        code: code_id("Aoar"),
        stat: AuraStatKind::PctOfMax,
        value_slot: 0,
        secondary_slot: 0,
        secondary_stat: None,
        side: AuraSide::Friendly,
        ranged_only: false,
        melee_only: false,
        undispellable: false,
        duration: false,
        pct_of_max: true,
        pct_of_max_mana: false,
    },
];

/// 单一纯函数查表出口：按 `code` 分派键取逐 code 深层语义规则组。
///
/// 未登记 code（不在 213 真 code 白名单）/ 缺表 / 合成 fixture 返回
/// `None`，由既有每帧消费点逐字节回落 C24 链、不形成第二套查表口径。
pub fn aura_deep_rule(code: DefId) -> Option<&'static AuraDeepRule> {
    AURA_DEEP_EFFECT_RULES
        .iter()
        .find(|entry| entry.code == code)
}

/// 九类派生 stat 账本（每帧重算、按组取最强、不叠加）。
///
/// 挂在 `StatMods.aura_deep` 权威字段上，全整数 Q47.16 raw；
/// `hash()` 显式小端编码进 FNV-1a，快照 / 恢复 / `first_difference()`
/// 由 `UnitGameplayState` 整体克隆与比较覆盖（ADR 0002 四处同步）。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct AuraDeepLedger {
    pub armor: i64,
    pub mana_regen: i64,
    pub hp_regen: i64,
    /// 移速倍率（`:16563`）。
    pub haste_move: i64,
    /// 攻速倍率 IAS（`:16449`）。
    pub haste_attack: i64,
    pub damage_pct: i64,
    pub lifesteal: i64,
    pub thorns: i64,
    pub dot: i64,
    /// 按 `max_hp` 解析出的恢复量。
    pub pct_of_max_hp: i64,
    /// 按 `max_mana` 解析出的恢复量。
    pub pct_of_max_mana: i64,
}

/// 同组取最强（按符号绝对值，负金额的减速不被正金额吞掉），
/// 替代每帧 `saturating_add` 叠加（`auraPassHeld`:18450-18460）。
pub fn strongest_value(current: i64, candidate: i64) -> i64 {
    let a = (current as i128).abs();
    let b = (candidate as i128).abs();
    if b > a { candidate } else { current }
}

impl AuraDeepLedger {
    /// 显式小端编码进 FNV-1a，字段顺序固定、与账本字段顺序一致。
    pub fn hash(&self, hasher: &mut StateHasher) {
        hasher.write_i64(self.armor);
        hasher.write_i64(self.mana_regen);
        hasher.write_i64(self.hp_regen);
        hasher.write_i64(self.haste_move);
        hasher.write_i64(self.haste_attack);
        hasher.write_i64(self.damage_pct);
        hasher.write_i64(self.lifesteal);
        hasher.write_i64(self.thorns);
        hasher.write_i64(self.dot);
        hasher.write_i64(self.pct_of_max_hp);
        hasher.write_i64(self.pct_of_max_mana);
    }

    /// 中性（无光环命中）判据：派生账本全 0。
    pub fn is_neutral(&self) -> bool {
        *self == Self::default()
    }

    /// 按 stat 种类取最强写入对应账本（不叠加）。
    pub fn take(&mut self, kind: AuraStatKind, amount: i64, mana_base: bool) {
        match kind {
            AuraStatKind::Armor => self.armor = strongest_value(self.armor, amount),
            AuraStatKind::ManaRegen => {
                self.mana_regen = strongest_value(self.mana_regen, amount);
            }
            AuraStatKind::HpRegen => {
                self.hp_regen = strongest_value(self.hp_regen, amount);
            }
            AuraStatKind::Haste => {
                self.haste_move = strongest_value(self.haste_move, amount);
            }
            AuraStatKind::DamagePct => {
                self.damage_pct = strongest_value(self.damage_pct, amount);
            }
            AuraStatKind::Lifesteal => {
                self.lifesteal = strongest_value(self.lifesteal, amount);
            }
            AuraStatKind::Thorns => self.thorns = strongest_value(self.thorns, amount),
            AuraStatKind::Dot => self.dot = strongest_value(self.dot, amount),
            AuraStatKind::PctOfMax => {
                if mana_base {
                    self.pct_of_max_mana = strongest_value(self.pct_of_max_mana, amount);
                } else {
                    self.pct_of_max_hp = strongest_value(self.pct_of_max_hp, amount);
                }
            }
        }
    }

    /// 按规则组把主 / 次槽金额落到对应账本（每帧重算、同组取最强）。
    pub fn apply_rule(&mut self, rule: &AuraDeepRule, amount: AuraDeepAmount) {
        self.take(rule.stat, amount.primary, rule.pct_of_max_mana);
        if let Some(kind) = rule.secondary_stat {
            self.take(kind, amount.secondary, false);
        } else if rule.stat == AuraStatKind::Haste {
            self.haste_attack = strongest_value(self.haste_attack, amount.secondary);
        }
    }
}

/// 单帧单规则派生的主 / 次槽金额（Q47.16 raw，全整数）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct AuraDeepAmount {
    pub primary: i64,
    pub secondary: i64,
}

impl AuraDeepAmount {
    /// 中性（缺表 / 合成 fixture）判据：主次槽全 0，不派生任何权威态。
    pub fn is_neutral(&self) -> bool {
        self.primary == 0 && self.secondary == 0
    }
}

/// Q47.16 定点乘算：i128 中间量、乘法后 `>>16`，饱和到 i64 不回绕。
///
/// 用于 `pctOfMax` 的 `value=e.value*(manaRegen?t.maxMana:t.maxHp)`
/// （`world.ts:18179`）；MUST NOT 用 `f64` 比例或超越函数。
pub fn q47_mul(a: i64, b: i64) -> i64 {
    let product = (a as i128) * (b as i128);
    let scaled = product >> AURA_FRACTIONAL_BITS;
    scaled.clamp(i64::MIN as i128, i64::MAX as i128) as i64
}

/// 由规则组 + 运行时注入的等级真值 + 目标 `max_hp` / `max_mana`
/// 派生本帧金额（纯函数、零 IO）。
///
/// 主槽取 `level.data[value_slot]`、次槽取 `level.data[secondary_slot]`、
/// `pctOfMax` 倍率取 `level.data_fixed[value_slot]`（Q47.16 raw），
/// 均为本机合法导出表注入、不冻结进编译期默认常量（ADR 0004）。
pub fn aura_deep_amount(
    rule: &AuraDeepRule,
    level: &AbilityLevelDef,
    max_hp: i64,
    max_mana: i64,
) -> AuraDeepAmount {
    let slot = (rule.value_slot as usize).min(level.data.len() - 1);
    let secondary_slot = (rule.secondary_slot as usize).min(level.data.len() - 1);
    let secondary = if rule.secondary_slot > 0 {
        level.data[secondary_slot]
    } else {
        0
    };
    let primary = if rule.pct_of_max {
        let base = if rule.pct_of_max_mana {
            max_mana
        } else {
            max_hp
        };
        q47_mul(level.data_fixed[slot], base)
    } else {
        level.data[slot]
    };
    AuraDeepAmount { primary, secondary }
}

/// radius 的整数平方比较（`r2=radius*radius`:18139 /
/// `dx*dx+dy*dy>r2`:18159-18161），不用 `Math.hypot` / 开方 / `Infinity`。
///
/// `radius_raw` 与 `dx` / `dy` 均为 Q47.16 raw 域整数；i128 中间量
/// 保证大坐标平方不溢出。半径非正（缺表 / 中性夹具）时不派生受益集。
pub fn within_aura_radius(radius_raw: i64, dx: i64, dy: i64) -> bool {
    if radius_raw <= 0 {
        return false;
    }
    let r = radius_raw as i128;
    let x = dx as i128;
    let y = dy as i128;
    x * x + y * y <= r * r
}

/// 权威武器标记判据（`ranged=!!t.weapon?.ranged`:18168）：
/// `rangedOnly`:18171 只作用远程、`meleeOnly`:18176,:18264-18267
/// 只作用近战，其余不门控。
pub fn weapon_matches(rule: &AuraDeepRule, ranged_weapon: bool) -> bool {
    if rule.ranged_only {
        ranged_weapon
    } else if rule.melee_only {
        !ranged_weapon
    } else {
        true
    }
}

/// 同组键形状（`auraGroup="${code}:${kind}"`:18314），仅作纯函数分组依据。
pub fn aura_group_key(rule: &AuraDeepRule) -> (u32, u8) {
    (rule.code, aura_stat_kind_code(rule.stat))
}

/// 受益单位的只读投影（由调用方按 `BTreeMap` 稳定 `EntityId` 序传入）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct AuraUnitView {
    pub id: EntityId,
    pub owner: u8,
    pub alive: bool,
    pub x_raw: i64,
    pub y_raw: i64,
    /// 权威武器标记（由既有 `attack_range` 权威字段在实体创建时派生）。
    pub weapon_ranged: bool,
    /// 目标最大生命（`pctOfMax` 解析用，含既有 `stat_mods.max_hp`）。
    pub max_hp: i64,
    /// 目标最大法力（`pctOfMax` 解析用）。
    pub max_mana: i64,
}

/// 短时 Buff 记录（整数刷新时钟 + 不可驱散旗标，全整数帧）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct AuraDeepBuff {
    pub target: EntityId,
    pub amount: i64,
    pub duration_frames: u32,
    /// 整数刷新时钟（`AURA_TICK`:3911 / `AURA_REFRESH`:3916 形状）。
    pub refresh_frames: u32,
    /// `survivesDispel`:`spells.ts:1384-1385`。
    pub undispellable: bool,
}

/// 每帧重算的深层光环计划（纯函数产物、非权威态本身）。
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct AuraDeepPlan {
    /// 按稳定 `EntityId` 键序的派生账本（同组取最强、不叠加）。
    pub ledgers: BTreeMap<EntityId, AuraDeepLedger>,
    /// 按稳定序的短时 Buff 记录（同目标同额只留一条）。
    pub buffs: Vec<AuraDeepBuff>,
    /// 按稳定序的 `dot` 每帧伤害金额。
    pub dots: Vec<(EntityId, i64)>,
}

/// 由既有 `auras` 运行态 + 冻结定义 + 稳定 `EntityId` 单位视图派生本帧
/// 深层光环计划（纯函数、零 IO、单一查表出口）。
///
/// 走 `AURA_BUFFS[ab.code]` 分派（`world.ts:18093`）、`learned_level_at()`
/// 取运行时注入的等级真值；受益集判据按 radius 整数平方 / 三解 side /
/// 武器门控 / `pctOfMax` 逐项过滤，同组取最强、不叠加（`auraPassHeld`
/// :18450-18460）；缺表 / 未登记 code / 合成 fixture（金额与半径全 0）
/// 不派生，逐字节回落 C24 链。
pub fn aura_deep_plan(
    auras: &[crate::gameplay::AuraState],
    defs: &FrozenDefinitions,
    ability_levels: &BTreeMap<(EntityId, DefId), u32>,
    units: &[AuraUnitView],
) -> AuraDeepPlan {
    let mut plan = AuraDeepPlan::default();
    for &aura in auras {
        let Some(def) = defs.abilities().get(&aura.ability) else {
            continue;
        };
        let Some(rule) = aura_deep_rule(def.semantic_code) else {
            continue;
        };
        let learned = ability_levels
            .get(&(aura.source, aura.ability))
            .copied()
            .unwrap_or(1);
        let Some(level) = learned_level_at(def, learned) else {
            continue;
        };
        let Some(source) = units
            .iter()
            .find(|view| view.id == aura.source && view.alive)
        else {
            continue;
        };
        // `Aapl` 唯一 hostile 以规则组为准，其余由既有旗标三解派生。
        let side = if rule.side == AuraSide::Hostile {
            AuraSide::Hostile
        } else {
            decode_aura_side(aura.side).unwrap_or(AuraSide::Friendly)
        };
        let radius_raw = aura.radius_raw;
        for &unit in units {
            if !unit.alive
                || !within_aura_radius(
                    radius_raw,
                    unit.x_raw - source.x_raw,
                    unit.y_raw - source.y_raw,
                )
                || !aura_side_allows(side, unit.owner == source.owner)
                || !weapon_matches(rule, unit.weapon_ranged)
            {
                continue;
            }
            let amount = aura_deep_amount(rule, level, unit.max_hp, unit.max_mana);
            if amount.is_neutral() {
                continue;
            }
            plan.ledgers
                .entry(unit.id)
                .or_default()
                .apply_rule(rule, amount);
            if rule.stat == AuraStatKind::Dot {
                plan.dots.push((unit.id, amount.primary.max(0)));
            }
            if (rule.duration || rule.undispellable)
                && !plan
                    .buffs
                    .iter()
                    .any(|record| record.target == unit.id && record.amount == amount.primary)
            {
                plan.buffs.push(AuraDeepBuff {
                    target: unit.id,
                    amount: amount.primary,
                    duration_frames: level.duration_frames,
                    refresh_frames: level.duration_frames,
                    undispellable: rule.undispellable,
                });
            }
        }
    }
    plan
}

/// C25：`Settlement` 单一所有者的光环深层短时 Buff 结算入口。
///
/// 上游 `applyBuffInternal`:18183 落 `timeLeft` / `aura` /
/// `undispellable` / `group`，`auraPassHeld`:18450-18460 同组多源
/// 同帧只取最强；本项目以整数帧 `remaining` / `refresh_frames`
/// 承接，MUST NOT 用浮点 `timeLeft`、MUST NOT 每帧叠加 Buff 实例。
/// 命中既有同类同额实例且刷新时钟到点时只刷新，不新增实例；
/// 时钟未到点（已有同类同额实例）时不改动任何权威态。
impl crate::gameplay::Settlement {
    pub(crate) fn aura_deep_buff(
        vitals: &mut crate::gameplay::Vitals<'_>,
        kind: crate::gameplay::EffectKind,
        amount: i64,
        duration_frames: u32,
        refresh_frames: u32,
        undispellable: bool,
    ) -> crate::gameplay::EffectOutcome {
        use crate::gameplay::EffectOutcome;
        if !*vitals.alive {
            return EffectOutcome::NoEffect;
        }
        let found = vitals
            .buffs
            .iter()
            .position(|buff| buff.kind == kind && buff.amount == amount);
        match found {
            Some(index) => {
                let buff = &mut vitals.buffs[index];
                // 时钟未到点时不改动任何权威态、不叠加新实例。
                if buff.refresh_frames != 0 {
                    return EffectOutcome::NoEffect;
                }
                buff.remaining = duration_frames;
                buff.refresh_frames = refresh_frames;
                buff.undispellable = undispellable;
                EffectOutcome::Applied
            }
            None => {
                vitals.buffs.push(crate::gameplay::BuffInstance {
                    kind,
                    amount,
                    remaining: duration_frames,
                    undispellable,
                    refresh_frames,
                });
                EffectOutcome::Applied
            }
        }
    }
}

/// 既有 Buff 链的中性构造（C25 两新增字段取中性值，逐字节不变）。
impl crate::gameplay::BuffInstance {
    pub fn plain(kind: crate::gameplay::EffectKind, amount: i64, remaining: u32) -> Self {
        Self {
            kind,
            amount,
            remaining,
            undispellable: false,
            refresh_frames: 0,
        }
    }
}

/// `AuraState` 首个差异字段的稳定诊断名（外置 helper，守 `gameplay.rs`
/// 单文件代码预算；字段顺序与 `WorldGameplayState::hash` 一致）。
pub fn aura_state_first_difference(
    mine: &crate::gameplay::AuraState,
    theirs: &crate::gameplay::AuraState,
) -> Option<&'static str> {
    if mine.source != theirs.source {
        return Some("aura_source");
    }
    if mine.ability != theirs.ability {
        return Some("aura_ability");
    }
    if mine.remaining != theirs.remaining {
        return Some("aura_remaining");
    }
    if mine.side != theirs.side {
        return Some("aura_side");
    }
    if mine.radius_raw != theirs.radius_raw {
        return Some("aura_radius_raw");
    }
    if mine.duration_frames != theirs.duration_frames {
        return Some("aura_duration_frames");
    }
    None
}

/// 由等级真值派生 `AuraState` 的三解 side / radius / duration 权威字段
/// （`applyAuras`:18108 的 `lvl.area`、`applyBuffInternal`:18183 的时效）。
///
/// 缺表 / 合成 fixture 返回中性三元组（友方 side、零半径、零时效），
/// 不冻结进编译期默认常量（ADR 0004）。
pub fn aura_state_flags(level: Option<&AbilityLevelDef>) -> (u8, i64, u32) {
    let Some(level) = level else {
        return (aura_side_code(AuraSide::Friendly), 0, 0);
    };
    (
        aura_side_code(aura_side_from_flags(level.targs_mask)),
        level.area_raw,
        level.duration_frames,
    )
}
