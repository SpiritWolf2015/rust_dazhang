//! `W3N1` 包的 payload 层：Protocol Buffers 编解码（ADR 0005）。
//!
//! 自有 25B 帧头在 `packet.rs` 保持不变；本模块只负责 payload 的
//! schema-first 编码。canonical 约束见 `src/proto/w3net.proto` 顶部注释：
//! 无 `map`、无 `float` / `double`、字段编号只追加、`SimFixed` 用 `raw()`。
//! prost 解码默认丢弃 unknown fields，不存储也不回显，因此天然满足
//! 「禁止 unknown fields 透传」；编码使用规范 varint。
//!
//! 自 `PROTOCOL_VERSION = 3` 起，顶层 `CommandBatch` 同时承载普通 `Command`
//! 与玩法 `GameplayCommand`（独立 `GameplayCommandBatch` 子批）。两类命令
//! 是两条独立队列、各自独立 `arrival`；`arrival` 一律不编码，由各端提交时
//! 按稳定序本地分配。Input / Frame / ResyncReplay 三条路径共用这一批结构。
//!
//! `PROTOCOL_VERSION = 4` 在玩法 oneof 只追加 `ReviveHero` / `CancelRevive`
//! 两个变体（tag 33 / 34）；`PROTOCOL_VERSION = 5` 再只追加
//! `UpgradeTownHall` 一个变体（tag 35），`PROTOCOL_VERSION = 6` 再只追加
//! `SeedCreepCamp` 一个变体（tag 36，均跳过 `reserved 14 to 32`）；
//! `PROTOCOL_VERSION = 7` 再只追加 P8.5d 物品 / 商店 / 回城 9 个变体
//! （tag 37–45），玩法变体累计 23 类；`PROTOCOL_VERSION = 8` 再只追加
//! P9 族特色机制 13 个变体（tag 46–58），玩法变体累计 36 类。新增变体
//! 的 `RegenCondition` 以 `code()` 的 uint32 稳定码承载、网格坐标与
//! 月亮井恢复量以 int64 定宽承载并在解码时显式校验值域；帧编排、
//! `arrival` 语义与「恰好一次 `step()`」推进点一律不变（ADR 0005 §3）。
//! `PROTOCOL_VERSION = 9` 再只追加 P11 技能系统施法命令 5 个变体
//! （tag 59–63，kind 码 37–41），玩法变体累计 41 类；点 / 范围 / 方向
//! 坐标、半径与方向向量均为 Q47.16 整数原始值，用 int64 无损承载，
//! `EffectKind` 稳定码只追加 4–12 并继续沿用 `EffectDef.effect_kind`
//! 的 uint32 字段（`reserved 4 to 8` 不动）；既有 1–36 kind 码与
//! tag 33–58 编码逐字节不变（ADR 0005 §3）。
//! `PROTOCOL_VERSION = 10` 再只追加 P18 酒馆买活命令 1 个变体
//! （tag 64，kind 码 42），玩法变体累计 42 类；两个 EntityId 字段
//! 均用 uint64 的 value() 无损承载、解码无符号不溢出；既有 1–41
//! kind 码与 tag 33–63 编码逐字节不变（ADR 0005 §3）。
//! `PROTOCOL_VERSION = 11` 仅因 `SIM_VERSION` 10→11 同步 bump 版本号：
//! 技能命令 tag 4 / 59–64 已齐备、新增权威运行态为模拟内部结算状态
//! 由已有命令驱动、不进 proto 线格式，故玩法 oneof 无新增 tag、
//! 无新增 message / 变体 / 字段 / reserved；旧 v10 明确拒绝，
//! 既有 canonical 往返与双向穷尽映射逐字节不变（ADR 0002 / ADR 0005 §3）。
//! `PROTOCOL_VERSION = 31` 只追加 `GameplayBuild` 一个变体（tag 65，
//! kind 码 43，玩法变体累计 43 类）：worker 用 uint64 的 value()、
//! unit_def 用 uint32 定宽、整数网格坐标 cell_x / cell_y 用 int32 定宽
//! 无损承载并在解码时无损还原为 i32；`GameplayTrain` 与既有
//! tag 4–13 / 33–64 编码逐字节不变，旧 v30 在解码 payload 之前按
//! `VersionMismatch` 明确拒绝、无兼容垫片（ADR 0005 §3）。
//! `PROTOCOL_VERSION = 32` 只追加 `GameplayHarvestLumber` 一个变体
//! （tag 66，kind 码 44，玩法变体累计 44 类）：worker / tree 均用
//! uint64 的 value() 无损承载；`Gather` / `GameplayTrain` /
//! `GameplayBuild` 与既有 tag 4–13 / 33–65 编码逐字节不变，旧 v31
//! 在解码 payload 之前按 `VersionMismatch` 明确拒绝、无兼容垫片。

use prost::Message;
use w3_core::{
    Command, CommandKind, EffectDef, EffectKind, EntityId, Frame, GameplayCommand,
    GameplayCommandKind, RegenCondition, SimFixed, TownHallTier,
};

use crate::error::NetError;

/// `prost-build` 由 `src/proto/w3net.proto` 生成的消息类型。
pub mod pb {
    include!(concat!(env!("OUT_DIR"), "/w3net.rs"));
}

const MAX_PAYLOAD: usize = u16::MAX as usize;

/// 一个帧的完整命令集（relay 权威生成，客户端按序应用）。
/// `commands` 与 `gameplay` 是两条独立队列，`arrival` 均不编码。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FrameCommands {
    pub frame: u64,
    pub commands: Vec<Command>,
    pub gameplay: Vec<GameplayCommand>,
}

/// 0 保留为「无实体」，与 `EntityId::NONE` 一致。
pub fn entity_from_raw(raw: u64) -> EntityId {
    EntityId::new(raw).unwrap_or(EntityId::NONE)
}

fn decode_error(error: prost::DecodeError) -> NetError {
    NetError::Malformed(format!("protobuf decode failed: {error}"))
}

fn overflow_error(field: &str, value: impl std::fmt::Display) -> NetError {
    NetError::Malformed(format!("{field} out of range: {value}"))
}

/// 校验两类命令条数上限；编码与解码两侧共用，超限显式拒绝。
fn check_batch_len(commands: usize, gameplay: usize) -> Result<(), NetError> {
    let total = commands.saturating_add(gameplay);
    if commands > MAX_PAYLOAD || gameplay > MAX_PAYLOAD || total > MAX_PAYLOAD {
        return Err(NetError::Malformed(format!(
            "command batch too large: commands={commands} gameplay={gameplay} total={total} max={MAX_PAYLOAD}"
        )));
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// EffectKind 稳定码（显式、平台无关的固定值，与 w3-core 状态哈希编码一致）
// ---------------------------------------------------------------------------
// 稳定码映射表（旧码 0–3 逐字节不动，P11 技能原语只追加唯一码 4–12）：
//   0 -> EffectKind::Damage
//   1 -> EffectKind::Heal
//   2 -> EffectKind::BuffStat
//   3 -> EffectKind::Stun
//   4 -> EffectKind::Zone
//   5 -> EffectKind::Summon
//   6 -> EffectKind::AuraBeneficiaries
//   7 -> EffectKind::PassiveProc
//   8 -> EffectKind::Transform
//   9 -> EffectKind::PointTarget
//  10 -> EffectKind::RemoveBuffCategory
//  11 -> EffectKind::ChainBounce
//  12 -> EffectKind::RandomDraw
//  13 -> EffectKind::Dispel
//  14 -> EffectKind::AreaDamage
//  15 -> EffectKind::Wave
//  16 -> EffectKind::Reveal
//  17 -> EffectKind::SummonUnit
//  18 -> EffectKind::Resurrect
//  19 -> EffectKind::Autocast
//  20 -> EffectKind::Channel
// 线格式继续用 `EffectDef.effect_kind` 的 uint32 承载（字段编号与
// `reserved 4 to 8` 保持不动）；任何未知码一律返回 NetError::Malformed，
// 不猜测、不静默降级、不按枚举索引隐式转换。

const EFFECT_KIND_DAMAGE: u32 = 0;
const EFFECT_KIND_HEAL: u32 = 1;
const EFFECT_KIND_BUFF_STAT: u32 = 2;
const EFFECT_KIND_STUN: u32 = 3;
const EFFECT_KIND_ZONE: u32 = 4;
const EFFECT_KIND_SUMMON: u32 = 5;
const EFFECT_KIND_AURA_BENEFICIARIES: u32 = 6;
const EFFECT_KIND_PASSIVE_PROC: u32 = 7;
const EFFECT_KIND_TRANSFORM: u32 = 8;
const EFFECT_KIND_POINT_TARGET: u32 = 9;
const EFFECT_KIND_REMOVE_BUFF_CATEGORY: u32 = 10;
const EFFECT_KIND_CHAIN_BOUNCE: u32 = 11;
const EFFECT_KIND_RANDOM_DRAW: u32 = 12;
const EFFECT_KIND_DISPEL: u32 = 13;
const EFFECT_KIND_AREA_DAMAGE: u32 = 14;
const EFFECT_KIND_WAVE: u32 = 15;
const EFFECT_KIND_REVEAL: u32 = 16;
const EFFECT_KIND_SUMMON_UNIT: u32 = 17;
const EFFECT_KIND_RESURRECT: u32 = 18;
const EFFECT_KIND_AUTOCAST: u32 = 19;
const EFFECT_KIND_CHANNEL: u32 = 20;

fn to_effect_kind_code(kind: EffectKind) -> u32 {
    match kind {
        EffectKind::Damage => EFFECT_KIND_DAMAGE,
        EffectKind::Heal => EFFECT_KIND_HEAL,
        EffectKind::BuffStat => EFFECT_KIND_BUFF_STAT,
        EffectKind::Stun => EFFECT_KIND_STUN,
        // P11 技能原语稳定码：只追加，与 w3-core 的 `effect_kind_code`
        // 一一对应，`EffectDef` 字段编号保持不动（ADR 0005 §3）。
        EffectKind::Zone => EFFECT_KIND_ZONE,
        EffectKind::Summon => EFFECT_KIND_SUMMON,
        EffectKind::AuraBeneficiaries => EFFECT_KIND_AURA_BENEFICIARIES,
        EffectKind::PassiveProc => EFFECT_KIND_PASSIVE_PROC,
        EffectKind::Transform => EFFECT_KIND_TRANSFORM,
        EffectKind::PointTarget => EFFECT_KIND_POINT_TARGET,
        EffectKind::RemoveBuffCategory => EFFECT_KIND_REMOVE_BUFF_CATEGORY,
        EffectKind::ChainBounce => EFFECT_KIND_CHAIN_BOUNCE,
        EffectKind::RandomDraw => EFFECT_KIND_RANDOM_DRAW,
        EffectKind::Dispel => EFFECT_KIND_DISPEL,
        EffectKind::AreaDamage => EFFECT_KIND_AREA_DAMAGE,
        EffectKind::Wave => EFFECT_KIND_WAVE,
        EffectKind::Reveal => EFFECT_KIND_REVEAL,
        EffectKind::SummonUnit => EFFECT_KIND_SUMMON_UNIT,
        EffectKind::Resurrect => EFFECT_KIND_RESURRECT,
        EffectKind::Autocast => EFFECT_KIND_AUTOCAST,
        EffectKind::Channel => EFFECT_KIND_CHANNEL,
    }
}

fn from_effect_kind_code(code: u32) -> Result<EffectKind, NetError> {
    match code {
        EFFECT_KIND_DAMAGE => Ok(EffectKind::Damage),
        EFFECT_KIND_HEAL => Ok(EffectKind::Heal),
        EFFECT_KIND_BUFF_STAT => Ok(EffectKind::BuffStat),
        EFFECT_KIND_STUN => Ok(EffectKind::Stun),
        EFFECT_KIND_ZONE => Ok(EffectKind::Zone),
        EFFECT_KIND_SUMMON => Ok(EffectKind::Summon),
        EFFECT_KIND_AURA_BENEFICIARIES => Ok(EffectKind::AuraBeneficiaries),
        EFFECT_KIND_PASSIVE_PROC => Ok(EffectKind::PassiveProc),
        EFFECT_KIND_TRANSFORM => Ok(EffectKind::Transform),
        EFFECT_KIND_POINT_TARGET => Ok(EffectKind::PointTarget),
        EFFECT_KIND_REMOVE_BUFF_CATEGORY => Ok(EffectKind::RemoveBuffCategory),
        EFFECT_KIND_CHAIN_BOUNCE => Ok(EffectKind::ChainBounce),
        EFFECT_KIND_RANDOM_DRAW => Ok(EffectKind::RandomDraw),
        EFFECT_KIND_DISPEL => Ok(EffectKind::Dispel),
        EFFECT_KIND_AREA_DAMAGE => Ok(EffectKind::AreaDamage),
        EFFECT_KIND_WAVE => Ok(EffectKind::Wave),
        EFFECT_KIND_REVEAL => Ok(EffectKind::Reveal),
        EFFECT_KIND_SUMMON_UNIT => Ok(EffectKind::SummonUnit),
        EFFECT_KIND_RESURRECT => Ok(EffectKind::Resurrect),
        EFFECT_KIND_AUTOCAST => Ok(EffectKind::Autocast),
        EFFECT_KIND_CHANNEL => Ok(EffectKind::Channel),
        _ => Err(NetError::Malformed(format!(
            "unknown effect kind: code={code}"
        ))),
    }
}

fn to_pb_effect(effect: &EffectDef) -> pb::EffectDef {
    pb::EffectDef {
        effect_kind: to_effect_kind_code(effect.kind),
        amount: effect.amount,
        duration_frames: effect.duration_frames,
    }
}

fn from_pb_effect(effect: pb::EffectDef) -> Result<EffectDef, NetError> {
    Ok(EffectDef {
        kind: from_effect_kind_code(effect.effect_kind)?,
        amount: effect.amount,
        duration_frames: effect.duration_frames,
    })
}

// ---------------------------------------------------------------------------
// 普通命令：to_pb_kind / from_pb_kind 双向穷尽映射（10 变体）
//
// P19 / PROTOCOL_VERSION 12：`CommandKind` 追加 HoldPosition / Patrol /
// AttackMove，映射到 `Command.oneof` 只追加的 tag 18 / 17 / 19；既有
// 7 变体映射一字不动，canonical 约束（字段按编号升序、省略默认值、
// unknown fields 不回显）继续适用（ADR 0005 §3）。
// ---------------------------------------------------------------------------

fn to_pb_kind(kind: &CommandKind) -> pb::command::Kind {
    match *kind {
        CommandKind::Noop => pb::command::Kind::Noop(pb::Noop {}),
        CommandKind::Spawn {
            x,
            y,
            hp,
            speed,
            attack_damage,
            attack_range,
            unit_def,
            facing,
        } => pb::command::Kind::Spawn(pb::Spawn {
            x: x.raw(),
            y: y.raw(),
            hp,
            speed: speed.raw(),
            attack_damage,
            attack_range: attack_range.raw(),
            // 块三十：unit_def 双向携带（PROTOCOL_VERSION 14 / ADR 0005 §3）。
            unit_def,
            // PROTOCOL_VERSION 20：权威开局朝向双向携带（ADR 0005 §3）。
            facing,
        }),
        CommandKind::Move {
            entity,
            x,
            y,
            group,
            append,
        } => pb::command::Kind::MoveCmd(pb::MoveCommand {
            entity: entity.value(),
            x: x.raw(),
            y: y.raw(),
            group,
            append,
        }),
        CommandKind::Stop { entity } => pb::command::Kind::Stop(pb::Stop {
            entity: entity.value(),
        }),
        CommandKind::Attack { attacker, target } => pb::command::Kind::Attack(pb::Attack {
            attacker: attacker.value(),
            target: target.value(),
        }),
        CommandKind::SetObstacle { id, x, y, w, h } => {
            pb::command::Kind::SetObstacle(pb::SetObstacle { id, x, y, w, h })
        }
        CommandKind::RemoveObstacle { id } => {
            pb::command::Kind::RemoveObstacle(pb::RemoveObstacle { id })
        }
        CommandKind::HoldPosition { entity } => pb::command::Kind::HoldPosition(pb::HoldPosition {
            entity: entity.value(),
        }),
        CommandKind::Patrol {
            entity,
            x,
            y,
            group,
            append,
        } => pb::command::Kind::Patrol(pb::PatrolCommand {
            entity: entity.value(),
            x: x.raw(),
            y: y.raw(),
            group,
            append,
        }),
        CommandKind::AttackMove {
            entity,
            x,
            y,
            group,
            append,
        } => pb::command::Kind::AttackMove(pb::AttackMoveCommand {
            entity: entity.value(),
            x: x.raw(),
            y: y.raw(),
            group,
            append,
        }),
    }
}

fn from_pb_kind(kind: pb::command::Kind) -> CommandKind {
    match kind {
        pb::command::Kind::Noop(_) => CommandKind::Noop,
        pb::command::Kind::Spawn(m) => CommandKind::Spawn {
            x: SimFixed::from_raw(m.x),
            y: SimFixed::from_raw(m.y),
            hp: m.hp,
            speed: SimFixed::from_raw(m.speed),
            attack_damage: m.attack_damage,
            attack_range: SimFixed::from_raw(m.attack_range),
            // 旧 v13 包无此字段时 prost 缺省 0，解码为「未指定」回落派生。
            unit_def: m.unit_def,
            // 旧 v19 包无此字段时 prost 缺省 0，解码为「未指定」朝向。
            facing: m.facing,
        },
        pb::command::Kind::MoveCmd(m) => CommandKind::Move {
            entity: entity_from_raw(m.entity),
            x: SimFixed::from_raw(m.x),
            y: SimFixed::from_raw(m.y),
            group: m.group,
            append: m.append,
        },
        pb::command::Kind::Stop(m) => CommandKind::Stop {
            entity: entity_from_raw(m.entity),
        },
        pb::command::Kind::Attack(m) => CommandKind::Attack {
            attacker: entity_from_raw(m.attacker),
            target: entity_from_raw(m.target),
        },
        pb::command::Kind::SetObstacle(m) => CommandKind::SetObstacle {
            id: m.id,
            x: m.x,
            y: m.y,
            w: m.w,
            h: m.h,
        },
        pb::command::Kind::RemoveObstacle(m) => CommandKind::RemoveObstacle { id: m.id },
        pb::command::Kind::HoldPosition(m) => CommandKind::HoldPosition {
            entity: entity_from_raw(m.entity),
        },
        pb::command::Kind::Patrol(m) => CommandKind::Patrol {
            entity: entity_from_raw(m.entity),
            x: SimFixed::from_raw(m.x),
            y: SimFixed::from_raw(m.y),
            group: m.group,
            append: m.append,
        },
        pb::command::Kind::AttackMove(m) => CommandKind::AttackMove {
            entity: entity_from_raw(m.entity),
            x: SimFixed::from_raw(m.x),
            y: SimFixed::from_raw(m.y),
            group: m.group,
            append: m.append,
        },
    }
}

// ---------------------------------------------------------------------------
// 玩法命令：to_pb_gameplay_kind / from_pb_gameplay_kind 双向穷尽映射（44 变体）
// ---------------------------------------------------------------------------

/// 把 44 类 `GameplayCommandKind` 映射为 protobuf `GameplayCommand.kind` oneof；穷尽匹配。
pub fn to_pb_gameplay_kind(kind: &GameplayCommandKind) -> pb::gameplay_command::Kind {
    to_pb_group_1(kind)
        .or_else(|| to_pb_group_2(kind))
        .or_else(|| to_pb_group_3(kind))
        .expect("all gameplay command kinds are covered")
}

fn to_pb_group_1(kind: &GameplayCommandKind) -> Option<pb::gameplay_command::Kind> {
    Some(match *kind {
        GameplayCommandKind::Cast {
            caster,
            ability,
            target,
        } => pb::gameplay_command::Kind::Cast(pb::GameplayCast {
            caster: caster.value(),
            ability,
            target: target.value(),
        }),
        GameplayCommandKind::Train {
            producer,
            unit_def,
            is_building,
        } => pb::gameplay_command::Kind::Train(pb::GameplayTrain {
            producer: producer.value(),
            unit_def,
            is_building,
        }),
        GameplayCommandKind::CancelTrain { producer, index } => {
            pb::gameplay_command::Kind::CancelTrain(pb::GameplayCancelTrain {
                producer: producer.value(),
                index,
            })
        }
        GameplayCommandKind::Research { upgrade } => {
            pb::gameplay_command::Kind::Research(pb::GameplayResearch { upgrade })
        }
        GameplayCommandKind::BuyItem { unit, item } => {
            pb::gameplay_command::Kind::BuyItem(pb::GameplayBuyItem {
                unit: unit.value(),
                item,
            })
        }
        GameplayCommandKind::Gather { unit, mine } => {
            pb::gameplay_command::Kind::Gather(pb::GameplayGather {
                unit: unit.value(),
                mine: mine.value(),
            })
        }
        GameplayCommandKind::RegisterBehavior { id, effect } => {
            pb::gameplay_command::Kind::RegisterBehavior(pb::GameplayRegisterBehavior {
                id,
                effect: Some(to_pb_effect(&effect)),
            })
        }
        GameplayCommandKind::SpawnWave { id, period } => {
            pb::gameplay_command::Kind::SpawnWave(pb::GameplaySpawnWave { id, period })
        }
        GameplayCommandKind::SetAi { enabled } => {
            pb::gameplay_command::Kind::SetAi(pb::GameplaySetAi { enabled })
        }
        GameplayCommandKind::Leave { player } => {
            pb::gameplay_command::Kind::Leave(pb::GameplayLeave {
                player: u32::from(player),
            })
        }
        GameplayCommandKind::ReviveHero {
            hero,
            altar,
            altar_def,
        } => pb::gameplay_command::Kind::ReviveHero(pb::GameplayReviveHero {
            hero: hero.value(),
            altar: altar.value(),
            altar_def,
        }),
        GameplayCommandKind::CancelRevive { hero } => {
            pb::gameplay_command::Kind::CancelRevive(pb::GameplayCancelRevive {
                hero: hero.value(),
            })
        }
        GameplayCommandKind::UpgradeTownHall {
            town_hall,
            town_hall_def,
            target_tier,
            cancel,
        } => pb::gameplay_command::Kind::UpgradeTownHall(pb::GameplayUpgradeTownHall {
            town_hall: town_hall.value(),
            town_hall_def,
            target_tier: u32::from(target_tier.code()),
            cancel,
        }),
        // 系统级营地装配：camp / script 均为 u32 -> uint32 定宽无损映射，
        // 与内核 `hash_gameplay_command` 的 kind 码 14 一一对应（Q5 / D6）。
        GameplayCommandKind::SeedCreepCamp { camp, script } => {
            pb::gameplay_command::Kind::SeedCreepCamp(pb::GameplaySeedCreepCamp { camp, script })
        }
        // P8.5d 物品 / 商店 / 回城 9 个变体（tag 37–45）。EntityId 一律用
        // uint64 的 value()，shop / shelf / batch 一律用 uint32 定宽；均为
        // 无损映射，一个变体对应一个 proto tag、不合并、不复用（ADR 0005 §3）。
        _ => return None,
    })
}

fn to_pb_group_2(kind: &GameplayCommandKind) -> Option<pb::gameplay_command::Kind> {
    Some(match *kind {
        GameplayCommandKind::PickupGroundItem { hero, ground_item } => {
            pb::gameplay_command::Kind::PickupGroundItem(pb::GameplayPickupGroundItem {
                hero: hero.value(),
                ground_item: ground_item.value(),
            })
        }
        GameplayCommandKind::BuyFromShop { hero, shop, shelf } => {
            pb::gameplay_command::Kind::BuyFromShop(pb::GameplayBuyFromShop {
                hero: hero.value(),
                shop,
                shelf,
            })
        }
        GameplayCommandKind::UseItem {
            hero,
            instance,
            target,
        } => pb::gameplay_command::Kind::UseItem(pb::GameplayUseItem {
            hero: hero.value(),
            instance: instance.value(),
            target: target.value(),
        }),
        GameplayCommandKind::DropItem { hero, instance } => {
            pb::gameplay_command::Kind::DropItem(pb::GameplayDropItem {
                hero: hero.value(),
                instance: instance.value(),
            })
        }
        GameplayCommandKind::TransferItem {
            from_hero,
            to_hero,
            instance,
        } => pb::gameplay_command::Kind::TransferItem(pb::GameplayTransferItem {
            from_hero: from_hero.value(),
            to_hero: to_hero.value(),
            instance: instance.value(),
        }),
        GameplayCommandKind::SellItem {
            hero,
            instance,
            shop,
        } => pb::gameplay_command::Kind::SellItem(pb::GameplaySellItem {
            hero: hero.value(),
            instance: instance.value(),
            shop,
        }),
        GameplayCommandKind::UseTownPortal { hero, instance } => {
            pb::gameplay_command::Kind::UseTownPortal(pb::GameplayUseTownPortal {
                hero: hero.value(),
                instance: instance.value(),
            })
        }
        GameplayCommandKind::CancelTownPortal { hero } => {
            pb::gameplay_command::Kind::CancelTownPortal(pb::GameplayCancelTownPortal {
                hero: hero.value(),
            })
        }
        // 系统级市场刷新：shop / batch 均为 u32 -> uint32 定宽无损映射，
        // player_id 的 NEUTRAL_OWNER 同源校验由 w3-core 承担，线格式层不校验。
        GameplayCommandKind::RefreshMarket { shop, batch } => {
            pb::gameplay_command::Kind::RefreshMarket(pb::GameplayRefreshMarket { shop, batch })
        }
        // P9 / PROTOCOL_VERSION 8 十三个族特色机制变体（tag 46–58）：
        // EntityId 一律用 uint64 的 value()，bool / uint32 无损定宽；
        // i32 网格坐标与 i64 恢复量装入 int64（i32 用 i64::from 扩宽，
        // 解码侧收窄回 i32 并显式校验溢出），回血条件用 code() 的
        // uint32 稳定码。一个变体对应一个 proto tag、不合并、不复用。
        GameplayCommandKind::SeedBlight {
            source,
            cell_x,
            cell_y,
        } => pb::gameplay_command::Kind::SeedBlight(pb::GameplaySeedBlight {
            source: source.value(),
            cell_x: i64::from(cell_x),
            cell_y: i64::from(cell_y),
        }),
        GameplayCommandKind::RaiseCorpse {
            corpse,
            decay_frames,
        } => pb::gameplay_command::Kind::RaiseCorpse(pb::GameplayRaiseCorpse {
            corpse: corpse.value(),
            decay_frames,
        }),
        GameplayCommandKind::ConsumeCorpse { consumer, corpse } => {
            pb::gameplay_command::Kind::ConsumeCorpse(pb::GameplayConsumeCorpse {
                consumer: consumer.value(),
                corpse: corpse.value(),
            })
        }
        GameplayCommandKind::HauntGoldMine { mine } => {
            pb::gameplay_command::Kind::HauntGoldMine(pb::GameplayHauntGoldMine {
                mine: mine.value(),
            })
        }
        GameplayCommandKind::EntangleGoldMine { mine } => {
            pb::gameplay_command::Kind::EntangleGoldMine(pb::GameplayEntangleGoldMine {
                mine: mine.value(),
            })
        }
        _ => return None,
    })
}

fn to_pb_group_3(kind: &GameplayCommandKind) -> Option<pb::gameplay_command::Kind> {
    Some(match *kind {
        GameplayCommandKind::SetAncientRoot { ancient, rooted } => {
            pb::gameplay_command::Kind::SetAncientRoot(pb::GameplaySetAncientRoot {
                ancient: ancient.value(),
                rooted,
            })
        }
        GameplayCommandKind::BindMoonWell { well, restore } => {
            pb::gameplay_command::Kind::BindMoonWell(pb::GameplayBindMoonWell {
                well: well.value(),
                restore,
            })
        }
        GameplayCommandKind::SetStealth { unit, cloaked } => {
            pb::gameplay_command::Kind::SetStealth(pb::GameplaySetStealth {
                unit: unit.value(),
                cloaked,
            })
        }
        GameplayCommandKind::RegisterDetector { unit } => {
            pb::gameplay_command::Kind::RegisterDetector(pb::GameplayRegisterDetector {
                unit: unit.value(),
            })
        }
        GameplayCommandKind::SetNightCloak { unit, enabled } => {
            pb::gameplay_command::Kind::SetNightCloak(pb::GameplaySetNightCloak {
                unit: unit.value(),
                enabled,
            })
        }
        GameplayCommandKind::MarkSightBlocker { blocker, blocking } => {
            pb::gameplay_command::Kind::MarkSightBlocker(pb::GameplayMarkSightBlocker {
                blocker: blocker.value(),
                blocking,
            })
        }
        GameplayCommandKind::SetCreepSleep {
            creep,
            sleeps_at_night,
        } => pb::gameplay_command::Kind::SetCreepSleep(pb::GameplaySetCreepSleep {
            creep: creep.value(),
            sleeps_at_night,
        }),
        GameplayCommandKind::SetRegenCondition { unit, condition } => {
            pb::gameplay_command::Kind::SetRegenCondition(pb::GameplaySetRegenCondition {
                unit: unit.value(),
                condition: u32::from(condition.code()),
            })
        }
        // P11 / PROTOCOL_VERSION 9 五个技能系统施法命令变体（tag 59–63，
        // kind 码 37–41）：EntityId 一律用 uint64 的 value()，DefId 用
        // uint32 定宽，点 / 范围 / 方向坐标、半径与方向向量均为 Q47.16
        // 整数原始值 i64 -> int64 无损映射，无收窄、无溢出分支。一个变体
        // 对应一个 proto tag、不合并、不复用（ADR 0005 §3）。
        GameplayCommandKind::CastPoint {
            caster,
            ability,
            x,
            y,
        } => pb::gameplay_command::Kind::CastPoint(pb::GameplayCastPoint {
            caster: caster.value(),
            ability,
            x,
            y,
        }),
        GameplayCommandKind::CastArea {
            caster,
            ability,
            x,
            y,
            radius_raw,
        } => pb::gameplay_command::Kind::CastArea(pb::GameplayCastArea {
            caster: caster.value(),
            ability,
            x,
            y,
            radius_raw,
        }),
        GameplayCommandKind::CastDirection {
            caster,
            ability,
            dx,
            dy,
        } => pb::gameplay_command::Kind::CastDirection(pb::GameplayCastDirection {
            caster: caster.value(),
            ability,
            dx,
            dy,
        }),
        GameplayCommandKind::LearnAbility { hero, ability } => {
            pb::gameplay_command::Kind::LearnAbility(pb::GameplayLearnAbility {
                hero: hero.value(),
                ability,
            })
        }
        GameplayCommandKind::LevelUpHero { hero } => {
            pb::gameplay_command::Kind::LevelUpHero(pb::GameplayLevelUpHero { hero: hero.value() })
        }
        // P18 / PROTOCOL_VERSION 10 唯一新增玩法命令变体（tag 64，kind 码 42）：
        // 酒馆买活两个字段均为 EntityId，一律用 uint64 的 value() 无损承载，
        // 解码侧无符号不溢出；语义合法性（hero / tavern 非 NONE）由 w3-core
        // 同源校验承担，线格式层只忠实传输、不猜测、不回退。一个变体对应
        // 一个 proto tag、不合并、不复用（ADR 0005 §3）。
        GameplayCommandKind::BuybackHero { hero, tavern } => {
            pb::gameplay_command::Kind::BuybackHero(pb::GameplayBuybackHero {
                hero: hero.value(),
                tavern: tavern.value(),
            })
        }
        // PROTOCOL_VERSION 31 唯一新增变体（tag 65，kind 码 43）：worker 用
        // uint64 的 value()、unit_def 用 uint32 定宽、cell_x / cell_y 是
        // i32 -> int32 无损定宽映射，不收窄、不猜测、不回退。语义合法性
        //（worker 非 NONE、费用 / 人口 / 放置判据 / 玩家归属）由 w3-core
        // 同源校验承担，线格式层只忠实传输（ADR 0005 §3 / §4）。
        GameplayCommandKind::Build {
            worker,
            unit_def,
            cell_x,
            cell_y,
        } => pb::gameplay_command::Kind::Build(pb::GameplayBuild {
            worker: worker.value(),
            unit_def,
            cell_x,
            cell_y,
        }),
        // PROTOCOL_VERSION 32 唯一新增变体（tag 66，kind 码 44）：worker /
        // tree 均为 EntityId，一律用 uint64 的 value() 无损承载，无收窄
        // 分支；资源点类型判据与玩家归属由 w3-core 同源校验承担，线格式
        // 层只忠实传输（ADR 0005 §3 / §4、R1.4 / R1.5 / R3.3）。
        GameplayCommandKind::HarvestLumber { worker, tree } => {
            pb::gameplay_command::Kind::HarvestLumber(pb::GameplayHarvestLumber {
                worker: worker.value(),
                tree: tree.value(),
            })
        }
        _ => return None,
    })
}

/// 把 protobuf `GameplayCommand.kind` oneof 还原为 44 类 `GameplayCommandKind`；穷尽匹配。
/// 缺 `kind` / 缺 `effect` / 未知效果码 / 未知等级 / 数值溢出一律显式返回 `NetError`，
/// 不猜测、不回退。
pub fn from_pb_gameplay_kind(
    kind: pb::gameplay_command::Kind,
) -> Result<GameplayCommandKind, NetError> {
    Ok(match kind {
        pb::gameplay_command::Kind::Cast(m) => GameplayCommandKind::Cast {
            caster: entity_from_raw(m.caster),
            ability: m.ability,
            target: entity_from_raw(m.target),
        },
        pb::gameplay_command::Kind::Train(m) => GameplayCommandKind::Train {
            producer: entity_from_raw(m.producer),
            unit_def: m.unit_def,
            is_building: m.is_building,
        },
        pb::gameplay_command::Kind::CancelTrain(m) => GameplayCommandKind::CancelTrain {
            producer: entity_from_raw(m.producer),
            index: m.index,
        },
        pb::gameplay_command::Kind::Research(m) => {
            GameplayCommandKind::Research { upgrade: m.upgrade }
        }
        pb::gameplay_command::Kind::BuyItem(m) => GameplayCommandKind::BuyItem {
            unit: entity_from_raw(m.unit),
            item: m.item,
        },
        pb::gameplay_command::Kind::Gather(m) => GameplayCommandKind::Gather {
            unit: entity_from_raw(m.unit),
            mine: entity_from_raw(m.mine),
        },
        pb::gameplay_command::Kind::RegisterBehavior(m) => {
            let effect = m.effect.ok_or_else(|| {
                NetError::Malformed("missing effect: kind=RegisterBehavior".into())
            })?;
            GameplayCommandKind::RegisterBehavior {
                id: m.id,
                effect: from_pb_effect(effect)?,
            }
        }
        pb::gameplay_command::Kind::SpawnWave(m) => GameplayCommandKind::SpawnWave {
            id: m.id,
            period: m.period,
        },
        pb::gameplay_command::Kind::SetAi(m) => GameplayCommandKind::SetAi { enabled: m.enabled },
        pb::gameplay_command::Kind::Leave(m) => GameplayCommandKind::Leave {
            player: u8::try_from(m.player).map_err(|_| overflow_error("player", m.player))?,
        },
        // uint64 -> EntityId(u64) / uint32 -> DefId(u32) 均为无损定宽映射，
        // 无收窄转换，因此不存在数值溢出分支；缺字段由 oneof 的 Option 拦截。
        pb::gameplay_command::Kind::ReviveHero(m) => GameplayCommandKind::ReviveHero {
            hero: entity_from_raw(m.hero),
            altar: entity_from_raw(m.altar),
            altar_def: m.altar_def,
        },
        pb::gameplay_command::Kind::CancelRevive(m) => GameplayCommandKind::CancelRevive {
            hero: entity_from_raw(m.hero),
        },
        // EntityId 用 uint64 的 value()、DefId 用 uint32，均为无损定宽映射；
        // target_tier 先收窄到 u8（溢出显式拒绝），再按 from_code 校验合法性，
        // 非法等级绝不静默降级为某个默认 tier。
        pb::gameplay_command::Kind::UpgradeTownHall(m) => from_pb_upgrade_town_hall(m)?,
        // camp / script 均为 uint32 -> u32 无损定宽映射，无收窄转换，
        // 因此不存在数值溢出分支；语义合法性（camp / script 非 0、
        // player_id 为 NEUTRAL_OWNER）由 w3-core 同源校验承担，线格式层
        // 不猜测、不静默降级，只忠实还原字段。
        pb::gameplay_command::Kind::SeedCreepCamp(m) => GameplayCommandKind::SeedCreepCamp {
            camp: m.camp,
            script: m.script,
        },
        // P8.5d 物品 / 商店 / 回城 9 个变体（tag 37–45）：uint64 -> EntityId
        // 与 uint32 -> u32 均为无损定宽映射，无收窄溢出分支；`UseItem.target`
        // 为 0（EntityId::NONE 表示自身）也如实还原，不猜测、不回退。
        // 语义合法性（hero / instance 非 NONE、shop / shelf / batch 非 0、
        // 系统级命令 player_id 为 NEUTRAL_OWNER）由 w3-core 同源校验承担。
        pb::gameplay_command::Kind::PickupGroundItem(m) => GameplayCommandKind::PickupGroundItem {
            hero: entity_from_raw(m.hero),
            ground_item: entity_from_raw(m.ground_item),
        },
        pb::gameplay_command::Kind::BuyFromShop(m) => GameplayCommandKind::BuyFromShop {
            hero: entity_from_raw(m.hero),
            shop: m.shop,
            shelf: m.shelf,
        },
        pb::gameplay_command::Kind::UseItem(m) => GameplayCommandKind::UseItem {
            hero: entity_from_raw(m.hero),
            instance: entity_from_raw(m.instance),
            target: entity_from_raw(m.target),
        },
        pb::gameplay_command::Kind::DropItem(m) => GameplayCommandKind::DropItem {
            hero: entity_from_raw(m.hero),
            instance: entity_from_raw(m.instance),
        },
        pb::gameplay_command::Kind::TransferItem(m) => GameplayCommandKind::TransferItem {
            from_hero: entity_from_raw(m.from_hero),
            to_hero: entity_from_raw(m.to_hero),
            instance: entity_from_raw(m.instance),
        },
        pb::gameplay_command::Kind::SellItem(m) => GameplayCommandKind::SellItem {
            hero: entity_from_raw(m.hero),
            instance: entity_from_raw(m.instance),
            shop: m.shop,
        },
        pb::gameplay_command::Kind::UseTownPortal(m) => GameplayCommandKind::UseTownPortal {
            hero: entity_from_raw(m.hero),
            instance: entity_from_raw(m.instance),
        },
        pb::gameplay_command::Kind::CancelTownPortal(m) => GameplayCommandKind::CancelTownPortal {
            hero: entity_from_raw(m.hero),
        },
        pb::gameplay_command::Kind::RefreshMarket(m) => GameplayCommandKind::RefreshMarket {
            shop: m.shop,
            batch: m.batch,
        },
        // P9 / PROTOCOL_VERSION 8 十三个变体（tag 46–58）：uint64 -> EntityId
        // 与 uint32 / bool 均为无损定宽映射；cell_x / cell_y 由 int64 收窄到
        // i32（溢出显式拒绝），restore 为 int64 原值，condition 先收窄到 u8
        //（溢出显式拒绝）再由 RegenCondition::from_code 校验合法性，非法码
        // 绝不静默降级为默认条件。语义合法性（实体非 NONE、玩家归属）由
        // w3-core 的同源校验承担，线格式层只忠实还原字段、不猜测、不回退。
        pb::gameplay_command::Kind::SeedBlight(m) => GameplayCommandKind::SeedBlight {
            source: entity_from_raw(m.source),
            cell_x: i32::try_from(m.cell_x).map_err(|_| overflow_error("cell_x", m.cell_x))?,
            cell_y: i32::try_from(m.cell_y).map_err(|_| overflow_error("cell_y", m.cell_y))?,
        },
        pb::gameplay_command::Kind::RaiseCorpse(m) => GameplayCommandKind::RaiseCorpse {
            corpse: entity_from_raw(m.corpse),
            decay_frames: m.decay_frames,
        },
        pb::gameplay_command::Kind::ConsumeCorpse(m) => GameplayCommandKind::ConsumeCorpse {
            consumer: entity_from_raw(m.consumer),
            corpse: entity_from_raw(m.corpse),
        },
        pb::gameplay_command::Kind::HauntGoldMine(m) => GameplayCommandKind::HauntGoldMine {
            mine: entity_from_raw(m.mine),
        },
        pb::gameplay_command::Kind::EntangleGoldMine(m) => GameplayCommandKind::EntangleGoldMine {
            mine: entity_from_raw(m.mine),
        },
        pb::gameplay_command::Kind::SetAncientRoot(m) => GameplayCommandKind::SetAncientRoot {
            ancient: entity_from_raw(m.ancient),
            rooted: m.rooted,
        },
        pb::gameplay_command::Kind::BindMoonWell(m) => GameplayCommandKind::BindMoonWell {
            well: entity_from_raw(m.well),
            restore: m.restore,
        },
        pb::gameplay_command::Kind::SetStealth(m) => GameplayCommandKind::SetStealth {
            unit: entity_from_raw(m.unit),
            cloaked: m.cloaked,
        },
        pb::gameplay_command::Kind::RegisterDetector(m) => GameplayCommandKind::RegisterDetector {
            unit: entity_from_raw(m.unit),
        },
        pb::gameplay_command::Kind::SetNightCloak(m) => GameplayCommandKind::SetNightCloak {
            unit: entity_from_raw(m.unit),
            enabled: m.enabled,
        },
        pb::gameplay_command::Kind::MarkSightBlocker(m) => GameplayCommandKind::MarkSightBlocker {
            blocker: entity_from_raw(m.blocker),
            blocking: m.blocking,
        },
        pb::gameplay_command::Kind::SetCreepSleep(m) => GameplayCommandKind::SetCreepSleep {
            creep: entity_from_raw(m.creep),
            sleeps_at_night: m.sleeps_at_night,
        },
        pb::gameplay_command::Kind::SetRegenCondition(m) => {
            let code =
                u8::try_from(m.condition).map_err(|_| overflow_error("condition", m.condition))?;
            let condition = RegenCondition::from_code(code).ok_or_else(|| {
                NetError::Malformed(format!("unknown regen condition: code={code}"))
            })?;
            GameplayCommandKind::SetRegenCondition {
                unit: entity_from_raw(m.unit),
                condition,
            }
        }
        // P11 / PROTOCOL_VERSION 9 五个变体（tag 59–63）：uint64 -> EntityId
        // 与 uint32 -> DefId 与 int64 -> i64 均为无损定宽映射，无收窄溢出
        // 分支；语义合法性（caster / hero 非 NONE、ability 合法、玩家归属）
        // 由 w3-core 同源校验承担，线格式层只忠实还原字段、不猜测、不回退。
        pb::gameplay_command::Kind::CastPoint(m) => GameplayCommandKind::CastPoint {
            caster: entity_from_raw(m.caster),
            ability: m.ability,
            x: m.x,
            y: m.y,
        },
        pb::gameplay_command::Kind::CastArea(m) => GameplayCommandKind::CastArea {
            caster: entity_from_raw(m.caster),
            ability: m.ability,
            x: m.x,
            y: m.y,
            radius_raw: m.radius_raw,
        },
        pb::gameplay_command::Kind::CastDirection(m) => GameplayCommandKind::CastDirection {
            caster: entity_from_raw(m.caster),
            ability: m.ability,
            dx: m.dx,
            dy: m.dy,
        },
        pb::gameplay_command::Kind::LearnAbility(m) => GameplayCommandKind::LearnAbility {
            hero: entity_from_raw(m.hero),
            ability: m.ability,
        },
        pb::gameplay_command::Kind::LevelUpHero(m) => GameplayCommandKind::LevelUpHero {
            hero: entity_from_raw(m.hero),
        },
        // P18 / PROTOCOL_VERSION 10 唯一新增变体（tag 64）：uint64 -> EntityId
        // 均为无损定宽映射，无收窄溢出分支；语义合法性（hero / tavern 非 NONE）
        // 由 w3-core 同源校验承担，线格式层只忠实还原字段、不猜测、不回退。
        pb::gameplay_command::Kind::BuybackHero(m) => GameplayCommandKind::BuybackHero {
            hero: entity_from_raw(m.hero),
            tavern: entity_from_raw(m.tavern),
        },
        // PROTOCOL_VERSION 31 唯一新增变体（tag 65）：uint64 -> EntityId、
        // uint32 -> DefId(u32)、int32 -> i32 均为无损定宽映射，无收窄
        // 溢出分支；负数网格坐标按 protobuf int32 规范补码 varint 还原，
        // 不猜测、不回退。语义合法性由 w3-core 同源校验承担。
        pb::gameplay_command::Kind::Build(m) => from_pb_build(m),
        // PROTOCOL_VERSION 32 唯一新增变体（tag 66）：uint64 -> EntityId
        // 均为无损定宽映射，无收窄溢出分支；资源点类型判据与玩家归属
        // 由 w3-core 同源校验承担，线格式层只忠实还原、不猜测、不回退。
        pb::gameplay_command::Kind::HarvestLumber(m) => from_pb_harvest_lumber(m),
    })
}

/// 主城升级变体的定宽字段还原：等级码先收窄到 u8（溢出显式拒绝），
/// 再按 `from_code` 校验合法性；非法等级绝不静默降级为默认 tier。
fn from_pb_upgrade_town_hall(
    m: pb::GameplayUpgradeTownHall,
) -> Result<GameplayCommandKind, NetError> {
    let tier_code =
        u8::try_from(m.target_tier).map_err(|_| overflow_error("target_tier", m.target_tier))?;
    let target_tier = TownHallTier::from_code(tier_code)
        .ok_or_else(|| NetError::Malformed(format!("unknown town hall tier: code={tier_code}")))?;
    Ok(GameplayCommandKind::UpgradeTownHall {
        town_hall: entity_from_raw(m.town_hall),
        town_hall_def: m.town_hall_def,
        target_tier,
        cancel: m.cancel,
    })
}

/// 建造放置变体的定宽字段还原；无收窄溢出分支，语义合法性由
/// `w3-core` 同源校验承担，线格式层只忠实还原、不猜测、不回退。
fn from_pb_build(m: pb::GameplayBuild) -> GameplayCommandKind {
    GameplayCommandKind::Build {
        worker: entity_from_raw(m.worker),
        unit_def: m.unit_def,
        cell_x: m.cell_x,
        cell_y: m.cell_y,
    }
}

/// 采木变体的 uint64 -> EntityId 无损还原；资源点类型判据由
/// `w3-core` 冻结定义层数据驱动，线格式层只忠实还原、不猜测、不回退。
fn from_pb_harvest_lumber(m: pb::GameplayHarvestLumber) -> GameplayCommandKind {
    GameplayCommandKind::HarvestLumber {
        worker: entity_from_raw(m.worker),
        tree: entity_from_raw(m.tree),
    }
}

fn to_pb_gameplay_command(command: &GameplayCommand) -> pb::GameplayCommand {
    pb::GameplayCommand {
        execute_frame: command.execute_frame.value(),
        player_id: u32::from(command.player_id),
        sequence: command.sequence,
        kind: Some(to_pb_gameplay_kind(&command.kind)),
    }
}

fn from_pb_gameplay_command(command: pb::GameplayCommand) -> Result<GameplayCommand, NetError> {
    let player_id = u8::try_from(command.player_id)
        .map_err(|_| overflow_error("player_id", command.player_id))?;
    let kind = command
        .kind
        .ok_or_else(|| NetError::Malformed("missing gameplay command kind".into()))?;
    Ok(GameplayCommand::new(
        Frame::new(command.execute_frame),
        player_id,
        command.sequence,
        from_pb_gameplay_kind(kind)?,
    ))
}

/// 把玩法命令批映射为 `GameplayCommandBatch`；条数超限显式拒绝。
pub fn to_pb_gameplay_batch(
    gameplay: &[GameplayCommand],
) -> Result<pb::GameplayCommandBatch, NetError> {
    check_batch_len(0, gameplay.len())?;
    let mut batch = pb::GameplayCommandBatch::default();
    for command in gameplay {
        batch.commands.push(to_pb_gameplay_command(command));
    }
    Ok(batch)
}

/// 把 `GameplayCommandBatch` 还原为玩法命令批；缺 kind / 溢出显式拒绝。
pub fn from_pb_gameplay_batch(
    batch: pb::GameplayCommandBatch,
) -> Result<Vec<GameplayCommand>, NetError> {
    check_batch_len(0, batch.commands.len())?;
    let mut gameplay = Vec::with_capacity(batch.commands.len());
    for command in batch.commands {
        gameplay.push(from_pb_gameplay_command(command)?);
    }
    Ok(gameplay)
}

fn to_pb_batch(
    commands: &[Command],
    gameplay: &[GameplayCommand],
) -> Result<pb::CommandBatch, NetError> {
    check_batch_len(commands.len(), gameplay.len())?;
    let mut batch = pb::CommandBatch::default();
    for command in commands {
        batch.commands.push(pb::Command {
            execute_frame: command.execute_frame.value(),
            player_id: u32::from(command.player_id),
            sequence: command.sequence,
            kind: Some(to_pb_kind(&command.kind)),
        });
    }
    // 玩法命令为空时不写该字段，保持 canonical 编码（解码→再编码逐字节一致）。
    if !gameplay.is_empty() {
        batch.gameplay = Some(to_pb_gameplay_batch(gameplay)?);
    }
    Ok(batch)
}

fn from_pb_batch(
    batch: pb::CommandBatch,
) -> Result<(Vec<Command>, Vec<GameplayCommand>), NetError> {
    let gameplay_len = batch
        .gameplay
        .as_ref()
        .map_or(0, |gameplay| gameplay.commands.len());
    check_batch_len(batch.commands.len(), gameplay_len)?;
    let mut commands = Vec::with_capacity(batch.commands.len());
    for command in batch.commands {
        let player_id = u8::try_from(command.player_id)
            .map_err(|_| overflow_error("player_id", command.player_id))?;
        let kind = command
            .kind
            .ok_or_else(|| NetError::Malformed("missing command kind".into()))?;
        commands.push(Command::new(
            Frame::new(command.execute_frame),
            player_id,
            command.sequence,
            from_pb_kind(kind),
        ));
    }
    let gameplay = match batch.gameplay {
        Some(gameplay) => from_pb_gameplay_batch(gameplay)?,
        None => Vec::new(),
    };
    Ok((commands, gameplay))
}

/// 编码一批命令（普通 + 玩法）；`arrival` 刻意不编码，由本地按稳定序提交时分配。
pub fn encode_commands(
    commands: &[Command],
    gameplay: &[GameplayCommand],
) -> Result<Vec<u8>, NetError> {
    Ok(to_pb_batch(commands, gameplay)?.encode_to_vec())
}

/// 解码一批命令，返回 `(普通命令, 玩法命令)`；unknown fields 由 prost 丢弃，绝不透传 / 回显。
pub fn decode_commands(bytes: &[u8]) -> Result<(Vec<Command>, Vec<GameplayCommand>), NetError> {
    from_pb_batch(pb::CommandBatch::decode(bytes).map_err(decode_error)?)
}

// ---- 各类控制包 payload ----

pub fn payload_welcome(player_id: u8, current_frame: u64) -> Vec<u8> {
    pb::Welcome {
        player_id: u32::from(player_id),
        current_frame,
        // 普通 Relay 的 Welcome 不带 v18 可选 Melee 描述（只追加，不改旧载荷）。
        melee: None,
    }
    .encode_to_vec()
}

pub fn parse_welcome(bytes: &[u8]) -> Result<(u8, u64), NetError> {
    let message = pb::Welcome::decode(bytes).map_err(decode_error)?;
    let player_id = u8::try_from(message.player_id)
        .map_err(|_| overflow_error("player_id", message.player_id))?;
    Ok((player_id, message.current_frame))
}

pub fn payload_ack(sequence: u32) -> Vec<u8> {
    pb::Ack { sequence }.encode_to_vec()
}

pub fn parse_ack(bytes: &[u8]) -> Result<u32, NetError> {
    Ok(pb::Ack::decode(bytes).map_err(decode_error)?.sequence)
}

pub fn payload_checksum(hash: u64) -> Vec<u8> {
    pb::Checksum { hash }.encode_to_vec()
}

pub fn parse_checksum(bytes: &[u8]) -> Result<u64, NetError> {
    Ok(pb::Checksum::decode(bytes).map_err(decode_error)?.hash)
}

/// `from_frame` 为重连补发的起始帧号（客户端下一个待应用帧）。
pub fn payload_resync_request(player_id: u8, from_frame: u64) -> Vec<u8> {
    pb::ResyncRequest {
        player_id: u32::from(player_id),
        from_frame,
    }
    .encode_to_vec()
}

pub fn parse_resync_request(bytes: &[u8]) -> Result<(u8, u64), NetError> {
    let message = pb::ResyncRequest::decode(bytes).map_err(decode_error)?;
    let player_id = u8::try_from(message.player_id)
        .map_err(|_| overflow_error("player_id", message.player_id))?;
    Ok((player_id, message.from_frame))
}

/// 补发多帧命令流（断线重连追帧用）；每帧同时补发普通与玩法两类命令，
/// 顺序与原始权威帧批一致。两类命令同装在 `FrameCommands.commands` 这个
/// `CommandBatch` 内，因此 `FrameCommands` / `ResyncReplay` 无需新增字段。
pub fn payload_resync_replay(frames: &[FrameCommands]) -> Result<Vec<u8>, NetError> {
    if frames.len() > MAX_PAYLOAD {
        return Err(NetError::Malformed(format!(
            "too many replay frames: count={}",
            frames.len()
        )));
    }
    let mut replay = pb::ResyncReplay::default();
    for frame in frames {
        replay.frames.push(pb::FrameCommands {
            frame: frame.frame,
            commands: Some(to_pb_batch(&frame.commands, &frame.gameplay)?),
        });
    }
    Ok(replay.encode_to_vec())
}

pub fn parse_resync_replay(bytes: &[u8]) -> Result<Vec<FrameCommands>, NetError> {
    let replay = pb::ResyncReplay::decode(bytes).map_err(decode_error)?;
    let mut frames = Vec::with_capacity(replay.frames.len());
    for frame in replay.frames {
        let batch = frame
            .commands
            .ok_or_else(|| NetError::Malformed("missing frame commands".into()))?;
        let (commands, gameplay) = from_pb_batch(batch)?;
        frames.push(FrameCommands {
            frame: frame.frame,
            commands,
            gameplay,
        });
    }
    Ok(frames)
}

pub fn payload_reject(reason: &str) -> Vec<u8> {
    pb::Reject {
        reason: reason.to_owned(),
    }
    .encode_to_vec()
}

pub fn parse_reject(bytes: &[u8]) -> Result<String, NetError> {
    Ok(pb::Reject::decode(bytes).map_err(decode_error)?.reason)
}

#[cfg(test)]
#[path = "payload_tests/mod.rs"]
mod tests;
