pub mod initialize;
pub mod deposit;
pub mod withdraw;
pub mod admin;
pub mod distribute_yield;

// Optional convenience re-exports (kept explicit in lib.rs above)
pub use initialize::Initialize;
pub use deposit::Deposit;
pub use withdraw::Withdraw;
pub use admin::{WhitelistUser, PauseVault};
pub use distribute_yield::DistributeYield;

// If you want, you can also re-export the __client_* modules here, but
// we already re-export them from lib.rs.