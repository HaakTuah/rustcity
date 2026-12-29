//! Reproducible samples and opening balances shared by construction and audits.
use crate::model::{MAX_TICK, TICKS_PER_DAY, WAGE};

// Stateless samples make the schedule independent of observation and of the order of visits.
pub(crate) fn sample(seed: u64, index: usize, stream: u32) -> u64 {
    let mut z = seed
        .wrapping_add((index as u64) << 32)
        .wrapping_add(u64::from(stream));
    z = z.wrapping_add(0x9e3779b97f4a7c15);
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
    z ^ (z >> 31)
}

pub(crate) fn opening_cash(seed: u64, id: usize) -> i64 {
    12_000 + (sample(seed, id, 0) % 4_001) as i64
}

pub(crate) fn opening_payroll(residents: usize) -> i64 {
    residents as i64 * i64::from(MAX_TICK / TICKS_PER_DAY) * WAGE
}
