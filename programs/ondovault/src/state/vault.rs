use anchor_lang::prelude::*;

#[account]
pub struct VaultState {
    /// Admin/Authority of the vault
    pub authority: Pubkey,

    /// Underlying token mint (e.g., USDY/OUSG)
    pub token_mint: Pubkey,

    /// Vault share token mint (represents proportional claim on underlying)
    pub share_mint: Pubkey,

    /// Vault configuration
    pub minimum_deposit: u64,
    pub deposit_cap: u64,

    /// Security features
    pub paused: bool,
    pub kyc_required: bool,

    /// Timestamps
    pub initialized_at: i64,

    /// PDA bumps
    pub vault_bump: u8,
    pub state_bump: u8,
}

impl VaultState {
    pub const SIZE: usize =
        8 +      // discriminator
        32 +     // authority
        32 +     // token_mint
        32 +     // share_mint
        8 +      // minimum_deposit
        8 +      // deposit_cap
        1 +      // paused
        1 +      // kyc_required
        8 +      // initialized_at
        1 +      // vault_bump
        1;       // state_bump
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone)]
pub struct VaultConfig {
    pub token_mint: Pubkey,
    pub share_mint: Pubkey,  // pre-initialized mint; mint_authority must be the vault_authority PDA
    pub minimum_deposit: u64,
    pub deposit_cap: u64,
    pub kyc_required: bool,
}