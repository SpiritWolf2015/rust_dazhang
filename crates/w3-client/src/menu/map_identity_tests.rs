//! 本机导出身份摘要 CPU 回归（稳定性 / 篡改检测 / 编解码）。

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};

use super::*;

static COUNTER: AtomicU32 = AtomicU32::new(0);

/// 每个测试独占一份临时目录，退出时清理；不写仓库目录、不依赖第三方 crate。
fn temp_dir() -> PathBuf {
    let index = COUNTER.fetch_add(1, Ordering::Relaxed);
    let path =
        std::env::temp_dir().join(format!("w3_map_identity_{}_{}", std::process::id(), index));
    let _ = fs::remove_dir_all(&path);
    fs::create_dir_all(&path).unwrap();
    path
}

fn write(path: &Path, content: &[u8]) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).unwrap();
    }
    fs::write(path, content).unwrap();
}

/// 同一份导出数据两次计算逐字节一致，且不同数据摘要不同（改坏验红）。
#[test]
fn digest_is_stable_and_content_sensitive() {
    let root = temp_dir();
    write(&root.join("units.yaml"), b"sloc: 1\n");
    write(&root.join("nested/table.json"), b"{\"a\":1}");
    let first = directory_digest(&root).unwrap();
    let second = directory_digest(&root).unwrap();
    assert_eq!(first, second);
    assert_ne!(first, FNV_OFFSET);

    write(&root.join("units.yaml"), b"sloc: 2\n");
    let changed = directory_digest(&root).unwrap();
    assert_ne!(changed, first);

    write(&root.join("new-file.yaml"), b"extra");
    assert_ne!(directory_digest(&root).unwrap(), changed);
    fs::remove_dir_all(root).unwrap();
}

/// 相对路径进入摘要：相同内容换文件名不得视为同源。
#[test]
fn digest_binds_relative_paths() {
    let root = temp_dir();
    write(&root.join("a.yaml"), b"same");
    let first = directory_digest(&root).unwrap();
    fs::remove_file(root.join("a.yaml")).unwrap();
    write(&root.join("nested/b.yaml"), b"same");
    assert_ne!(directory_digest(&root).unwrap(), first);
    fs::remove_dir_all(root).unwrap();
}

/// 子目录递归稳定：目录项顺序不影响结果，且子目录文件被计入。
#[test]
fn digest_walks_subdirectories() {
    let root = temp_dir();
    write(&root.join("Units/a.json"), b"a");
    write(&root.join("Units/b.json"), b"b");
    write(&root.join("Misc/c.json"), b"c");
    let digest = directory_digest(&root).unwrap();
    fs::remove_file(root.join("Misc/c.json")).unwrap();
    assert_ne!(directory_digest(&root).unwrap(), digest);
    fs::remove_dir_all(root).unwrap();
}

/// 空目录 / 不存在目录显式失败，不静默产出 0 摘要。
#[test]
fn digest_rejects_missing_or_empty_dir() {
    let root = temp_dir();
    assert!(
        directory_digest(&root)
            .unwrap_err()
            .contains("empty_export_dir")
    );
    assert!(
        directory_digest(&root.join("missing"))
            .unwrap_err()
            .contains("read_dir_failed")
    );
    fs::remove_dir_all(root).unwrap();
}

/// 16 字节小端编解码往返且字节序稳定。
#[test]
fn identity_codec_roundtrip() {
    let identity = MapIdentity {
        map_hash: 0x0123_4567_89ab_cdef,
        defs_hash: 0xfedc_ba98_7654_3210,
    };
    let bytes = identity.encode();
    assert_eq!(bytes.len(), 16);
    assert_eq!(&bytes[..8], &identity.map_hash.to_le_bytes());
    assert_eq!(&bytes[8..], &identity.defs_hash.to_le_bytes());
    assert_eq!(MapIdentity::decode(bytes), identity);
}

/// 空摘要豁免；非空摘要逐项显式拒绝不一致（改坏验红）。
#[test]
fn verify_identity_rejects_each_mismatch() {
    let expected = MapIdentity {
        map_hash: 0xaaaa,
        defs_hash: 0xbbbb,
    };
    assert!(verify_identity(&MapIdentity::default(), &expected).is_ok());
    assert!(verify_identity(&expected, &expected).is_ok());
    let bad_map = MapIdentity {
        map_hash: 0xcccc,
        ..expected
    };
    let error = verify_identity(&expected, &bad_map).unwrap_err();
    assert!(error.contains("field=map_hash"), "{error}");
    let bad_defs = MapIdentity {
        defs_hash: 0xdddd,
        ..expected
    };
    let error = verify_identity(&expected, &bad_defs).unwrap_err();
    assert!(error.contains("field=defs_hash"), "{error}");
}

/// 完整身份摘要：两个目录各自独立，任一目录改动只影响对应字段。
#[test]
fn compute_identity_isolates_map_and_defs() {
    let root = temp_dir();
    let map = root.join("map");
    let defs = root.join("tables");
    write(&map.join("units.yaml"), b"map");
    write(&defs.join("Units/a.json"), b"table");
    let before = compute_identity(&map, &defs).unwrap();
    write(&map.join("units.yaml"), b"map2");
    let after = compute_identity(&map, &defs).unwrap();
    assert_ne!(after.map_hash, before.map_hash);
    assert_eq!(after.defs_hash, before.defs_hash);
    fs::remove_dir_all(root).unwrap();
}
