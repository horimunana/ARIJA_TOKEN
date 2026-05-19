//! On-chain events published so wallets and indexers can track token activity.

use soroban_sdk::{contractevent, Address};

/// Emitted when tokens move between two accounts (direct transfer or `transfer_from`).
#[contractevent]
pub struct Transfer {
    #[topic]
    pub from: Address,
    #[topic]
    pub to: Address,
    pub amount: i128,
}

/// Emitted when an owner sets how much a spender may withdraw.
#[contractevent]
pub struct Approve {
    #[topic]
    pub from: Address,
    #[topic]
    pub spender: Address,
    pub amount: i128,
    pub expiration_ledger: u32,
}

/// Emitted when new tokens are created and credited to an account.
#[contractevent]
pub struct Mint {
    #[topic]
    pub to: Address,
    pub amount: i128,
}

/// Emitted when tokens are destroyed (burn or `burn_from`).
#[contractevent]
pub struct Burn {
    #[topic]
    pub from: Address,
    pub amount: i128,
}
