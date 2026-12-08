use super::*;
use soroban_sdk::testutils::Address as _;

/// Registers the compiled Wasm when `BURNRATE_WASM` is the absolute path of
/// one, so VM costs are measured; otherwise the native contract.
fn register(env: &Env) -> Address {
    extern crate std;
    match std::env::var("BURNRATE_WASM") {
        Ok(path) => {
            let wasm = std::fs::read(&path).expect("cannot read BURNRATE_WASM");
            env.register(wasm.as_slice(), ())
        }
        Err(_) => env.register(Token, ()),
    }
}

fn setup() -> (Env, TokenClient<'static>, Address, Address) {
    let env = Env::default();
    env.mock_all_auths();
    let id = register(&env);
    let client = TokenClient::new(&env, &id);
    let admin = Address::generate(&env);
    let user = Address::generate(&env);
    client.initialize(&admin);
    (env, client, admin, user)
}

#[test]
fn mint_and_transfer_work() {
    let (env, client, _admin, alice) = setup();
    let bob = Address::generate(&env);
    client.mint(&alice, &1_000);
    client.transfer(&alice, &bob, &250);
    assert_eq!(client.balance(&alice), 750);
    assert_eq!(client.balance(&bob), 250);
}

#[test]
#[should_panic]
fn overdraw_fails() {
    let (env, client, _admin, alice) = setup();
    let bob = Address::generate(&env);
    client.transfer(&alice, &bob, &1);
}

/// Scenarios recorded for Burnrate. Run with `cargo test -p burnrate-example-token`
/// and the measurements land in `target/burnrate/`.
mod burnrate_scenarios {
    use super::*;

    #[test]
    fn record_mint() {
        let (env, client, _admin, alice) = setup();
        client.mint(&alice, &1_000);
        burnrate::record(&env, "token_mint");
    }

    #[test]
    fn record_transfer() {
        let (env, client, _admin, alice) = setup();
        let bob = Address::generate(&env);
        client.mint(&alice, &1_000);
        client.transfer(&alice, &bob, &250);
        burnrate::record(&env, "token_transfer");
    }

    #[test]
    fn record_extend_ttl() {
        let (env, client, _admin, alice) = setup();
        client.mint(&alice, &1_000);
        client.extend_balance_ttl(&alice, &100_000, &200_000);
        burnrate::record(&env, "token_extend_ttl");
    }
}
