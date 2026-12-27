//! C18 / C19 / C20 / C21 D1：`SpellApi` 逐 code 原语规则组（编译期静态表与单一查表出口）。
//!
//! 承接 `openwar3`（MIT，固定提交 `f66d2830`）`src/sim/spells.ts` 的
//! `SPELL_HANDLERS` 区 18 类 `SpellApi` 动作（C18 的 `dispel` 8 处 /
//! `endBuffGroup` 2 处 / `burnMana` 4 处 / `holdPosition` 1 处 /
//! `dismissSummons` 1 处，C19 追加 `applyBuff` 62 / `spellHeal` 11 /
//! `addSpellField` 15 / `launchWave` 3 / `requestSummon` 4，C20 追加
//! `spellDamage` 25 / `morphToggle` 9 / `emitLightning` 7 / `killUnit` 5 /
//! `claimCorpses` 3 / `hexUnit` 3 / `revealArea` 3 / `changeOwner` 3）
//! 逐 code 调用点的 **分派形状**，按 ADR 0001 2026-12-26 复核记录用 Rust
//! 重写等价逻辑、不复制 TypeScript 源文件、不引入依赖 / 子模块 / 明文词表
//! 真值 / `war3map.w3a` 覆盖 / JASS VM。表内四字符 code 仅是引擎自研逻辑
//! 的分派键（`code_id()` 派生的 `DefId`），不是暴雪资产；数值真值运行时由
//! 玩家本机合法导出表注入、不冻结进编译期默认常量（ADR 0004）。
//!
//! C21 在 C20 的 169 条 / 124 code 之上展开共享 helper 与对象内别名引用键，
//! 全表重排为 **221 条 / 165 个 unique code**（169 + 52 条、124 + 41 code），
//! 按 code 字面量升序、同 code 相邻连续段、同 code 内 `effect_kind_code`
//! 升序再 action 名稳定序登记，`spellapi_rules_by_code()` 一次给出。
//! `SpellApiAction` 仍是 18 变体、C21 只把既有动作展开到新 code。
//! 52 条分布 `requestSummon` 20 / `applyBuff` 10 / `spellDamage` 6 /
//! `claimCorpses` 5 / `revealArea` 5 / `addSpellField` 2 / `launchWave` 2 /
//! `spellHeal` 2；41 code = 33 个共享 helper code（9 个 helper 一层 +
//! `summonSpell`→`summonMany` 二层）+ 8 个对象内别名引用键 code
//! （`ACtb ACtc AHtb AHtc Aosl Aslo AUfa AUfu`）。221 条 ≠ 213 code，
//! 不冒充 213 个 code 逐项对齐；合并后剩 48 code。
//!
//! 剩余 89 code 三类归属如实登记：① 41 code 由本批规则组承接；
//! ② 14 code 为对象外 `AURA_BUFFS` 条目（无 handler、`applyAuras` 每帧
//! 驱动），已由 `ABILITY_SEMANTICS` / `CODE_ACTION_SLOTS` 定义层机制承接，
//! 光环每帧驱动需新权威字段属固有盲区；③ 34 code 属固有盲区 / 表现层 /
//! 已承接 targeting helper（2 个 `devourSpell` 别名键 + 32 个运行时动作
//! code），需运行时 `ctx` / 对象展开 / 新 `EffectKind` 变体，不另登记。
//! `emitEffect` 表现层 / `getUnit` 已承接 targeting helper / `hostile` 等
//! 判据 helper 均不承接。C20「对象外别名表」措辞就地订正为 `AURA_BUFFS`、
//! 计数 14 不变；`code` vs `alias` 分派语义在上游 `src/data/abilities.ts`。
//!
//! [取舍] C19 / C20 / C21 的动作只映射到**既有** `EffectKind`
//! （C2 码 0–20）：`applyBuff`→`BuffStat`(2)、`spellHeal`→`Heal`(1)、
//! `addSpellField`→`Zone`(4)（`WAVE_FIELDS={AHbz,ANrf}` 或
//! `AREA_WAVE_RULES` 命中时取 `Wave`(15)；C21 的 `AHbz` / `ANrf` 命中故
//! 取 `Wave`）、`launchWave`→`Wave`(15)、`requestSummon`→`Summon`(5) /
//! `SummonUnit`(17)（按 `CODE_ACTION_SLOTS` 是否已有 `SummonUnit` 槽位真值
//! 择一，C21 的 20 个新 code 均无该真值故一律 `Summon`）、`spellDamage` /
//! `killUnit`→`Damage`(0)、`morphToggle` / `hexUnit` / `changeOwner`→
//! `Transform`(8)、`emitLightning`→`ChainBounce`(11)、
//! `revealArea`→`Reveal`(16)、`claimCorpses`→`Resurrect`(18)；逐条注释
//! 登记「共享 helper / 别名引用键展开」依据与「不新增 `EffectKind` 码」，
//! 52 条只落到既有 7 种码 `Damage`(0) / `Heal`(1) / `BuffStat`(2) /
//! `Summon`(5) / `Wave`(15) / `Reveal`(16) / `Resurrect`(18)，不新增
//! `EffectKind` 变体 / proto 变体，`effect_kind_code()` 逐字节不动
//! （ADR 0005）。`Arpl` / `Arpm` 的 `replenishPulse` 定义体只有
//! `spellHeal`，不混入后随常量动作的 `applyBuff` / `spellDamage`。
//! 合并表 4 处 (code, primitive) 重复（`AEmb` / `Adtn` / `Asds` /
//! `Auco`）不变、C21 无新增重复；新增 41 code 与既有 124 code 不相交。
//!
//! 本模块只提供编译期静态表、纯函数查表与既有 `EffectDef` 组合派生：
//! 零 IO、零 `f64` / `HashMap` / 墙钟 / 独立随机源、零新增权威运行态
//! 字段，不触碰 `compute_state_hash` / 快照 / `first_difference()` /
//! 恢复四处同步与三版本号（24，不 bump）；静态表按 C9 先例不进
//! `compute_defs_hash` / 状态哈希 / 快照，登记为已知限制（两端静态表
//! 不同无法由内容身份显式拒绝的既有口径不变，ADR 0002）。
//! 不冒充规则已完整实现或已人工验收，`SpellApi` 运行时 `ctx` /
//! `casting` / `WaveImpact` 对象展开 / art / `dot` / `stun` /
//! `spellTypeMult` / `api.rng()` 独立随机流 / `tick(dt)` 浮点秒制 /
//! `SHARD_FALL` / `SHARD_GAP` / `magicImmune` / `provoke` /
//! `ctx.wave` 预算重入 / field 捕获 team/targetFlags / `emitEffect`
//! 表现层 / `raiseClaimed` / `possess` / `couple` / `decouple`
//! 等固有盲区保持已知限制，实现状态仍为「部分落地」。
use crate::ability_code_semantics::action_slots_by_code;
use crate::ability_semantics::{code_id, semantics_by_code};
use crate::ability_wave_field::wave_chain_field;
use crate::gameplay::{AbilityLevelDef, DefId, EffectDef, EffectKind};

/// 18 类 `SpellApi` 动作的引擎自研分派标志（不新增 `EffectKind` 码）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SpellApiAction {
    /// `api.dispel` 8 处调用点。
    Dispel,
    /// `api.endBuffGroup` 2 处调用点。
    EndBuffGroup,
    /// `api.burnMana` 4 处调用点。
    BurnMana,
    /// `api.holdPosition` 1 处调用点。
    HoldPosition,
    /// `api.dismissSummons` 1 处调用点。
    DismissSummons,
    /// `api.applyBuff` 62 处调用点。
    ApplyBuff,
    /// `api.spellHeal` 11 处调用点（上游恒 `d(lvl,0)`）。
    SpellHeal,
    /// `api.addSpellField` 15 处调用点。
    AddSpellField,
    /// `api.launchWave` 3 处调用点。
    LaunchWave,
    /// `api.requestSummon` 4 处调用点。
    RequestSummon,
    /// `api.spellDamage` 25 个 code 的魔法伤害形状（映射既有 `Damage`）。
    SpellDamage,
    /// `api.morphToggle` 9 个 code 的变身开关形状（映射既有 `Transform`）。
    MorphToggle,
    /// `api.emitLightning` 7 个 code 的闪电链弹射形状（映射既有 `ChainBounce`）。
    EmitLightning,
    /// `api.killUnit` 5 个 code 的直接击杀形状（映射既有 `Damage`）。
    KillUnit,
    /// `api.claimCorpses` 3 个 code 的尸体征用形状（映射既有 `Resurrect`）。
    ClaimCorpses,
    /// `api.hexUnit` 3 个 code 的变形术形状（映射既有 `Transform`）。
    HexUnit,
    /// `api.revealArea` 3 个 code 的区域显影形状（映射既有 `Reveal`）。
    RevealArea,
    /// `api.changeOwner` 3 个 code 的归属切换形状（映射既有 `Transform`）。
    ChangeOwner,
}

/// 单条逐 code 原语规则（只登记分派键 / 动作标志 / 既有原语，不登记数值真值）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct SpellApiPrimitiveRule {
    /// `code_id("XXXX")` 派生的稳定分派键。
    pub code: DefId,
    /// 18 类 `SpellApi` 动作标志。
    pub action: SpellApiAction,
    /// 映射到的既有 `EffectKind`（C2 码 0–20 逐字节不动）。
    pub primitive: EffectKind,
}

/// 逐 code 原语规则组（221 条 / 165 个 unique code；按 code 字面量升序、
/// 同 code 内按 `primitive` 的 `effect_kind_code` 升序再按 action 名稳定序；
/// 同 code 多动作多条且相邻连续，供连续段查表）。C21 展开 9 个共享
/// helper 与 8 个对象内别名引用键后 169 条 → 221 条、124 code → 165 code。
///
/// [取舍] C18 的五类动作：`dispel` 用 `Dispel`（码 13）、
/// `endBuffGroup` / `dismissSummons` 用 `RemoveBuffCategory`（码 10）、
/// `holdPosition` 用 `Transform`（码 8）、`burnMana` 用 `Damage`
/// （码 0）；C19 / C20 的动作见模块级说明，C21 的 52 条只映射既有
/// 7 种 `EffectKind`、逐条 [取舍] 注释登记展开依据与「不新增
/// `EffectKind` 码」。全部不新增 `EffectKind` 码、不升级 proto 变体；
/// `amount` / `duration_frames` 由运行时等级真值与 `CODE_ACTION_SLOTS`
/// 可表达部分派生、不冻结槽位真值（ADR 0004）；4 处 (code, primitive)
/// 重复按稳定序产出多条同 kind 效果，派生链语义不变。静态表按 C9
/// 先例不进 `compute_defs_hash`，登记为已知限制。
pub const SPELLAPI_PRIMITIVE_RULES: &[SpellApiPrimitiveRule] = &[
    // [取舍] `ACbf` 的 `spellDamage` 由共享 helper `breath` 展开，用既有 `Damage`(码 0) 表达魔法伤害形状，不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("ACbf"),
        action: SpellApiAction::SpellDamage,
        primitive: EffectKind::Damage,
    },
    // [取舍] `ACbf` 的 `applyBuff` 由共享 helper `breath` 展开，用既有 `BuffStat`(码 2) 表达状态增益形状，不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("ACbf"),
        action: SpellApiAction::ApplyBuff,
        primitive: EffectKind::BuffStat,
    },
    // [取舍] `ACbf` 的 `launchWave` 由共享 helper `breath` 展开，用既有 `Wave`(码 15) 表达波形扫掠形状，不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("ACbf"),
        action: SpellApiAction::LaunchWave,
        primitive: EffectKind::Wave,
    },
    // [取舍] `ACtb` 的 `spellDamage` 由对象内别名引用键 `stormBolt` 展开，用既有 `Damage`(码 0) 表达魔法伤害形状，不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("ACtb"),
        action: SpellApiAction::SpellDamage,
        primitive: EffectKind::Damage,
    },
    // [取舍] `ACtb` 的 `applyBuff` 由对象内别名引用键 `stormBolt` 展开，用既有 `BuffStat`(码 2) 表达状态增益形状，不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("ACtb"),
        action: SpellApiAction::ApplyBuff,
        primitive: EffectKind::BuffStat,
    },
    // [取舍] `ACtc` 的 `spellDamage` 由对象内别名引用键 `thunderClap` 展开，用既有 `Damage`(码 0) 表达魔法伤害形状，不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("ACtc"),
        action: SpellApiAction::SpellDamage,
        primitive: EffectKind::Damage,
    },
    // [取舍] `ACtc` 的 `applyBuff` 由对象内别名引用键 `thunderClap` 展开，用既有 `BuffStat`(码 2) 表达状态增益形状，不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("ACtc"),
        action: SpellApiAction::ApplyBuff,
        primitive: EffectKind::BuffStat,
    },
    // [取舍] `AEer` 的 `applyBuff` 用既有 `BuffStat`(码 2) 表达，数值真值运行时读取、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("AEer"),
        action: SpellApiAction::ApplyBuff,
        primitive: EffectKind::BuffStat,
    },
    // [取舍] `AEfk` 的 `spellDamage` 用既有 `Damage`(码 0) 表达魔法伤害形状，不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("AEfk"),
        action: SpellApiAction::SpellDamage,
        primitive: EffectKind::Damage,
    },
    // [取舍] `AEfn` 的 `requestSummon` 按槽位真值择 `SummonUnit`(码 17) / `Summon`(码 5)、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("AEfn"),
        action: SpellApiAction::RequestSummon,
        primitive: EffectKind::SummonUnit,
    },
    // [取舍] `burnMana` 用既有 `Damage` 表达燃烧法力，不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("AEmb"),
        action: SpellApiAction::BurnMana,
        primitive: EffectKind::Damage,
    },
    // [取舍] `AEmb` 的 `spellDamage` 用既有 `Damage`(码 0) 表达魔法伤害形状，不新增 `EffectKind` 码；同 code 同 primitive 多动作按稳定序逐条派生同 kind 效果、不改派生链。
    SpellApiPrimitiveRule {
        code: code_id("AEmb"),
        action: SpellApiAction::SpellDamage,
        primitive: EffectKind::Damage,
    },
    // [取舍] `AEmb` 的 `emitLightning` 用既有 `ChainBounce`(码 11) 表达闪电链弹射形状，不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("AEmb"),
        action: SpellApiAction::EmitLightning,
        primitive: EffectKind::ChainBounce,
    },
    // [取舍] `AEme` 的 `morphToggle` 用既有 `Transform`(码 8) 表达变身开关形状，不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("AEme"),
        action: SpellApiAction::MorphToggle,
        primitive: EffectKind::Transform,
    },
    // [取舍] `AEsf` 的 `addSpellField` 区域字段用既有 `Zone`(码 4) 表达（`WAVE_FIELDS` / `AREA_WAVE_RULES` 命中时 `Wave`(码 15)）、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("AEsf"),
        action: SpellApiAction::AddSpellField,
        primitive: EffectKind::Zone,
    },
    // [取舍] `endBuffGroup` 用既有 `RemoveBuffCategory` 表达结束一组 buff，不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("AEsf"),
        action: SpellApiAction::EndBuffGroup,
        primitive: EffectKind::RemoveBuffCategory,
    },
    // [取舍] `AEsh` 的 `spellDamage` 用既有 `Damage`(码 0) 表达魔法伤害形状，不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("AEsh"),
        action: SpellApiAction::SpellDamage,
        primitive: EffectKind::Damage,
    },
    // [取舍] `AEsh` 的 `applyBuff` 用既有 `BuffStat`(码 2) 表达，数值真值运行时读取、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("AEsh"),
        action: SpellApiAction::ApplyBuff,
        primitive: EffectKind::BuffStat,
    },
    // [取舍] `AEst` 的 `requestSummon` 由共享 helper `summonSpell` 展开，用既有 `Summon`(码 5) 表达召唤请求形状，无 `SummonUnit` 槽位真值、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("AEst"),
        action: SpellApiAction::RequestSummon,
        primitive: EffectKind::Summon,
    },
    // [取舍] `AEsv` 的 `requestSummon` 由共享 helper `summonSpell` 展开，用既有 `Summon`(码 5) 表达召唤请求形状，无 `SummonUnit` 槽位真值、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("AEsv"),
        action: SpellApiAction::RequestSummon,
        primitive: EffectKind::Summon,
    },
    // [取舍] `AEtq` 的 `addSpellField` 区域字段用既有 `Zone`(码 4) 表达（`WAVE_FIELDS` / `AREA_WAVE_RULES` 命中时 `Wave`(码 15)）、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("AEtq"),
        action: SpellApiAction::AddSpellField,
        primitive: EffectKind::Zone,
    },
    // [取舍] `endBuffGroup` 同上按 Buff 分类移除表达，不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("AEtq"),
        action: SpellApiAction::EndBuffGroup,
        primitive: EffectKind::RemoveBuffCategory,
    },
    // [取舍] `AHav` 的 `applyBuff` 用既有 `BuffStat`(码 2) 表达，数值真值运行时读取、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("AHav"),
        action: SpellApiAction::ApplyBuff,
        primitive: EffectKind::BuffStat,
    },
    // [取舍] `AHbn` 的 `applyBuff` 用既有 `BuffStat`(码 2) 表达，数值真值运行时读取、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("AHbn"),
        action: SpellApiAction::ApplyBuff,
        primitive: EffectKind::BuffStat,
    },
    // [取舍] `AHbz` 的 `addSpellField` 由共享 helper `waveField` 展开，用既有 `Wave`(码 15) 表达区域字段形状，命中 `WAVE_FIELDS`、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("AHbz"),
        action: SpellApiAction::AddSpellField,
        primitive: EffectKind::Wave,
    },
    // [取舍] `AHdr` 的 `applyBuff` 用既有 `BuffStat`(码 2) 表达，数值真值运行时读取、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("AHdr"),
        action: SpellApiAction::ApplyBuff,
        primitive: EffectKind::BuffStat,
    },
    // [取舍] `AHdr` 的 `emitLightning` 用既有 `ChainBounce`(码 11) 表达闪电链弹射形状，不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("AHdr"),
        action: SpellApiAction::EmitLightning,
        primitive: EffectKind::ChainBounce,
    },
    // [取舍] `AHds` 的 `applyBuff` 用既有 `BuffStat`(码 2) 表达，数值真值运行时读取、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("AHds"),
        action: SpellApiAction::ApplyBuff,
        primitive: EffectKind::BuffStat,
    },
    // [取舍] `AHfs` 的 `addSpellField` 区域字段用既有 `Zone`(码 4) 表达（`WAVE_FIELDS` / `AREA_WAVE_RULES` 命中时 `Wave`(码 15)）、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("AHfs"),
        action: SpellApiAction::AddSpellField,
        primitive: EffectKind::Zone,
    },
    // [取舍] `AHhb` 的 `spellDamage` 用既有 `Damage`(码 0) 表达魔法伤害形状，不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("AHhb"),
        action: SpellApiAction::SpellDamage,
        primitive: EffectKind::Damage,
    },
    // [取舍] `AHhb` 的 `spellHeal` 恒 `d(lvl,0)` 治疗槽，用既有 `Heal`(码 1) 表达、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("AHhb"),
        action: SpellApiAction::SpellHeal,
        primitive: EffectKind::Heal,
    },
    // [取舍] `AHpx` 的 `requestSummon` 由共享 helper `summonSpell` 展开，用既有 `Summon`(码 5) 表达召唤请求形状，无 `SummonUnit` 槽位真值、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("AHpx"),
        action: SpellApiAction::RequestSummon,
        primitive: EffectKind::Summon,
    },
    // [取舍] `AHre` 的 `claimCorpses` 由共享 helper `raiseCorpses` 展开，用既有 `Resurrect`(码 18) 表达尸体征用形状，不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("AHre"),
        action: SpellApiAction::ClaimCorpses,
        primitive: EffectKind::Resurrect,
    },
    // [取舍] `AHtb` 的 `spellDamage` 由对象内别名引用键 `stormBolt` 展开，用既有 `Damage`(码 0) 表达魔法伤害形状，不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("AHtb"),
        action: SpellApiAction::SpellDamage,
        primitive: EffectKind::Damage,
    },
    // [取舍] `AHtb` 的 `applyBuff` 由对象内别名引用键 `stormBolt` 展开，用既有 `BuffStat`(码 2) 表达状态增益形状，不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("AHtb"),
        action: SpellApiAction::ApplyBuff,
        primitive: EffectKind::BuffStat,
    },
    // [取舍] `AHtc` 的 `spellDamage` 由对象内别名引用键 `thunderClap` 展开，用既有 `Damage`(码 0) 表达魔法伤害形状，不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("AHtc"),
        action: SpellApiAction::SpellDamage,
        primitive: EffectKind::Damage,
    },
    // [取舍] `AHtc` 的 `applyBuff` 由对象内别名引用键 `thunderClap` 展开，用既有 `BuffStat`(码 2) 表达状态增益形状，不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("AHtc"),
        action: SpellApiAction::ApplyBuff,
        primitive: EffectKind::BuffStat,
    },
    // [取舍] `AHwe` 的 `requestSummon` 按槽位真值择 `SummonUnit`(码 17) / `Summon`(码 5)、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("AHwe"),
        action: SpellApiAction::RequestSummon,
        primitive: EffectKind::Summon,
    },
    // [取舍] `AIco` 的 `changeOwner` 用既有 `Transform`(码 8) 表达归属切换形状，不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("AIco"),
        action: SpellApiAction::ChangeOwner,
        primitive: EffectKind::Transform,
    },
    // [取舍] `AIda` 的 `spellHeal` 恒 `d(lvl,0)` 治疗槽，用既有 `Heal`(码 1) 表达、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("AIda"),
        action: SpellApiAction::SpellHeal,
        primitive: EffectKind::Heal,
    },
    // [取舍] `AIda` 的 `applyBuff` 用既有 `BuffStat`(码 2) 表达，数值真值运行时读取、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("AIda"),
        action: SpellApiAction::ApplyBuff,
        primitive: EffectKind::BuffStat,
    },
    // [取舍] `AIdc` 的 `spellDamage` 用既有 `Damage`(码 0) 表达魔法伤害形状，不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("AIdc"),
        action: SpellApiAction::SpellDamage,
        primitive: EffectKind::Damage,
    },
    // [取舍] `dispel` 直接对应既有 `Dispel` 原语，不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("AIdc"),
        action: SpellApiAction::Dispel,
        primitive: EffectKind::Dispel,
    },
    // [取舍] `AIdi` 的 `spellDamage` 用既有 `Damage`(码 0) 表达魔法伤害形状，不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("AIdi"),
        action: SpellApiAction::SpellDamage,
        primitive: EffectKind::Damage,
    },
    // [取舍] `dispel` 同上按既有 `Dispel` 表达，不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("AIdi"),
        action: SpellApiAction::Dispel,
        primitive: EffectKind::Dispel,
    },
    // [取舍] `AIfa` 的 `revealArea` 由共享 helper `flare` 展开，用既有 `Reveal`(码 16) 表达区域显影形状，不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("AIfa"),
        action: SpellApiAction::RevealArea,
        primitive: EffectKind::Reveal,
    },
    // [取舍] `AIfs` 的 `requestSummon` 由共享 helper `summonMany` 展开，用既有 `Summon`(码 5) 表达召唤请求形状，无 `SummonUnit` 槽位真值、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("AIfs"),
        action: SpellApiAction::RequestSummon,
        primitive: EffectKind::Summon,
    },
    // [取舍] `AImo` 的 `requestSummon` 由共享 helper `summonSpell` 展开，用既有 `Summon`(码 5) 表达召唤请求形状，无 `SummonUnit` 槽位真值、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("AImo"),
        action: SpellApiAction::RequestSummon,
        primitive: EffectKind::Summon,
    },
    // [取舍] `AIpm` 的 `requestSummon` 由共享 helper `summonSpell` 展开，用既有 `Summon`(码 5) 表达召唤请求形状，无 `SummonUnit` 槽位真值、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("AIpm"),
        action: SpellApiAction::RequestSummon,
        primitive: EffectKind::Summon,
    },
    // [取舍] `AIpv` 的 `applyBuff` 用既有 `BuffStat`(码 2) 表达，数值真值运行时读取、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("AIpv"),
        action: SpellApiAction::ApplyBuff,
        primitive: EffectKind::BuffStat,
    },
    // [取舍] `AIre` 的 `spellHeal` 恒 `d(lvl,0)` 治疗槽，用既有 `Heal`(码 1) 表达、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("AIre"),
        action: SpellApiAction::SpellHeal,
        primitive: EffectKind::Heal,
    },
    // [取舍] `AIrv` 的 `revealArea` 用既有 `Reveal`(码 16) 表达区域显影形状，不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("AIrv"),
        action: SpellApiAction::RevealArea,
        primitive: EffectKind::Reveal,
    },
    // [取舍] `AIsa` 的 `applyBuff` 用既有 `BuffStat`(码 2) 表达，数值真值运行时读取、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("AIsa"),
        action: SpellApiAction::ApplyBuff,
        primitive: EffectKind::BuffStat,
    },
    // [取舍] `AIsh` 的 `requestSummon` 由共享 helper `summonSpell` 展开，用既有 `Summon`(码 5) 表达召唤请求形状，无 `SummonUnit` 槽位真值、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("AIsh"),
        action: SpellApiAction::RequestSummon,
        primitive: EffectKind::Summon,
    },
    // [取舍] `AIsp` 的 `applyBuff` 用既有 `BuffStat`(码 2) 表达，数值真值运行时读取、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("AIsp"),
        action: SpellApiAction::ApplyBuff,
        primitive: EffectKind::BuffStat,
    },
    // [取舍] `AIta` 的 `revealArea` 由共享 helper `revealPlace` 展开，用既有 `Reveal`(码 16) 表达区域显影形状，不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("AIta"),
        action: SpellApiAction::RevealArea,
        primitive: EffectKind::Reveal,
    },
    // [取舍] `AItb` 的 `applyBuff` 用既有 `BuffStat`(码 2) 表达，数值真值运行时读取、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("AItb"),
        action: SpellApiAction::ApplyBuff,
        primitive: EffectKind::BuffStat,
    },
    // [取舍] `AIvi` 的 `applyBuff` 用既有 `BuffStat`(码 2) 表达，数值真值运行时读取、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("AIvi"),
        action: SpellApiAction::ApplyBuff,
        primitive: EffectKind::BuffStat,
    },
    // [取舍] `AIwb` 的 `applyBuff` 用既有 `BuffStat`(码 2) 表达，数值真值运行时读取、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("AIwb"),
        action: SpellApiAction::ApplyBuff,
        primitive: EffectKind::BuffStat,
    },
    // [取舍] `ANab` 的 `applyBuff` 用既有 `BuffStat`(码 2) 表达，数值真值运行时读取、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("ANab"),
        action: SpellApiAction::ApplyBuff,
        primitive: EffectKind::BuffStat,
    },
    // [取舍] `ANbf` 的 `spellDamage` 由共享 helper `breath` 展开，用既有 `Damage`(码 0) 表达魔法伤害形状，不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("ANbf"),
        action: SpellApiAction::SpellDamage,
        primitive: EffectKind::Damage,
    },
    // [取舍] `ANbf` 的 `applyBuff` 由共享 helper `breath` 展开，用既有 `BuffStat`(码 2) 表达状态增益形状，不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("ANbf"),
        action: SpellApiAction::ApplyBuff,
        primitive: EffectKind::BuffStat,
    },
    // [取舍] `ANbf` 的 `launchWave` 由共享 helper `breath` 展开，用既有 `Wave`(码 15) 表达波形扫掠形状，不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("ANbf"),
        action: SpellApiAction::LaunchWave,
        primitive: EffectKind::Wave,
    },
    // [取舍] `ANbr` 的 `applyBuff` 用既有 `BuffStat`(码 2) 表达，数值真值运行时读取、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("ANbr"),
        action: SpellApiAction::ApplyBuff,
        primitive: EffectKind::BuffStat,
    },
    // [取舍] `ANch` 的 `changeOwner` 用既有 `Transform`(码 8) 表达归属切换形状，不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("ANch"),
        action: SpellApiAction::ChangeOwner,
        primitive: EffectKind::Transform,
    },
    // [取舍] `ANcr` 的 `morphToggle` 用既有 `Transform`(码 8) 表达变身开关形状，不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("ANcr"),
        action: SpellApiAction::MorphToggle,
        primitive: EffectKind::Transform,
    },
    // [取舍] `ANcs` 的 `addSpellField` 区域字段用既有 `Zone`(码 4) 表达（`WAVE_FIELDS` / `AREA_WAVE_RULES` 命中时 `Wave`(码 15)）、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("ANcs"),
        action: SpellApiAction::AddSpellField,
        primitive: EffectKind::Zone,
    },
    // [取舍] `ANdc` 的 `applyBuff` 用既有 `BuffStat`(码 2) 表达，数值真值运行时读取、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("ANdc"),
        action: SpellApiAction::ApplyBuff,
        primitive: EffectKind::BuffStat,
    },
    // [取舍] `ANdh` 的 `applyBuff` 用既有 `BuffStat`(码 2) 表达，数值真值运行时读取、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("ANdh"),
        action: SpellApiAction::ApplyBuff,
        primitive: EffectKind::BuffStat,
    },
    // [取舍] `ANdo` 的 `applyBuff` 用既有 `BuffStat`(码 2) 表达，数值真值运行时读取、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("ANdo"),
        action: SpellApiAction::ApplyBuff,
        primitive: EffectKind::BuffStat,
    },
    // [取舍] `ANdp` 的 `addSpellField` 区域字段用既有 `Zone`(码 4) 表达（`WAVE_FIELDS` / `AREA_WAVE_RULES` 命中时 `Wave`(码 15)）、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("ANdp"),
        action: SpellApiAction::AddSpellField,
        primitive: EffectKind::Zone,
    },
    // [取舍] `ANef` 的 `requestSummon` 按槽位真值择 `SummonUnit`(码 17) / `Summon`(码 5)、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("ANef"),
        action: SpellApiAction::RequestSummon,
        primitive: EffectKind::Summon,
    },
    // [取舍] `ANfb` 的 `spellDamage` 用既有 `Damage`(码 0) 表达魔法伤害形状，不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("ANfb"),
        action: SpellApiAction::SpellDamage,
        primitive: EffectKind::Damage,
    },
    // [取舍] `ANfb` 的 `applyBuff` 用既有 `BuffStat`(码 2) 表达，数值真值运行时读取、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("ANfb"),
        action: SpellApiAction::ApplyBuff,
        primitive: EffectKind::BuffStat,
    },
    // [取舍] `ANfd` 的 `spellDamage` 用既有 `Damage`(码 0) 表达魔法伤害形状，不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("ANfd"),
        action: SpellApiAction::SpellDamage,
        primitive: EffectKind::Damage,
    },
    // [取舍] `ANfd` 的 `emitLightning` 用既有 `ChainBounce`(码 11) 表达闪电链弹射形状，不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("ANfd"),
        action: SpellApiAction::EmitLightning,
        primitive: EffectKind::ChainBounce,
    },
    // [取舍] `ANfl` 的 `spellDamage` 用既有 `Damage`(码 0) 表达魔法伤害形状，不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("ANfl"),
        action: SpellApiAction::SpellDamage,
        primitive: EffectKind::Damage,
    },
    // [取舍] `ANfl` 的 `emitLightning` 用既有 `ChainBounce`(码 11) 表达闪电链弹射形状，不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("ANfl"),
        action: SpellApiAction::EmitLightning,
        primitive: EffectKind::ChainBounce,
    },
    // [取舍] `ANhs` 的 `addSpellField` 区域字段用既有 `Zone`(码 4) 表达（`WAVE_FIELDS` / `AREA_WAVE_RULES` 命中时 `Wave`(码 15)）、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("ANhs"),
        action: SpellApiAction::AddSpellField,
        primitive: EffectKind::Zone,
    },
    // [取舍] `ANht` 的 `applyBuff` 用既有 `BuffStat`(码 2) 表达，数值真值运行时读取、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("ANht"),
        action: SpellApiAction::ApplyBuff,
        primitive: EffectKind::BuffStat,
    },
    // [取舍] `ANlm` 的 `requestSummon` 由共享 helper `summonSpell` 展开，用既有 `Summon`(码 5) 表达召唤请求形状，无 `SummonUnit` 槽位真值、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("ANlm"),
        action: SpellApiAction::RequestSummon,
        primitive: EffectKind::Summon,
    },
    // [取舍] `ANmo` 的 `addSpellField` 区域字段用既有 `Zone`(码 4) 表达（`WAVE_FIELDS` / `AREA_WAVE_RULES` 命中时 `Wave`(码 15)）、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("ANmo"),
        action: SpellApiAction::AddSpellField,
        primitive: EffectKind::Zone,
    },
    // [取舍] `ANmr` 的 `applyBuff` 用既有 `BuffStat`(码 2) 表达，数值真值运行时读取、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("ANmr"),
        action: SpellApiAction::ApplyBuff,
        primitive: EffectKind::BuffStat,
    },
    // [取舍] `ANms` 的 `applyBuff` 用既有 `BuffStat`(码 2) 表达，数值真值运行时读取、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("ANms"),
        action: SpellApiAction::ApplyBuff,
        primitive: EffectKind::BuffStat,
    },
    // [取舍] `ANpa` 的 `applyBuff` 用既有 `BuffStat`(码 2) 表达，数值真值运行时读取、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("ANpa"),
        action: SpellApiAction::ApplyBuff,
        primitive: EffectKind::BuffStat,
    },
    // [取舍] `ANrc` 的 `addSpellField` 区域字段用既有 `Zone`(码 4) 表达（`WAVE_FIELDS` / `AREA_WAVE_RULES` 命中时 `Wave`(码 15)）、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("ANrc"),
        action: SpellApiAction::AddSpellField,
        primitive: EffectKind::Zone,
    },
    // [取舍] `ANrf` 的 `addSpellField` 由共享 helper `waveField` 展开，用既有 `Wave`(码 15) 表达区域字段形状，命中 `WAVE_FIELDS`、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("ANrf"),
        action: SpellApiAction::AddSpellField,
        primitive: EffectKind::Wave,
    },
    // [取舍] `ANrg` 的 `morphToggle` 用既有 `Transform`(码 8) 表达变身开关形状，不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("ANrg"),
        action: SpellApiAction::MorphToggle,
        primitive: EffectKind::Transform,
    },
    // [取舍] `ANse` 的 `applyBuff` 用既有 `BuffStat`(码 2) 表达，数值真值运行时读取、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("ANse"),
        action: SpellApiAction::ApplyBuff,
        primitive: EffectKind::BuffStat,
    },
    // [取舍] `ANsg` 的 `requestSummon` 由共享 helper `summonSpell` 展开，用既有 `Summon`(码 5) 表达召唤请求形状，无 `SummonUnit` 槽位真值、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("ANsg"),
        action: SpellApiAction::RequestSummon,
        primitive: EffectKind::Summon,
    },
    // [取舍] `ANsi` 的 `applyBuff` 用既有 `BuffStat`(码 2) 表达，数值真值运行时读取、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("ANsi"),
        action: SpellApiAction::ApplyBuff,
        primitive: EffectKind::BuffStat,
    },
    // [取舍] `ANso` 的 `applyBuff` 用既有 `BuffStat`(码 2) 表达，数值真值运行时读取、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("ANso"),
        action: SpellApiAction::ApplyBuff,
        primitive: EffectKind::BuffStat,
    },
    // [取舍] `ANsq` 的 `requestSummon` 由共享 helper `summonSpell` 展开，用既有 `Summon`(码 5) 表达召唤请求形状，无 `SummonUnit` 槽位真值、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("ANsq"),
        action: SpellApiAction::RequestSummon,
        primitive: EffectKind::Summon,
    },
    // [取舍] `ANst` 的 `addSpellField` 区域字段用既有 `Zone`(码 4) 表达（`WAVE_FIELDS` / `AREA_WAVE_RULES` 命中时 `Wave`(码 15)）、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("ANst"),
        action: SpellApiAction::AddSpellField,
        primitive: EffectKind::Zone,
    },
    // [取舍] `ANsu` 的 `morphToggle` 用既有 `Transform`(码 8) 表达变身开关形状，不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("ANsu"),
        action: SpellApiAction::MorphToggle,
        primitive: EffectKind::Transform,
    },
    // [取舍] `ANsw` 的 `requestSummon` 由共享 helper `summonSpell` 展开，用既有 `Summon`(码 5) 表达召唤请求形状，无 `SummonUnit` 槽位真值、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("ANsw"),
        action: SpellApiAction::RequestSummon,
        primitive: EffectKind::Summon,
    },
    // [取舍] `ANto` 的 `requestSummon` 由共享 helper `summonSpell` 展开，用既有 `Summon`(码 5) 表达召唤请求形状，无 `SummonUnit` 槽位真值、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("ANto"),
        action: SpellApiAction::RequestSummon,
        primitive: EffectKind::Summon,
    },
    // [取舍] `ANvc` 的 `addSpellField` 区域字段用既有 `Zone`(码 4) 表达（`WAVE_FIELDS` / `AREA_WAVE_RULES` 命中时 `Wave`(码 15)）、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("ANvc"),
        action: SpellApiAction::AddSpellField,
        primitive: EffectKind::Zone,
    },
    // [取舍] `ANwm` 的 `requestSummon` 由共享 helper `summonSpell` 展开，用既有 `Summon`(码 5) 表达召唤请求形状，无 `SummonUnit` 槽位真值、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("ANwm"),
        action: SpellApiAction::RequestSummon,
        primitive: EffectKind::Summon,
    },
    // [取舍] `AOcl` 的 `spellDamage` 用既有 `Damage`(码 0) 表达魔法伤害形状，不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("AOcl"),
        action: SpellApiAction::SpellDamage,
        primitive: EffectKind::Damage,
    },
    // [取舍] `AOeq` 的 `applyBuff` 用既有 `BuffStat`(码 2) 表达，数值真值运行时读取、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("AOeq"),
        action: SpellApiAction::ApplyBuff,
        primitive: EffectKind::BuffStat,
    },
    // [取舍] `AOeq` 的 `addSpellField` 区域字段用既有 `Zone`(码 4) 表达（`WAVE_FIELDS` / `AREA_WAVE_RULES` 命中时 `Wave`(码 15)）、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("AOeq"),
        action: SpellApiAction::AddSpellField,
        primitive: EffectKind::Zone,
    },
    // [取舍] `AOfs` 的 `revealArea` 由共享 helper `revealPlace` 展开，用既有 `Reveal`(码 16) 表达区域显影形状，不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("AOfs"),
        action: SpellApiAction::RevealArea,
        primitive: EffectKind::Reveal,
    },
    // [取舍] `AOhw` 的 `spellHeal` 恒 `d(lvl,0)` 治疗槽，用既有 `Heal`(码 1) 表达、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("AOhw"),
        action: SpellApiAction::SpellHeal,
        primitive: EffectKind::Heal,
    },
    // [取舍] `AOhx` 的 `hexUnit` 用既有 `Transform`(码 8) 表达变形术形状，不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("AOhx"),
        action: SpellApiAction::HexUnit,
        primitive: EffectKind::Transform,
    },
    // [取舍] `dismissSummons` 用既有 `RemoveBuffCategory` 表达移除召唤分类，不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("AOsf"),
        action: SpellApiAction::DismissSummons,
        primitive: EffectKind::RemoveBuffCategory,
    },
    // [取舍] `AOsh` 的 `spellDamage` 用既有 `Damage`(码 0) 表达魔法伤害形状，不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("AOsh"),
        action: SpellApiAction::SpellDamage,
        primitive: EffectKind::Damage,
    },
    // [取舍] `AOsh` 的 `launchWave` 直接对应既有 `Wave`(码 15)、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("AOsh"),
        action: SpellApiAction::LaunchWave,
        primitive: EffectKind::Wave,
    },
    // [取舍] `AOwd` 的 `requestSummon` 由共享 helper `summonSpell` 展开，用既有 `Summon`(码 5) 表达召唤请求形状，无 `SummonUnit` 槽位真值、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("AOwd"),
        action: SpellApiAction::RequestSummon,
        primitive: EffectKind::Summon,
    },
    // [取舍] `AOwk` 的 `applyBuff` 用既有 `BuffStat`(码 2) 表达，数值真值运行时读取、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("AOwk"),
        action: SpellApiAction::ApplyBuff,
        primitive: EffectKind::BuffStat,
    },
    // [取舍] `AOws` 的 `spellDamage` 用既有 `Damage`(码 0) 表达魔法伤害形状，不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("AOws"),
        action: SpellApiAction::SpellDamage,
        primitive: EffectKind::Damage,
    },
    // [取舍] `AOws` 的 `applyBuff` 用既有 `BuffStat`(码 2) 表达，数值真值运行时读取、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("AOws"),
        action: SpellApiAction::ApplyBuff,
        primitive: EffectKind::BuffStat,
    },
    // [取舍] `AOww` 的 `applyBuff` 用既有 `BuffStat`(码 2) 表达，数值真值运行时读取、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("AOww"),
        action: SpellApiAction::ApplyBuff,
        primitive: EffectKind::BuffStat,
    },
    // [取舍] `AOww` 的 `addSpellField` 区域字段用既有 `Zone`(码 4) 表达（`WAVE_FIELDS` / `AREA_WAVE_RULES` 命中时 `Wave`(码 15)）、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("AOww"),
        action: SpellApiAction::AddSpellField,
        primitive: EffectKind::Zone,
    },
    // [取舍] `AUan` 的 `claimCorpses` 由共享 helper `raiseCorpses` 展开，用既有 `Resurrect`(码 18) 表达尸体征用形状，不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("AUan"),
        action: SpellApiAction::ClaimCorpses,
        primitive: EffectKind::Resurrect,
    },
    // [取舍] `AUcb` 的 `requestSummon` 由共享 helper `summonFromCorpse` 展开，用既有 `Summon`(码 5) 表达召唤请求形状，无 `SummonUnit` 槽位真值、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("AUcb"),
        action: SpellApiAction::RequestSummon,
        primitive: EffectKind::Summon,
    },
    // [取舍] `AUcb` 的 `claimCorpses` 由共享 helper `summonFromCorpse` 展开，用既有 `Resurrect`(码 18) 表达尸体征用形状，不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("AUcb"),
        action: SpellApiAction::ClaimCorpses,
        primitive: EffectKind::Resurrect,
    },
    // [取舍] `AUcs` 的 `spellDamage` 用既有 `Damage`(码 0) 表达魔法伤害形状，不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("AUcs"),
        action: SpellApiAction::SpellDamage,
        primitive: EffectKind::Damage,
    },
    // [取舍] `AUcs` 的 `launchWave` 直接对应既有 `Wave`(码 15)、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("AUcs"),
        action: SpellApiAction::LaunchWave,
        primitive: EffectKind::Wave,
    },
    // [取舍] `AUdc` 的 `spellDamage` 用既有 `Damage`(码 0) 表达魔法伤害形状，不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("AUdc"),
        action: SpellApiAction::SpellDamage,
        primitive: EffectKind::Damage,
    },
    // [取舍] `AUdc` 的 `spellHeal` 恒 `d(lvl,0)` 治疗槽，用既有 `Heal`(码 1) 表达、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("AUdc"),
        action: SpellApiAction::SpellHeal,
        primitive: EffectKind::Heal,
    },
    // [取舍] `AUdd` 的 `addSpellField` 区域字段用既有 `Zone`(码 4) 表达（`WAVE_FIELDS` / `AREA_WAVE_RULES` 命中时 `Wave`(码 15)）、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("AUdd"),
        action: SpellApiAction::AddSpellField,
        primitive: EffectKind::Zone,
    },
    // [取舍] `AUdp` 的 `killUnit` 用既有 `Damage`(码 0) 表达直接击杀形状，不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("AUdp"),
        action: SpellApiAction::KillUnit,
        primitive: EffectKind::Damage,
    },
    // [取舍] `AUdp` 的 `spellHeal` 恒 `d(lvl,0)` 治疗槽，用既有 `Heal`(码 1) 表达、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("AUdp"),
        action: SpellApiAction::SpellHeal,
        primitive: EffectKind::Heal,
    },
    // [取舍] `AUdr` 的 `killUnit` 用既有 `Damage`(码 0) 表达直接击杀形状，不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("AUdr"),
        action: SpellApiAction::KillUnit,
        primitive: EffectKind::Damage,
    },
    // [取舍] `AUfa` 的 `applyBuff` 由对象内别名引用键 `frostArmor` 展开，用既有 `BuffStat`(码 2) 表达状态增益形状，不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("AUfa"),
        action: SpellApiAction::ApplyBuff,
        primitive: EffectKind::BuffStat,
    },
    // [取舍] `AUfn` 的 `spellDamage` 用既有 `Damage`(码 0) 表达魔法伤害形状，不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("AUfn"),
        action: SpellApiAction::SpellDamage,
        primitive: EffectKind::Damage,
    },
    // [取舍] `AUfn` 的 `applyBuff` 用既有 `BuffStat`(码 2) 表达，数值真值运行时读取、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("AUfn"),
        action: SpellApiAction::ApplyBuff,
        primitive: EffectKind::BuffStat,
    },
    // [取舍] `AUfu` 的 `applyBuff` 由对象内别名引用键 `frostArmor` 展开，用既有 `BuffStat`(码 2) 表达状态增益形状，不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("AUfu"),
        action: SpellApiAction::ApplyBuff,
        primitive: EffectKind::BuffStat,
    },
    // [取舍] `AUim` 的 `spellDamage` 用既有 `Damage`(码 0) 表达魔法伤害形状，不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("AUim"),
        action: SpellApiAction::SpellDamage,
        primitive: EffectKind::Damage,
    },
    // [取舍] `AUim` 的 `applyBuff` 用既有 `BuffStat`(码 2) 表达，数值真值运行时读取、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("AUim"),
        action: SpellApiAction::ApplyBuff,
        primitive: EffectKind::BuffStat,
    },
    // [取舍] `AUim` 的 `launchWave` 直接对应既有 `Wave`(码 15)、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("AUim"),
        action: SpellApiAction::LaunchWave,
        primitive: EffectKind::Wave,
    },
    // [取舍] `AUls` 的 `addSpellField` 区域字段用既有 `Zone`(码 4) 表达（`WAVE_FIELDS` / `AREA_WAVE_RULES` 命中时 `Wave`(码 15)）、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("AUls"),
        action: SpellApiAction::AddSpellField,
        primitive: EffectKind::Zone,
    },
    // [取舍] `AUsl` 的 `applyBuff` 用既有 `BuffStat`(码 2) 表达，数值真值运行时读取、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("AUsl"),
        action: SpellApiAction::ApplyBuff,
        primitive: EffectKind::BuffStat,
    },
    // [取舍] `burnMana` 用既有 `Damage` 表达，不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("Aabs"),
        action: SpellApiAction::BurnMana,
        primitive: EffectKind::Damage,
    },
    // [取舍] `Aabs` 的 `spellHeal` 恒 `d(lvl,0)` 治疗槽，用既有 `Heal`(码 1) 表达、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("Aabs"),
        action: SpellApiAction::SpellHeal,
        primitive: EffectKind::Heal,
    },
    // [取舍] `Aadm` 的 `spellDamage` 用既有 `Damage`(码 0) 表达魔法伤害形状，不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("Aadm"),
        action: SpellApiAction::SpellDamage,
        primitive: EffectKind::Damage,
    },
    // [取舍] `dispel` 用既有 `Dispel` 表达，不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("Aadm"),
        action: SpellApiAction::Dispel,
        primitive: EffectKind::Dispel,
    },
    // [取舍] `Aami` 的 `applyBuff` 用既有 `BuffStat`(码 2) 表达，数值真值运行时读取、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("Aami"),
        action: SpellApiAction::ApplyBuff,
        primitive: EffectKind::BuffStat,
    },
    // [取舍] `Aams` 的 `applyBuff` 用既有 `BuffStat`(码 2) 表达，数值真值运行时读取、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("Aams"),
        action: SpellApiAction::ApplyBuff,
        primitive: EffectKind::BuffStat,
    },
    // [取舍] `Aast` 的 `claimCorpses` 用既有 `Resurrect`(码 18) 表达尸体征用形状，不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("Aast"),
        action: SpellApiAction::ClaimCorpses,
        primitive: EffectKind::Resurrect,
    },
    // [取舍] `Aave` 的 `morphToggle` 用既有 `Transform`(码 8) 表达变身开关形状，不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("Aave"),
        action: SpellApiAction::MorphToggle,
        primitive: EffectKind::Transform,
    },
    // [取舍] `Ablo` 的 `applyBuff` 用既有 `BuffStat`(码 2) 表达，数值真值运行时读取、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("Ablo"),
        action: SpellApiAction::ApplyBuff,
        primitive: EffectKind::BuffStat,
    },
    // [取舍] `Abrf` 的 `morphToggle` 用既有 `Transform`(码 8) 表达变身开关形状，不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("Abrf"),
        action: SpellApiAction::MorphToggle,
        primitive: EffectKind::Transform,
    },
    // [取舍] `Absk` 的 `applyBuff` 用既有 `BuffStat`(码 2) 表达，数值真值运行时读取、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("Absk"),
        action: SpellApiAction::ApplyBuff,
        primitive: EffectKind::BuffStat,
    },
    // [取舍] `Abur` 的 `morphToggle` 用既有 `Transform`(码 8) 表达变身开关形状，不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("Abur"),
        action: SpellApiAction::MorphToggle,
        primitive: EffectKind::Transform,
    },
    // [取舍] `Acan` 的 `applyBuff` 用既有 `BuffStat`(码 2) 表达，数值真值运行时读取、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("Acan"),
        action: SpellApiAction::ApplyBuff,
        primitive: EffectKind::BuffStat,
    },
    // [取舍] `Acan` 的 `claimCorpses` 用既有 `Resurrect`(码 18) 表达尸体征用形状，不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("Acan"),
        action: SpellApiAction::ClaimCorpses,
        primitive: EffectKind::Resurrect,
    },
    // [取舍] `Aclf` 的 `addSpellField` 区域字段用既有 `Zone`(码 4) 表达（`WAVE_FIELDS` / `AREA_WAVE_RULES` 命中时 `Wave`(码 15)）、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("Aclf"),
        action: SpellApiAction::AddSpellField,
        primitive: EffectKind::Zone,
    },
    // [取舍] `Acmg` 的 `changeOwner` 用既有 `Transform`(码 8) 表达归属切换形状，不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("Acmg"),
        action: SpellApiAction::ChangeOwner,
        primitive: EffectKind::Transform,
    },
    // [取舍] `Acri` 的 `applyBuff` 用既有 `BuffStat`(码 2) 表达，数值真值运行时读取、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("Acri"),
        action: SpellApiAction::ApplyBuff,
        primitive: EffectKind::BuffStat,
    },
    // [取舍] `Acrs` 的 `applyBuff` 用既有 `BuffStat`(码 2) 表达，数值真值运行时读取、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("Acrs"),
        action: SpellApiAction::ApplyBuff,
        primitive: EffectKind::BuffStat,
    },
    // [取舍] `Acyc` 的 `applyBuff` 用既有 `BuffStat`(码 2) 表达，数值真值运行时读取、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("Acyc"),
        action: SpellApiAction::ApplyBuff,
        primitive: EffectKind::BuffStat,
    },
    // [取舍] `Adch` 的 `spellDamage` 用既有 `Damage`(码 0) 表达魔法伤害形状，不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("Adch"),
        action: SpellApiAction::SpellDamage,
        primitive: EffectKind::Damage,
    },
    // [取舍] `dispel` 用既有 `Dispel` 表达，不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("Adch"),
        action: SpellApiAction::Dispel,
        primitive: EffectKind::Dispel,
    },
    // [取舍] `Adis` 的 `spellDamage` 用既有 `Damage`(码 0) 表达魔法伤害形状，不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("Adis"),
        action: SpellApiAction::SpellDamage,
        primitive: EffectKind::Damage,
    },
    // [取舍] `dispel` 用既有 `Dispel` 表达，不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("Adis"),
        action: SpellApiAction::Dispel,
        primitive: EffectKind::Dispel,
    },
    // [取舍] `Adtn` 的 `burnMana` 用既有 `Damage` 表达（码 0 先于码 13），不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("Adtn"),
        action: SpellApiAction::BurnMana,
        primitive: EffectKind::Damage,
    },
    // [取舍] `Adtn` 的 `killUnit` 用既有 `Damage`(码 0) 表达直接击杀形状，不新增 `EffectKind` 码；同 code 同 primitive 多动作按稳定序逐条派生同 kind 效果、不改派生链。
    SpellApiPrimitiveRule {
        code: code_id("Adtn"),
        action: SpellApiAction::KillUnit,
        primitive: EffectKind::Damage,
    },
    // [取舍] `Adtn` 的 `spellDamage` 用既有 `Damage`(码 0) 表达魔法伤害形状，不新增 `EffectKind` 码；同 code 同 primitive 多动作按稳定序逐条派生同 kind 效果、不改派生链。
    SpellApiPrimitiveRule {
        code: code_id("Adtn"),
        action: SpellApiAction::SpellDamage,
        primitive: EffectKind::Damage,
    },
    // [取舍] `Adtn` 的 `dispel` 用既有 `Dispel` 表达、不新增 `EffectKind` 码；C20 后同 code 四类动作按 4 条登记。
    SpellApiPrimitiveRule {
        code: code_id("Adtn"),
        action: SpellApiAction::Dispel,
        primitive: EffectKind::Dispel,
    },
    // [取舍] `Advm` 的 `spellDamage` 用既有 `Damage`(码 0) 表达魔法伤害形状，不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("Advm"),
        action: SpellApiAction::SpellDamage,
        primitive: EffectKind::Damage,
    },
    // [取舍] `Advm` 的 `spellHeal` 恒 `d(lvl,0)` 治疗槽，用既有 `Heal`(码 1) 表达、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("Advm"),
        action: SpellApiAction::SpellHeal,
        primitive: EffectKind::Heal,
    },
    // [取舍] `dispel` 用既有 `Dispel` 表达，不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("Advm"),
        action: SpellApiAction::Dispel,
        primitive: EffectKind::Dispel,
    },
    // [取舍] `Aeat` 的 `applyBuff` 用既有 `BuffStat`(码 2) 表达，数值真值运行时读取、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("Aeat"),
        action: SpellApiAction::ApplyBuff,
        primitive: EffectKind::BuffStat,
    },
    // [取舍] `Aens` 的 `applyBuff` 用既有 `BuffStat`(码 2) 表达，数值真值运行时读取、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("Aens"),
        action: SpellApiAction::ApplyBuff,
        primitive: EffectKind::BuffStat,
    },
    // [取舍] `Aesn` 的 `revealArea` 用既有 `Reveal`(码 16) 表达区域显影形状，不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("Aesn"),
        action: SpellApiAction::RevealArea,
        primitive: EffectKind::Reveal,
    },
    // [取舍] `Aeye` 的 `requestSummon` 由共享 helper `summonSpell` 展开，用既有 `Summon`(码 5) 表达召唤请求形状，无 `SummonUnit` 槽位真值、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("Aeye"),
        action: SpellApiAction::RequestSummon,
        primitive: EffectKind::Summon,
    },
    // [取舍] `Afae` 的 `applyBuff` 用既有 `BuffStat`(码 2) 表达，数值真值运行时读取、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("Afae"),
        action: SpellApiAction::ApplyBuff,
        primitive: EffectKind::BuffStat,
    },
    // [取舍] `Afla` 的 `revealArea` 由共享 helper `flare` 展开，用既有 `Reveal`(码 16) 表达区域显影形状，不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("Afla"),
        action: SpellApiAction::RevealArea,
        primitive: EffectKind::Reveal,
    },
    // [取舍] `Afzy` 的 `applyBuff` 用既有 `BuffStat`(码 2) 表达，数值真值运行时读取、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("Afzy"),
        action: SpellApiAction::ApplyBuff,
        primitive: EffectKind::BuffStat,
    },
    // [取舍] `Ahea` 的 `spellHeal` 恒 `d(lvl,0)` 治疗槽，用既有 `Heal`(码 1) 表达、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("Ahea"),
        action: SpellApiAction::SpellHeal,
        primitive: EffectKind::Heal,
    },
    // [取舍] `Ahwd` 的 `requestSummon` 由共享 helper `summonSpell` 展开，用既有 `Summon`(码 5) 表达召唤请求形状，无 `SummonUnit` 槽位真值、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("Ahwd"),
        action: SpellApiAction::RequestSummon,
        primitive: EffectKind::Summon,
    },
    // [取舍] `Ainf` 的 `applyBuff` 用既有 `BuffStat`(码 2) 表达，数值真值运行时读取、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("Ainf"),
        action: SpellApiAction::ApplyBuff,
        primitive: EffectKind::BuffStat,
    },
    // [取舍] `Aivs` 的 `applyBuff` 用既有 `BuffStat`(码 2) 表达，数值真值运行时读取、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("Aivs"),
        action: SpellApiAction::ApplyBuff,
        primitive: EffectKind::BuffStat,
    },
    // [取舍] `Alsh` 的 `applyBuff` 用既有 `BuffStat`(码 2) 表达，数值真值运行时读取、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("Alsh"),
        action: SpellApiAction::ApplyBuff,
        primitive: EffectKind::BuffStat,
    },
    // [取舍] `Amel` 的 `claimCorpses` 用既有 `Resurrect`(码 18) 表达尸体征用形状，不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("Amel"),
        action: SpellApiAction::ClaimCorpses,
        primitive: EffectKind::Resurrect,
    },
    // [取舍] `Amls` 的 `applyBuff` 用既有 `BuffStat`(码 2) 表达，数值真值运行时读取、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("Amls"),
        action: SpellApiAction::ApplyBuff,
        primitive: EffectKind::BuffStat,
    },
    // [取舍] `Amls` 的 `emitLightning` 用既有 `ChainBounce`(码 11) 表达闪电链弹射形状，不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("Amls"),
        action: SpellApiAction::EmitLightning,
        primitive: EffectKind::ChainBounce,
    },
    // [取舍] `Andt` 的 `revealArea` 由共享 helper `revealPlace` 展开，用既有 `Reveal`(码 16) 表达区域显影形状，不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("Andt"),
        action: SpellApiAction::RevealArea,
        primitive: EffectKind::Reveal,
    },
    // [取舍] `Anhe` 的 `spellHeal` 恒 `d(lvl,0)` 治疗槽，用既有 `Heal`(码 1) 表达、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("Anhe"),
        action: SpellApiAction::SpellHeal,
        primitive: EffectKind::Heal,
    },
    // [取舍] `Aosl` 的 `applyBuff` 由对象内别名引用键 `slow` 展开，用既有 `BuffStat`(码 2) 表达状态增益形状，不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("Aosl"),
        action: SpellApiAction::ApplyBuff,
        primitive: EffectKind::BuffStat,
    },
    // [取舍] `Aply` 的 `hexUnit` 用既有 `Transform`(码 8) 表达变形术形状，不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("Aply"),
        action: SpellApiAction::HexUnit,
        primitive: EffectKind::Transform,
    },
    // [取舍] `Apos` 的 `applyBuff` 用既有 `BuffStat`(码 2) 表达，数值真值运行时读取、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("Apos"),
        action: SpellApiAction::ApplyBuff,
        primitive: EffectKind::BuffStat,
    },
    // [取舍] `Aprg` 的 `spellDamage` 用既有 `Damage`(码 0) 表达魔法伤害形状，不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("Aprg"),
        action: SpellApiAction::SpellDamage,
        primitive: EffectKind::Damage,
    },
    // [取舍] `Aprg` 的 `applyBuff` 用既有 `BuffStat`(码 2) 表达，数值真值运行时读取、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("Aprg"),
        action: SpellApiAction::ApplyBuff,
        primitive: EffectKind::BuffStat,
    },
    // [取舍] `dispel` 用既有 `Dispel` 表达，不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("Aprg"),
        action: SpellApiAction::Dispel,
        primitive: EffectKind::Dispel,
    },
    // [取舍] `Aps2` 的 `applyBuff` 用既有 `BuffStat`(码 2) 表达，数值真值运行时读取、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("Aps2"),
        action: SpellApiAction::ApplyBuff,
        primitive: EffectKind::BuffStat,
    },
    // [取舍] `Apsh` 的 `applyBuff` 用既有 `BuffStat`(码 2) 表达，数值真值运行时读取、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("Apsh"),
        action: SpellApiAction::ApplyBuff,
        primitive: EffectKind::BuffStat,
    },
    // [取舍] `Apxf` 的 `spellDamage` 用既有 `Damage`(码 0) 表达魔法伤害形状，不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("Apxf"),
        action: SpellApiAction::SpellDamage,
        primitive: EffectKind::Damage,
    },
    // [取舍] `Apxf` 的 `applyBuff` 用既有 `BuffStat`(码 2) 表达，数值真值运行时读取、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("Apxf"),
        action: SpellApiAction::ApplyBuff,
        primitive: EffectKind::BuffStat,
    },
    // [取舍] `Apxf` 的 `requestSummon` 按槽位真值择 `SummonUnit`(码 17) / `Summon`(码 5)、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("Apxf"),
        action: SpellApiAction::RequestSummon,
        primitive: EffectKind::Summon,
    },
    // [取舍] `Arai` 的 `requestSummon` 由共享 helper `summonFromCorpse` 展开，用既有 `Summon`(码 5) 表达召唤请求形状，无 `SummonUnit` 槽位真值、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("Arai"),
        action: SpellApiAction::RequestSummon,
        primitive: EffectKind::Summon,
    },
    // [取舍] `Arai` 的 `claimCorpses` 由共享 helper `summonFromCorpse` 展开，用既有 `Resurrect`(码 18) 表达尸体征用形状，不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("Arai"),
        action: SpellApiAction::ClaimCorpses,
        primitive: EffectKind::Resurrect,
    },
    // [取舍] `Arav` 的 `morphToggle` 用既有 `Transform`(码 8) 表达变身开关形状，不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("Arav"),
        action: SpellApiAction::MorphToggle,
        primitive: EffectKind::Transform,
    },
    // [取舍] `Arej` 的 `applyBuff` 用既有 `BuffStat`(码 2) 表达，数值真值运行时读取、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("Arej"),
        action: SpellApiAction::ApplyBuff,
        primitive: EffectKind::BuffStat,
    },
    // [取舍] `Aroa` 的 `applyBuff` 用既有 `BuffStat`(码 2) 表达，数值真值运行时读取、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("Aroa"),
        action: SpellApiAction::ApplyBuff,
        primitive: EffectKind::BuffStat,
    },
    // [取舍] `Arpb` 的 `spellHeal` 恒 `d(lvl,0)` 治疗槽，用既有 `Heal`(码 1) 表达、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("Arpb"),
        action: SpellApiAction::SpellHeal,
        primitive: EffectKind::Heal,
    },
    // [取舍] `Arpl` 的 `spellHeal` 由共享 helper `replenishPulse` 展开，用既有 `Heal`(码 1) 表达治疗形状，定义体截到下一顶层定义、不混入后随常量动作、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("Arpl"),
        action: SpellApiAction::SpellHeal,
        primitive: EffectKind::Heal,
    },
    // [取舍] `Arpm` 的 `spellHeal` 由共享 helper `replenishPulse` 展开，用既有 `Heal`(码 1) 表达治疗形状，定义体截到下一顶层定义、不混入后随常量动作、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("Arpm"),
        action: SpellApiAction::SpellHeal,
        primitive: EffectKind::Heal,
    },
    // [取舍] `Asds` 的 `killUnit` 用既有 `Damage`(码 0) 表达直接击杀形状，不新增 `EffectKind` 码；同 code 同 primitive 多动作按稳定序逐条派生同 kind 效果、不改派生链。
    SpellApiPrimitiveRule {
        code: code_id("Asds"),
        action: SpellApiAction::KillUnit,
        primitive: EffectKind::Damage,
    },
    // [取舍] `Asds` 的 `spellDamage` 用既有 `Damage`(码 0) 表达魔法伤害形状，不新增 `EffectKind` 码；同 code 同 primitive 多动作按稳定序逐条派生同 kind 效果、不改派生链。
    SpellApiPrimitiveRule {
        code: code_id("Asds"),
        action: SpellApiAction::SpellDamage,
        primitive: EffectKind::Damage,
    },
    // [取舍] `Ashm` 的 `applyBuff` 用既有 `BuffStat`(码 2) 表达，数值真值运行时读取、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("Ashm"),
        action: SpellApiAction::ApplyBuff,
        primitive: EffectKind::BuffStat,
    },
    // [取舍] `holdPosition` 用既有 `Transform` 表达定身状态切换，不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("Ashm"),
        action: SpellApiAction::HoldPosition,
        primitive: EffectKind::Transform,
    },
    // [取舍] `Ashs` 的 `applyBuff` 用既有 `BuffStat`(码 2) 表达，数值真值运行时读取、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("Ashs"),
        action: SpellApiAction::ApplyBuff,
        primitive: EffectKind::BuffStat,
    },
    // [取舍] `Ashs` 的 `revealArea` 用既有 `Reveal`(码 16) 表达区域显影形状，不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("Ashs"),
        action: SpellApiAction::RevealArea,
        primitive: EffectKind::Reveal,
    },
    // [取舍] `Aslo` 的 `applyBuff` 由对象内别名引用键 `slow` 展开，用既有 `BuffStat`(码 2) 表达状态增益形状，不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("Aslo"),
        action: SpellApiAction::ApplyBuff,
        primitive: EffectKind::BuffStat,
    },
    // [取舍] `Aspl` 的 `applyBuff` 用既有 `BuffStat`(码 2) 表达，数值真值运行时读取、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("Aspl"),
        action: SpellApiAction::ApplyBuff,
        primitive: EffectKind::BuffStat,
    },
    // [取舍] `Aspl` 的 `emitLightning` 用既有 `ChainBounce`(码 11) 表达闪电链弹射形状，不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("Aspl"),
        action: SpellApiAction::EmitLightning,
        primitive: EffectKind::ChainBounce,
    },
    // [取舍] `Asps` 的 `applyBuff` 用既有 `BuffStat`(码 2) 表达，数值真值运行时读取、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("Asps"),
        action: SpellApiAction::ApplyBuff,
        primitive: EffectKind::BuffStat,
    },
    // [取舍] `Asps` 的 `hexUnit` 用既有 `Transform`(码 8) 表达变形术形状，不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("Asps"),
        action: SpellApiAction::HexUnit,
        primitive: EffectKind::Transform,
    },
    // [取舍] `Asta` 的 `requestSummon` 由共享 helper `summonSpell` 展开，用既有 `Summon`(码 5) 表达召唤请求形状，无 `SummonUnit` 槽位真值、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("Asta"),
        action: SpellApiAction::RequestSummon,
        primitive: EffectKind::Summon,
    },
    // [取舍] `burnMana` 用既有 `Damage` 表达，不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("Aste"),
        action: SpellApiAction::BurnMana,
        primitive: EffectKind::Damage,
    },
    // [取舍] `Aste` 的 `emitLightning` 用既有 `ChainBounce`(码 11) 表达闪电链弹射形状，不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("Aste"),
        action: SpellApiAction::EmitLightning,
        primitive: EffectKind::ChainBounce,
    },
    // [取舍] `Astn` 的 `morphToggle` 用既有 `Transform`(码 8) 表达变身开关形状，不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("Astn"),
        action: SpellApiAction::MorphToggle,
        primitive: EffectKind::Transform,
    },
    // [取舍] `Auco` 的 `killUnit` 用既有 `Damage`(码 0) 表达直接击杀形状，不新增 `EffectKind` 码；同 code 同 primitive 多动作按稳定序逐条派生同 kind 效果、不改派生链。
    SpellApiPrimitiveRule {
        code: code_id("Auco"),
        action: SpellApiAction::KillUnit,
        primitive: EffectKind::Damage,
    },
    // [取舍] `Auco` 的 `spellDamage` 用既有 `Damage`(码 0) 表达魔法伤害形状，不新增 `EffectKind` 码；同 code 同 primitive 多动作按稳定序逐条派生同 kind 效果、不改派生链。
    SpellApiPrimitiveRule {
        code: code_id("Auco"),
        action: SpellApiAction::SpellDamage,
        primitive: EffectKind::Damage,
    },
    // [取舍] `Auhf` 的 `applyBuff` 用既有 `BuffStat`(码 2) 表达，数值真值运行时读取、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("Auhf"),
        action: SpellApiAction::ApplyBuff,
        primitive: EffectKind::BuffStat,
    },
    // [取舍] `Avng` 的 `requestSummon` 由共享 helper `summonFromCorpse` 展开，用既有 `Summon`(码 5) 表达召唤请求形状，无 `SummonUnit` 槽位真值、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("Avng"),
        action: SpellApiAction::RequestSummon,
        primitive: EffectKind::Summon,
    },
    // [取舍] `Avng` 的 `claimCorpses` 由共享 helper `summonFromCorpse` 展开，用既有 `Resurrect`(码 18) 表达尸体征用形状，不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("Avng"),
        action: SpellApiAction::ClaimCorpses,
        primitive: EffectKind::Resurrect,
    },
    // [取舍] `Aweb` 的 `applyBuff` 用既有 `BuffStat`(码 2) 表达，数值真值运行时读取、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("Aweb"),
        action: SpellApiAction::ApplyBuff,
        primitive: EffectKind::BuffStat,
    },
];

/// 按语义码查首条规则（同 `area_wave_rule()` 的线性查表，表长固定、无运行时 IO）。
pub fn spellapi_rule(code: DefId) -> Option<&'static SpellApiPrimitiveRule> {
    SPELLAPI_PRIMITIVE_RULES
        .iter()
        .find(|rule| rule.code == code)
}

/// 按语义码查该 code 的全部规则（表内连续段，未命中返回空切片）。
///
/// 同 code 多动作（`Adtn`）按表内稳定序一次给出，消费点 MUST NOT
/// 形成第二套查表口径（SRP / CARP）；纯整数线性查表、零 IO。
pub fn spellapi_rules_by_code(code: DefId) -> &'static [SpellApiPrimitiveRule] {
    let table: &'static [SpellApiPrimitiveRule] = SPELLAPI_PRIMITIVE_RULES;
    let start = table
        .iter()
        .position(|rule| rule.code == code)
        .unwrap_or(table.len());
    let count = table[start..]
        .iter()
        .take_while(|rule| rule.code == code)
        .count();
    &table[start..start + count]
}

/// 由 `CODE_ACTION_SLOTS` / `ABILITY_SEMANTICS` 真值可表达部分派生命中
/// 规则的 `EffectDef` 追加段（纯函数、零 IO、稳定 `code_id` 序）。
///
/// 缺表 / 未登记 code（不在 C9 的 213 真 code 白名单）/ 合成 fixture
/// MUST 返回空序列，由既有追加点逐字节回落 C17 链；[取舍]「定义层
/// 真值已注入」复用 `wave_chain_field()` 的 declared 门控单一出口，
/// 不出现第二套判定口径。金额取 `level.data[slot.min(8)]`、
/// `duration_frames` 取 `level.duration_frames`；槽位优先取
/// `CODE_ACTION_SLOTS` 中与 `primitive` 同 `kind` 的 `ActionSlot.slot`，
/// 无配对时取 C9 `AbilitySemantic.value_slot` 真值可表达部分，
/// 不冻结槽位 / 数值真值进编译期默认常量（ADR 0004）。
pub fn spellapi_effects(code: DefId, level: AbilityLevelDef) -> Vec<EffectDef> {
    let Some(semantic) = semantics_by_code(code) else {
        return Vec::new();
    };
    if wave_chain_field(Some(&level), 0).is_none() {
        return Vec::new();
    }
    let actions = action_slots_by_code(code);
    let fallback_slot = semantic.value_slot.min(8) as u8;
    spellapi_rules_by_code(code)
        .iter()
        .map(|rule| {
            let slot = actions
                .and_then(|entry| {
                    entry
                        .actions
                        .iter()
                        .find(|action| action.kind == rule.primitive)
                        .map(|action| action.slot)
                })
                .unwrap_or(fallback_slot);
            EffectDef {
                kind: rule.primitive,
                amount: level.data[slot.min(8) as usize],
                duration_frames: level.duration_frames,
            }
        })
        .collect()
}
