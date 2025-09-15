#![allow(unexpected_cfgs)]
use anchor_lang::prelude::*;
pub mod constant;
pub mod errors;
pub mod events;
pub mod instructions;
pub mod states;
pub mod utils;

use instructions::*;

declare_id!("FFwNTe2zGGcayfcgLTTr8hyo5wLDwMgNBE8ozqKjMSD7");

#[program]
pub mod solana_staking_spl {

    use super::*;

    pub fn initialize_pool(ctx: Context<InitializeStakingPool>, apy_rate: u16) -> Result<()> {
        return instructions::initialize_pool_handler(ctx, apy_rate);
    }
    pub fn stake_tokens(ctx: Context<StakeTokens>, amount: u64) -> Result<()> {
        return stake_tokens_handler(ctx, amount);
    }

    pub fn unstake_tokens(ctx: Context<UnstakeTokens>, amount: u64) -> Result<()> {
        return unstake_token_handler(ctx, amount);
    }

    pub fn claim_rewards(ctx: Context<ClaimRewards>) -> Result<()> {
        return claim_rewards_handler(ctx);
    }
}
