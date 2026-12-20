//! M6 运行时脚本真值注入 / 中性回落 / 内容身份 CPU 判据（D1 / ADR 0004）。
//!
//! 全部经 `with_jass_scripts` → `create_with_definitions` → `step()` →
//! `capture_snapshot()` / `restore_snapshot()` 生产路径；登记段全是合成
//! 原创整数 `[待核]`，零文件 IO、零资产、零脚本字节入库。

mod m6_common;
use m6_common::*;

use w3_core::{
    DefinitionTables, JassInstruction, JassNative, JassScriptDefinitions, JassTrigger, OP_CALL,
    RtsMatch, SIM_VERSION, SNAPSHOT_VERSION, SnapshotError, StaticWorld, jass_vm_view,
};

/// 内容身份对每个登记段敏感，且进入快照头部 `defs_hash`。
#[test]
fn injected_script_segment_changes_content_hash_and_snapshot_header() {
    let base = injected_defs();
    let base_hash = base.content_hash();
    let snapshot = make(&base).capture_snapshot();
    assert_eq!(
        snapshot.defs_hash, base_hash,
        "reason=defs_hash_is_content_hash"
    );
    assert_eq!(
        snapshot.content_hash, base_hash,
        "reason=content_hash_header"
    );
    assert_eq!(snapshot.version, SNAPSHOT_VERSION);
    assert_eq!(snapshot.sim_version, SIM_VERSION);

    let mut variants: Vec<(&str, JassScriptDefinitions)> = Vec::new();
    let mut identity = script_defs();
    identity.identity = identity.identity.wrapping_add(1);
    variants.push(("identity", identity));
    let mut native = script_defs();
    native.natives.insert(
        NATIVE_BASE + 1,
        JassNative::new(BEHAVIOR_TRAIN, UNIT_DEF as i64, 0),
    );
    variants.push(("native", native));
    let mut trigger = script_defs();
    trigger.triggers.insert(
        1,
        JassTrigger::new(EVENT_DECISION_FRAME, COND_ALWAYS, NATIVE_BASE + 2, 0),
    );
    variants.push(("trigger", trigger));
    let mut bound = script_defs();
    bound.triggers.insert(
        1,
        JassTrigger::new(EVENT_IDLE_ENTITY, COND_HAS_IDLE, NATIVE_BASE + 1, 7),
    );
    variants.push(("condition_bound", bound));
    let mut entry = script_defs();
    entry.entry_points.insert(1, 11);
    variants.push(("entry", entry));
    let mut instruction = script_defs();
    instruction
        .instructions
        .insert(13, JassInstruction::new(OP_CALL, 0, 0, NATIVE_BASE + 2));
    variants.push(("instruction", instruction));

    for (segment, scripts) in variants {
        let defs = base_defs().with_jass_scripts(scripts);
        assert_ne!(defs.content_hash(), base_hash, "reason=segment_{segment}");
        let header = make(&defs).capture_snapshot().defs_hash;
        assert_eq!(header, defs.content_hash(), "reason=header_{segment}");
        assert_ne!(header, snapshot.defs_hash, "reason=header_diff_{segment}");
    }
    // 元断言防恒真：正式注入与空段必须可分辨。
    assert_ne!(
        base_hash,
        neutral_defs().content_hash(),
        "reason=not_tautological"
    );
    assert_eq!(
        jass_vm_view(base.jass_scripts(), &snapshot.gameplay.ai.pending_tasks).identity,
        script_defs().identity
    );
}

/// 身份不一致的冻结定义按既有 `ContentMismatch` / `DefsMismatch` 显式拒绝。
#[test]
fn mismatched_definitions_are_explicitly_rejected_on_restore() {
    let defs = injected_defs();
    let snapshot = make(&defs).capture_snapshot();
    let other = neutral_defs().content_hash();
    assert_eq!(
        RtsMatch::restore_snapshot(snapshot.clone(), StaticWorld::default(), other).err(),
        Some(SnapshotError::ContentMismatch),
        "reason=content_mismatch"
    );
    let mut tampered = snapshot.clone();
    tampered.defs = neutral_defs();
    assert_eq!(
        RtsMatch::restore_snapshot(tampered, StaticWorld::default(), defs.content_hash()).err(),
        Some(SnapshotError::DefsMismatch),
        "reason=defs_mismatch"
    );
    let restored =
        RtsMatch::restore_snapshot(snapshot, StaticWorld::default(), defs.content_hash()).unwrap();
    assert_eq!(restored.jass_vm_view().identity, script_defs().identity);
}

/// 缺源脚本（含显式注入空段）时 `defs_hash` 与逐帧状态哈希逐字节一致。
#[test]
fn absent_source_scripts_keep_neutral_fallback_byte_identical() {
    let empty = base_defs().with_jass_scripts(JassScriptDefinitions::default());
    let mut plain = make(&base_defs());
    let mut with_empty = make(&empty);
    assert_eq!(
        base_defs().content_hash(),
        empty.content_hash(),
        "reason=empty_segment_adds_no_hash_bytes"
    );
    assert_eq!(
        plain.capture_snapshot().defs_hash,
        with_empty.capture_snapshot().defs_hash,
        "reason=neutral_defs_hash"
    );
    assert_interleaved_equal(&mut plain, &mut with_empty, 25);
    // 中性回落仍走既有 `Gather` 语义，未注入脚本不产生决策项。
    let snapshot = plain.capture_snapshot();
    assert!(
        !snapshot
            .gameplay
            .ai
            .pending_tasks
            .contains_key(&w3_core::JASS_CURSOR_KEY)
    );
    assert_eq!(plain.jass_vm_view().trigger_count, 0);
    assert_eq!(plain.jass_vm_view().sequence, 0);
}

/// 零资产 / 零名字特判 / 12 张必需表契约 / 版本不 bump 静态断言。
#[test]
fn zero_asset_and_data_driven_static_assertions() {
    const SOURCES: &[&str] = &[
        include_str!("../src/jass_vm.rs"),
        include_str!("../src/gameplay.rs"),
        include_str!("../src/sim_match_world.rs"),
        include_str!("../src/sim_match_frame.rs"),
    ];
    const FORBIDDEN: &[&str] = &[
        "common.j",
        "Blizzard.j",
        "CampScripts.yaml",
        "DropTables.yaml",
        "NeutralCategories.yaml",
        "DefIdAliases.yaml",
        "script_name ==",
        "if script_name",
        "name ==",
        "ngme",
        "nmrk",
        "PawnItemRate",
        "PawnItemRange",
        "goldCost",
        "stockMax",
        "use std::collections::HashMap",
        "DefaultHasher",
        "std::time::",
        "Instant::now",
        "println!",
        "f32::",
        "f64::",
    ];
    for source in SOURCES {
        for token in FORBIDDEN {
            assert!(!source.contains(token), "reason=forbidden_token_{token}");
        }
    }
    // 数据驱动分派：六类行为码与登记项一一对应，无名字白名单。
    let scripts = script_defs();
    for &order in &ORDERS {
        let native = scripts.native(NATIVE_BASE + order).unwrap();
        assert_eq!(native.behavior, w3_core::JASS_BEHAVIORS[order as usize - 1]);
    }
    assert_ne!(
        jass_action_kind(0),
        jass_action_kind(1),
        "reason=code_driven"
    );
    // 12 张必需表契约不变：分层查表规模与注入前一致，仅内容身份改变。
    let neutral = base_defs();
    let injected_definitions = injected_defs();
    let plain = DefinitionTables::new(&neutral);
    let injected = DefinitionTables::new(&injected_definitions);
    assert_eq!(plain.layer_counts(), injected.layer_counts());
    assert_ne!(plain.content_hash(), injected.content_hash());
    // 脚本登记是冻结定义层内容，MUST NOT 变成每帧 `compute_state_hash()`
    // 的运行态字段；既有 `self.defs.content_hash()` 身份行保持不变。
    let state = include_str!("../src/sim_match_state.rs");
    assert!(
        !state.contains("jass_scripts"),
        "reason=no_scripts_in_state_hash"
    );
    assert!(
        state.contains("hasher.write_u64(self.defs.content_hash());"),
        "reason=same_defs_identity_encoding"
    );
    assert_eq!(SNAPSHOT_VERSION, 24);
    assert_eq!(SIM_VERSION, 24);
}

/// 元断言辅助：同一动作只改行为码，正式数据驱动分派必须给出不同命令。
fn jass_action_kind(behavior: u32) -> Option<w3_core::GameplayCommandKind> {
    w3_core::jass_action_to_command(&w3_core::JassAction {
        order: 1,
        behavior,
        argument: UNIT_DEF as i64,
        operand: 1,
        entity: w3_core::EntityId::new(1).unwrap(),
        target: w3_core::EntityId::new(2).unwrap(),
    })
}
