//! ARIJA token logic — balances, allowances, mint, and burn.

use soroban_sdk::{contract, contractimpl, panic_with_error, Address, Env};

use crate::error::TokenError;
use crate::events::{Approve, Burn, Mint, Transfer};
use crate::interface::TokenInterface;
use crate::storage::{
    allowance_is_live, read_allowance, read_balance, write_allowance, write_balance, AllowanceValue,
    DataKey,
};

/// ARIJA — a Soroban fungible token with balances and spender allowances.
#[contract]
pub struct ArijaToken;

#[contractimpl]
impl ArijaToken {
    /// Token name shown in wallets and explorers.
    pub fn name() -> soroban_sdk::Symbol {
        soroban_sdk::symbol_short!("ARIJA")
    }

    /// Trading symbol (same as name for this token).
    pub fn symbol() -> soroban_sdk::Symbol {
        soroban_sdk::symbol_short!("ARIJA")
    }

    /// Number of decimal places (Stellar-style 7 decimals).
    pub fn decimals() -> u32 {
        7
    }
}

#[contractimpl]
impl TokenInterface for ArijaToken {
    /// Stores the admin address; call once at deploy time.
    fn initialize(env: Env, admin: Address) {
        if env.storage().instance().has(&DataKey::Admin) {
            panic_with_error!(&env, TokenError::AlreadyInitialized);
        }
        env.storage().instance().set(&DataKey::Admin, &admin);
    }

    /// Reads the persisted balance for `id` from [`DataKey::Balance`].
    fn balance(env: Env, id: Address) -> i128 {
        read_balance(&env, &id)
    }

    /// Saves how much `spender` may spend from `from` and emits [`Approve`].
    fn approve(
        env: Env,
        from: Address,
        spender: Address,
        amount: i128,
        expiration_ledger: u32,
    ) {
        from.require_auth();
        if amount < 0 {
            panic_with_error!(&env, TokenError::NegativeAmount);
        }

        write_allowance(
            &env,
            &from,
            &spender,
            AllowanceValue {
                amount,
                expiration_ledger,
            },
        );

        Approve {
            from,
            spender,
            amount,
            expiration_ledger,
        }
        .publish(&env);
    }

    /// Debits `from` and credits `to`, then emits [`Transfer`].
    ///
    /// The common bug is writing both balances under the same key — here each
    /// account gets its own [`DataKey::Balance`] entry.
    fn transfer(env: Env, from: Address, to: Address, amount: i128) {
        from.require_auth();
        if amount <= 0 {
            panic_with_error!(&env, TokenError::ZeroAmount);
        }

        let from_balance = read_balance(&env, &from);
        if from_balance < amount {
            panic_with_error!(&env, TokenError::InsufficientBalance);
        }

        let to_balance = read_balance(&env, &to);

        write_balance(&env, &from, from_balance - amount);
        write_balance(&env, &to, to_balance + amount);

        Transfer { from, to, amount }.publish(&env);
    }

    /// Returns the stored allowance amount (0 if expired or never set).
    fn allowance(env: Env, from: Address, spender: Address) -> i128 {
        let value = read_allowance(&env, &from, &spender);
        if allowance_is_live(&env, &value) {
            value.amount
        } else {
            0
        }
    }

    /// Mints new tokens to `to`; only the admin set in [`TokenInterface::initialize`] may call this.
    fn mint(env: Env, to: Address, amount: i128) {
        let admin: Address = env
            .storage()
            .instance()
            .get(&DataKey::Admin)
            .unwrap_or_else(|| panic_with_error!(&env, TokenError::NotInitialized));
        admin.require_auth();

        if amount <= 0 {
            panic_with_error!(&env, TokenError::ZeroAmount);
        }

        let balance = read_balance(&env, &to);
        write_balance(&env, &to, balance + amount);

        Mint { to, amount }.publish(&env);
    }

    /// Moves tokens using a prior approval; reduces the allowance and updates both balances.
    fn transfer_from(env: Env, spender: Address, from: Address, to: Address, amount: i128) {
        spender.require_auth();
        if amount <= 0 {
            panic_with_error!(&env, TokenError::ZeroAmount);
        }

        let mut allowance = read_allowance(&env, &from, &spender);
        if !allowance_is_live(&env, &allowance) {
            panic_with_error!(&env, TokenError::AllowanceExpired);
        }
        if allowance.amount < amount {
            panic_with_error!(&env, TokenError::InsufficientAllowance);
        }

        let from_balance = read_balance(&env, &from);
        if from_balance < amount {
            panic_with_error!(&env, TokenError::InsufficientBalance);
        }

        let to_balance = read_balance(&env, &to);

        allowance.amount -= amount;
        write_allowance(&env, &from, &spender, allowance);

        write_balance(&env, &from, from_balance - amount);
        write_balance(&env, &to, to_balance + amount);

        Transfer { from, to, amount }.publish(&env);
    }

    /// Destroys tokens held by `from`.
    fn burn(env: Env, from: Address, amount: i128) {
        from.require_auth();
        if amount <= 0 {
            panic_with_error!(&env, TokenError::ZeroAmount);
        }

        let balance = read_balance(&env, &from);
        if balance < amount {
            panic_with_error!(&env, TokenError::InsufficientBalance);
        }

        write_balance(&env, &from, balance - amount);
        Burn { from, amount }.publish(&env);
    }

    /// Destroys `from`'s tokens using an allowance (like [`TokenInterface::transfer_from`]).
    fn burn_from(env: Env, spender: Address, from: Address, amount: i128) {
        spender.require_auth();
        if amount <= 0 {
            panic_with_error!(&env, TokenError::ZeroAmount);
        }

        let mut allowance = read_allowance(&env, &from, &spender);
        if !allowance_is_live(&env, &allowance) {
            panic_with_error!(&env, TokenError::AllowanceExpired);
        }
        if allowance.amount < amount {
            panic_with_error!(&env, TokenError::InsufficientAllowance);
        }

        let balance = read_balance(&env, &from);
        if balance < amount {
            panic_with_error!(&env, TokenError::InsufficientBalance);
        }

        allowance.amount -= amount;
        write_allowance(&env, &from, &spender, allowance);
        write_balance(&env, &from, balance - amount);

        Burn { from, amount }.publish(&env);
    }
}
