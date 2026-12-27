//! C18 / C19 D1：`SpellApi` 逐 code 原语规则组（编译期静态表与单一查表出口）。
//!
//! 承接 `openwar3`（MIT，固定提交 `f66d2830`）`src/sim/spells.ts` 的
//! `SPELL_HANDLERS` 区 10 类 `SpellApi` 动作（C18 的 `dispel` 8 处 /
//! `endBuffGroup` 2 处 / `burnMana` 4 处 / `holdPosition` 1 处 /
//! `dismissSummons` 1 处，C19 追加 `applyBuff` 62 / `spellHeal` 11 /
//! `addSpellField` 15 / `launchWave` 3 / `requestSummon` 4）逐 code 调用点的
//! **分派形状**，按 ADR 0001 2026-12-26 复核记录用 Rust 重写等价逻辑、
//! 不复制 TypeScript 源文件、不引入依赖 / 子模块 / 明文词表真值 /
//! `war3map.w3a` 覆盖 / JASS VM。表内四字符 code 仅是引擎自研逻辑的
//! 分派键（`code_id()` 派生的 `DefId`），不是暴雪资产；数值真值运行时由
//! 玩家本机合法导出表注入、不冻结进编译期默认常量（ADR 0004）。
//!
//! 111 条规则按 code 字面量稳定序（升序，同 code 按 `primitive` 稳定
//! 字节序）登记：C18 的 16 条与 C19 的 95 条合并、99 个不同 code、
//! 6 个重叠 code 的 C18 动作条目保留且与新条目相邻成连续段；同 code
//! 多动作登记多条，`spellapi_rules_by_code()` 一次给出连续段。C19 的
//! 90 个新 code 全部在 213 真 code 白名单内、69 个有 `CODE_ACTION_SLOTS`
//! 槽位真值；不冒充 213 个 code 已逐项对齐。
//!
//! [取舍] 五类新动作只映射到**既有** `EffectKind`（C2 码 0–20）：
//! `applyBuff`→`BuffStat`(2)、`spellHeal`→`Heal`(1)、
//! `addSpellField`→`Zone`(4)（`WAVE_FIELDS={AHbz,ANrf}` 或
//! `AREA_WAVE_RULES` 命中时取 `Wave`(15)，本批 15 个 `addSpellField`
//! code 均未命中故一律 `Zone`）、`launchWave`→`Wave`(15)、
//! `requestSummon`→`Summon`(5) / `SummonUnit`(17)（按
//! `CODE_ACTION_SLOTS` 是否已有 `SummonUnit` 槽位真值择一）；
//! 逐条注释登记依据与「不新增 `EffectKind` 码」，不新增 `EffectKind`
//! 变体 / proto 变体，`effect_kind_code()` 逐字节不动（ADR 0005）。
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
//! `ctx.wave` 预算重入 / field 捕获 team/targetFlags 等固有盲区保持
//! 已知限制，实现状态仍为「部分落地」。

use crate::ability_code_semantics::action_slots_by_code;
use crate::ability_semantics::{code_id, semantics_by_code};
use crate::ability_wave_field::wave_chain_field;
use crate::gameplay::{AbilityLevelDef, DefId, EffectDef, EffectKind};

/// 10 类 `SpellApi` 动作的引擎自研分派标志（不新增 `EffectKind` 码）。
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
}

/// 单条逐 code 原语规则（只登记分派键 / 动作标志 / 既有原语，不登记数值真值）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct SpellApiPrimitiveRule {
    /// `code_id("XXXX")` 派生的稳定分派键。
    pub code: DefId,
    /// 10 类 `SpellApi` 动作标志。
    pub action: SpellApiAction,
    /// 映射到的既有 `EffectKind`（C2 码 0–20 逐字节不动）。
    pub primitive: EffectKind,
}

/// 逐 code 原语规则组（111 条，按 code 字面量升序、同 code 按 `primitive`
/// 稳定字节序；同 code 多动作多条且相邻连续，供连续段查表）。
///
/// [取舍] C18 的五类动作：`dispel` 用 `Dispel`（码 13）、
/// `endBuffGroup` / `dismissSummons` 用 `RemoveBuffCategory`（码 10）、
/// `holdPosition` 用 `Transform`（码 8）、`burnMana` 用 `Damage`
/// （码 0）；C19 的五类动作见模块级说明。全部不新增 `EffectKind` 码、
/// 不升级 proto 变体；`amount` / `duration_frames` 由运行时等级真值与
/// `CODE_ACTION_SLOTS` 可表达部分派生、不冻结槽位真值（ADR 0004）。
/// 静态表按 C9 先例不进 `compute_defs_hash`，登记为已知限制。
pub const SPELLAPI_PRIMITIVE_RULES: &[SpellApiPrimitiveRule] = &[
    // [取舍] `AEer` 的 `applyBuff` 用既有 `BuffStat`(码 2) 表达，数值真值运行时读取、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("AEer"),
        action: SpellApiAction::ApplyBuff,
        primitive: EffectKind::BuffStat,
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
    // [取舍] `AEsh` 的 `applyBuff` 用既有 `BuffStat`(码 2) 表达，数值真值运行时读取、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("AEsh"),
        action: SpellApiAction::ApplyBuff,
        primitive: EffectKind::BuffStat,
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
    // [取舍] `AHdr` 的 `applyBuff` 用既有 `BuffStat`(码 2) 表达，数值真值运行时读取、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("AHdr"),
        action: SpellApiAction::ApplyBuff,
        primitive: EffectKind::BuffStat,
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
    // [取舍] `AHhb` 的 `spellHeal` 恒 `d(lvl,0)` 治疗槽，用既有 `Heal`(码 1) 表达、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("AHhb"),
        action: SpellApiAction::SpellHeal,
        primitive: EffectKind::Heal,
    },
    // [取舍] `AHwe` 的 `requestSummon` 按槽位真值择 `SummonUnit`(码 17) / `Summon`(码 5)、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("AHwe"),
        action: SpellApiAction::RequestSummon,
        primitive: EffectKind::Summon,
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
    // [取舍] `dispel` 直接对应既有 `Dispel` 原语，不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("AIdc"),
        action: SpellApiAction::Dispel,
        primitive: EffectKind::Dispel,
    },
    // [取舍] `dispel` 同上按既有 `Dispel` 表达，不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("AIdi"),
        action: SpellApiAction::Dispel,
        primitive: EffectKind::Dispel,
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
    // [取舍] `AIsa` 的 `applyBuff` 用既有 `BuffStat`(码 2) 表达，数值真值运行时读取、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("AIsa"),
        action: SpellApiAction::ApplyBuff,
        primitive: EffectKind::BuffStat,
    },
    // [取舍] `AIsp` 的 `applyBuff` 用既有 `BuffStat`(码 2) 表达，数值真值运行时读取、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("AIsp"),
        action: SpellApiAction::ApplyBuff,
        primitive: EffectKind::BuffStat,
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
    // [取舍] `ANbr` 的 `applyBuff` 用既有 `BuffStat`(码 2) 表达，数值真值运行时读取、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("ANbr"),
        action: SpellApiAction::ApplyBuff,
        primitive: EffectKind::BuffStat,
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
    // [取舍] `ANfb` 的 `applyBuff` 用既有 `BuffStat`(码 2) 表达，数值真值运行时读取、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("ANfb"),
        action: SpellApiAction::ApplyBuff,
        primitive: EffectKind::BuffStat,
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
    // [取舍] `ANse` 的 `applyBuff` 用既有 `BuffStat`(码 2) 表达，数值真值运行时读取、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("ANse"),
        action: SpellApiAction::ApplyBuff,
        primitive: EffectKind::BuffStat,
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
    // [取舍] `ANst` 的 `addSpellField` 区域字段用既有 `Zone`(码 4) 表达（`WAVE_FIELDS` / `AREA_WAVE_RULES` 命中时 `Wave`(码 15)）、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("ANst"),
        action: SpellApiAction::AddSpellField,
        primitive: EffectKind::Zone,
    },
    // [取舍] `ANvc` 的 `addSpellField` 区域字段用既有 `Zone`(码 4) 表达（`WAVE_FIELDS` / `AREA_WAVE_RULES` 命中时 `Wave`(码 15)）、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("ANvc"),
        action: SpellApiAction::AddSpellField,
        primitive: EffectKind::Zone,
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
    // [取舍] `AOhw` 的 `spellHeal` 恒 `d(lvl,0)` 治疗槽，用既有 `Heal`(码 1) 表达、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("AOhw"),
        action: SpellApiAction::SpellHeal,
        primitive: EffectKind::Heal,
    },
    // [取舍] `dismissSummons` 用既有 `RemoveBuffCategory` 表达移除召唤分类，不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("AOsf"),
        action: SpellApiAction::DismissSummons,
        primitive: EffectKind::RemoveBuffCategory,
    },
    // [取舍] `AOsh` 的 `launchWave` 直接对应既有 `Wave`(码 15)、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("AOsh"),
        action: SpellApiAction::LaunchWave,
        primitive: EffectKind::Wave,
    },
    // [取舍] `AOwk` 的 `applyBuff` 用既有 `BuffStat`(码 2) 表达，数值真值运行时读取、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("AOwk"),
        action: SpellApiAction::ApplyBuff,
        primitive: EffectKind::BuffStat,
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
    // [取舍] `AUcs` 的 `launchWave` 直接对应既有 `Wave`(码 15)、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("AUcs"),
        action: SpellApiAction::LaunchWave,
        primitive: EffectKind::Wave,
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
    // [取舍] `AUdp` 的 `spellHeal` 恒 `d(lvl,0)` 治疗槽，用既有 `Heal`(码 1) 表达、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("AUdp"),
        action: SpellApiAction::SpellHeal,
        primitive: EffectKind::Heal,
    },
    // [取舍] `AUfn` 的 `applyBuff` 用既有 `BuffStat`(码 2) 表达，数值真值运行时读取、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("AUfn"),
        action: SpellApiAction::ApplyBuff,
        primitive: EffectKind::BuffStat,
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
    // [取舍] `Ablo` 的 `applyBuff` 用既有 `BuffStat`(码 2) 表达，数值真值运行时读取、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("Ablo"),
        action: SpellApiAction::ApplyBuff,
        primitive: EffectKind::BuffStat,
    },
    // [取舍] `Absk` 的 `applyBuff` 用既有 `BuffStat`(码 2) 表达，数值真值运行时读取、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("Absk"),
        action: SpellApiAction::ApplyBuff,
        primitive: EffectKind::BuffStat,
    },
    // [取舍] `Acan` 的 `applyBuff` 用既有 `BuffStat`(码 2) 表达，数值真值运行时读取、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("Acan"),
        action: SpellApiAction::ApplyBuff,
        primitive: EffectKind::BuffStat,
    },
    // [取舍] `Aclf` 的 `addSpellField` 区域字段用既有 `Zone`(码 4) 表达（`WAVE_FIELDS` / `AREA_WAVE_RULES` 命中时 `Wave`(码 15)）、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("Aclf"),
        action: SpellApiAction::AddSpellField,
        primitive: EffectKind::Zone,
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
    // [取舍] `dispel` 用既有 `Dispel` 表达，不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("Adch"),
        action: SpellApiAction::Dispel,
        primitive: EffectKind::Dispel,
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
    // [取舍] `Adtn` 的 `dispel` 用既有 `Dispel` 表达、不新增 `EffectKind` 码；同 code 两类动作按 2 条登记。
    SpellApiPrimitiveRule {
        code: code_id("Adtn"),
        action: SpellApiAction::Dispel,
        primitive: EffectKind::Dispel,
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
    // [取舍] `Afae` 的 `applyBuff` 用既有 `BuffStat`(码 2) 表达，数值真值运行时读取、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("Afae"),
        action: SpellApiAction::ApplyBuff,
        primitive: EffectKind::BuffStat,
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
    // [取舍] `Amls` 的 `applyBuff` 用既有 `BuffStat`(码 2) 表达，数值真值运行时读取、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("Amls"),
        action: SpellApiAction::ApplyBuff,
        primitive: EffectKind::BuffStat,
    },
    // [取舍] `Anhe` 的 `spellHeal` 恒 `d(lvl,0)` 治疗槽，用既有 `Heal`(码 1) 表达、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("Anhe"),
        action: SpellApiAction::SpellHeal,
        primitive: EffectKind::Heal,
    },
    // [取舍] `Apos` 的 `applyBuff` 用既有 `BuffStat`(码 2) 表达，数值真值运行时读取、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("Apos"),
        action: SpellApiAction::ApplyBuff,
        primitive: EffectKind::BuffStat,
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
    // [取舍] `Aspl` 的 `applyBuff` 用既有 `BuffStat`(码 2) 表达，数值真值运行时读取、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("Aspl"),
        action: SpellApiAction::ApplyBuff,
        primitive: EffectKind::BuffStat,
    },
    // [取舍] `Asps` 的 `applyBuff` 用既有 `BuffStat`(码 2) 表达，数值真值运行时读取、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("Asps"),
        action: SpellApiAction::ApplyBuff,
        primitive: EffectKind::BuffStat,
    },
    // [取舍] `burnMana` 用既有 `Damage` 表达，不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("Aste"),
        action: SpellApiAction::BurnMana,
        primitive: EffectKind::Damage,
    },
    // [取舍] `Auhf` 的 `applyBuff` 用既有 `BuffStat`(码 2) 表达，数值真值运行时读取、不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("Auhf"),
        action: SpellApiAction::ApplyBuff,
        primitive: EffectKind::BuffStat,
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
