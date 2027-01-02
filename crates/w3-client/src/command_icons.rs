//! 本机导出的命令 / 单位图标回退映射（纯表现层只读派生）。
//!
//! 真值命令卡（`CommandCardTruth::icon_paths`）缺 `Icon` 列时，从玩家本机
//! `local_data/textures/` 的真实 PNG 按稳定语义键回退加载：优先
//! `ReplaceableTextures/CommandButtons/BTN*.png`，其次
//! `UI/Widgets/Console/Human/infocard-*.png` 与 `UI/Feedback/Resources/`。
//! 路径与文件名仅在运行时读取，仓库零资产、不冻结内容（ADR 0001 / 0004）。
//! 单张缺失 / 解码失败以英文结构化 `key=value` 日志明确报告并只跳过该键，
//! MUST NOT 改变模拟推进 / 状态哈希 / 快照（ADR 0002）。

use std::collections::BTreeMap;
use std::path::Path;

use w3_content::RgbaImage;
use w3_content::command_card_def_id;

use crate::melee::Race;
use crate::melee::command_card::{ButtonDef, CardCommand};

/// 回退图标语义键数量（定长数组保持 `HudSkinTextures` 的 `Copy`）。
pub const FALLBACK_ICON_COUNT: usize = 72;

/// 稳定的语义键顺序；下标即 `HudSkinTextures.fallback_icons` 下标。
pub const FALLBACK_ICON_KEYS: [&str; FALLBACK_ICON_COUNT] = [
    "move",
    "attack",
    "patrol",
    "stop",
    "hold",
    "gather_gold",
    "gather_lumber",
    "build_menu",
    "cancel",
    "repair",
    "peasant",
    "footman",
    "rifleman",
    "mortar",
    "knight",
    "priest",
    "sorceress",
    "hero_paladin",
    "hero_archmage",
    "town_hall",
    "farm",
    "barracks",
    "smithy",
    "altar_kings",
    "watch_tower",
    "lumber_mill",
    "peon",
    "grunt",
    "troll_axethrower",
    "catapult",
    "raider",
    "shaman",
    "witch_doctor",
    "hero_blademaster",
    "hero_farseer",
    "great_hall",
    "voodoo_lounge",
    "altar_storms",
    "acolyte",
    "ghoul",
    "crypt_fiend",
    "abomination",
    "necromancer",
    "banshee",
    "hero_death_knight",
    "hero_lich",
    "necropolis",
    "crypt",
    "altar_darkness",
    "ziggurat",
    "wisp",
    "archer",
    "huntress",
    "ballista",
    "druid_claw",
    "druid_talon",
    "hero_demon_hunter",
    "hero_moon_priestess",
    "tree_of_life",
    "altar_elders",
    "attack_melee",
    "attack_piercing",
    "attack_siege",
    "attack_magic",
    "attack_hero",
    "armor_medium",
    "armor_heavy",
    "armor_hero",
    "armor_fortified",
    "gold_mine",
    "upkeep",
    "level_badge",
];

/// 每个语义键的有序候选路径（相对 `local_data/textures`）。
fn candidates(key: &str) -> &'static [&'static str] {
    match key {
        "move" => &["ReplaceableTextures/CommandButtons/BTNMove.png"],
        "attack" => &[
            "ReplaceableTextures/CommandButtons/BTNAttack.png",
            "UI/Widgets/Console/Human/infocard-attack-melee.png",
        ],
        "patrol" => &["ReplaceableTextures/CommandButtons/BTNPatrol.png"],
        "stop" => &["ReplaceableTextures/CommandButtons/BTNStop.png"],
        "hold" => &["ReplaceableTextures/CommandButtons/BTNHoldPosition.png"],
        "gather_gold" => &["ReplaceableTextures/CommandButtons/BTNGatherGold.png"],
        "gather_lumber" => &[
            "ReplaceableTextures/CommandButtons/BTNBundleOfLumber.png",
            "UI/Widgets/ToolTips/Human/ToolTipLumberIcon.png",
        ],
        "build_menu" => &["ReplaceableTextures/CommandButtons/BTNHumanBuild.png"],
        "cancel" => &["ReplaceableTextures/CommandButtons/BTNCancel.png"],
        "repair" => &["ReplaceableTextures/CommandButtons/BTNRepair.png"],
        "peasant" => &["ReplaceableTextures/CommandButtons/BTNPeasant.png"],
        "footman" => &["ReplaceableTextures/CommandButtons/BTNFootman.png"],
        "rifleman" => &["ReplaceableTextures/CommandButtons/BTNRifleman.png"],
        "mortar" => &["ReplaceableTextures/CommandButtons/BTNMortarTeam.png"],
        "knight" => &["ReplaceableTextures/CommandButtons/BTNKnight.png"],
        "priest" => &["ReplaceableTextures/CommandButtons/BTNPriest.png"],
        "sorceress" => &["ReplaceableTextures/CommandButtons/BTNSorceress.png"],
        "hero_paladin" => &["ReplaceableTextures/CommandButtons/BTNHeroPaladin.png"],
        "hero_archmage" => &["ReplaceableTextures/CommandButtons/BTNHeroArchMage.png"],
        "town_hall" => &["ReplaceableTextures/CommandButtons/BTNTownHall.png"],
        "farm" => &["ReplaceableTextures/CommandButtons/BTNFarm.png"],
        "barracks" => &["ReplaceableTextures/CommandButtons/BTNHumanBarracks.png"],
        "smithy" => &["ReplaceableTextures/CommandButtons/BTNBlacksmith.png"],
        "altar_kings" => &["ReplaceableTextures/CommandButtons/BTNAltarOfKings.png"],
        "watch_tower" => &["ReplaceableTextures/CommandButtons/BTNHumanWatchTower.png"],
        "lumber_mill" => &["ReplaceableTextures/CommandButtons/BTNHumanLumberMill.png"],
        "peon" => &["ReplaceableTextures/CommandButtons/BTNPeon.png"],
        "grunt" => &["ReplaceableTextures/CommandButtons/BTNGrunt.png"],
        "troll_axethrower" => &[
            "ReplaceableTextures/CommandButtons/BTNTrollAxethrower.png",
            "ReplaceableTextures/CommandButtons/BTNForestTroll.png",
        ],
        "catapult" => &["ReplaceableTextures/CommandButtons/BTNCatapult.png"],
        "raider" => &["ReplaceableTextures/CommandButtons/BTNRaider.png"],
        "shaman" => &["ReplaceableTextures/CommandButtons/BTNShaman.png"],
        "witch_doctor" => &["ReplaceableTextures/CommandButtons/BTNWitchDoctor.png"],
        "hero_blademaster" => &["ReplaceableTextures/CommandButtons/BTNHeroBlademaster.png"],
        "hero_farseer" => &["ReplaceableTextures/CommandButtons/BTNHeroFarseer.png"],
        "great_hall" => &["ReplaceableTextures/CommandButtons/BTNGreatHall.png"],
        "voodoo_lounge" => &["ReplaceableTextures/CommandButtons/BTNVoodooLounge.png"],
        "altar_storms" => &["ReplaceableTextures/CommandButtons/BTNAltarOfStorms.png"],
        "acolyte" => &["ReplaceableTextures/CommandButtons/BTNAcolyte.png"],
        "ghoul" => &["ReplaceableTextures/CommandButtons/BTNGhoul.png"],
        "crypt_fiend" => &["ReplaceableTextures/CommandButtons/BTNCryptFiend.png"],
        "abomination" => &["ReplaceableTextures/CommandButtons/BTNAbomination.png"],
        "necromancer" => &["ReplaceableTextures/CommandButtons/BTNNecromancer.png"],
        "banshee" => &["ReplaceableTextures/CommandButtons/BTNBanshee.png"],
        "hero_death_knight" => &["ReplaceableTextures/CommandButtons/BTNHeroDeathKnight.png"],
        "hero_lich" => &["ReplaceableTextures/CommandButtons/BTNHeroLich.png"],
        "necropolis" => &["ReplaceableTextures/CommandButtons/BTNNecropolis.png"],
        "crypt" => &["ReplaceableTextures/CommandButtons/BTNCrypt.png"],
        "altar_darkness" => &["ReplaceableTextures/CommandButtons/BTNAltarOfDarkness.png"],
        "ziggurat" => &["ReplaceableTextures/CommandButtons/BTNZiggurat.png"],
        "wisp" => &["ReplaceableTextures/CommandButtons/BTNWisp.png"],
        "archer" => &["ReplaceableTextures/CommandButtons/BTNArcher.png"],
        "huntress" => &["ReplaceableTextures/CommandButtons/BTNHuntress.png"],
        "ballista" => &["ReplaceableTextures/CommandButtons/BTNBallista.png"],
        "druid_claw" => &["ReplaceableTextures/CommandButtons/BTNDruidOfTheClaw.png"],
        "druid_talon" => &["ReplaceableTextures/CommandButtons/BTNDruidOfTheTalon.png"],
        "hero_demon_hunter" => &["ReplaceableTextures/CommandButtons/BTNHeroDemonHunter.png"],
        "hero_moon_priestess" => &[
            "ReplaceableTextures/CommandButtons/BTNHeroMoonPriestess.png",
            "ReplaceableTextures/CommandButtons/BTNPriestessOfTheMoon.png",
        ],
        "tree_of_life" => &["ReplaceableTextures/CommandButtons/BTNTreeOfLife.png"],
        "altar_elders" => &["ReplaceableTextures/CommandButtons/BTNAltarOfElders.png"],
        "attack_melee" => &["UI/Widgets/Console/Human/infocard-attack-melee.png"],
        "attack_piercing" => &["UI/Widgets/Console/Human/infocard-attack-piercing.png"],
        "attack_siege" => &["UI/Widgets/Console/Human/infocard-attack-siege.png"],
        "attack_magic" => &["UI/Widgets/Console/Human/infocard-attack-magic.png"],
        "attack_hero" => &["UI/Widgets/Console/Human/infocard-attack-hero.png"],
        "armor_medium" => &["UI/Widgets/Console/Human/infocard-armor-medium.png"],
        "armor_heavy" => &["UI/Widgets/Console/Human/infocard-armor-large.png"],
        "armor_hero" => &["UI/Widgets/Console/Human/infocard-armor-hero.png"],
        "armor_fortified" => &["UI/Widgets/Console/Human/infocard-armor-fortified.png"],
        "gold_mine" => &[
            "ReplaceableTextures/CommandButtons/BTNGoldmine.png",
            "UI/MiniMap/MiniMapIcon/MinimapIconGold.png",
        ],
        "upkeep" => &[
            "UI/Feedback/Resources/ResourceUpkeep.png",
            "UI/Widgets/Console/Human/infocard-supply.png",
        ],
        "level_badge" => &["UI/Buttons/HeroLevel/HeroLevel-Border.png"],
        _ => &[],
    }
}

/// 语义键在定长数组中的下标；未知键返回 `None`。
pub fn fallback_icon_index(key: &str) -> Option<usize> {
    FALLBACK_ICON_KEYS.iter().position(|&name| name == key)
}

/// 从本机 `local_data/textures` 逐键读取回退 PNG；缺项显式记录并跳过。
pub fn load_fallback_icons(root: &Path) -> BTreeMap<&'static str, RgbaImage> {
    let mut loaded = BTreeMap::new();
    for &key in &FALLBACK_ICON_KEYS {
        for relative in candidates(key) {
            let path = root.join(relative);
            match w3_content::load_rgba(&path) {
                Ok(image) => {
                    loaded.insert(key, image);
                    break;
                }
                Err(error) => {
                    log::warn!(
                        target: "w3_client",
                        "fallback icon unavailable: key={} path={} reason=decode_failed error={} scope=presentation_only",
                        key,
                        relative,
                        error
                    );
                }
            }
        }
    }
    log::info!(
        target: "w3_client",
        "fallback command icons loaded: count={} total={} scope=presentation_only",
        loaded.len(),
        FALLBACK_ICON_COUNT
    );
    loaded
}

/// 四字符原版 rawcode → 语义键；属于自研逻辑的分派键，不含资产内容（ADR 0001 §6）。
const UNIT_RAWCODE_ICONS: [(&str, &str); 50] = [
    ("hpea", "peasant"),
    ("hfoo", "footman"),
    ("hrif", "rifleman"),
    ("hmtm", "mortar"),
    ("hkni", "knight"),
    ("hmpr", "priest"),
    ("hsor", "sorceress"),
    ("Hpal", "hero_paladin"),
    ("Hamg", "hero_archmage"),
    ("htow", "town_hall"),
    ("hhou", "farm"),
    ("hbar", "barracks"),
    ("hbla", "smithy"),
    ("halt", "altar_kings"),
    ("hwat", "watch_tower"),
    ("hlum", "lumber_mill"),
    ("opeo", "peon"),
    ("ogru", "grunt"),
    ("otrx", "troll_axethrower"),
    ("ocat", "catapult"),
    ("orai", "raider"),
    ("oshm", "shaman"),
    ("odoc", "witch_doctor"),
    ("Obla", "hero_blademaster"),
    ("Ofar", "hero_farseer"),
    ("ogre", "great_hall"),
    ("ovln", "voodoo_lounge"),
    ("Oalt", "altar_storms"),
    ("uaco", "acolyte"),
    ("ugho", "ghoul"),
    ("ucry", "crypt_fiend"),
    ("uabo", "abomination"),
    ("unec", "necromancer"),
    ("uban", "banshee"),
    ("Udea", "hero_death_knight"),
    ("Ulic", "hero_lich"),
    ("unpl", "necropolis"),
    ("usep", "crypt"),
    ("uaod", "altar_darkness"),
    ("uzig", "ziggurat"),
    ("ewsp", "wisp"),
    ("earc", "archer"),
    ("esen", "huntress"),
    ("ebal", "ballista"),
    ("edoc", "druid_claw"),
    ("edot", "druid_talon"),
    ("Edem", "hero_demon_hunter"),
    ("Emoo", "hero_moon_priestess"),
    ("etol", "tree_of_life"),
    ("ngol", "gold_mine"),
];

/// 按按钮动作 / 目标定义 ID 解析语义图标键；真值图标缺失时用于回退。
pub fn icon_key_for_button(button: &ButtonDef, race: Race) -> Option<&'static str> {
    let raw_key = unit_icon_key(button.def_id);
    match button.command {
        CardCommand::MoveAim => Some("move"),
        CardCommand::AttackAim => Some("attack"),
        CardCommand::PatrolAim => Some("patrol"),
        CardCommand::Stop => Some("stop"),
        CardCommand::HoldPosition => Some("hold"),
        CardCommand::Gather => {
            if button.label.eq_ignore_ascii_case("Gather Lumber") {
                Some("gather_lumber")
            } else {
                Some("gather_gold")
            }
        }
        CardCommand::OpenBuildMenu => Some("build_menu"),
        CardCommand::OpenTrainMenu => Some("repair"),
        CardCommand::CancelTrain => Some("cancel"),
        CardCommand::ShopItem { .. } => Some("gold_mine"),
        CardCommand::TrainUnit { .. } => raw_key.or(match race {
            Race::Human => Some("footman"),
            Race::Orc => Some("grunt"),
            Race::Undead => Some("ghoul"),
            Race::NightElf => Some("archer"),
            Race::Random => None,
        }),
    }
}

/// 由 `DefId` 查四字符 rawcode 对应的语义图标键（稳定序、无哈希迭代）。
pub fn unit_icon_key(def_id: u32) -> Option<&'static str> {
    UNIT_RAWCODE_ICONS
        .iter()
        .find(|(raw, _)| command_card_def_id(raw) == def_id)
        .map(|(_, key)| *key)
}
