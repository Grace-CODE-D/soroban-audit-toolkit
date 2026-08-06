#![no_std]
use soroban_sdk::{contract, contractimpl, Env};

#[contract]
pub struct SampleContract;

#[contractimpl]
impl SampleContract {
    pub fn risky(env: Env) -> i128 {
        let stored: i128 = env.storage().instance().get(&0).unwrap();
        stored
    }
}
