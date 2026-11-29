#![cfg(test)]

use super::*;
use soroban_sdk::{
    testutils::{Address as _, Ledger},
    Address, Env, String,
};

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

fn nombre(env: &Env, texto: &str) -> String {
    String::from_str(env, texto)
}

// Mueve el reloj del ledger: cuenta de ledgers (TTL) y segundos.
fn avanzar(env: &Env, ledgers: u32) {
    env.ledger().with_mut(|li| {
        li.sequence_number += ledgers;
        li.timestamp += ledgers as u64 * 5;
    });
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

    assert_eq!(
        client.try_initialize(&admin, &100, &100),
        Err(Ok(Error::InvalidConfig))
    );
    assert_eq!(
        client.try_initialize(&admin, &0, &0),
        Err(Ok(Error::InvalidConfig))
    );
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

// ---------------- Commit 10: adopt y get_pet ----------------

#[test]
fn adopt_crea_el_perezoso() {
    let (env, client, _admin) = setup();
    let ana = Address::generate(&env);
    client.adopt(&ana, &nombre(&env, "Pancho"));

    let p = client.get_pet(&ana);
    assert_eq!(p.name, nombre(&env, "Pancho"));
    assert_eq!(p.age, 0);
    assert_eq!(p.hunger, 0);
    assert_eq!(p.happiness, 50);
    assert_eq!(p.xp, 0);
    assert_eq!(p.ledgers_left, VIDA);
}

#[test]
fn no_se_adoptan_dos_perezosos() {
    let (env, client, _admin) = setup();
    let ana = Address::generate(&env);
    client.adopt(&ana, &nombre(&env, "Pancho"));

    let res = client.try_adopt(&ana, &nombre(&env, "Otro"));
    assert_eq!(res, Err(Ok(Error::AlreadyHasPet)));
}

#[test]
fn nombre_invalido() {
    let (env, client, _admin) = setup();
    let ana = Address::generate(&env);

    assert_eq!(
        client.try_adopt(&ana, &nombre(&env, "")),
        Err(Ok(Error::EmptyName))
    );
    assert_eq!(
        client.try_adopt(&ana, &nombre(&env, "aaaaaaaaaaaaaaaaaaaaaaaaa")), // 25 letras
        Err(Ok(Error::NameTooLong))
    );
}

#[test]
fn sin_perezoso_da_error() {
    let (env, client, _admin) = setup();
    let ana = Address::generate(&env);
    assert_eq!(client.try_get_pet(&ana), Err(Ok(Error::PetNotFound)));
}

// ---------------- Commit 11: el tiempo y el TTL ----------------

#[test]
fn el_hambre_crece_con_el_tiempo() {
    let (env, client, _admin) = setup();
    let ana = Address::generate(&env);
    client.adopt(&ana, &nombre(&env, "Pancho"));

    avanzar(&env, VIDA / 2);
    let p = client.get_pet(&ana);
    assert_eq!(p.hunger, 50);
    assert_eq!(p.ledgers_left, VIDA / 2);
    assert_eq!(p.age, VIDA / 2);
}

#[test]
fn si_no_come_el_perezoso_se_va_a_la_selva() {
    let (env, client, _admin) = setup();
    let ana = Address::generate(&env);
    client.adopt(&ana, &nombre(&env, "Pancho"));

    // Pasa toda su vida sin comer: el dato temporal expira solo.
    avanzar(&env, VIDA + 1);
    assert_eq!(client.try_get_pet(&ana), Err(Ok(Error::PetNotFound)));

    // Y se puede adoptar uno nuevo.
    client.adopt(&ana, &nombre(&env, "Nuevo"));
    assert_eq!(client.get_pet(&ana).name, nombre(&env, "Nuevo"));
}

// ---------------- Commit 14: feed ----------------

#[test]
fn alimentar_renueva_la_vida() {
    let (env, client, _admin) = setup();
    let ana = Address::generate(&env);
    client.adopt(&ana, &nombre(&env, "Pancho"));

    avanzar(&env, VIDA / 2);
    client.feed(&ana);

    let p = client.get_pet(&ana);
    assert_eq!(p.hunger, 0);
    assert_eq!(p.ledgers_left, VIDA);
    assert_eq!(p.happiness, 60);
    assert_eq!(p.xp, 5);
}

#[test]
fn alimentar_alarga_la_vida_mas_alla_de_la_original() {
    let (env, client, _admin) = setup();
    let ana = Address::generate(&env);
    client.adopt(&ana, &nombre(&env, "Pancho"));

    avanzar(&env, VIDA / 2);
    client.feed(&ana);

    // Ya pasó más de una vida completa desde que nació, pero comió a la mitad.
    avanzar(&env, VIDA - 1);
    assert_eq!(client.get_pet(&ana).name, nombre(&env, "Pancho"));
}

#[test]
fn alimentar_sin_perezoso_da_error() {
    let (env, client, _admin) = setup();
    let ana = Address::generate(&env);
    assert_eq!(client.try_feed(&ana), Err(Ok(Error::PetNotFound)));
}

// ---------------- Commit 15: la pausa ----------------

#[test]
fn la_pausa_impide_alimentar_seguido() {
    let (env, client, _admin) = setup();
    let ana = Address::generate(&env);
    client.adopt(&ana, &nombre(&env, "Pancho"));

    client.feed(&ana);
    assert_eq!(client.try_feed(&ana), Err(Ok(Error::TooSoon)));

    // Cuando la llave temporal de la pausa expira, se puede volver a alimentar.
    avanzar(&env, PAUSA + 1);
    client.feed(&ana);
}

// ---------------- Commit 17: play ----------------

#[test]
fn jugar_sube_felicidad_y_xp() {
    let (env, client, _admin) = setup();
    let ana = Address::generate(&env);
    client.adopt(&ana, &nombre(&env, "Pancho"));

    client.play(&ana);
    let p = client.get_pet(&ana);
    assert_eq!(p.happiness, 65);
    assert_eq!(p.xp, 10);
}

#[test]
fn jugar_no_alarga_la_vida() {
    let (env, client, _admin) = setup();
    let ana = Address::generate(&env);
    client.adopt(&ana, &nombre(&env, "Pancho"));

    avanzar(&env, 100);
    client.play(&ana);
    assert_eq!(client.get_pet(&ana).ledgers_left, VIDA - 100);
}

#[test]
fn con_mucha_hambre_no_puede_jugar() {
    let (env, client, _admin) = setup();
    let ana = Address::generate(&env);
    client.adopt(&ana, &nombre(&env, "Pancho"));

    avanzar(&env, VIDA * 80 / 100); // 80% de hambre
    assert_eq!(client.try_play(&ana), Err(Ok(Error::TooHungry)));
}

#[test]
fn las_pausas_son_independientes() {
    let (env, client, _admin) = setup();
    let ana = Address::generate(&env);
    client.adopt(&ana, &nombre(&env, "Pancho"));

    client.feed(&ana);
    client.play(&ana); // comer no bloquea jugar
    assert_eq!(client.try_play(&ana), Err(Ok(Error::TooSoon)));
}

// ---------------- Hall of Fame (almacenamiento persistente) ----------------

#[test]
fn sin_historial_el_record_es_cero() {
    let (env, client, _admin) = setup();
    let ana = Address::generate(&env);
    assert_eq!(client.get_record(&ana), 0);
    assert_eq!(client.get_best(), None);
}

#[test]
fn comer_y_jugar_actualizan_el_record() {
    let (env, client, _admin) = setup();
    let ana = Address::generate(&env);
    client.adopt(&ana, &nombre(&env, "Pancho"));

    avanzar(&env, 200);
    client.play(&ana);
    assert_eq!(client.get_record(&ana), 200);

    avanzar(&env, 300);
    client.feed(&ana);
    assert_eq!(client.get_record(&ana), 500);
}

#[test]
fn el_record_sobrevive_a_la_muerte_del_perezoso() {
    let (env, client, _admin) = setup();
    let ana = Address::generate(&env);
    client.adopt(&ana, &nombre(&env, "Pancho"));

    avanzar(&env, 500);
    client.feed(&ana);

    // Se va a la selva: el dato temporal expira...
    avanzar(&env, VIDA + 1);
    assert_eq!(client.try_get_pet(&ana), Err(Ok(Error::PetNotFound)));

    // ...pero el récord, guardado en almacenamiento persistente, sigue ahí.
    assert_eq!(client.get_record(&ana), 500);
}

#[test]
fn el_hall_of_fame_guarda_al_mejor() {
    let (env, client, _admin) = setup();
    let ana = Address::generate(&env);
    let beto = Address::generate(&env);

    client.adopt(&ana, &nombre(&env, "Pancho"));
    avanzar(&env, 300);
    client.feed(&ana);
    let best = client.get_best().unwrap();
    assert_eq!(best.owner, ana);
    assert_eq!(best.age, 300);

    // Beto adopta y no supera a Ana todavía.
    client.adopt(&beto, &nombre(&env, "Lento"));
    avanzar(&env, 100);
    client.feed(&beto);
    assert_eq!(client.get_best().unwrap().owner, ana);

    // Beto sigue vivo y ahora la supera.
    avanzar(&env, 500);
    client.feed(&beto);
    let best = client.get_best().unwrap();
    assert_eq!(best.owner, beto);
    assert_eq!(best.name, nombre(&env, "Lento"));
    assert_eq!(best.age, 600);
}
