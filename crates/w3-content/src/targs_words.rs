//! C14 D1：`targs` 目标格式语义词的规范词表与编译期别名表。
//!
//! 承接 `openwar3`（MIT，固定提交 `f66d2830`）`src/data/abilities.ts:60-67`
//! 的 `TARGET_FLAG_ALIASES` 与 `:131` 的 `normalizeTargetFlags`「一个词表、一个
//! 集合」结构，按 ADR 0001 2026-12-26 复核记录用 Rust 重写等价逻辑、不复制
//! TypeScript 源文件、不引入依赖；格式语义主参考仍按 `UPSTREAM.md` 矩阵 T3。
//!
//! [取舍] 规范词表与别名表是编译期格式语义常量，不是 WC3 数值真值或资产
//! 文件；本机合法导出表的词面全集只作只读统计依据、不冻结进编译期默认
//! 常量（ADR 0004）。词表按字母序稳定序，词的索引即稳定位 `1u64 << index`，
//! 无碰撞、可按位反查；`w3-core` 不得依赖本 crate（ADR 0002），内核侧同
//! 口径词表由 sim-owner 各自定义、由专项回归逐词比对。
//!
//! [取舍] 静态表按 C9 先例不进 `compute_defs_hash`，登记为已知限制；
//! `compute_defs_hash` 的 `write_u64(level.targs_mask)` 布局不变但取值变化，
//! `defs_hash` / golden hash 按新实现如实重取（不沿用 C13 的
//! `0xaf2ac97d2437a5dc`），零新增权威运行态字段、不改三版本号。

/// 规范词表（按字母序稳定序、≤64 词）：索引即稳定位 `1u64 << index`。
///
/// 覆盖本机合法导出 `targs1..4` 列 27 个不同词面中除 `ally` 外的 26 个
/// 规范词面，以及上游别名右值目标词 `allies` / `sapper` / `terrain`；
/// `ally` 只是别名 key，由 [`TARGS_ALIASES`] 归一到 `allies`、不占规范位，
/// 不把 key 当规范词。词面属格式语义词、不是数值真值（ADR 0004）。
pub const TARGS_CANON_WORDS: &[&str] = &[
    "air",
    "alive",
    "allies",
    "ancient",
    "bridge",
    "dead",
    "debris",
    "enemy",
    "friend",
    "ground",
    "hero",
    "invu",
    "item",
    "mechanical",
    "neutral",
    "nonancient",
    "nonhero",
    "nonsapper",
    "notself",
    "organic",
    "player",
    "sapper",
    "self",
    "structure",
    "terrain",
    "tree",
    "vuln",
    "wall",
    "ward",
];

/// 规范词数（≤64），由词表长度派生；是位序上界与去重集合长度。
/// 别名 key 不占规范位，`ally` 归一到 `allies`，词序顺延后仍是稳定位。
pub const TARGS_WORD_COUNT: usize = TARGS_CANON_WORDS.len();

/// 短 / 长别名到规范词（按 key 字母序稳定序）。
///
/// 右值 MUST 是 [`TARGS_CANON_WORDS`] 内的规范词；`allies` 是上游自映射，
/// 保留以对齐「一个词表、一个集合」结构；别名归一属格式语义判断 [取舍]。
pub const TARGS_ALIASES: &[(&str, &str)] = &[
    ("aliv", "alive"),
    ("alli", "allies"),
    ("allies", "allies"),
    ("ally", "allies"),
    ("debr", "debris"),
    ("enem", "enemy"),
    ("enemies", "enemy"),
    ("grou", "ground"),
    ("invulnerable", "invu"),
    ("mech", "mechanical"),
    ("neut", "neutral"),
    ("nonh", "nonhero"),
    ("nots", "notself"),
    ("orga", "organic"),
    ("play", "player"),
    ("playerunits", "player"),
    ("stru", "structure"),
    ("terr", "terrain"),
    ("vulnerable", "vuln"),
];

/// 查编译期别名表归一到规范词；未命中保原词。
pub fn canon_targs_word(word: &str) -> &str {
    TARGS_ALIASES
        .iter()
        .find(|(key, _)| *key == word)
        .map_or(word, |(_, canon)| *canon)
}
