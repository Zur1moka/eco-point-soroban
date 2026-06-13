#![no_std]

use soroban_sdk::{
    contract,
    contractimpl,
    contracttype,
    Address,
    Env,
    String,
};

#[contracttype]
#[derive(Clone)]
pub enum DataKey {
    Points(Address),
    ActionCount(Address),
    LastAction(Address),
}

#[contract]
pub struct EcoPointContract;

#[contractimpl]
impl EcoPointContract {
    /// Record a green action and reward points
    pub fn record_action(
        env: Env,
        user: Address,
        action: String,
        points: u32,
    ) -> u32 {
        user.require_auth();

        let current_points: u32 = env
            .storage()
            .persistent()
            .get(&DataKey::Points(user.clone()))
            .unwrap_or(0);

        let current_count: u32 = env
            .storage()
            .persistent()
            .get(&DataKey::ActionCount(user.clone()))
            .unwrap_or(0);

        let new_points = current_points + points;
        let new_count = current_count + 1;

        env.storage()
            .persistent()
            .set(&DataKey::Points(user.clone()), &new_points);

        env.storage()
            .persistent()
            .set(&DataKey::ActionCount(user.clone()), &new_count);

        env.storage()
            .persistent()
            .set(&DataKey::LastAction(user.clone()), &action);

        new_points
    }

    /// Get total points
    pub fn get_points(env: Env, user: Address) -> u32 {
        env.storage()
            .persistent()
            .get(&DataKey::Points(user))
            .unwrap_or(0)
    }

    /// Get total actions
    pub fn get_action_count(env: Env, user: Address) -> u32 {
        env.storage()
            .persistent()
            .get(&DataKey::ActionCount(user))
            .unwrap_or(0)
    }

    /// Get latest action
    pub fn get_last_action(env: Env, user: Address) -> String {
        env.storage()
            .persistent()
            .get(&DataKey::LastAction(user))
            .unwrap_or(String::from_str(&env, "No action recorded"))
    }

    /// User level based on points
    pub fn get_level(env: Env, user: Address) -> String {
        let points = Self::get_points(env.clone(), user);

        if points >= 500 {
            String::from_str(&env, "Green Hero")
        } else if points >= 200 {
            String::from_str(&env, "Eco Champion")
        } else if points >= 100 {
            String::from_str(&env, "Eco Starter")
        } else {
            String::from_str(&env, "New User")
        }
    }
}