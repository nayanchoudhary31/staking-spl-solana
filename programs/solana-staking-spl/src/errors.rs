use anchor_lang::prelude::*;
// 🚨 ERRORS
#[error_code]
pub enum ErrorCode {
    #[msg("Pool is not active")]
    PoolInactive,
    #[msg("Invalid amount")]
    InvalidAmount,
    #[msg("Amount below minimum")]
    BelowMinimum,
    #[msg("Insufficient balance")]
    InsufficientBalance,
    #[msg("Insufficient stake")]
    InsufficientStake,
    #[msg("Math operation overflow")]
    MathOverflow,
    #[msg("No rewards to claim")]
    NoRewardsToClaim,
    #[msg("Tokens are still locked")]
    TokensStillLocked,
    #[msg("Invalid mint authority")]
    InvalidMintAuthority,
}
