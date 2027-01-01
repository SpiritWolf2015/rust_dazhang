//! 确定性外部 AI 命令源（design D3 / D5）。
//!
//! 按冻结帧号预生成对手的玩法命令，全部经 `submit_gameplay_command` 提交；
//! 不扩展 `w3-core::run_ai`、不新增权威状态。这些是**外部**命令，带固定的
//! `ExecuteFrame` / `PlayerId` / `Sequence`，完整重放注入同一脚本即可复现，
//! 不会被当作内部 AI 命令二次注入。
//!
//! P8.1（design D5）：在既有采集 / 训练 / 骚扰之外，增加训练人族新单位、
//! 施放英雄主动技能、研发攻防升级三类命令，全部是 `GameplayCommandKind`
//! 既有变体；新类别 `DefId` 经装配层 [`MeleeSetup::category_def_ids`]
//! 查表得到，MUST NOT 写入 `w3-core` 的 `Player` / `RtsMatch`。
//!
//! P8.2（design D5 / D3）：技能 / 升级 ID 不再硬编码，改由
//! `defs.rs::Race` 的只读分派方法（`hero_ability` / `harass_ability` /
//! `weapons_upgrade` / `armor_upgrade`）按种族取用。仍是帧冻结外部命令、
//! 不新增权威状态 / 命令变体。
//!
//! P8.3（design D2 / C3）：命令源按 **AI 自身种族** `setup.ai_race` 取
//! 训练目标 [`MeleeSetup::ai_category_def_ids`] 与技能 / 升级 ID，使
//! `AI_PLAYER` 的训练 / 施法 / 研发 `DefId` 落在 AI 族段（此前误用本地
//! 族 `setup.race` 与本地份绑定，与按 `ai_race` 段装配的 AI 实体错配）。
//! 默认 [`MeleeSetup::new`] 是「本地人族 / AI 兽族」，故 `horizon > 0`
//! 的 AI 命令落兽族段是预期；不冒充「默认脚本仍是人族段」。仍是外部帧
//! 冻结命令、`SetAi { enabled: false }` 关内核 `run_ai`、按
//! `(execute_frame, player_id, sequence)` 稳定排序、不新增权威状态。
//!
//! P9 / Q1'（tasks 3.2）：`Race` 扩为四变体后，本函数按 `ai_race` 经
//! [`MeleeSetup::ai_category_def_ids`] 与 `Race::{hero_ability,
//! harass_ability, weapons_upgrade, armor_upgrade}` 只读分派，使不死 /
//! 暗夜 AI 训练 / 施法 / 研发命令的 `DefId` 自动落在 `3xx` / `4xx` 段；
//! 命令面仍是既有 `GameplayCommandKind` 码 1–23（既有字节不变）、
//! 不启用内核 `run_ai`、不新增权威状态 / 命令变体。
//!
//! P11（Q7 / D7）：上列「不新增权威状态 / 命令变体」描述的是**本 AI
//! 脚本自身**的当期范围，不是禁止内核扩展。P11 在 `w3-core` 把
//! `EffectKind` 扩到 13 变体并只追加点 / 范围 / 方向技能命令变体
//! （kind 码 37 起），但本期不含 AI 自主施法、不改本只读夹具取
//! `Cast` 目标 ID 的方式，`SetAi { enabled: false }` 仍关闭内核
//! `run_ai`；本模块仍只提交既有命令面（design 结论 4 / D7）。
//!
//! P20 批次 B（change `p20-fnv-melee-rewrite`）：目标 `DefId` 与实体布局
//! 抽成装配层只读数据 [`AiScriptTargets`] / [`AiLayout`]（定义于
//! `setup.rs`），`new` 作为 A 组合成夹具兼容入口逐字节不变、委托
//! `assemble`，新增 `from_definitions` 从当前对局 `FrozenDefinitions` 按
//! 「分类登记 + 稳定序」取键作为 FNV 单路径接缝。本模块生产代码 MUST NOT
//! 引用任何合成整数段常量（`decision-memo.md` C11 B 组 / `tasks.md` 2.1）。

use w3_core::{Frame, FrozenDefinitions, GameplayCommand, GameplayCommandKind};

use crate::melee::setup::{AI_PLAYER, AiLayout, AiScriptTargets, MeleeSetup};

/// AI 决策周期（整数逻辑帧）。
const DECISION_PERIOD: u64 = 60;
/// 骚扰周期：每若干个决策周期让主城施放一次技能，形成周期性进攻。
const HARASS_PERIOD: u64 = 4;
/// 英雄主动技能周期：每若干个决策周期施放一次新增技能（R6 / R7.6）。
const HERO_CAST_PERIOD: u64 = 2;
/// 研发周期：每若干个决策周期研发一项攻 / 防升级（R4.4）。
const RESEARCH_PERIOD: u64 = 3;

/// 一局中预生成的 AI 外部命令脚本。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AiScript {
    /// 按 `(execute_frame, player_id, sequence)` 升序排列。
    pub commands: Vec<GameplayCommand>,
}

impl AiScript {
    /// A 组合成夹具兼容入口（`p20` 批次 B / `decision-memo.md` C11 A 组）。
    ///
    /// 签名与命令字节逐字节不变：`tests/melee_loop.rs` /
    /// `tests/melee_loop_stages.rs` / `tests/gold_mine_assembly.rs` 与
    /// 本文件 `#[cfg(test)]` 内联测试都按既有 `DefId` / 帧 / 序列断言。
    /// 目标 `DefId` 与实体布局由装配层 [`MeleeSetup`] 派生后交给
    /// [`Self::assemble`]；本入口不引用任何合成整数段常量。
    pub fn new(setup: &MeleeSetup, horizon_frames: u64) -> Self {
        Self::assemble(setup.ai_script_targets(), setup.ai_layout(), horizon_frames)
    }

    /// FNV 单路径装配接缝（`p20` 批次 B）：目标 `DefId` 从当前对局
    /// [`FrozenDefinitions`] 按「分类登记 + 稳定序」取键，实体布局由装配层
    /// 按对局真实摆放派生。MUST NOT 引用合成整数段常量；未命中定义 MUST
    /// 显式报错、不静默回退合成默认（ADR 0001 / 0004 / R12.7 / R13.1）。
    ///
    /// 返回的 `commands` 供 `MeleeDriver::from_real_match` 的 `ai_commands`
    /// 参数使用，使 FNV 空间可玩对局的 AI 命令目标全部落在同一
    /// `FrozenDefinitions` 键集合内（`specs/fnv-melee-assembly/spec.md`
    /// 「FNV 空间装配全链路同源」Scenario）。
    pub fn from_definitions(
        defs: &FrozenDefinitions,
        layout: AiLayout,
        horizon_frames: u64,
    ) -> Result<Self, String> {
        let targets = AiScriptTargets::from_definitions(defs)?;
        Ok(Self::assemble(targets, layout, horizon_frames))
    }

    /// 帧冻结外部命令生成核心（两条路径共用，逐字节等价于改动前
    /// `AiScript::new`）。
    ///
    /// 全部 AI 外部命令在开局**一次性入队**，带固定的 `ExecuteFrame` /
    /// `PlayerId` / `Sequence`，由内核按帧冻结执行（ADR 0002）；命令面、
    /// `SetAi` / `Leave`、排序键、`horizon_frames < DECISION_PERIOD` 为空
    /// 的隔离行为全部不变。两条路径唯一差别是目标 `DefId` 与实体布局的
    /// 来源：A 组为合成夹具装配绑定，FNV 为当前对局冻结定义 + 真实摆放。
    fn assemble(targets: AiScriptTargets, layout: AiLayout, horizon_frames: u64) -> Self {
        let mut commands = Vec::new();
        // 序列 1 已由开局 `Gather` 占用。
        let mut sequence = 2u32;
        let mut frame = DECISION_PERIOD;
        let mut period_index = 0u64;

        while frame <= horizon_frames {
            // 既有：AI 农民采集。`mine` 由装配层按对局真实摆放派生，
            // 使块二十一的单矿上限 / 储量耗尽在 AI 脚本里生效。
            for &unit in &layout.ai_peasants {
                commands.push(GameplayCommand::new(
                    Frame::new(frame),
                    AI_PLAYER,
                    sequence,
                    GameplayCommandKind::Gather {
                        unit,
                        mine: layout.ai_mine,
                    },
                ));
                sequence += 1;
            }
            // 既有：主城训练基线士兵目标。
            commands.push(GameplayCommand::new(
                Frame::new(frame + 1),
                AI_PLAYER,
                sequence,
                GameplayCommandKind::Train {
                    producer: layout.ai_hall,
                    unit_def: targets.soldier,
                    is_building: false,
                },
            ));
            sequence += 1;

            // 按三类目标周期轮转训练（远程 / 反重甲 / 英雄），走既有
            // `Train` 命令面（R4.3 / design D2）。
            let new_unit = match period_index % 3 {
                0 => targets.ranged,
                1 => targets.siege,
                _ => targets.hero,
            };
            commands.push(GameplayCommand::new(
                Frame::new(frame + 1),
                AI_PLAYER,
                sequence,
                GameplayCommandKind::Train {
                    producer: layout.ai_hall,
                    unit_def: new_unit,
                    is_building: false,
                },
            ));
            sequence += 1;

            // 研发攻 / 防升级（交替），走既有 `Research` 路径（R4.4）。
            if period_index % RESEARCH_PERIOD == 0 {
                let upgrade = if (period_index / RESEARCH_PERIOD) % 2 == 0 {
                    targets.weapons_upgrade
                } else {
                    targets.armor_upgrade
                };
                commands.push(GameplayCommand::new(
                    Frame::new(frame + 1),
                    AI_PLAYER,
                    sequence,
                    GameplayCommandKind::Research { upgrade },
                ));
                sequence += 1;
            }

            // 既有：周期性以骚扰技能骚扰玩家主城（design D5）。
            if period_index > 0 && period_index % HARASS_PERIOD == 0 {
                commands.push(GameplayCommand::new(
                    Frame::new(frame + 2),
                    AI_PLAYER,
                    sequence,
                    GameplayCommandKind::Cast {
                        caster: layout.ai_hall,
                        ability: targets.harass_ability,
                        target: layout.local_hall,
                    },
                ));
                sequence += 1;
            }

            // 周期性施放英雄主动技能，走既有 `Cast` 命令面（R6 / R7.6）。
            if period_index > 0 && period_index % HERO_CAST_PERIOD == 0 {
                commands.push(GameplayCommand::new(
                    Frame::new(frame + 2),
                    AI_PLAYER,
                    sequence,
                    GameplayCommandKind::Cast {
                        caster: layout.ai_hall,
                        ability: targets.hero_ability,
                        target: layout.local_hall,
                    },
                ));
                sequence += 1;
            }

            frame += DECISION_PERIOD;
            period_index += 1;
        }

        if period_index > 0 {
            // `SetAi`：复用既有命令面声明 AI 席位由外部帧冻结脚本驱动，
            // `enabled: false` 显式关闭内核内部 `run_ai`（design D5 单一命令源，
            // 避免内部 AI 对空闲单位额外发采集命令）；不新增权威状态。
            commands.push(GameplayCommand::new(
                Frame::new(1),
                AI_PLAYER,
                sequence,
                GameplayCommandKind::SetAi { enabled: false },
            ));
            sequence += 1;
            // `Leave`：规划窗口末尾的确定性离席 / 结算命令（R11.3 / R12.7），
            // 帧号落在最后一个决策周期之后，不干预窗口内的经济 / 战斗。
            let settle_frame = frame - DECISION_PERIOD + 2;
            commands.push(GameplayCommand::new(
                Frame::new(settle_frame),
                AI_PLAYER,
                sequence,
                GameplayCommandKind::Leave { player: AI_PLAYER },
            ));
        }

        commands.sort_by_key(|command| {
            (
                command.execute_frame.value(),
                command.player_id,
                command.sequence,
            )
        });
        Self { commands }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::{BTreeMap, BTreeSet};

    use w3_core::DefId;

    use super::*;
    // A 组合成夹具白名单（`decision-memo.md` C11）：内联回归经 `use super::*`
    // 取用 `AiScript` 与常量；批次 B 把生产段的 `CATEGORY_*` / `SOLDIER`
    // 引用清零后，这些夹具所需的合成段常量在本模块内显式导入、行为不变。
    use crate::melee::defs::{
        ABILITY, CATEGORY_ALTAR, CATEGORY_FARM, CATEGORY_HERO, CATEGORY_RANGED, CATEGORY_SIEGE,
        CATEGORY_SMITHY, HERO_ABILITY, HUMAN_HERO, HUMAN_RANGED, HUMAN_SIEGE,
        NIGHT_ELF_HERO_ABILITY, NIGHT_ELF_UPGRADE_ARMOR, NIGHT_ELF_UPGRADE_WEAPONS, ORC_ALTAR,
        ORC_BARRACKS, ORC_FARM, ORC_HERO, ORC_HERO_ABILITY, ORC_RANGED, ORC_SIEGE, ORC_SMITHY,
        ORC_SOLDIER, ORC_UPGRADE_ARMOR, ORC_UPGRADE_WEAPONS, Race, SOLDIER, UNDEAD_HERO_ABILITY,
        UNDEAD_UPGRADE_ARMOR, UNDEAD_UPGRADE_WEAPONS, UPGRADE_ARMOR, UPGRADE_WEAPONS,
    };

    /// P9 / Q1' 十六组合（本地族, AI 族）：四族 4×4 笛卡尔积，含同族组合。
    const COMBINATIONS: [(Race, Race); 16] = [
        (Race::Human, Race::Human),
        (Race::Human, Race::Orc),
        (Race::Human, Race::Undead),
        (Race::Human, Race::NightElf),
        (Race::Orc, Race::Human),
        (Race::Orc, Race::Orc),
        (Race::Orc, Race::Undead),
        (Race::Orc, Race::NightElf),
        (Race::Undead, Race::Human),
        (Race::Undead, Race::Orc),
        (Race::Undead, Race::Undead),
        (Race::Undead, Race::NightElf),
        (Race::NightElf, Race::Human),
        (Race::NightElf, Race::Orc),
        (Race::NightElf, Race::Undead),
        (Race::NightElf, Race::NightElf),
    ];

    #[test]
    fn script_is_deterministic_and_ordered() {
        let setup = MeleeSetup::new();
        let script = AiScript::new(&setup, 600);
        assert!(!script.commands.is_empty());
        assert_eq!(script, AiScript::new(&setup, 600));
        assert!(script.commands.windows(2).all(|pair| {
            (
                pair[0].execute_frame.value(),
                pair[0].player_id,
                pair[0].sequence,
            ) <= (
                pair[1].execute_frame.value(),
                pair[1].player_id,
                pair[1].sequence,
            )
        }));
        assert!(script.commands.iter().all(|c| c.player_id == AI_PLAYER));
        assert!(
            script
                .commands
                .iter()
                .all(|c| c.execute_frame.value() <= 602)
        );
    }

    #[test]
    fn script_contains_gather_train_and_harass() {
        let setup = MeleeSetup::new();
        let script = AiScript::new(&setup, 1200);
        assert!(
            script
                .commands
                .iter()
                .any(|c| matches!(c.kind, GameplayCommandKind::Gather { .. }))
        );
        assert!(
            script
                .commands
                .iter()
                .any(|c| matches!(c.kind, GameplayCommandKind::Train { .. }))
        );
        assert!(
            script
                .commands
                .iter()
                .any(|c| matches!(c.kind, GameplayCommandKind::Cast { .. }))
        );
    }

    /// P8.3（design D2 / tasks 2.4）：AI 族为**人族**时脚本含指向新增
    /// `UnitDef` 的 `Train`、指向新增 `AbilityDef` 的 `Cast`、指向新增
    /// `UpgradeDef` 的 `Research`，以及 `Gather` / `SetAi` / `Leave`，
    /// 且全部 `player_id` 为 AI 玩家。此前用 `MeleeSetup::new()` 断言人族
    /// 段，默认 AI 变兽族后已失真；改显式装配「本地兽族 / AI 人族」，
    /// 按实际 `ai_race` 取 AI 份绑定，不冒充「默认脚本仍是人族段」。
    #[test]
    fn script_contains_human_ai_race_new_category_commands() {
        let setup = MeleeSetup::with_races(Race::Orc, Race::Human);
        assert_eq!(setup.race, Race::Orc, "reason=local_race_is_orc");
        assert_eq!(setup.ai_race, Race::Human, "reason=ai_race_is_human");
        let script = AiScript::new(&setup, 1200);
        // AI 脚本的训练目标来自 AI 份绑定（人族 1xx），不是本地兽族份。
        let catalog = setup.ai_category_def_ids();
        assert_eq!(
            catalog[&CATEGORY_RANGED], HUMAN_RANGED,
            "reason=ai_catalog_human"
        );
        assert_eq!(
            catalog[&CATEGORY_SIEGE], HUMAN_SIEGE,
            "reason=ai_catalog_human"
        );
        assert_eq!(
            catalog[&CATEGORY_HERO], HUMAN_HERO,
            "reason=ai_catalog_human"
        );
        let new_units = [
            catalog[&CATEGORY_RANGED],
            catalog[&CATEGORY_SIEGE],
            catalog[&CATEGORY_HERO],
        ];

        assert!(
            script.commands.iter().any(|c| matches!(
                c.kind,
                GameplayCommandKind::Train { unit_def, .. } if new_units.contains(&unit_def)
            )),
            "reason=missing_train_pointing_to_new_unit_def"
        );
        assert!(
            script.commands.iter().any(|c| matches!(
                c.kind,
                GameplayCommandKind::Cast { ability, .. } if ability == HERO_ABILITY
            )),
            "reason=missing_cast_pointing_to_new_ability_def"
        );
        assert!(
            script.commands.iter().any(|c| matches!(
                c.kind,
                GameplayCommandKind::Research { upgrade }
                    if upgrade == UPGRADE_WEAPONS || upgrade == UPGRADE_ARMOR
            )),
            "reason=missing_research_pointing_to_new_upgrade_def"
        );
        // AI 人族脚本 MUST NOT 泄漏兽族段的技能 / 升级 / 新单位 ID。
        assert!(
            !script.commands.iter().any(|c| matches!(
                c.kind,
                GameplayCommandKind::Cast { ability, .. } if ability == ORC_HERO_ABILITY
            )),
            "reason=orc_ability_leaked_into_human_ai_script"
        );
        assert!(
            !script.commands.iter().any(|c| matches!(
                c.kind,
                GameplayCommandKind::Train { unit_def, .. } if unit_def == ORC_RANGED
            )),
            "reason=orc_unit_leaked_into_human_ai_script"
        );
        assert!(
            script
                .commands
                .iter()
                .any(|c| matches!(c.kind, GameplayCommandKind::SetAi { .. }))
        );
        assert!(
            script
                .commands
                .iter()
                .any(|c| matches!(c.kind, GameplayCommandKind::Leave { .. }))
        );
        assert!(
            script.commands.iter().all(|c| c.player_id == AI_PLAYER),
            "reason=all_commands_belong_to_ai_player"
        );
    }

    /// 帧冻结外部命令：同一脚本构造可重复，且 `ExecuteFrame` 与构造次数无关。
    #[test]
    fn script_is_frame_frozen_not_clock_driven() {
        let setup = MeleeSetup::new();
        let a = AiScript::new(&setup, 300);
        let b = AiScript::new(&setup, 300);
        assert_eq!(a, b);
        assert_eq!(AiScript::new(&setup, 0).commands.len(), 0);
        // 序列在同一 `(execute_frame, player_id)` 内唯一，排序键稳定。
        let mut seen = std::collections::BTreeSet::new();
        for command in &a.commands {
            assert!(
                seen.insert((
                    command.execute_frame.value(),
                    command.player_id,
                    command.sequence,
                )),
                "reason=sort_key_must_be_unique"
            );
        }
    }

    /// P8.3（design D2 / tasks 2.4）：AI 族为**兽族**时脚本训练兽族新单位 /
    /// 施放兽族英雄技能 / 研发兽族升级，由 `ai_race` 只读分派与 **AI 份**
    /// 绑定查表产出，MUST NOT 出现人族段的技能 / 升级 ID。此前用
    /// `with_race(Orc)` 断言兽族脚本（本地兽族），默认改为「本地兽族 /
    /// AI 人族」后 AI 命令落人族段已失真；改用 `MeleeSetup::new()`
    /// （本地人族 / AI 兽族）按实际 `ai_race` 断言，不静默放宽。
    #[test]
    fn script_contains_orc_ai_race_new_category_commands() {
        let setup = MeleeSetup::new();
        assert_eq!(setup.race, Race::Human, "reason=local_race_is_human");
        assert_eq!(setup.ai_race, Race::Orc, "reason=ai_race_is_orc");
        let script = AiScript::new(&setup, 1200);
        // AI 脚本的训练目标来自 AI 份绑定（兽族 2xx），不是本地人族份。
        let catalog = setup.ai_category_def_ids();
        let orc_new_units = [ORC_RANGED, ORC_SIEGE, ORC_HERO];

        // 训练目标来自装配层绑定、且已替换占位（不再是 ORC_SOLDIER / ORC_BARRACKS）。
        assert_eq!(catalog[&CATEGORY_RANGED], ORC_RANGED);
        assert_eq!(catalog[&CATEGORY_SIEGE], ORC_SIEGE);
        assert_eq!(catalog[&CATEGORY_FARM], ORC_FARM);
        assert_eq!(catalog[&CATEGORY_ALTAR], ORC_ALTAR);
        assert_eq!(catalog[&CATEGORY_SMITHY], ORC_SMITHY);
        assert_eq!(catalog[&CATEGORY_HERO], ORC_HERO);
        assert!(
            script.commands.iter().any(|c| matches!(
                c.kind,
                GameplayCommandKind::Train { unit_def, .. } if orc_new_units.contains(&unit_def)
            )),
            "reason=missing_train_pointing_to_orc_new_unit_def"
        );
        // 施放兽族英雄技能、研发兽族升级。
        assert!(
            script.commands.iter().any(|c| matches!(
                c.kind,
                GameplayCommandKind::Cast { ability, .. } if ability == ORC_HERO_ABILITY
            )),
            "reason=missing_cast_pointing_to_orc_ability_def"
        );
        assert!(
            script.commands.iter().any(|c| matches!(
                c.kind,
                GameplayCommandKind::Research { upgrade }
                    if upgrade == ORC_UPGRADE_WEAPONS || upgrade == ORC_UPGRADE_ARMOR
            )),
            "reason=missing_research_pointing_to_orc_upgrade_def"
        );
        // 兽族脚本 MUST NOT 泄漏人族段的技能 / 升级 ID（按族分派生效）。
        assert!(
            !script.commands.iter().any(|c| matches!(
                c.kind,
                GameplayCommandKind::Cast { ability, .. } if ability == HERO_ABILITY
            )),
            "reason=human_ability_leaked_into_orc_script"
        );
        assert!(
            !script.commands.iter().any(|c| matches!(
                c.kind,
                GameplayCommandKind::Research { upgrade }
                    if upgrade == UPGRADE_WEAPONS || upgrade == UPGRADE_ARMOR
            )),
            "reason=human_upgrade_leaked_into_orc_script"
        );
        assert!(
            script.commands.iter().all(|c| c.player_id == AI_PLAYER),
            "reason=all_commands_belong_to_ai_player"
        );
    }

    /// P8.3（design D2 / tasks 2.4 / `design.md` Risks）：默认
    /// [`MeleeSetup::new`] 是「本地人族 / AI 兽族」，`horizon > 0` 路径的
    /// AI 命令按 `ai_race` 落兽族段是**预期**；断言按实际 `ai_race` 更新
    /// 口径，不冒充「默认脚本仍是人族段」。测试名由
    /// `default_script_keeps_human_ability_and_upgrade_ids` 重命名使其如实。
    #[test]
    fn default_script_uses_ai_race_orc_ability_and_upgrade_ids() {
        let setup = MeleeSetup::new();
        let script = AiScript::new(&setup, 1200);
        assert_eq!(setup.race, Race::Human, "reason=default_local_race_human");
        assert_eq!(setup.ai_race, Race::Orc, "reason=default_ai_race_orc");
        assert!(
            script.commands.iter().any(|c| matches!(
                c.kind,
                GameplayCommandKind::Cast { ability, .. } if ability == ORC_HERO_ABILITY
            )),
            "reason=default_ai_hero_ability_is_orc"
        );
        assert!(
            script.commands.iter().any(|c| matches!(
                c.kind,
                GameplayCommandKind::Research { upgrade }
                    if upgrade == ORC_UPGRADE_WEAPONS || upgrade == ORC_UPGRADE_ARMOR
            )),
            "reason=default_ai_upgrade_ids_are_orc"
        );
        // 默认 AI 兽族脚本 MUST NOT 泄漏本地人族段的技能 / 升级 ID。
        assert!(
            !script.commands.iter().any(|c| matches!(
                c.kind,
                GameplayCommandKind::Cast { ability, .. } if ability == HERO_ABILITY
            )),
            "reason=human_ability_must_not_leak_into_default_ai_script"
        );
        assert!(
            !script.commands.iter().any(|c| matches!(
                c.kind,
                GameplayCommandKind::Research { upgrade }
                    if upgrade == UPGRADE_WEAPONS || upgrade == UPGRADE_ARMOR
            )),
            "reason=human_upgrade_must_not_leak_into_default_ai_script"
        );
    }

    /// 某族 AI 命令目标的允许集合：六个新类别 `DefId` + 英雄主动技能 +
    /// 攻 / 防升级（类别内唯一 ID）。两族共用的基线 `SOLDIER`（1）与
    /// 骚扰技能 `ABILITY`（10）不在集合中，由断言单独放行。
    fn ai_race_def_id_set(race: Race) -> BTreeSet<DefId> {
        let mut ids: BTreeSet<DefId> = race.category_def_ids().values().copied().collect();
        ids.insert(race.hero_ability());
        ids.insert(race.weapons_upgrade());
        ids.insert(race.armor_upgrade());
        ids
    }

    /// 某族 `units` 段位（P9 五段中的四族段：人族 1xx / 兽族 2xx /
    /// 不死 3xx / 暗夜 4xx）。
    fn ai_race_segment(race: Race) -> std::ops::Range<DefId> {
        match race {
            Race::Human => 100..200,
            Race::Orc => 200..300,
            Race::Undead => 300..400,
            Race::NightElf => 400..500,
            // 随机族 MUST 在装配前解析；测试夹具不静默回落具体段。
            Race::Random => 0..0,
        }
    }

    /// P8.3 / P9 Q1'（design D2 / tasks 2.1 / 3.2）：十六组合各枚举
    /// `AI_PLAYER` 的 `Train` / `Cast` / `Research` 命令，其目标 `DefId`
    /// 落在 `ai_race` 段 / 按族分派集合（含 `3xx` / `4xx`），MUST NOT
    /// 泄漏本地或对家族段的目标 ID；全部命令归属 AI 玩家、脚本非空
    /// （避免平凡通过）。
    #[test]
    fn ai_commands_follow_ai_race_for_all_sixteen_combinations() {
        for (local, ai) in COMBINATIONS {
            let setup = MeleeSetup::with_races(local, ai);
            assert_eq!(setup.ai_race, ai, "reason=ai_race_field ai={ai:?}");
            let expected = ai_race_def_id_set(ai);
            let foreign = ai_race_def_id_set(ai.opponent());
            let segment = ai_race_segment(ai);
            let mut saw_train = false;
            let mut saw_cast = false;
            let mut saw_research = false;
            for command in AiScript::new(&setup, 1200).commands {
                assert_eq!(
                    command.player_id, AI_PLAYER,
                    "reason=all_ai_commands_belong_to_ai_player local={local:?} ai={ai:?}"
                );
                match command.kind {
                    GameplayCommandKind::Train { unit_def, .. } => {
                        // 既有基线士兵两族共用、不占种族段。
                        if unit_def == SOLDIER {
                            continue;
                        }
                        assert!(
                            segment.contains(&unit_def) && expected.contains(&unit_def),
                            "reason=ai_train_in_ai_segment id={unit_def} local={local:?} ai={ai:?}"
                        );
                        assert!(
                            !foreign.contains(&unit_def),
                            "reason=foreign_train_id_leaked id={unit_def} local={local:?} ai={ai:?}"
                        );
                        saw_train = true;
                    }
                    GameplayCommandKind::Cast { ability, .. } => {
                        // 两族共用骚扰技能 ABILITY（10）。
                        if ability == ABILITY {
                            continue;
                        }
                        assert_eq!(
                            ability,
                            ai.hero_ability(),
                            "reason=ai_hero_ability_matches_ai_race local={local:?} ai={ai:?}"
                        );
                        assert_ne!(
                            ability,
                            ai.opponent().hero_ability(),
                            "reason=foreign_hero_ability_leaked local={local:?} ai={ai:?}"
                        );
                        saw_cast = true;
                    }
                    GameplayCommandKind::Research { upgrade } => {
                        assert!(
                            upgrade == ai.weapons_upgrade() || upgrade == ai.armor_upgrade(),
                            "reason=ai_research_matches_ai_race upgrade={upgrade} local={local:?} ai={ai:?}"
                        );
                        assert!(
                            !foreign.contains(&upgrade),
                            "reason=foreign_upgrade_leaked upgrade={upgrade} local={local:?} ai={ai:?}"
                        );
                        saw_research = true;
                    }
                    _ => {}
                }
            }
            assert!(
                saw_train && saw_cast && saw_research,
                "reason=ai_script_has_three_command_kinds local={local:?} ai={ai:?}"
            );
        }
    }

    /// 反向验证（D9 / tasks 6.4 / critic R1）：这对 MUST 保持
    /// 「缺陷态失败 / 正式态通过」判别力。正式实现以默认
    /// [`MeleeSetup::new`]（本地人族 / **AI 兽族**）取 AI 份真实 `2xx`
    /// 绑定，脚本训练兽族新单位；退化实现把 **AI 份**绑定替换回 P8.1
    /// 时代的 `ORC_SOLDIER` / `ORC_BARRACKS` 占位表，喂给真实
    /// `AiScript::new` 查表路径（非旁路模拟），使同一断言失败。
    /// P8.3 起注入点由本地份 `category_def_ids` 改为 AI 份
    /// `ai_category_def_ids`（AI 脚本只读 AI 份），判别力不退化。
    #[test]
    fn reverse_validation_orc_dispatch_formal_passes_the_assertion() {
        let setup = MeleeSetup::new();
        assert_eq!(setup.ai_race, Race::Orc, "reason=formal_ai_race_is_orc");
        assert!(
            script_trains_orc_new_units(&setup),
            "reason=formal_dispatch_must_pass_the_assertion"
        );
    }

    #[test]
    fn reverse_validation_orc_dispatch_degenerate_fails_the_same_assertion() {
        // 退化实现：把 AI 份装配绑定替换回 P8.1 时代的占位表，喂给真实
        // `AiScript::new`，其 `unit_def` 全部落到 ORC_SOLDIER / ORC_BARRACKS。
        let mut degenerate = MeleeSetup::new();
        degenerate.ai_category_def_ids = placeholder_catalog();
        assert!(
            !script_trains_orc_new_units(&degenerate),
            "reason=degenerate_dispatch_must_fail_the_same_assertion"
        );
        // 元断言：正式实现仍能通过，证明缺陷被抓出而非断言失效。
        let formal = MeleeSetup::new();
        assert!(script_trains_orc_new_units(&formal));
    }

    /// 被反向验证的断言：AI 脚本含指向兽族新增 `UnitDef` 的 `Train`。
    fn script_trains_orc_new_units(setup: &MeleeSetup) -> bool {
        let orc_new_units = [ORC_RANGED, ORC_SIEGE, ORC_HERO];
        AiScript::new(setup, 1200).commands.iter().any(|c| {
            matches!(
                c.kind,
                GameplayCommandKind::Train { unit_def, .. }
                    if orc_new_units.contains(&unit_def)
            )
        })
    }

    /// P8.1 时代的兽族占位绑定（缺陷态，仅为反向验证注入 AI 份用）。
    fn placeholder_catalog() -> BTreeMap<u64, DefId> {
        [
            (CATEGORY_RANGED, ORC_SOLDIER),
            (CATEGORY_SIEGE, ORC_SOLDIER),
            (CATEGORY_FARM, ORC_BARRACKS),
            (CATEGORY_ALTAR, ORC_BARRACKS),
            (CATEGORY_SMITHY, ORC_BARRACKS),
            (CATEGORY_HERO, ORC_SOLDIER),
        ]
        .into_iter()
        .collect()
    }

    /// P9 / Q1'（tasks 3.2）：不死 / 暗夜 AI 命令的 `DefId` 落在
    /// `3xx` / `4xx` 段，技能 / 升级按 `ai_race` 只读分派，
    /// 既有 `GameplayCommandKind` 码 1–23 不变、不启用内核 `run_ai`、
    /// `SetAi { enabled: false }` / `Leave` 齐备、按
    /// `(execute_frame, player_id, sequence)` 稳定排序。
    #[test]
    fn undead_and_night_elf_ai_commands_land_in_own_segments() {
        for (ai_race, segment, hero_ability, weapons, armor) in [
            (
                Race::Undead,
                300..400,
                UNDEAD_HERO_ABILITY,
                UNDEAD_UPGRADE_WEAPONS,
                UNDEAD_UPGRADE_ARMOR,
            ),
            (
                Race::NightElf,
                400..500,
                NIGHT_ELF_HERO_ABILITY,
                NIGHT_ELF_UPGRADE_WEAPONS,
                NIGHT_ELF_UPGRADE_ARMOR,
            ),
        ] {
            let setup = MeleeSetup::with_races(Race::Human, ai_race);
            let script = AiScript::new(&setup, 1200);
            // 训练 / 施法 / 研发三类命令都在 AI 族段 / 按族分派集合。
            let mut saw_train = false;
            let mut saw_cast = false;
            let mut saw_research = false;
            let mut saw_set_ai = false;
            let mut saw_leave = false;
            for command in &script.commands {
                assert_eq!(command.player_id, AI_PLAYER);
                match command.kind {
                    GameplayCommandKind::Train { unit_def, .. } => {
                        if unit_def != SOLDIER {
                            assert!(
                                segment.contains(&unit_def),
                                "reason=ai_train_in_own_segment race={ai_race:?} def={unit_def}"
                            );
                            saw_train = true;
                        }
                    }
                    GameplayCommandKind::Cast { ability, .. } => {
                        if ability != ABILITY {
                            assert_eq!(ability, hero_ability);
                            saw_cast = true;
                        }
                    }
                    GameplayCommandKind::Research { upgrade } => {
                        assert!(upgrade == weapons || upgrade == armor);
                        saw_research = true;
                    }
                    GameplayCommandKind::SetAi { enabled } => {
                        assert!(!enabled, "reason=kernel_run_ai_disabled");
                        saw_set_ai = true;
                    }
                    GameplayCommandKind::Leave { .. } => saw_leave = true,
                    _ => {}
                }
            }
            assert!(
                saw_train && saw_cast && saw_research && saw_set_ai && saw_leave,
                "reason=ai_script_kinds_complete race={ai_race:?}"
            );
            // 帧冻结外部命令、稳定排序（与 16 组合测试同一口径）。
            assert!(script.commands.windows(2).all(|pair| {
                (
                    pair[0].execute_frame.value(),
                    pair[0].player_id,
                    pair[0].sequence,
                ) <= (
                    pair[1].execute_frame.value(),
                    pair[1].player_id,
                    pair[1].sequence,
                )
            }));
        }
    }
}

#[cfg(test)]
#[path = "ai_fnv_tests.rs"]
mod fnv_tests;
