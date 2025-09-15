use anchor_lang::prelude::*;
use anchor_lang::solana_program::program_option::COption;
use anchor_spl::token_interface::{Mint, TokenAccount, TokenInterface};

use crate::{
    constant::{ANCHOR_DISCRIMINATOR, POOL_AUTHORITY_SEED, STAKE_VAULT_SEED, STAKING_POOL_SEED},
    states::StakingPool,
};

#[derive(Accounts)]
#[instruction(apy_rate:u16)]
pub struct InitializeStakingPool<'info> {
    #[account(mut)]
    pub owner: Signer<'info>,

    #[account(
        init,
        payer = owner,
        space = ANCHOR_DISCRIMINATOR + StakingPool::INIT_SPACE,
        seeds = [STAKING_POOL_SEED,owner.key().as_ref()],
        bump
    )]
    pub staking_pool: Account<'info, StakingPool>,

    #[account(
        seeds = [POOL_AUTHORITY_SEED,staking_pool.key().as_ref()],
        bump
    )]
    /// CHECK: PDA for token operation
    pub pool_authority: UncheckedAccount<'info>,
    // Pool Stake Vault
    #[account(
        init,
        payer = owner,
       token::mint = stake_mint,
       token::authority = pool_authority,
       seeds = [STAKE_VAULT_SEED,staking_pool.key().as_ref()],
       bump
    )]
    pub pool_stake_vault: InterfaceAccount<'info, TokenAccount>,

    pub stake_mint: InterfaceAccount<'info, Mint>,
    #[account(
        constraint = reward_mint.mint_authority == COption::Some(pool_authority.key())
    )]
    pub reward_mint: InterfaceAccount<'info, Mint>,
    pub token_program: Interface<'info, TokenInterface>,
    pub system_program: Program<'info, System>,
}

pub fn initialize_pool_handler(
    ctx: Context<InitializeStakingPool>,
    apy_rate: u16
) -> Result<()> {
    let pool = &mut ctx.accounts.staking_pool;
    pool.owner = ctx.accounts.owner.key();
    pool.stake_mint = ctx.accounts.stake_mint.key();
    pool.reward_mint = ctx.accounts.reward_mint.key();
    pool.apy_rate = apy_rate;
    pool.total_staked = 0;
    pool.is_active = true;
    pool.pool_bump = ctx.bumps.staking_pool;
    pool.pool_authority_bump = ctx.bumps.pool_authority;
    pool.created_at = Clock::get()?.unix_timestamp;
    msg!(
        "Staking pool initialized with {}% APY",
        apy_rate as f64 / 100.0
    );
    Ok(())
}
