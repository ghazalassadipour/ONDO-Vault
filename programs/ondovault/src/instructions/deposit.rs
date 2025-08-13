use anchor_lang::prelude::*;
use anchor_spl::token_interface as ti;
use ti::{TokenInterface, TokenAccount, Mint, TransferChecked, MintTo};

use crate::state::{VaultState, UserAccount};
use crate::constants::*;
use crate::errors::VaultError;
use crate::events::DepositMade;

#[derive(Accounts)]
pub struct Deposit<'info> {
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
        constraint = (!vault_state.kyc_required) || user_account.is_kyc_verified @ VaultError::KYCNotVerified,
        constraint = user_account.user == user.key() @ VaultError::Unauthorized
    )]
    pub user_account: Account<'info, UserAccount>,

    /// User's underlying token account (must match vault_state.token_mint)
    #[account(
        mut,
        constraint = user_token_account.owner == user.key(),
        constraint = user_token_account.mint == vault_state.token_mint
    )]
    pub user_token_account: InterfaceAccount<'info, TokenAccount>,

    /// Underlying mint (for decimals)
    #[account(address = vault_state.token_mint)]
    pub underlying_mint: InterfaceAccount<'info, Mint>,

    /// Vault authority PDA
    /// CHECK: PDA used as signer for mint/transfer
    #[account(
        seeds = [VAULT_AUTHORITY_SEED],
        bump = vault_state.vault_bump
    )]
    pub vault_authority: UncheckedAccount<'info>,

    /// Vault's underlying token account
    #[account(
        mut,
        constraint = vault_token_account.owner == vault_authority.key(),
        constraint = vault_token_account.mint == vault_state.token_mint
    )]
    pub vault_token_account: InterfaceAccount<'info, TokenAccount>,

    /// Share mint & user's share account
    #[account(mut, address = vault_state.share_mint)]
    pub share_mint: InterfaceAccount<'info, Mint>,

    #[account(
        mut,
        constraint = user_share_account.owner == user.key(),
        constraint = user_share_account.mint == vault_state.share_mint
    )]
    pub user_share_account: InterfaceAccount<'info, TokenAccount>,

    pub token_program: Interface<'info, TokenInterface>,
}

pub fn handler(ctx: Context<Deposit>, amount: u64) -> Result<()> {
    let v = &mut ctx.accounts.vault_state;

    // Validate amount and cap
    require!(amount >= v.minimum_deposit, VaultError::BelowMinimumDeposit);
    let pre_underlying = ctx.accounts.vault_token_account.amount;
    require!(pre_underlying.saturating_add(amount) <= v.deposit_cap, VaultError::ExceedsDepositCap);

    // Compute shares BEFORE moving funds
    let total_underlying = pre_underlying as u128;
    let total_shares     = ctx.accounts.share_mint.supply as u128;
    let amount_u128      = amount as u128;

    let shares_to_mint_u128 = if total_shares == 0 || total_underlying == 0 {
        amount_u128
    } else {
        amount_u128
            .checked_mul(total_shares).ok_or(VaultError::MathOverflow)?
            .checked_div(total_underlying).ok_or(VaultError::MathOverflow)?
    };

    let shares_to_mint: u64 = shares_to_mint_u128.try_into().map_err(|_| VaultError::MathOverflow)?;

    // 1) Transfer underlying from user -> vault
    let cpi1 = CpiContext::new(
        ctx.accounts.token_program.to_account_info(),
        TransferChecked {
            from:      ctx.accounts.user_token_account.to_account_info(),
            to:        ctx.accounts.vault_token_account.to_account_info(),
            mint:      ctx.accounts.underlying_mint.to_account_info(),
            authority: ctx.accounts.user.to_account_info(),
        }
    );
    ti::transfer_checked(cpi1, amount, ctx.accounts.underlying_mint.decimals)?;

    // 2) Mint shares to user (signed by vault_authority)
    let signer_seeds: &[&[&[u8]]] = &[&[VAULT_AUTHORITY_SEED, &[v.vault_bump]]];
    let cpi2 = CpiContext::new_with_signer(
        ctx.accounts.token_program.to_account_info(),
        MintTo {
            mint:      ctx.accounts.share_mint.to_account_info(),
            to:        ctx.accounts.user_share_account.to_account_info(),
            authority: ctx.accounts.vault_authority.to_account_info(),
        },
        signer_seeds
    );
    ti::mint_to(cpi2, shares_to_mint)?;

    // Bookkeeping
    let clock = Clock::get()?;
    ctx.accounts.user_account.last_deposit_timestamp = clock.unix_timestamp;

    // Emit (now uses shares)
    let new_share_balance = ctx.accounts.user_share_account.amount
        .saturating_add(shares_to_mint);
    emit!(DepositMade {
        user: ctx.accounts.user.key(),
        amount,
        total_deposited: new_share_balance,
        timestamp: clock.unix_timestamp,
    });

    Ok(())
}