//! `war3mapUnits.doo` / `war3map.doo` v8 解析（只保留内容层消费字段）。
//!
//! 每条记录含大量可变长字段（掉落物品集 / 背包 / 技能 / 随机单位分支），
//! 必须完整跳过才能定位下一条。格式语义按只读参考项目
//! `tools/map-parse/src/parsers/doo-units.js` / `doo-doodads.js` 的公开子集
//! （design.md G4），自研实现、不复制上游 JS 代码。上游新增字段由
//! `w3_content` 的 serde 结构忽略，本层只输出读取器实际消费的 7 个字段。

use super::MapError;
use super::reader::BinaryReader;

const MAX_COUNT: i32 = 1_000_000;

#[derive(Clone, Debug, PartialEq)]
pub struct UnitPlacement {
    pub type_id: String,
    pub variation: i64,
    pub position: [f64; 3],
    pub angle: f64,
    pub owner: i64,
    pub flags: i64,
    pub creation_number: i64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct UnitsFile {
    pub format_version: i64,
    pub subversion: i64,
    pub units: Vec<UnitPlacement>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct DoodadPlacement {
    pub id: String,
    pub variation: i64,
    pub position: [f64; 3],
    pub angle: f64,
    pub flags: i64,
    pub life: i64,
    pub creation_number: i64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct DoodadsFile {
    pub format_version: i64,
    pub subversion: i64,
    pub doodads: Vec<DoodadPlacement>,
}

fn read_count(reader: &mut BinaryReader<'_>, what: &'static str) -> Result<i32, MapError> {
    let count = reader.i32(what)?;
    if count < 0 || count > MAX_COUNT {
        return Err(MapError::InvalidCount { what, found: count });
    }
    Ok(count)
}

fn expect_magic(reader: &mut BinaryReader<'_>, what: &'static str) -> Result<(), MapError> {
    let magic = reader.four_cc(what)?;
    if magic != "W3do" {
        return Err(MapError::BadMagic {
            expected: "W3do",
            found: magic,
        });
    }
    Ok(())
}

/// 只接受 TFT v8（`tasks.md` 4.1 口径，真实 melee `.w3x` 实测为 v8 /
/// subversion 11）。ROC 时代 `.w3m` 的 v7 单位记录布局不同，参考实现也不
/// 覆盖，故显式拒绝、绝不静默产出错位数据（限制登记在决策纪要）。
fn expect_version(reader: &mut BinaryReader<'_>, what: &'static str) -> Result<i32, MapError> {
    let version = reader.i32(what)?;
    if version != 8 {
        return Err(MapError::UnsupportedVersion {
            what,
            found: version,
        });
    }
    Ok(version)
}

/// 掉落物品集：setCount → 每集 itemCount → 每项 FourCC + chance(i32)。
fn skip_item_sets(reader: &mut BinaryReader<'_>) -> Result<(), MapError> {
    let sets = read_count(reader, "doo item set count")?;
    for _ in 0..sets {
        let items = read_count(reader, "doo item count")?;
        for _ in 0..items {
            reader.four_cc("doo item id")?;
            reader.i32("doo item chance")?;
        }
    }
    Ok(())
}

fn read_position(reader: &mut BinaryReader<'_>, what: &'static str) -> Result<[f64; 3], MapError> {
    Ok([
        f64::from(reader.f32(what)?),
        f64::from(reader.f32(what)?),
        f64::from(reader.f32(what)?),
    ])
}

fn skip_scales(reader: &mut BinaryReader<'_>) -> Result<(), MapError> {
    for _ in 0..3 {
        reader.f32("doo scale")?;
    }
    Ok(())
}

/// 随机单位分支：-1 无载荷 / 0 等级+类别 / 1 组列 / 2 候选表；其它显式报错。
fn skip_random_unit(reader: &mut BinaryReader<'_>) -> Result<(), MapError> {
    let flag = reader.i32("unit random flag")?;
    match flag {
        -1 => Ok(()),
        0 => {
            reader.skip(3, "unit random level")?;
            reader.u8("unit random item class")?;
            Ok(())
        }
        1 => {
            reader.i32("unit random group")?;
            reader.i32("unit random column")?;
            Ok(())
        }
        2 => {
            let choices = read_count(reader, "unit random choices")?;
            for _ in 0..choices {
                reader.four_cc("unit random id")?;
                reader.i32("unit random chance")?;
            }
            Ok(())
        }
        other => Err(MapError::UnsupportedRandomFlag(other)),
    }
}

pub fn parse_units(data: &[u8]) -> Result<UnitsFile, MapError> {
    let mut reader = BinaryReader::new(data);
    expect_magic(&mut reader, "units doo magic")?;
    let format_version = expect_version(&mut reader, "units doo version")?;
    let subversion = reader.i32("units doo subversion")?;
    let count = read_count(&mut reader, "units doo count")?;
    let mut units = Vec::with_capacity(count as usize);
    for _ in 0..count {
        let type_id = reader.four_cc("unit type id")?;
        let variation = i64::from(reader.i32("unit variation")?);
        let position = read_position(&mut reader, "unit position")?;
        let angle = f64::from(reader.f32("unit angle")?);
        skip_scales(&mut reader)?;
        let flags = i64::from(reader.u8("unit flags")?);
        let owner = i64::from(reader.i32("unit owner")?);
        reader.u8("unit unknown1")?;
        reader.u8("unit unknown2")?;
        reader.i32("unit hit points")?;
        reader.i32("unit mana points")?;
        reader.i32("unit item table ptr")?;
        skip_item_sets(&mut reader)?;
        reader.i32("unit gold amount")?;
        reader.f32("unit target acquisition")?;
        reader.i32("unit hero level")?;
        if subversion >= 11 {
            reader.i32("unit strength")?;
            reader.i32("unit agility")?;
            reader.i32("unit intelligence")?;
        }
        let inventory = read_count(&mut reader, "unit inventory count")?;
        for _ in 0..inventory {
            reader.i32("unit inventory slot")?;
            reader.four_cc("unit inventory id")?;
        }
        let abilities = read_count(&mut reader, "unit ability count")?;
        for _ in 0..abilities {
            reader.four_cc("unit ability id")?;
            reader.i32("unit ability active")?;
            reader.i32("unit ability level")?;
        }
        skip_random_unit(&mut reader)?;
        reader.i32("unit custom color")?;
        reader.i32("unit waygate")?;
        let creation_number = i64::from(reader.i32("unit creation number")?);
        units.push(UnitPlacement {
            type_id,
            variation,
            position,
            angle,
            owner,
            flags,
            creation_number,
        });
    }
    Ok(UnitsFile {
        format_version: i64::from(format_version),
        subversion: i64::from(subversion),
        units,
    })
}

pub fn parse_doodads(data: &[u8]) -> Result<DoodadsFile, MapError> {
    let mut reader = BinaryReader::new(data);
    expect_magic(&mut reader, "doodads doo magic")?;
    let format_version = expect_version(&mut reader, "doodads doo version")?;
    let subversion = reader.i32("doodads doo subversion")?;
    let count = read_count(&mut reader, "doodads doo count")?;
    let mut doodads = Vec::with_capacity(count as usize);
    for _ in 0..count {
        let id = reader.four_cc("doodad id")?;
        let variation = i64::from(reader.i32("doodad variation")?);
        let position = read_position(&mut reader, "doodad position")?;
        let angle = f64::from(reader.f32("doodad angle")?);
        skip_scales(&mut reader)?;
        let flags = i64::from(reader.u8("doodad flags")?);
        let life = i64::from(reader.u8("doodad life")?);
        reader.i32("doodad item table ptr")?;
        skip_item_sets(&mut reader)?;
        let creation_number = i64::from(reader.i32("doodad creation number")?);
        doodads.push(DoodadPlacement {
            id,
            variation,
            position,
            angle,
            flags,
            life,
            creation_number,
        });
    }
    // 末尾 specialDoodads 块不由内容读取层消费，剩余字节忽略，不臆造布局。
    Ok(DoodadsFile {
        format_version: i64::from(format_version),
        subversion: i64::from(subversion),
        doodads,
    })
}

#[cfg(test)]
#[path = "doo_tests.rs"]
mod tests;
