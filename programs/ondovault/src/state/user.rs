use anchor_lang::prelude::*;

#[account]
pub struct UserAccount {
    /// User's wallet address
    pub user: Pubkey,

    /// KYC/Compliance status
    pub is_kyc_verified: bool,
    pub kyc_timestamp: i64,

    /// Activity tracking
    pub last_deposit_timestamp: i64,

    /// Optional lock period
    pub lock_end_timestamp: Option<i64>,
}

impl UserAccount {
    pub const SIZE: usize = 8 +  // discriminator
        32 +  // user
        1 +   // is_kyc_verified
        8 +   // kyc_timestamp
        8 +   // last_deposit_timestamp
        9;    // lock_end_timestamp (Option<i64>)
}