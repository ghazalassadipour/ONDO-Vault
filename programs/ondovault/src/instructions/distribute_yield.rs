use anchor_lang::prelude::*;
use crate::errors::VaultError;

/// With share accounting and yield-accruing underlying (USDY/OUSG),
/// there is no manual yield distribution on-chain.
#[derive(Accounts)]
pub struct DistributeYield {}  // no lifetime, no accounts

pub fn handler(_ctx: Context<DistributeYield>, _total_yield: u64) -> Result<()> {
    Err(error!(VaultError::NoYieldAvailable))
}