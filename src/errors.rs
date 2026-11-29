use soroban_sdk::contracterror;

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum Error {
    AlreadyInitialized = 1,
    NotInitialized = 2,
    InvalidConfig = 3,
    AlreadyHasPet = 4,
    PetNotFound = 5,
    TooSoon = 6,
    EmptyName = 7,
    NameTooLong = 8,
    TooHungry = 9,
}
