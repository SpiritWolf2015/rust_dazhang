use super::*;

fn sample() -> Vec<Command> {
    vec![
        Command::new(Frame::new(3), 1, 7, CommandKind::Noop),
        Command::new(
            Frame::new(3),
            2,
            8,
            CommandKind::Spawn {
                x: SimFixed::from_raw(65536),
                y: SimFixed::from_raw(-131072),
                hp: 100,
                speed: SimFixed::from_raw(196608),
                attack_damage: 10,
                attack_range: SimFixed::from_raw(655360),
                unit_def: 0,
                facing: 0,
            },
        ),
        Command::new(
            Frame::new(4),
            1,
            9,
            CommandKind::Move {
                entity: entity_from_raw(42),
                x: SimFixed::from_raw(1),
                y: SimFixed::from_raw(2),
                group: 3,
                append: true,
            },
        ),
    ]
}

/// 覆盖全部 23 类玩法变体的样本（含 1 种 EffectKind 稳定码）；
/// 其余 3 种 EffectKind 稳定码由专门用例覆盖。P8.5d 九个新变体
/// 追加在 `SeedCreepCamp` 之后，`RefreshMarket` 用 NEUTRAL_OWNER(0)。
fn sample_gameplay() -> Vec<GameplayCommand> {
    let mut commands = sample_gameplay_part_a();
    commands.extend(sample_gameplay_part_b());
    commands
}

fn sample_gameplay_part_a() -> Vec<GameplayCommand> {
    let caster = entity_from_raw(1);
    let target = entity_from_raw(2);
    let producer = entity_from_raw(3);
    vec![
        GameplayCommand::new(
            Frame::new(3),
            1,
            1,
            GameplayCommandKind::Cast {
                caster,
                ability: 10,
                target,
            },
        ),
        GameplayCommand::new(
            Frame::new(3),
            1,
            2,
            GameplayCommandKind::Train {
                producer,
                unit_def: 11,
                is_building: true,
            },
        ),
        GameplayCommand::new(
            Frame::new(3),
            1,
            3,
            GameplayCommandKind::CancelTrain { producer, index: 4 },
        ),
        GameplayCommand::new(
            Frame::new(4),
            2,
            1,
            GameplayCommandKind::Research { upgrade: 12 },
        ),
        GameplayCommand::new(
            Frame::new(4),
            2,
            2,
            GameplayCommandKind::BuyItem {
                unit: producer,
                item: 13,
            },
        ),
        GameplayCommand::new(
            Frame::new(4),
            2,
            3,
            GameplayCommandKind::Gather {
                unit: producer,
                mine: EntityId::NONE,
            },
        ),
        GameplayCommand::new(
            Frame::new(5),
            1,
            1,
            GameplayCommandKind::RegisterBehavior {
                id: 14,
                effect: EffectDef {
                    kind: EffectKind::Damage,
                    amount: -7,
                    duration_frames: 30,
                },
            },
        ),
        GameplayCommand::new(
            Frame::new(5),
            1,
            2,
            GameplayCommandKind::SpawnWave { id: 15, period: 60 },
        ),
        GameplayCommand::new(
            Frame::new(5),
            2,
            1,
            GameplayCommandKind::SetAi { enabled: true },
        ),
        GameplayCommand::new(
            Frame::new(6),
            2,
            2,
            GameplayCommandKind::Leave { player: 2 },
        ),
        GameplayCommand::new(
            Frame::new(7),
            1,
            1,
            GameplayCommandKind::ReviveHero {
                hero: entity_from_raw(20),
                altar: entity_from_raw(21),
                altar_def: 22,
            },
        ),
    ]
}

fn sample_gameplay_part_b() -> Vec<GameplayCommand> {
    vec![
        GameplayCommand::new(
            Frame::new(7),
            2,
            2,
            GameplayCommandKind::CancelRevive {
                hero: entity_from_raw(20),
            },
        ),
        GameplayCommand::new(
            Frame::new(8),
            1,
            1,
            GameplayCommandKind::UpgradeTownHall {
                town_hall: entity_from_raw(40),
                town_hall_def: 41,
                target_tier: TownHallTier::T2,
                cancel: false,
            },
        ),
        // PROTOCOL_VERSION 6 系统级营地装配：player_id 用 NEUTRAL_OWNER(0)，
        // camp / script 是冻结定义层的营地实例 id / 脚本 id（非 EntityId）。
        GameplayCommand::new(
            Frame::new(9),
            0,
            1,
            GameplayCommandKind::SeedCreepCamp {
                camp: 91,
                script: 41,
            },
        ),
        // PROTOCOL_VERSION 7 九个新变体（tag 37–45）：EntityId 一律用
        // uint64 承载，shop / shelf / batch 一律用 uint32 承载。
        GameplayCommand::new(
            Frame::new(10),
            1,
            1,
            GameplayCommandKind::PickupGroundItem {
                hero: entity_from_raw(30),
                ground_item: entity_from_raw(31),
            },
        ),
        GameplayCommand::new(
            Frame::new(11),
            1,
            2,
            GameplayCommandKind::BuyFromShop {
                hero: entity_from_raw(32),
                shop: 33,
                shelf: 34,
            },
        ),
        GameplayCommand::new(
            Frame::new(12),
            1,
            3,
            GameplayCommandKind::UseItem {
                hero: entity_from_raw(35),
                instance: entity_from_raw(36),
                target: entity_from_raw(37),
            },
        ),
        GameplayCommand::new(
            Frame::new(13),
            1,
            4,
            GameplayCommandKind::DropItem {
                hero: entity_from_raw(38),
                instance: entity_from_raw(39),
            },
        ),
        GameplayCommand::new(
            Frame::new(14),
            1,
            5,
            GameplayCommandKind::TransferItem {
                from_hero: entity_from_raw(40),
                to_hero: entity_from_raw(41),
                instance: entity_from_raw(42),
            },
        ),
        GameplayCommand::new(
            Frame::new(15),
            1,
            6,
            GameplayCommandKind::SellItem {
                hero: entity_from_raw(43),
                instance: entity_from_raw(44),
                shop: 45,
            },
        ),
        GameplayCommand::new(
            Frame::new(16),
            1,
            7,
            GameplayCommandKind::UseTownPortal {
                hero: entity_from_raw(46),
                instance: entity_from_raw(47),
            },
        ),
        GameplayCommand::new(
            Frame::new(17),
            1,
            8,
            GameplayCommandKind::CancelTownPortal {
                hero: entity_from_raw(48),
            },
        ),
        // 系统级市场刷新：player_id 用 NEUTRAL_OWNER(0)。
        GameplayCommand::new(
            Frame::new(18),
            0,
            9,
            GameplayCommandKind::RefreshMarket {
                shop: 49,
                batch: 50,
            },
        ),
    ]
}

fn assert_gameplay_eq(decoded: &[GameplayCommand], expected: &[GameplayCommand]) {
    assert_eq!(decoded.len(), expected.len());
    for (a, b) in decoded.iter().zip(expected.iter()) {
        // arrival 不编码、不参与比较。
        assert_eq!(a.execute_frame, b.execute_frame);
        assert_eq!(a.player_id, b.player_id);
        assert_eq!(a.sequence, b.sequence);
        assert_eq!(a.kind, b.kind);
    }
}

// ---- PROTOCOL_VERSION 4：新增玩法变体的线格式回归 ----

// 手工拼装 protobuf 原语（仅测试用），用于构造 canonical / 非 canonical 反例。
fn put_varint(out: &mut Vec<u8>, mut value: u64) {
    loop {
        let mut byte = (value & 0x7f) as u8;
        value >>= 7;
        if value != 0 {
            byte |= 0x80;
        }
        out.push(byte);
        if value == 0 {
            break;
        }
    }
}

fn field_varint(tag: u32, value: u64) -> Vec<u8> {
    let mut out = Vec::new();
    put_varint(&mut out, (u64::from(tag) << 3) | 0);
    put_varint(&mut out, value);
    out
}

fn field_bytes(tag: u32, payload: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    put_varint(&mut out, (u64::from(tag) << 3) | 2);
    put_varint(&mut out, payload.len() as u64);
    out.extend_from_slice(payload);
    out
}

/// 手工拼装一条 `GameplayCommand`：oneof kind 落在调用方指定的 tag 上，
/// 载荷为 `GameplayReviveHero` 形状，便于把新变体错放进 reserved 段做反例。
fn gameplay_command_with_kind_tag(tag: u32, hero: u64, altar: u64, altar_def: u32) -> Vec<u8> {
    let mut revive = Vec::new();
    revive.extend(field_varint(1, hero));
    revive.extend(field_varint(2, altar));
    revive.extend(field_varint(3, u64::from(altar_def)));
    let mut command = Vec::new();
    command.extend(field_varint(1, 3)); // execute_frame = 3
    command.extend(field_varint(2, 1)); // player_id = 1
    command.extend(field_varint(3, 1)); // sequence = 1
    command.extend(field_bytes(tag, &revive));
    command
}

/// 把一条玩法命令装进 `GameplayCommandBatch`（field 1）与 `CommandBatch`（field 9）。
fn command_batch_with_gameplay(command: Vec<u8>) -> Vec<u8> {
    field_bytes(9, &field_bytes(1, &command))
}

// ---- PROTOCOL_VERSION 5：UpgradeTownHall 变体的线格式回归 ----

/// 手工拼装 `GameplayUpgradeTownHall` 载荷（4 个定宽字段，仅测试用）。
fn upgrade_town_hall_payload(
    town_hall: u64,
    town_hall_def: u32,
    target_tier: u32,
    cancel: bool,
) -> Vec<u8> {
    let mut upgrade = Vec::new();
    upgrade.extend(field_varint(1, town_hall));
    upgrade.extend(field_varint(2, u64::from(town_hall_def)));
    upgrade.extend(field_varint(3, u64::from(target_tier)));
    upgrade.extend(field_varint(4, if cancel { 1 } else { 0 }));
    upgrade
}

/// 手工拼装一条 `GameplayCommand`：oneof kind 落在指定 tag 上，载荷为
/// `GameplayUpgradeTownHall` 形状，供 tag 35 / reserved 段反例复用。
fn gameplay_command_with_upgrade_tag(tag: u32, upgrade: &[u8]) -> Vec<u8> {
    let mut command = Vec::new();
    command.extend(field_varint(1, 3)); // execute_frame = 3
    command.extend(field_varint(2, 1)); // player_id = 1
    command.extend(field_varint(3, 1)); // sequence = 1
    command.extend(field_bytes(tag, upgrade));
    command
}

// ---- PROTOCOL_VERSION 6：SeedCreepCamp 变体的线格式回归 ----

/// 手工拼装 `GameplaySeedCreepCamp` 载荷（2 个 uint32 定宽字段，仅测试用）。
fn seed_creep_camp_payload(camp: u32, script: u32) -> Vec<u8> {
    let mut seed = Vec::new();
    seed.extend(field_varint(1, u64::from(camp)));
    seed.extend(field_varint(2, u64::from(script)));
    seed
}

/// 手工拼装一条 `GameplayCommand`：oneof kind 落在指定 tag 上，载荷为
/// `GameplaySeedCreepCamp` 形状，供 tag 36 / reserved 段反例复用。
/// `player_id` 取 proto3 默认值 0（NEUTRAL_OWNER），规范编码省略该字段。
fn gameplay_command_with_seed_tag(tag: u32, seed: &[u8]) -> Vec<u8> {
    let mut command = Vec::new();
    command.extend(field_varint(1, 3)); // execute_frame = 3
    command.extend(field_varint(3, 1)); // sequence = 1
    command.extend(field_bytes(tag, seed));
    command
}

/// 构造一个新建的对局（仅测试用），供系统级命令经权威提交入口校验。
fn seed_test_match() -> w3_core::RtsMatch {
    w3_core::RtsMatch::create_with_world(
        w3_core::MatchConfig::default(),
        w3_core::StaticWorld::open_world(8, 8, SimFixed::from_int(4).unwrap()),
    )
}

// ---- PROTOCOL_VERSION 7：P8.5d 九个玩法变体的线格式回归 ----

/// 九个新变体的样本（含 uint64 / uint32 边界值）；`RefreshMarket`
/// 为系统级命令，`player_id` 用 NEUTRAL_OWNER(0)。
fn sample_p8_5d_gameplay() -> Vec<GameplayCommand> {
    use w3_core::NEUTRAL_OWNER;
    vec![
        GameplayCommand::new(
            Frame::new(3),
            1,
            1,
            GameplayCommandKind::PickupGroundItem {
                hero: entity_from_raw(20),
                ground_item: entity_from_raw(21),
            },
        ),
        GameplayCommand::new(
            Frame::new(4),
            2,
            2,
            GameplayCommandKind::BuyFromShop {
                hero: entity_from_raw(u64::MAX),
                shop: u32::MAX,
                shelf: 41,
            },
        ),
        GameplayCommand::new(
            Frame::new(5),
            1,
            3,
            GameplayCommandKind::UseItem {
                hero: entity_from_raw(30),
                instance: entity_from_raw(31),
                // target 允许 EntityId::NONE（表示自身），线格式如实承载 0 值。
                target: EntityId::NONE,
            },
        ),
        GameplayCommand::new(
            Frame::new(6),
            2,
            4,
            GameplayCommandKind::DropItem {
                hero: entity_from_raw(40),
                instance: entity_from_raw(41),
            },
        ),
        GameplayCommand::new(
            Frame::new(7),
            1,
            5,
            GameplayCommandKind::TransferItem {
                from_hero: entity_from_raw(50),
                to_hero: entity_from_raw(51),
                instance: entity_from_raw(52),
            },
        ),
        GameplayCommand::new(
            Frame::new(8),
            2,
            6,
            GameplayCommandKind::SellItem {
                hero: entity_from_raw(60),
                instance: entity_from_raw(61),
                shop: u32::MAX,
            },
        ),
        GameplayCommand::new(
            Frame::new(9),
            1,
            7,
            GameplayCommandKind::UseTownPortal {
                hero: entity_from_raw(70),
                instance: entity_from_raw(71),
            },
        ),
        GameplayCommand::new(
            Frame::new(10),
            2,
            8,
            GameplayCommandKind::CancelTownPortal {
                hero: entity_from_raw(u64::MAX),
            },
        ),
        GameplayCommand::new(
            Frame::new(11),
            NEUTRAL_OWNER,
            9,
            GameplayCommandKind::RefreshMarket {
                shop: u32::MAX,
                batch: u32::MAX,
            },
        ),
    ]
}

/// 手工拼装 `GameplayPickupGroundItem` 载荷（2 个 uint64 定宽字段，仅测试用）。
fn pickup_ground_item_payload(hero: u64, ground_item: u64) -> Vec<u8> {
    let mut payload = Vec::new();
    payload.extend(field_varint(1, hero));
    payload.extend(field_varint(2, ground_item));
    payload
}

/// 手工拼装一条 `GameplayCommand`：oneof kind 落在指定 tag 上，载荷为
/// `GameplayPickupGroundItem` 形状，供 tag 37 / reserved 段反例复用。
fn gameplay_command_with_p8_5d_tag(tag: u32, payload: &[u8]) -> Vec<u8> {
    let mut command = Vec::new();
    command.extend(field_varint(1, 3)); // execute_frame = 3
    command.extend(field_varint(2, 1)); // player_id = 1
    command.extend(field_varint(3, 1)); // sequence = 1
    command.extend(field_bytes(tag, payload));
    command
}

/// 十三个 P9 新变体的样本，每类恰好一条；字段覆盖 i32 / u64 / u32 /
/// i64 边界值与 bool 真 / 假两种取值，`RegenCondition::Night` 为最大
/// 合法码 4（其余 4 个码由专门用例覆盖）。
fn sample_p9_gameplay() -> Vec<GameplayCommand> {
    let one = entity_from_raw(1);
    let max = entity_from_raw(u64::MAX);
    vec![
        GameplayCommand::new(
            Frame::new(20),
            1,
            1,
            GameplayCommandKind::SeedBlight {
                source: one,
                cell_x: i32::MIN,
                cell_y: i32::MAX,
            },
        ),
        GameplayCommand::new(
            Frame::new(21),
            1,
            2,
            GameplayCommandKind::RaiseCorpse {
                corpse: max,
                decay_frames: u32::MAX,
            },
        ),
        GameplayCommand::new(
            Frame::new(22),
            1,
            3,
            GameplayCommandKind::ConsumeCorpse {
                consumer: one,
                corpse: max,
            },
        ),
        GameplayCommand::new(
            Frame::new(23),
            1,
            4,
            GameplayCommandKind::HauntGoldMine { mine: max },
        ),
        GameplayCommand::new(
            Frame::new(24),
            1,
            5,
            GameplayCommandKind::EntangleGoldMine { mine: one },
        ),
        GameplayCommand::new(
            Frame::new(25),
            1,
            6,
            GameplayCommandKind::SetAncientRoot {
                ancient: one,
                rooted: true,
            },
        ),
        GameplayCommand::new(
            Frame::new(26),
            1,
            7,
            GameplayCommandKind::BindMoonWell {
                well: one,
                restore: i64::MIN,
            },
        ),
        GameplayCommand::new(
            Frame::new(27),
            1,
            8,
            GameplayCommandKind::SetStealth {
                unit: one,
                cloaked: true,
            },
        ),
        GameplayCommand::new(
            Frame::new(28),
            1,
            9,
            GameplayCommandKind::RegisterDetector { unit: max },
        ),
        GameplayCommand::new(
            Frame::new(29),
            1,
            10,
            GameplayCommandKind::SetNightCloak {
                unit: one,
                enabled: false,
            },
        ),
        GameplayCommand::new(
            Frame::new(30),
            1,
            11,
            GameplayCommandKind::MarkSightBlocker {
                blocker: one,
                blocking: true,
            },
        ),
        GameplayCommand::new(
            Frame::new(31),
            1,
            12,
            GameplayCommandKind::SetCreepSleep {
                creep: one,
                sleeps_at_night: false,
            },
        ),
        GameplayCommand::new(
            Frame::new(32),
            1,
            13,
            GameplayCommandKind::SetRegenCondition {
                unit: one,
                condition: RegenCondition::Night,
            },
        ),
    ]
}

/// 手工拼装 `GameplaySeedBlight` 载荷（uint64 + 两个 int64，仅测试用）；
/// int64 负数按补码 u64 写 varint，与 prost 的 int64 编码一致。
fn seed_blight_payload(source: u64, cell_x: i64, cell_y: i64) -> Vec<u8> {
    let mut payload = Vec::new();
    payload.extend(field_varint(1, source));
    payload.extend(field_varint(2, cell_x as u64));
    payload.extend(field_varint(3, cell_y as u64));
    payload
}

/// 用生成的 pb 类型直接构造非法线格式字段，绕过 `to_pb` 的合法映射。
fn p9_bad_batch(kind: pb::gameplay_command::Kind) -> Vec<u8> {
    pb::CommandBatch {
        commands: Vec::new(),
        gameplay: Some(pb::GameplayCommandBatch {
            commands: vec![pb::GameplayCommand {
                execute_frame: 1,
                player_id: 1,
                sequence: 1,
                kind: Some(kind),
            }],
        }),
    }
    .encode_to_vec()
}

// ---- PROTOCOL_VERSION 9：P11 五个技能系统施法命令变体的线格式回归 ----

/// 五个 P11 新变体的样本，每类恰好一条；字段覆盖 uint64 / uint32 /
/// int64 边界值（i64::MIN / i64::MAX / u32::MAX），证明定宽无损映射。
fn sample_p11_gameplay() -> Vec<GameplayCommand> {
    let caster = entity_from_raw(1);
    let hero = entity_from_raw(u64::MAX);
    vec![
        GameplayCommand::new(
            Frame::new(40),
            1,
            1,
            GameplayCommandKind::CastPoint {
                caster,
                ability: 10,
                x: i64::MIN,
                y: i64::MAX,
            },
        ),
        GameplayCommand::new(
            Frame::new(41),
            1,
            2,
            GameplayCommandKind::CastArea {
                caster,
                ability: 11,
                x: -65536,
                y: 131072,
                radius_raw: i64::MIN,
            },
        ),
        GameplayCommand::new(
            Frame::new(42),
            1,
            3,
            GameplayCommandKind::CastDirection {
                caster,
                ability: u32::MAX,
                dx: i64::MAX,
                dy: i64::MIN,
            },
        ),
        GameplayCommand::new(
            Frame::new(43),
            1,
            4,
            GameplayCommandKind::LearnAbility { hero, ability: 12 },
        ),
        GameplayCommand::new(
            Frame::new(44),
            1,
            5,
            GameplayCommandKind::LevelUpHero { hero },
        ),
    ]
}

/// 手工拼装 `GameplayCastPoint` 载荷（uint64 + uint32 + 两个 int64，
/// 仅测试用）；int64 负数按补码 u64 写 varint，与 prost 的 int64 编码一致。
fn cast_point_payload(caster: u64, ability: u32, x: i64, y: i64) -> Vec<u8> {
    let mut payload = Vec::new();
    payload.extend(field_varint(1, caster));
    payload.extend(field_varint(2, u64::from(ability)));
    payload.extend(field_varint(3, x as u64));
    payload.extend(field_varint(4, y as u64));
    payload
}

// ---- PROTOCOL_VERSION 10：P18 酒馆买活 BuybackHero 变体的线格式回归 ----

/// P18 唯一新增变体的样本：覆盖 uint64 边界值，两个 EntityId 字段
/// 均为无损定宽映射（hero / tavern 非 NONE，语义合法）。
fn sample_p18_gameplay() -> Vec<GameplayCommand> {
    vec![
        GameplayCommand::new(
            Frame::new(45),
            1,
            1,
            GameplayCommandKind::BuybackHero {
                hero: entity_from_raw(30),
                tavern: entity_from_raw(31),
            },
        ),
        GameplayCommand::new(
            Frame::new(46),
            2,
            2,
            GameplayCommandKind::BuybackHero {
                hero: entity_from_raw(u64::MAX),
                tavern: entity_from_raw(u64::MAX),
            },
        ),
    ]
}

/// 手工拼装 `GameplayBuybackHero` 载荷（2 个 uint64 字段，仅测试用）。
fn buyback_hero_payload(hero: u64, tavern: u64) -> Vec<u8> {
    let mut payload = Vec::new();
    payload.extend(field_varint(1, hero));
    payload.extend(field_varint(2, tavern));
    payload
}

// ---- PROTOCOL_VERSION 31：AI 建造放置 Build 变体的线格式回归 ----

/// v31 唯一新增变体的样本：worker / unit_def 覆盖边界值，cell_x /
/// cell_y 覆盖负坐标与 i32::MIN / i32::MAX，证明 int32 定宽无损映射。
fn sample_build_gameplay() -> Vec<GameplayCommand> {
    vec![
        GameplayCommand::new(
            Frame::new(47),
            1,
            1,
            GameplayCommandKind::Build {
                worker: entity_from_raw(30),
                unit_def: 43,
                cell_x: -7,
                cell_y: 9,
            },
        ),
        GameplayCommand::new(
            Frame::new(48),
            2,
            2,
            GameplayCommandKind::Build {
                worker: entity_from_raw(u64::MAX),
                unit_def: u32::MAX,
                cell_x: i32::MIN,
                cell_y: i32::MAX,
            },
        ),
    ]
}

/// 手工拼装 `GameplayBuild` 载荷（uint64 + uint32 + 两个 int32，仅测试用）；
/// int32 负数按补码 u64 写 varint，与 prost 的 int32 编码一致。
fn build_placement_payload(worker: u64, unit_def: u32, cell_x: i32, cell_y: i32) -> Vec<u8> {
    let mut payload = Vec::new();
    payload.extend(field_varint(1, worker));
    payload.extend(field_varint(2, u64::from(unit_def)));
    payload.extend(field_varint(3, (cell_x as i64) as u64));
    payload.extend(field_varint(4, (cell_y as i64) as u64));
    payload
}

// ---- PROTOCOL_VERSION 32：AI 采木 HarvestLumber 变体的线格式回归 ----

/// v32 唯一新增变体的样本：worker / tree 覆盖零值（EntityId::NONE 忠实
/// 传输）与 u64::MAX 边界，证明 uint64 -> EntityId 定宽无损映射。
fn sample_harvest_lumber_gameplay() -> Vec<GameplayCommand> {
    vec![
        GameplayCommand::new(
            Frame::new(49),
            1,
            1,
            GameplayCommandKind::HarvestLumber {
                worker: entity_from_raw(30),
                tree: entity_from_raw(31),
            },
        ),
        GameplayCommand::new(
            Frame::new(50),
            2,
            2,
            GameplayCommandKind::HarvestLumber {
                worker: entity_from_raw(u64::MAX),
                tree: entity_from_raw(u64::MAX - 1),
            },
        ),
    ]
}

/// 手工拼装 `GameplayHarvestLumber` 载荷（2 个 uint64 字段，仅测试用）。
fn harvest_lumber_payload(worker: u64, tree: u64) -> Vec<u8> {
    let mut payload = Vec::new();
    payload.extend(field_varint(1, worker));
    payload.extend(field_varint(2, tree));
    payload
}

// ---- 任务 4.2：同脚本两实例 / 联机两端 / 回放逐帧一致 ----

/// 联机与回放共用的 8 帧脚本长度；一端逐帧、另一端一次收齐 8 帧。
const P9_FRAMES: u64 = 8;

/// 固定 seed / 内容哈希 / 冻结世界，保证三端起始定义哈希一致。
fn p9_test_match() -> w3_core::RtsMatch {
    w3_core::RtsMatch::create_with_world(
        w3_core::MatchConfig {
            seed: 42,
            logic_fps: 30,
            content_hash: 0xC0FFEE,
        },
        w3_core::StaticWorld::open_world(8, 8, SimFixed::from_int(4).unwrap()),
    )
}

/// 每帧一条普通输入命令 + 一条 P9 玩法输入命令；`execute_frame`
/// 恒等于帧号，便于验证命令仍在原定帧执行一次、帧序不变。
fn p9_script(frame: u64) -> (Vec<Command>, Vec<GameplayCommand>) {
    let commands = vec![Command::new(
        Frame::new(frame),
        1,
        frame as u32,
        CommandKind::Noop,
    )];
    let kinds = sample_p9_gameplay();
    let kind = kinds[(frame as usize) % kinds.len()].kind;
    let gameplay = vec![GameplayCommand::new(
        Frame::new(frame),
        1,
        (frame as u32) + 1000,
        kind,
    )];
    (commands, gameplay)
}

#[test]
fn gather_mine_target_roundtrip_canonically() {
    // 块二十一 R3.3：Gather 的 mine 目标 MUST 经 proto 编解码无损往返，
    // 且解码后重新编码字节一致（canonical，ADR 0005）。
    let gameplay = GameplayCommand::new(
        Frame::new(5),
        1,
        1,
        GameplayCommandKind::Gather {
            unit: entity_from_raw(17),
            mine: entity_from_raw(900),
        },
    );
    let bytes = encode_commands(&[], &[gameplay.clone()]).unwrap();
    let (_, decoded) = decode_commands(&bytes).unwrap();
    assert_eq!(decoded.len(), 1, "reason=one_gameplay_command");
    assert_eq!(
        decoded[0].kind,
        GameplayCommandKind::Gather {
            unit: entity_from_raw(17),
            mine: entity_from_raw(900),
        },
        "reason=mine_target_survives_roundtrip"
    );
    assert_eq!(
        encode_commands(&[], &decoded).unwrap(),
        bytes,
        "reason=decode_encode_is_canonical"
    );
    // 未指定 mine 的旧包形态（字段缺省 0）解码为 EntityId::NONE，
    // 回落既有全局近似、线格式向后兼容。
    let legacy = GameplayCommand::new(
        Frame::new(5),
        1,
        2,
        GameplayCommandKind::Gather {
            unit: entity_from_raw(17),
            mine: EntityId::NONE,
        },
    );
    let legacy_bytes = encode_commands(&[], &[legacy]).unwrap();
    let (_, legacy_decoded) = decode_commands(&legacy_bytes).unwrap();
    assert_eq!(
        legacy_decoded[0].kind,
        GameplayCommandKind::Gather {
            unit: entity_from_raw(17),
            mine: EntityId::NONE,
        },
        "reason=absent_mine_defaults_to_none"
    );
}

#[test]
fn encoding_is_canonical_and_roundtrips() {
    let commands = sample();
    let first = encode_commands(&commands, &[]).unwrap();
    let second = encode_commands(&commands, &[]).unwrap();
    assert_eq!(
        first, second,
        "same logical commands must produce same bytes"
    );
    let (decoded, gameplay) = decode_commands(&first).unwrap();
    assert!(gameplay.is_empty());
    assert_eq!(
        encode_commands(&decoded, &gameplay).unwrap(),
        first,
        "decode -> encode must be canonical"
    );
    assert_eq!(decoded.len(), commands.len());
    for (a, b) in decoded.iter().zip(commands.iter()) {
        assert_eq!(a.execute_frame, b.execute_frame);
        assert_eq!(a.player_id, b.player_id);
        assert_eq!(a.sequence, b.sequence);
        assert_eq!(a.kind, b.kind);
    }
}

/// P19 三条经典命令变体（R13.2 / R13.6）：`Command.oneof` tag 17/18/19
/// canonical 往返、逐变体单独往返防歧义映射、schema 只追加 / reserved 保留。
#[test]
fn p19_three_command_variants_roundtrip_canonically() {
    let entity = entity_from_raw(42);
    let variants = vec![
        Command::new(Frame::new(7), 1, 1, CommandKind::HoldPosition { entity }),
        Command::new(
            Frame::new(7),
            1,
            2,
            CommandKind::Patrol {
                entity,
                x: SimFixed::from_raw(12345),
                y: SimFixed::from_raw(-6789),
                group: 3,
                append: true,
            },
        ),
        Command::new(
            Frame::new(7),
            1,
            3,
            CommandKind::AttackMove {
                entity,
                x: SimFixed::from_raw(999),
                y: SimFixed::from_raw(-999),
                group: 4,
                append: false,
            },
        ),
    ];
    // 批量：两次编码逐字节一致、解码→再编码一致、逐字段（含 group /
    // append / Q47.16 原始值）还原，arrival 不参与比较。
    let first = encode_commands(&variants, &[]).unwrap();
    assert_eq!(encode_commands(&variants, &[]).unwrap(), first);
    let (decoded, gameplay) = decode_commands(&first).unwrap();
    assert!(gameplay.is_empty());
    assert_eq!(
        encode_commands(&decoded, &gameplay).unwrap(),
        first,
        "decode -> encode must be canonical"
    );
    assert_eq!(decoded.len(), variants.len());
    for (a, b) in decoded.iter().zip(variants.iter()) {
        assert_eq!(a.execute_frame, b.execute_frame);
        assert_eq!(a.player_id, b.player_id);
        assert_eq!(a.sequence, b.sequence);
        assert_eq!(a.kind, b.kind);
    }
    // 逐变体单独往返，避免批量编码掩盖某个变体的歧义映射。
    for command in &variants {
        let one = encode_commands(std::slice::from_ref(command), &[]).unwrap();
        let (one_decoded, one_gameplay) = decode_commands(&one).unwrap();
        assert!(one_gameplay.is_empty());
        assert_eq!(one_decoded.len(), 1);
        assert_eq!(one_decoded[0].kind, command.kind);
        assert_eq!(
            encode_commands(&one_decoded, &[]).unwrap(),
            one,
            "single variant decode -> encode must be canonical"
        );
    }
    // schema 约束：只追加 tag 17/18/19、reserved 11 to 16 与
    // GameplayCommand reserved 段原样保留、tag 65 由 v31 只追加启用。
    let schema = include_str!("../proto/w3net.proto");
    assert!(schema.contains("PatrolCommand patrol = 17;"));
    assert!(schema.contains("HoldPosition hold_position = 18;"));
    assert!(schema.contains("AttackMoveCommand attack_move = 19;"));
    assert!(schema.contains("reserved 11 to 16;"));
    assert!(schema.contains("reserved 14 to 32;"));
    assert!(schema.contains("GameplayBuild build = 65;"));
    // 只追加：顶点之后下一个 tag 67 仍留空。
    assert!(schema.contains("GameplayHarvestLumber harvest_lumber = 66;"));
    assert!(!schema.contains("= 67;"));
}

#[test]
fn protocol_version_eleven_bump_keeps_wire_format_unchanged() {
    // 历史沿革记录：v11（p13 同步 SIM_VERSION 10→11）当时只追加一条
    // PROTOCOL_VERSION 11 修订记录注释、玩法 oneof 无新增 tag，旧 v10
    // 明确拒绝。P19 已在同文件顶部追加 PROTOCOL_VERSION 12 修订记录、
    // 在 Command.oneof 只追加 tag 17/18/19（见专用 canonical 用例）；
    // 本用例机械校验「v11 记录仍在、v12 记录存在、reserved 段原样保留」。
    assert_eq!(crate::packet::PROTOCOL_VERSION, 32);
    let schema = include_str!("../proto/w3net.proto");
    // v11 修订记录恰好一条（沿革只追加、不改写）。
    assert_eq!(
        schema.matches("PROTOCOL_VERSION 11").count(),
        1,
        "version 11 revision record must be appended once"
    );
    assert!(
        schema.contains("PROTOCOL_VERSION 12（P19"),
        "version 12 revision record must be present"
    );
    // 既有 tag 一字不动，v32 只把顶点追加到 66，reserved 14 to 32 原样保留。
    assert!(schema.contains("reserved 14 to 32;"));
    assert_eq!(schema.matches("= 64;").count(), 1);
    assert!(schema.contains("GameplayBuild build = 65;"));
    assert!(schema.contains("GameplayHarvestLumber harvest_lumber = 66;"));
    assert!(!schema.contains("= 67;"));
    // 禁 map / 禁 float / 禁 double 继续适用（只看去掉行内注释后的代码）。
    for line in schema.lines() {
        let code = line.split("//").next().unwrap_or("");
        for forbidden in ["map<", "float", "double"] {
            assert!(
                !code.contains(forbidden),
                "schema must not declare {forbidden}: {line}"
            );
        }
    }
    // canonical 往返：同批命令两次编码逐字节一致、解码→再编码一致。
    let commands = sample();
    let gameplay = sample_gameplay();
    let first = encode_commands(&commands, &gameplay).unwrap();
    assert_eq!(
        encode_commands(&commands, &gameplay).unwrap(),
        first,
        "two encodes must be byte-identical"
    );
    let (decoded_commands, decoded_gameplay) = decode_commands(&first).unwrap();
    assert_eq!(
        encode_commands(&decoded_commands, &decoded_gameplay).unwrap(),
        first,
        "decode -> encode must be canonical"
    );
}

#[test]
fn both_command_types_encode_is_canonical() {
    let commands = sample();
    let gameplay = sample_gameplay();
    let first = encode_commands(&commands, &gameplay).unwrap();
    let second = encode_commands(&commands, &gameplay).unwrap();
    assert_eq!(first, second, "two encodes must be byte-identical");
    let (decoded_commands, decoded_gameplay) = decode_commands(&first).unwrap();
    assert_eq!(
        encode_commands(&decoded_commands, &decoded_gameplay).unwrap(),
        first,
        "decode -> encode must be canonical for both types"
    );
    assert_eq!(decoded_commands.len(), commands.len());
    assert_gameplay_eq(&decoded_gameplay, &gameplay);
    // 空玩法批不写该字段，与无玩法批的编码结果逐字节一致。
    assert_eq!(
        encode_commands(&commands, &[]).unwrap(),
        encode_commands(&commands, &[]).unwrap()
    );
}

#[test]
fn all_twenty_three_gameplay_kinds_roundtrip() {
    let gameplay = sample_gameplay();
    assert_eq!(gameplay.len(), 23, "sample must cover every gameplay kind");
    let bytes = encode_commands(&[], &gameplay).unwrap();
    let (commands, decoded) = decode_commands(&bytes).unwrap();
    assert!(commands.is_empty());
    assert_gameplay_eq(&decoded, &gameplay);
    // 逐个变体单独往返，避免批量编码掩盖某个变体的歧义映射。
    for command in &gameplay {
        let one = encode_commands(&[], std::slice::from_ref(command)).unwrap();
        let (_, one_decoded) = decode_commands(&one).unwrap();
        assert_gameplay_eq(&one_decoded, std::slice::from_ref(command));
    }
}

#[test]
fn all_effect_kind_codes_roundtrip_and_unknown_is_rejected() {
    // 旧码 0–3 / P11 追加码 4–12 / C2 追加码 13–20 全部穷尽覆盖；线格式稳定码 MUST
    // 与 w3-core 状态哈希用的 `effect_kind_code` 逐码一致（ADR 0002）。
    for kind in [
        EffectKind::Damage,
        EffectKind::Heal,
        EffectKind::BuffStat,
        EffectKind::Stun,
        EffectKind::Zone,
        EffectKind::Summon,
        EffectKind::AuraBeneficiaries,
        EffectKind::PassiveProc,
        EffectKind::Transform,
        EffectKind::PointTarget,
        EffectKind::RemoveBuffCategory,
        EffectKind::ChainBounce,
        EffectKind::RandomDraw,
        EffectKind::Dispel,
        EffectKind::AreaDamage,
        EffectKind::Wave,
        EffectKind::Reveal,
        EffectKind::SummonUnit,
        EffectKind::Resurrect,
        EffectKind::Autocast,
        EffectKind::Channel,
    ] {
        assert_eq!(
            to_effect_kind_code(kind),
            u32::from(w3_core::effect_kind_code(kind)),
            "wire effect code must match core state hash code: kind={kind:?}"
        );
        let effect = EffectDef {
            kind,
            amount: 12345,
            duration_frames: 9,
        };
        let command = GameplayCommand::new(
            Frame::new(1),
            1,
            1,
            GameplayCommandKind::RegisterBehavior { id: 1, effect },
        );
        let bytes = encode_commands(&[], &[command]).unwrap();
        let (_, decoded) = decode_commands(&bytes).unwrap();
        assert_eq!(decoded[0].kind, command.kind);
    }
    // 21 是 C2 之后第一个空闲码；任何未知码一律显式拒绝，不静默降级。
    assert!(matches!(
        from_effect_kind_code(21),
        Err(NetError::Malformed(_))
    ));
    assert!(matches!(
        from_effect_kind_code(u32::MAX),
        Err(NetError::Malformed(_))
    ));
}

#[test]
fn unknown_effect_kind_code_is_rejected() {
    let bad = pb::CommandBatch {
        commands: Vec::new(),
        gameplay: Some(pb::GameplayCommandBatch {
            commands: vec![pb::GameplayCommand {
                execute_frame: 1,
                player_id: 1,
                sequence: 1,
                kind: Some(pb::gameplay_command::Kind::RegisterBehavior(
                    pb::GameplayRegisterBehavior {
                        id: 1,
                        effect: Some(pb::EffectDef {
                            effect_kind: 99,
                            amount: 1,
                            duration_frames: 2,
                        }),
                    },
                )),
            }],
        }),
    };
    assert!(matches!(
        decode_commands(&bad.encode_to_vec()),
        Err(NetError::Malformed(_))
    ));
}

#[test]
fn missing_gameplay_kind_and_effect_are_rejected() {
    let missing_kind = pb::CommandBatch {
        commands: Vec::new(),
        gameplay: Some(pb::GameplayCommandBatch {
            commands: vec![pb::GameplayCommand {
                execute_frame: 1,
                player_id: 1,
                sequence: 1,
                kind: None,
            }],
        }),
    };
    assert!(matches!(
        decode_commands(&missing_kind.encode_to_vec()),
        Err(NetError::Malformed(_))
    ));

    let missing_effect = pb::CommandBatch {
        commands: Vec::new(),
        gameplay: Some(pb::GameplayCommandBatch {
            commands: vec![pb::GameplayCommand {
                execute_frame: 1,
                player_id: 1,
                sequence: 1,
                kind: Some(pb::gameplay_command::Kind::RegisterBehavior(
                    pb::GameplayRegisterBehavior {
                        id: 1,
                        effect: None,
                    },
                )),
            }],
        }),
    };
    assert!(matches!(
        decode_commands(&missing_effect.encode_to_vec()),
        Err(NetError::Malformed(_))
    ));
}

#[test]
fn gameplay_numeric_overflow_is_rejected() {
    let overflow_player = pb::CommandBatch {
        commands: Vec::new(),
        gameplay: Some(pb::GameplayCommandBatch {
            commands: vec![pb::GameplayCommand {
                execute_frame: 1,
                player_id: 300,
                sequence: 1,
                kind: Some(pb::gameplay_command::Kind::SetAi(pb::GameplaySetAi {
                    enabled: true,
                })),
            }],
        }),
    };
    assert!(matches!(
        decode_commands(&overflow_player.encode_to_vec()),
        Err(NetError::Malformed(_))
    ));

    let overflow_leave = pb::CommandBatch {
        commands: Vec::new(),
        gameplay: Some(pb::GameplayCommandBatch {
            commands: vec![pb::GameplayCommand {
                execute_frame: 1,
                player_id: 1,
                sequence: 1,
                kind: Some(pb::gameplay_command::Kind::Leave(pb::GameplayLeave {
                    player: 300,
                })),
            }],
        }),
    };
    assert!(matches!(
        decode_commands(&overflow_leave.encode_to_vec()),
        Err(NetError::Malformed(_))
    ));
}

#[test]
fn oversized_batches_are_rejected() {
    let ordinary = Command::new(Frame::new(0), 1, 1, CommandKind::Noop);
    let gameplay = GameplayCommand::new(
        Frame::new(0),
        1,
        1,
        GameplayCommandKind::SetAi { enabled: true },
    );
    let too_many = MAX_PAYLOAD + 1;
    assert!(matches!(
        encode_commands(&vec![ordinary; too_many], &[]),
        Err(NetError::Malformed(_))
    ));
    assert!(matches!(
        encode_commands(&[], &vec![gameplay; too_many]),
        Err(NetError::Malformed(_))
    ));
    assert!(matches!(
        encode_commands(&vec![ordinary; MAX_PAYLOAD], &vec![gameplay; MAX_PAYLOAD]),
        Err(NetError::Malformed(_))
    ));
}

#[test]
fn unknown_fields_are_dropped_not_echoed() {
    let mut bytes = encode_commands(&sample(), &sample_gameplay()).unwrap();
    // 追加一个合法但未知字段（field 1000, varint 0）。
    bytes.extend_from_slice(&[0xc0, 0x3e, 0x00]);
    let (commands, gameplay) = decode_commands(&bytes).unwrap();
    let reencoded = encode_commands(&commands, &gameplay).unwrap();
    assert!(
        !reencoded.ends_with(&[0xc0, 0x3e, 0x00]),
        "unknown fields must not be echoed"
    );
    assert_eq!(
        reencoded,
        encode_commands(&sample(), &sample_gameplay()).unwrap()
    );
}

#[test]
fn schema_forbids_map_and_floating_point() {
    let schema = include_str!("../proto/w3net.proto");
    // 只看去掉行内注释后的代码，避免把「禁止 float」这类说明算成字段。
    for line in schema.lines() {
        let code = line.split("//").next().unwrap_or("");
        for forbidden in ["map<", "float", "double"] {
            assert!(
                !code.contains(forbidden),
                "schema must not declare {forbidden}: {line}"
            );
        }
    }
    assert!(
        schema.contains("int64"),
        "SimFixed / amount must use int64 raw"
    );
    assert!(
        schema.contains("reserved"),
        "field numbers must be reserved"
    );
    // 玩法 schema 只追加约束：独立消息、顶层 tag 9、oneof 保留段。
    assert!(schema.contains("message GameplayCommand {"));
    assert!(schema.contains("GameplayCommandBatch gameplay = 9;"));
    assert!(schema.contains("reserved 14 to 32;"));
    assert!(schema.contains("message GameplayCommandBatch {"));
    assert!(schema.contains("reserved 2 to 8;"));
    assert!(schema.contains("int64 amount = 2;"));
    // 既有字段编号 / 保留段零改动。
    assert!(schema.contains("reserved 11 to 16;"));
    assert!(schema.contains("reserved 3 to 6;"));
}

#[test]
fn truncated_payload_is_rejected() {
    let bytes = encode_commands(&sample(), &sample_gameplay()).unwrap();
    assert!(matches!(
        decode_commands(&bytes[..bytes.len() - 1]),
        Err(NetError::Malformed(_))
    ));
}

#[test]
fn resync_replay_carries_both_command_types_in_order() {
    let gameplay = sample_gameplay();
    let frames = vec![
        FrameCommands {
            frame: 2,
            commands: sample(),
            gameplay: gameplay[..3].to_vec(),
        },
        FrameCommands {
            frame: 3,
            commands: vec![],
            gameplay: vec![],
        },
        FrameCommands {
            frame: 4,
            commands: sample()[..1].to_vec(),
            gameplay: gameplay[3..].to_vec(),
        },
    ];
    let bytes = payload_resync_replay(&frames).unwrap();
    assert_eq!(parse_resync_replay(&bytes).unwrap(), frames);
    // 重复编码逐字节一致（canonical）。
    assert_eq!(payload_resync_replay(&frames).unwrap(), bytes);
}

#[test]
fn revive_and_cancel_variants_roundtrip_is_canonical() {
    // 含定宽边界值：uint64 / uint32 无损，且不产生收窄溢出。
    let gameplay = vec![
        GameplayCommand::new(
            Frame::new(3),
            1,
            1,
            GameplayCommandKind::ReviveHero {
                hero: entity_from_raw(20),
                altar: entity_from_raw(21),
                altar_def: 22,
            },
        ),
        GameplayCommand::new(
            Frame::new(3),
            2,
            2,
            GameplayCommandKind::ReviveHero {
                hero: entity_from_raw(u64::MAX),
                altar: entity_from_raw(1),
                altar_def: u32::MAX,
            },
        ),
        GameplayCommand::new(
            Frame::new(4),
            1,
            3,
            GameplayCommandKind::CancelRevive {
                hero: entity_from_raw(u64::MAX),
            },
        ),
    ];
    let first = encode_commands(&[], &gameplay).unwrap();
    let second = encode_commands(&[], &gameplay).unwrap();
    assert_eq!(first, second, "two encodes must be byte-identical");
    let (commands, decoded) = decode_commands(&first).unwrap();
    assert!(commands.is_empty());
    assert_gameplay_eq(&decoded, &gameplay);
    assert_eq!(
        encode_commands(&commands, &decoded).unwrap(),
        first,
        "decode -> encode must be canonical"
    );
    // 逐条单独往返，避免批量编码掩盖某个变体的歧义映射。
    for command in &gameplay {
        let one = encode_commands(&[], std::slice::from_ref(command)).unwrap();
        let (_, one_decoded) = decode_commands(&one).unwrap();
        assert_gameplay_eq(&one_decoded, std::slice::from_ref(command));
    }
}

#[test]
fn appended_variants_use_wire_tags_33_and_34() {
    // tag 33 / wire 2 -> key varint (33<<3)|2 = 266 -> [0x8a, 0x02]。
    let revive = encode_commands(
        &[],
        &[GameplayCommand::new(
            Frame::new(3),
            1,
            1,
            GameplayCommandKind::ReviveHero {
                hero: entity_from_raw(5),
                altar: entity_from_raw(6),
                altar_def: 7,
            },
        )],
    )
    .unwrap();
    assert!(
        revive.windows(2).any(|w| w == &[0x8a, 0x02][..]),
        "ReviveHero must be encoded on tag 33"
    );
    // tag 34 / wire 2 -> key varint (34<<3)|2 = 274 -> [0x92, 0x02]。
    let cancel = encode_commands(
        &[],
        &[GameplayCommand::new(
            Frame::new(3),
            1,
            1,
            GameplayCommandKind::CancelRevive {
                hero: entity_from_raw(5),
            },
        )],
    )
    .unwrap();
    assert!(
        cancel.windows(2).any(|w| w == &[0x92, 0x02][..]),
        "CancelRevive must be encoded on tag 34"
    );
}

#[test]
fn reserved_tag_for_new_variant_is_rejected_not_silently_interpreted() {
    // 缺陷态：把 ReviveHero 载荷错放进 reserved 14 to 32 段的 tag 14。
    // prost 把该 tag 视作 unknown field 丢弃，kind 变 None，解码必须
    // 显式返回 Malformed，绝不猜测成某个玩法变体、也不静默降级。
    let defect = command_batch_with_gameplay(gameplay_command_with_kind_tag(14, 5, 6, 7));
    assert!(matches!(
        decode_commands(&defect),
        Err(NetError::Malformed(_))
    ));
    // reserved 段另一端 tag 32 同样被拒。
    let defect_high = command_batch_with_gameplay(gameplay_command_with_kind_tag(32, 5, 6, 7));
    assert!(matches!(
        decode_commands(&defect_high),
        Err(NetError::Malformed(_))
    ));

    // 元断言防退化：同一载荷只改回规范 tag 33 / 34 时必须成功解码，
    // 证明上面的拒绝仅来自「reserved tag 被丢弃」，而非载荷本身畸形。
    let revive = command_batch_with_gameplay(gameplay_command_with_kind_tag(33, 5, 6, 7));
    let (commands, gameplay) = decode_commands(&revive).unwrap();
    assert!(commands.is_empty());
    assert_eq!(gameplay.len(), 1);
    assert_eq!(
        gameplay[0].kind,
        GameplayCommandKind::ReviveHero {
            hero: entity_from_raw(5),
            altar: entity_from_raw(6),
            altar_def: 7,
        }
    );
    // tag 34 载荷为 CancelRevive 形状（field 1 = hero）。
    let mut cancel = Vec::new();
    cancel.extend(field_varint(1, 3));
    cancel.extend(field_varint(2, 1));
    cancel.extend(field_varint(3, 1));
    cancel.extend(field_bytes(34, &field_varint(1, 5)));
    let cancel_batch = command_batch_with_gameplay(cancel);
    let (_, gameplay) = decode_commands(&cancel_batch).unwrap();
    assert_eq!(
        gameplay[0].kind,
        GameplayCommandKind::CancelRevive {
            hero: entity_from_raw(5),
        }
    );
}

#[test]
fn non_canonical_varint_is_rejected_or_normalized_never_echoed() {
    // 溢出型非规范 varint（10 个以上 continuation 字节）：prost 报
    // invalid varint，decode_commands 明确转成 NetError::Malformed。
    let mut overlong_cmd = vec![0x08]; // execute_frame field 1, wire type 0
    overlong_cmd.extend_from_slice(&[0x80u8; 11]);
    overlong_cmd.push(0x00);
    overlong_cmd.extend(field_varint(2, 1));
    overlong_cmd.extend(field_varint(3, 1));
    let overflow = command_batch_with_gameplay(overlong_cmd);
    assert!(matches!(
        decode_commands(&overflow),
        Err(NetError::Malformed(_))
    ));

    // overlong 但可解码的 varint（0x81 0x00 表示 1）：prost 宽容解码，
    // 但解码 -> 再编码产出规范最短字节，绝不回显非规范字节（canonical）。
    // ADR 0005 §3 的「解码 → 再编码」canonical 往返校验正是此约束。
    let mut non_canonical = vec![0x08];
    non_canonical.extend_from_slice(&[0x81, 0x00]); // execute_frame = 1（overlong）
    non_canonical.extend(field_varint(2, 1)); // player_id = 1
    non_canonical.extend(field_varint(3, 1)); // sequence = 1
    let mut revive = Vec::new();
    revive.extend(field_varint(1, 5));
    revive.extend(field_varint(2, 6));
    revive.extend(field_varint(3, 7));
    non_canonical.extend(field_bytes(33, &revive));
    let bytes = command_batch_with_gameplay(non_canonical.clone());
    let (commands, gameplay) = decode_commands(&bytes).unwrap();
    assert_eq!(
        gameplay[0].kind,
        GameplayCommandKind::ReviveHero {
            hero: entity_from_raw(5),
            altar: entity_from_raw(6),
            altar_def: 7,
        }
    );
    let reencoded = encode_commands(&commands, &gameplay).unwrap();
    // 再编码等于同一逻辑命令的规范编码，且绝不回显 overlong 字节。
    let canonical_command = GameplayCommand::new(
        Frame::new(1),
        1,
        1,
        GameplayCommandKind::ReviveHero {
            hero: entity_from_raw(5),
            altar: entity_from_raw(6),
            altar_def: 7,
        },
    );
    assert_eq!(
        reencoded,
        encode_commands(&[], &[canonical_command]).unwrap(),
        "decode -> encode must normalize to canonical bytes"
    );
    assert_ne!(reencoded, bytes, "non-canonical bytes must not be echoed");
    assert!(
        reencoded.windows(2).any(|w| w == &[0x08, 0x01][..]),
        "re-encode must use minimal varint for execute_frame=1"
    );
    assert!(
        !reencoded.windows(3).any(|w| w == &[0x08, 0x81, 0x00][..]),
        "overlong varint must not survive re-encode"
    );
}

#[test]
fn schema_appends_only_tags_33_through_66_and_preserves_reserved() {
    let schema = include_str!("../proto/w3net.proto");
    assert!(schema.contains("reserved 14 to 32;"));
    assert!(schema.contains("message GameplayReviveHero {"));
    assert!(schema.contains("message GameplayCancelRevive {"));
    assert!(schema.contains("message GameplayUpgradeTownHall {"));
    assert!(schema.contains("message GameplaySeedCreepCamp {"));
    assert!(schema.contains("uint64 hero = 1;"));
    assert!(schema.contains("uint64 altar = 2;"));
    assert!(schema.contains("uint32 altar_def = 3;"));
    assert!(schema.contains("uint64 town_hall = 1;"));
    assert!(schema.contains("uint32 town_hall_def = 2;"));
    assert!(schema.contains("uint32 target_tier = 3;"));
    assert!(schema.contains("bool cancel = 4;"));
    assert!(schema.contains("uint32 camp = 1;"));
    assert!(schema.contains("uint32 script = 2;"));
    assert!(schema.contains("GameplaySeedCreepCamp seed_creep_camp = 36;"));
    // R-2 硬边界：cancel 只是变体内字段，不存在第二个取消升级消息 / 变体。
    assert!(!schema.contains("CancelUpgradeTownHall"));
    // Q5 单命令口径：本 change 只新增 SeedCreepCamp 一条命令变体，
    // 不另设第二个野怪营地命令变体、不改字段名（反向断言防退化）。
    assert!(!schema.contains("CancelSeedCreepCamp"));
    assert!(!schema.contains("GameplayCancelSeedCreepCamp"));
    assert!(!schema.contains("DespawnCreepCamp"));
    // P8.5d 九个新 message 与字段（EntityId 用 uint64、定义层 id 用 uint32）。
    assert!(schema.contains("message GameplayPickupGroundItem {"));
    assert!(schema.contains("message GameplayBuyFromShop {"));
    assert!(schema.contains("message GameplayUseItem {"));
    assert!(schema.contains("message GameplayDropItem {"));
    assert!(schema.contains("message GameplayTransferItem {"));
    assert!(schema.contains("message GameplaySellItem {"));
    assert!(schema.contains("message GameplayUseTownPortal {"));
    assert!(schema.contains("message GameplayCancelTownPortal {"));
    assert!(schema.contains("message GameplayRefreshMarket {"));
    assert!(schema.contains("uint64 ground_item = 2;"));
    assert!(schema.contains("uint64 instance = 2;"));
    assert!(schema.contains("uint64 target = 3;"));
    assert!(schema.contains("uint64 from_hero = 1;"));
    assert!(schema.contains("uint64 to_hero = 2;"));
    assert!(schema.contains("uint32 shop = 1;"));
    assert!(schema.contains("uint32 batch = 2;"));
    // 只追加：解析玩法 oneof 的全部 tag，必须恰好是既有 4–13 加
    // 33 / 34 / 35 / 36、P8.5d 的 37–45、P9 的 46–58、P11 的 59–63，
    // 再追加 P18 的 64 与 v31 的 65、v32 的 66（reserved 段跳过），
    // 既有 tag 编号与顺序一个不动。
    let oneof = schema
        .split("oneof kind {")
        .nth(2)
        .expect("gameplay oneof missing")
        .split('}')
        .next()
        .expect("gameplay oneof body missing");
    let tags: Vec<u32> = oneof
        .lines()
        .filter_map(|line| {
            let code = line.split("//").next().unwrap_or("").trim();
            let value = code.rsplit("= ").next()?.trim().trim_end_matches(';');
            value.parse().ok()
        })
        .collect();
    assert_eq!(
        tags,
        vec![
            4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45,
            46, 47, 48, 49, 50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 62, 63, 64, 65, 66
        ],
        "oneof tags must be append-only (4-13 + 33-36 + 37-45 + 46-58 + 59-63 + 64 + 65 + 66)"
    );
    // 新消息尾部保留 reserved；既有编号段零改动。
    assert!(schema.contains("reserved 5 to 8;"));
    assert!(schema.contains("reserved 4 to 8;"));
    assert!(schema.contains("reserved 3 to 8;"));
    assert!(schema.contains("reserved 2 to 8;"));
    assert!(schema.contains("reserved 11 to 16;"));
}

#[test]
fn upgrade_town_hall_roundtrip_is_canonical() {
    // 覆盖 3 种合法 tier、发起 / 取消两种 cancel、uint64 / uint32 边界值，
    // 保证 4 个字段都进线格式且解码逐字段还原。
    let gameplay = vec![
        GameplayCommand::new(
            Frame::new(3),
            1,
            1,
            GameplayCommandKind::UpgradeTownHall {
                town_hall: entity_from_raw(20),
                town_hall_def: 21,
                target_tier: TownHallTier::T1,
                cancel: false,
            },
        ),
        GameplayCommand::new(
            Frame::new(4),
            2,
            2,
            GameplayCommandKind::UpgradeTownHall {
                town_hall: entity_from_raw(u64::MAX),
                town_hall_def: u32::MAX,
                target_tier: TownHallTier::T2,
                cancel: false,
            },
        ),
        GameplayCommand::new(
            Frame::new(5),
            1,
            3,
            GameplayCommandKind::UpgradeTownHall {
                town_hall: entity_from_raw(40),
                town_hall_def: 41,
                target_tier: TownHallTier::T3,
                cancel: true,
            },
        ),
    ];
    let first = encode_commands(&[], &gameplay).unwrap();
    let second = encode_commands(&[], &gameplay).unwrap();
    assert_eq!(first, second, "two encodes must be byte-identical");
    let (commands, decoded) = decode_commands(&first).unwrap();
    assert!(commands.is_empty());
    assert_gameplay_eq(&decoded, &gameplay);
    assert_eq!(
        encode_commands(&commands, &decoded).unwrap(),
        first,
        "decode -> encode must be canonical"
    );
    // 逐条单独往返，避免批量编码掩盖某个字段的歧义映射。
    for command in &gameplay {
        let one = encode_commands(&[], std::slice::from_ref(command)).unwrap();
        let (_, one_decoded) = decode_commands(&one).unwrap();
        assert_gameplay_eq(&one_decoded, std::slice::from_ref(command));
    }
}

#[test]
fn upgrade_town_hall_uses_wire_tag_35() {
    // tag 35 / wire 2 -> key varint (35<<3)|2 = 282 -> [0x9a, 0x02]。
    let bytes = encode_commands(
        &[],
        &[GameplayCommand::new(
            Frame::new(3),
            1,
            1,
            GameplayCommandKind::UpgradeTownHall {
                town_hall: entity_from_raw(5),
                town_hall_def: 6,
                target_tier: TownHallTier::T2,
                cancel: false,
            },
        )],
    )
    .unwrap();
    assert!(
        bytes.windows(2).any(|w| w == &[0x9a, 0x02][..]),
        "UpgradeTownHall must be encoded on tag 35"
    );
}

#[test]
fn upgrade_town_hall_invalid_tier_is_rejected() {
    // 缺陷态：非法等级码（0 / 4 / 255 / u32::MAX）必须显式拒绝，
    // 绝不静默降级为默认 tier、也不猜测成相邻等级。
    for bad_tier in [0u32, 4, 255, u32::MAX] {
        let bad = pb::CommandBatch {
            commands: Vec::new(),
            gameplay: Some(pb::GameplayCommandBatch {
                commands: vec![pb::GameplayCommand {
                    execute_frame: 1,
                    player_id: 1,
                    sequence: 1,
                    kind: Some(pb::gameplay_command::Kind::UpgradeTownHall(
                        pb::GameplayUpgradeTownHall {
                            town_hall: 5,
                            town_hall_def: 6,
                            target_tier: bad_tier,
                            cancel: false,
                        },
                    )),
                }],
            }),
        };
        assert!(
            matches!(
                decode_commands(&bad.encode_to_vec()),
                Err(NetError::Malformed(_))
            ),
            "invalid tier must be rejected: code={bad_tier}"
        );
    }
    // 元断言防退化：合法码 1 / 2 / 3 分别还原为 T1 / T2 / T3，
    // 证明上面的拒绝确实来自等级校验，而非载荷形状畸形。
    for (code, tier) in [
        (1u32, TownHallTier::T1),
        (2, TownHallTier::T2),
        (3, TownHallTier::T3),
    ] {
        let good = pb::CommandBatch {
            commands: Vec::new(),
            gameplay: Some(pb::GameplayCommandBatch {
                commands: vec![pb::GameplayCommand {
                    execute_frame: 1,
                    player_id: 1,
                    sequence: 1,
                    kind: Some(pb::gameplay_command::Kind::UpgradeTownHall(
                        pb::GameplayUpgradeTownHall {
                            town_hall: 5,
                            town_hall_def: 6,
                            target_tier: code,
                            cancel: false,
                        },
                    )),
                }],
            }),
        };
        let (_, decoded) = decode_commands(&good.encode_to_vec()).unwrap();
        assert_eq!(
            decoded[0].kind,
            GameplayCommandKind::UpgradeTownHall {
                town_hall: entity_from_raw(5),
                town_hall_def: 6,
                target_tier: tier,
                cancel: false,
            }
        );
    }
}

#[test]
fn reserved_tag_rejects_upgrade_town_hall_payload() {
    let upgrade = upgrade_town_hall_payload(5, 6, 2, false);
    // 缺陷态：把 UpgradeTownHall 载荷错放进 reserved 14 to 32 段的 tag 14 / 32。
    // prost 视作 unknown field 丢弃，kind 变 None，解码必须显式返回 Malformed。
    for tag in [14, 32] {
        let defect = command_batch_with_gameplay(gameplay_command_with_upgrade_tag(tag, &upgrade));
        assert!(
            matches!(decode_commands(&defect), Err(NetError::Malformed(_))),
            "reserved tag must be rejected: tag={tag}"
        );
    }
    // 元断言防退化：同一载荷改回规范 tag 35 必须成功解码为 UpgradeTownHall。
    let good = command_batch_with_gameplay(gameplay_command_with_upgrade_tag(35, &upgrade));
    let (commands, gameplay) = decode_commands(&good).unwrap();
    assert!(commands.is_empty());
    assert_eq!(gameplay.len(), 1);
    assert_eq!(
        gameplay[0].kind,
        GameplayCommandKind::UpgradeTownHall {
            town_hall: entity_from_raw(5),
            town_hall_def: 6,
            target_tier: TownHallTier::T2,
            cancel: false,
        }
    );
}

#[test]
fn upgrade_town_hall_non_canonical_varint_is_rejected_and_never_echoed() {
    // 溢出型非规范 varint（10 个以上 continuation 字节）：明确转成 Malformed。
    let mut overlong_cmd = vec![0x08]; // execute_frame field 1, wire type 0
    overlong_cmd.extend_from_slice(&[0x80u8; 11]);
    overlong_cmd.push(0x00);
    overlong_cmd.extend(field_varint(2, 1));
    overlong_cmd.extend(field_varint(3, 1));
    overlong_cmd.extend(field_bytes(35, &upgrade_town_hall_payload(5, 6, 2, false)));
    assert!(matches!(
        decode_commands(&command_batch_with_gameplay(overlong_cmd)),
        Err(NetError::Malformed(_))
    ));

    // overlong 但可解码的 varint：解码 -> 再编码必须产出规范最短字节，
    // 绝不回显非规范字节（ADR 0005 §3 canonical 往返约束）。
    let mut non_canonical = vec![0x08];
    non_canonical.extend_from_slice(&[0x81, 0x00]); // execute_frame = 1（overlong）
    non_canonical.extend(field_varint(2, 1)); // player_id = 1
    non_canonical.extend(field_varint(3, 1)); // sequence = 1
    non_canonical.extend(field_bytes(35, &upgrade_town_hall_payload(5, 6, 2, true)));
    let bytes = command_batch_with_gameplay(non_canonical);
    let (commands, gameplay) = decode_commands(&bytes).unwrap();
    assert_eq!(gameplay.len(), 1);
    assert!(matches!(
        gameplay[0].kind,
        GameplayCommandKind::UpgradeTownHall { cancel: true, .. }
    ));
    let reencoded = encode_commands(&commands, &gameplay).unwrap();
    assert_ne!(reencoded, bytes, "non-canonical bytes must not be echoed");
    assert!(
        reencoded.windows(2).any(|w| w == &[0x08, 0x01][..]),
        "re-encode must use minimal varint for execute_frame=1"
    );
    assert!(
        !reencoded.windows(3).any(|w| w == &[0x08, 0x81, 0x00][..]),
        "overlong varint must not survive re-encode"
    );
}

#[test]
fn upgrade_town_hall_unknown_fields_are_dropped_not_echoed() {
    let upgrade = vec![GameplayCommand::new(
        Frame::new(3),
        1,
        1,
        GameplayCommandKind::UpgradeTownHall {
            town_hall: entity_from_raw(5),
            town_hall_def: 6,
            target_tier: TownHallTier::T2,
            cancel: true,
        },
    )];
    let mut bytes = encode_commands(&[], &upgrade).unwrap();
    // 追加一个合法但未知字段（field 1000, varint 0）。
    bytes.extend_from_slice(&[0xc0, 0x3e, 0x00]);
    let (commands, gameplay) = decode_commands(&bytes).unwrap();
    let reencoded = encode_commands(&commands, &gameplay).unwrap();
    assert!(
        !reencoded.ends_with(&[0xc0, 0x3e, 0x00]),
        "unknown fields must not be echoed"
    );
    assert_eq!(reencoded, encode_commands(&[], &upgrade).unwrap());
}

#[test]
fn twenty_three_variants_roundtrip_keeps_single_command_variants() {
    // 23 变体样本整体 canonical 往返（禁 map / 禁 float 由专门用例复核）。
    let gameplay = sample_gameplay();
    assert_eq!(gameplay.len(), 23, "sample must cover every gameplay kind");
    let bytes = encode_commands(&[], &gameplay).unwrap();
    let (commands, decoded) = decode_commands(&bytes).unwrap();
    assert!(commands.is_empty());
    assert_eq!(encode_commands(&commands, &decoded).unwrap(), bytes);
    // 变体内 cancel 字段确实是同一变体的字段，而非第二个命令变体。
    let schema = include_str!("../proto/w3net.proto");
    assert!(schema.contains("bool cancel = 4;"));
    assert!(!schema.contains("CancelUpgradeTownHall"));
    // Q5 单命令口径：SeedCreepCamp 只追加一个变体，不新增第二个命令变体。
    assert!(schema.contains("GameplaySeedCreepCamp seed_creep_camp = 36;"));
    assert!(!schema.contains("CancelSeedCreepCamp"));
    // P8.5d 单命令口径：九个新变体各占一个 tag、不合并、不另设取消变体。
    for (name, tag) in [
        ("pickup_ground_item", 37),
        ("buy_from_shop", 38),
        ("use_item", 39),
        ("drop_item", 40),
        ("transfer_item", 41),
        ("sell_item", 42),
        ("use_town_portal", 43),
        ("cancel_town_portal", 44),
        ("refresh_market", 45),
    ] {
        assert_eq!(
            schema.matches(&format!("= {tag};")).count(),
            1,
            "tag {tag} ({name}) must be appended exactly once"
        );
    }
    assert!(!schema.contains("CancelRefreshMarket"));
    assert!(!schema.contains("CancelPickupGroundItem"));
}

#[test]
fn seed_creep_camp_roundtrip_is_canonical() {
    use w3_core::NEUTRAL_OWNER;

    // 系统级命令：player_id = NEUTRAL_OWNER(0)；camp / script 覆盖 1 与
    // u32::MAX 边界值，uint32 -> u32 无损定宽，不产生收窄溢出。
    let gameplay = vec![
        GameplayCommand::new(
            Frame::new(3),
            NEUTRAL_OWNER,
            1,
            GameplayCommandKind::SeedCreepCamp {
                camp: 1,
                script: 41,
            },
        ),
        GameplayCommand::new(
            Frame::new(4),
            NEUTRAL_OWNER,
            2,
            GameplayCommandKind::SeedCreepCamp {
                camp: u32::MAX,
                script: u32::MAX,
            },
        ),
        GameplayCommand::new(
            Frame::new(5),
            NEUTRAL_OWNER,
            3,
            GameplayCommandKind::SeedCreepCamp {
                camp: 91,
                script: 1,
            },
        ),
    ];
    let first = encode_commands(&[], &gameplay).unwrap();
    let second = encode_commands(&[], &gameplay).unwrap();
    assert_eq!(first, second, "two encodes must be byte-identical");
    let (commands, decoded) = decode_commands(&first).unwrap();
    assert!(commands.is_empty());
    assert_gameplay_eq(&decoded, &gameplay);
    assert_eq!(
        encode_commands(&commands, &decoded).unwrap(),
        first,
        "decode -> encode must be canonical"
    );
    assert!(
        decoded
            .iter()
            .all(|command| command.player_id == NEUTRAL_OWNER),
        "system command owner must stay neutral"
    );
    // 逐条单独往返，避免批量编码掩盖某个字段的歧义映射。
    for command in &gameplay {
        let one = encode_commands(&[], std::slice::from_ref(command)).unwrap();
        let (_, one_decoded) = decode_commands(&one).unwrap();
        assert_gameplay_eq(&one_decoded, std::slice::from_ref(command));
    }
}

#[test]
fn seed_creep_camp_uses_wire_tag_36() {
    use w3_core::NEUTRAL_OWNER;

    // tag 36 / wire 2 -> key varint (36<<3)|2 = 290 -> [0xa2, 0x02]。
    let bytes = encode_commands(
        &[],
        &[GameplayCommand::new(
            Frame::new(3),
            NEUTRAL_OWNER,
            1,
            GameplayCommandKind::SeedCreepCamp {
                camp: 5,
                script: 41,
            },
        )],
    )
    .unwrap();
    assert!(
        bytes.windows(2).any(|w| w == &[0xa2, 0x02][..]),
        "SeedCreepCamp must be encoded on tag 36"
    );
    // 反向断言：绝不误编码到既有 tag 35（UpgradeTownHall）的 wire key。
    assert!(
        !bytes.windows(2).any(|w| w == &[0x9a, 0x02][..]),
        "SeedCreepCamp must not reuse tag 35"
    );
    let (_, decoded) = decode_commands(&bytes).unwrap();
    assert_eq!(
        decoded[0].kind,
        GameplayCommandKind::SeedCreepCamp {
            camp: 5,
            script: 41,
        }
    );
}

#[test]
fn seed_creep_camp_zero_ids_are_rejected_by_core_not_silently_downgraded() {
    use crate::frame::apply_frame;
    use w3_core::NEUTRAL_OWNER;

    // 非法字段（camp==0 || script==0）对应内核
    // validate_gameplay_entities -> GameplayCommandError::InvalidEntity。
    // 线格式层按既有 canonical 契约忠实往返（uint32 -> u32 无损），
    // 不猜测、不悄悄改成合法 id；语义拒绝由权威提交入口 apply_frame 承担。
    for (camp, script) in [(0u32, 41u32), (91, 0), (0, 0)] {
        let command = GameplayCommand::new(
            Frame::new(0),
            NEUTRAL_OWNER,
            1,
            GameplayCommandKind::SeedCreepCamp { camp, script },
        );
        let bytes = encode_commands(&[], &[command]).unwrap();
        let (commands, decoded) = decode_commands(&bytes).unwrap();
        assert!(commands.is_empty());
        assert_eq!(decoded.len(), 1);
        assert_eq!(
            decoded[0].kind,
            GameplayCommandKind::SeedCreepCamp { camp, script },
            "wire must carry zero ids faithfully, never coerce them"
        );
        assert_eq!(
            encode_commands(&commands, &decoded).unwrap(),
            bytes,
            "decode -> encode must stay canonical for zero ids"
        );
        // 权威提交入口显式拒绝，且不额外推进 step()（不静默降级）。
        let mut sim = seed_test_match();
        let before = sim.read_view().tick;
        assert!(
            matches!(
                apply_frame(&mut sim, &[], &decoded),
                Err(NetError::Session(_))
            ),
            "invalid camp/script must be rejected: camp={camp} script={script}"
        );
        assert_eq!(sim.read_view().tick, before, "rejection must not step");
    }
    // 元断言防退化：合法非零 id 经同一权威入口成功提交且恰好推进一次，
    // 证明上面的拒绝只来自非法字段，而非载荷形状或 tag 畸形。
    let valid = GameplayCommand::new(
        Frame::new(0),
        NEUTRAL_OWNER,
        1,
        GameplayCommandKind::SeedCreepCamp {
            camp: 91,
            script: 41,
        },
    );
    let bytes = encode_commands(&[], &[valid]).unwrap();
    let (_, decoded) = decode_commands(&bytes).unwrap();
    let mut sim = seed_test_match();
    assert!(apply_frame(&mut sim, &[], &decoded).is_ok());
    assert_eq!(sim.read_view().tick, 1, "exactly one step for one frame");
}

#[test]
fn reserved_tag_rejects_seed_creep_camp_payload() {
    let seed = seed_creep_camp_payload(91, 41);
    // 缺陷态：把 SeedCreepCamp 载荷错放进 reserved 14 to 32 段的 tag 14 / 32。
    // prost 视作 unknown field 丢弃，kind 变 None，解码显式返回 Malformed。
    for tag in [14, 32] {
        let defect = command_batch_with_gameplay(gameplay_command_with_seed_tag(tag, &seed));
        assert!(
            matches!(decode_commands(&defect), Err(NetError::Malformed(_))),
            "reserved tag must be rejected: tag={tag}"
        );
    }
    // 元断言防退化：同一载荷改回规范 tag 36 必须成功解码为 SeedCreepCamp。
    let good = command_batch_with_gameplay(gameplay_command_with_seed_tag(36, &seed));
    let (commands, gameplay) = decode_commands(&good).unwrap();
    assert!(commands.is_empty());
    assert_eq!(gameplay.len(), 1);
    assert_eq!(gameplay[0].player_id, 0);
    assert_eq!(
        gameplay[0].kind,
        GameplayCommandKind::SeedCreepCamp {
            camp: 91,
            script: 41,
        }
    );
}

mod build_tests;
mod lumber_tests;
mod roundtrip;
