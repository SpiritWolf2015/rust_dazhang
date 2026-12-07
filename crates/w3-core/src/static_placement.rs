//! 静态摆放的内容身份派生（p26 / D1 / ADR 0002 §6-8 / ADR 0004）。
//!
//! 联机两端在 `RtsMatch` 创建时由同一组冻结输入本地派生静态摆放实体：
//! `defs_hash` / `content_hash` / seed / 冻结静态世界身份，以及冻结定义层
//! 的静态摆放登记表（按稳定索引顺序）。派生输入全是整数与稳定顺序，不含
//! 墙钟、宿主 locale、文件系统遍历顺序或本机绝对路径，也不含 `f32` / `f64`。
//! 静态摆放数值一律 `[待核]`、运行时由本机合法导出数据注入，MUST NOT 把
//! 本机导出的 `f64` 坐标或任何真实数值冻结进编译期常量表 / 权威定义
//! （ADR 0001 / 0004）。
//!
//! 派生实体经既有 `UnitState` 创建路径落地，因此 `entities` / `hash_unit`
//! / `PositionRecord` / `first_difference()` 的既有四处同步天然覆盖；本模块
//! 自身的 `StaticPlacementDerivation` 是额外新增的权威派生状态，MUST 同时
//! 进入 `compute_state_hash()`、由 `SNAPSHOT_VERSION`（19）定义的快照、
//! `restore_snapshot()` 与 `first_difference()`。

use std::collections::BTreeMap;

use crate::gameplay::DefId;
use crate::state_hash::StateHasher;

/// 派生身份编码标签（合成原创整数常量，非原版数值、不入库）。
pub const STATIC_PLACEMENT_SCHEMA: u64 = 0x7374_6174_6963_5f31;

/// 单个静态摆放在冻结定义层的登记（纯整数、按索引稳定排序）。
///
/// `def_id` 查冻结单位定义取得生命 / 法力 / 速度 / 伤害 / 射程；`owner`
/// 由 `UnitState::new` 投影成权威归属并同时确立存活；`(cell_x, cell_y)`
/// 是相对冻结静态世界的格坐标，经 `StaticWorld::cell_center` 换算成
/// Q47.16 整数世界坐标，MUST NOT 携带本机导出的 `f64` 坐标（ADR 0004）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct StaticPlacement {
    pub def_id: DefId,
    pub owner: u8,
    pub cell_x: i32,
    pub cell_y: i32,
}

/// 定义层哈希：静态摆放表按稳定索引顺序显式小端编码。
///
/// 只在非空表时追加本编码段；空表时 `compute_defs_hash` 的字节链一字不动，
/// 既有 `defs_hash` / `content_hash` 逐字节不变。注入变化即改变定义哈希
/// 并进入快照头部，联机两端定义不一致由既有内容身份校验显式拒绝。
pub fn hash_static_placements(hasher: &mut StateHasher, table: &BTreeMap<u32, StaticPlacement>) {
    hasher.write_u64(STATIC_PLACEMENT_SCHEMA);
    hasher.write_u64(table.len() as u64);
    for (&index, placement) in table {
        hasher.write_u32(index);
        hasher.write_u32(placement.def_id);
        hasher.write_u8(placement.owner);
        hasher.write_i64(placement.cell_x as i64);
        hasher.write_i64(placement.cell_y as i64);
    }
}

/// 派生身份：对冻结输入作 FNV-1a 显式小端编码，不含任何宿主侧输入。
///
/// 四个输入分别绑定冻结定义内容、对局内容身份、seed 与静态地图身份；
/// 只改其中一个身份字段即得到不同派生身份，恢复时按
/// `SnapshotError::DerivedPlacementMismatch` 在帧 0 前显式拒绝。
pub fn static_placement_identity(
    defs_hash: u64,
    content_hash: u64,
    seed: u64,
    world_identity: u64,
) -> u64 {
    let mut hasher = StateHasher::new();
    hasher.write_u64(STATIC_PLACEMENT_SCHEMA);
    hasher.write_u64(defs_hash);
    hasher.write_u64(content_hash);
    hasher.write_u64(seed);
    hasher.write_u64(world_identity);
    hasher.finish()
}

/// 静态摆放派生的权威状态（v19 新增，四处同步见模块级说明）。
///
/// `identity` 绑定冻结身份；`entity_ids` 是派生实体经 `EntityStore::spawn`
/// 依次分配的稳定生成顺序（创建路径先于任何帧 0 命令，故为 1..=N），
/// 供诊断、哈希、快照与恢复核对，不重复派生、不静默回退为默认静态世界。
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct StaticPlacementDerivation {
    pub identity: u64,
    pub entity_ids: Vec<u64>,
}

impl StaticPlacementDerivation {
    /// 由冻结输入与静态摆放条目数重建期望派生状态（纯函数，恢复时复核）。
    pub fn expected(
        defs_hash: u64,
        content_hash: u64,
        seed: u64,
        world_identity: u64,
        count: usize,
    ) -> Self {
        Self {
            identity: static_placement_identity(defs_hash, content_hash, seed, world_identity),
            entity_ids: (1..=count as u64).collect(),
        }
    }

    /// 显式小端编码进同一条 FNV-1a 状态哈希链（追加段、不改既有字段编码）。
    pub fn hash(&self, hasher: &mut StateHasher) {
        hasher.write_u64(self.identity);
        hasher.write_u64(self.entity_ids.len() as u64);
        for &id in &self.entity_ids {
            hasher.write_u64(id);
        }
    }

    /// 按同一稳定顺序返回首个差异字段名（独立诊断名，漏接字段 MUST 验红）。
    pub fn first_difference(&self, other: &Self) -> Option<&'static str> {
        if self.identity != other.identity {
            return Some("static_placement_identity");
        }
        if self.entity_ids != other.entity_ids {
            return Some("static_placement_entities");
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_identity_field_changes_the_derivation() {
        let base = static_placement_identity(11, 22, 33, 44);
        assert_ne!(base, static_placement_identity(12, 22, 33, 44));
        assert_ne!(base, static_placement_identity(11, 23, 33, 44));
        assert_ne!(base, static_placement_identity(11, 22, 34, 44));
        assert_ne!(base, static_placement_identity(11, 22, 33, 45));
        assert_eq!(base, static_placement_identity(11, 22, 33, 44));
    }

    #[test]
    fn encoding_and_diagnosis_cover_both_fields() {
        let a = StaticPlacementDerivation::expected(1, 2, 3, 4, 2);
        let mut variant_identity = a.clone();
        variant_identity.identity ^= 1;
        let mut variant_entities = a.clone();
        variant_entities.entity_ids.pop();

        let hash = |state: &StaticPlacementDerivation| {
            let mut hasher = StateHasher::new();
            state.hash(&mut hasher);
            hasher.finish()
        };
        assert_ne!(hash(&a), hash(&variant_identity));
        assert_ne!(hash(&a), hash(&variant_entities));
        assert_eq!(
            a.first_difference(&variant_identity),
            Some("static_placement_identity")
        );
        assert_eq!(
            a.first_difference(&variant_entities),
            Some("static_placement_entities")
        );
        assert_eq!(a.entity_ids, vec![1, 2]);
    }
}
