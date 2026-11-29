#![no_std]

//! Perezoso Pura Vida: una mascota virtual en Stellar (Soroban).
//! Su vida depende del TTL del almacenamiento: si nadie lo alimenta, se va a la selva.

mod errors;
mod storage;
mod types;
#[cfg(test)]
mod test;

use errors::Error;
use soroban_sdk::{contract, contractimpl, Address, Env, String};
use types::{Config, Pet, PetStatus};

// Tope de vida configurable: 7 días, bien por debajo del máximo de la red.
const MAX_LIFE: u32 = 7 * 17_280;
const MAX_NAME_LEN: u32 = 24;

#[contract]
pub struct SlothContract;

#[contractimpl]
impl SlothContract {
    /// Versión del contrato.
    pub fn version() -> u32 {
        1
    }

    /// Define las reglas del juego. Se llama una sola vez.
    /// - `life`: ledgers que vive el perezoso después de comer.
    /// - `cooldown`: ledgers de espera entre acciones (debe ser menor que `life`).
    pub fn initialize(env: Env, admin: Address, life: u32, cooldown: u32) -> Result<(), Error> {
        if storage::get_config(&env).is_some() {
            return Err(Error::AlreadyInitialized);
        }
        if life == 0 || cooldown == 0 || cooldown >= life || life > MAX_LIFE {
            return Err(Error::InvalidConfig);
        }
        admin.require_auth();
        storage::set_config(&env, &Config { admin, life, cooldown });
        storage::extend_instance(&env);
        Ok(())
    }

    /// Consulta las reglas del juego.
    pub fn get_config(env: Env) -> Result<Config, Error> {
        storage::get_config(&env).ok_or(Error::NotInitialized)
    }

    /// Adopta un perezoso. Nace en almacenamiento temporal con `life` ledgers de vida.
    /// Si el anterior ya se fue a la selva (su dato expiró), se puede adoptar otro.
    pub fn adopt(env: Env, owner: Address, name: String) -> Result<(), Error> {
        owner.require_auth();
        let config = storage::get_config(&env).ok_or(Error::NotInitialized)?;
        if name.len() == 0 {
            return Err(Error::EmptyName);
        }
        if name.len() > MAX_NAME_LEN {
            return Err(Error::NameTooLong);
        }
        if storage::has_pet(&env, &owner) {
            return Err(Error::AlreadyHasPet);
        }

        let now = env.ledger().sequence();
        let pet = Pet {
            name,
            born: now,
            last_fed: now,
            happiness: 50,
            xp: 0,
        };
        storage::set_pet(&env, &owner, &pet);
        storage::renew_pet(&env, &owner, config.life);
        storage::extend_instance(&env);
        Ok(())
    }

    /// Estado del perezoso: hambre y vida restante calculadas con el ledger actual.
    pub fn get_pet(env: Env, owner: Address) -> Result<PetStatus, Error> {
        let config = storage::get_config(&env).ok_or(Error::NotInitialized)?;
        let pet = storage::get_pet(&env, &owner).ok_or(Error::PetNotFound)?;

        let now = env.ledger().sequence();
        let since_fed = now.saturating_sub(pet.last_fed);
        let hunger = core::cmp::min(100u64, since_fed as u64 * 100 / config.life as u64) as u32;

        Ok(PetStatus {
            name: pet.name,
            age: now.saturating_sub(pet.born),
            hunger,
            happiness: pet.happiness,
            xp: pet.xp,
            ledgers_left: config.life.saturating_sub(since_fed),
        })
    }
}
