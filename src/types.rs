use soroban_sdk::{contracttype, Address, String};

/// Reglas del juego, definidas al inicializar el contrato.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Config {
    pub admin: Address,
    /// Ledgers que vive el perezoso después de comer (1 ledger ≈ 5 segundos).
    pub life: u32,
    /// Ledgers que hay que esperar entre una acción y la siguiente.
    pub cooldown: u32,
}

/// El perezoso tal como se guarda (almacenamiento temporal).
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Pet {
    pub name: String,
    pub born: u32,
    pub last_fed: u32,
    pub happiness: u32,
    pub xp: u32,
}

/// Lo que ve el jugador: el perezoso con sus valores ya calculados.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PetStatus {
    pub name: String,
    /// Ledgers que lleva vivo.
    pub age: u32,
    /// De 0 (lleno) a 100 (a punto de irse a la selva).
    pub hunger: u32,
    pub happiness: u32,
    pub xp: u32,
    /// Ledgers que le quedan de vida si nadie lo alimenta.
    pub ledgers_left: u32,
}

/// Acciones con pausa entre una y otra.
#[contracttype]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Action {
    Feed,
    Play,
}

/// El mejor perezoso de todos los jugadores (Hall of Fame).
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BestPet {
    pub owner: Address,
    pub name: String,
    /// Ledgers que llegó a vivir.
    pub age: u32,
}
