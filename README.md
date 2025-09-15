## Solana Staking SPL (Anchor)

Minimal staking program built with Anchor. Users stake an SPL token into a pool to accrue rewards over time, can claim rewards, and can unstake at any time. The program uses PDAs for safe custody and mint authority.

### Features

- Stake SPL tokens into a vault owned by the program PDA
- Earn rewards at a configurable APY (basis points, e.g. 500 = 5.00%)
- Claim rewards (program mints the reward SPL token)
- Unstake to withdraw original stake from the vault
- Consistent CPI via `anchor_spl::token_interface`

### Architecture

- Program ID: set in `programs/solana-staking-spl/src/lib.rs`
- Key modules:
  - `states/`:
    - `StakingPool` – pool config and totals (includes `apy_rate: u16`)
    - `UserStakeInfo` – per-user stake, pending rewards, timestamps
  - `instructions/`:
    - `initialize_stake_pool.rs` – create pool, vault, and bind PDAs
    - `stake.rs` – transfer stake tokens → pool vault, update accounting
    - `unstake.rs` – transfer stake tokens ← pool vault, update accounting
    - `claim_reward.rs` – mint rewards to user using PDA mint authority
  - `utils/rewards.rs` – `calculate_rewards(amount, apy_bps, elapsed)` safe math
  - `events.rs` – `StakeEvent`, `UnstakeEvent`, `RewardClaimedEvent`
  - `errors.rs` – common program errors

### Accounts and PDAs

- `staking_pool` PDA: seeds `[b"staking_pool", owner]`
- `pool_authority` PDA: seeds `[b"pool_authority", staking_pool]` (signer for vault ops and reward minting)
- `pool_stake_vault` token account: seeds `[b"pool_staking_vault", staking_pool]` with `authority = pool_authority`
- `user_stake_info` PDA: seeds `[b"user_stake_info", user, staking_pool]`

### Token Flow (simple)

- Initialize pool
  - Creates `staking_pool` + `pool_stake_vault`; asserts `reward_mint.mint_authority == pool_authority`
- Stake
  - User → Pool: SPL transfer to `pool_stake_vault`
  - Records stake and accrues pending rewards to timestamp
- Claim
  - Program mints `reward_mint` to user’s ATA, signed by `pool_authority`
  - Resets `pending_rewards`
- Unstake
  - Pool → User: SPL transfer from `pool_stake_vault` back to user
  - Accrues rewards, then reduces staked amount

### Prerequisites

- Rust, Solana CLI, Anchor CLI installed
- Node.js/Yarn (for tests/scripts)

### Build, Test, and IDL

```bash
# Build the Anchor workspace
anchor build

# Optionally skip lints
anchor build --skip-lint

# Run tests (ts-mocha)
yarn install
anchor test
```

IDL and generated artifacts are emitted under `target/` during `anchor build`.

### Instruction Summary

- initialize_pool(apy_rate: u16)
  - Creates pool and vault, stores bumps from `ctx.bumps`
- stake_tokens(amount: u64)
  - Transfers `amount` of stake mint from user → vault
- unstake_tokens(amount: u64)
  - Transfers `amount` of stake mint from vault → user (PDA signer)
- claim_rewards()
  - Mints accrued `reward_mint` to user (PDA signer)

### Security Notes

- PDAs derive signer authority; bumps are stored from `ctx.bumps` (not user input)
- `apy_rate` uses `u16` (supports > 255 bps)
- All token CPIs use `anchor_spl::token_interface` with decimals passed to `transfer_checked`
- `stake`/`claim` require `pool.is_active`; `unstake` allowed when paused (by design)

### Configuration

- Program ID: update in `programs/solana-staking-spl/src/lib.rs` and `Anchor.toml`
- Provider cluster and wallet: `Anchor.toml` `[provider]`

### License

MIT
