// errors.rs
use anchor_lang::prelude::*;

#[error_code]
pub enum VaultError {
    #[msg("Vault is currently paused")]
    VaultPaused,
    
    #[msg("User is not KYC verified")]
    KYCNotVerified,
    
    #[msg("Deposit amount below minimum")]
    BelowMinimumDeposit,
    
    #[msg("Deposit would exceed vault cap")]
    ExceedsDepositCap,
    
    #[msg("Insufficient balance for withdrawal")]
    InsufficientBalance,
    
    #[msg("Tokens are still locked")]
    TokensLocked,
    
    #[msg("Unauthorized access")]
    Unauthorized,
    
    #[msg("Invalid token mint")]
    InvalidTokenMint,
    
    #[msg("Math overflow")]
    MathOverflow,
    
    #[msg("No yield to distribute")]
    NoYieldAvailable,
}