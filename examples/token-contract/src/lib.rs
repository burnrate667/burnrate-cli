//! A minimal token contract used to demonstrate Burnrate.
//!
//! It is intentionally small: an admin, `mint`, `transfer` and `balance`.
//! Do not use it as a production token.

#![no_std]

use soroban_sdk::{contract, contractevent, contractimpl, contracttype, Address, Env};

#[contractevent(topics = ["transfer"], data_format = "single-value")]
pub struct Transfer {
    #[topic]
    pub from: Address,
    #[topic]
    pub to: Address,
    pub amount: i128,
}

#[contracttype]
enum DataKey {
    Admin,
    Balance(Address),
    /// Only written with the `regression` feature. `#[contracttype]` does not
    /// support `cfg` on variants, so it is always declared.
    Transfers(u32),
}

#[contract]
pub struct Token;

#[contractimpl]
impl Token {
    /// Sets the admin. Can be called once.
    pub fn initialize(env: Env, admin: Address) {
        if env.storage().instance().has(&DataKey::Admin) {
            panic!("already initialized");
        }
        env.storage().instance().set(&DataKey::Admin, &admin);
    }

    /// Mints `amount` to `to`. Requires the admin's authorization.
    pub fn mint(env: Env, to: Address, amount: i128) {
        let admin: Address = env.storage().instance().get(&DataKey::Admin).unwrap();
        admin.require_auth();
        let bal = Self::balance(env.clone(), to.clone());
        env.storage()
            .persistent()
            .set(&DataKey::Balance(to), &(bal + amount));
    }

    /// Moves `amount` from `from` to `to`. Requires `from`'s authorization.
    pub fn transfer(env: Env, from: Address, to: Address, amount: i128) {
        from.require_auth();
        let from_bal = Self::balance(env.clone(), from.clone());
        if amount < 0 || from_bal < amount {
            panic!("insufficient balance");
        }
        let to_bal = Self::balance(env.clone(), to.clone());
        env.storage()
            .persistent()
            .set(&DataKey::Balance(from.clone()), &(from_bal - amount));
        env.storage()
            .persistent()
            .set(&DataKey::Balance(to.clone()), &(to_bal + amount));
        Transfer { from, to, amount }.publish(&env);
        // A deliberately wasteful change for the walkthrough in the README.
        #[cfg(feature = "regression")]
        for slot in 0..4u32 {
            env.storage()
                .persistent()
                .set(&DataKey::Transfers(slot), &amount);
        }
    }

    /// Extends the persistent storage TTL of `addr`'s balance entry.
    pub fn extend_balance_ttl(env: Env, addr: Address, threshold: u32, extend_to: u32) {
        env.storage()
            .persistent()
            .extend_ttl(&DataKey::Balance(addr), threshold, extend_to);
    }

    /// Returns the balance of `addr`.
    pub fn balance(env: Env, addr: Address) -> i128 {
        env.storage()
            .persistent()
            .get(&DataKey::Balance(addr))
            .unwrap_or(0)
    }
}

#[cfg(test)]
mod test;
