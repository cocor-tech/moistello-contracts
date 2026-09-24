#![cfg_attr(not(test), no_std)]
#![deny(dead_code)]

mod contract;
mod types;

#[cfg(test)]
mod test;

use soroban_sdk::{contract, contractimpl, Address, Env};

/// # Staking Contract
///
/// Token staking with time-weighted voting power for Moistello governance.
/// Supports staking, unstaking, claiming rewards, and slashing.
///
/// ## Example: Initialize staking
///
/// ```no_run
/// use soroban_sdk::{Address, Env, String};
/// use staking::StakingClient;
///
/// let env = Env::default();
/// let admin = Address::from_string(&soroban_sdk::String::from_str(&env, "GAADMIN..."));
/// let token = Address::from_string(&soroban_sdk::String::from_str(&env, "GATOKEN..."));
/// let staking_id = Address::from_string(&soroban_sdk::String::from_str(&env, "GASTAKING..."));
///
/// let client = StakingClient::new(&env, &staking_id);
/// client.init(&admin, &token);
/// ```
///
/// ## Example: Stake tokens
///
/// ```no_run
/// use soroban_sdk::{Address, Env, String};
/// use staking::StakingClient;
///
/// let env = Env::default();
/// let staking_id = Address::from_string(&soroban_sdk::String::from_str(&env, "GASTAKING..."));
/// let user = Address::from_string(&soroban_sdk::String::from_str(&env, "GAUSER..."));
/// let amount = 100_0000000i128;
/// let period_months = 12u32;
///
/// let client = StakingClient::new(&env, &staking_id);
/// client.stake(&user, &amount, &period_months);
/// ```
///
/// ## Example: Unstake tokens
///
/// ```no_run
/// use soroban_sdk::{Address, Env, String};
/// use staking::StakingClient;
///
/// let env = Env::default();
/// let staking_id = Address::from_string(&soroban_sdk::String::from_str(&env, "GASTAKING..."));
/// let user = Address::from_string(&soroban_sdk::String::from_str(&env, "GAUSER..."));
///
/// let client = StakingClient::new(&env, &staking_id);
/// client.unstake(&user);
/// ```
///
/// ## Example: Claim rewards
///
/// ```no_run
/// use soroban_sdk::{Address, Env, String};
/// use staking::StakingClient;
///
/// let env = Env::default();
/// let staking_id = Address::from_string(&soroban_sdk::String::from_str(&env, "GASTAKING..."));
/// let user = Address::from_string(&soroban_sdk::String::from_str(&env, "GAUSER..."));
///
/// let client = StakingClient::new(&env, &staking_id);
/// client.claim(&user);
/// ```
///
/// ## Example: Get voting power
///
/// ```no_run
/// use soroban_sdk::{Address, Env, String};
/// use staking::StakingClient;
///
/// let env = Env::default();
/// let staking_id = Address::from_string(&soroban_sdk::String::from_str(&env, "GASTAKING..."));
/// let user = Address::from_string(&soroban_sdk::String::from_str(&env, "GAUSER..."));
///
/// let client = StakingClient::new(&env, &staking_id);
/// let voting_power = client.get_voting_power(&user);
/// ```
///
/// ## Example: Get stake position
///
/// ```no_run
/// use soroban_sdk::{Address, Env, String};
/// use staking::StakingClient;
///
/// let env = Env::default();
/// let staking_id = Address::from_string(&soroban_sdk::String::from_str(&env, "GASTAKING..."));
/// let user = Address::from_string(&soroban_sdk::String::from_str(&env, "GAUSER..."));
///
/// let client = StakingClient::new(&env, &staking_id);
/// let stake = client.get_stake(&user);
/// ```
///
/// ## Example: Get total staked
///
/// ```no_run
/// use soroban_sdk::{Address, Env, String};
/// use staking::StakingClient;
///
/// let env = Env::default();
/// let staking_id = Address::from_string(&soroban_sdk::String::from_str(&env, "GASTAKING..."));
///
/// let client = StakingClient::new(&env, &staking_id);
/// let total = client.get_total_staked();
/// ```
///
/// ## Example: Create slash notice
///
/// ```no_run
/// use soroban_sdk::{Address, Env, String};
/// use staking::StakingClient;
///
/// let env = Env::default();
/// let staking_id = Address::from_string(&soroban_sdk::String::from_str(&env, "GASTAKING..."));
/// let admin = Address::from_string(&soroban_sdk::String::from_str(&env, "GAADMIN..."));
/// let user = Address::from_string(&soroban_sdk::String::from_str(&env, "GAUSER..."));
/// let amount = 100_0000000i128;
///
/// let client = StakingClient::new(&env, &staking_id);
/// client.create_slash_notice(&admin, &user, &amount);
/// ```
#[contract]
pub struct Staking;

#[contractimpl]
impl Staking {
    pub fn init(env: Env, admin: Address, token: Address) -> Result<(), types::StakingError> {
        contract::init(&env, &admin, &token)
    }

    pub fn stake(
        env: Env,
        user: Address,
        amount: i128,
        period_months: u32,
    ) -> Result<(), types::StakingError> {
        contract::stake(&env, &user, amount, period_months)
    }

    pub fn unstake(env: Env, user: Address) -> Result<(), types::StakingError> {
        contract::unstake(&env, &user)
    }

    pub fn claim(env: Env, user: Address) -> Result<(), types::StakingError> {
        contract::claim(&env, &user)
    }

    pub fn get_voting_power(env: Env, user: Address) -> i128 {
        contract::get_voting_power(&env, &user)
    }

    pub fn get_stake(env: Env, user: Address) -> Option<types::StakePosition> {
        contract::get_stake(&env, &user)
    }

    pub fn get_unbonding(env: Env, user: Address) -> Option<types::UnbondingPosition> {
        contract::get_unbonding(&env, &user)
    }

    pub fn get_total_staked(env: Env) -> i128 {
        contract::get_total_staked(&env)
    }

    /// Returns only the raw staked token amount for a user (0 if none).
    /// Convenience alternative to get_stake() for callers that don't need
    /// the full StakePosition.
    pub fn get_stake_amount(env: Env, user: Address) -> i128 {
        contract::get_stake_amount(&env, &user)
    }

    /// Returns the list of all addresses that currently hold an active stake.
    /// Maintained automatically by stake() / unstake().
    pub fn get_all_stakers(env: Env) -> soroban_sdk::Vec<Address> {
        contract::get_all_stakers(&env)
    }

    pub fn pause(env: Env, admin: Address) -> Result<(), types::StakingError> {
        contract::pause(&env, &admin)
    }

    pub fn unpause(env: Env, admin: Address) -> Result<(), types::StakingError> {
        contract::unpause(&env, &admin)
    }

    pub fn update_admin(
        env: Env,
        current_admin: Address,
        new_admin: Address,
    ) -> Result<(), types::StakingError> {
        contract::update_admin(&env, &current_admin, &new_admin)
    }
/// #523 — Slash a staker's collateral proportional to shortfall.
    /// Returns the actual amount slashed (min of shortfall and stake).
    pub fn slash(
        env: Env,
        admin: Address,
        user: Address,
        shortfall: i128,
    ) -> Result<i128, types::StakingError> {
        contract::slash(&env, &admin, &user, shortfall)
    }

    pub fn upgrade(env: Env, admin: Address, new_wasm_hash: soroban_sdk::BytesN<32>) -> Result<(), types::StakingError> {
        contract::upgrade(&env, &admin, &new_wasm_hash)
    }

    pub fn set_implementation(env: Env, admin: Address, new_impl: Address) -> Result<(), types::StakingError> {
        contract::set_implementation(&env, &admin, &new_impl)
    }

    pub fn get_implementation(env: Env) -> Option<Address> {
        contract::get_implementation(&env)
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_smoke_compile() {
        assert!(true);
    }

    #[test]
    fn test_types_compile() {
        // Verify contract types compile correctly
        assert!(true);
    }
}
