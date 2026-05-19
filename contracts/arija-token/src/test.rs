#![cfg(test)]

use super::ArijaToken;
use crate::token::ArijaTokenClient;
use soroban_sdk::testutils::{Address as _, Ledger};
use soroban_sdk::{Address, Env};

fn setup(env: &Env) -> (ArijaTokenClient<'_>, Address, Address, Address) {
    let admin = Address::generate(env);
    let alice = Address::generate(env);
    let bob = Address::generate(env);

    let contract_id = env.register(ArijaToken, ());
    let client = ArijaTokenClient::new(env, &contract_id);

    env.mock_all_auths();
    client.initialize(&admin);

    (client, admin, alice, bob)
}

#[test]
fn metadata() {
    let env = Env::default();
    let (client, _, _, _) = setup(&env);

    assert_eq!(client.name(), soroban_sdk::symbol_short!("ARIJA"));
    assert_eq!(client.symbol(), soroban_sdk::symbol_short!("ARIJA"));
    assert_eq!(client.decimals(), 7);
}

#[test]
fn mint_and_balance() {
    let env = Env::default();
    let (client, admin, alice, _) = setup(&env);

    client.mint(&alice, &1_000);
    assert_eq!(client.balance(&alice), 1_000);
    assert_eq!(client.balance(&admin), 0);
}

#[test]
fn transfer_updates_both_balances() {
    let env = Env::default();
    let (client, _, alice, bob) = setup(&env);

    client.mint(&alice, &1_000);
    client.transfer(&alice, &bob, &400);

    assert_eq!(client.balance(&alice), 600);
    assert_eq!(client.balance(&bob), 400);
}

#[test]
fn approve_and_allowance() {
    let env = Env::default();
    let (client, _, alice, bob) = setup(&env);

    client.mint(&alice, &500);
    client.approve(&alice, &bob, &200, &10_000);

    assert_eq!(client.allowance(&alice, &bob), 200);
}

#[test]
fn transfer_from_uses_allowance() {
    let env = Env::default();
    let (client, _, alice, bob) = setup(&env);
    let carol = Address::generate(&env);

    client.mint(&alice, &1_000);
    client.approve(&alice, &bob, &300, &10_000);
    client.transfer_from(&bob, &alice, &carol, &250);

    assert_eq!(client.balance(&alice), 750);
    assert_eq!(client.balance(&carol), 250);
    assert_eq!(client.allowance(&alice, &bob), 50);
}

#[test]
fn burn_reduces_balance() {
    let env = Env::default();
    let (client, _, alice, _) = setup(&env);

    client.mint(&alice, &500);
    client.burn(&alice, &125);

    assert_eq!(client.balance(&alice), 375);
}

#[test]
fn burn_from_uses_allowance() {
    let env = Env::default();
    let (client, _, alice, bob) = setup(&env);

    client.mint(&alice, &500);
    client.approve(&alice, &bob, &200, &10_000);
    client.burn_from(&bob, &alice, &80);

    assert_eq!(client.balance(&alice), 420);
    assert_eq!(client.allowance(&alice, &bob), 120);
}

#[test]
fn allowance_expires_after_ledger() {
    let env = Env::default();
    let (client, _, alice, bob) = setup(&env);

    client.approve(&alice, &bob, &100, &5);
    assert_eq!(client.allowance(&alice, &bob), 100);

    env.ledger().set_sequence_number(6);
    assert_eq!(client.allowance(&alice, &bob), 0);
}

#[test]
fn complete_token_flow() {
    let env = Env::default();
    let (client, admin, alice, bob) = setup(&env);
    let spender = Address::generate(&env);

    client.mint(&alice, &10_000);
    client.transfer(&alice, &bob, &3_000);
    client.approve(&bob, &spender, &1_000, &20_000);
    client.transfer_from(&spender, &bob, &alice, &400);

    assert_eq!(client.balance(&alice), 10_000 - 3_000 + 400);
    assert_eq!(client.balance(&bob), 3_000 - 400);
    assert_eq!(client.allowance(&bob, &spender), 600);
    assert_eq!(client.balance(&admin), 0);
}
