//! 道具 / 商店 / 回城类技能效果（按 `openwar3` 固定提交 `f66d2830` 承接，伞 change 总纲 §2.7）。
//!
//! 只读对照：`openwar3/docs/items.md:29,83,105,119,167,205,238`（三扇门 / 分发器 / 目标 / 携带能力）、`docs/orbs.md`。
//! 本模块只登记编译期形状分类与纯函数判据，**code 键为本项目回归夹具的代表键**
//! （`[取舍]`，非上游语义真值一一对应），不复制 TypeScript 源文件、
//! 不新增权威运行态字段、不冻结数值真值（ADR 0001 / 0004）。

use crate::ability_semantics::code_id;
use crate::gameplay::DefId;

/// 道具分发形状静态表的形状枚举。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ItemDispatchShape {
    Instant,
    Aimed,
    Carried,
    Consumable,
    ShopPurchase,
}

/// 一条形状记录：code 分派键 → 形状。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct CodeShape {
    pub code: DefId,
    pub shape: ItemDispatchShape,
}

/// 道具分发形状静态表（按 code 字面量稳定序、无重复）。
pub const ITEM_DISPATCH_SHAPES: &[CodeShape] = &[
    CodeShape {
        code: code_id("AAns"),
        shape: ItemDispatchShape::Instant,
    },
    CodeShape {
        code: code_id("ACbf"),
        shape: ItemDispatchShape::Aimed,
    },
    CodeShape {
        code: code_id("ANbf"),
        shape: ItemDispatchShape::Carried,
    },
    CodeShape {
        code: code_id("AOsh"),
        shape: ItemDispatchShape::Consumable,
    },
    CodeShape {
        code: code_id("AUcs"),
        shape: ItemDispatchShape::ShopPurchase,
    },
];

/// 精确查表：缺表显式回落。
pub fn item_dispatch_shape(code: DefId) -> Option<ItemDispatchShape> {
    ITEM_DISPATCH_SHAPES
        .iter()
        .find(|r| r.code == code)
        .map(|r| r.shape)
}

#[cfg(test)]
#[path = "ability_item_shop_rules_tests.rs"]
mod tests;
