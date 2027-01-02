//! P1 内容读取层：把上游 `godot_warcraft3` 导出的 JSON 转成中立的 Rust 结构。
//!
//! 范围（ADR 0003 的 P1）：读取 `map-parsed/<slug>/`（地形高度场、单位与装饰物摆放）
//! 以及本机导出的 `*.yaml` 表。**本 crate 不含任何原生 MPQ、SLK、MDX 或 W3X
//! 解析器**——该步骤由上游的 Node 工具负责。
//!
//! ## 确定性边界（ADR 0002）
//!
//! 本 crate 中的坐标是上游 JSON 的原始 `f64` 值，属于**冻结输入数据**，
//! 不是权威模拟状态：绝不进入快照或状态哈希，且 `w3-core` 不依赖本 crate。
//! P2 必须先冻结明确的舍入规则，再把这些值转换为 `SimFixed` 送入模拟。
//!
//! ## 冻结定义（P5）
//!
//! `definitions` 模块把 SLK 中立行转换成单位 / 技能 / 物品 / 升级的冻结定义，
//! 并计算确定性的内容哈希。这些结构同样是中立、纯整数的读取结果，不含
//! `SimFixed`、不依赖 `w3-core`；由 app 层在冻结边界转换后注入对局。
//!
//! ## 命令卡与 UI 真值段（`command_card_truth`）
//!
//! `CommandCardTruth` 从导出表派生表现层只读的分族集合、生产者 / 工人映射与
//! 可选格位 / 热键 / 图标路径；缺列保持中性，不进 `w3-core` 权威状态 / 哈希 /
//! 快照（ADR 0001 / ADR 0002 / ADR 0004 / R13.1）。
//!
//! ## 资产边界（ADR 0001）
//!
//! 本 crate 只包含读取器。它读取的 JSON 派生自玩家本机合法获得的经典客户端，
//! 必须留在本机；其中任何文件都不得提交进本仓库。测试使用合成 fixture。

pub mod command_card_truth;
pub mod definitions;
pub mod gltf;
pub mod heightfield;
pub mod load;
pub mod melee_opening;
pub mod metadata;
pub mod model_index;
pub mod placements;
pub mod table;
pub mod targs_words;
pub mod texture_array;
pub mod textures;

pub use command_card_truth::{CommandCardTruth, command_card_def_id};
pub use definitions::{
    AbilityBehaviorRow, AbilityCatalogRow, AbilityDef, AbilityLevelRow, AbilityMetaSlotRow,
    BEHAVIOR_BIT_AREA_DAMAGE, BEHAVIOR_BIT_CHANNEL, BEHAVIOR_BIT_DAMAGE, BEHAVIOR_BIT_DISPEL,
    BEHAVIOR_BIT_POINT_TARGET, BEHAVIOR_BIT_REVEAL, BEHAVIOR_BIT_SUMMON_UNIT, CONTENT_HASH_SCHEMA,
    ConstantsPatch, DefinitionError, DefinitionKind, DefinitionTables, DestructableRow,
    FrozenDefinitions, ItemDef, MechanismValues, ShopShelfRow, UnitCombatTypeRow, UnitDef,
    UnitRoleRow, UpgradeDef, from_slk_tables,
};
pub use gltf::{
    GeosetFilter, GltfError, ModelMesh, SubMesh, Wc3Model, Wc3ModelPivot, Wc3ModelSource,
    load_gltf, load_gltf_seasonal, load_wc3_gltf, parse_gltf, resolve_seasonal_texture,
};
pub use heightfield::{CenterOffset, HeightfieldError, TerrainHeightfield};
pub use load::{ContentError, ParsedMap, load_map, load_table};
pub use model_index::{ENTITY_MODEL_FILES, ModelCatalog, ModelClass, ModelIndexError};
pub use placements::{
    DoodadPlacement, DoodadsFile, PlacementError, Position3, UnitPlacement, UnitsFile,
};
pub use table::{SlkTable, TableError};
pub use targs_words::{TARGS_ALIASES, TARGS_CANON_WORDS, TARGS_WORD_COUNT};
pub use texture_array::{
    MAX_TEXTURE_LAYERS, TEXTURE_LAYER_SIZE, TextureArray, TextureArrayBuilder, push_path,
    resize_nearest,
};
pub use textures::{LORDAERON_SUMMER_FILES, RgbaImage, TextureError, load_rgba, load_tileset};
