//! 离线 WC3 导出器：从本机合法客户端的 MPQ 归档解包并导出可注释的 YAML。
//!
//! 本 crate 是纯离线工具：只读文件字节、不运行游戏、不调用 Windows API、
//! 不依赖 `w3-core`（内核零依赖边界，ADR 0002）。产物一律写本机
//! `local_data/`，绝不入库、不随发行物分发（ADR 0001）。
//!
//! B1 实现 MPQ v1 归档解包；B2 实现 SLK/txt 表解析与 16 张必需表导出；
//! B3 实现地图解析；B4 实现 BLP→PNG / MDX→glTF / 音效导出（Huffman /
//! ADPCM / baseline JPEG 解码全部按公开格式规格自研、零新增依赖）。

pub mod export;
pub mod mpq;

pub use mpq::{MpqArchive, MpqError};
