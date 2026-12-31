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
//! 用法七：导出 FDF / 界面明文与本机客户端字体（可重复 `--mpq`，加
//! `--fdf-dir` / `--fonts-dir` 任一或两者，可用重复 `--include <子串>`
//! 限定范围）。按逻辑路径前缀筛选后原样 passthrough 落盘，逐条 `failed`
//! 与末尾非零退出沿用用法六的编排风格。
//! 用法八：导出两张可选 txt 自定义 schema 表到本机核对（可重复 `--mpq`，
//! 加 `--txt-dir`）。复用 `txt.rs` 的 `SlkTable` 三列 schema，不进 16 张
//! 必需表契约、不改 `--defs-dir` 产物集合。
//!
//! 多归档时命令行顺序中后者优先覆盖前者；只有「文件不存在」才回退到低
//! 优先级归档。地图是内嵌 MPQ 的 `.w3x` / `.w3m`，归档头在 512 字节对齐
//! 偏移处。本工具只读文件字节、不运行 war3 游戏、不调用 Windows API /
//! DLL；错误文本一律英文且不含本机绝对路径（CODEBUDDY.md §3）。输出统一
//! 走显式 stdout / stderr，避免在 `src/` 源码里散落 `println!`。

use std::io::Write;
use std::path::{Path, PathBuf};

use w3_export::MpqArchive;

fn main() {
    if let Err(error) = run() {
        let mut stderr = std::io::stderr().lock();
        writeln!(stderr, "error: {error}").expect("reason=stderr_write_failed");
        std::process::exit(1);
    }
}

/// 命令行参数解析结果；只保存本机路径与开关，不做任何归档读取。
struct Cli {
    mpqs: Vec<PathBuf>,
    list: bool,
    verify_pkware: bool,
    melee_opening: bool,
    extract: Option<String>,
    out: Option<PathBuf>,
    defs_dir: Option<PathBuf>,
    map: Option<PathBuf>,
    map_dir: Option<PathBuf>,
    assets_dir: Option<PathBuf>,
    fdf_dir: Option<PathBuf>,
    fonts_dir: Option<PathBuf>,
    txt_dir: Option<PathBuf>,
    includes: Vec<String>,
}

/// 解析命令行参数；未知参数与缺值一律显式英文错误，不含本机绝对路径。
fn parse_args() -> Result<Cli, String> {
    let args: Vec<String> = std::env::args().collect();
    let mut cli = Cli {
        mpqs: Vec::new(),
        list: false,
        verify_pkware: false,
        melee_opening: false,
        extract: None,
        out: None,
        defs_dir: None,
        map: None,
        map_dir: None,
        assets_dir: None,
        fdf_dir: None,
        fonts_dir: None,
        txt_dir: None,
        includes: Vec::new(),
    };
    let mut index = 1;
    while index < args.len() {
        match args[index].as_str() {
            "--mpq" => {
                let value = args.get(index + 1).ok_or("missing --mpq value")?;
                cli.mpqs.push(PathBuf::from(value.as_str()));
                index += 2;
            }
            "--melee-opening" => {
                cli.melee_opening = true;
                index += 1;
            }
            "--list" => {
                cli.list = true;
                index += 1;
            }
            "--verify-pkware" => {
                cli.verify_pkware = true;
                index += 1;
            }
            "--extract" => {
                cli.extract = Some(
                    args.get(index + 1)
                        .ok_or("missing --extract value")?
                        .clone(),
                );
                index += 2;
            }
            "--out" => {
                let value = args.get(index + 1).ok_or("missing --out value")?;
                cli.out = Some(PathBuf::from(value.as_str()));
                index += 2;
            }
            "--defs-dir" => {
                let value = args.get(index + 1).ok_or("missing --defs-dir value")?;
                cli.defs_dir = Some(PathBuf::from(value.as_str()));
                index += 2;
            }
            "--map" => {
                let value = args.get(index + 1).ok_or("missing --map value")?;
                cli.map = Some(PathBuf::from(value.as_str()));
                index += 2;
            }
            "--map-dir" => {
                let value = args.get(index + 1).ok_or("missing --map-dir value")?;
                cli.map_dir = Some(PathBuf::from(value.as_str()));
                index += 2;
            }
            "--assets-dir" => {
                let value = args.get(index + 1).ok_or("missing --assets-dir value")?;
                cli.assets_dir = Some(PathBuf::from(value.as_str()));
                index += 2;
            }
            "--fdf-dir" => {
                let value = args.get(index + 1).ok_or("missing --fdf-dir value")?;
                cli.fdf_dir = Some(PathBuf::from(value.as_str()));
                index += 2;
            }
            "--fonts-dir" => {
                let value = args.get(index + 1).ok_or("missing --fonts-dir value")?;
                cli.fonts_dir = Some(PathBuf::from(value.as_str()));
                index += 2;
            }
            "--txt-dir" => {
                let value = args.get(index + 1).ok_or("missing --txt-dir value")?;
                cli.txt_dir = Some(PathBuf::from(value.as_str()));
                index += 2;
            }
            "--include" => {
                let value = args.get(index + 1).ok_or("missing --include value")?;
                cli.includes.push(value.clone());
                index += 2;
            }
            other => return Err(format!("unknown argument: {other}")),
        }
    }
    Ok(cli)
}

fn run() -> Result<(), String> {
    let cli = parse_args()?;
    let mut stdout = std::io::stdout().lock();

    if cli.melee_opening {
        if cli.list
            || cli.verify_pkware
            || cli.extract.is_some()
            || cli.out.is_some()
            || cli.map.is_some()
            || cli.map_dir.is_some()
            || cli.assets_dir.is_some()
            || cli.fdf_dir.is_some()
            || cli.fonts_dir.is_some()
            || cli.txt_dir.is_some()
            || !cli.includes.is_empty()
        {
            return Err("conflicting arguments for --melee-opening".into());
        }
        let directory = cli.defs_dir.as_deref().ok_or("missing --defs-dir")?;
        return export_opening(&cli.mpqs, directory, &mut stdout);
    }

    // 地图导出模式：内嵌 MPQ，产出地形 / 单位 / 装饰物等 YAML 到 map-dir。
    if let Some(map_path) = cli.map.as_ref() {
        if cli.list
            || cli.verify_pkware
            || cli.extract.is_some()
            || cli.out.is_some()
            || cli.defs_dir.is_some()
            || cli.assets_dir.is_some()
            || cli.fdf_dir.is_some()
            || cli.fonts_dir.is_some()
            || cli.txt_dir.is_some()
        {
            return Err(
                "conflicting arguments: --map is exclusive with --list / --extract / --verify-pkware / --defs-dir / --assets-dir / --fdf-dir / --fonts-dir / --txt-dir".into(),
            );
        }
        let dir = cli.map_dir.as_deref().ok_or("missing --map-dir")?;
        let report =
            w3_export::export::map::export_map(map_path, dir).map_err(|error| error.to_string())?;
        for (name, rows) in &report {
            writeln!(stdout, "exported map {name}: records={rows}")
                .expect("reason=stdout_write_failed");
        }
        return Ok(());
    }

    if cli.mpqs.is_empty() {
        return Err("missing --mpq".into());
    }

    // 可选 txt 自定义 schema 表导出模式：只写本机可选目录，不进必需表契约。
    if let Some(dir) = cli.txt_dir.as_deref() {
        if cli.list
            || cli.verify_pkware
            || cli.extract.is_some()
            || cli.out.is_some()
            || cli.defs_dir.is_some()
            || cli.map.is_some()
            || cli.map_dir.is_some()
            || cli.assets_dir.is_some()
            || cli.fdf_dir.is_some()
            || cli.fonts_dir.is_some()
            || !cli.includes.is_empty()
        {
            return Err(
                "conflicting arguments: --txt-dir is exclusive with --list / --extract / --verify-pkware / --defs-dir / --map / --assets-dir / --fdf-dir / --fonts-dir / --include".into(),
            );
        }
        let mut archives = Vec::with_capacity(cli.mpqs.len());
        for path in &cli.mpqs {
            archives.push(MpqArchive::open(path).map_err(|error| error.to_string())?);
        }
        let report = w3_export::export::export_txt_tables(&archives, dir)
            .map_err(|error| error.to_string())?;
        for (relative, rows) in &report {
            writeln!(stdout, "exported optional txt {relative}: records={rows}")
                .expect("reason=stdout_write_failed");
        }
        return Ok(());
    }

    // FDF / 界面明文与字体导出模式：按前缀筛选后原样 passthrough 到两个可选目录。
    if cli.fdf_dir.is_some() || cli.fonts_dir.is_some() {
        return export_ui(&cli, &mut stdout);
    }

    // 派生资产导出模式：BLP→PNG / MDX→glTF / 音效，按优先级合并多个归档。
    if let Some(dir) = cli.assets_dir.as_deref() {
        if cli.list
            || cli.verify_pkware
            || cli.extract.is_some()
            || cli.out.is_some()
            || cli.defs_dir.is_some()
            || cli.fdf_dir.is_some()
            || cli.fonts_dir.is_some()
            || cli.txt_dir.is_some()
        {
            return Err(
                "conflicting arguments: --assets-dir is exclusive with --list / --extract / --verify-pkware / --defs-dir / --fdf-dir / --fonts-dir / --txt-dir".into(),
            );
        }
        let mut archives = Vec::with_capacity(cli.mpqs.len());
        for path in &cli.mpqs {
            archives.push(MpqArchive::open(path).map_err(|error| error.to_string())?);
        }
        let report = w3_export::export::assets::export_assets(&archives, dir, &cli.includes)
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
    if let Some(dir) = cli.defs_dir.as_deref() {
        let mut archives = Vec::with_capacity(cli.mpqs.len());
        for path in &cli.mpqs {
            archives.push(MpqArchive::open(path).map_err(|error| error.to_string())?);
        }
        let report =
            w3_export::export::export_tables(&archives, dir).map_err(|error| error.to_string())?;
        for (relative, rows) in &report {
            writeln!(stdout, "exported {relative}: records={rows}")
                .expect("reason=stdout_write_failed");
        }
        return Ok(());
    }

    let archive = MpqArchive::open(&cli.mpqs[0]).map_err(|error| error.to_string())?;
    if cli.verify_pkware {
        let (ok, fail, hash) = archive.verify_pkware_sectors();
        writeln!(
            stdout,
            "pkware sectors: ok={ok} failed={fail} fnv1a=0x{hash:016x}"
        )
        .expect("reason=stdout_write_failed");
        return Ok(());
    }
    if cli.list {
        for name in archive
            .list_file_names()
            .map_err(|error| error.to_string())?
        {
            writeln!(stdout, "{name}").expect("reason=stdout_write_failed");
        }
        return Ok(());
    }
    if let Some(name) = cli.extract.as_deref() {
        let out = cli
            .out
            .as_deref()
            .ok_or_else(|| "missing --out".to_string())?;
        let data = archive.read_file(name).map_err(|error| error.to_string())?;
        std::fs::write(out, &data).map_err(|error| format!("write failed: {}", error.kind()))?;
        writeln!(stdout, "extracted {} bytes", data.len()).expect("reason=stdout_write_failed");
        return Ok(());
    }
    Err("usage: w3-export (--mpq <archive> ... [--defs-dir <dir> [--melee-opening] | --txt-dir <dir> | --assets-dir <dir> [--include <substring> ...] | (--fdf-dir <dir> | --fonts-dir <dir>) [--include <substring> ...]] | --map <file> --map-dir <dir>) (--list | --verify-pkware | --extract <name> --out <path>)".into())
}

/// FDF / 字体导出模式编排：冲突检查、导出、逐条报告与显式非零退出。
fn export_ui(cli: &Cli, stdout: &mut impl Write) -> Result<(), String> {
    if cli.list
        || cli.verify_pkware
        || cli.extract.is_some()
        || cli.out.is_some()
        || cli.defs_dir.is_some()
        || cli.assets_dir.is_some()
        || cli.txt_dir.is_some()
    {
        return Err(
            "conflicting arguments: --fdf-dir / --fonts-dir are exclusive with --list / --extract / --verify-pkware / --defs-dir / --assets-dir / --txt-dir".into(),
        );
    }
    let mut archives = Vec::with_capacity(cli.mpqs.len());
    for path in &cli.mpqs {
        archives.push(MpqArchive::open(path).map_err(|error| error.to_string())?);
    }
    let report = w3_export::export::fdf::export_fdf(
        &archives,
        cli.fdf_dir.as_deref(),
        cli.fonts_dir.as_deref(),
        &cli.includes,
    )
    .map_err(|error| error.to_string())?;
    for (relative, size) in &report.exported {
        writeln!(stdout, "exported {relative}: bytes={size}").expect("reason=stdout_write_failed");
    }
    for (logical, reason) in &report.failures {
        writeln!(stdout, "failed {logical}: {reason}").expect("reason=stdout_write_failed");
    }
    writeln!(
        stdout,
        "fdf/font export summary: exported={} failed={} scope=ui_passthrough",
        report.exported.len(),
        report.failures.len()
    )
    .expect("reason=stdout_write_failed");
    if report.exported.is_empty() && report.failures.is_empty() {
        writeln!(stdout, "exported 0 ui files: no matching logical name")
            .expect("reason=stdout_write_failed");
    }
    // 失败项已逐条列出，仍显式非零退出，不冒充全部成功。
    if !report.failures.is_empty() {
        return Err(format!(
            "fdf/font export completed with {} failed files",
            report.failures.len()
        ));
    }
    Ok(())
}

fn export_opening(
    mpqs: &[PathBuf],
    directory: &Path,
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
