use soroban_sdk::{contracttype, Env};

use crate::types::Config;

// Un ledger dura unos 5 segundos: 17_280 ledgers son aproximadamente un día.
const DAY_IN_LEDGERS: u32 = 17_280;
const INSTANCE_EXTEND_TO: u32 = 30 * DAY_IN_LEDGERS;
const INSTANCE_THRESHOLD: u32 = INSTANCE_EXTEND_TO - DAY_IN_LEDGERS;

#[contracttype]
pub enum DataKey {
    Config,
}

/// Almacenamiento de instancia: datos globales y pequeños del contrato.
/// Se renueva en cada llamada para que el juego no expire.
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
