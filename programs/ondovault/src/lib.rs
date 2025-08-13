#![allow(unexpected_cfgs)] // quiet cfg lints from Solana/Anchor macros

use anchor_lang::prelude::*;

pub mod constants;
pub mod errors;
pub mod events;
pub mod state;
pub mod instructions;

// (Optional) re-export visible Accounts for ergonomics
pub use instructions::initialize::Initialize;
pub use instructions::deposit::Deposit;
pub use instructions::withdraw::Withdraw;
pub use instructions::admin::{WhitelistUser, PauseVault};
pub use instructions::distribute_yield::DistributeYield;

// ----- CRITICAL: crate-local shim Anchor expects -----
#[doc(hidden)]
#[allow(non_snake_case)]
pub(crate) mod __client_accounts_super {
    // Make crate-level names visible to the generated client-account modules.
    pub use super::*;
}

// ----- CRITICAL: alias each generated __client_accounts_* to crate root -----
#[doc(hidden)]
#[allow(non_snake_case)]
pub(crate) use instructions::initialize::__client_accounts_initialize as __client_accounts_initialize;
#[doc(hidden)]
#[allow(non_snake_case)]
pub(crate) use instructions::deposit::__client_accounts_deposit as __client_accounts_deposit;
#[doc(hidden)]
#[allow(non_snake_case)]
pub(crate) use instructions::withdraw::__client_accounts_withdraw as __client_accounts_withdraw;
#[doc(hidden)]
#[allow(non_snake_case)]
pub(crate) use instructions::admin::__client_accounts_whitelist_user as __client_accounts_whitelist_user;
#[doc(hidden)]
#[allow(non_snake_case)]
pub(crate) use instructions::admin::__client_accounts_pause_vault as __client_accounts_pause_vault;
#[doc(hidden)]
#[allow(non_snake_case)]
pub(crate) use instructions::distribute_yield::__client_accounts_distribute_yield as __client_accounts_distribute_yield;

use crate::state::VaultConfig;

declare_id!("813nAxscMMyLe2qehHm8UJ2FNfbayNYrM3Efmsk5qEFD");

#[program]
pub mod tokenized_asset_vault {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>, config: VaultConfig) -> Result<()> {
        crate::instructions::initialize::handler(ctx, config)
    }

    pub fn whitelist_user(ctx: Context<WhitelistUser>) -> Result<()> {
        crate::instructions::admin::whitelist_user_handler(ctx)
    }

    pub fn deposit(ctx: Context<Deposit>, amount: u64) -> Result<()> {
        crate::instructions::deposit::handler(ctx, amount)
    }

    pub fn withdraw(ctx: Context<Withdraw>, amount: u64) -> Result<()> {
        crate::instructions::withdraw::handler(ctx, amount)
    }

    pub fn distribute_yield(ctx: Context<DistributeYield>, total_yield: u64) -> Result<()> {
        crate::instructions::distribute_yield::handler(ctx, total_yield)
    }

    pub fn pause_vault(ctx: Context<PauseVault>) -> Result<()> {
        crate::instructions::admin::pause_vault_handler(ctx)
    }
}
