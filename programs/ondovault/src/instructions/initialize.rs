use anchor_lang::prelude::*;
use anchor_spl::token_interface::{Mint, TokenAccount, TokenInterface};
use crate::state::{VaultState, VaultConfig};
use crate::constants::*;
use crate::events::VaultInitialized;

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,

    /// Vault state (global for this program id)
    #[account(
        init,
        payer = authority,
        space = VaultState::SIZE,
        seeds = [VAULT_STATE_SEED],
        bump
    )]
    pub vault_state: Account<'info, VaultState>,

    /// Vault authority PDA (mint authority for share_mint and owner of vault ATA)
    /// CHECK: PDA only; used as signer via seeds
    #[account(
        seeds = [VAULT_AUTHORITY_SEED],
        bump
    )]
    pub vault_authority: UncheckedAccount<'info>,

    /// Underlying token mint (e.g., USDY/OUSG)
    pub token_mint: InterfaceAccount<'info, Mint>,

    /// Share token mint (pre-initialized with mint_authority = vault_authority)
    #[account(mut)]
    pub share_mint: InterfaceAccount<'info, Mint>,

    /// Vault’s token account holding underlying (pre-created; owner = vault_authority)
    #[account(
        mut,
        constraint = vault_token_account.mint == token_mint.key(),
        constraint = vault_token_account.owner == vault_authority.key()
    )]
    pub vault_token_account: InterfaceAccount<'info, TokenAccount>,

    pub system_program: Program<'info, System>,
    pub token_program: Interface<'info, TokenInterface>,
}

pub fn handler(ctx: Context<Initialize>, config: VaultConfig) -> Result<()> {
    let vault_state = &mut ctx.accounts.vault_state;
    let clock = Clock::get()?;

    // Persist configuration
    vault_state.authority        = ctx.accounts.authority.key();
    vault_state.token_mint       = ctx.accounts.token_mint.key();
    vault_state.share_mint       = ctx.accounts.share_mint.key();
    vault_state.minimum_deposit  = config.minimum_deposit;
    vault_state.deposit_cap      = config.deposit_cap;
    vault_state.paused           = false;
    vault_state.kyc_required     = config.kyc_required;
    vault_state.initialized_at   = clock.unix_timestamp;
    vault_state.vault_bump       = ctx.bumps.vault_authority;
    vault_state.state_bump       = ctx.bumps.vault_state;

    // Sanity: config token_mint/share_mint must match passed accounts
    require_keys_eq!(vault_state.token_mint, config.token_mint);
    require_keys_eq!(vault_state.share_mint, config.share_mint);

    emit!(VaultInitialized {
        authority: ctx.accounts.authority.key(),
        token_mint: vault_state.token_mint,
        deposit_cap: vault_state.deposit_cap,
        timestamp: clock.unix_timestamp,
    });

    Ok(())
}