use soroban_sdk::{symbol_short, Address, Env, String};

// Los eventos permiten que una app o un explorador se entere de lo que pasa
// en el juego sin tener que leer todo el almacenamiento.

pub fn adopted(env: &Env, owner: &Address, name: &String) {
    env.events()
        .publish((symbol_short!("adopt"), owner.clone()), name.clone());
}

pub fn fed(env: &Env, owner: &Address, happiness: u32) {
    env.events()
        .publish((symbol_short!("feed"), owner.clone()), happiness);
}

pub fn played(env: &Env, owner: &Address, xp: u32) {
    env.events()
        .publish((symbol_short!("play"), owner.clone()), xp);
}

pub fn new_record(env: &Env, owner: &Address, age: u32) {
    env.events()
        .publish((symbol_short!("record"), owner.clone()), age);
}
