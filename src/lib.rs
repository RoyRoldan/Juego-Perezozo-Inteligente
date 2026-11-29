#![no_std]

//! Perezoso Pura Vida: una mascota virtual en Stellar (Soroban).
//! Su vida depende del TTL del almacenamiento: si nadie lo alimenta, se va a la selva.

mod errors;
mod events;
mod storage;
mod types;
#[cfg(test)]
mod test;

use errors::Error;
use soroban_sdk::{contract, contractimpl, Address, Env, String};
use types::{Action, BestPet, Config, Pet, PetStatus};

// Tope de vida configurable: 7 días, bien por debajo del máximo de la red.
const MAX_LIFE: u32 = 7 * 17_280;
const MAX_NAME_LEN: u32 = 24;
// El almacenamiento temporal dura como mínimo unos 16 ledgers, así que una pausa
// más corta no se podría respetar.
const MIN_COOLDOWN: u32 = 20;
// A partir de este nivel de hambre el perezoso está muy débil para jugar.
const MAX_HUNGER_TO_PLAY: u32 = 80;

/// Actualiza el récord personal y el Hall of Fame con la edad actual del perezoso.
/// La edad cuenta hasta la última visita del jugador (comer o jugar).
fn update_records(env: &Env, owner: &Address, pet: &Pet) {
    let age = env.ledger().sequence().saturating_sub(pet.born);
    if age > storage::get_record(env, owner) {
        storage::set_record(env, owner, age);
        events::new_record(env, owner, age); // [evento]
    }
    let beats_best = match storage::get_best(env) {
        Some(best) => age > best.age,
        None => true,
    };
    if beats_best {
        storage::set_best(
            env,
            &BestPet {
                owner: owner.clone(),
                name: pet.name.clone(),
                age,
            },
        );
    }
}

fn hunger_of(now: u32, last_fed: u32, life: u32) -> u32 {
    let since_fed = now.saturating_sub(last_fed);
    core::cmp::min(100u64, since_fed as u64 * 100 / life as u64) as u32
}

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
        if life == 0 || cooldown < MIN_COOLDOWN || cooldown >= life || life > MAX_LIFE {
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
            name: name.clone(),
            born: now,
            last_fed: now,
            happiness: 50,
            xp: 0,
        };
        storage::set_pet(&env, &owner, &pet);
        storage::renew_pet(&env, &owner, config.life);
        storage::extend_instance(&env);
        events::adopted(&env, &owner, &name); // [evento]
        Ok(())
    }

    /// Estado del perezoso: hambre y vida restante calculadas con el ledger actual.
    pub fn get_pet(env: Env, owner: Address) -> Result<PetStatus, Error> {
        let config = storage::get_config(&env).ok_or(Error::NotInitialized)?;
        let pet = storage::get_pet(&env, &owner).ok_or(Error::PetNotFound)?;

        let now = env.ledger().sequence();
        let since_fed = now.saturating_sub(pet.last_fed);
        let hunger = hunger_of(now, pet.last_fed, config.life);

        Ok(PetStatus {
            name: pet.name,
            age: now.saturating_sub(pet.born),
            hunger,
            happiness: pet.happiness,
            xp: pet.xp,
            ledgers_left: config.life.saturating_sub(since_fed),
        })
    }
    /// Alimenta al perezoso: vuelve a tener `life` ledgers de vida (se renueva su TTL).
    pub fn feed(env: Env, owner: Address) -> Result<(), Error> {
        owner.require_auth();
        let config = storage::get_config(&env).ok_or(Error::NotInitialized)?;
        let mut pet = storage::get_pet(&env, &owner).ok_or(Error::PetNotFound)?;
        if storage::has_cooldown(&env, &owner, Action::Feed) {
            return Err(Error::TooSoon);
        }

        pet.last_fed = env.ledger().sequence();
        pet.happiness = core::cmp::min(100, pet.happiness + 10);
        pet.xp += 5;
        storage::set_pet(&env, &owner, &pet);
        storage::renew_pet(&env, &owner, config.life); // aquí se alarga su vida
        update_records(&env, &owner, &pet);
        events::fed(&env, &owner, pet.happiness); // [evento]
        storage::start_cooldown(&env, &owner, Action::Feed, config.cooldown);
        storage::extend_instance(&env);
        Ok(())
    }

    // ===== play (commit 16) =====
    /// Juega con el perezoso: sube felicidad y xp, pero NO alarga su vida.
    pub fn play(env: Env, owner: Address) -> Result<(), Error> {
        owner.require_auth();
        let config = storage::get_config(&env).ok_or(Error::NotInitialized)?;
        let mut pet = storage::get_pet(&env, &owner).ok_or(Error::PetNotFound)?;
        if storage::has_cooldown(&env, &owner, Action::Play) {
            return Err(Error::TooSoon);
        }
        let hunger = hunger_of(env.ledger().sequence(), pet.last_fed, config.life);
        if hunger >= MAX_HUNGER_TO_PLAY {
            return Err(Error::TooHungry);
        }

        pet.happiness = core::cmp::min(100, pet.happiness + 15);
        pet.xp += 10;
        storage::set_pet(&env, &owner, &pet); // set sin renovar: la vida no cambia
        update_records(&env, &owner, &pet);
        events::played(&env, &owner, pet.xp); // [evento]
        storage::start_cooldown(&env, &owner, Action::Play, config.cooldown);
        storage::extend_instance(&env);
        Ok(())
    }
    // ===== fin de play =====
    /// Mayor edad (en ledgers) que alcanzó un perezoso de este jugador.
    pub fn get_record(env: Env, owner: Address) -> u32 {
        storage::get_record(&env, &owner)
    }

    /// El mejor perezoso de todos los jugadores, si ya hay alguno.
    pub fn get_best(env: Env) -> Option<BestPet> {
        storage::get_best(&env)
    }
}
