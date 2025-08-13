use anchor_lang::prelude::*;
use anchor_spl::token_interface as ti;
use ti::{TokenInterface, TokenAccount, Mint, TransferChecked, Burn};

use crate::state::{VaultState, UserAccount};
use crate::constants::*;
use crate::errors::VaultError;
use crate::events::WithdrawalMade;

#[derive(Accounts)]
pub struct Withdraw<'info> {
    #[account(mut)]
    pub user: Signer<'info>,

    #[account(
        mut,
        seeds = [VAULT_STATE_SEED],
        bump = vault_state.state_bump,
        constraint = !vault_state.paused @ VaultError::VaultPaused
    )]
    pub vault_state: Account<'info, VaultState>,

    #[account(
        mut,
        seeds = [USER_ACCOUNT_SEED, user.key().as_ref()],
        bump,
        constraint = user_account.user == user.key() @ VaultError::Unauthorized
    )]
    pub user_account: Account<'info, UserAccount>,

    /// User's share token account (to burn from)
    #[account(
        mut,
        constraint = user_share_account.owner == user.key(),
        constraint = user_share_account.mint == vault_state.share_mint
    )]
    pub user_share_account: InterfaceAccount<'info, TokenAccount>,

    /// Share mint (supply gives total_shares)
    #[account(mut, address = vault_state.share_mint)]
    pub share_mint: InterfaceAccount<'info, Mint>,

    /// Underlying mint & user/vault token accounts
    #[account(address = vault_state.token_mint)]
    pub underlying_mint: InterfaceAccount<'info, Mint>,

    #[account(
        mut,
        constraint = user_token_account.owner == user.key(),
        constraint = user_token_account.mint == vault_state.token_mint
    )]
    pub user_token_account: InterfaceAccount<'info, TokenAccount>,

    /// Vault authority PDA
    /// CHECK: PDA used as signer
    #[account(
        seeds = [VAULT_AUTHORITY_SEED],
        bump = vault_state.vault_bump
    )]
    pub vault_authority: UncheckedAccount<'info>,

    #[account(
        mut,
        constraint = vault_token_account.owner == vault_authority.key(),
        constraint = vault_token_account.mint == vault_state.token_mint
    )]
    pub vault_token_account: InterfaceAccount<'info, TokenAccount>,

    pub token_program: Interface<'info, TokenInterface>,
}

pub fn handler(ctx: Context<Withdraw>, underlying_amount: u64) -> Result<()> {
    let v = &ctx.accounts.vault_state;
    let clock = Clock::get()?;

    // Lock check
    if let Some(lock_end) = ctx.accounts.user_account.lock_end_timestamp {
        require!(clock.unix_timestamp >= lock_end, VaultError::TokensLocked);
    }

    // Compute shares to burn based on current exchange rate (pre-withdraw)
    let total_underlying = ctx.accounts.vault_token_account.amount as u128;
    let total_shares     = ctx.accounts.share_mint.supply as u128;
    let want_underlying  = underlying_amount as u128;

    require!(underlying_amount > 0, VaultError::InsufficientBalance);
    require!(total_underlying > 0 && total_shares > 0, VaultError::InsufficientBalance);

    // shares_to_burn = ceil(underlying * total_shares / total_underlying)
    let num = want_underlying
        .checked_mul(total_shares).ok_or(VaultError::MathOverflow)?;
    let shares_to_burn_u128 = (num + (total_underlying - 1)) / total_underlying;
    let shares_to_burn: u64 = shares_to_burn_u128.try_into().map_err(|_| VaultError::MathOverflow)?;

    // Ensure user has enough shares
    let user_prev_shares = ctx.accounts.user_share_account.amount;
    require!(user_prev_shares >= shares_to_burn, VaultError::InsufficientBalance);

    // 1) Burn shares from user
    let cpi1 = CpiContext::new(
        ctx.accounts.token_program.to_account_info(),
        Burn {
            mint:      ctx.accounts.share_mint.to_account_info(),
            from:      ctx.accounts.user_share_account.to_account_info(),
            authority: ctx.accounts.user.to_account_info(),
        }
    );
    ti::burn(cpi1, shares_to_burn)?;

    // 2) Transfer underlying from vault -> user (signed by vault_authority)
    let signer_seeds: &[&[&[u8]]] = &[&[VAULT_AUTHORITY_SEED, &[v.vault_bump]]];
    let cpi2 = CpiContext::new_with_signer(
        ctx.accounts.token_program.to_account_info(),
        TransferChecked {
            from:      ctx.accounts.vault_token_account.to_account_info(),
            to:        ctx.accounts.user_token_account.to_account_info(),
            mint:      ctx.accounts.underlying_mint.to_account_info(),
            authority: ctx.accounts.vault_authority.to_account_info(),
        },
        signer_seeds
    );
    ti::transfer_checked(cpi2, underlying_amount, ctx.accounts.underlying_mint.decimals)?;

    // Emit (remaining balance is shares)
    let remaining_shares = user_prev_shares.saturating_sub(shares_to_burn);
    emit!(WithdrawalMade {
        user: ctx.accounts.user.key(),
        amount: underlying_amount,
        remaining_balance: remaining_shares,
        timestamp: clock.unix_timestamp,
    });

    Ok(())
}