//! 开局玩家经济人口初值的唯一投影点（`sim_match` 子模块）。
//!
//! 与 `item_shop.initialize_stock` / `neutral_buildings.initialize_from_definitions`
//! / `faction_mechanics.day_night`（R10.2 开局相位）同精神：把定义层冻结
//! 真值投影成权威运行态初值。真值由运行时本机合法导出表
//! （`UnitBalance.fmade` / `fused` → `UnitCostDef.food_made` /
//! `food_used`）注入，数值 `[待核]`、MUST NOT 冻结进编译期常量、不按
//! 名字 / rawcode / `DefId` 数值白名单（ADR 0001 / 0004 / R1.2 / R3.2）。
//!
//! 只在 `create_with_definitions()` 创建路径、`derive_static_placements()`
//! 之后调用一次：静态预放实体不经 `spawn_produced_unit`，其人口真值此前
//! 从未计入 `PlayerEconomy.supply_cap` / `supply_used`，导致占 1 人口的
//! 英雄训练与 `enqueue_production` 被人口门拒单。v34 起同一投影点还把
//! `OpeningEconomyDef` 的开局金木真值投影成帧零 `PlayerEconomy.gold` /
//! `lumber`（R3.1，1.27a 为 500 金 / 150 木，由装配层注入、不冻结进
//! `PlayerEconomy::default()`，ADR 0004）。本投影不新增权威状态字段
//! （四字段已在 `PlayerEconomy` 并进状态哈希 / 快照 / 恢复 /
//! `first_difference()` 四处同步）；无真值段 / 无 `unit_costs` / 静态摆放
//! 表为空时逐字节中性。

use super::*;

impl RtsMatch {
    /// 由冻结定义层人口真值投影开局玩家经济人口初值（仅创建路径调用一次）。
    ///
    /// 按 `self.units` 的 `BTreeMap` 键序即稳定 `EntityId` 升序遍历，只取
    /// `alive && owner > 0` 的静态预放实体；每个实体按 `unit.def_id` 查
    /// `self.defs.unit_cost`，未登记 / 中立槽显式跳过，不回落伪造常量。
    /// 把 `food_made.max(0)` 饱和累加到 `players[owner].supply_cap`、
    /// `food_used.max(0)` 饱和累加到 `players[owner].supply_used`；全为
    /// `i64` 饱和整数运算与 `BTreeMap` 稳定序，无浮点 / 墙钟 / RNG /
    /// 命令队列写入 / 历史事件 / 帧阶段变更。
    ///
    /// 与运行时 `spawn_produced_unit` 的完工建筑 `supply_cap += def.supply`
    /// 不叠加双份：静态预放实体经 `derive_static_placements` →
    /// `insert_created_unit` 落地，从不走生产产物路径；本投影只在创建时
    /// 按这批实体计一次，之后每帧不重算，新完工 / 新建单位仍由既有生产
    /// 路径单独增量计入。`static_placements().is_empty()` 的旧出生命令
    /// 路径不在本函数内，保持既有行为逐字节不变。
    pub(super) fn initialize_player_economy(&mut self) {
        let opening = self.defs.opening_economy();
        // 开局金木按稳定 `EntityId` 序对每个活跃非中立席位只投影一次，
        // 不随玩家名下单位个数重复累加；`None` 时本段零副作用。
        let mut funded = BTreeSet::new();
        for unit in self.units.values() {
            if !unit.alive || unit.owner == 0 {
                continue;
            }
            if let Some(opening) = opening {
                if funded.insert(unit.owner) {
                    let economy = self.gameplay.players.entry(unit.owner).or_default();
                    if let Some(gold) = opening.gold {
                        economy.gold = gold;
                    }
                    if let Some(lumber) = opening.lumber {
                        economy.lumber = lumber;
                    }
                }
            }
            let Some(cost) = self.defs.unit_cost(unit.def_id) else {
                continue;
            };
            let economy = self.gameplay.players.entry(unit.owner).or_default();
            economy.supply_cap = economy.supply_cap.saturating_add(cost.food_made.max(0));
            economy.supply_used = economy.supply_used.saturating_add(cost.food_used.max(0));
        }
    }
}
