//! 开局经济真值与 R3.2 三档维护费的冻结定义层段（全整数，运行时注入）。
//!
//! 对应 `docs/references/WC3-MELEE-RULES.md` R3.1 / R3.2：1.27a 原版实测
//! 开局黄金 500 / 木材 150，维护费三档 `UPKEEP_NONE / LOW / HIGH` 采金税率
//! 0% / 30% / 60%，阈值 fallback 三行 `(40,70)` / `(50,80)` / `(90,100)`
//! 按全局索引 `0..=2` 选行。本机导出表无 `StartingGold` / `StartingLumber`
//! 字段，故真值由装配层经本段注入 [`crate::gameplay::FrozenDefinitions`]，
//! 默认全 `None` 逐字节中性，MUST NOT 把经典数值冻结进
//! `PlayerEconomy::default()` 常量（ADR 0004）。
//!
//! 本段是**冻结定义层内容**，非空时才经 `compute_defs_hash` 末尾 `0xA6`
//! 独立段进入 `defs_hash` / `content_hash` 快照头；不新增每帧权威运行态
//! 字段，不改变帧阶段 / 命令排序键 / 随机流（ADR 0002 §6-8）。

use crate::melee_mechanisms::CombatConstants;
use crate::state_hash::StateHasher;

/// 定义哈希开局经济真值独立尾段的稳定 tag（追加在 `0xA5` 之后，空段不写字节）。
pub const DEFS_OPENING_ECONOMY_TAIL_TAG: u8 = 0xA6;

/// 开局经济与 R3.2 维护费的冻结定义层真值段。
///
/// 全部字段为可选整数：未注入（`None`）不追加定义哈希字节、不改变既有
/// 合成路径逐字节行为；注入值经 `compute_defs_hash` 进入 `defs_hash` /
/// `content_hash` 快照头，联机两端不一致按既有内容身份校验显式拒绝。
/// 首次建立玩家经济时由 `ensure_player_economy()` 把开局金木投影成帧零权威
/// `PlayerEconomy.gold` / `lumber`（覆盖静态预放与帧零 `Spawn` 两条路径）；
/// 维护费在唯一 `gather()` 入账路径按
/// 留存倍率一次性结算，不重复扣税。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct OpeningEconomyDef {
    /// 帧零开局黄金真值（R3.1）；`None` 表示未注入，保持既有中性初值。
    pub gold: Option<i64>,
    /// 帧零开局木材真值（R3.1）；`None` 表示未注入，保持既有中性初值。
    pub lumber: Option<i64>,
    /// R3.2 三档采金税率百分数 `[UPKEEP_NONE, UPKEEP_LOW, UPKEEP_HIGH]`
    /// （1.27a 为 `[0, 30, 60]`）；`None` 表示不启用新段，沿用既有
    /// `MeleeMechanismsConstants.combat.upkeep_percent` 路径。
    pub upkeep_tax_percent: Option<[i64; 3]>,
    /// R3.2 阈值 fallback 三行 `[(low, high); 3]`，按全局索引 `0..=2`
    /// 选行（1.27a 为 `[(40,70), (50,80), (90,100)]`）；与
    /// `upkeep_row_index` 同时注入才启用选行，否则回落既有标量阈值。
    pub upkeep_thresholds: Option<[(i64, i64); 3]>,
    /// 全局阈值行索引 `0..=2`；`None` 或越界时回落既有标量阈值。
    pub upkeep_row_index: Option<i64>,
}

impl OpeningEconomyDef {
    /// 全字段未注入（空段不追加定义哈希字节）。
    pub fn is_empty(&self) -> bool {
        self.gold.is_none()
            && self.lumber.is_none()
            && self.upkeep_tax_percent.is_none()
            && self.upkeep_thresholds.is_none()
            && self.upkeep_row_index.is_none()
    }

    /// 按全局行索引解析 R3.2 生效的低 / 高维护费人口阈值。
    ///
    /// 未同时注入三行与合法 `0..=2` 索引时回落既有
    /// [`CombatConstants::effective_upkeep_thresholds`]（默认中性）。
    pub fn effective_thresholds(&self, combat: &CombatConstants) -> (i64, i64) {
        match (self.upkeep_thresholds, self.upkeep_row_index) {
            (Some(rows), Some(index)) if (0..=2).contains(&index) => rows[index as usize],
            _ => combat.effective_upkeep_thresholds(),
        }
    }

    /// R3.2 采金留存倍率百分数（`100 - 税率`，高维护费优先）。
    ///
    /// 未注入 `upkeep_tax_percent` 时显式返回 `None`，让调用方回落既有
    /// 维护费路径，保证同一入账路径只结算一次，不重复扣税。
    pub fn upkeep_gold_percent(&self, supply_used: i64, combat: &CombatConstants) -> Option<i64> {
        let taxes = self.upkeep_tax_percent?;
        let (low, high) = self.effective_thresholds(combat);
        let tax = if supply_used >= high {
            taxes[2]
        } else if supply_used >= low {
            taxes[1]
        } else {
            taxes[0]
        };
        Some(100 - tax.clamp(0, 100))
    }

    /// 显式小端编码进定义哈希 `0xA6` 尾段；只在非空时调用。
    ///
    /// 每个可选项先写 `0/1` 存在标记，区别 `None` 与 `Some(0)`，
    /// 避免可构造的内容哈希碰撞（ADR 0002 §6）。
    pub fn hash(&self, hasher: &mut StateHasher) {
        hasher.write_u8(DEFS_OPENING_ECONOMY_TAIL_TAG);
        hasher.write_u8(u8::from(self.gold.is_some()));
        if let Some(gold) = self.gold {
            hasher.write_i64(gold);
        }
        hasher.write_u8(u8::from(self.lumber.is_some()));
        if let Some(lumber) = self.lumber {
            hasher.write_i64(lumber);
        }
        hasher.write_u8(u8::from(self.upkeep_tax_percent.is_some()));
        if let Some(taxes) = self.upkeep_tax_percent {
            for tax in taxes {
                hasher.write_i64(tax);
            }
        }
        hasher.write_u8(u8::from(self.upkeep_thresholds.is_some()));
        if let Some(rows) = self.upkeep_thresholds {
            for (low, high) in rows {
                hasher.write_i64(low);
                hasher.write_i64(high);
            }
        }
        hasher.write_u8(u8::from(self.upkeep_row_index.is_some()));
        if let Some(index) = self.upkeep_row_index {
            hasher.write_i64(index);
        }
    }
}

/// 定义哈希开局经济尾段入口：仅在非空时于字节链末尾追加 `0xA6` 段，
/// 空段一个字节都不追加，既有 `0xA1`–`0xA5` 编码与 golden hash 逐字节不变。
pub fn hash_defs_opening_tail(hasher: &mut StateHasher, opening: Option<OpeningEconomyDef>) {
    if let Some(opening) = opening {
        if !opening.is_empty() {
            opening.hash(hasher);
        }
    }
}
