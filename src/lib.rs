#![no_std]

//! Perezoso Pura Vida: una mascota virtual en Stellar (Soroban).
//! Su vida depende del TTL del almacenamiento: si nadie lo alimenta, se va a la selva.

mod errors;
#[cfg(test)]
mod test;

use soroban_sdk::{contract, contractimpl};

#[contract]
pub struct SlothContract;

#[contractimpl]
impl SlothContract {
    /// Versión del contrato (sirve para comprobar que el esqueleto funciona).
    pub fn version() -> u32 {
        1
    }
}