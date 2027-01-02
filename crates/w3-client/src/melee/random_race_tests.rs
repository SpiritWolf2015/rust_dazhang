//! 随机种族解析的 CPU 回归：确定性 / 四族覆盖 / 各端同源 / 形态①反例。

use super::{derive, resolve_random_races};
use crate::melee::Race;

/// 纯函数源码（禁止墙钟 / 浮点 / 新随机流 / 权威状态写入的源码级判据）。
const RANDOM_RACE_SRC: &str = include_str!("random_race.rs");

/// 同一冻结输入重复解析与跨「端点」重算都逐项一致，且只产出四族。
#[test]
fn frozen_inputs_derive_identical_races_on_every_endpoint() {
    let inputs = (0u64..64).map(|seed| seed.wrapping_mul(0x5eed));
    for seed in inputs {
        let local = resolve_random_races(seed, [1, 2], [Race::Random, Race::Random]);
        let remote = resolve_random_races(seed, [1, 2], [Race::Random, Race::Random]);
        assert_eq!(local, remote, "reason=endpoints_must_agree seed={seed}");
        assert!(local.iter().all(|race| Race::FOUR.contains(race)));
        // 置换席位顺序必须改变取键，证明席位号参与派生、不是全局常量。
        assert_ne!(
            derive(seed, 1),
            derive(seed, 2),
            "reason=seat_must_participate seed={seed}"
        );
    }
    // 冻结对局种子下的可复现具体结果（防公式被静默改写）。
    assert_eq!(
        resolve_random_races(0x5eed, [1, 2], [Race::Random, Race::Random]),
        [Race::Undead, Race::NightElf]
    );
}

/// 四族覆盖：席位 1 / 席位 2 在 64 个冻结 seed 上各自命中全部四族。
#[test]
fn derivation_covers_all_four_races_per_seat() {
    for (index, seat) in [1u8, 2].iter().enumerate() {
        let mut seen = [false; 4];
        for seed in 0u64..64 {
            let resolved = resolve_random_races(seed, [1, 2], [Race::Random, Race::Random]);
            let pick = Race::FOUR
                .iter()
                .position(|race| *race == resolved[index])
                .expect("resolved race must be one of the four");
            seen[pick] = true;
        }
        assert!(
            seen.iter().all(|hit| *hit),
            "reason=four_races_not_covered seat={seat}"
        );
    }
}

/// 非 Random 原样返回；单个 Random 不影响另一席的具体族。
#[test]
fn concrete_races_pass_through_unchanged() {
    let races = [Race::Orc, Race::Random];
    let resolved = resolve_random_races(0x5eed, [1, 2], races);
    assert_eq!(resolved[0], Race::Orc);
    assert!(Race::FOUR.contains(&resolved[1]));
    assert_eq!(
        resolve_random_races(0x5eed, [1, 2], [Race::Human, Race::NightElf]),
        [Race::Human, Race::NightElf]
    );
    assert_eq!(
        resolved[1],
        resolve_random_races(0x5eed, [1, 2], [Race::Random, Race::Random])[1],
        "reason=other_seat_must_not_affect_derivation"
    );
}

/// 源码级边界：无墙钟 / 无浮点 / 无 `HashMap` / 无权威状态提交路径。
#[test]
fn derivation_is_pure_integer_and_free_of_authority_writes() {
    for forbidden in [
        "SystemTime",
        "Instant::now",
        "rand::",
        "HashMap",
        "step()",
        "submit_command",
        "submit_gameplay_command",
        "f64",
        "f32",
    ] {
        assert!(
            !RANDOM_RACE_SRC.contains(forbidden),
            "reason=forbidden_source_token token={forbidden}"
        );
    }
    assert!(RANDOM_RACE_SRC.contains("pub fn resolve_random_races("));
    assert!(RANDOM_RACE_SRC.contains("Race::FOUR"));
    assert!(RANDOM_RACE_SRC.contains("wrapping_mul(FNV_PRIME)"));
}

/// 形态①反例元断言：各端不同源 / 本地随机流 / 席位无关三种缺陷态必判红。
#[test]
fn defect_derivation_states_fail_the_same_criteria() {
    let formal = resolve_random_races(0x5eed, [1, 2], [Race::Random, Race::Random]);
    assert!(formal.iter().all(|race| Race::FOUR.contains(race)));
    // 缺陷态 ①：另一端用不同 seed（各端不同源），逐项比对必须失败。
    let divergent = resolve_random_races(0x5eee, [1, 2], [Race::Random, Race::Random]);
    assert_ne!(formal, divergent, "reason=divergent_seed_must_differ");
    // 缺陷态 ②：把席位号从派生中删掉，两席恒同族、席位序不再影响结果。
    let seat_less = |seed: u64, seats: [u8; 2], races: [Race; 2]| {
        let pick = (super::derive(seed, 0) % Race::FOUR.len() as u64) as usize;
        let _ = seats;
        [
            if races[0] == Race::Random {
                Race::FOUR[pick]
            } else {
                races[0]
            },
            if races[1] == Race::Random {
                Race::FOUR[pick]
            } else {
                races[1]
            },
        ]
    };
    let seat_less_result = seat_less(0x5eed, [1, 2], [Race::Random, Race::Random]);
    assert_eq!(seat_less_result[0], seat_less_result[1]);
    assert_eq!(
        seat_less_result,
        seat_less(0x5eed, [2, 1], [Race::Random, Race::Random])
    );
    assert_ne!(
        formal, seat_less_result,
        "reason=seat_less_derivation_must_be_detected"
    );
    // 缺陷态 ③：静默回落人族段，绕过四族覆盖。
    let fallback = |_seed: u64, _seats: [u8; 2], _races: [Race; 2]| [Race::Human; 2];
    let mut fallback_hits = [false; 4];
    for seed in 0u64..64 {
        let pick = Race::FOUR
            .iter()
            .position(|race| *race == fallback(seed, [1, 2], [Race::Random, Race::Random])[0])
            .expect("fallback race must be one of the four");
        fallback_hits[pick] = true;
    }
    assert!(
        !fallback_hits.iter().all(|hit| *hit),
        "reason=silent_human_fallback_must_fail"
    );
    // 元断言：正式态仍通过，防判据恒真。
    assert_eq!(
        formal,
        resolve_random_races(0x5eed, [1, 2], [Race::Random, Race::Random])
    );
}
