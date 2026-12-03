//! 离线 WC3 导出器：从本机合法客户端的 MPQ 归档解包并导出可注释的 YAML。
//!
//! 本 crate 是纯离线工具：只读文件字节、不运行游戏、不调用 Windows API、
//! 不依赖 `w3-core`（内核零依赖边界，ADR 0002）。产物一律写本机
//! `local_data/`，绝不入库、不随发行物分发（ADR 0001）。
//!
//! 当前批次（B1）只实现 MPQ v1 归档解包；SLK / 地图 / 贴图 / 模型导出在后续批次。

pub mod mpq;

pub use mpq::{MpqArchive, MpqError};
