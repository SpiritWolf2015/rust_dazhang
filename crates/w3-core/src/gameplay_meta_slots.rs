//! C10：`useSpecific` 槽位规格的定义层构造与哈希（从 `gameplay.rs` 外置以守单文件代码预算）。
//!
//! 本模块是 `gameplay` 的子模块，可访问 [`FrozenDefinitions`] 的私有字段；
//! 只做定义层内容身份，不触碰每帧权威运行态（ADR 0002 / ADR 0004）。

use std::collections::BTreeMap;

use crate::gameplay::{DefId, FrozenDefinitions};
use crate::state_hash::StateHasher;

impl FrozenDefinitions {
    /// C10 纯新增构造路径：注入 `useSpecific` 派生的 Data 槽位规格，
    /// 重算内容哈希。缺源表不调用本 builder，空表时 `compute_defs_hash`
    /// 不追加字节、既有行为逐字节不变（ADR 0004）。
    pub fn with_ability_meta_slots(mut self, slots: BTreeMap<(DefId, u8), u64>) -> Self {
        self.ability_meta_slots = slots;
        self.hash = crate::gameplay::compute_defs_hash(&self);
        self
    }

    /// C10：某语义码是否声明了指定 Data 槽位（只读）。
    pub fn has_meta_slot(&self, code: DefId, slot: u8) -> bool {
        self.ability_meta_slots.contains_key(&(code, slot))
    }

    /// C10 槽位规格（只读，稳定 `(DefId, u8)` 键序）。
    pub fn ability_meta_slots(&self) -> &BTreeMap<(DefId, u8), u64> {
        &self.ability_meta_slots
    }
}

/// 定义哈希尾部两段（C3 行为组合 + C10 `useSpecific` 槽位规格）。
///
/// 两张表都只在非空时追加编码段、空表路径逐字节不变；注入态变化即改变
/// 内容身份（ADR 0004），联机两端不一致显式拒绝。字节顺序与外置前一致。
pub fn hash_defs_tail(
    hasher: &mut StateHasher,
    behaviors: &BTreeMap<DefId, u64>,
    slots: &BTreeMap<(DefId, u8), u64>,
) {
    if !behaviors.is_empty() {
        hasher.write_u64(behaviors.len() as u64);
        for (&semantic_code, &mask) in behaviors {
            hasher.write_u32(semantic_code);
            hasher.write_u64(mask);
        }
    }
    if slots.is_empty() {
        return;
    }
    hasher.write_u64(slots.len() as u64);
    for (&(code, slot), &tag) in slots {
        hasher.write_u32(code);
        hasher.write_u8(slot);
        hasher.write_u64(tag);
    }
}
