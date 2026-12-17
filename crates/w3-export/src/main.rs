//! `w3-export` 命令行入口：只读本机 MPQ 归档，列出 / 提取 / 自检 / 导出表 / 导出地图。
//!
//! 用法一：列举归档内文件名（传参数 `--mpq` 与 `--list`）。
//! 用法二：提取单个归档内文件（传参数 `--mpq`、`--extract` 与 `--out`）。
//! 用法三：自检真实归档内 PKWARE 扇区（传参数 `--mpq` 与 `--verify-pkware`）。
//! 用法四：导出 16 张必需表（可重复 `--mpq` 指定优先级，加 `--defs-dir`）。
//! 用法五：导出一张地图（传参数 `--map` 与 `--map-dir`）。
//! 用法六：导出派生资产 BLP→PNG / MDX→glTF / 音效（可重复 `--mpq`，
//! 加 `--assets-dir`，可用重复 `--include <子串>` 限定范围）。单个资产
//! 格式失败不中断其余导出，逐条列出 `failed` 并在末尾显式非零退出。
//!
//! 多归档时命令行顺序中后者优先覆盖前者；只有「文件不存在」才回退到低
//! 优先级归档。地图是内嵌 MPQ 的 `.w3x` / `.w3m`，归档头在 512 字节对齐
//! 偏移处。本工具只读文件字节、不运行 war3 游戏、不调用 Windows API /
//! DLL；错误文本一律英文且不含本机绝对路径（CODEBUDDY.md §3）。输出统一
//! 走显式 stdout / stderr，避免在 `src/` 源码里散落 `println!`。

use std::io::Write;
use std::path::PathBuf;

use w3_export::MpqArchive;

fn main() {
    if let Err(error) = run() {
        let mut stderr = std::io::stderr().lock();
        writeln!(stderr, "error: {error}").expect("reason=stderr_write_failed");
        std::process::exit(1);
    }
}

fn run() -> Result<(), String> {
    let args: Vec<String> = std::env::args().collect();
    let mut mpqs: Vec<PathBuf> = Vec::new();
    let mut list = false;
    let mut verify_pkware = false;
    let mut melee_opening = false;
    let mut extract: Option<String> = None;
    let mut out: Option<PathBuf> = None;
    let mut defs_dir: Option<PathBuf> = None;
    let mut map: Option<PathBuf> = None;
    let mut map_dir: Option<PathBuf> = None;
    let mut assets_dir: Option<PathBuf> = None;
    let mut includes: Vec<String> = Vec::new();
    let mut index = 1;
    while index < args.len() {
        match args[index].as_str() {
            "--mpq" => {
                let value = args.get(index + 1).ok_or("missing --mpq value")?;
                mpqs.push(PathBuf::from(value.as_str()));
                index += 2;
            }
            "--melee-opening" => {
                melee_opening = true;
                index += 1;
            }
            "--list" => {
                list = true;
                index += 1;
            }
            "--verify-pkware" => {
                verify_pkware = true;
                index += 1;
            }
            "--extract" => {
                extract = Some(
                    args.get(index + 1)
                        .ok_or("missing --extract value")?
                        .clone(),
                );
                index += 2;
            }
            "--out" => {
                let value = args.get(index + 1).ok_or("missing --out value")?;
                out = Some(PathBuf::from(value.as_str()));
                index += 2;
            }
            "--defs-dir" => {
                let value = args.get(index + 1).ok_or("missing --defs-dir value")?;
                defs_dir = Some(PathBuf::from(value.as_str()));
                index += 2;
            }
            "--map" => {
                let value = args.get(index + 1).ok_or("missing --map value")?;
                map = Some(PathBuf::from(value.as_str()));
                index += 2;
            }
            "--map-dir" => {
                let value = args.get(index + 1).ok_or("missing --map-dir value")?;
                map_dir = Some(PathBuf::from(value.as_str()));
                index += 2;
            }
            "--assets-dir" => {
                let value = args.get(index + 1).ok_or("missing --assets-dir value")?;
                assets_dir = Some(PathBuf::from(value.as_str()));
                index += 2;
            }
            "--include" => {
                let value = args.get(index + 1).ok_or("missing --include value")?;
                includes.push(value.clone());
                index += 2;
            }
            other => return Err(format!("unknown argument: {other}")),
        }
    }
    let mut stdout = std::io::stdout().lock();

    if melee_opening {
        if list
            || verify_pkware
            || extract.is_some()
            || out.is_some()
            || map.is_some()
            || map_dir.is_some()
            || assets_dir.is_some()
            || !includes.is_empty()
        {
            return Err("conflicting arguments for --melee-opening".into());
        }
        let directory = defs_dir.ok_or("missing --defs-dir")?;
        return export_opening(&mpqs, &directory, &mut stdout);
    }

    // 地图导出模式：内嵌 MPQ，产出地形 / 单位 / 装饰物等 YAML 到 map-dir。
    if let Some(map_path) = map {
        if list
            || verify_pkware
            || extract.is_some()
            || out.is_some()
            || defs_dir.is_some()
            || assets_dir.is_some()
        {
            return Err(
                "conflicting arguments: --map is exclusive with --list / --extract / --verify-pkware / --defs-dir / --assets-dir".into(),
            );
        }
        let dir = map_dir.ok_or("missing --map-dir")?;
        let report = w3_export::export::map::export_map(&map_path, &dir)
            .map_err(|error| error.to_string())?;
        for (name, rows) in &report {
            writeln!(stdout, "exported map {name}: records={rows}")
                .expect("reason=stdout_write_failed");
        }
        return Ok(());
    }

    if mpqs.is_empty() {
        return Err("missing --mpq".into());
    }

    // 派生资产导出模式：BLP→PNG / MDX→glTF / 音效，按优先级合并多个归档。
    if let Some(dir) = assets_dir {
        if list || verify_pkware || extract.is_some() || out.is_some() || defs_dir.is_some() {
            return Err(
                "conflicting arguments: --assets-dir is exclusive with --list / --extract / --verify-pkware / --defs-dir".into(),
            );
        }
        let mut archives = Vec::with_capacity(mpqs.len());
        for path in &mpqs {
            archives.push(MpqArchive::open(path).map_err(|error| error.to_string())?);
        }
        let report = w3_export::export::assets::export_assets(&archives, &dir, &includes)
            .map_err(|error| error.to_string())?;
        for (relative, size) in &report.exported {
            writeln!(stdout, "exported {relative}: bytes={size}")
                .expect("reason=stdout_write_failed");
        }
        for (logical, reason) in &report.failures {
            writeln!(stdout, "failed {logical}: {reason}").expect("reason=stdout_write_failed");
        }
        writeln!(
            stdout,
            "asset export summary: exported={} failed={}",
            report.exported.len(),
            report.failures.len()
        )
        .expect("reason=stdout_write_failed");
        if report.exported.is_empty() && report.failures.is_empty() {
            writeln!(stdout, "exported 0 assets: no matching logical name")
                .expect("reason=stdout_write_failed");
        }
        // 失败项已逐条列出，仍显式非零退出，不冒充全部成功。
        if !report.failures.is_empty() {
            return Err(format!(
                "asset export completed with {} failed assets",
                report.failures.len()
            ));
        }
        return Ok(());
    }

    // 表导出模式：按优先级合并多个归档，产出完整 16 张必需表到 defs-dir。
    if let Some(dir) = defs_dir {
        let mut archives = Vec::with_capacity(mpqs.len());
        for path in &mpqs {
            archives.push(MpqArchive::open(path).map_err(|error| error.to_string())?);
        }
        let report =
            w3_export::export::export_tables(&archives, &dir).map_err(|error| error.to_string())?;
        for (relative, rows) in &report {
            writeln!(stdout, "exported {relative}: records={rows}")
                .expect("reason=stdout_write_failed");
        }
        return Ok(());
    }

    let archive = MpqArchive::open(&mpqs[0]).map_err(|error| error.to_string())?;
    if verify_pkware {
        let (ok, fail, hash) = archive.verify_pkware_sectors();
        writeln!(
            stdout,
            "pkware sectors: ok={ok} failed={fail} fnv1a=0x{hash:016x}"
        )
        .expect("reason=stdout_write_failed");
        return Ok(());
    }
    if list {
        for name in archive
            .list_file_names()
            .map_err(|error| error.to_string())?
        {
            writeln!(stdout, "{name}").expect("reason=stdout_write_failed");
        }
        return Ok(());
    }
    if let Some(name) = extract {
        let out = out.ok_or_else(|| "missing --out".to_string())?;
        let data = archive
            .read_file(&name)
            .map_err(|error| error.to_string())?;
        std::fs::write(&out, &data).map_err(|error| format!("write failed: {}", error.kind()))?;
        writeln!(stdout, "extracted {} bytes", data.len()).expect("reason=stdout_write_failed");
        return Ok(());
    }
    Err("usage: w3-export (--mpq <archive> ... [--defs-dir <dir> [--melee-opening] | --assets-dir <dir> [--include <substring> ...]] | --map <file> --map-dir <dir>) (--list | --verify-pkware | --extract <name> --out <path>)".into())
}

fn export_opening(
    mpqs: &[PathBuf],
    directory: &std::path::Path,
    stdout: &mut impl Write,
) -> Result<(), String> {
    if mpqs.is_empty() {
        return Err("missing --mpq".into());
    }
    let archives = mpqs
        .iter()
        .map(|path| MpqArchive::open(path))
        .collect::<Result<Vec<_>, _>>()
        .map_err(|error| error.to_string())?;
    w3_export::export::opening::export(&archives, directory)?;
    writeln!(stdout, "exported MeleeOpening.json").expect("reason=stdout_write_failed");
    Ok(())
}
