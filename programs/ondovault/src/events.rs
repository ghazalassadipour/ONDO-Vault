// events.rs
use anchor_lang::prelude::*;

#[event]
pub struct VaultInitialized {
    pub authority: Pubkey,
    pub token_mint: Pubkey,
    pub deposit_cap: u64,
    pub timestamp: i64,
}

#[event]
pub struct UserWhitelisted {
    pub user: Pubkey,
    pub authority: Pubkey,
    pub timestamp: i64,
}

#[event]
pub struct DepositMade {
    pub user: Pubkey,
    pub amount: u64,
    pub total_deposited: u64,
    pub timestamp: i64,
}

#[event]
pub struct WithdrawalMade {
    pub user: Pubkey,
    pub amount: u64,
    pub remaining_balance: u64,
    pub timestamp: i64,
}

#[event]
pub struct YieldDistributed {
    pub total_yield: u64,
    pub total_deposits: u64,
    pub timestamp: i64,
}

#[event]
pub struct YieldClaimed {
    pub user: Pubkey,
    pub amount: u64,
    pub timestamp: i64,
}

#[event]
pub struct VaultPaused {
    pub authority: Pubkey,
    pub paused: bool,
    pub timestamp: i64,
}