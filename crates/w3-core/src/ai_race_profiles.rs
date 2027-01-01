//! 经典四族 AI 策略表与按族稳定分派（伞 change 子 change 8）。
//!
//! 只读对照（伞 change 总纲 K12 / 固定提交 `f66d2830`）：
//! `openwar3/src/ai/human.ts`、`openwar3/src/ai/orc.ts`、`openwar3/src/ai/elf.ts`、
//! `openwar3/src/ai/undead.ts`（四族 `.ts` 是 `human.ai` / `orc.ai` /
//! `elf.ai` / `undead.ai` 的逐行移植）、`openwar3/src/ai/index.ts:6-9,67-87`
//! （`AI_SCRIPT_RACES` / `AI_SCRIPT_FOR`，暗夜脚本名是 `elf.ai`）、
//! `openwar3/docs/melee-ai.md:16-25`（三层表）。业务规则 `R12.7` / `R12.2` /
//! `R1.1` / `R9.3` / `R3.2`，1.0 范围 `S1` / `S3`。
//!
//! 经典四族 `human` / `orc` / `elf` / `undead` 为**主参考**；Computer+
//! `src/ai/plus/{profile,plan,power,races}.ts` 与 `docs/computer-plus.md`
//! 的 `PlusProfile` 只作工程手法对照，其原创数值 MUST NOT 冒充经典四族 /
//! 经典三档语义真值。四字符 rawcode 一类语义标签属 ADR 0001 允许的引擎
//! 自研逻辑常量，不是暴雪资产。策略行只由既有 build array 消费
//! （`ai_build_order_rules`），MUST NOT 另立第二套建造决策源；不新增权威
//! 运行态字段、不进哈希 / 快照 / `first_difference()`、不 bump 三版本号
//! （ADR 0001 / 0002 / 0004）。**数值真值 `[待核]`，按 ADR 0004 运行时读
//! 本机合法导出表注入**，本表的行码 / 技能序 / 采集切分一律合成中性形状。

/// 一条四族策略形状记录。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct RaceProfile {
    /// 稳定族码（1..=4，升序、无重复）。
    pub race_code: u8,
    /// 经典脚本名（暗夜 MUST 为 `elf.ai`）。
    pub script_label: &'static str,
    /// 英雄池语义标签（四字符 rawcode 一类，只作对照）。
    pub hero_pool: &'static [&'static str],
    /// 建造行码（指向 `BUILD_ORDER_RULES.code` 稳定键）。
    pub build_rows: &'static [u8],
    /// 技能数组形状（等级序，真值 `[待核]`）。
    pub skill_order: &'static [u8],
    /// 采集切分形状（指向 `HARVEST_SLICES.code` 稳定键，累积有序）。
    pub harvest_split: &'static [u8],
}

/// 经典四族策略静态表（按稳定族码升序、无重复）。
pub const RACE_PROFILES: &[RaceProfile] = &[
    RaceProfile {
        race_code: 1,
        script_label: "human.ai",
        hero_pool: &["Hamg", "Hpal", "Hmkg", "Hblm"],
        build_rows: &[1, 2, 3, 4],
        skill_order: &[1, 2, 1, 3],
        harvest_split: &[1, 2],
    },
    RaceProfile {
        race_code: 2,
        script_label: "orc.ai",
        hero_pool: &["Obla", "Ofar", "Otch", "Oshd"],
        build_rows: &[1, 2, 3, 5],
        skill_order: &[1, 1, 2, 3],
        harvest_split: &[1, 2, 3],
    },
    RaceProfile {
        race_code: 3,
        script_label: "elf.ai",
        hero_pool: &["Ekee", "Emoo", "Edem", "Ewar"],
        build_rows: &[1, 2, 3, 6],
        skill_order: &[1, 2, 3, 1],
        harvest_split: &[1, 2],
    },
    RaceProfile {
        race_code: 4,
        script_label: "undead.ai",
        hero_pool: &["Udea", "Ulic", "Udro", "Ukre"],
        build_rows: &[1, 2, 3, 7],
        skill_order: &[1, 2, 1, 3],
        harvest_split: &[1, 2, 3],
    },
];

/// 精确查表：未知族码显式返回 `None`，不静默回落默认族。
pub fn race_profile(code: u8) -> Option<&'static RaceProfile> {
    RACE_PROFILES
        .iter()
        .find(|profile| profile.race_code == code)
}

#[cfg(test)]
#[path = "ai_race_profiles_tests.rs"]
mod tests;
