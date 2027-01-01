//! 玩法命令哈希的三组穷尽分派（`gameplay` 子模块，外置以守单文件代码预算）。
//!
//! 既有 kind 码 1–42 的字节编码一字不改；v31 追加 `Build` 唯一编码 43。
//! 每组返回是否命中本组，调用方按 1 → 2 → 3 顺序短路，新增变体漏接任一
//! 组即由编译器的穷尽匹配与 `hash_gameplay_command` 三处分发共同暴露
//! （ADR 0002 §3 / §6 / `CODEBUDDY.md §5`）。

use super::*;

pub(super) fn hash_gameplay_group_1(hasher: &mut StateHasher, kind: GameplayCommandKind) -> bool {
    match kind {
        GameplayCommandKind::Cast {
            caster,
            ability,
            target,
        } => {
            hasher.write_u8(1);
            hasher.write_u64(caster.value());
            hasher.write_u32(ability);
            hasher.write_u64(target.value());
        }
        GameplayCommandKind::Train {
            producer,
            unit_def,
            is_building,
        } => {
            hasher.write_u8(2);
            hasher.write_u64(producer.value());
            hasher.write_u32(unit_def);
            hasher.write_u8(u8::from(is_building));
        }
        GameplayCommandKind::CancelTrain { producer, index } => {
            hasher.write_u8(3);
            hasher.write_u64(producer.value());
            hasher.write_u32(index);
        }
        GameplayCommandKind::Research { upgrade } => {
            hasher.write_u8(4);
            hasher.write_u32(upgrade);
        }
        GameplayCommandKind::BuyItem { unit, item } => {
            hasher.write_u8(5);
            hasher.write_u64(unit.value());
            hasher.write_u32(item);
        }
        GameplayCommandKind::Gather { unit, mine } => {
            hasher.write_u8(6);
            hasher.write_u64(unit.value());
            hasher.write_u64(mine.value());
        }
        GameplayCommandKind::RegisterBehavior { id, effect } => {
            hasher.write_u8(7);
            hasher.write_u32(id);
            hasher.write_u8(effect_kind_code(effect.kind));
            hasher.write_i64(effect.amount);
            hasher.write_u32(effect.duration_frames);
        }
        GameplayCommandKind::SpawnWave { id, period } => {
            hasher.write_u8(8);
            hasher.write_u32(id);
            hasher.write_u32(period);
        }
        GameplayCommandKind::SetAi { enabled } => {
            hasher.write_u8(9);
            hasher.write_u8(u8::from(enabled));
        }
        GameplayCommandKind::Leave { player } => {
            hasher.write_u8(10);
            hasher.write_u8(player);
        }
        GameplayCommandKind::ReviveHero {
            hero,
            altar,
            altar_def,
        } => {
            hasher.write_u8(11);
            hasher.write_u64(hero.value());
            hasher.write_u64(altar.value());
            hasher.write_u32(altar_def);
        }
        GameplayCommandKind::CancelRevive { hero } => {
            hasher.write_u8(12);
            hasher.write_u64(hero.value());
        }
        GameplayCommandKind::UpgradeTownHall {
            town_hall,
            town_hall_def,
            target_tier,
            cancel,
        } => {
            // P8.5b：追加唯一编码 13；target_tier 用显式 code，不依赖枚举布局。
            hasher.write_u8(13);
            hasher.write_u64(town_hall.value());
            hasher.write_u32(town_hall_def);
            hasher.write_u8(target_tier.code());
            hasher.write_u8(u8::from(cancel));
        }
        GameplayCommandKind::SeedCreepCamp { camp, script } => {
            // P8.5c：追加唯一编码 14；camp / script 均显式小端编码，
            // 不与既有 1–13 变体碰撞，且与校验 / 穷尽分发同步（Q5 / D6）。
            hasher.write_u8(14);
            hasher.write_u32(camp);
            hasher.write_u32(script);
        }
        // P8.5d：追加唯一编码 15–23，既有码 1–14 一个不动；每个字段
        // 显式小端编码，且与校验 / 穷尽分发三处同步（Q5 / D2）。
        _ => return false,
    }
    true
}

pub(super) fn hash_gameplay_group_2(hasher: &mut StateHasher, kind: GameplayCommandKind) -> bool {
    match kind {
        GameplayCommandKind::PickupGroundItem { hero, ground_item } => {
            hasher.write_u8(15);
            hasher.write_u64(hero.value());
            hasher.write_u64(ground_item.value());
        }
        GameplayCommandKind::BuyFromShop { hero, shop, shelf } => {
            hasher.write_u8(16);
            hasher.write_u64(hero.value());
            hasher.write_u32(shop);
            hasher.write_u32(shelf);
        }
        GameplayCommandKind::UseItem {
            hero,
            instance,
            target,
        } => {
            hasher.write_u8(17);
            hasher.write_u64(hero.value());
            hasher.write_u64(instance.value());
            hasher.write_u64(target.value());
        }
        GameplayCommandKind::DropItem { hero, instance } => {
            hasher.write_u8(18);
            hasher.write_u64(hero.value());
            hasher.write_u64(instance.value());
        }
        GameplayCommandKind::TransferItem {
            from_hero,
            to_hero,
            instance,
        } => {
            hasher.write_u8(19);
            hasher.write_u64(from_hero.value());
            hasher.write_u64(to_hero.value());
            hasher.write_u64(instance.value());
        }
        GameplayCommandKind::SellItem {
            hero,
            instance,
            shop,
        } => {
            hasher.write_u8(20);
            hasher.write_u64(hero.value());
            hasher.write_u64(instance.value());
            hasher.write_u32(shop);
        }
        GameplayCommandKind::UseTownPortal { hero, instance } => {
            hasher.write_u8(21);
            hasher.write_u64(hero.value());
            hasher.write_u64(instance.value());
        }
        GameplayCommandKind::CancelTownPortal { hero } => {
            hasher.write_u8(22);
            hasher.write_u64(hero.value());
        }
        GameplayCommandKind::RefreshMarket { shop, batch } => {
            hasher.write_u8(23);
            hasher.write_u32(shop);
            hasher.write_u32(batch);
        }
        // P9：追加唯一编码 24–36，既有码 1–23 一个不动；每个字段显式
        // 小端编码，且与校验 / 穷尽分发三处同步（Q5 / D2）。
        GameplayCommandKind::SeedBlight {
            source,
            cell_x,
            cell_y,
        } => {
            hasher.write_u8(24);
            hasher.write_u64(source.value());
            hasher.write_i64(i64::from(cell_x));
            hasher.write_i64(i64::from(cell_y));
        }
        GameplayCommandKind::RaiseCorpse {
            corpse,
            decay_frames,
        } => {
            hasher.write_u8(25);
            hasher.write_u64(corpse.value());
            hasher.write_u32(decay_frames);
        }
        GameplayCommandKind::ConsumeCorpse { consumer, corpse } => {
            hasher.write_u8(26);
            hasher.write_u64(consumer.value());
            hasher.write_u64(corpse.value());
        }
        GameplayCommandKind::HauntGoldMine { mine } => {
            hasher.write_u8(27);
            hasher.write_u64(mine.value());
        }
        GameplayCommandKind::EntangleGoldMine { mine } => {
            hasher.write_u8(28);
            hasher.write_u64(mine.value());
        }
        _ => return false,
    }
    true
}

pub(super) fn hash_gameplay_group_3(hasher: &mut StateHasher, kind: GameplayCommandKind) -> bool {
    match kind {
        GameplayCommandKind::SetAncientRoot { ancient, rooted } => {
            hasher.write_u8(29);
            hasher.write_u64(ancient.value());
            hasher.write_u8(u8::from(rooted));
        }
        GameplayCommandKind::BindMoonWell { well, restore } => {
            hasher.write_u8(30);
            hasher.write_u64(well.value());
            hasher.write_i64(restore);
        }
        GameplayCommandKind::SetStealth { unit, cloaked } => {
            hasher.write_u8(31);
            hasher.write_u64(unit.value());
            hasher.write_u8(u8::from(cloaked));
        }
        GameplayCommandKind::RegisterDetector { unit } => {
            hasher.write_u8(32);
            hasher.write_u64(unit.value());
        }
        GameplayCommandKind::SetNightCloak { unit, enabled } => {
            hasher.write_u8(33);
            hasher.write_u64(unit.value());
            hasher.write_u8(u8::from(enabled));
        }
        GameplayCommandKind::MarkSightBlocker { blocker, blocking } => {
            hasher.write_u8(34);
            hasher.write_u64(blocker.value());
            hasher.write_u8(u8::from(blocking));
        }
        GameplayCommandKind::SetCreepSleep {
            creep,
            sleeps_at_night,
        } => {
            hasher.write_u8(35);
            hasher.write_u64(creep.value());
            hasher.write_u8(u8::from(sleeps_at_night));
        }
        GameplayCommandKind::SetRegenCondition { unit, condition } => {
            hasher.write_u8(36);
            hasher.write_u64(unit.value());
            hasher.write_u8(condition.code());
        }
        // P11：追加唯一编码 37–41，既有码 1–36 一个不动；每个字段显式
        // 小端编码，且与校验 / 穷尽分发三处同步（D6 / Q3 / Q5）。
        GameplayCommandKind::CastPoint {
            caster,
            ability,
            x,
            y,
        } => {
            hasher.write_u8(37);
            hasher.write_u64(caster.value());
            hasher.write_u32(ability);
            hasher.write_i64(x);
            hasher.write_i64(y);
        }
        GameplayCommandKind::CastArea {
            caster,
            ability,
            x,
            y,
            radius_raw,
        } => {
            hasher.write_u8(38);
            hasher.write_u64(caster.value());
            hasher.write_u32(ability);
            hasher.write_i64(x);
            hasher.write_i64(y);
            hasher.write_i64(radius_raw);
        }
        GameplayCommandKind::CastDirection {
            caster,
            ability,
            dx,
            dy,
        } => {
            hasher.write_u8(39);
            hasher.write_u64(caster.value());
            hasher.write_u32(ability);
            hasher.write_i64(dx);
            hasher.write_i64(dy);
        }
        GameplayCommandKind::LearnAbility { hero, ability } => {
            hasher.write_u8(40);
            hasher.write_u64(hero.value());
            hasher.write_u32(ability);
        }
        GameplayCommandKind::LevelUpHero { hero } => {
            hasher.write_u8(41);
            hasher.write_u64(hero.value());
        }
        // P18：追加唯一编码 42，既有码 1–41 一个不动；两个实体字段显式
        // 小端编码，且与校验 / 穷尽分发三处同步（D4 / Q1）。
        GameplayCommandKind::BuybackHero { hero, tavern } => {
            hasher.write_u8(42);
            hasher.write_u64(hero.value());
            hasher.write_u64(tavern.value());
        }
        // v31：追加唯一编码 43，既有码 1–42 一个不动。放置命令只带意图
        // 与整数格坐标，故此处只编码四个线字段；费用 / 时间 / 前置由权威
        // 侧按冻结真值推导，MUST NOT 由命令面携带伪造数值（ADR 0004）。
        GameplayCommandKind::Build {
            worker,
            unit_def,
            cell_x,
            cell_y,
        } => {
            hasher.write_u8(43);
            hasher.write_u64(worker.value());
            hasher.write_u32(unit_def);
            hasher.write_i32(cell_x);
            hasher.write_i32(cell_y);
        }
        // v32：追加唯一编码 44，既有码 1–43 一个不动。采木命令只带
        // 工人与资源点意图，携木量 / 往返帧由权威侧按冻结真值推导，
        // MUST NOT 由命令面携带伪造数值（ADR 0004）。
        GameplayCommandKind::HarvestLumber { worker, tree } => {
            hasher.write_u8(44);
            hasher.write_u64(worker.value());
            hasher.write_u64(tree.value());
        }
        _ => return false,
    }
    true
}
