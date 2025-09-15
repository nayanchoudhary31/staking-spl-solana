use anchor_lang::prelude::*;

#[account]
#[derive(InitSpace)]
pub struct StakingPool {
    // Owner of the Program
    pub owner: Pubkey,
    // Pub for staked token
    pub stake_mint: Pubkey,
    // Pub for reward token
    pub reward_mint: Pubkey,
    // Total Amount Staked
    pub total_staked: u64,
    // APY rate in basis
    pub apy_rate: u16, // (500 = 5%)
    // Pool Bump
    pub pool_bump: u8,
    // Pool Authority Bump
    pub pool_authority_bump: u8,
    // Pool Status
    pub is_active: bool,
    // Timestamp at pool was created
    pub created_at: i64,
}
