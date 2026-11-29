import { Buffer } from "buffer";
import { Address } from "@stellar/stellar-sdk";
import {
  AssembledTransaction,
  Client as ContractClient,
  ClientOptions as ContractClientOptions,
  MethodOptions,
  Result,
  Spec as ContractSpec,
} from "@stellar/stellar-sdk/contract";
import type {
  u32,
  i32,
  u64,
  i64,
  u128,
  i128,
  u256,
  i256,
  Option,
  Timepoint,
  Duration,
} from "@stellar/stellar-sdk/contract";
export * from "@stellar/stellar-sdk";
export * as contract from "@stellar/stellar-sdk/contract";
export * as rpc from "@stellar/stellar-sdk/rpc";

if (typeof window !== "undefined") {
  //@ts-ignore Buffer exists
  window.Buffer = window.Buffer || Buffer;
}


export const networks = {
  testnet: {
    networkPassphrase: "Test SDF Network ; September 2015",
    contractId: "CDLUHBY7O5HI5Q6OO6LBHBURHDBV2A6O3WQTSV77WFJMADNXDMLIF4VG",
  }
} as const


/**
 * El perezoso tal como se guarda (almacenamiento temporal).
 */
export interface Pet {
  born: u32;
  happiness: u32;
  last_fed: u32;
  name: string;
  xp: u32;
}

/**
 * Acciones con pausa entre una y otra.
 */
export type Action = {tag: "Feed", values: void} | {tag: "Play", values: void};


/**
 * Reglas del juego, definidas al inicializar el contrato.
 */
export interface Config {
  admin: string;
  /**
 * Ledgers que hay que esperar entre una acción y la siguiente.
 */
cooldown: u32;
  /**
 * Ledgers que vive el perezoso después de comer (1 ledger ≈ 5 segundos).
 */
life: u32;
}


/**
 * El mejor perezoso de todos los jugadores (Hall of Fame).
 */
export interface BestPet {
  /**
 * Ledgers que llegó a vivir.
 */
age: u32;
  name: string;
  owner: string;
}


/**
 * Lo que ve el jugador: el perezoso con sus valores ya calculados.
 */
export interface PetStatus {
  /**
 * Ledgers que lleva vivo.
 */
age: u32;
  happiness: u32;
  /**
 * De 0 (lleno) a 100 (a punto de irse a la selva).
 */
hunger: u32;
  /**
 * Ledgers que le quedan de vida si nadie lo alimenta.
 */
ledgers_left: u32;
  name: string;
  xp: u32;
}

export const Errors = {
  1: {message:"AlreadyInitialized"},
  2: {message:"NotInitialized"},
  3: {message:"InvalidConfig"},
  4: {message:"AlreadyHasPet"},
  5: {message:"PetNotFound"},
  6: {message:"TooSoon"},
  7: {message:"EmptyName"},
  8: {message:"NameTooLong"},
  9: {message:"TooHungry"}
}

export type DataKey = {tag: "Config", values: void} | {tag: "Pet", values: readonly [string]} | {tag: "Cooldown", values: readonly [string, Action]} | {tag: "Record", values: readonly [string]} | {tag: "Best", values: void};

export interface Client {
  /**
   * Construct and simulate a feed transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Alimenta al perezoso: vuelve a tener `life` ledgers de vida (se renueva su TTL).
   */
  feed: ({owner}: {owner: string}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a play transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Juega con el perezoso: sube felicidad y xp, pero NO alarga su vida.
   */
  play: ({owner}: {owner: string}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a adopt transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Adopta un perezoso. Nace en almacenamiento temporal con `life` ledgers de vida.
   * Si el anterior ya se fue a la selva (su dato expiró), se puede adoptar otro.
   */
  adopt: ({owner, name}: {owner: string, name: string}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

  /**
   * Construct and simulate a get_pet transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Estado del perezoso: hambre y vida restante calculadas con el ledger actual.
   */
  get_pet: ({owner}: {owner: string}, options?: MethodOptions) => Promise<AssembledTransaction<Result<PetStatus>>>

  /**
   * Construct and simulate a version transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Versión del contrato.
   */
  version: (options?: MethodOptions) => Promise<AssembledTransaction<u32>>

  /**
   * Construct and simulate a get_best transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * El mejor perezoso de todos los jugadores, si ya hay alguno.
   */
  get_best: (options?: MethodOptions) => Promise<AssembledTransaction<Option<BestPet>>>

  /**
   * Construct and simulate a get_config transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Consulta las reglas del juego.
   */
  get_config: (options?: MethodOptions) => Promise<AssembledTransaction<Result<Config>>>

  /**
   * Construct and simulate a get_record transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Mayor edad (en ledgers) que alcanzó un perezoso de este jugador.
   */
  get_record: ({owner}: {owner: string}, options?: MethodOptions) => Promise<AssembledTransaction<u32>>

  /**
   * Construct and simulate a initialize transaction. Returns an `AssembledTransaction` object which will have a `result` field containing the result of the simulation. If this transaction changes contract state, you will need to call `signAndSend()` on the returned object.
   * Define las reglas del juego. Se llama una sola vez.
   * - `life`: ledgers que vive el perezoso después de comer.
   * - `cooldown`: ledgers de espera entre acciones (debe ser menor que `life`).
   */
  initialize: ({admin, life, cooldown}: {admin: string, life: u32, cooldown: u32}, options?: MethodOptions) => Promise<AssembledTransaction<Result<void>>>

}
export class Client extends ContractClient {
  static async deploy<T = Client>(
    /** Options for initializing a Client as well as for calling a method, with extras specific to deploying. */
    options: MethodOptions &
      Omit<ContractClientOptions, "contractId"> & {
        /** The hash of the Wasm blob, which must already be installed on-chain. */
        wasmHash: Buffer | string;
        /** Salt used to generate the contract's ID. Passed through to {@link Operation.createCustomContract}. Default: random. */
        salt?: Buffer | Uint8Array;
        /** The format used to decode `wasmHash`, if it's provided as a string. */
        format?: "hex" | "base64";
      }
  ): Promise<AssembledTransaction<T>> {
    return ContractClient.deploy(null, options)
  }
  constructor(public readonly options: ContractClientOptions) {
    super(
      new ContractSpec([ "AAAAAAAAAFBBbGltZW50YSBhbCBwZXJlem9zbzogdnVlbHZlIGEgdGVuZXIgYGxpZmVgIGxlZGdlcnMgZGUgdmlkYSAoc2UgcmVudWV2YSBzdSBUVEwpLgAAAARmZWVkAAAAAQAAAAAAAAAFb3duZXIAAAAAAAATAAAAAQAAA+kAAAPtAAAAAAAAAAM=",
        "AAAAAAAAAENKdWVnYSBjb24gZWwgcGVyZXpvc286IHN1YmUgZmVsaWNpZGFkIHkgeHAsIHBlcm8gTk8gYWxhcmdhIHN1IHZpZGEuAAAAAARwbGF5AAAAAQAAAAAAAAAFb3duZXIAAAAAAAATAAAAAQAAA+kAAAPtAAAAAAAAAAM=",
        "AAAAAAAAAJ1BZG9wdGEgdW4gcGVyZXpvc28uIE5hY2UgZW4gYWxtYWNlbmFtaWVudG8gdGVtcG9yYWwgY29uIGBsaWZlYCBsZWRnZXJzIGRlIHZpZGEuClNpIGVsIGFudGVyaW9yIHlhIHNlIGZ1ZSBhIGxhIHNlbHZhIChzdSBkYXRvIGV4cGlyw7MpLCBzZSBwdWVkZSBhZG9wdGFyIG90cm8uAAAAAAAABWFkb3B0AAAAAAAAAgAAAAAAAAAFb3duZXIAAAAAAAATAAAAAAAAAARuYW1lAAAAEAAAAAEAAAPpAAAD7QAAAAAAAAAD",
        "AAAAAAAAAExFc3RhZG8gZGVsIHBlcmV6b3NvOiBoYW1icmUgeSB2aWRhIHJlc3RhbnRlIGNhbGN1bGFkYXMgY29uIGVsIGxlZGdlciBhY3R1YWwuAAAAB2dldF9wZXQAAAAAAQAAAAAAAAAFb3duZXIAAAAAAAATAAAAAQAAA+kAAAfQAAAACVBldFN0YXR1cwAAAAAAAAM=",
        "AAAAAAAAABZWZXJzacOzbiBkZWwgY29udHJhdG8uAAAAAAAHdmVyc2lvbgAAAAAAAAAAAQAAAAQ=",
        "AAAAAAAAADtFbCBtZWpvciBwZXJlem9zbyBkZSB0b2RvcyBsb3MganVnYWRvcmVzLCBzaSB5YSBoYXkgYWxndW5vLgAAAAAIZ2V0X2Jlc3QAAAAAAAAAAQAAA+gAAAfQAAAAB0Jlc3RQZXQA",
        "AAAAAAAAAB5Db25zdWx0YSBsYXMgcmVnbGFzIGRlbCBqdWVnby4AAAAAAApnZXRfY29uZmlnAAAAAAAAAAAAAQAAA+kAAAfQAAAABkNvbmZpZwAAAAAAAw==",
        "AAAAAAAAAEFNYXlvciBlZGFkIChlbiBsZWRnZXJzKSBxdWUgYWxjYW56w7MgdW4gcGVyZXpvc28gZGUgZXN0ZSBqdWdhZG9yLgAAAAAAAApnZXRfcmVjb3JkAAAAAAABAAAAAAAAAAVvd25lcgAAAAAAABMAAAABAAAABA==",
        "AAAAAAAAALlEZWZpbmUgbGFzIHJlZ2xhcyBkZWwganVlZ28uIFNlIGxsYW1hIHVuYSBzb2xhIHZlei4KLSBgbGlmZWA6IGxlZGdlcnMgcXVlIHZpdmUgZWwgcGVyZXpvc28gZGVzcHXDqXMgZGUgY29tZXIuCi0gYGNvb2xkb3duYDogbGVkZ2VycyBkZSBlc3BlcmEgZW50cmUgYWNjaW9uZXMgKGRlYmUgc2VyIG1lbm9yIHF1ZSBgbGlmZWApLgAAAAAAAAppbml0aWFsaXplAAAAAAADAAAAAAAAAAVhZG1pbgAAAAAAABMAAAAAAAAABGxpZmUAAAAEAAAAAAAAAAhjb29sZG93bgAAAAQAAAABAAAD6QAAA+0AAAAAAAAAAw==",
        "AAAAAQAAADlFbCBwZXJlem9zbyB0YWwgY29tbyBzZSBndWFyZGEgKGFsbWFjZW5hbWllbnRvIHRlbXBvcmFsKS4AAAAAAAAAAAAAA1BldAAAAAAFAAAAAAAAAARib3JuAAAABAAAAAAAAAAJaGFwcGluZXNzAAAAAAAABAAAAAAAAAAIbGFzdF9mZWQAAAAEAAAAAAAAAARuYW1lAAAAEAAAAAAAAAACeHAAAAAAAAQ=",
        "AAAAAgAAACRBY2Npb25lcyBjb24gcGF1c2EgZW50cmUgdW5hIHkgb3RyYS4AAAAAAAAABkFjdGlvbgAAAAAAAgAAAAAAAAAAAAAABEZlZWQAAAAAAAAAAAAAAARQbGF5",
        "AAAAAQAAADdSZWdsYXMgZGVsIGp1ZWdvLCBkZWZpbmlkYXMgYWwgaW5pY2lhbGl6YXIgZWwgY29udHJhdG8uAAAAAAAAAAAGQ29uZmlnAAAAAAADAAAAAAAAAAVhZG1pbgAAAAAAABMAAAA9TGVkZ2VycyBxdWUgaGF5IHF1ZSBlc3BlcmFyIGVudHJlIHVuYSBhY2Npw7NuIHkgbGEgc2lndWllbnRlLgAAAAAAAAhjb29sZG93bgAAAAQAAABJTGVkZ2VycyBxdWUgdml2ZSBlbCBwZXJlem9zbyBkZXNwdcOpcyBkZSBjb21lciAoMSBsZWRnZXIg4omIIDUgc2VndW5kb3MpLgAAAAAAAARsaWZlAAAABA==",
        "AAAAAQAAADhFbCBtZWpvciBwZXJlem9zbyBkZSB0b2RvcyBsb3MganVnYWRvcmVzIChIYWxsIG9mIEZhbWUpLgAAAAAAAAAHQmVzdFBldAAAAAADAAAAG0xlZGdlcnMgcXVlIGxsZWfDsyBhIHZpdmlyLgAAAAADYWdlAAAAAAQAAAAAAAAABG5hbWUAAAAQAAAAAAAAAAVvd25lcgAAAAAAABM=",
        "AAAAAQAAAEBMbyBxdWUgdmUgZWwganVnYWRvcjogZWwgcGVyZXpvc28gY29uIHN1cyB2YWxvcmVzIHlhIGNhbGN1bGFkb3MuAAAAAAAAAAlQZXRTdGF0dXMAAAAAAAAGAAAAF0xlZGdlcnMgcXVlIGxsZXZhIHZpdm8uAAAAAANhZ2UAAAAABAAAAAAAAAAJaGFwcGluZXNzAAAAAAAABAAAADBEZSAwIChsbGVubykgYSAxMDAgKGEgcHVudG8gZGUgaXJzZSBhIGxhIHNlbHZhKS4AAAAGaHVuZ2VyAAAAAAAEAAAAM0xlZGdlcnMgcXVlIGxlIHF1ZWRhbiBkZSB2aWRhIHNpIG5hZGllIGxvIGFsaW1lbnRhLgAAAAAMbGVkZ2Vyc19sZWZ0AAAABAAAAAAAAAAEbmFtZQAAABAAAAAAAAAAAnhwAAAAAAAE",
        "AAAABAAAAAAAAAAAAAAABUVycm9yAAAAAAAACQAAAAAAAAASQWxyZWFkeUluaXRpYWxpemVkAAAAAAABAAAAAAAAAA5Ob3RJbml0aWFsaXplZAAAAAAAAgAAAAAAAAANSW52YWxpZENvbmZpZwAAAAAAAAMAAAAAAAAADUFscmVhZHlIYXNQZXQAAAAAAAAEAAAAAAAAAAtQZXROb3RGb3VuZAAAAAAFAAAAAAAAAAdUb29Tb29uAAAAAAYAAAAAAAAACUVtcHR5TmFtZQAAAAAAAAcAAAAAAAAAC05hbWVUb29Mb25nAAAAAAgAAAAAAAAACVRvb0h1bmdyeQAAAAAAAAk=",
        "AAAAAgAAAAAAAAAAAAAAB0RhdGFLZXkAAAAABQAAAAAAAAAAAAAABkNvbmZpZwAAAAAAAQAAAAAAAAADUGV0AAAAAAEAAAATAAAAAQAAAAAAAAAIQ29vbGRvd24AAAACAAAAEwAAB9AAAAAGQWN0aW9uAAAAAAABAAAAAAAAAAZSZWNvcmQAAAAAAAEAAAATAAAAAAAAAAAAAAAEQmVzdA==" ]),
      options
    )
  }
  public readonly fromJSON = {
    feed: this.txFromJSON<Result<void>>,
        play: this.txFromJSON<Result<void>>,
        adopt: this.txFromJSON<Result<void>>,
        get_pet: this.txFromJSON<Result<PetStatus>>,
        version: this.txFromJSON<u32>,
        get_best: this.txFromJSON<Option<BestPet>>,
        get_config: this.txFromJSON<Result<Config>>,
        get_record: this.txFromJSON<u32>,
        initialize: this.txFromJSON<Result<void>>
  }
}