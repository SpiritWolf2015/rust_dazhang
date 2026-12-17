//! 只读提取本机经典开局中的几何与朝向；不执行脚本。

use std::path::Path;

use super::read_from_archives;
use crate::MpqArchive;

const DUMP: &str = "MeleeOpening.json";
const SCALE: i64 = 10_000;
const LIMIT: i64 = (1 << 20) * SCALE;

/// 读取用户合法归档中的脚本并将派生档写入本机定义目录。
pub fn export(archives: &[MpqArchive], directory: &Path) -> Result<(), String> {
    let bytes = read_from_archives(archives, "Scripts/Blizzard.j").map_err(|e| e.to_string())?;
    let source = std::str::from_utf8(&bytes).map_err(|_| invalid("encoding"))?;
    let output = extract(source)?;
    std::fs::create_dir_all(directory).map_err(|e| {
        format!(
            "opening export: reason=create_dir_failed error={}",
            e.kind()
        )
    })?;
    std::fs::write(directory.join(DUMP), output).map_err(|e| {
        format!(
            "opening export: reason=write_failed file={DUMP} error={}",
            e.kind()
        )
    })
}

fn invalid(context: &str) -> String {
    format!("opening export: reason=unexpected_structure context={context}")
}

fn one<'a>(mut items: impl Iterator<Item = &'a str>, context: &str) -> Result<&'a str, String> {
    let first = items
        .next()
        .ok_or_else(|| format!("opening export: reason=missing context={context}"))?;
    if items.next().is_some() {
        return Err(format!(
            "opening export: reason=duplicate context={context}"
        ));
    }
    Ok(first)
}

fn number(text: &str) -> Result<i64, String> {
    let (whole, fraction) = text.split_once('.').unwrap_or((text, ""));
    if !(1..=7).contains(&whole.len())
        || !whole.bytes().all(|b| b.is_ascii_digit())
        || fraction.len() > 4
        || !fraction.bytes().all(|b| b.is_ascii_digit())
        || (text.contains('.') && fraction.is_empty())
    {
        return Err(invalid("numeric literal"));
    }
    let whole = whole
        .parse::<i64>()
        .map_err(|_| invalid("numeric literal"))?;
    let frac = fraction.parse::<i64>().unwrap_or(0) * 10i64.pow(4 - fraction.len() as u32);
    Ok(whole * SCALE + frac)
}

fn distance(text: &str) -> Result<i64, String> {
    let value = number(text)?;
    if (1..=LIMIT).contains(&value) {
        Ok(value)
    } else {
        Err(invalid("distance range"))
    }
}

fn product(text: &str, symbol: &str, val: i64) -> Result<i64, String> {
    let raw = text
        .strip_suffix(symbol)
        .and_then(|s| s.strip_suffix('*'))
        .ok_or_else(|| invalid("multiplication"))?;
    let n = i128::from(number(raw)?) * i128::from(val);
    if n % i128::from(SCALE) != 0 || n / i128::from(SCALE) > i128::from(LIMIT) {
        return Err(invalid("multiplication precision or range"));
    }
    Ok((n / i128::from(SCALE)) as i64)
}

fn function<'a>(lines: &'a [String], name: &str) -> Result<&'a [String], String> {
    let prefix = format!("function{name}takes");
    let head = one(
        lines
            .iter()
            .filter(|line| line.starts_with(&prefix))
            .map(String::as_str),
        name,
    )?;
    let start = lines.iter().position(|line| line == head).unwrap() + 1;
    let end = lines[start..]
        .iter()
        .position(|line| line == "endfunction" || line.starts_with("function"))
        .ok_or_else(|| invalid(name))?
        + start;
    if lines[end] != "endfunction" {
        return Err(invalid(name));
    }
    Ok(&lines[start..end])
}

fn assignment<'a>(lines: &'a [String], left: &str) -> Result<&'a str, String> {
    let candidates = lines
        .iter()
        .filter_map(|line| line.split_once('='))
        .filter_map(|(key, value)| (key == left).then_some(value));
    one(candidates, left)
}

struct Branch<'a> {
    lines: std::slice::Iter<'a, String>,
    context: &'a str,
}

impl<'a> Branch<'a> {
    fn take(&mut self) -> Result<&'a str, String> {
        self.lines
            .next()
            .map(String::as_str)
            .ok_or_else(|| invalid(self.context))
    }

    fn exact(&mut self, expected: &str) -> Result<(), String> {
        if self.take()? == expected {
            Ok(())
        } else {
            Err(invalid(self.context))
        }
    }

    fn between(&mut self, prefix: &str, suffix: &str) -> Result<&'a str, String> {
        self.take()?
            .strip_prefix(prefix)
            .and_then(|s| s.strip_suffix(suffix))
            .ok_or_else(|| invalid(self.context))
    }

    fn hall(&mut self, id: &str, anchor: &str, head: &str) -> Result<(), String> {
        self.exact(&format!(
            "{head}CreateUnitAtLoc(whichPlayer,'{id}',{anchor},bj_UNIT_FACING)"
        ))
    }

    fn projected(&mut self, variable: &str, from: &str, to: &str) -> Result<i64, String> {
        distance(self.between(
            &format!("set{variable}=MeleeGetProjectedLoc({from},{to},"),
            ",0)",
        )?)
    }

    fn xy(&mut self, names: &str, anchor: &str) -> Result<(), String> {
        self.exact(&format!("set{names}X=GetLocationX({anchor})"))?;
        self.exact(&format!("set{names}Y=GetLocationY({anchor})"))
    }

    fn offset(
        &mut self,
        id: &str,
        anchor: &str,
        spacing: i64,
        head: &str,
    ) -> Result<[i64; 2], String> {
        let line = self.between(
            &format!("{head}CreateUnit(whichPlayer,'{id}',{anchor}X"),
            ",bj_UNIT_FACING)",
        )?;
        let (x, y) = line
            .split_once(&format!(",{anchor}Y"))
            .ok_or_else(|| invalid(self.context))?;
        let axis = |value: &str| {
            let (sign, literal) = value
                .split_at_checked(1)
                .ok_or_else(|| invalid(self.context))?;
            let factor = match sign {
                "+" => 1,
                "-" => -1,
                _ => return Err(invalid(self.context)),
            };
            Ok(factor * product(literal, "unitSpacing", spacing)?)
        };
        Ok([axis(x)?, axis(y)?])
    }

    fn clip(&mut self, anchor: &str, radius: &str) -> Result<(), String> {
        self.exact(&format!("set{anchor}=MeleeGetLocWithinRect({anchor},GetRectFromCircleBJ(GetUnitLoc(nearestMine),{radius}))"))
    }

    fn finish(mut self, with_mine: bool) -> Result<(), String> {
        // 这些语句不产出参数，但必须明确识别，不能跳过任意生成或控制流。
        if self.context == "Undead" {
            let location = if with_mine { "nearMineLoc" } else { "startLoc" };
            let blight = self.between(
                &format!("callSetBlightLoc(whichPlayer,{location},"),
                ",true)",
            )?;
            distance(blight)?;
        }
        if with_mine {
            let pair = self.between(
                "setheroLoc=MeleeGetProjectedLoc(GetUnitLoc(nearestMine),startLoc,",
                ")",
            )?;
            let (r, a) = pair.split_once(',').ok_or_else(|| invalid(self.context))?;
            distance(r)?;
            number(a)?;
        } else {
            let term = self.between("setheroLoc=Location(peonX,peonY-", "*unitSpacing)")?;
            number(term)?;
        }
        if self.lines.next().is_some() {
            return Err(invalid(self.context));
        }
        Ok(())
    }
}

const RACES: [(&str, &str, &str, &str, usize); 4] = [
    ("human", "Human", "htow", "hpea", 5),
    ("orc", "Orc", "ogre", "opeo", 5),
    ("undead", "Undead", "unpl", "uaco", 3),
    ("night_elf", "NightElf", "etol", "ewsp", 5),
];

fn extract_race(
    lines: &[String],
    (key, race, hall, worker, count): (&str, &str, &str, &str, usize),
    cell: i64,
) -> Result<(String, Option<String>), String> {
    let name = format!("MeleeStartingUnits{race}");
    let function = function(lines, &name)?;
    let step = distance(assignment(function, "localrealunitSpacing")?)?;
    let start = function
        .iter()
        .position(|line| line == "if(nearestMine!=null)then")
        .ok_or_else(|| invalid(&name))?;
    let end = start
        + 1
        + function[start + 1..]
            .iter()
            .position(|line| line == "endif")
            .ok_or_else(|| invalid(&name))?;
    let branches = &function[start + 1..end];
    let otherwise = branches
        .iter()
        .position(|line| line == "else")
        .ok_or_else(|| invalid(&name))?;
    if function.get(start.wrapping_sub(1)).map(String::as_str)
        != Some("setnearestMine=MeleeFindNearestMine(startLoc,bj_MELEE_MINE_SEARCH_RADIUS)")
        || function
            .iter()
            .filter(|line| *line == "if(nearestMine!=null)then")
            .count()
            != 1
        || !function[end + 1..].windows(4).any(|block| {
            block
                == [
                    "if(doCamera)then",
                    "callSetCameraPositionForPlayer(whichPlayer,peonX,peonY)",
                    "callSetCameraQuickPositionForPlayer(whichPlayer,peonX,peonY)",
                    "endif",
                ]
        })
        || function[..start]
            .iter()
            .chain(&function[end + 1..])
            .any(|line| line.contains("CreateUnit"))
    {
        return Err(invalid(&name));
    }
    let mut on = Branch {
        lines: branches[..otherwise].iter(),
        context: race,
    };
    let mut off = Branch {
        lines: branches[otherwise + 1..].iter(),
        context: race,
    };
    let mine = "GetUnitLoc(nearestMine)";
    let hall_head = if race == "Human" {
        "settownHall="
    } else {
        "call"
    };
    let mut extra = None;
    let worker_anchor = if race == "NightElf" {
        let base_distance = on.projected("nearMineLoc", mine, "startLoc")?;
        on.clip("nearMineLoc", "minTreeDist")?;
        on.hall(hall, "nearMineLoc", "settree=")?;
        on.exact("callIssueTargetOrder(tree,\"entangleinstant\",nearestMine)")?;
        let base_clip = product(
            assignment(function, "localrealminTreeDist")?,
            "bj_CELLWIDTH",
            cell,
        )?;
        let worker_clip = product(
            assignment(function, "localrealminWispDist")?,
            "bj_CELLWIDTH",
            cell,
        )?;
        if base_clip == 0 || worker_clip == 0 {
            return Err(invalid("clip radius"));
        }
        extra = Some(format!(
            r#""night_elf_geometry":{{"base_distance":{base_distance},"base_clip":{base_clip},"worker_clip":{worker_clip}}}"#
        ));
        "wispLoc"
    } else {
        on.hall(hall, "startLoc", hall_head)?;
        "nearMineLoc"
    };
    let ghoul = if race == "Undead" {
        on.exact("setnearestMine=BlightGoldMineForPlayerBJ(nearestMine,whichPlayer)")?;
        let distance = on.projected("nearTownLoc", "startLoc", mine)?;
        on.xy("ghoul", "nearTownLoc")?;
        let offset = on.offset(
            "ugho",
            "ghoul",
            step,
            "setbj_ghoul[GetPlayerId(whichPlayer)]=",
        )?;
        Some((distance, offset))
    } else {
        None
    };
    let worker_distance = on.projected(worker_anchor, mine, "startLoc")?;
    if race == "NightElf" {
        on.clip(worker_anchor, "minWispDist")?;
    }
    on.xy("peon", worker_anchor)?;
    off.hall(hall, "startLoc", hall_head)?;
    off.exact("setpeonX=GetLocationX(startLoc)")?;
    let south_distance = distance(off.between("setpeonY=GetLocationY(startLoc)-", "")?)?;
    let mut mine_offsets = Vec::with_capacity(count);
    let mut south_offsets = Vec::with_capacity(count);
    for _ in 0..count {
        mine_offsets.push(on.offset(worker, "peon", step, "call")?);
        south_offsets.push(off.offset(worker, "peon", step, "call")?);
    }
    if let Some((distance, mine_offset)) = ghoul {
        let south_offset = off.offset("ugho", "peon", step, "call")?;
        extra = Some(format!(
            r#""undead_ghoul":{{"distance":{distance},"mine_offset":{mine_offset:?},"south_offset":{south_offset:?}}}"#
        ));
    }
    on.finish(true)?;
    off.finish(false)?;
    Ok((
        format!(
            r#""{key}":{{"worker_distance":{worker_distance},"mine_offsets":{mine_offsets:?},"south_distance":{south_distance},"south_offsets":{south_offsets:?}}}"#
        ),
        extra,
    ))
}

fn extract(script: &str) -> Result<String, String> {
    let lines = script
        .lines()
        .map(|line| line.split_once("//").map_or(line, |(code, _)| code))
        .map(|line| {
            line.chars()
                .filter(|c| !c.is_ascii_whitespace())
                .collect::<String>()
        })
        .filter(|line| !line.is_empty())
        .collect::<Vec<_>>();
    let radius = distance(assignment(
        &lines,
        "constantrealbj_MELEE_MINE_SEARCH_RADIUS",
    )?)?;
    let cell = distance(assignment(&lines, "constantrealbj_CELLWIDTH")?)?;
    let facing = number(assignment(&lines, "constantrealbj_UNIT_FACING")?)?;
    if facing >= 360 * SCALE {
        return Err(invalid("facing range"));
    }
    let mut entries = vec![format!(
        r#""version":1,"search_radius":{radius},"facing_degrees":{facing}"#
    )];
    for race in RACES {
        let (params, extra) = extract_race(&lines, race, cell)?;
        entries.push(params);
        entries.extend(extra);
    }
    Ok(format!("{{\n{}\n}}\n", entries.join(",\n")))
}
