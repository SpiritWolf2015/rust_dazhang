//! 实体标识。ID 为正整数，在同一对局内唯一且绝不复用。
//! `BTreeSet` 保证迭代按稳定 ID 顺序，供状态哈希使用。

use std::collections::BTreeSet;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct EntityId(u64);

impl EntityId {
    /// 0 保留为"无实体"。
    pub const NONE: Self = Self(0);

    pub fn new(value: u64) -> Option<Self> {
        if value == 0 { None } else { Some(Self(value)) }
    }

    pub const fn value(self) -> u64 {
        self.0
    }
}

/// 权威实体标识集合（widget 层的「标识」部分）。
///
/// 字段分层（W/CWidget → CUnit → CPlayer 语义的 clean-room 承接）：
/// - widget 层：标识 / 位置 / 生命 —— 标识由本集合以 `BTreeSet` 稳定序持有，
///   位置与生命由 `RtsMatch` 的私有 `UnitState` 权威持有；
/// - unit 层：类型 / 朝向 / 法力 / 防御·回复 / 能力列表 / 订单队列 /
///   当前行为 / 冷却 / 死亡帧 / buff 表 —— 见 `UnitGameplayState` / `Order`；
/// - player 层：种族 / 起点 / gold / lumber / foodCap / 科技 / 英雄 /
///   handicap —— 见 `PlayerEconomy` / `FrozenDefinitions` 角色查表。
/// 三层 owned 只读投影由 `gameplay_architecture::LayeredView` 提供，
/// 表现层与数据注入层 MUST NOT 反写权威状态（ADR 0002 §5）。
#[derive(Clone, Debug, Default)]
pub struct EntityStore {
    next_id: u64,
    alive: BTreeSet<EntityId>,
}

impl EntityStore {
    pub fn new() -> Self {
        Self {
            next_id: 1,
            alive: BTreeSet::new(),
        }
    }

    pub fn spawn(&mut self) -> EntityId {
        let id = EntityId(self.next_id);
        self.next_id += 1;
        self.alive.insert(id);
        id
    }

    pub fn despawn(&mut self, id: EntityId) -> bool {
        self.alive.remove(&id)
    }

    pub fn contains(&self, id: EntityId) -> bool {
        self.alive.contains(&id)
    }

    pub fn len(&self) -> usize {
        self.alive.len()
    }

    pub fn is_empty(&self) -> bool {
        self.alive.is_empty()
    }

    /// 稳定 ID 顺序，绝不使用哈希容器的迭代顺序。
    pub fn iter(&self) -> impl Iterator<Item = EntityId> + '_ {
        self.alive.iter().copied()
    }

    /// widget 层标识的 owned 只读投影，按稳定 `EntityId` 顺序（R1.4）。
    ///
    /// 位置 / 生命 / 朝向等更高层字段由唯一所有者持有，不在此集合；
    /// 返回 owned 拷贝，修改它不影响模拟（ADR 0002 §5）。
    pub fn stable_widget_ids(&self) -> Vec<EntityId> {
        self.alive.iter().copied().collect()
    }

    pub fn next_id(&self) -> u64 {
        self.next_id
    }

    /// 仅供快照恢复使用。
    pub(crate) fn restore(next_id: u64, ids: &[u64]) -> Self {
        let mut alive = BTreeSet::new();
        for &value in ids {
            if let Some(id) = EntityId::new(value) {
                alive.insert(id);
            }
        }
        Self { next_id, alive }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zero_is_reserved() {
        assert_eq!(EntityId::NONE, EntityId(0));
        assert_eq!(EntityId::new(0), None);
    }

    #[test]
    fn ids_are_never_reused() {
        let mut store = EntityStore::new();
        let a = store.spawn();
        let b = store.spawn();
        assert_eq!(a.value(), 1);
        assert_eq!(b.value(), 2);
        assert!(store.despawn(a));
        let c = store.spawn();
        assert_eq!(c.value(), 3);
        assert_ne!(a, c);
        assert_eq!(store.next_id(), 4);
    }

    #[test]
    fn iteration_is_in_stable_id_order() {
        let mut store = EntityStore::new();
        let a = store.spawn();
        let b = store.spawn();
        let c = store.spawn();
        let ids: Vec<_> = store.iter().collect();
        assert_eq!(ids, vec![a, b, c]);
        assert_eq!(ids, vec![EntityId(1), EntityId(2), EntityId(3)]);
    }
}
