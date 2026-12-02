//! 块三十七 B「真实导出 `ItemData.abilList` → 道具冻结效果表」CPU 回归。
//!
//! 盘点结论：`abilList` 已随本机 SLK 导出读入 `ContentDefinitions.items`、
//! 进内容层 `content_hash`，但 app 层零消费；道具效果此前唯一来源是
//! `Misc/ShopShelves.json` / `Misc/DropTables.json` 自定义键三列。本块把
//! `abilList` 关联技能的 `CoreAbilityDef.effects` 派生进 `item_effects`
//! （R7.6 的 `EffectDef` 组合边界）。块三十八起 SLK 真值经无条件
//! `with_item_effects` 覆盖、优先级高于 Misc 合成占位，且不依赖 Misc 表。
//!
//! 纯内容层 / app 注入层改动：零新增内核权威态、零 `hash()` / 快照 /
//! 命令面 / proto 变化、三版本号仍 17、golden hash 不变（example 不调
//! `freeze_definitions`）。全部 fixture 为合成原创 `[待核]`、不读真实导出
//! 数据、不入库（ADR 0001 / 0004）。

use w3_app::inject::{definition_id, freeze_definitions};
use w3_content::{AbilityDef, FrozenDefinitions as ContentDefs, ItemDef, ShopShelfRow};
use w3_core::{EffectKind, FrozenDefinitions};

const ITEM: &str = "ITEMA";
const SKILL: &str = "SKILLA";

/// 直接构造内容层冻结定义（不经过 `from_slk_tables`），聚焦 app 注入语义。
fn content(abil_list: &str, data_a: i64, with_shelf: bool, shelf_amount: i64) -> ContentDefs {
    let mut defs = ContentDefs::default();
    defs.items.push(ItemDef {
        id: ITEM.to_string(),
        abil_list: abil_list.to_string(),
        ..Default::default()
    });
    defs.abilities.push(AbilityDef {
        id: SKILL.to_string(),
        data_a,
        ..Default::default()
    });
    if with_shelf {
        defs.shop_shelves.push(ShopShelfRow {
            shelf_id: 11,
            shop_id: 3,
            item_id: ITEM.to_string(),
            category: 1,
            effect_amount: shelf_amount,
            ..Default::default()
        });
    }
    defs
}

fn freeze(c: &ContentDefs) -> FrozenDefinitions {
    freeze_definitions(c).expect("reason=freeze_ok")
}

fn effect_amount(defs: &FrozenDefinitions) -> Option<i64> {
    defs.item_shop()
        .item_effect(definition_id(ITEM))
        .map(|effect| effect.amount)
}

// ---------------------------------------------------------------------------
// 真值派生 / 优先级 / 中性
// ---------------------------------------------------------------------------

#[test]
fn abil_list_derives_item_effect_when_shelf_has_default_zero_effect() {
    // 元断言：技能效果确实来自 AbilityData 数据列（42），不是合成占位。
    let defs = freeze(&content(SKILL, 42, true, 0));
    let effect = defs
        .item_shop()
        .item_effect(definition_id(ITEM))
        .expect("reason=abil_list_effect_present");
    assert_eq!(
        effect.kind,
        EffectKind::Damage,
        "reason=existing_damage_mapping"
    );
    assert_eq!(
        effect.amount, 42,
        "reason=ability_data_column_reaches_item_effect"
    );
}

#[test]
fn abil_list_takes_priority_over_explicit_shelf_effect() {
    // 块三十八：优先级反转为 SLK 真值优先，Misc 显式非零不再覆盖。
    let defs = freeze(&content(SKILL, 42, true, 23));
    assert_eq!(
        effect_amount(&defs),
        Some(42),
        "reason=slk_truth_wins_over_misc"
    );
}

#[test]
fn slk_truth_reaches_core_without_misc_table() {
    // 块三十八：`with_item_effects` 无条件注入，真值不再借道 Misc 表门控。
    let defs = freeze(&content(SKILL, 42, false, 0));
    assert_eq!(
        effect_amount(&defs),
        Some(42),
        "reason=truth_does_not_depend_on_misc_table"
    );
}

#[test]
fn empty_abil_list_is_neutral() {
    let defs = freeze(&content("", 42, true, 0));
    assert_eq!(
        effect_amount(&defs),
        Some(0),
        "reason=default_zero_effect_untouched"
    );
}

#[test]
fn multi_skill_falls_forward_to_first_resolvable() {
    // 一物品多技能：`item_effects` 单值，取首条可解析效果（`[取舍]`）。
    let defs = freeze(&content("UNKNOWN SKILLA", 42, true, 0));
    assert_eq!(
        effect_amount(&defs),
        Some(42),
        "reason=unknown_skill_skipped"
    );
}

#[test]
fn comma_separated_skill_ids_are_supported() {
    let defs = freeze(&content("UNKNOWN,SKILLA", 42, true, 0));
    assert_eq!(effect_amount(&defs), Some(42), "reason=comma_separator_ok");
}

// ---------------------------------------------------------------------------
// 定义身份敏感性 / 元断言防恒真
// ---------------------------------------------------------------------------

#[test]
fn abil_list_changes_defs_hash_with_meta_assertion() {
    let a = freeze(&content(SKILL, 42, true, 0));
    let b = freeze(&content(SKILL, 43, true, 0));
    assert_eq!(effect_amount(&a), Some(42), "reason=meta_a_is_42");
    assert_eq!(effect_amount(&b), Some(43), "reason=meta_b_is_43");
    assert_ne!(
        a.content_hash(),
        b.content_hash(),
        "reason=derived_effect_enters_defs_hash"
    );
}
