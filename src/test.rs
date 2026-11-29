#![cfg(test)]

use super::*;
use soroban_sdk::{testutils::Address as _, Address, Env};

// Valores de prueba: vida de 2 horas y pausa de 5 minutos (1 ledger ≈ 5 s).
const VIDA: u32 = 1_440;
const PAUSA: u32 = 60;

fn setup() -> (Env, SlothContractClient<'static>, Address) {
    let env = Env::default();
    env.mock_all_auths();
    let id = env.register(SlothContract, ());
    let client = SlothContractClient::new(&env, &id);
    let admin = Address::generate(&env);
    client.initialize(&admin, &VIDA, &PAUSA);
    (env, client, admin)
}

#[test]
fn el_esqueleto_funciona() {
    let env = Env::default();
    let id = env.register(SlothContract, ());
    let client = SlothContractClient::new(&env, &id);
    assert_eq!(client.version(), 1);
}

#[test]
fn initialize_guarda_la_configuracion() {
    let (_env, client, admin) = setup();
    let config = client.get_config();
    assert_eq!(config.admin, admin);
    assert_eq!(config.life, VIDA);
    assert_eq!(config.cooldown, PAUSA);
}

#[test]
fn no_se_inicializa_dos_veces() {
    let (env, client, _admin) = setup();
    let otro = Address::generate(&env);
    let res = client.try_initialize(&otro, &VIDA, &PAUSA);
    assert_eq!(res, Err(Ok(Error::AlreadyInitialized)));
}

#[test]
fn configuracion_invalida() {
    let env = Env::default();
    env.mock_all_auths();
    let id = env.register(SlothContract, ());
    let client = SlothContractClient::new(&env, &id);
    let admin = Address::generate(&env);

    // La pausa no puede ser mayor o igual que la vida.
    assert_eq!(
        client.try_initialize(&admin, &100, &100),
        Err(Ok(Error::InvalidConfig))
    );
    // Valores en cero.
    assert_eq!(
        client.try_initialize(&admin, &0, &0),
        Err(Ok(Error::InvalidConfig))
    );
    // Vida mayor al tope de 7 días.
    assert_eq!(
        client.try_initialize(&admin, &1_000_000, &60),
        Err(Ok(Error::InvalidConfig))
    );
}

#[test]
fn consultar_sin_inicializar_da_error() {
    let env = Env::default();
    let id = env.register(SlothContract, ());
    let client = SlothContractClient::new(&env, &id);
    assert_eq!(client.try_get_config(), Err(Ok(Error::NotInitialized)));
}
