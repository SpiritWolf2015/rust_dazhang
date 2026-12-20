//! FDF / 字体导出编排单测：合成逻辑名与合成字节，不含任何真实 MPQ 派生资产。

use crate::mpq::MpqError;

use super::*;

/// 合成临时目录（系统临时目录，不在仓库内），每测试独立标签避免并行冲突。
fn fixture_dir(label: &str) -> std::path::PathBuf {
    let base = std::env::temp_dir().join(format!("w3_m8_fdf_{}_{}", std::process::id(), label));
    let _ = std::fs::remove_dir_all(&base);
    base
}

/// 合成读取回调：所有字节均为内存生成的 ASCII 样本，不是 FDF 明文 / 字体二进制。
fn synthetic_read(logical: &str) -> Result<Vec<u8>, ExportError> {
    Ok(format!("synthetic bytes: {logical}").into_bytes())
}

#[test]
fn classify_accepts_only_ui_text_and_font_lanes() {
    for path in [
        "ui/framedef/fixture/alpha.fdf",
        "ui/framedef/framedef.toc",
        "ui/fixturestrings.txt",
        "ui/glues/fixture/strings.txt",
        "fonts/fixturea.ttf",
        "fonts/fixtureb.otf",
    ] {
        assert!(classify(path).is_some(), "reason=must_select_{path}");
    }
    // 缺陷态：表 / 贴图 / 模型 / 其它目录同名后缀不得被选中。
    for path in [
        "units/unitdata.slk",
        "textures/ui/fixture.blp",
        "ui/framedef/fixture/alpha.fdf.bak",
        "ui/framedef/fixture/alpha.mdx",
        "other/framedef/fixture/alpha.fdf",
        "other/fixture.ttf",
        "ui/fonts/fixture.ttf",
        "ui/fixture.png",
        "(listfile)",
    ] {
        assert!(classify(path).is_none(), "reason=must_exclude_{path}");
    }
    // 元断言：把帧定义前缀换成 UI 根后，`.fdf` 仍不应被当成 UI 明文车道。
    assert_eq!(
        classify("ui/fixture.fdf"),
        None,
        "reason=fdf_under_framedef_only"
    );
}

#[test]
fn select_lanes_normalizes_slashes_and_case() {
    let names = vec![
        r"UI\FrameDef\Fixture\Alpha.FDF".to_string(),
        r"UI\FixtureStrings.TXT".to_string(),
        r"FONTS\FixtureA.TTF".to_string(),
        r"Units\UnitData.slk".to_string(),
    ];
    let selected = select_lanes(&[names.clone()], &[]);
    assert_eq!(selected.len(), 3, "reason=non_lane_name_excluded");
    assert_eq!(
        selected["ui/framedef/fixture/alpha.fdf"],
        (
            r"UI\FrameDef\Fixture\Alpha.FDF".to_string(),
            ExportLane::Fdf
        )
    );
    assert_eq!(selected["fonts/fixturea.ttf"].1, ExportLane::Fonts);
    // include 沿用资产导出的大小写无关 / 斜杠归一子串匹配。
    let includes = vec![r"fonts\fixturea".to_string()];
    let limited = select_lanes(&[names], &includes);
    assert_eq!(limited.len(), 1, "reason=include_limits_lanes");
    assert!(limited.contains_key("fonts/fixturea.ttf"));
}

#[test]
fn select_lanes_is_stable_and_later_archive_wins() {
    let base = vec![
        r"UI\FrameDef\Fixture\Alpha.fdf".to_string(),
        r"UI\FixtureStrings.txt".to_string(),
        r"Fonts\FixtureA.TTF".to_string(),
    ];
    let patch = vec![
        r"ui\FrameDef\Fixture\alpha.fdf".to_string(),
        r"UI\FrameDef\Fixture\Gamma.fdf".to_string(),
    ];
    let selected = select_lanes(&[base, patch], &[]);
    assert_eq!(selected.len(), 4);
    // 后者覆盖前者，但保留后归档内逻辑名的原始大小写。
    assert_eq!(
        selected["ui/framedef/fixture/alpha.fdf"].0,
        r"ui\FrameDef\Fixture\alpha.fdf"
    );
    let keys: Vec<String> = selected.keys().cloned().collect();
    let mut sorted = keys.clone();
    sorted.sort();
    assert_eq!(keys, sorted, "reason=stable_key_order");
    // 元断言：若改成倒序迭代 / 无序容器，首键与末键断言必红。
    assert_eq!(keys.first().map(String::as_str), Some("fonts/fixturea.ttf"));
    assert_eq!(
        keys.last().map(String::as_str),
        Some("ui/framedef/fixture/gamma.fdf")
    );
}

#[test]
fn safe_relative_preserves_case_and_rejects_illegal_paths() {
    assert_eq!(
        safe_relative(r"UI\FrameDef\Fixture\Alpha.fdf"),
        Some("UI/FrameDef/Fixture/Alpha.fdf".to_string())
    );
    for illegal in [
        "/UI/FrameDef/fixture.fdf",
        "C:/Fonts/fixture.ttf",
        r"UI\FrameDef\..\evil.fdf",
        r"UI\FrameDef\.\fixture.fdf",
        r"UI\\FrameDef\fixture.fdf",
        "",
    ] {
        assert!(
            safe_relative(illegal).is_none(),
            "reason=must_reject_{illegal}"
        );
    }
}

#[test]
fn report_separates_success_and_failure_entries() {
    let mut report = FdfExportReport::default();
    assert!(report.exported.is_empty());
    assert!(report.failures.is_empty());
    report
        .exported
        .push(("fdf/UI/FixtureStrings.txt".to_string(), 10));
    report.failures.push((
        "UI/FrameDef/Fixture/Truncated.fdf".to_string(),
        "mpq truncated data: synthetic".to_string(),
    ));
    assert_eq!(report.exported.len(), 1);
    assert_eq!(report.failures.len(), 1, "reason=failures_are_separate");
}

#[test]
fn write_selected_writes_passthrough_bytes_in_stable_order() {
    let base = fixture_dir("stable");
    let fdf_dir = base.join("fdf");
    let fonts_dir = base.join("fonts");
    let names = vec![
        r"UI\FrameDef\Fixture\Beta.fdf".to_string(),
        r"UI\FixtureStrings.txt".to_string(),
        r"Fonts\FixtureA.TTF".to_string(),
        r"Units\UnitData.slk".to_string(),
    ];
    let selected = select_lanes(&[names], &[]);
    let report = write_selected(selected, Some(&fdf_dir), Some(&fonts_dir), &synthetic_read);
    let expected = [
        (
            "fonts/Fonts/FixtureA.TTF".to_string(),
            synthetic_read(r"Fonts\FixtureA.TTF").unwrap().len(),
        ),
        (
            "fdf/UI/FixtureStrings.txt".to_string(),
            synthetic_read(r"UI\FixtureStrings.txt").unwrap().len(),
        ),
        (
            "fdf/UI/FrameDef/Fixture/Beta.fdf".to_string(),
            synthetic_read(r"UI\FrameDef\Fixture\Beta.fdf")
                .unwrap()
                .len(),
        ),
    ];
    assert_eq!(report.exported, expected.to_vec(), "reason=stable_order");
    assert!(report.failures.is_empty());
    // 原样 passthrough：落盘字节与合成输入逐字节相同，路径保留归档内大小写。
    assert_eq!(
        std::fs::read(fonts_dir.join("Fonts/FixtureA.TTF")).expect("reason=font_written"),
        synthetic_read(r"Fonts\FixtureA.TTF").unwrap()
    );
    assert_eq!(
        std::fs::read(fdf_dir.join("UI/FixtureStrings.txt")).expect("reason=txt_written"),
        synthetic_read(r"UI\FixtureStrings.txt").unwrap()
    );
    assert_eq!(
        std::fs::read(fdf_dir.join("UI/FrameDef/Fixture/Beta.fdf")).expect("reason=fdf_written"),
        synthetic_read(r"UI\FrameDef\Fixture\Beta.fdf").unwrap()
    );
    assert!(
        !fdf_dir.join("Units/UnitData.slk").exists(),
        "reason=lane_filter"
    );
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn missing_truncated_and_illegal_files_fail_without_stopping_others() {
    let base = fixture_dir("failures");
    let fdf_dir = base.join("fdf");
    let names = vec![
        r"UI\FrameDef\Fixture\Alpha.fdf".to_string(),
        r"UI\FrameDef\Fixture\Missing.fdf".to_string(),
        r"UI\FrameDef\Fixture\Truncated.fdf".to_string(),
        r"UI\FrameDef\..\evil.fdf".to_string(),
        r"UI\FrameDef\Fixture\Zulu.fdf".to_string(),
    ];
    let selected = select_lanes(&[names], &[]);
    assert_eq!(
        selected.len(),
        5,
        "reason=illegal_name_selected_for_validation"
    );
    let read = |logical: &str| -> Result<Vec<u8>, ExportError> {
        let normalized = logical.replace('\\', "/").to_ascii_lowercase();
        if normalized.contains("missing") {
            Err(ExportError::MissingTable(normalized))
        } else if normalized.contains("truncated") {
            Err(ExportError::Archive {
                path: normalized,
                error: MpqError::Truncated("synthetic fixture".into()),
            })
        } else {
            synthetic_read(logical)
        }
    };
    let report = write_selected(selected, Some(&fdf_dir), None, &read);
    assert_eq!(report.exported.len(), 2, "reason=others_continue");
    assert_eq!(report.failures.len(), 3);
    for (logical, reason) in &report.failures {
        assert!(reason.is_ascii(), "reason=english_only");
        assert!(
            !reason.contains("local_data") && !reason.contains(":\\"),
            "reason=no_local_path"
        );
        assert!(!logical.contains('\\'), "reason=normalized_logical");
    }
    let reasons: Vec<&str> = report.failures.iter().map(|(_, r)| r.as_str()).collect();
    assert!(
        reasons.iter().any(|r| r.contains("table not found")),
        "reason=missing_reported"
    );
    assert!(
        reasons.iter().any(|r| r.contains("mpq truncated data")),
        "reason=truncated_reported"
    );
    assert!(
        reasons.contains(&"invalid logical path"),
        "reason=illegal_reported"
    );
    assert!(fdf_dir.join("UI/FrameDef/Fixture/Alpha.fdf").exists());
    assert!(fdf_dir.join("UI/FrameDef/Fixture/Zulu.fdf").exists());
    assert!(!base.join("evil.fdf").exists(), "reason=no_path_escape");
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn disabled_lane_is_skipped_without_failure() {
    let base = fixture_dir("disabled");
    let fdf_dir = base.join("fdf");
    let names = vec![
        r"UI\FixtureStrings.txt".to_string(),
        r"Fonts\FixtureA.TTF".to_string(),
    ];
    let selected = select_lanes(&[names], &[]);
    let read = |logical: &str| synthetic_read(logical);
    let report = write_selected(selected, Some(&fdf_dir), None, &read);
    assert_eq!(report.exported.len(), 1, "reason=only_configured_lane");
    assert!(report.failures.is_empty());
    assert!(
        !base.join("fonts").exists(),
        "reason=disabled_dir_not_created"
    );
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn export_without_archives_fails_explicitly() {
    let base = fixture_dir("noarchives");
    let result = export_fdf(&[], Some(&base.join("fdf")), None, &[]);
    assert_eq!(result.err(), Some(ExportError::NoArchives));
    let _ = std::fs::remove_dir_all(&base);
}
