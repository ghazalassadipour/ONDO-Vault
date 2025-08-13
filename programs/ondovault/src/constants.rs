use anchor_lang::prelude::*;

#[constant]
pub const VAULT_STATE_SEED: &[u8]     = b"vault_state";

#[constant]
pub const VAULT_TOKEN_SEED: &[u8]      = b"vault_token";     // optional; not required by these ixs

#[constant]
pub const USER_ACCOUNT_SEED: &[u8]     = b"user_account";

#[constant]
pub const VAULT_AUTHORITY_SEED: &[u8]  = b"vault_authority";

/// Basis points for fee calculations (100 = 1%)
#[constant]
pub const FEE_BASIS_POINTS: u16 = 100;

/// Precision used in some math (not strictly needed with share accounting,
/// but kept for future fees/oracle math).
#[constant]
pub const PRECISION: u64 = 1_000_000;