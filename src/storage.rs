use soroban_sdk::{contracttype, Address, Env};

use crate::types::{Action, BestPet, Config, Pet};

// Un ledger dura unos 5 segundos: 17_280 ledgers son aproximadamente un día.
const DAY_IN_LEDGERS: u32 = 17_280;
const INSTANCE_EXTEND_TO: u32 = 30 * DAY_IN_LEDGERS;
const INSTANCE_THRESHOLD: u32 = INSTANCE_EXTEND_TO - DAY_IN_LEDGERS;
// Los récords tienen que durar: se renuevan por 30 días cada vez que se leen o cambian.
const RECORD_EXTEND_TO: u32 = 30 * DAY_IN_LEDGERS;
const RECORD_THRESHOLD: u32 = RECORD_EXTEND_TO - DAY_IN_LEDGERS;

#[contracttype]
pub enum DataKey {
    Config,
    Pet(Address),
    Cooldown(Address, Action),
    Record(Address),
    Best,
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

// ---- Persistente: el Hall of Fame. Sobrevive a la muerte del perezoso ----

fn extend_record(env: &Env, key: &DataKey) {
    env.storage()
        .persistent()
        .extend_ttl(key, RECORD_THRESHOLD, RECORD_EXTEND_TO);
}

/// Mayor edad (en ledgers) que alcanzó un perezoso de este jugador. 0 si nunca jugó.
pub fn get_record(env: &Env, owner: &Address) -> u32 {
    let key = DataKey::Record(owner.clone());
    let record: Option<u32> = env.storage().persistent().get(&key);
    if record.is_some() {
        extend_record(env, &key);
    }
    record.unwrap_or(0)
}

pub fn set_record(env: &Env, owner: &Address, age: u32) {
    let key = DataKey::Record(owner.clone());
    env.storage().persistent().set(&key, &age);
    extend_record(env, &key);
}

pub fn get_best(env: &Env) -> Option<BestPet> {
    let best: Option<BestPet> = env.storage().persistent().get(&DataKey::Best);
    if best.is_some() {
        extend_record(env, &DataKey::Best);
    }
    best
}

pub fn set_best(env: &Env, best: &BestPet) {
    env.storage().persistent().set(&DataKey::Best, best);
    extend_record(env, &DataKey::Best);
}
