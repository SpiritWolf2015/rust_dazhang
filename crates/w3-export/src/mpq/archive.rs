//! MPQ 归档读取：打开、hash 表查找、扇区解压、加密文件解密。
//!
//! `open` 把整个归档读进内存（离线工具，简单且跨平台）；`from_bytes` 便于用
//! 合成字节样本做反向验证。`read_file` 按 block 标志分流：未压缩、单块压缩、
//! 多扇区压缩，并处理 `MPQ_FILE_ENCRYPTED` / `MPQ_FILE_FIX_KEY` 的文件密钥。

use std::path::Path;

use super::*;

/// 已解析的 MPQ v1 归档。
pub struct MpqArchive {
    data: Vec<u8>,
    header: MpqHeader,
    hash_table: Vec<HashEntry>,
    block_table: Vec<BlockEntry>,
}

fn slice<'a>(data: &'a [u8], pos: u32, len: usize) -> Result<&'a [u8], MpqError> {
    let start = pos as usize;
    let end = start
        .checked_add(len)
        .ok_or_else(|| MpqError::TableOutOfRange("position overflow".into()))?;
    data.get(start..end).ok_or_else(|| {
        MpqError::Truncated(format!(
            "range {start}..{end} exceeds archive length {}",
            data.len()
        ))
    })
}

/// 按 512 字节对齐扫描内嵌 MPQ 的 magic；只在前 1 MiB 内搜索（防御性上限）。
fn embedded_mpq_offset(data: &[u8]) -> Option<usize> {
    const ALIGN: usize = 512;
    const MAX_SCAN: usize = 1 << 20;
    let limit = data.len().min(MAX_SCAN);
    let magic = MPQ_MAGIC.to_le_bytes();
    let mut offset = 0;
    while offset + 4 <= limit {
        if data.get(offset..offset + 4) == Some(&magic[..]) {
            return Some(offset);
        }
        offset += ALIGN;
    }
    None
}

impl MpqArchive {
    /// 从本机路径打开归档；路径不进入错误文本。
    pub fn open(path: &Path) -> Result<Self, MpqError> {
        let data =
            std::fs::read(path).map_err(|error| MpqError::Io(format!("{}", error.kind())))?;
        Self::from_bytes(&data)
    }

    /// 打开「内嵌 MPQ」文件（经典 `.w3x` / `.w3m` 地图）。
    ///
    /// 地图文件开头是 `HM3W` 头 + 若干前置字节，真正的 MPQ 归档从 512 字节
    /// 对齐处开始，且归档头内所有位置字段都相对 MPQ 起点。按 512 对齐扫描
    /// `MPQ\x1A` magic，取该偏移后的子切片即可复用标准 v1 解析路径。
    pub fn open_embedded(path: &Path) -> Result<Self, MpqError> {
        let data =
            std::fs::read(path).map_err(|error| MpqError::Io(format!("{}", error.kind())))?;
        let offset = embedded_mpq_offset(&data).ok_or(MpqError::BadMagic)?;
        Self::from_bytes(&data[offset..])
    }

    /// 从字节样本解析归档头与两张表（表按固定密钥解密）。
    pub fn from_bytes(data: &[u8]) -> Result<Self, MpqError> {
        let header = MpqHeader::parse(data)?;
        let hash_len = header.hash_table_size as usize * HASH_ENTRY_SIZE;
        let block_len = header.block_table_size as usize * BLOCK_ENTRY_SIZE;
        let hash_raw = slice(data, header.hash_table_pos, hash_len)?;
        let block_raw = slice(data, header.block_table_pos, block_len)?;

        let mut hash_buf = hash_raw.to_vec();
        decrypt_block(&mut hash_buf, KEY_HASH_TABLE);
        let mut block_buf = block_raw.to_vec();
        decrypt_block(&mut block_buf, KEY_BLOCK_TABLE);

        Ok(Self {
            data: data.to_vec(),
            header,
            hash_table: parse_hash_table(&hash_buf)?,
            block_table: parse_block_table(&block_buf)?,
        })
    }

    pub fn header(&self) -> &MpqHeader {
        &self.header
    }

    /// 列出 `(listfile)` 内的归档内文件名；归档无 listfile 时返回空列表。
    pub fn list_file_names(&self) -> Result<Vec<String>, MpqError> {
        let data = match self.read_file("(listfile)") {
            Ok(data) => data,
            Err(MpqError::FileNotFound(_)) => return Ok(Vec::new()),
            Err(error) => return Err(error),
        };
        Ok(String::from_utf8_lossy(&data)
            .lines()
            .map(|line| line.trim().to_string())
            .filter(|line| !line.is_empty())
            .collect())
    }

    /// 按归档内名字读取文件完整内容。
    pub fn read_file(&self, name: &str) -> Result<Vec<u8>, MpqError> {
        let index = self.find_file(name)?;
        let block = self
            .block_table
            .get(index as usize)
            .ok_or(MpqError::BlockIndexOutOfRange(index))?;
        if !block.is_present() {
            return Err(MpqError::FileNotPresent);
        }
        // 老式整文件 implode（MPQ_FILE_IMPLODE block 标志）与 patch 文件是
        // 不同于「多压缩字节 0x08」的独立存储布局：无掩码字节 / 扇区表。
        // 真实 1.27a 四个 MPQ 中这些 block 标志全为 0（见 decision-memo）；
        // 本批次不臆造其解码，显式失败、绝不静默按未压缩读取。
        if block.flags & (FILE_IMPLODE | FILE_PATCH_FILE) != 0 {
            return Err(MpqError::UnsupportedFileFlags(
                block.flags & (FILE_IMPLODE | FILE_PATCH_FILE),
            ));
        }
        let raw = slice(&self.data, block.file_pos, block.compressed_size as usize)?;
        let key = self.file_key(name, block);
        // 未设置 COMPRESS / IMPLODE 的文件没有扇区偏移表：整段原始字节就是
        // 文件内容（真实 1.27a 的 BLP / MDX / MP3 多为这种存储）。若误按
        // 扇区表解析，首字节会被当成偏移量并立刻触发 "offsets are not
        // monotonic"。FILE_SINGLE_UNIT 的未压缩文件由下面的分支同样处理。
        if !block.is_compressed() {
            let mut buf = raw
                .get(..block.file_size as usize)
                .ok_or_else(|| MpqError::Truncated("uncompressed file too short".into()))?
                .to_vec();
            if block.is_encrypted() {
                decrypt_block(&mut buf, key);
            }
            return Ok(buf);
        }
        if block.is_single_unit() {
            // 单块：整块用 `key` 解密（等价于第 0 扇区的 `key+0`）。
            let mut buf = raw.to_vec();
            if block.is_encrypted() {
                decrypt_block(&mut buf, key);
            }
            if !block.is_compressed() {
                if buf.len() < block.file_size as usize {
                    return Err(MpqError::Truncated("uncompressed file too short".into()));
                }
                return Ok(buf[..block.file_size as usize].to_vec());
            }
            let (mask, body) = buf
                .split_first()
                .ok_or_else(|| MpqError::Truncated("compressed single unit is empty".into()))?;
            return compress::decompress(body, block.file_size as usize, *mask);
        }
        // 多扇区：偏移表与每扇区各有独立密钥，交由 read_sectors 分段解密。
        self.read_sectors(raw, block, key)
    }

    /// 线性探测 hash 表：起始下标由 `HASH_TABLE_INDEX` 段哈希决定，
    /// 命中校验用 `NAME_A` / `NAME_B` 两段哈希；空项终止、已删除项跳过继续。
    fn find_file(&self, name: &str) -> Result<u32, MpqError> {
        let len = self.hash_table.len();
        let start = hash_string(name, HASH_TABLE_INDEX) as usize & (len - 1);
        let hash_a = hash_string(name, HASH_NAME_A);
        let hash_b = hash_string(name, HASH_NAME_B);
        for step in 0..len {
            let entry = &self.hash_table[(start + step) % len];
            if entry.is_free() {
                break;
            }
            if entry.block_index != HASH_DELETED
                && entry.name_hash_a == hash_a
                && entry.name_hash_b == hash_b
            {
                return Ok(entry.block_index);
            }
        }
        Err(MpqError::FileNotFound(name.to_string()))
    }

    /// 文件密钥由归档内文件名的 basename 派生；`FIX_KEY` 时按位置与大小修正。
    fn file_key(&self, name: &str, block: &BlockEntry) -> u32 {
        let base = name.rsplit(['\\', '/']).next().unwrap_or(name);
        let key = hash_string(base, HASH_FILE_KEY);
        if block.flags & FILE_FIX_KEY != 0 {
            (key.wrapping_add(block.file_pos)) ^ block.file_size
        } else {
            key
        }
    }

    /// 多扇区读取：偏移表用 `key-1`、第 `i` 扇区用 `key+i` 解密，再逐扇区解压 / 直拷。
    fn read_sectors(&self, buf: &[u8], block: &BlockEntry, key: u32) -> Result<Vec<u8>, MpqError> {
        let sector_size = self.header.sector_size();
        let file_size = block.file_size as usize;
        let sector_count = file_size.div_ceil(sector_size);
        let table_entries = sector_count + 1 + usize::from(block.flags & FILE_SECTOR_CRC != 0);
        let table_len = table_entries * 4;
        if buf.len() < table_len {
            return Err(MpqError::SectorTable("offset table is truncated".into()));
        }
        let mut table = buf[..table_len].to_vec();
        if block.is_encrypted() {
            decrypt_block(&mut table, key.wrapping_sub(1));
        }
        let mut offsets = Vec::with_capacity(table_entries);
        for index in 0..table_entries {
            let start = index * 4;
            offsets.push(u32::from_le_bytes(table[start..start + 4].try_into().unwrap()) as usize);
        }
        for pair in offsets.windows(2) {
            if pair[0] > pair[1] || pair[1] > buf.len() {
                return Err(MpqError::SectorTable("offsets are not monotonic".into()));
            }
        }

        let mut out = Vec::with_capacity(file_size);
        for index in 0..sector_count {
            let mut chunk = buf[offsets[index]..offsets[index + 1]].to_vec();
            if block.is_encrypted() {
                decrypt_block(&mut chunk, key.wrapping_add(index as u32));
            }
            let target = sector_size.min(file_size - index * sector_size);
            if chunk.len() == target {
                out.extend_from_slice(&chunk);
                continue;
            }
            let (mask, body) = chunk
                .split_first()
                .ok_or_else(|| MpqError::SectorTable("empty compressed sector".into()))?;
            let decoded = compress::decompress(body, target, *mask)?;
            if decoded.len() != target {
                return Err(MpqError::SectorTable("sector length mismatch".into()));
            }
            out.extend_from_slice(&decoded);
        }
        if out.len() != file_size {
            return Err(MpqError::SectorTable("reassembled length mismatch".into()));
        }
        Ok(out)
    }

    /// 离线自检：遍历「存在 / 压缩 / 多扇区 / 非加密 / 非老式标志」的文件块，
    /// 对每个多压缩字节恰为 PKWARE `0x08` 的扇区调用自研 explode 解码，核对
    /// 输出长度 == 扇区 `target`。返回 `(成功扇区数, 失败扇区数, 内容聚合哈希)`，
    /// 聚合哈希为所有成功扇区解码字节按块表 / 扇区顺序喂入 FNV-1a 64 的结果，
    /// 供与独立参考实现逐字节比对（长度对不等于内容对）。
    ///
    /// 仅供本机端到端验证真实 MPQ（经典 1.27a），不把任何真值写进仓库；加密块
    /// 需文件名派生密钥、自检跳过（见 `decision-memo.md`）。CLI 的
    /// `--verify-pkware` 调用本方法并打印统计。
    pub fn verify_pkware_sectors(&self) -> (usize, usize, u64) {
        let sector_size = self.header.sector_size();
        let (mut ok, mut fail) = (0usize, 0usize);
        let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
        for block in &self.block_table {
            if !block.is_present() || !block.is_compressed() || block.is_single_unit() {
                continue;
            }
            if block.is_encrypted() || block.flags & (FILE_IMPLODE | FILE_PATCH_FILE) != 0 {
                continue;
            }
            let raw = match slice(&self.data, block.file_pos, block.compressed_size as usize) {
                Ok(value) => value,
                Err(_) => {
                    fail += 1;
                    continue;
                }
            };
            let file_size = block.file_size as usize;
            let sector_count = file_size.div_ceil(sector_size);
            let entries = sector_count + 1 + usize::from(block.flags & FILE_SECTOR_CRC != 0);
            let table_len = entries * 4;
            if raw.len() < table_len {
                fail += 1;
                continue;
            }
            let mut offsets = Vec::with_capacity(entries);
            for index in 0..entries {
                let start = index * 4;
                offsets
                    .push(u32::from_le_bytes(raw[start..start + 4].try_into().unwrap()) as usize);
            }
            for index in 0..sector_count {
                if offsets[index + 1] <= offsets[index] || offsets[index + 1] > raw.len() {
                    continue;
                }
                let chunk = &raw[offsets[index]..offsets[index + 1]];
                let target = sector_size.min(file_size - index * sector_size);
                if chunk.len() == target {
                    continue;
                }
                let (mask, body) = match chunk.split_first() {
                    Some(value) => value,
                    None => {
                        fail += 1;
                        continue;
                    }
                };
                if *mask != compress::COMPRESSION_PKWARE {
                    continue;
                }
                match compress::decompress(body, target, *mask) {
                    Ok(out) if out.len() == target => {
                        ok += 1;
                        for byte in &out {
                            hash ^= u64::from(*byte);
                            hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
                        }
                    }
                    _ => fail += 1,
                }
            }
        }
        (ok, fail, hash)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use flate2::Compression;
    use flate2::write::ZlibEncoder;
    use std::io::Write;

    const NAME: &str = "Units\\UnitBalance.slk";

    fn free_entry() -> HashEntry {
        HashEntry {
            name_hash_a: HASH_FREE,
            name_hash_b: HASH_FREE,
            locale: 0xFFFF,
            platform: 0xFFFF,
            block_index: HASH_FREE,
        }
    }

    fn zlib_bytes(plain: &[u8]) -> Vec<u8> {
        let mut encoder = ZlibEncoder::new(Vec::new(), Compression::default());
        encoder.write_all(plain).expect("reason=zlib_write_ok");
        encoder.finish().expect("reason=zlib_finish_ok")
    }

    /// 构造最小 MPQ v1 归档：头(32) / 文件(512) / hash 表(1024) / block 表(1280)。
    fn build_minimal(
        payload: &[u8],
        file_size: usize,
        flags: u32,
        block_size: u16,
        encrypt_payload: bool,
        hash_key: u32,
    ) -> Vec<u8> {
        let hash_size = 16u32;
        let file_pos = 512u32;
        // 文件区与两张表之间留出足够空隙，避免合成 fixture 互相覆盖。
        let hash_pos = 2048u32;
        let block_pos = 2304u32;
        let header = MpqHeader {
            header_size: 32,
            archive_size: block_pos + BLOCK_ENTRY_SIZE as u32,
            format_version: 0,
            block_size,
            hash_table_pos: hash_pos,
            block_table_pos: block_pos,
            hash_table_size: hash_size,
            block_table_size: 1,
        };

        let mut payload_bytes = payload.to_vec();
        let base = NAME.rsplit('\\').next().unwrap_or(NAME);
        if encrypt_payload {
            encrypt_block(&mut payload_bytes, hash_string(base, HASH_FILE_KEY));
        }

        let hash_a = hash_string(NAME, HASH_NAME_A);
        let hash_b = hash_string(NAME, HASH_NAME_B);
        let mut entries = vec![free_entry(); hash_size as usize];
        let start = hash_string(NAME, HASH_TABLE_INDEX) as usize & (hash_size as usize - 1);
        entries[start] = HashEntry {
            name_hash_a: hash_a,
            name_hash_b: hash_b,
            locale: 0,
            platform: 0,
            block_index: 0,
        };
        let mut hash_bytes = Vec::new();
        for entry in &entries {
            hash_bytes.extend_from_slice(&entry.to_bytes());
        }
        encrypt_block(&mut hash_bytes, hash_key);

        let block = BlockEntry {
            file_pos,
            compressed_size: payload_bytes.len() as u32,
            file_size: file_size as u32,
            flags,
        };
        let mut block_bytes = block.to_bytes().to_vec();
        encrypt_block(&mut block_bytes, KEY_BLOCK_TABLE);

        let mut data = vec![0u8; (block_pos + BLOCK_ENTRY_SIZE as u32) as usize];
        data[..32].copy_from_slice(&header.to_bytes());
        data[file_pos as usize..file_pos as usize + payload_bytes.len()]
            .copy_from_slice(&payload_bytes);
        data[hash_pos as usize..hash_pos as usize + hash_bytes.len()].copy_from_slice(&hash_bytes);
        data[block_pos as usize..block_pos as usize + block_bytes.len()]
            .copy_from_slice(&block_bytes);
        data
    }

    /// 用公开格式规格的硬编码 hash 真值锁死 `find_file` 的起始下标：
    /// `(listfile)` 的 `TABLE_OFFSET` 哈希为 `0x5F3DE859`（下标 9），
    /// `NAME_A` / `NAME_B` 为 `0xFD657910` / `0x4E9B98A7`。若起始下标
    /// 误用 `NAME_A` 段哈希（下标 0），探测会从空项立即终止、断言必红，
    /// 防止「常量整体偏移但合成 fixture 自洽」的缺陷再次回归。
    #[test]
    fn find_file_uses_table_offset_hash_as_probe_start() {
        const LISTFILE_TABLE: u32 = 0x5F3D_E859;
        const LISTFILE_NAME_A: u32 = 0xFD65_7910;
        const LISTFILE_NAME_B: u32 = 0x4E9B_98A7;
        const HASH_POS: usize = 2048; // 与 build_minimal 内的 hash 表位置一致。
        let plain = b"(listfile) synthetic payload".to_vec();
        let mut data = build_minimal(
            &plain,
            plain.len(),
            FILE_EXISTS | FILE_SINGLE_UNIT,
            3,
            false,
            KEY_HASH_TABLE,
        );
        let mut entries = vec![free_entry(); 16];
        let start = LISTFILE_TABLE as usize & 15;
        entries[start] = HashEntry {
            name_hash_a: LISTFILE_NAME_A,
            name_hash_b: LISTFILE_NAME_B,
            locale: 0,
            platform: 0,
            block_index: 0,
        };
        let mut hash_bytes = Vec::new();
        for entry in &entries {
            hash_bytes.extend_from_slice(&entry.to_bytes());
        }
        encrypt_block(&mut hash_bytes, KEY_HASH_TABLE);
        data[HASH_POS..HASH_POS + hash_bytes.len()].copy_from_slice(&hash_bytes);
        let archive = MpqArchive::from_bytes(&data).expect("reason=archive_parsed");
        assert_eq!(
            archive.read_file("(listfile)").unwrap(),
            plain,
            "reason=real_hash_vectors_must_find_file"
        );
    }

    #[test]
    fn uncompressed_single_unit_roundtrip() {
        let plain = b"classical MPQ payload without compression".to_vec();
        let data = build_minimal(
            &plain,
            plain.len(),
            FILE_EXISTS | FILE_SINGLE_UNIT,
            3,
            false,
            KEY_HASH_TABLE,
        );
        let archive = MpqArchive::from_bytes(&data).expect("reason=archive_parsed");
        assert_eq!(archive.read_file(NAME).unwrap(), plain);
        assert_eq!(archive.header().sector_size(), 4096);
    }

    /// 真实 1.27a 归档里的 BLP / MDX / MP3 多为「非压缩、非单块」存储：
    /// 没有扇区偏移表，文件字节直接就是内容。缺陷态（误加 COMPRESS 标志）
    /// 会把 BLP magic 当成偏移量并显式失败，构成改坏验红元断言
    /// （CODEBUDDY.md §5 形态①）。
    #[test]
    fn uncompressed_multi_sector_has_no_offset_table() {
        let mut plain = b"BLP1".to_vec();
        plain.extend((0..700u32).map(|i| (i % 251) as u8));
        let build =
            |flags: u32| build_minimal(&plain, plain.len(), flags, 0, false, KEY_HASH_TABLE);
        let archive = MpqArchive::from_bytes(&build(FILE_EXISTS)).expect("reason=archive_parsed");
        assert_eq!(
            archive.read_file(NAME).unwrap(),
            plain,
            "reason=uncompressed_file_is_verbatim_bytes"
        );
        let defect = MpqArchive::from_bytes(&build(FILE_EXISTS | FILE_COMPRESS))
            .expect("reason=defect_archive_parsed");
        assert!(
            matches!(defect.read_file(NAME), Err(MpqError::SectorTable(_))),
            "reason=offset_table_interpretation_must_fail"
        );
    }

    #[test]
    fn zlib_single_unit_roundtrip() {
        let plain = vec![0x5Au8; 300];
        let mut payload = vec![compress::COMPRESSION_ZLIB];
        payload.extend_from_slice(&zlib_bytes(&plain));
        let data = build_minimal(
            &payload,
            plain.len(),
            FILE_EXISTS | FILE_SINGLE_UNIT | FILE_COMPRESS,
            3,
            false,
            KEY_HASH_TABLE,
        );
        let archive = MpqArchive::from_bytes(&data).expect("reason=archive_parsed");
        assert_eq!(archive.read_file(NAME).unwrap(), plain);
    }

    #[test]
    fn encrypted_file_roundtrip() {
        let plain = b"encrypted sector data must be a multiple friendly payload".to_vec();
        let data = build_minimal(
            &plain,
            plain.len(),
            FILE_EXISTS | FILE_SINGLE_UNIT | FILE_ENCRYPTED,
            3,
            true,
            KEY_HASH_TABLE,
        );
        let archive = MpqArchive::from_bytes(&data).expect("reason=archive_parsed");
        assert_eq!(archive.read_file(NAME).unwrap(), plain);
    }

    #[test]
    fn multi_sector_offsets_roundtrip() {
        // block_size = 0 → sectorSize = 512；600 字节文件分 2 扇区。
        let mut payload = vec![0u8; 12 + 600];
        payload[0..4].copy_from_slice(&12u32.to_le_bytes());
        payload[4..8].copy_from_slice(&524u32.to_le_bytes());
        payload[8..12].copy_from_slice(&612u32.to_le_bytes());
        for (index, byte) in payload[12..].iter_mut().enumerate() {
            *byte = (index % 251) as u8;
        }
        let expected = payload[12..].to_vec();
        let data = build_minimal(
            &payload,
            expected.len(),
            FILE_EXISTS | FILE_COMPRESS,
            0,
            false,
            KEY_HASH_TABLE,
        );
        let archive = MpqArchive::from_bytes(&data).expect("reason=archive_parsed");
        assert_eq!(archive.read_file(NAME).unwrap(), expected);
    }

    /// 多扇区 + 加密 + zlib 的合成回归：偏移表 `key-1`、扇区 `i` 用 `key+i`。
    /// 元断言：正确态读出明文；缺陷态（第二扇区误用 `key`）必须读不出明文，
    /// 防止「整体解密 + 偏移表二次解密」的旧缺陷再次回归。
    #[test]
    fn encrypted_multi_sector_uses_per_sector_keys() {
        let sector_size = 512usize; // block_size = 0 → sector_size = 512
        let plain: Vec<u8> = (0..900).map(|index| (index % 251) as u8).collect();
        let base = NAME.rsplit('\\').next().unwrap_or(NAME);
        let key = hash_string(base, HASH_FILE_KEY);

        let mut sector0 = vec![compress::COMPRESSION_ZLIB];
        sector0.extend_from_slice(&zlib_bytes(&plain[..sector_size]));
        let mut sector1 = vec![compress::COMPRESSION_ZLIB];
        sector1.extend_from_slice(&zlib_bytes(&plain[sector_size..]));
        // 扇区补齐到 4 字节对齐，使流加密覆盖全部字节、不留下未加密余数。
        while sector0.len() % 4 != 0 {
            sector0.push(0);
        }
        while sector1.len() % 4 != 0 {
            sector1.push(0);
        }

        let off1 = 12 + sector0.len();
        let off2 = off1 + sector1.len();
        let mut table = Vec::new();
        for value in [12u32, off1 as u32, off2 as u32] {
            table.extend_from_slice(&value.to_le_bytes());
        }
        encrypt_block(&mut table, key.wrapping_sub(1));
        encrypt_block(&mut sector0, key);
        encrypt_block(&mut sector1, key.wrapping_add(1));

        let mut payload = table.clone();
        payload.extend_from_slice(&sector0);
        payload.extend_from_slice(&sector1);
        let flags = FILE_EXISTS | FILE_COMPRESS | FILE_ENCRYPTED;
        let data = build_minimal(&payload, plain.len(), flags, 0, false, KEY_HASH_TABLE);
        let archive = MpqArchive::from_bytes(&data).expect("reason=archive_parsed");
        assert_eq!(
            archive.read_file(NAME).unwrap(),
            plain,
            "reason=correct_per_sector_keys_recover_plain"
        );

        // 缺陷态：第二扇区误用 `key`（而非 `key+1`）加密，读取必须无法恢复明文。
        let mut bad_sector1 = sector1.clone();
        decrypt_block(&mut bad_sector1, key.wrapping_add(1));
        encrypt_block(&mut bad_sector1, key);
        let mut bad_payload = table;
        bad_payload.extend_from_slice(&sector0);
        bad_payload.extend_from_slice(&bad_sector1);
        let bad_data = build_minimal(&bad_payload, plain.len(), flags, 0, false, KEY_HASH_TABLE);
        let bad_archive = MpqArchive::from_bytes(&bad_data).expect("reason=archive_parsed");
        assert_ne!(
            bad_archive.read_file(NAME).unwrap_or_default(),
            plain,
            "reason=wrong_second_sector_key_must_not_recover_plain"
        );
    }

    #[test]
    fn bad_magic_is_rejected() {
        let mut data = build_minimal(
            b"x",
            1,
            FILE_EXISTS | FILE_SINGLE_UNIT,
            3,
            false,
            KEY_HASH_TABLE,
        );
        data[0] = 0;
        assert_eq!(
            MpqArchive::from_bytes(&data).err(),
            Some(MpqError::BadMagic),
            "reason=defect_state_must_fail"
        );
    }

    #[test]
    fn wrong_hash_table_key_cannot_find_file() {
        let plain = b"plain".to_vec();
        let flags = FILE_EXISTS | FILE_SINGLE_UNIT;
        let good = build_minimal(&plain, plain.len(), flags, 3, false, KEY_HASH_TABLE);
        let bad = build_minimal(&plain, plain.len(), flags, 3, false, 0x1234_5678);
        // 元断言：正确密钥确实能读出明文，防止下面的断言恒真。
        assert_eq!(
            MpqArchive::from_bytes(&good)
                .unwrap()
                .read_file(NAME)
                .unwrap(),
            plain
        );
        // 缺陷态：hash 表用错密钥加密后不能恢复明文。
        assert_ne!(
            MpqArchive::from_bytes(&bad)
                .unwrap()
                .read_file(NAME)
                .unwrap_or_default(),
            plain,
            "reason=wrong_hash_key_must_not_recover_plain"
        );
    }

    #[test]
    fn wrong_file_key_does_not_recover_plaintext() {
        let plain = b"secret payload for wrong key check".to_vec();
        let mut payload = plain.clone();
        encrypt_block(&mut payload, 0xDEAD_BEEF);
        let data = build_minimal(
            &payload,
            plain.len(),
            FILE_EXISTS | FILE_SINGLE_UNIT | FILE_ENCRYPTED,
            3,
            false,
            KEY_HASH_TABLE,
        );
        let archive = MpqArchive::from_bytes(&data).expect("reason=archive_parsed");
        // 元断言：正确密钥确实能读出明文，防止下面的断言恒真。
        let good = build_minimal(
            &plain,
            plain.len(),
            FILE_EXISTS | FILE_SINGLE_UNIT | FILE_ENCRYPTED,
            3,
            true,
            KEY_HASH_TABLE,
        );
        assert_eq!(
            MpqArchive::from_bytes(&good)
                .unwrap()
                .read_file(NAME)
                .unwrap(),
            plain,
            "reason=meta_assertion_good_key_recovers"
        );
        assert_ne!(
            archive.read_file(NAME).unwrap(),
            plain,
            "reason=wrong_key_must_not_silently_recover"
        );
    }

    #[test]
    fn legacy_implode_and_patch_flags_are_rejected() {
        // 元断言：不带老式标志的普通单块文件确实能读出明文，防止下面的断言恒真。
        let plain = b"plain single unit";
        let good = build_minimal(
            plain,
            plain.len(),
            FILE_EXISTS | FILE_SINGLE_UNIT,
            3,
            false,
            KEY_HASH_TABLE,
        );
        assert_eq!(
            MpqArchive::from_bytes(&good)
                .unwrap()
                .read_file(NAME)
                .unwrap(),
            plain,
            "reason=meta_assertion_plain_file_reads"
        );
        // 缺陷态：老式整文件 implode / patch 标志必须显式失败，绝不静默按未压缩读取。
        for flag in [FILE_IMPLODE, FILE_PATCH_FILE] {
            let data = build_minimal(
                b"imploded",
                8,
                FILE_EXISTS | FILE_SINGLE_UNIT | flag,
                3,
                false,
                KEY_HASH_TABLE,
            );
            let archive = MpqArchive::from_bytes(&data).expect("reason=archive_parsed");
            assert_eq!(
                archive.read_file(NAME),
                Err(MpqError::UnsupportedFileFlags(flag)),
                "reason=legacy_flag_must_fail flag=0x{flag:08x}"
            );
        }
    }

    #[test]
    fn missing_file_is_explicit() {
        let data = build_minimal(
            b"plain",
            5,
            FILE_EXISTS | FILE_SINGLE_UNIT,
            3,
            false,
            KEY_HASH_TABLE,
        );
        let archive = MpqArchive::from_bytes(&data).expect("reason=archive_parsed");
        assert_eq!(
            archive.read_file("missing.txt"),
            Err(MpqError::FileNotFound("missing.txt".into()))
        );
        assert!(archive.list_file_names().unwrap().is_empty());
    }

    #[test]
    fn embedded_mpq_offset_finds_aligned_magic() {
        let magic = MPQ_MAGIC.to_le_bytes();
        let mut data = vec![0u8; 1024];
        data[512..516].copy_from_slice(&magic);
        assert_eq!(embedded_mpq_offset(&data), Some(512));
        data[512..516].copy_from_slice(b"NOPE");
        assert_eq!(embedded_mpq_offset(&data), None);
    }

    #[test]
    fn embedded_mpq_offset_ignores_unaligned_magic() {
        let magic = MPQ_MAGIC.to_le_bytes();
        let mut data = vec![0u8; 700];
        data[100..104].copy_from_slice(&magic);
        assert_eq!(
            embedded_mpq_offset(&data),
            None,
            "reason=unaligned_magic_must_not_match"
        );
    }

    #[test]
    fn open_embedded_reads_file_from_map_container() {
        let plain = b"synthetic map payload";
        let mpq = build_minimal(
            plain,
            plain.len(),
            FILE_EXISTS | FILE_SINGLE_UNIT,
            3,
            false,
            KEY_HASH_TABLE,
        );
        let mut container = vec![0u8; 512];
        container[0..4].copy_from_slice(b"HM3W");
        container.extend_from_slice(&mpq);
        let path = std::env::temp_dir().join(format!("w3_b3_embedded_{}.w3m", std::process::id()));
        std::fs::write(&path, &container).expect("reason=container_written");
        let archive = MpqArchive::open_embedded(&path).expect("reason=embedded_opens");
        assert_eq!(
            archive.read_file(NAME).expect("reason=file_read"),
            plain.to_vec(),
            "reason=embedded_archive_file_is_readable"
        );
        let _ = std::fs::remove_file(&path);
    }
}
