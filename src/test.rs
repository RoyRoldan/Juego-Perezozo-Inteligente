#![cfg(test)]

use super::*;
use soroban_sdk::Env;

#[test]
fn el_esqueleto_funciona() {
    let env = Env::default();
    let id = env.register(SlothContract, ());
    let client = SlothContractClient::new(&env, &id);
    assert_eq!(client.version(), 1);
}
