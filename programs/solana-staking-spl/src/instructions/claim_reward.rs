use anchor_lang::prelude::*;
use anchor_spl::token_interface::{self,Mint, MintTo, TokenAccount, TokenInterface};

use crate::{
    constant::{POOL_AUTHORITY_SEED, STAKING_POOL_SEED, USER_STAKE_INFO_SEED},
    errors::ErrorCode,
    events::RewardClaimedEvent,
    states::{StakingPool, UserStakeInfo},
    utils::calculate_rewards,
};
#[derive(Accounts)]
pub struct ClaimRewards<'info> {
    #[account(mut)]
    pub user: Signer<'info>,

    #[account(
        constraint = staking_pool.is_active @ ErrorCode::PoolInactive,
        seeds = [STAKING_POOL_SEED,staking_pool.owner.key().as_ref()],
        bump = staking_pool.pool_bump
    )]
    pub staking_pool: Account<'info, StakingPool>,

    #[account(
        mut,
        constraint = user_stake.staker == user.key(),
        constraint = user_stake.pool == staking_pool.key(),
        seeds = [USER_STAKE_INFO_SEED, user.key().as_ref(), staking_pool.key().as_ref()],
        bump
    )]
    pub user_stake: Account<'info, UserStakeInfo>,

    // Pool authority (can mint reward tokens)
    /// CHECK: PDA authority
    #[account(
        seeds = [POOL_AUTHORITY_SEED, staking_pool.key().as_ref()],
        bump = staking_pool.pool_authority_bump
    )]
    pub pool_authority: UncheckedAccount<'info>,

    // User's reward token account
    #[account(
        mut,
        constraint = user_reward_token_account.mint == staking_pool.reward_mint,
        constraint = user_reward_token_account.owner == user.key()
    )]
    pub user_reward_token_account: InterfaceAccount<'info, TokenAccount>,

    #[account(
        mut,
        constraint = reward_mint.key() == staking_pool.reward_mint
    )]
    pub reward_mint: InterfaceAccount<'info, Mint>,

    pub token_program: Interface<'info, TokenInterface>,
}

// Claim accumulated rewards
pub fn claim_rewards_handler(ctx: Context<ClaimRewards>) -> Result<()> {
    let pool = &ctx.accounts.staking_pool;
    let pool_key = pool.key();
    let user_stake = &mut ctx.accounts.user_stake;
    let current_time = Clock::get()?.unix_timestamp;

    // Calculate total rewards (pending + new)
    let new_rewards = calculate_rewards(
        user_stake.amount,
        pool.apy_rate,
        current_time - user_stake.last_update_at,
    )?;

    let total_rewards = user_stake
        .pending_rewards
        .checked_add(new_rewards)
        .ok_or(ErrorCode::MathOverflow)?;

    require!(total_rewards > 0, ErrorCode::NoRewardsToClaim);

    // Mint reward tokens to user
    let seeds = &[
        POOL_AUTHORITY_SEED,
        pool_key.as_ref(),
        &[pool.pool_authority_bump],
    ];
    let signer_seeds = &[&seeds[..]];

    let mint_accounts = MintTo {
        mint: ctx.accounts.reward_mint.to_account_info(),
        to: ctx.accounts.user_reward_token_account.to_account_info(),
        authority: ctx.accounts.pool_authority.to_account_info(),
    };

    token_interface::mint_to(
        CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            mint_accounts,
            signer_seeds,
        ),
        total_rewards,
    )?;

    // Reset user rewards and update timestamp
    user_stake.pending_rewards = 0;
    user_stake.last_update_at = current_time;
    user_stake.total_claimed = user_stake
        .total_claimed
        .checked_add(total_rewards)
        .ok_or(ErrorCode::MathOverflow)?;

    emit!(RewardClaimedEvent {
        user: ctx.accounts.user.key(),
        amount: total_rewards,
        total_claimed: user_stake.total_claimed,
    });

    Ok(())
}
