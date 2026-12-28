//! C26：权威波前逐帧消费点（`RtsMatch` 唯一状态所有者的子模块）。
//!
//! 独立成文件守 `check_code_budget.py` 单文件 2000 行 /
//! 单函数 200 行硬阈值；与既有每帧消费点同族，不改 `step()`
//! 阶段顺序、不新增帧阶段或独立随机源、不改既有消费点签名。

use super::*;

impl RtsMatch {
    /// C26：权威波前逐帧结算（30 Hz 整数帧步长 + 稳定 `EntityId` 序命中
    /// 去重 + 按到达序逐个消费剩余额度）。
    ///
    /// 等价于上游 projectile 循环（`world.ts:28814-28815`）里的
    /// `tickWaveProjectile` → `applySpellEffect` → 同一 handler 重入；
    /// `this.casting` 保存 / 恢复以 `WaveFrontRuntimeState.casting` 表达，
    /// `w.budget=ctx.wave.budget` 回写以 `front.budget` 就地递减表达，
    /// `travelled>=dist` 即 `removeProjectile` 以 `retain` 表达。预算
    /// 跨 body 累计、不跨波重置，耗尽后仍跑到 `dist` 仅伤害为 0。
    /// 伤害只写既有权威 `UnitState.hp`（封底 1），不改变 `Settlement`
    /// / `notify_creep_death` 单一死亡登记口径；缺表 / 未登记 code /
    /// 中性夹具 `fronts` 为空、逐字节回落 C25 链。
    pub(super) fn advance_wave_fronts(&mut self) {
        let ids: Vec<u32> = self.wave_fronts.fronts.keys().copied().collect();
        if ids.is_empty() {
            return;
        }
        let units: Vec<(EntityId, i64, i64, bool)> = self
            .units
            .iter()
            .map(|(&id, unit)| (id, unit.x.raw(), unit.y.raw(), unit.alive))
            .collect();
        let wave_fronts = &mut self.wave_fronts;
        let saved = wave_fronts.casting;
        let mut damage: Vec<(EntityId, i64)> = Vec::new();
        for id in ids {
            let Some(front) = wave_fronts.fronts.get_mut(&id) else {
                continue;
            };
            let nested = wave_fronts.casting;
            wave_fronts.casting = Some(front.caster_id);
            front.casting_saved = nested.unwrap_or(0);
            damage.extend(front.consume_frame(&units));
            wave_fronts.casting = saved;
        }
        wave_fronts
            .fronts
            .retain(|_, front| front.travelled < front.dist);
        for (entity, dealt) in damage {
            if let Some(unit) = self.units.get_mut(&entity) {
                if unit.alive && dealt > 0 {
                    unit.hp = unit.hp.saturating_sub(dealt).max(1);
                }
            }
        }
    }
}
