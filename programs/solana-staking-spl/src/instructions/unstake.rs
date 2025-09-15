use anchor_lang::prelude::*;
use anchor_spl::token_interface::{self, Mint, TokenAccount, TokenInterface, TransferChecked};

use crate::{
    constant::{POOL_AUTHORITY_SEED, STAKE_VAULT_SEED, STAKING_POOL_SEED, USER_STAKE_INFO_SEED},
    errors::ErrorCode,
    events::UnstakeEvent,
    states::{StakingPool, UserStakeInfo},
    utils::calculate_rewards,
};

#[derive(Accounts)]
#[instruction(amount:u64)]
pub struct UnstakeTokens<'info> {
    // User Signer
    #[account(mut)]
    pub user: Signer<'info>,
    // Staking Pool
    #[account(
        mut,
        seeds = [STAKING_POOL_SEED,staking_pool.owner.key().as_ref()],
        bump = staking_pool.pool_bump
    )]
    pub staking_pool: Account<'info, StakingPool>,
    /// CHECK: use PDA for token operation
    #[account(
        seeds = [POOL_AUTHORITY_SEED,staking_pool.key().as_ref()],
        bump = staking_pool.pool_authority_bump
    )]
    pub pool_authority: UncheckedAccount<'info>,
    // User Info
    #[account(
        mut,
        constraint = user_stake_info.staker == user.key(),
        constraint = user_stake_info.amount >= amount @ ErrorCode::InsufficientStake,
        seeds =  [USER_STAKE_INFO_SEED,user.key().as_ref(),staking_pool.key().as_ref()],
        bump
    )]
    pub user_stake_info: Account<'info, UserStakeInfo>,
    // User Stake ATA
    #[account(
        mut,
        constraint = user_staking_token.mint == staking_pool.stake_mint,
        constraint = user_staking_token.owner == user.key()
    )]
    pub user_staking_token: InterfaceAccount<'info, TokenAccount>,
    // Pool Stake
    #[account(
        mut,
        constraint = pool_stake_vault.mint == staking_pool.stake_mint,
        seeds = [STAKE_VAULT_SEED,staking_pool.key().as_ref()],
        bump
    )]
    pub pool_stake_vault: InterfaceAccount<'info, TokenAccount>,
    #[account(
        constraint = stake_mint.key() == staking_pool.stake_mint
    )]
    pub stake_mint: InterfaceAccount<'info, Mint>,
    pub token_program: Interface<'info, TokenInterface>,
}

pub fn unstake_token_handler(ctx: Context<UnstakeTokens>, amount: u64) -> Result<()> {
    // Get the Pool Info
    let pool = &mut ctx.accounts.staking_pool;
    let pool_key = pool.key();
    // Get the User Staking Details
    let user_stake = &mut ctx.accounts.user_stake_info;
    // Get the current time
    let current_time = Clock::get()?.unix_timestamp;

    require!(amount > 0, ErrorCode::InvalidAmount);

    // Calculate and add pending rewards
    let pending_rewards = calculate_rewards(
        user_stake.amount,
        pool.apy_rate,
        current_time - user_stake.last_update_at,
    )?;
    user_stake.pending_rewards = user_stake
        .pending_rewards
        .checked_add(pending_rewards)
        .ok_or(ErrorCode::MathOverflow)?;

    // Transfer stake tokens back to user
    let seeds = &[
        POOL_AUTHORITY_SEED,
        pool_key.as_ref(),
        &[pool.pool_authority_bump],
    ];
    let signer_seeds = &[&seeds[..]];

    let transfer_accounts = TransferChecked {
        from: ctx.accounts.pool_stake_vault.to_account_info(),
        mint: ctx.accounts.stake_mint.to_account_info(),
        to: ctx.accounts.user_staking_token.to_account_info(),
        authority: ctx.accounts.pool_authority.to_account_info(),
    };

    let decimals = ctx.accounts.stake_mint.decimals;

    token_interface::transfer_checked(
        CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            transfer_accounts,
            signer_seeds,
        ),
        amount,
        decimals,
    )?;

    // Update records
    user_stake.amount = user_stake
        .amount
        .checked_sub(amount)
        .ok_or(ErrorCode::MathOverflow)?;
    user_stake.last_update_at = current_time;

    pool.total_staked = pool
        .total_staked
        .checked_sub(amount)
        .ok_or(ErrorCode::MathOverflow)?;

    emit!(UnstakeEvent {
        user: ctx.accounts.user.key(),
        amount,
        remaining_staked: user_stake.amount,
    });
    Ok(())
}
