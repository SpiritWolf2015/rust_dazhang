//! 按 openwar3 完整实现技能功能：逐 code 语义键全量承接回归。
//!
//! `OPENWAR3_SPELL_HANDLER_CODES` 取自 `openwar3` 固定提交 `f66d2830` 的
//! `src/sim/spells.ts:1696` `SPELL_HANDLERS` 键（199 个四字符 rawcode 分派键，
//! ADR 0001 允许的引擎自研逻辑常量）；只读对照、不复制 TypeScript 源文件。
//! 断言每个键都由本项目静态表承接，并以反例元断言证明缺陷态必失败。

use w3_core::AURA_BUFF_SEMANTICS;
use w3_core::ability_code_semantics::CODE_ACTION_SLOTS;
use w3_core::ability_conditional::CONDITIONAL_RULES;
use w3_core::ability_semantics::{ABILITY_SEMANTICS, code_id, semantics_by_code};
use w3_core::ability_wave_budget_reentry::WAVE_BUDGET_REENTRY_RULES;

/// openwar3 固定提交 `f66d2830` 的 `SPELL_HANDLERS` 键，按字母序稳定排列。
const OPENWAR3_SPELL_HANDLER_CODES: &[&str] = &[
    "AAns", "ACbf", "ACdv", "ACtb", "ACtc", "AEbl", "AEer", "AEfk", "AEfn", "AEim", "AEmb", "AEme",
    "AEsf", "AEsh", "AEst", "AEsv", "AEtq", "AHav", "AHbn", "AHbz", "AHdr", "AHds", "AHfs", "AHhb",
    "AHmt", "AHpx", "AHre", "AHtb", "AHtc", "AHwe", "AIco", "AIda", "AIdc", "AIdi", "AIdm", "AIfa",
    "AIfs", "AIil", "AImo", "AIpm", "AIpv", "AIre", "AIrv", "AIsa", "AIsh", "AIsp", "AIta", "AItb",
    "AIvi", "AIwb", "ANab", "ANbf", "ANbr", "ANch", "ANcr", "ANcs", "ANdc", "ANdh", "ANdo", "ANdp",
    "ANef", "ANfb", "ANfd", "ANfl", "ANhs", "ANht", "ANin", "ANlm", "ANmo", "ANmr", "ANms", "ANpa",
    "ANrc", "ANrf", "ANrg", "ANse", "ANsg", "ANsi", "ANsl", "ANso", "ANsq", "ANst", "ANsu", "ANsw",
    "ANsy", "ANtm", "ANto", "ANvc", "ANwm", "AOcl", "AOeq", "AOfs", "AOhw", "AOhx", "AOmi", "AOsf",
    "AOsh", "AOvd", "AOwd", "AOwk", "AOws", "AOww", "AUan", "AUcb", "AUcs", "AUdc", "AUdd", "AUdp",
    "AUdr", "AUfa", "AUfn", "AUfu", "AUim", "AUin", "AUls", "AUsl", "Aabs", "Aadm", "Aami", "Aams",
    "Aast", "Aave", "Ablo", "Abrf", "Absk", "Abur", "Acan", "Aclf", "Acmg", "Acoa", "Acoh", "Acoi",
    "Acpf", "Acri", "Acrs", "Acyc", "Adch", "Adec", "Adev", "Adis", "Adtn", "Advm", "Aeat", "Aens",
    "Aent", "Aesn", "Aeye", "Afae", "Afla", "Afzy", "Agra", "Ahea", "Ahwd", "Ainf", "Aivs", "Alsh",
    "Ambt", "Amed", "Amel", "Amfl", "Amic", "Amil", "Amls", "Andt", "Anhe", "Ansp", "Aosl", "Aply",
    "Apos", "Aprg", "Aps2", "Apsh", "Apxf", "Arai", "Arav", "Arej", "Aroa", "Aroo", "Arpb", "Arpl",
    "Arpm", "Asac", "Asds", "Ashm", "Ashs", "Aslo", "Aspl", "Asps", "Asta", "Aste", "Astn", "Atau",
    "Atdp", "Atlp", "Auco", "Auhf", "Auns", "Avng", "Aweb",
];

/// 每个 code 是否由本项目静态表精确承接（语义 / 动作槽位 / 条件 / 光环 / 波次）。
fn is_registered(raw: &str) -> bool {
    let code = code_id(raw);
    ABILITY_SEMANTICS.iter().any(|e| e.code == code)
        || CODE_ACTION_SLOTS.iter().any(|e| e.code == code)
        || CONDITIONAL_RULES.iter().any(|(c, _)| *c == code)
        || AURA_BUFF_SEMANTICS.iter().any(|e| e.code == code)
        || WAVE_BUDGET_REENTRY_RULES.iter().any(|e| e.code == code)
}

/// 199 个上游键 MUST 全部承接、无重复、按字母序稳定排列。
#[test]
fn every_openwar3_handler_code_is_registered() {
    assert_eq!(
        OPENWAR3_SPELL_HANDLER_CODES.len(),
        199,
        "上游键数 MUST 与固定提交一致"
    );
    assert!(
        OPENWAR3_SPELL_HANDLER_CODES.windows(2).all(|w| w[0] < w[1]),
        "键表 MUST 按字母序稳定排列且无重复"
    );
    for raw in OPENWAR3_SPELL_HANDLER_CODES {
        assert!(is_registered(raw), "上游 code MUST 由本项目静态表承接");
        if let Some(entry) = semantics_by_code(code_id(raw)) {
            assert_eq!(entry.code, code_id(raw), "语义表 MUST 精确查表");
        }
    }
}

/// 本项目承接集合是上游键表的超集（含用户拍板 `ACbc` 与光环 / 波次补充键）。
#[test]
fn project_registry_is_superset() {
    let mut registered = 0;
    for entry in ABILITY_SEMANTICS {
        if OPENWAR3_SPELL_HANDLER_CODES
            .iter()
            .any(|c| code_id(c) == entry.code)
        {
            registered += 1;
        }
    }
    assert!(
        registered >= OPENWAR3_SPELL_HANDLER_CODES.len(),
        "本项目语义表 MUST 覆盖全部上游键"
    );
}

/// 反向验证（改坏验红）形态①：缺表 / 伪造键 / 重复键反例 MUST 被判据识别。
#[test]
fn reverse_validation_counterexamples() {
    assert!(
        !is_registered("__absent__"),
        "未知 code MUST 不命中任何静态表"
    );
    assert!(
        !OPENWAR3_SPELL_HANDLER_CODES.contains(&"ZZZZ"),
        "伪造键 MUST 不在上游键表中"
    );
    let mut broken = OPENWAR3_SPELL_HANDLER_CODES.to_vec();
    broken[1] = broken[0];
    assert!(
        !broken.windows(2).all(|w| w[0] < w[1]),
        "重复键反例 MUST 被稳定序判据判红"
    );
}
