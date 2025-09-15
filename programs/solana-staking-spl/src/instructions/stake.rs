use anchor_lang::prelude::*;
use anchor_spl::token_interface::{self, Mint, TokenAccount, TokenInterface, TransferChecked};

use crate::{
    constant::{ANCHOR_DISCRIMINATOR, STAKE_VAULT_SEED, STAKING_POOL_SEED, USER_STAKE_INFO_SEED},
    errors::ErrorCode,
    events::StakeEvent,
    states::{StakingPool, UserStakeInfo},
    utils::calculate_rewards,
};

#[derive(Accounts)]
#[instruction(amount:u64)]
pub struct StakeTokens<'info> {
    #[account(mut)]
    pub user: Signer<'info>,

    #[account(
        mut,
        constraint = staking_pool.is_active @ ErrorCode::PoolInactive,
        seeds = [STAKING_POOL_SEED, staking_pool.owner.key() .as_ref()],
        bump = staking_pool.pool_bump
    )]
    pub staking_pool: Account<'info, StakingPool>,

    // User's staking record
    #[account(
        init_if_needed,
        payer = user,
        space = ANCHOR_DISCRIMINATOR + UserStakeInfo::INIT_SPACE,
        seeds = [USER_STAKE_INFO_SEED, user.key().as_ref(), staking_pool.key().as_ref()],
        bump
    )]
    pub user_stake: Account<'info, UserStakeInfo>,

    // User's stake token account
    #[account(
        mut,
        constraint = user_stake_token_account.mint == staking_pool.stake_mint,
        constraint = user_stake_token_account.owner == user.key(),
        constraint = user_stake_token_account.amount >= amount @ ErrorCode::InsufficientBalance
    )]
    pub user_stake_token_account: InterfaceAccount<'info, TokenAccount>,

    // Pool's vault for holding staked tokens
    #[account(
        mut,
        constraint = pool_stake_vault.mint == staking_pool.stake_mint,
        seeds = [STAKE_VAULT_SEED, staking_pool.key().as_ref()],
        bump
    )]
    pub pool_stake_vault: InterfaceAccount<'info, TokenAccount>,

    pub stake_mint: InterfaceAccount<'info, Mint>,
    pub token_program: Interface<'info, TokenInterface>,
    pub system_program: Program<'info, System>,
}

// Stake tokens to earn rewards
pub fn stake_tokens_handler(ctx: Context<StakeTokens>, amount: u64) -> Result<()> {
    let pool = &mut ctx.accounts.staking_pool;
    let user_stake = &mut ctx.accounts.user_stake;
    let current_time = Clock::get()?.unix_timestamp;

    // Security checks
    require!(pool.is_active, ErrorCode::PoolInactive);
    require!(amount > 0, ErrorCode::InvalidAmount);

    // Calculate any pending rewards before updating stake
    if user_stake.amount > 0 {
        let pending_rewards = calculate_rewards(
            user_stake.amount,
            pool.apy_rate,
            current_time - user_stake.last_update_at,
        )?;
        user_stake.pending_rewards = user_stake
            .pending_rewards
            .checked_add(pending_rewards)
            .ok_or(ErrorCode::MathOverflow)?;
    }

    // Transfer stake tokens from user to pool
    let transfer_accounts = TransferChecked {
        from: ctx.accounts.user_stake_token_account.to_account_info(),
        mint: ctx.accounts.stake_mint.to_account_info(),
        to: ctx.accounts.pool_stake_vault.to_account_info(),
        authority: ctx.accounts.user.to_account_info(),
    };
    token_interface::transfer_checked(
        CpiContext::new(
            ctx.accounts.token_program.to_account_info(),
            transfer_accounts,
        ),
        amount,
        ctx.accounts.stake_mint.decimals,
    )?;

    // Update user stake record
    user_stake.staker = ctx.accounts.user.key();
    user_stake.pool = pool.key();
    user_stake.amount = user_stake
        .amount
        .checked_add(amount)
        .ok_or(ErrorCode::MathOverflow)?;
    user_stake.last_update_at = current_time;

    // Update pool totals
    pool.total_staked = pool
        .total_staked
        .checked_add(amount)
        .ok_or(ErrorCode::MathOverflow)?;

    emit!(StakeEvent {
        user: ctx.accounts.user.key(),
        amount,
        total_staked: user_stake.amount,
    });

    Ok(())
}
