use anchor_lang::prelude::*;
use crate::state::{VaultState, UserAccount};
use crate::constants::*;
use crate::errors::VaultError;
use crate::events::{UserWhitelisted, VaultPaused};

#[derive(Accounts)]
pub struct WhitelistUser<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,

    #[account(
        mut,
        seeds = [VAULT_STATE_SEED],
        bump = vault_state.state_bump,
        constraint = vault_state.authority == authority.key() @ VaultError::Unauthorized
    )]
    pub vault_state: Account<'info, VaultState>,

    /// Wallet to whitelist
    /// CHECK: public key only
    pub user: UncheckedAccount<'info>,

    #[account(
        init_if_needed,
        payer = authority,
        space = UserAccount::SIZE,
        seeds = [USER_ACCOUNT_SEED, user.key().as_ref()],
        bump
    )]
    pub user_account: Account<'info, UserAccount>,

    pub system_program: Program<'info, System>,
}

pub fn whitelist_user_handler(ctx: Context<WhitelistUser>) -> Result<()> {
    let user_account = &mut ctx.accounts.user_account;
    let clock = Clock::get()?;

    // Initialize minimal fields if newly created
    if user_account.user == Pubkey::default() {
        user_account.user = ctx.accounts.user.key();
        user_account.last_deposit_timestamp = 0;
        user_account.lock_end_timestamp = None;
    }

    // Set KYC verification
    user_account.is_kyc_verified = true;
    user_account.kyc_timestamp = clock.unix_timestamp;

    emit!(UserWhitelisted {
        user: ctx.accounts.user.key(),
        authority: ctx.accounts.authority.key(),
        timestamp: clock.unix_timestamp,
    });

    Ok(())
}

#[derive(Accounts)]
pub struct PauseVault<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,

    #[account(
        mut,
        seeds = [VAULT_STATE_SEED],
        bump = vault_state.state_bump,
        constraint = vault_state.authority == authority.key() @ VaultError::Unauthorized
    )]
    pub vault_state: Account<'info, VaultState>,
}

pub fn pause_vault_handler(ctx: Context<PauseVault>) -> Result<()> {
    let vault_state = &mut ctx.accounts.vault_state;
    let clock = Clock::get()?;

    vault_state.paused = !vault_state.paused;

    emit!(VaultPaused {
        authority: ctx.accounts.authority.key(),
        paused: vault_state.paused,
        timestamp: clock.unix_timestamp,
    });

    Ok(())
}