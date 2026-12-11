#![no_std]
//! An integrator's view of XOXNO lending: reads an account's health from the
//! `xoxno/controller` registered in the Stellar Registry.
//!
//! Upgradable by its admin, so the registry's `upgrade_contract` can move it
//! to a newly published version.
use soroban_sdk::{Address, BytesN, Env, String, contract, contractimpl, contracttype, symbol_short};

const ADMIN: soroban_sdk::Symbol = symbol_short!("ADMIN");

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Health {
    NoAccount,
    Healthy(i128),
    Liquidatable(i128),
}

#[contract]
pub struct HealthCheck;

#[contractimpl]
impl HealthCheck {
    pub fn __constructor(env: &Env, admin: Address) {
        env.storage().instance().set(&ADMIN, &admin);
    }

    /// The registry calls this to require the admin's auth before upgrading.
    pub fn admin(env: &Env) -> Address {
        env.storage().instance().get(&ADMIN).unwrap()
    }

    pub fn upgrade(env: &Env, new_wasm_hash: BytesN<32>) {
        Self::admin(env).require_auth();
        env.deployer().update_current_contract_wasm(new_wasm_hash);
    }

    pub fn version(env: &Env) -> String {
        String::from_str(env, env!("CARGO_PKG_VERSION"))
    }

    /// The controller's app version, as a smoke test of the import.
    pub fn controller_version(env: &Env) -> u32 {
        stellar_registry::import_contract!(env, "xoxno/controller").get_app_version()
    }

    /// `account_id`'s health factor (WAD), and whether it can be liquidated.
    pub fn health(env: &Env, account_id: u64) -> Health {
        let controller = stellar_registry::import_contract!(env, "xoxno/controller");
        if !controller.account_exists(&account_id) {
            return Health::NoAccount;
        }
        let hf = controller.get_health_factor(&account_id);
        if controller.is_liquidatable(&account_id) {
            Health::Liquidatable(hf)
        } else {
            Health::Healthy(hf)
        }
    }
}

#[cfg(test)]
mod test;
