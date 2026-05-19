//! Contract storage keys and read/write helpers.
//!
//! Balances use [`DataKey::Balance`]. Allowances use [`AllowanceKey`] as the storage key.

use soroban_sdk::{contracttype, Address, Env};

/// Top-level storage keys for contract-owned data.
#[contracttype]
pub enum DataKey {
    /// Admin address allowed to mint new ARIJA tokens.
    Admin,
    /// Token balance for a single account (`Address` → `i128`).
    Balance(Address),
}

/// Composite key for spender allowances: (`from`, `spender`) → [`AllowanceValue`].
#[contracttype]
#[derive(Clone)]
pub struct AllowanceKey {
    pub from: Address,
    pub spender: Address,
}

/// How much a spender may move on behalf of `from`, and when it expires.
#[contracttype]
#[derive(Clone, Copy, Default)]
pub struct AllowanceValue {
    pub amount: i128,
    pub expiration_ledger: u32,
}

/// Read the stored balance for `account`, or `0` if none exists.
pub fn read_balance(env: &Env, account: &Address) -> i128 {
    env.storage()
        .persistent()
        .get(&DataKey::Balance(account.clone()))
        .unwrap_or(0)
}

/// Persist `amount` as the balance for `account`.
pub fn write_balance(env: &Env, account: &Address, amount: i128) {
    env.storage()
        .persistent()
        .set(&DataKey::Balance(account.clone()), &amount);
}

/// Read allowance for `spender` to spend `from`'s tokens.
pub fn read_allowance(env: &Env, from: &Address, spender: &Address) -> AllowanceValue {
    let key = AllowanceKey {
        from: from.clone(),
        spender: spender.clone(),
    };
    env.storage()
        .persistent()
        .get(&key)
        .unwrap_or(AllowanceValue {
            amount: 0,
            expiration_ledger: 0,
        })
}

/// Save allowance for `spender` to spend `from`'s tokens.
pub fn write_allowance(env: &Env, from: &Address, spender: &Address, value: AllowanceValue) {
    let key = AllowanceKey {
        from: from.clone(),
        spender: spender.clone(),
    };
    env.storage().persistent().set(&key, &value);
}

/// Returns `true` when the allowance is still valid at the current ledger.
pub fn allowance_is_live(env: &Env, value: &AllowanceValue) -> bool {
    value.expiration_ledger == 0 || env.ledger().sequence() <= value.expiration_ledger
}
