use crate::errors::ErrorCode::*;
use anchor_lang::prelude::*;
/// reward = amount * apy_rate * time  / 10000 * No of seconds in an year
pub fn calculate_rewards(staked_amount: u64, apy_rate: u16, time_elapsed: i64) -> Result<u64> {
    let staked_amount = staked_amount as u128;
    let apy_rate = apy_rate as u128;
    let time_elapsed = time_elapsed as u128;
    let seconds_in_year: u128 = 365u128 * 24 * 60 * 60; // 31_536_000

    let numerator = staked_amount
        .checked_mul(apy_rate)
        .ok_or(MathOverflow)?
        .checked_mul(time_elapsed)
        .ok_or(MathOverflow)?;
    let demoninator = (10000 as u128)
        .checked_mul(seconds_in_year)
        .ok_or(MathOverflow)?;
    let reward = numerator.checked_div(demoninator).ok_or(MathOverflow)?;

    Ok(reward as u64)
}
