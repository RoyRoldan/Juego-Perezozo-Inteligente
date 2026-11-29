#![no_std]

//! Perezoso Pura Vida: una mascota virtual en Stellar (Soroban).
//! Su vida depende del TTL del almacenamiento: si nadie lo alimenta, se va a la selva.

mod errors;
mod storage;
mod types;
#[cfg(test)]
mod test;

use errors::Error;
use soroban_sdk::{contract, contractimpl, Address, Env};
use types::Config;

// Tope de vida configurable: 7 días, bien por debajo del máximo de la red.
const MAX_LIFE: u32 = 7 * 17_280;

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
}
