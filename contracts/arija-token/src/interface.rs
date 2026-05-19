//! Public API for the ARIJA token contract.
//!
//! Each method maps to one responsibility in a standard fungible token.

use soroban_sdk::{Address, Env};

/// Fungible token interface implemented by the ARIJA contract.
pub trait TokenInterface {
    /// One-time setup: stores the admin who may call [`TokenInterface::mint`].
    fn initialize(env: Env, admin: Address);

    /// Returns how many tokens `id` holds (0 if never credited).
    fn balance(env: Env, id: Address) -> i128;

    /// Records how much `spender` may move from `from`'s balance until `expiration_ledger`.
    fn approve(env: Env, from: Address, spender: Address, amount: i128, expiration_ledger: u32);

    /// Moves `amount` from `from` to `to`; `from` must authorize the call.
    fn transfer(env: Env, from: Address, to: Address, amount: i128);

    /// Returns the remaining allowance `spender` has on `from`'s balance.
    fn allowance(env: Env, from: Address, spender: Address) -> i128;

    /// Creates new tokens and credits `to` (admin only).
    fn mint(env: Env, to: Address, amount: i128);

    /// Spends `from`'s tokens using a prior [`TokenInterface::approve`]; `spender` must authorize.
    fn transfer_from(env: Env, spender: Address, from: Address, to: Address, amount: i128);

    /// Destroys `amount` from `from`'s balance; `from` must authorize.
    fn burn(env: Env, from: Address, amount: i128);

    /// Destroys `from`'s tokens using an allowance; `spender` must authorize.
    fn burn_from(env: Env, spender: Address, from: Address, amount: i128);
}
