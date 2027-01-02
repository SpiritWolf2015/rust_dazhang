use super::*;

fn hud_unit(id: u64, selected: bool, owner: u8) -> HudUnit {
    HudUnit {
        id,
        def_id: 0,
        hp: 60,
        attack: 0,
        armor: 0,
        max_hp: 60,
        mana: 0,
        max_mana: 0,
        hero_level: None,
        visible: true,
        owner,
        alive: true,
        selected,
        screen: [0.0, 0.0],
        bounds_min: [0.0, 0.0],
        bounds_max: [10.0, 10.0],
        world: [0.0, 0.0],
    }
}

#[test]
fn command_card_depends_on_selected_kinds() {
    let units = vec![hud_unit(1, true, 1)];

    let mut peasant = BTreeMap::new();
    peasant.insert(1u64, EntityKind::Peasant);
    let actions = derive_commands(&units, &peasant);
    assert!(actions.contains(&CommandAction::Gather));
    assert!(actions.contains(&CommandAction::Build));
    assert!(!actions.contains(&CommandAction::Train));

    let mut producer = BTreeMap::new();
    producer.insert(1u64, EntityKind::TownHall);
    let actions = derive_commands(&units, &producer);
    assert!(actions.contains(&CommandAction::Train));
    assert!(actions.contains(&CommandAction::Cancel));
    assert!(!actions.contains(&CommandAction::Gather));
}

#[test]
fn empty_selection_has_no_command_card_or_panel() {
    let units = vec![hud_unit(1, false, 1)];
    let kinds = BTreeMap::new();
    assert!(derive_commands(&units, &kinds).is_empty());
    assert!(derive_selection_panel(&units, &kinds).is_none());
}

#[test]
fn selection_panel_uses_kind_label() {
    let units = vec![hud_unit(1, true, 1)];
    let mut kinds = BTreeMap::new();
    kinds.insert(1u64, EntityKind::Barracks);
    let panel = derive_selection_panel(&units, &kinds).expect("panel");
    assert_eq!(panel.label, "Barracks");
    assert_eq!(panel.hp, 60);
}

#[test]
fn minimap_points_are_normalized_and_read_only() {
    use w3_core::EntityView;
    let view = WorldView {
        tick: 1,
        rng: 0,
        entities: vec![EntityView {
            id: 1,
            x: 0,
            y: 0,
            facing: 0,
            speed: 3 * SCALE,
            hp: 100,
            owner: 1,
            alive: true,
            has_target: false,
        }],
    };
    let mut selection = BTreeSet::new();
    selection.insert(1u64);
    // 由真实 `RtsMatch` 取得 owned 空快照，避免手写伪造 `Snapshot`。
    let snapshot = w3_core::RtsMatch::create_with_world(
        w3_core::MatchConfig {
            seed: 0xFEE,
            logic_fps: 30,
            content_hash: 0xC0_FF_EE,
        },
        w3_core::StaticWorld::default(),
    )
    .capture_snapshot();
    let minimap = derive_minimap(&view, &selection, 256.0, None, 1, &snapshot);
    assert_eq!(minimap.points.len(), 1);
    assert!((minimap.points[0].nx - 0.5).abs() < 1.0e-6);
    assert!(minimap.points[0].selected);
    assert_eq!(
        minimap.points[0].category,
        MinimapPointCategory::Entity,
        "reason=entity_point_category"
    );
    assert_eq!(minimap.extent, 256.0);
    // 纯派生路径不注入底图 / 雾遮罩；两者由装配层显式注入。
    assert!(minimap.backdrop.is_none());
    assert!(minimap.fog.is_none());
}

fn solid_rgba(width: u32, height: u32, color: [u8; 4]) -> RgbaImage {
    let mut pixels = Vec::with_capacity(width as usize * height as usize * 4);
    for _ in 0..(width as usize * height as usize) {
        pixels.extend_from_slice(&color);
    }
    RgbaImage {
        width,
        height,
        pixels,
    }
}

#[test]
fn minimap_backdrop_downsamples_and_is_deterministic() {
    let image = solid_rgba(8, 8, [100, 150, 200, 255]);
    let a = minimap_backdrop(&image, 4);
    let b = minimap_backdrop(&image, 4);
    assert_eq!(a, b);
    assert_eq!(a.grid, 4);
    assert_eq!(a.colors.len(), 16);
    // 纯色图每个网格都应等于该颜色的归一化值。
    for color in &a.colors {
        assert!((color[0] - 100.0 / 255.0).abs() < 1.0e-6);
        assert!((color[1] - 150.0 / 255.0).abs() < 1.0e-6);
        assert!((color[2] - 200.0 / 255.0).abs() < 1.0e-6);
        assert!((color[3] - 1.0).abs() < 1.0e-6);
    }
}

#[test]
fn minimap_backdrop_handles_degenerate_inputs_without_panic() {
    let empty = RgbaImage {
        width: 0,
        height: 0,
        pixels: Vec::new(),
    };
    assert!(minimap_backdrop(&empty, 8).colors.is_empty());
    let image = solid_rgba(2, 2, [10, 20, 30, 255]);
    assert!(minimap_backdrop(&image, 0).colors.is_empty());
    // 网格数大于像素数时仍不 panic、尺寸正确。
    assert_eq!(minimap_backdrop(&image, 16).colors.len(), 256);
}

/// P9 / Q1'：四族选族标签全部走 i18n 边界（只读、互不重复），
/// 不进日志 / 权威状态 / 状态哈希；`race_label` 单一 `match Race` 查表。
#[test]
fn four_race_labels_are_i18n_read_only() {
    use crate::i18n::ZH;
    let labels: [&str; 4] = [
        race_label(Race::Human, &ZH),
        race_label(Race::Orc, &ZH),
        race_label(Race::Undead, &ZH),
        race_label(Race::NightElf, &ZH),
    ];
    assert_eq!(labels[0], ZH.faction_human);
    assert_eq!(labels[1], ZH.faction_orc);
    assert_eq!(labels[2], ZH.faction_undead);
    assert_eq!(labels[3], ZH.faction_night_elf);
    let distinct: BTreeSet<&str> = labels.into_iter().collect();
    assert_eq!(distinct.len(), 4, "reason=four_race_labels_distinct");
}
