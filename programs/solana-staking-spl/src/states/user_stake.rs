use anchor_lang::prelude::*;

#[account]
#[derive(InitSpace)]
pub struct UserStakeInfo {
    // User Pub Key
    pub staker: Pubkey,
    // Staking Pool
    pub pool: Pubkey,
    // Stake Amount
    pub amount: u64,
    // Pending reward to claim
    pub pending_rewards: u64,
    // Total claimed reward
    pub total_claimed: u64,
    // Last timestamp
    pub last_update_at: i64,
}
