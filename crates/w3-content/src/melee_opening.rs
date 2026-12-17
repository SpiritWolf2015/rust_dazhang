//! 本机离线导出的经典开局参数（R11.5 / R12.7 / ADR 0001 / ADR 0004）。
//!
//! 所有数值以源坐标或角度的万分之一表示。该文件只供新局装配消费，
//! 不进入冻结定义、快照或录像；仓库不包含真值文件。

use std::path::Path;

use serde::Deserialize;

/// 本机定义目录中的开局参数文件名。
pub const FILE_NAME: &str = "MeleeOpening.json";
/// 原始世界单位及角度到参数整数的缩放。
pub const PARAMETER_SCALE: i64 = 10_000;
const FORMAT_VERSION: u8 = 1;
const MAX_DISTANCE: i64 = (1 << 20) * PARAMETER_SCALE;

/// 编排所需的只读参数；名称和数组数量固定，不允许缺项或额外键。
#[derive(Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OpeningParameters {
    version: u8,
    pub search_radius: i64,
    pub facing_degrees: i64,
    pub human: RaceParameters<5>,
    pub orc: RaceParameters<5>,
    pub undead: RaceParameters<3>,
    pub night_elf: RaceParameters<5>,
    pub undead_ghoul: GhoulParameters,
    pub night_elf_geometry: NightElfGeometry,
}

/// 一个种族的两种工人布局；所有偏移均沿地图 X/Y，而非沿矿方向旋转。
#[derive(Debug, PartialEq, Eq, Deserialize)]
#[serde(
    deny_unknown_fields,
    bound(deserialize = "[[i64; 2]; N]: Deserialize<'de>")
)]
pub struct RaceParameters<const N: usize> {
    pub worker_distance: i64,
    pub mine_offsets: [[i64; 2]; N],
    pub south_distance: i64,
    pub south_offsets: [[i64; 2]; N],
}

/// 不死族额外单位在有矿和无矿分支的独立位置参数。
#[derive(Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GhoulParameters {
    pub distance: i64,
    pub mine_offset: [i64; 2],
    pub south_offset: [i64; 2],
}

/// 暗夜的基地与工人锚分别作轴对齐裁剪，只在有矿分支使用。
#[derive(Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NightElfGeometry {
    pub base_distance: i64,
    pub base_clip: i64,
    pub worker_clip: i64,
}

/// 从当前本机定义目录读取参数；错误不包含用户的绝对路径。
pub fn load(directory: &Path) -> Result<OpeningParameters, String> {
    let bytes = std::fs::read(directory.join(FILE_NAME)).map_err(|error| {
        format!(
            "opening parameters: reason=read_failed file={FILE_NAME} error={}",
            error.kind()
        )
    })?;
    parse(&bytes)
}

/// 解析并验证唯一支持的版本、有界距离和显式角度。
pub fn parse(bytes: &[u8]) -> Result<OpeningParameters, String> {
    let result: OpeningParameters = serde_json::from_slice(bytes)
        .map_err(|error| format!("opening parameters: reason=invalid_structure error={error}"))?;
    if result.version != FORMAT_VERSION {
        return Err(format!(
            "opening parameters: reason=unsupported_version version={}",
            result.version
        ));
    }
    distance("search_radius", result.search_radius)?;
    if !(0..360 * PARAMETER_SCALE).contains(&result.facing_degrees) {
        return Err("opening parameters: reason=invalid_facing".into());
    }
    for (name, value) in [
        ("ghoul_distance", result.undead_ghoul.distance),
        (
            "night_elf_base_distance",
            result.night_elf_geometry.base_distance,
        ),
        ("night_elf_base_clip", result.night_elf_geometry.base_clip),
        (
            "night_elf_worker_clip",
            result.night_elf_geometry.worker_clip,
        ),
    ] {
        distance(name, value)?;
    }
    for race in [
        result.human.as_parts(),
        result.orc.as_parts(),
        result.undead.as_parts(),
        result.night_elf.as_parts(),
    ] {
        distance("worker_distance", race.0)?;
        distance("south_distance", race.2)?;
        offsets(race.1)?;
        offsets(race.3)?;
    }
    offsets(&[
        result.undead_ghoul.mine_offset,
        result.undead_ghoul.south_offset,
    ])?;
    Ok(result)
}

impl<const N: usize> RaceParameters<N> {
    fn as_parts(&self) -> (i64, &[[i64; 2]], i64, &[[i64; 2]]) {
        (
            self.worker_distance,
            &self.mine_offsets,
            self.south_distance,
            &self.south_offsets,
        )
    }
}

fn distance(name: &str, value: i64) -> Result<(), String> {
    if (1..=MAX_DISTANCE).contains(&value) {
        Ok(())
    } else {
        Err(format!(
            "opening parameters: reason=invalid_distance field={name} value={value}"
        ))
    }
}

fn offsets(values: &[[i64; 2]]) -> Result<(), String> {
    if values
        .iter()
        .flatten()
        .all(|value| (-MAX_DISTANCE..=MAX_DISTANCE).contains(value))
    {
        Ok(())
    } else {
        Err("opening parameters: reason=offset_out_of_range".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn synthetic_file() -> String {
        fn race(n: usize) -> serde_json::Value {
            serde_json::json!({
                "worker_distance": 1_200_000,
                "mine_offsets": vec![[320_000, -640_000]; n],
                "south_distance": 960_000,
                "south_offsets": vec![[-320_000, 0]; n],
            })
        }
        serde_json::json!({
            "version": 1, "search_radius": 4_000_000, "facing_degrees": 2_500_000,
            "human": race(5), "orc": race(5), "undead": race(3), "night_elf": race(5),
            "undead_ghoul": { "distance": 1_100_000, "mine_offset": [0, -100_000], "south_offset": [123_000, 0] },
            "night_elf_geometry": { "base_distance": 2_000_000, "base_clip": 2_000_000, "worker_clip": 960_000 },
        }).to_string()
    }

    #[test]
    fn strict_opening_schema_rejects_missing_duplicate_unknown_and_invalid_values() {
        let data = synthetic_file();
        let valid = parse(data.as_bytes()).unwrap();
        assert_eq!(valid.undead.mine_offsets.len(), 3);
        assert_eq!(valid.undead_ghoul.south_offset, [123_000, 0]);
        for (from, to, error) in [
            ("\"version\":1", "\"version\":2", "unsupported_version"),
            (
                "\"version\":1",
                "\"version\":1,\"version\":1",
                "duplicate field",
            ),
            (
                "\"version\":1",
                "\"version\":1,\"other\":0",
                "unknown field",
            ),
            ("\"version\":1", "\"renamed\":1", "unknown field"),
            (
                "\"search_radius\":4000000",
                "\"search_radius\":0",
                "invalid_distance",
            ),
            (
                "\"facing_degrees\":2500000",
                "\"facing_degrees\":3600000",
                "invalid_facing",
            ),
            ("\"facing_degrees\":2500000,", "", "missing field"),
            ("[-320000,0]", "[-10500000000,0]", "offset_out_of_range"),
            ("[0,-100000]", "[0]", "invalid length"),
        ] {
            let defect = data.replacen(from, to, 1);
            assert_ne!(defect, data);
            assert!(parse(defect.as_bytes()).unwrap_err().contains(error));
        }
    }
}
