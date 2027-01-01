//! 技能行为语义注册表（按 `openwar3` MIT 实现逻辑用 Rust 重写，不复制 TS 源文件）。
//!
//! 来源：`openwar3/src/sim/spells.ts::SPELL_HANDLERS`（固定提交 `f66d2830`，213 个真 code 键）
//! 与 `src/data/abilities.ts::KNOWN_ABILITIES`；MIT 与本项目 GPLv3 单向兼容，
//! 登记见 `NOTICE.md` / ADR 0001 2026-12-26 复核记录。
//! 表内四字符 code 是**引擎自研逻辑的分派键**（Original code），不是暴雪资产；
//! 数值仍运行时由玩家本机合法导出表注入（ADR 0004）。
//! 另含 1 条用户 2026-12-31 拍板的独立 code 条目（`ACbc`，玩法决策）：固定提交
//! `f66d2830` 的 `SPELL_HANDLERS` 无该 handler 键、`KNOWN_ABILITIES` 无对应条目，
//! 参考缺口按 `UPSTREAM.md:114` 回人拍板后已由用户明确拍板登记；不冒充上游
//! 213 真 code 键之一、不复制 TS，合计「213 上游真 code 键 + 1 用户拍板条目 = 214」。

use crate::gameplay::{AbilityDef, DefId, EffectDef, EffectKind};

/// 与 `w3-app::definition_id("code:<code>")` 同口径的编译期 FNV-1a 32。
pub const fn code_id(code: &str) -> DefId {
    const OFFSET: u32 = 0x811c_9dc5;
    const PRIME: u32 = 0x0100_0193;
    let mut hash = OFFSET;
    let prefix = b"code:";
    let mut index = 0;
    while index < prefix.len() {
        hash ^= prefix[index] as u32;
        hash = hash.wrapping_mul(PRIME);
        index += 1;
    }
    let bytes = code.as_bytes();
    let mut index = 0;
    while index < bytes.len() {
        hash ^= bytes[index] as u32;
        hash = hash.wrapping_mul(PRIME);
        index += 1;
    }
    hash
}

/// 单条技能语义：code 分派键 → 效果原语组合与数值槽位。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct AbilitySemantic {
    pub code: DefId,
    pub kinds: &'static [EffectKind],
    /// 主数值取自 `AbilityLevelDef.data` 的槽位索引（上游首次 `d(lvl, i)`）。
    pub value_slot: usize,
}

/// 全量技能语义注册表（按 code 字面量稳定排序，213 条上游真 code 键 +
/// 1 条用户拍板的独立 code 条目 `ACbc` = 214 条）。
pub const ABILITY_SEMANTICS: &[AbilitySemantic] = &[
    AbilitySemantic {
        code: code_id("AAns"),
        kinds: &[EffectKind::Damage],
        value_slot: 5,
    },
    // 用户 2026-12-31 拍板的玩法决策：`ACbc` 作为独立 code 登记、复用既有分派缝，
    // 不静默归并到 `ANbf` 的 `breath`。上游固定提交 `f66d2830` 的 `SPELL_HANDLERS`
    // 无该 handler 键、`KNOWN_ABILITIES` 无对应条目，参考缺口按 `UPSTREAM.md:114`
    // 回人拍板后已由用户明确拍板；本条不冒充上游 213 真 code 键之一、不复制 TS，
    // 登记为「213 上游真 code 键 + 1 用户拍板条目 = 214」。语义形状沿用同组 `ANbf`
    // 的 `AreaDamage` + `value_slot: 0` 体例，仍由 `semantics_by_code()` 单一查表。
    AbilitySemantic {
        code: code_id("ACbc"),
        kinds: &[EffectKind::AreaDamage],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("ACbf"),
        kinds: &[EffectKind::AreaDamage],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("ACdv"),
        kinds: &[EffectKind::Damage],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("ACtb"),
        kinds: &[EffectKind::Damage],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("ACtc"),
        kinds: &[EffectKind::Damage],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("AEah"),
        kinds: &[EffectKind::Damage],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("AEar"),
        kinds: &[EffectKind::Damage],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("AEbl"),
        kinds: &[EffectKind::Damage],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("AEer"),
        kinds: &[EffectKind::BuffStat],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("AEfk"),
        kinds: &[EffectKind::Damage],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("AEfn"),
        kinds: &[EffectKind::SummonUnit],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("AEim"),
        kinds: &[EffectKind::Damage],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("AEmb"),
        kinds: &[EffectKind::Damage],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("AEme"),
        kinds: &[EffectKind::Transform],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("AEsf"),
        kinds: &[EffectKind::Zone],
        value_slot: 1,
    },
    AbilitySemantic {
        code: code_id("AEsh"),
        kinds: &[EffectKind::Damage, EffectKind::BuffStat],
        value_slot: 4,
    },
    AbilitySemantic {
        code: code_id("AEst"),
        kinds: &[EffectKind::SummonUnit],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("AEsv"),
        kinds: &[EffectKind::SummonUnit],
        value_slot: 1,
    },
    AbilitySemantic {
        code: code_id("AEtq"),
        kinds: &[EffectKind::Zone],
        value_slot: 1,
    },
    AbilitySemantic {
        code: code_id("AHab"),
        kinds: &[EffectKind::Damage],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("AHad"),
        kinds: &[EffectKind::Damage],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("AHav"),
        kinds: &[EffectKind::BuffStat],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("AHbn"),
        kinds: &[EffectKind::BuffStat],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("AHbz"),
        kinds: &[EffectKind::Wave],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("AHdr"),
        kinds: &[EffectKind::BuffStat],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("AHds"),
        kinds: &[EffectKind::BuffStat],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("AHfs"),
        kinds: &[EffectKind::Zone],
        value_slot: 1,
    },
    AbilitySemantic {
        code: code_id("AHhb"),
        kinds: &[EffectKind::Damage, EffectKind::Heal],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("AHmt"),
        kinds: &[EffectKind::Damage],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("AHpx"),
        kinds: &[EffectKind::SummonUnit],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("AHre"),
        kinds: &[EffectKind::SummonUnit],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("AHtb"),
        kinds: &[EffectKind::Damage],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("AHtc"),
        kinds: &[EffectKind::Damage],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("AHwe"),
        kinds: &[EffectKind::SummonUnit],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("AIco"),
        kinds: &[EffectKind::Damage],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("AIda"),
        kinds: &[EffectKind::Heal, EffectKind::BuffStat],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("AIdc"),
        kinds: &[
            EffectKind::Damage,
            EffectKind::Dispel,
            EffectKind::ChainBounce,
        ],
        value_slot: 2,
    },
    AbilitySemantic {
        code: code_id("AIdi"),
        kinds: &[EffectKind::Damage, EffectKind::Dispel],
        value_slot: 1,
    },
    AbilitySemantic {
        code: code_id("AIdm"),
        kinds: &[EffectKind::Damage],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("AIfa"),
        kinds: &[EffectKind::Damage],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("AIfs"),
        kinds: &[EffectKind::SummonUnit],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("AIil"),
        kinds: &[EffectKind::Damage],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("AImo"),
        kinds: &[EffectKind::SummonUnit],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("AIpm"),
        kinds: &[EffectKind::SummonUnit],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("AIpv"),
        kinds: &[EffectKind::BuffStat],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("AIre"),
        kinds: &[EffectKind::Heal],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("AIrv"),
        kinds: &[EffectKind::Damage],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("AIsa"),
        kinds: &[EffectKind::BuffStat],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("AIsh"),
        kinds: &[EffectKind::SummonUnit],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("AIsp"),
        kinds: &[EffectKind::BuffStat],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("AIta"),
        kinds: &[EffectKind::Reveal],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("AItb"),
        kinds: &[EffectKind::BuffStat],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("AIvi"),
        kinds: &[EffectKind::BuffStat, EffectKind::Transform],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("AIwb"),
        kinds: &[EffectKind::BuffStat],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("ANab"),
        kinds: &[EffectKind::BuffStat],
        value_slot: 5,
    },
    AbilitySemantic {
        code: code_id("ANbf"),
        kinds: &[EffectKind::AreaDamage],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("ANbr"),
        kinds: &[EffectKind::BuffStat],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("ANch"),
        kinds: &[EffectKind::Damage],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("ANcr"),
        kinds: &[EffectKind::Transform],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("ANcs"),
        kinds: &[EffectKind::Zone],
        value_slot: 1,
    },
    AbilitySemantic {
        code: code_id("ANdc"),
        kinds: &[EffectKind::BuffStat],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("ANdh"),
        kinds: &[EffectKind::BuffStat],
        value_slot: 2,
    },
    AbilitySemantic {
        code: code_id("ANdo"),
        kinds: &[EffectKind::BuffStat],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("ANdp"),
        kinds: &[EffectKind::Zone],
        value_slot: 1,
    },
    AbilitySemantic {
        code: code_id("ANef"),
        kinds: &[EffectKind::SummonUnit],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("ANfb"),
        kinds: &[EffectKind::Damage, EffectKind::BuffStat],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("ANfd"),
        kinds: &[EffectKind::Damage],
        value_slot: 2,
    },
    AbilitySemantic {
        code: code_id("ANfl"),
        kinds: &[EffectKind::Damage],
        value_slot: 2,
    },
    AbilitySemantic {
        code: code_id("ANhs"),
        kinds: &[EffectKind::Zone],
        value_slot: 1,
    },
    AbilitySemantic {
        code: code_id("ANht"),
        kinds: &[EffectKind::BuffStat],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("ANin"),
        kinds: &[EffectKind::Damage],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("ANlm"),
        kinds: &[EffectKind::SummonUnit],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("ANmo"),
        kinds: &[EffectKind::Zone],
        value_slot: 1,
    },
    AbilitySemantic {
        code: code_id("ANmr"),
        kinds: &[EffectKind::BuffStat],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("ANms"),
        kinds: &[EffectKind::BuffStat],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("ANpa"),
        kinds: &[EffectKind::BuffStat],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("ANrc"),
        kinds: &[EffectKind::Zone],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("ANrf"),
        kinds: &[EffectKind::Wave],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("ANrg"),
        kinds: &[EffectKind::Transform],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("ANse"),
        kinds: &[EffectKind::BuffStat],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("ANsg"),
        kinds: &[EffectKind::SummonUnit],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("ANsi"),
        kinds: &[EffectKind::BuffStat],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("ANsl"),
        kinds: &[EffectKind::Damage],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("ANso"),
        kinds: &[EffectKind::BuffStat],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("ANsq"),
        kinds: &[EffectKind::SummonUnit],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("ANst"),
        kinds: &[EffectKind::Zone],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("ANsu"),
        kinds: &[EffectKind::Transform],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("ANsw"),
        kinds: &[EffectKind::SummonUnit],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("ANsy"),
        kinds: &[EffectKind::Damage],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("ANtm"),
        kinds: &[EffectKind::Damage],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("ANto"),
        kinds: &[EffectKind::SummonUnit],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("ANvc"),
        kinds: &[EffectKind::Zone],
        value_slot: 4,
    },
    AbilitySemantic {
        code: code_id("ANwm"),
        kinds: &[EffectKind::SummonUnit],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("AOac"),
        kinds: &[EffectKind::Damage],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("AOae"),
        kinds: &[EffectKind::Damage],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("AOcl"),
        kinds: &[EffectKind::Damage, EffectKind::ChainBounce],
        value_slot: 1,
    },
    AbilitySemantic {
        code: code_id("AOeq"),
        kinds: &[EffectKind::BuffStat, EffectKind::Zone],
        value_slot: 1,
    },
    AbilitySemantic {
        code: code_id("AOfs"),
        kinds: &[EffectKind::Reveal],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("AOhw"),
        kinds: &[EffectKind::Heal, EffectKind::ChainBounce],
        value_slot: 1,
    },
    AbilitySemantic {
        code: code_id("AOhx"),
        kinds: &[EffectKind::Damage],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("AOmi"),
        kinds: &[EffectKind::Damage],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("AOsf"),
        kinds: &[EffectKind::SummonUnit],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("AOsh"),
        kinds: &[EffectKind::Damage, EffectKind::Wave],
        value_slot: 1,
    },
    AbilitySemantic {
        code: code_id("AOvd"),
        kinds: &[EffectKind::Damage],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("AOwd"),
        kinds: &[EffectKind::SummonUnit],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("AOwk"),
        kinds: &[EffectKind::BuffStat, EffectKind::Transform],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("AOws"),
        kinds: &[EffectKind::Damage, EffectKind::BuffStat],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("AOww"),
        kinds: &[EffectKind::BuffStat, EffectKind::Zone],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("AUan"),
        kinds: &[EffectKind::SummonUnit],
        value_slot: 1,
    },
    AbilitySemantic {
        code: code_id("AUau"),
        kinds: &[EffectKind::Damage],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("AUav"),
        kinds: &[EffectKind::Damage],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("AUcb"),
        kinds: &[EffectKind::SummonUnit],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("AUcs"),
        kinds: &[EffectKind::Damage, EffectKind::Wave],
        value_slot: 1,
    },
    AbilitySemantic {
        code: code_id("AUdc"),
        kinds: &[EffectKind::Damage, EffectKind::Heal],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("AUdd"),
        kinds: &[EffectKind::Zone],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("AUdp"),
        kinds: &[EffectKind::Heal],
        value_slot: 1,
    },
    AbilitySemantic {
        code: code_id("AUdr"),
        kinds: &[EffectKind::Damage],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("AUfa"),
        kinds: &[EffectKind::Damage],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("AUfn"),
        kinds: &[EffectKind::Damage, EffectKind::BuffStat],
        value_slot: 1,
    },
    AbilitySemantic {
        code: code_id("AUfu"),
        kinds: &[EffectKind::Damage],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("AUim"),
        kinds: &[EffectKind::Damage, EffectKind::BuffStat, EffectKind::Wave],
        value_slot: 2,
    },
    AbilitySemantic {
        code: code_id("AUin"),
        kinds: &[EffectKind::Damage],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("AUls"),
        kinds: &[EffectKind::Zone],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("AUsl"),
        kinds: &[EffectKind::BuffStat],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("Aabr"),
        kinds: &[EffectKind::Damage],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("Aabs"),
        kinds: &[EffectKind::Heal],
        value_slot: 1,
    },
    AbilitySemantic {
        code: code_id("Aadm"),
        kinds: &[EffectKind::Damage, EffectKind::Dispel],
        value_slot: 1,
    },
    AbilitySemantic {
        code: code_id("Aakb"),
        kinds: &[EffectKind::Damage],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("Aami"),
        kinds: &[EffectKind::BuffStat],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("Aams"),
        kinds: &[EffectKind::BuffStat],
        value_slot: 2,
    },
    AbilitySemantic {
        code: code_id("Aapl"),
        kinds: &[EffectKind::Damage],
        value_slot: 1,
    },
    AbilitySemantic {
        code: code_id("Aarm"),
        kinds: &[EffectKind::Damage],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("Aasl"),
        kinds: &[EffectKind::Damage],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("Aast"),
        kinds: &[EffectKind::Damage],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("Aave"),
        kinds: &[EffectKind::Transform],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("Ablo"),
        kinds: &[EffectKind::BuffStat],
        value_slot: 2,
    },
    AbilitySemantic {
        code: code_id("Abrf"),
        kinds: &[EffectKind::Transform],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("Absk"),
        kinds: &[EffectKind::BuffStat],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("Abur"),
        kinds: &[EffectKind::Transform],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("Acan"),
        kinds: &[EffectKind::BuffStat],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("Aclf"),
        kinds: &[EffectKind::Zone],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("Acmg"),
        kinds: &[EffectKind::Damage],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("Acoa"),
        kinds: &[EffectKind::Damage],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("Acoh"),
        kinds: &[EffectKind::Damage],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("Acoi"),
        kinds: &[EffectKind::Damage],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("Acpf"),
        kinds: &[EffectKind::Damage],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("Acri"),
        kinds: &[EffectKind::BuffStat],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("Acrs"),
        kinds: &[EffectKind::BuffStat],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("Acyc"),
        kinds: &[EffectKind::BuffStat],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("Adch"),
        kinds: &[EffectKind::Damage, EffectKind::Dispel],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("Adec"),
        kinds: &[EffectKind::Damage],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("Adev"),
        kinds: &[EffectKind::Damage],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("Adis"),
        kinds: &[EffectKind::Damage, EffectKind::Dispel],
        value_slot: 1,
    },
    AbilitySemantic {
        code: code_id("Adtn"),
        kinds: &[EffectKind::Damage, EffectKind::Dispel],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("Advm"),
        kinds: &[EffectKind::Damage, EffectKind::Heal, EffectKind::Dispel],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("Aeat"),
        kinds: &[EffectKind::BuffStat],
        value_slot: 2,
    },
    AbilitySemantic {
        code: code_id("Aens"),
        kinds: &[EffectKind::BuffStat],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("Aent"),
        kinds: &[EffectKind::Damage],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("Aesn"),
        kinds: &[EffectKind::Damage],
        value_slot: 4,
    },
    AbilitySemantic {
        code: code_id("Aeye"),
        kinds: &[EffectKind::Damage],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("Afae"),
        kinds: &[EffectKind::BuffStat],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("Afla"),
        kinds: &[EffectKind::Damage],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("Afzy"),
        kinds: &[EffectKind::BuffStat],
        value_slot: 2,
    },
    AbilitySemantic {
        code: code_id("Agra"),
        kinds: &[EffectKind::Damage],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("Ahea"),
        kinds: &[EffectKind::Heal],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("Ahwd"),
        kinds: &[EffectKind::Damage],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("Ainf"),
        kinds: &[EffectKind::BuffStat],
        value_slot: 1,
    },
    AbilitySemantic {
        code: code_id("Aivs"),
        kinds: &[EffectKind::BuffStat, EffectKind::Transform],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("Alsh"),
        kinds: &[EffectKind::BuffStat],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("Ambt"),
        kinds: &[EffectKind::Damage],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("Amed"),
        kinds: &[EffectKind::Damage],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("Amel"),
        kinds: &[EffectKind::Damage],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("Amfl"),
        kinds: &[EffectKind::Damage],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("Amic"),
        kinds: &[EffectKind::Damage],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("Amil"),
        kinds: &[EffectKind::Damage],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("Amls"),
        kinds: &[EffectKind::BuffStat],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("Andt"),
        kinds: &[EffectKind::Reveal],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("Anhe"),
        kinds: &[EffectKind::Heal],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("Ansp"),
        kinds: &[EffectKind::Damage],
        value_slot: 2,
    },
    AbilitySemantic {
        code: code_id("Aoar"),
        kinds: &[EffectKind::Damage],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("Aosl"),
        kinds: &[EffectKind::Damage],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("Aply"),
        kinds: &[EffectKind::Damage],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("Apos"),
        kinds: &[EffectKind::BuffStat],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("Aprg"),
        kinds: &[EffectKind::Damage, EffectKind::BuffStat, EffectKind::Dispel],
        value_slot: 2,
    },
    AbilitySemantic {
        code: code_id("Aps2"),
        kinds: &[EffectKind::BuffStat],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("Apsh"),
        kinds: &[EffectKind::BuffStat],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("Apxf"),
        kinds: &[
            EffectKind::Damage,
            EffectKind::BuffStat,
            EffectKind::SummonUnit,
            EffectKind::Dispel,
        ],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("Arai"),
        kinds: &[EffectKind::SummonUnit],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("Arav"),
        kinds: &[EffectKind::Transform],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("Arej"),
        kinds: &[EffectKind::BuffStat],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("Aroa"),
        kinds: &[EffectKind::BuffStat],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("Aroo"),
        kinds: &[EffectKind::Damage],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("Arpb"),
        kinds: &[EffectKind::Heal],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("Arpl"),
        kinds: &[EffectKind::Damage],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("Arpm"),
        kinds: &[EffectKind::Damage],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("Asac"),
        kinds: &[EffectKind::Damage],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("Asds"),
        kinds: &[EffectKind::Damage],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("Ashm"),
        kinds: &[EffectKind::BuffStat, EffectKind::Transform],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("Ashs"),
        kinds: &[EffectKind::BuffStat],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("Aslo"),
        kinds: &[EffectKind::Damage],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("Aspl"),
        kinds: &[EffectKind::BuffStat],
        value_slot: 1,
    },
    AbilitySemantic {
        code: code_id("Asps"),
        kinds: &[EffectKind::BuffStat, EffectKind::Dispel],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("Asta"),
        kinds: &[EffectKind::Damage],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("Aste"),
        kinds: &[EffectKind::Damage],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("Astn"),
        kinds: &[EffectKind::Transform],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("Atau"),
        kinds: &[EffectKind::Damage],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("Atdp"),
        kinds: &[EffectKind::Damage],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("Atlp"),
        kinds: &[EffectKind::Damage],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("Auco"),
        kinds: &[EffectKind::Damage],
        value_slot: 1,
    },
    AbilitySemantic {
        code: code_id("Auhf"),
        kinds: &[EffectKind::BuffStat],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("Auns"),
        kinds: &[EffectKind::Damage],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("Avng"),
        kinds: &[EffectKind::SummonUnit],
        value_slot: 0,
    },
    AbilitySemantic {
        code: code_id("Aweb"),
        kinds: &[EffectKind::BuffStat],
        value_slot: 0,
    },
];

/// 按语义码查表（线性查表，表长固定、无运行时 IO）。
pub fn semantics_by_code(code: DefId) -> Option<&'static AbilitySemantic> {
    ABILITY_SEMANTICS.iter().find(|entry| entry.code == code)
}

/// 按语义码查表并把指定等级的真值填进效果链。
///
/// `level_index` 由 `resolve_effects` 按施法者已学等级派生，本函数钳到
/// `def.levels` 范围（超范围回落末级，MUST NOT 静默零值降级）；
/// `amount` 取 `data[value_slot]`、`duration_frames` 取该等级持续；召唤类
/// 以 `UnitID` 派生键覆盖 amount，供 `SummonUnit` 分支按单位定义生成实体。
/// 无语义码 / 无等级真值时返回空序列，既有字节链逐字节不变。
pub fn semantic_effects(def: &AbilityDef, level_index: usize) -> Vec<EffectDef> {
    let Some(semantic) = semantics_by_code(def.semantic_code) else {
        return Vec::new();
    };
    let last = def.levels.len().saturating_sub(1);
    let level = def.levels.get(level_index.min(last)).copied();
    let mut out = Vec::new();
    for kind in semantic.kinds {
        let (amount, duration_frames) = match level {
            Some(level) => (
                level.data[semantic.value_slot.min(8)],
                level.duration_frames,
            ),
            None => (0, 0),
        };
        let amount = if *kind == EffectKind::SummonUnit {
            level.map_or(0, |level| i64::from(level.unit_id))
        } else {
            amount
        };
        out.push(EffectDef {
            kind: *kind,
            amount,
            duration_frames,
        });
    }
    out
}
