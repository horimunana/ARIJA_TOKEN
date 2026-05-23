# ARIJA Token Contract

This repository contains a Soroban smart contract for a fungible token called **ARIJA**.

## How the ARIJA contract works

- `initialize(admin)` sets a single admin address one time after deployment.
- `name()` and `symbol()` return the token name and symbol.
- `decimals()` returns the token precision (7 decimal places).
- `balance(address)` returns how many ARIJA tokens an account holds.
- `approve(from, spender, amount, expiration_ledger)` lets an account authorize a spender to use its tokens until a specified ledger expiration.
- `transfer(from, to, amount)` sends tokens directly from one account to another when the sender authorizes the call.
- `transfer_from(spender, from, to, amount)` lets an approved spender move tokens on behalf of another account and reduces the allowance.
- `mint(to, amount)` creates new tokens and credits them to an account; only the admin can call this.
- `burn(from, amount)` destroys tokens from the caller's own balance.
- `burn_from(spender, from, amount)` destroys tokens from another account using a valid allowance.

## Storage and safety

- Balances and allowances are stored on-chain in contract storage.
- The contract emits events for `Approve`, `Transfer`, `Mint`, and `Burn`.
- It uses `TokenError` values to prevent invalid actions like negative amounts, insufficient balance, or expired allowances.

Use this README as a quick overview of the ARIJA token contract behavior and its core functions.

# name : hori

# his address :

## Contract adress
  * CD4X67C4HOGNUJRDPUFB4GEC7O37CQJRY5FF4EMD6ZRBZ4EGVB3OMXR4
-



###########


