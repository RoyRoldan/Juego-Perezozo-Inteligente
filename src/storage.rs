use soroban_sdk::{contracttype, Address, Env};

use crate::types::{Action, Config, Pet};

// Un ledger dura unos 5 segundos: 17_280 ledgers son aproximadamente un día.
const DAY_IN_LEDGERS: u32 = 17_280;
const INSTANCE_EXTEND_TO: u32 = 30 * DAY_IN_LEDGERS;
const INSTANCE_THRESHOLD: u32 = INSTANCE_EXTEND_TO - DAY_IN_LEDGERS;

#[contracttype]
pub enum DataKey {
    Config,
    Pet(Address),
    Cooldown(Address, Action),
}

// ---- Instancia: datos globales y pequeños, se renuevan en cada llamada ----

pub fn extend_instance(env: &Env) {
    env.storage()
        .instance()
        .extend_ttl(INSTANCE_THRESHOLD, INSTANCE_EXTEND_TO);
}

pub fn get_config(env: &Env) -> Option<Config> {
    env.storage().instance().get(&DataKey::Config)
}

pub fn set_config(env: &Env, config: &Config) {
    env.storage().instance().set(&DataKey::Config, config);
}

// ---- Temporal: el perezoso. Su vida ES el TTL de esta entrada ----
// Si nadie renueva el TTL, la entrada desaparece sola y el perezoso "se va a la selva".

pub fn has_pet(env: &Env, owner: &Address) -> bool {
    env.storage().temporary().has(&DataKey::Pet(owner.clone()))
}

pub fn get_pet(env: &Env, owner: &Address) -> Option<Pet> {
    env.storage().temporary().get(&DataKey::Pet(owner.clone()))
}

/// Guarda los datos del perezoso SIN tocar su TTL (por ejemplo, al jugar).
pub fn set_pet(env: &Env, owner: &Address, pet: &Pet) {
    env.storage()
        .temporary()
        .set(&DataKey::Pet(owner.clone()), pet);
}

/// Renueva la vida del perezoso: vuelve a tener `life` ledgers por delante.
/// Solo se llama al adoptar y al alimentar.
pub fn renew_pet(env: &Env, owner: &Address, life: u32) {
    env.storage()
        .temporary()
        .extend_ttl(&DataKey::Pet(owner.clone()), life, life);
}

// ---- Temporal: pausas entre acciones ----
// Una llave que existe solo `cooldown` ledgers. Cuando expira, la acción vuelve a estar
// disponible sin que ningún código tenga que limpiar nada.

pub fn has_cooldown(env: &Env, owner: &Address, action: Action) -> bool {
    env.storage()
        .temporary()
        .has(&DataKey::Cooldown(owner.clone(), action))
}

pub fn start_cooldown(env: &Env, owner: &Address, action: Action, cooldown: u32) {
    let key = DataKey::Cooldown(owner.clone(), action);
    env.storage().temporary().set(&key, &true);
    env.storage().temporary().extend_ttl(&key, cooldown, cooldown);
}
