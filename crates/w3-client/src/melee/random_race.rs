//! 随机种族的装配前确定性解析（冻结输入派生、各端同源）。
//!
//! 房间 / CLI 可以给出 [`Race::Random`]，但按族帧 0 装配与按族呈现查表
//! 只接受四族之一。本模块用「冻结 seed + 席位号」的纯整数混合把随机族
//! 解析成 [`Race::FOUR`] 中的一项：冻结输入派生、各端同源、不进每帧
//! 状态哈希、不新增权威运行态字段、不新增随机流、不消耗 `RtsMatch` 的
//! 主 LCG、不读墙钟 / 本机状态 / 无序容器迭代顺序（ADR 0002 §1-4）。
//!
//! 解析结果属于装配期冻结输入：它只影响帧 0 按族 `DefId` 与表现层模型键，
//! 经 canonical 开局批进入 Ready 同源摘要；解析本身 MUST NOT 写回
//! `RtsMatch`、不进 FNV-1a 状态哈希或 `SNAPSHOT_VERSION` 定义的快照。

use super::defs::Race;

/// FNV-1a 64 偏移基准（与 `w3-net::melee::fnv1a64` 同族，纯整数）。
const FNV_OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
/// FNV-1a 64 素数（纯整数 `wrapping_mul`，不含浮点 / 超越函数）。
const FNV_PRIME: u64 = 0x0000_0100_0000_01b3;
/// seed 扩散用的奇数常量（黄金比 64 位整数近似，冻结编译期常量）。
const SEED_MIX: u64 = 0x9e37_79b9_7f4a_7c15;

/// 由冻结 seed 与席位号派生稳定的 64 位整数混合值。
///
/// 先以 `seed` 与常量相乘扩散，再把固定域分隔串 `race` 与席位号按
/// FNV-1a 逐字节混入，最后把高 32 位折回低位让低位也参与取模。
/// 全程 `u64` 整数位运算，同一 `(seed, seat)` 在任何端必得同一值。
fn derive(seed: u64, seat: u8) -> u64 {
    let mut hash = FNV_OFFSET ^ seed.wrapping_mul(SEED_MIX);
    for byte in [b'r', b'a', b'c', b'e', seat] {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(FNV_PRIME);
    }
    hash ^ (hash >> 32)
}

/// 装配前把 [`Race::Random`] 解析成四族之一；非 Random 原样返回。
///
/// `seed` 取冻结对局种子（两端同源），`seats` 按席位稳定升序给出
/// （本机 Melee 恒为 `[1, 2]`），`races` 按同一席位序给出房间权威槽位
/// 选族。每个 Random 只由自己的席位号与同一冻结 seed 决定，另一个席位
/// 是否 Random 不影响结果；返回值只含 [`Race::FOUR`] 四族。
/// 纯函数、冻结输入派生、各端同源、不进每帧状态哈希（ADR 0002）。
pub fn resolve_random_races(seed: u64, seats: [u8; 2], races: [Race; 2]) -> [Race; 2] {
    let mut resolved = races;
    for index in 0..2 {
        if races[index] == Race::Random {
            let pick = (derive(seed, seats[index]) % Race::FOUR.len() as u64) as usize;
            resolved[index] = Race::FOUR[pick];
        }
    }
    resolved
}

#[cfg(test)]
#[path = "random_race_tests.rs"]
mod tests;
