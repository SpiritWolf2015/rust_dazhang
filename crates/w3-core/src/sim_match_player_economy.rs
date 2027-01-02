//! 开局玩家经济人口初值与开局金木的唯一投影点（`sim_match` 子模块）。
//!
//! 与 `item_shop.initialize_stock` / `neutral_buildings.initialize_from_definitions`
//! / `faction_mechanics.day_night`（R10.2 开局相位）同精神：把定义层冻结
//! 真值投影成权威运行态初值。真值由运行时本机合法导出表
//! （`UnitBalance.fmade` / `fused` → `UnitCostDef.food_made` /
//! `food_used`）注入，数值 `[待核]`、MUST NOT 冻结进编译期常量、不按
//! 名字 / rawcode / `DefId` 数值白名单（ADR 0001 / 0004 / R1.2 / R3.2）。
//!
//! 首次为某席位建立 `PlayerEconomy` 时经 [`Self::ensure_player_economy`]
//! 一次性投影 `OpeningEconomyDef` 的金木真值（R3.1，1.27a 为 500 金 /
//! 150 木，由装配层注入、不冻结进 `PlayerEconomy::default()`，ADR 0004）；
//! 覆盖 `create_with_definitions()` 的静态预放路径与帧零 `Spawn` 命令执行
//! 路径（LAN 开局实体全部由 `Spawn` 创建，创建时 `self.units` 为空）。
//! 同一席位后续训练 / 完工 `Spawn` 不再重复发放金木；人口真值按已落地
//! 实体各投影一次，不与 `spawn_produced_unit` 的生产增量叠加。本投影不新增
//! 权威状态字段（四字段已在 `PlayerEconomy` 并进状态哈希 / 快照 / 恢复 /
//! `first_difference()` 四处同步）；无真值段 / 无 `unit_costs` 时逐字节中性。

use super::*;
use crate::PlayerEconomy;

impl RtsMatch {
    /// 首次为指定玩家建立 `PlayerEconomy` 的唯一入口。
    ///
    /// 仅在条目尚未存在时按 `defs.opening_economy()` 投影一次开局金木真值；
    /// 条目已存在则原样返回可变引用，绝不二次发放。全为整数与 `BTreeMap`
    /// 稳定键序，无浮点 / 墙钟 / RNG / 命令队列写入 / 历史事件（ADR 0002）。
    pub(super) fn ensure_player_economy(&mut self, player: u8) -> &mut PlayerEconomy {
        let opening = self.defs.opening_economy();
        self.gameplay.players.entry(player).or_insert_with(|| {
            let mut economy = PlayerEconomy::default();
            if let Some(opening) = opening {
                if let Some(gold) = opening.gold {
                    economy.gold = gold;
                }
                if let Some(lumber) = opening.lumber {
                    economy.lumber = lumber;
                }
            }
            economy
        })
    }

    /// 由冻结 `unit_cost` 把单个已落地实体的人口真值投影进归属玩家经济。
    ///
    /// 按 `def_id` 查 `unit_cost`，未登记 / 中立槽 / 两项人口真值均非正时
    /// 显式跳过，不回落伪造常量；`food_made.max(0)` 饱和累加到
    /// `supply_cap`、`food_used.max(0)` 饱和累加到 `supply_used`。同一实体
    /// 只调用一次，静态预放与 `Spawn` 共用本入口，生产产物走
    /// `spawn_produced_unit` 的 `UnitDef.supply` 独立增量，绝不双计。
    pub(super) fn project_unit_supply(&mut self, entity: EntityId) {
        let Some((owner, def_id)) = self
            .units
            .get(&entity)
            .map(|unit| (unit.owner, unit.def_id))
        else {
            return;
        };
        if owner == 0 {
            return;
        }
        let Some(cost) = self.defs.unit_cost(def_id) else {
            return;
        };
        if cost.food_made <= 0 && cost.food_used <= 0 {
            return;
        }
        let economy = self.ensure_player_economy(owner);
        economy.supply_cap = economy.supply_cap.saturating_add(cost.food_made.max(0));
        economy.supply_used = economy.supply_used.saturating_add(cost.food_used.max(0));
    }

    /// `CommandKind::Spawn` 落地后的权威经济投影（首次建槽 + 人口真值）。
    ///
    /// 与静态预放创建路径共用同一投影：即便 `unit_costs` 缺表，只要注入了
    /// `opening_economy` 且该席位尚无经济条目，也经 `ensure_player_economy`
    /// 投影一次开局金木；两者均无真值时零副作用，逐字节保持旧中性基线。
    /// 中立槽 `owner == 0` 不建玩家经济（与静态预放口径一致）。
    pub(super) fn project_spawned_unit_economy(&mut self, entity: EntityId, owner: u8) {
        if owner == 0 {
            return;
        }
        if self.defs.opening_economy().is_some() {
            let _ = self.ensure_player_economy(owner);
        }
        self.project_unit_supply(entity);
    }

    /// 由冻结定义层人口真值投影静态预放实体的开局玩家经济人口初值
    /// （仅创建路径调用一次）。
    ///
    /// 按 `self.units` 的 `BTreeMap` 键序即稳定 `EntityId` 升序遍历，只取
    /// `alive && owner > 0` 的静态预放实体；每个实体按 `unit.def_id` 查
    /// `self.defs.unit_cost`，未登记 / 中立槽显式跳过，不回落伪造常量。
    /// 开局金木由 `ensure_player_economy` 在首次建槽时投影一次，人口真值
    /// 由 `project_unit_supply` 逐实体累加一次；全为 `i64` 饱和整数运算与
    /// `BTreeMap` 稳定序，无浮点 / 墙钟 / RNG / 命令队列写入 / 历史事件 /
    /// 帧阶段变更。与运行时 `spawn_produced_unit` 不叠加双份：静态预放实体
    /// 经 `derive_static_placements` → `insert_created_unit` 落地，从不走
    /// 生产产物路径；`static_placements().is_empty()` 的旧出生命令路径则由
    /// `project_spawned_unit_economy` 承接（ADR 0001 / 0002 / 0004 / R3.2）。
    pub(super) fn initialize_player_economy(&mut self) {
        let opening = self.defs.opening_economy();
        let mut funded = BTreeSet::new();
        let ids: Vec<EntityId> = self.units.keys().copied().collect();
        for id in ids {
            let Some(unit) = self.units.get(&id) else {
                continue;
            };
            if !unit.alive || unit.owner == 0 {
                continue;
            }
            if opening.is_some() && funded.insert(unit.owner) {
                let _ = self.ensure_player_economy(unit.owner);
            }
            self.project_unit_supply(id);
        }
    }
}
