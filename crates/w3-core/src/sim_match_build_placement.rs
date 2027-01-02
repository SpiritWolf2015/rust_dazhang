//! v31 建筑放置 / 施工进度的唯一权威结算点（`sim_match` 子模块）。
//!
//! 外置以守 `sim_match_world.rs` / `sim_match_items_faction.rs` 的单文件
//! 代码预算；所有方法都在 `impl RtsMatch` 上，字段私有性不变。
//! 施工推进挂在既有 `advance_gameplay_timers` 阶段 8 末尾，**不新增帧阶段、
//! 不新增随机流、不改命令排序键**（ADR 0002 §2-4）。格坐标判定纯整数：
//! 地形可走 / 动态占地 / 施工中占位 / 已完工占地 / 既有建筑实体四道门，
//! 不满足显式拒单并登记既有 `placement_rejections` 计数，MUST NOT 静默放行。

use super::*;
use crate::building_placement::BuildingPlacement;

/// 无命令坐标时从生产者邻域挑选目标格的固定整数偏移（合成原创编译期常量）。
/// 顺序冻结、不消费 RNG、不依赖 `HashMap` 迭代序；首个可放置格胜出。
const PLACEMENT_OFFSETS: [(i32, i32); 9] = [
    (2, 0),
    (0, 2),
    (-2, 0),
    (0, -2),
    (2, 2),
    (-2, 2),
    (2, -2),
    (-2, -2),
    (0, 0),
];

impl RtsMatch {
    /// 登记一次放置拒单计数（沿用 `placement_rejections` 先例，已进四处同步）。
    fn reject_building_placement(&mut self, unit_def: DefId) {
        let entry = self
            .gameplay
            .neutral_buildings
            .placement_rejections
            .entry(unit_def)
            .or_insert(0);
        *entry = entry.saturating_add(1);
    }

    /// 纯整数格可放置性：地形可走、无动态占地、无施工占位、无已完工占地、
    /// 无既有建筑实体占格。全部输入来自权威状态，无墙钟 / 无浮点。
    pub(super) fn placement_cell_free(&self, cell_x: i32, cell_y: i32) -> bool {
        let cell = GridCell::new(cell_x, cell_y);
        if !self.world.is_walkable(cell) {
            return false;
        }
        if self.obstacles.values().any(|area| area.contains(cell)) {
            return false;
        }
        let placements = &self.gameplay.building_placements;
        if placements.occupied_cells.contains(&(cell_x, cell_y))
            || placements.active.contains_key(&(cell_x, cell_y))
        {
            return false;
        }
        // 既有建筑实体按稳定 `EntityId` 顺序查定义层建筑分类；分类只取
        // `FactionUnitRole.is_building`，MUST NOT 用名字 / rawcode 白名单（R1.2）。
        for unit in self.units.values() {
            if !unit.alive {
                continue;
            }
            let is_building = self
                .defs
                .faction_unit_roles()
                .get(&unit.def_id)
                .is_some_and(|role| role.is_building);
            if !is_building {
                continue;
            }
            let at = self.world.world_to_cell(unit.x, unit.y);
            if at.x == cell_x && at.y == cell_y {
                return false;
            }
        }
        true
    }

    /// 无命令坐标（`Train { is_building: true }` 与旧快照生产队列）时，
    /// 从生产者所在格的固定整数邻域按冻结顺序挑首个可放置格。
    pub(super) fn choose_building_cell(&self, producer: EntityId) -> Option<(i32, i32)> {
        let base = self
            .units
            .get(&producer)
            .map(|unit| self.world.world_to_cell(unit.x, unit.y))
            .unwrap_or_else(|| GridCell::new(0, 0));
        for &(dx, dy) in &PLACEMENT_OFFSETS {
            let cell_x = base.x.saturating_add(dx);
            let cell_y = base.y.saturating_add(dy);
            if self.placement_cell_free(cell_x, cell_y) {
                return Some((cell_x, cell_y));
            }
        }
        None
    }

    /// 把一处已选定的目标格登记为施工占位（剩余整数帧由冻结真值推导）。
    fn register_building_placement(
        &mut self,
        worker: EntityId,
        owner: u8,
        unit_def: DefId,
        cell_x: i32,
        cell_y: i32,
        remaining_frames: u64,
    ) {
        self.gameplay.building_placements.active.insert(
            (cell_x, cell_y),
            BuildingPlacement {
                unit_def,
                worker,
                owner,
                cell_x,
                cell_y,
                remaining_frames: remaining_frames.max(1),
            },
        );
    }

    /// `Build` 命令的唯一事务入口：冻结真值推导 → 全量校验 → 精确扣费 →
    /// 登记施工占位。任一门不通过显式拒单并登记计数，**不产生部分写入**。
    pub(super) fn start_building_placement(
        &mut self,
        worker: EntityId,
        unit_def: DefId,
        cell_x: i32,
        cell_y: i32,
        player: u8,
    ) {
        // R1：可行动性（存活 / 归属）沿用既有 `is_actionable` 中性放行。
        if !self.is_actionable(worker, player) {
            self.reject_building_placement(unit_def);
            return;
        }
        // ① 造价 / 人口真值：未登记 `DefId` 显式拒单，不回落伪造常量（ADR 0004）。
        let Some(cost) = self.defs.unit_cost(unit_def) else {
            self.reject_building_placement(unit_def);
            return;
        };
        let frames = self
            .defs
            .units()
            .get(&unit_def)
            .map(|def| u64::from(def.train_frames))
            .unwrap_or(1);
        // ② 生产者能力：`Build` 是工人 `Builds=` 建造菜单，只查
        // `build_options` / `can_build`；该表为空时按既有 `is_actionable`
        // 中性放行，非空才做数据驱动判定（不伪造真值）。`Trains=` 训练表
        // 由 `Train` 路径消费，两表 MUST NOT 混用查表入口（ADR 0004 / R1.2）。
        // 显式拒单计数沿用 `placement_rejections`；①③④ 门不变。
        let producer_def = self.units.get(&worker).map(|unit| unit.def_id).unwrap_or(0);
        if !self.defs.build_options().is_empty() && !self.defs.can_build(producer_def, unit_def) {
            self.reject_building_placement(unit_def);
            return;
        }
        // ③ 目标格可放置（纯整数格判定）。
        if !self.placement_cell_free(cell_x, cell_y) {
            self.reject_building_placement(unit_def);
            return;
        }
        // ④ 费用 / 人口：先校验再扣费，绝不半初始化权威经济。
        // 人口真值缺列（`supply_cap <= 0`）时与 `enqueue_production` /
        // `BuildBudget::can_afford` 同口径显式中性放行，注入 `fmade`
        // 真值使 `supply_cap > 0` 后严格检查（ADR 0004 `[待核]` 缺口），
        // 不冻结编译期常量；资源门 / 扣费 / 施工格一字不动。
        let economy = self.gameplay.players.entry(player).or_default();
        let supply_gate = economy.supply_cap > 0
            && economy.supply_used.saturating_add(cost.food_used.max(0)) > economy.supply_cap;
        if economy.gold < cost.gold_cost.max(0)
            || economy.lumber < cost.lumber_cost.max(0)
            || supply_gate
        {
            self.reject_building_placement(unit_def);
            return;
        }
        economy.gold = economy.gold.saturating_sub(cost.gold_cost.max(0));
        economy.lumber = economy.lumber.saturating_sub(cost.lumber_cost.max(0));
        self.register_building_placement(worker, player, unit_def, cell_x, cell_y, frames);
    }

    /// 施工完成（或旧快照生产队列的建筑产物）：选格并把该格登记为已占用。
    pub(super) fn complete_building_cell(
        &mut self,
        producer: EntityId,
        unit_def: DefId,
    ) -> Option<(i32, i32)> {
        let Some(cell) = self.choose_building_cell(producer) else {
            self.reject_building_placement(unit_def);
            return None;
        };
        self.gameplay
            .building_placements
            .occupied_cells
            .insert(cell);
        Some(cell)
    }

    /// 每帧递减施工剩余整数帧；完工项按稳定 `(x, y)` 键序统一提交，
    /// 建筑实体生成在**指定格坐标**而非生产者坐标。
    pub(super) fn advance_building_placements(&mut self) {
        let keys: Vec<(i32, i32)> = self
            .gameplay
            .building_placements
            .active
            .keys()
            .copied()
            .collect();
        let mut completed: Vec<BuildingPlacement> = Vec::new();
        for key in keys {
            let Some(placement) = self.gameplay.building_placements.active.get_mut(&key) else {
                continue;
            };
            placement.remaining_frames = placement.remaining_frames.saturating_sub(1);
            if placement.remaining_frames == 0 {
                completed.push(*placement);
                self.gameplay.building_placements.active.remove(&key);
            }
        }
        // 完工项按 `(worker, unit_def, cell)` 稳定键序统一提交：与
        // `EntityId` 稳定序口径一致，不依赖 `BTreeMap` 键之外的到达序，
        // 保证同帧多处完工生成的实体 ID 顺序可复现（ADR 0002 §3）。
        completed.sort_by_key(|placement| {
            (
                placement.worker,
                placement.unit_def,
                placement.cell_x,
                placement.cell_y,
            )
        });
        for placement in completed {
            self.finish_building_placement(placement);
        }
    }

    /// 单处施工完工：占用格登记 + 按冻结定义生成建筑实体于格中心。
    fn finish_building_placement(&mut self, placement: BuildingPlacement) {
        let cell = (placement.cell_x, placement.cell_y);
        self.gameplay
            .building_placements
            .occupied_cells
            .insert(cell);
        let (x, y) = self.world.cell_center(GridCell::new(cell.0, cell.1));
        self.spawn_produced_unit(placement.owner, placement.unit_def, x, y, true);
    }

    /// 生产 / 施工产物落地的唯一整数路径（冻结定义 + Q47.16 格中心坐标）。
    pub(super) fn spawn_produced_unit(
        &mut self,
        owner: u8,
        unit_def: DefId,
        x: SimFixed,
        y: SimFixed,
        is_building: bool,
    ) {
        let Some(def) = self.defs.units().get(&unit_def).copied() else {
            return;
        };
        let id = self.entities.spawn();
        let mut unit = UnitState::new(
            unit_def,
            x,
            y,
            owner,
            def.hp,
            SimFixed::from_raw(def.speed_raw),
            def.damage,
            SimFixed::from_raw(def.range_raw),
            0,
        );
        unit.gameplay.max_mana = def.mana;
        unit.gameplay.mana = def.mana;
        // 定义层英雄类别驱动：让英雄经既有 `Train` 生产路径诞生。
        if self.defs.is_hero(unit_def) {
            unit.gameplay.hero = Some(HeroState {
                level: HERO_SPAWN_LEVEL,
                xp: HERO_SPAWN_XP,
            });
            self.gameplay
                .abilities
                .hero_skill_points
                .insert(id, HERO_SPAWN_LEVEL.max(1));
        }
        self.insert_created_unit(id, unit);
        // 友方主城分类登记由定义层数据驱动（结论 7 / R1.2）。
        if self.defs.item_shop().is_town_hall_def(unit_def) {
            self.item_shop.town_halls.insert(id, unit_def);
        }
        let economy = self.gameplay.players.entry(owner).or_default();
        economy.produced = economy.produced.saturating_add(1);
        economy.supply_used = economy.supply_used.saturating_add(def.supply);
        if !is_building {
            economy.supply_cap = economy.supply_cap.saturating_add(def.supply);
        }
    }
}
