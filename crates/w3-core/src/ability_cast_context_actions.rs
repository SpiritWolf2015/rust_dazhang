//! C24：最后 11 个固有盲区 code 的逐 code 分派形状与施法 `ctx` 权威态。
//!
//! 上游 `openwar3`（MIT，固定提交 `f66d2830`）`src/sim/spells.ts`
//! `SPELL_HANDLERS`（`:1696`）中 11 个 code 的 handler 均为
//! `(api, caster, def, rank, ctx) => api.xxx(...)` 单处运行时动作，
//! `CastContext`（`:721-723`）只有 `targetId` / `x` / `y` 三个字段。
//! C23 承接 14 个 `AURA_BUFFS` 光环后这 11 个 code 仍属固有盲区；
//! 本模块只承接**逐 code 分派形状**（动作种类 / 目标字段 / 主次数值槽 /
//! 早退判据形状）与**整数帧权威时效状态**，不承接上游
//! `api.rng()`（`:37`）/ `tick(dt)` 浮点秒制（`world.ts:25873`）/
//! `Math.hypot` 几何 / `emitEffect` 表现层 / `this.corpses` /
//! `ctx.wave` 预算重入（`:726-727`）/ `Infinity` 半径 /
//! `BuildJob.timeLeft` 浮点时长 / `dataOf(lvl,1,5)*dt` 浮点消化等深层
//! 语义（逐类如实登记为已知限制，不冒充 `R-x.y` 已实现）。
//!
//! 槽位真值（`d(lvl,i,def=0)` `:870-873` / `lv(def,rank)` `:5100-5102`
//! / `lvl.area`）运行时读玩家本机合法导出表注入、不冻结进编译期默认
//! 常量（ADR 0004）；派生沿用 `level.data[slot]` 与既有
//! `AbilitySemantic.value_slot` 口径。四字符 code 是引擎自研逻辑的
//! 分派键（Original code，ADR 0001 2026-12-26 复核记录），不是暴雪
//! 资产；五个参考项目只读、不复制 TS 源文件、不引依赖 / 子模块。
//!
//! 编译期静态表按 C9 先例不进 `compute_defs_hash` / 内容身份；权威
//! 运行态 `CastActionRuntimeState` 由 `WorldGameplayState` 持有，进
//! `compute_state_hash` / 由 `SNAPSHOT_VERSION` 定义的快照 /
//! `restore_snapshot` / `first_difference()` 四处同步（ADR 0002）。
//! 零 IO / 零 `f32`·`f64` / 零 `HashMap` / 零墙钟 / 零独立随机源，
//! 30 Hz 整数帧与 `SimFixed` Q47.16 / FNV-1a 状态哈希不受影响。

use std::collections::BTreeMap;

use crate::ability_semantics::code_id;
use crate::entity::EntityId;
use crate::gameplay::{AbilityLevelDef, DefId};
use crate::state_hash::StateHasher;

/// 11 类运行时动作的分派标志（引擎自研分派标志，不新增 `EffectKind` 码）。
///
/// `ACdv` / `Adev` 同指上游 `devourSpell`，故 11 code 对应 10 类动作。
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum CastContextActionKind {
    /// `devourSpell` → `api.devour`（`spells.ts:1491-1495`）。
    Devour,
    /// `api.setReplenishTarget`（`:3430`，`world.ts:24644`）。
    SetReplenishTarget,
    /// `api.unsummonBuilding`（`:3735-3739`，`world.ts:11322-11342`）。
    UnsummonBuilding,
    /// `api.dropHeldCorpses`（`:4090-4092`，`world.ts:24363-24374`）。
    DropHeldCorpses,
    /// `api.removeFromGame`（`:4692-4699`，`world.ts:24720`）。
    RemoveFromGame,
    /// `api.grabTree`（`:4741`，`world.ts:21190-21207`）。
    GrabTree,
    /// `api.sacrificeInto`（`:4843-4849`，`world.ts:7425-7438`）。
    SacrificeInto,
    /// `api.boardPilot`（`:4871-4874`，`world.ts:24745`）。
    BoardPilot,
    /// `api.dropPilots`（`:4876`，`world.ts:24746-24748`）。
    DropPilots,
    /// `api.fellTrees`（`:4948-4952`，`world.ts:24764`）。
    FellTrees,
}

/// 施法 `ctx` 目标字段形状（上游 `CastContext` 的三字段按动作取其一）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CastTargetField {
    /// `ctx.targetId`：实体目标，由既有 `AbilityTargetKind::Entity` 承接。
    TargetId,
    /// `ctx.x` / `ctx.y`：点 / 范围目标，由既有 `CastPoint` /
    /// `CastArea` / `CastDirection` 命令的 Q47.16 整数原始值承接。
    Point,
    /// 不需要 `ctx`（`Amed` / `Atdp` 为单表达式动作）。
    None,
}

/// 单条逐 code 分派形状：`code` 分派键 → 动作种类 / 目标字段 / 数值槽。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct CastContextAction {
    pub code: DefId,
    pub action: CastContextActionKind,
    pub target_field: CastTargetField,
    /// 上游 `d(lvl,i)` 主槽（多数 0，`Auns` 槽 0 为 ratio）。
    pub value_slot: u8,
    /// 双列次槽（`Auns` 槽 1 为 step），只登记形状、不派生金额。
    pub secondary_slot: u8,
    /// 上游 handler 的早退判据形状（只承接既有 `context.target` /
    /// `cast_targs_mask` 可表达形状，不引 `getUnit`·`hostile`·`lv`）。
    pub entity_guard: bool,
}

/// 11 条逐 code 分派形状（按 code 字面量升序、逐条唯一、全在 213 真 code
/// 白名单内）。逐条中文 `// [取舍]` 登记上游 handler 锚、目标字段与
/// 槽位依据；`SPELLAPI_PRIMITIVE_RULES` 244 条 / 188 code 与
/// `SpellApiAction` 37 变体不变，不新增 `EffectKind` 码与 proto 变体。
pub const CAST_CONTEXT_ACTIONS: &[CastContextAction] = &[
    // [取舍] `ACdv` 与 `Adev` 同指 `devourSpell`（`:2285` / `:2278`），
    // 用 `ctx.targetId`、零槽位、早退 `!t || t.building || t.isHero` 形状。
    CastContextAction {
        code: code_id("ACdv"),
        action: CastContextActionKind::Devour,
        target_field: CastTargetField::TargetId,
        value_slot: 0,
        secondary_slot: 0,
        entity_guard: true,
    },
    // [取舍] `Adev` 为 `devourSpell` 的科多兽侧 code（`:2278`），
    // 共享同一 helper、同一 `ctx.targetId` 形状，不另立动作种类。
    CastContextAction {
        code: code_id("Adev"),
        action: CastContextActionKind::Devour,
        target_field: CastTargetField::TargetId,
        value_slot: 0,
        secondary_slot: 0,
        entity_guard: true,
    },
    // [取舍] `AIdm` 用 `ctx.x` / `ctx.y` 与 `lvl.area > 0` 早退（`:4951`），
    // 主槽 0 只登记形状；`Infinity` 半径不借鉴。
    CastContextAction {
        code: code_id("AIdm"),
        action: CastContextActionKind::FellTrees,
        target_field: CastTargetField::Point,
        value_slot: 0,
        secondary_slot: 0,
        entity_guard: false,
    },
    // [取舍] `ANsl` 用 `ctx.targetId` 与 `lvl.summon` 类型早退（`:4696`），
    // `removeFromGame` 不走死亡路径。
    CastContextAction {
        code: code_id("ANsl"),
        action: CastContextActionKind::RemoveFromGame,
        target_field: CastTargetField::TargetId,
        value_slot: 0,
        secondary_slot: 0,
        entity_guard: true,
    },
    // [取舍] `Agra` 用 `ctx.x` / `ctx.y` 而非 `targetId`（`:4741`），
    // `warClub` 深层打击数属已知限制。
    CastContextAction {
        code: code_id("Agra"),
        action: CastContextActionKind::GrabTree,
        target_field: CastTargetField::Point,
        value_slot: 0,
        secondary_slot: 0,
        entity_guard: false,
    },
    // [取舍] `Ambt` 只写 `setReplenishTarget(caster, ctx.targetId)`（`:3430`），
    // `tickReplenish` 每帧恢复量属既有 `moon_wells` 机制、不重复登记。
    CastContextAction {
        code: code_id("Ambt"),
        action: CastContextActionKind::SetReplenishTarget,
        target_field: CastTargetField::TargetId,
        value_slot: 0,
        secondary_slot: 0,
        entity_guard: true,
    },
    // [取舍] `Amed` 无 `ctx` / `def` / `rank`（`:4090-4092`），
    // `dropHeldCorpses` 直接以施法者坐标落下持有尸体。
    CastContextAction {
        code: code_id("Amed"),
        action: CastContextActionKind::DropHeldCorpses,
        target_field: CastTargetField::None,
        value_slot: 0,
        secondary_slot: 0,
        entity_guard: false,
    },
    // [取舍] `Asac` 早退 `!t || t.isHero || t.building || !caster.building`
    // （`:4845`），`lv(def,rank).summon || SACRIFICE_SHADE` 属数值真值、
    // 不冻结；训练队列深层属已知限制。
    CastContextAction {
        code: code_id("Asac"),
        action: CastContextActionKind::SacrificeInto,
        target_field: CastTargetField::TargetId,
        value_slot: 0,
        secondary_slot: 0,
        entity_guard: true,
    },
    // [取舍] `Atdp` 为 `api.dropPilots(caster)` 单表达式（`:4876`），
    // 无 `ctx` / `def` / `rank`。
    CastContextAction {
        code: code_id("Atdp"),
        action: CastContextActionKind::DropPilots,
        target_field: CastTargetField::None,
        value_slot: 0,
        secondary_slot: 0,
        entity_guard: false,
    },
    // [取舍] `Atlp` 早退 `!t || t === caster || t.owner !== caster.owner
    // || t.flying`（`:4873`），单座 `cargoHold` 深层属已知限制。
    CastContextAction {
        code: code_id("Atlp"),
        action: CastContextActionKind::BoardPilot,
        target_field: CastTargetField::TargetId,
        value_slot: 0,
        secondary_slot: 0,
        entity_guard: true,
    },
    // [取舍] `Auns` 读 `d(lvl,0,0.5)` / `d(lvl,1,50)` 两槽（`:3739`），
    // ratio / step 属数值真值、运行时注入、不冻结进编译期常量。
    CastContextAction {
        code: code_id("Auns"),
        action: CastContextActionKind::UnsummonBuilding,
        target_field: CastTargetField::TargetId,
        value_slot: 0,
        secondary_slot: 1,
        entity_guard: true,
    },
];

/// 单一查表出口：按 `code` 分派键取逐 code 分派形状。
///
/// 缺表 / 未登记 code（不在 213 真 code 白名单）返回 `None`，
/// 由调用点逐字节回落 C23 链，不让未登记 code 也承接。
pub fn cast_context_action(code: DefId) -> Option<&'static CastContextAction> {
    CAST_CONTEXT_ACTIONS.iter().find(|entry| entry.code == code)
}

/// 施法 `ctx` 三字段：本项目一律 `SimFixed` Q47.16 整数原始值，
/// 复用 `CastPoint` / `CastArea` / `CastDirection` 命令口径，
/// 不引 TS `number` / `f64` / 墙钟 / 独立随机源。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct CastContext {
    pub target_id: EntityId,
    pub x: i64,
    pub y: i64,
}

/// 单条权威时效记录：整数帧 `remaining`，稳定 `EntityId` 序由
/// `BTreeMap` 键保证；全整数，无 `f64` / 浮点秒制。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct CastActionRecord {
    pub code: DefId,
    pub action: CastContextActionKind,
    pub caster: u64,
    pub target: u64,
    pub x: i64,
    pub y: i64,
    pub remaining: u32,
}

/// C24 新增权威运行态：挂在 `WorldGameplayState` 内，随
/// `Snapshot.gameplay` 整体克隆恢复，并进 `compute_state_hash` /
/// `first_difference()` 四处同步（ADR 0002）。
///
/// 只登记逐 code 分派形状派生的**整数帧时效**，不直接改既有经济 /
/// 单位集合 / 训练队列 / 树木集合；上游 11 类深层副作用属已知限制，
/// 不冒充 `R-x.y` 已实现。全落 `BTreeMap` 稳定序。
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct CastActionRuntimeState {
    /// 键为 `(caster.value(), code)`，稳定 `EntityId` 序且同施法者同 code
    /// 重复施法覆盖（上游「每帧重算、不叠加」形状），无需独立计数器。
    pub records: BTreeMap<(u64, u32), CastActionRecord>,
}

impl CastActionRuntimeState {
    /// 进 `compute_state_hash()` 的 FNV-1a 链：字段顺序与
    /// `first_difference()` 一致，漏接任一字段 MUST 验红。
    pub fn hash(&self, hasher: &mut StateHasher) {
        hasher.write_u64(self.records.len() as u64);
        for (&(caster, code), record) in &self.records {
            hasher.write_u64(caster);
            hasher.write_u32(code);
            hasher.write_u8(cast_action_code(record.action));
            hasher.write_u64(record.caster);
            hasher.write_u64(record.target);
            hasher.write_i64(record.x);
            hasher.write_i64(record.y);
            hasher.write_u32(record.remaining);
        }
    }

    /// 首个差异字段的稳定诊断名（ADR 0002 §5）。
    pub fn first_difference(&self, other: &Self) -> Option<&'static str> {
        if self.records != other.records {
            return Some("cast_actions");
        }
        None
    }

    /// 每帧消费点：按稳定 `EntityId` 序递减整数帧时效、移除到期记录。
    /// 上游 `tick*` 逐帧语义只借「整数帧重算、不叠加」形状，
    /// 不引 `tick(dt)` 浮点秒制 / `Math.hypot` / 独立随机源。
    pub fn advance(&mut self) {
        let keys: Vec<(u64, u32)> = self.records.keys().copied().collect();
        for key in keys {
            let expired = self
                .records
                .get_mut(&key)
                .map(|record| {
                    record.remaining = record.remaining.saturating_sub(1);
                    record.remaining == 0
                })
                .unwrap_or(false);
            if expired {
                self.records.remove(&key);
            }
        }
    }
}

/// 动作种类的稳定整数码（只用于权威态显式字节编码，不是 `EffectKind` 码、
/// 不改 `effect_kind_code()` 码 0–20、不新增 proto 变体）。
pub fn cast_action_code(action: CastContextActionKind) -> u8 {
    match action {
        CastContextActionKind::Devour => 0,
        CastContextActionKind::SetReplenishTarget => 1,
        CastContextActionKind::UnsummonBuilding => 2,
        CastContextActionKind::DropHeldCorpses => 3,
        CastContextActionKind::RemoveFromGame => 4,
        CastContextActionKind::GrabTree => 5,
        CastContextActionKind::SacrificeInto => 6,
        CastContextActionKind::BoardPilot => 7,
        CastContextActionKind::DropPilots => 8,
        CastContextActionKind::FellTrees => 9,
    }
}

/// 由逐 code 分派形状 + 施法 `ctx` + 已学等级派生权威时效记录。
///
/// `level.data[value_slot]` 是运行时注入的槽位真值（ADR 0004 不冻结）；
/// 钳到 `u32` 作整数帧时效，**为 0 时返回 `None` 逐字节回落 C23 链**
/// （中性夹具不产生新权威态、golden hash 按新实现两次实跑复核）。
/// 目标字段为 `TargetId` 时只取 `ctx.target_id.value()`，`Point` 时
/// 只取 `ctx.x` / `ctx.y`，`None` 时三字段归零形状。
pub fn derive_cast_context_action(
    code: DefId,
    level: AbilityLevelDef,
    ctx: CastContext,
    caster: EntityId,
) -> Option<((u64, u32), CastActionRecord)> {
    let shape = cast_context_action(code)?;
    let raw = level
        .data
        .get(shape.value_slot as usize)
        .copied()
        .unwrap_or(0);
    let remaining = u32::try_from(raw.clamp(0, i64::from(u32::MAX))).ok()?;
    if remaining == 0 {
        return None;
    }
    let (target, x, y) = match shape.target_field {
        CastTargetField::TargetId => (ctx.target_id.value(), 0, 0),
        CastTargetField::Point => (0, ctx.x, ctx.y),
        CastTargetField::None => (0, 0, 0),
    };
    Some((
        (caster.value(), code),
        CastActionRecord {
            code,
            action: shape.action,
            caster: caster.value(),
            target,
            x,
            y,
            remaining,
        },
    ))
}
