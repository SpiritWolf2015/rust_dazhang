//! `w3-export` 命令行入口（B1）：只读本机 MPQ 归档，列出或提取归档内文件。
//!
//! 用法一：列举归档内文件名（传参数 `--mpq` 与 `--list`）。
//! 用法二：提取单个归档内文件（传参数 `--mpq`、`--extract` 与 `--out`）。
//! 用法三：自检真实归档内 PKWARE 扇区（传参数 `--mpq` 与 `--verify-pkware`）。
//!
//! 本工具只读文件字节、不运行 war3 游戏、不调用 Windows API / DLL；错误文本
//! 一律英文且不含本机绝对路径（CODEBUDDY.md §3）。输出统一走显式 stdout /
//! stderr，避免在 `src/` 源码里散落 `println!`。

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
    let mut mpq: Option<PathBuf> = None;
    let mut list = false;
    let mut verify_pkware = false;
    let mut extract: Option<String> = None;
    let mut out: Option<PathBuf> = None;
    let mut index = 1;
    while index < args.len() {
        match args[index].as_str() {
            "--mpq" => {
                mpq = args.get(index + 1).map(PathBuf::from);
                index += 2;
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
                extract = args.get(index + 1).cloned();
                index += 2;
            }
            "--out" => {
                out = args.get(index + 1).map(PathBuf::from);
                index += 2;
            }
            other => return Err(format!("unknown argument: {other}")),
        }
    }
    let mpq = mpq.ok_or_else(|| "missing --mpq".to_string())?;
    let archive = MpqArchive::open(&mpq).map_err(|error| error.to_string())?;
    let mut stdout = std::io::stdout().lock();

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
    Err("usage: w3-export --mpq <archive> (--list | --verify-pkware | --extract <name> --out <path>)".into())
}
