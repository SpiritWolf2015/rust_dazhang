use super::{OpeningRole, Point, Race, SeatGeometry, closest, geometry};
use w3_content::melee_opening::OpeningParameters;

const RAW_PER_WORLD: i64 = 65_536;
const PARAM_PER_WORLD: i64 = 640_000;

fn parameters() -> OpeningParameters {
    fn race(worker: i64, south: i64, count: i64) -> String {
        let offsets = |sign| {
            (0..count)
                .map(|i| {
                    format!(
                        "[{},{}]",
                        i * sign * PARAM_PER_WORLD,
                        sign * PARAM_PER_WORLD
                    )
                })
                .collect::<Vec<_>>()
                .join(",")
        };
        format!(
            r#"{{"worker_distance":{},"south_distance":{},"mine_offsets":[{}],"south_offsets":[{}]}}"#,
            worker * PARAM_PER_WORLD,
            south * PARAM_PER_WORLD,
            offsets(1),
            offsets(-1),
        )
    }
    let night_elf_geometry = format!(
        r#"{{"base_distance":{},"base_clip":{},"worker_clip":{}}}"#,
        10 * PARAM_PER_WORLD,
        4 * PARAM_PER_WORLD,
        7 * PARAM_PER_WORLD,
    );
    let ghoul = format!(
        r#"{{"distance":{},"mine_offset":[{},{}],"south_offset":[0,{}]}}"#,
        5 * PARAM_PER_WORLD,
        -2 * PARAM_PER_WORLD,
        PARAM_PER_WORLD,
        -3 * PARAM_PER_WORLD,
    );
    let input = format!(
        r#"{{"version":1,"search_radius":{},"facing_degrees":2700000,
        "human":{},"orc":{},"undead":{},"night_elf":{},
        "undead_ghoul":{ghoul},"night_elf_geometry":{night_elf_geometry}}}"#,
        12 * PARAM_PER_WORLD,
        race(5, 2, 5),
        race(10, 3, 5),
        race(15, 4, 3),
        race(20, 5, 5),
    );
    w3_content::melee_opening::parse(input.as_bytes()).unwrap()
}

fn p(world: Point) -> Point {
    world.map(|axis| axis * RAW_PER_WORLD)
}

fn check(layout: SeatGeometry, focus: Point, expected: &[(&str, OpeningRole, Point)]) {
    assert_eq!(layout.focus, p(focus));
    assert_eq!(layout.facing, w3_core::ANGLE_SCALE * 3 / 4);
    let entries: Vec<_> = layout
        .positions
        .into_iter()
        .map(|entry| (entry.key, entry.role, entry.point))
        .collect();
    let expected: Vec<_> = expected
        .iter()
        .map(|&(key, role, point)| (key, role, p(point)))
        .collect();
    assert_eq!(entries, expected);
}

#[test]
fn four_races_keep_world_axis_offsets_between_hall_and_mine() {
    use OpeningRole::{Base, Fighter, Worker};
    let params = parameters();
    // 目标方向为 (6,-8)，距离 10；先放一个稍远的候选，防止退化成首矿。
    let mine = [p([31, 30]), p([14, 38])];
    let solve = |race| geometry(&params, p([20, 30]), &mine, race).unwrap();
    check(
        solve(Race::Human),
        [17, 34],
        &[
            ("htow", Base, [20, 30]),
            ("hpea", Worker, [17, 35]),
            ("hpea", Worker, [18, 35]),
            ("hpea", Worker, [19, 35]),
            ("hpea", Worker, [20, 35]),
            ("hpea", Worker, [21, 35]),
        ],
    );
    check(
        solve(Race::Orc),
        [20, 30],
        &[
            ("ogre", Base, [20, 30]),
            ("opeo", Worker, [20, 31]),
            ("opeo", Worker, [21, 31]),
            ("opeo", Worker, [22, 31]),
            ("opeo", Worker, [23, 31]),
            ("opeo", Worker, [24, 31]),
        ],
    );
    check(
        solve(Race::Undead),
        [23, 26],
        &[
            ("unpl", Base, [20, 30]),
            ("ugho", Fighter, [15, 35]),
            ("uaco", Worker, [23, 27]),
            ("uaco", Worker, [24, 27]),
            ("uaco", Worker, [25, 27]),
        ],
    );
    check(
        solve(Race::NightElf),
        [21, 31],
        &[
            ("etol", Base, [18, 34]),
            ("ewsp", Worker, [21, 32]),
            ("ewsp", Worker, [22, 32]),
            ("ewsp", Worker, [23, 32]),
            ("ewsp", Worker, [24, 32]),
            ("ewsp", Worker, [25, 32]),
        ],
    );
}

#[test]
fn no_mine_uses_each_races_south_anchor_and_original_hall_location() {
    use OpeningRole::{Base, Fighter, Worker};
    let params = parameters();
    // 不同于有矿夹具的地图象限；范围外矿不能影响焦点。
    let start = p([-20, -30]);
    let solve = |race| geometry(&params, start, &[p([-7, -30])], race).unwrap();
    check(
        solve(Race::Human),
        [-20, -32],
        &[
            ("htow", Base, [-20, -30]),
            ("hpea", Worker, [-20, -33]),
            ("hpea", Worker, [-21, -33]),
            ("hpea", Worker, [-22, -33]),
            ("hpea", Worker, [-23, -33]),
            ("hpea", Worker, [-24, -33]),
        ],
    );
    check(
        solve(Race::Orc),
        [-20, -33],
        &[
            ("ogre", Base, [-20, -30]),
            ("opeo", Worker, [-20, -34]),
            ("opeo", Worker, [-21, -34]),
            ("opeo", Worker, [-22, -34]),
            ("opeo", Worker, [-23, -34]),
            ("opeo", Worker, [-24, -34]),
        ],
    );
    check(
        solve(Race::Undead),
        [-20, -34],
        &[
            ("unpl", Base, [-20, -30]),
            ("uaco", Worker, [-20, -35]),
            ("uaco", Worker, [-21, -35]),
            ("uaco", Worker, [-22, -35]),
            ("ugho", Fighter, [-20, -37]),
        ],
    );
    check(
        solve(Race::NightElf),
        [-20, -35],
        &[
            ("etol", Base, [-20, -30]),
            ("ewsp", Worker, [-20, -36]),
            ("ewsp", Worker, [-21, -36]),
            ("ewsp", Worker, [-22, -36]),
            ("ewsp", Worker, [-23, -36]),
            ("ewsp", Worker, [-24, -36]),
        ],
    );
}

#[test]
fn nearest_mine_includes_boundary_and_breaks_ties_by_x_then_y() {
    let start = p([10, 10]);
    let boundary = p([6, 13]);
    let just_outside = [boundary[0], boundary[1] + 1];
    let radius = 5 * RAW_PER_WORLD;
    assert_eq!(
        closest(start, &[just_outside, boundary], radius),
        Some(boundary)
    );
    assert_eq!(closest(start, &[just_outside], radius), None);
    assert_eq!(closest(start, &[boundary, start], radius), None);
    let candidates = [p([14, 13]), p([6, 13]), p([6, 7])];
    assert_eq!(closest(start, &candidates, radius), Some(p([6, 7])));
    assert_eq!(
        closest(
            start,
            &candidates.into_iter().rev().collect::<Vec<_>>(),
            radius
        ),
        Some(p([6, 7]))
    );
}
