import { Buffer } from "buffer";
(window as any).Buffer = Buffer;

import { StellarWalletsKit } from "@jsr/creit-tech__stellar-wallets-kit/sdk";
import { FreighterModule } from "@jsr/creit-tech__stellar-wallets-kit/modules/freighter";
import { xBullModule } from "@jsr/creit-tech__stellar-wallets-kit/modules/xbull";
import { LobstrModule } from "@jsr/creit-tech__stellar-wallets-kit/modules/lobstr";
import { AlbedoModule } from "@jsr/creit-tech__stellar-wallets-kit/modules/albedo";
import { Client, networks } from "perezoso"; // bindings generados con la Stellar CLI

const $ = (id: string) => document.getElementById(id) as HTMLElement;
const say = (t: string) => ($("msg").textContent = t);

// Mismos códigos que src/errors.rs
const ERRORES: Record<string, string> = {
  AlreadyInitialized: "El juego ya estaba inicializado.",
  NotInitialized: "El juego todavía no está inicializado.",
  InvalidConfig: "Configuración inválida.",
  AlreadyHasPet: "Ya tienes un perezoso vivo.",
  PetNotFound: "No tienes un perezoso vivo. ¡Adopta uno!",
  TooSoon: "Todavía no: espera un poco entre acciones.",
  EmptyName: "El nombre no puede estar vacío.",
  NameTooLong: "El nombre es demasiado largo (máximo 24).",
  TooHungry: "Tiene demasiada hambre para jugar. ¡Dale de comer!",
};
const CODIGOS = ["", "AlreadyInitialized", "NotInitialized", "InvalidConfig", "AlreadyHasPet",
  "PetNotFound", "TooSoon", "EmptyName", "NameTooLong", "TooHungry"];

const explicar = (e: unknown): string => {
  const texto = String((e as Error)?.message ?? e);
  const porCodigo = texto.match(/#(\d+)/);
  const nombre = porCodigo ? CODIGOS[Number(porCodigo[1])] : Object.keys(ERRORES).find((k) => texto.includes(k));
  return nombre && ERRORES[nombre] ? ERRORES[nombre] : "Error: " + texto;
};

// Wallets: un solo selector. Elegimos las principales (no defaultModules, que
// carga también wallets con dependencias extra que no necesitamos).
StellarWalletsKit.init({
  modules: [new FreighterModule(), new xBullModule(), new LobstrModule(), new AlbedoModule()],
  network: networks.testnet.networkPassphrase as any,
});

let address = "";
let client: Client | null = null;

// Por si los bindings usan camelCase en vez de snake_case
const camel = (s: string) => s.replace(/_([a-z])/g, (_, c) => c.toUpperCase());
const call = (name: string, args: object): Promise<any> => {
  const c = client as any;
  return (c[name] ?? c[camel(name)]).call(c, args);
};
// Las funciones que devuelven Result traen el valor o el error dentro
const leer = (tx: any) => {
  const r = tx.result;
  if (r && typeof r.isOk === "function") {
    if (r.isOk()) return r.unwrap();
    throw new Error(r.unwrapErr()?.message ?? "Error del contrato");
  }
  return r;
};

// ===== commit 26: conectar la wallet =====
$("connect").onclick = async () => {
  try {
    const { address: cuenta } = await StellarWalletsKit.authModal(); // abre el selector
    address = cuenta;
    client = new Client({
      ...networks.testnet,
      rpcUrl: "https://soroban-testnet.stellar.org",
      publicKey: address,
      signTransaction: (xdr: string) =>
        StellarWalletsKit.signTransaction(xdr, {
          networkPassphrase: networks.testnet.networkPassphrase,
          address,
        }),
    });
    $("account").textContent = " " + address.slice(0, 6) + "…" + address.slice(-4);
    say("Wallet conectada.");
    await cargar();
  } catch (e) { say(explicar(e)); }
};

// ===== mostrar el perezoso o ofrecer adoptar =====
const tiempo = (ledgers: number) => {
  const seg = ledgers * 5; // 1 ledger ≈ 5 segundos
  const h = Math.floor(seg / 3600), m = Math.floor((seg % 3600) / 60);
  return h > 0 ? `${h} h ${m} min` : `${m} min`;
};
const corta = (a: string) => a.slice(0, 6) + "…" + a.slice(-4);

async function cargar() {
  if (!client) return;
  try {
    const p: any = leer(await call("get_pet", { owner: address }));
    $("adopt").hidden = true;
    $("pet").hidden = false;
    $("petName").textContent = p.name;
    $("hungerTxt").textContent = p.hunger + "%";
    $("happyTxt").textContent = String(p.happiness);
    $("hungerBar").style.width = Math.min(100, p.hunger) + "%";
    $("happyBar").style.width = Math.min(100, p.happiness) + "%";
    $("petInfo").textContent =
      `Experiencia: ${p.xp}\nLe quedan ${tiempo(Number(p.ledgers_left))} sin comer`;
  } catch (e) {
    $("pet").hidden = true;
    $("adopt").hidden = false;
    const texto = explicar(e);
    say(texto.includes("adopta") ? "No tienes un perezoso vivo. ¡Adopta uno!" : texto);
  }
  await cargarHall();
}

// ===== Hall of Fame (almacenamiento persistente en el contrato) =====
async function cargarHall() {
  try {
    const best: any = leer(await call("get_best", {}));
    const mio = Number(leer(await call("get_record", { owner: address })));
    $("hall").textContent = best
      ? `Mejor perezoso: ${best.name} (${tiempo(Number(best.age))}) de ${corta(best.owner)}\nTu récord: ${tiempo(mio)}`
      : "Todavía no hay récords. ¡Sé el primero!";
  } catch { /* si falla la consulta, dejamos el texto anterior */ }
}

// ===== acciones: adoptar, alimentar y jugar =====
const ocupado = (v: boolean) =>
  ["adoptBtn", "feedBtn", "playBtn"].forEach((id) => (($(id) as HTMLButtonElement).disabled = v));

const enviar = async (nombre: string, args: object, ok: string) => {
  if (!client) return say("Conecta tu wallet primero.");
  ocupado(true);
  try {
    say("Firma la transacción en tu wallet…");
    const tx = await call(nombre, args);
    await tx.signAndSend();
    say(ok);
    await cargar();
  } catch (e) { say(explicar(e)); }
  finally { ocupado(false); }
};

$("adoptBtn").onclick = () => {
  const nombre = ($("name") as HTMLInputElement).value.trim();
  enviar("adopt", { owner: address, name: nombre }, `¡${nombre} llegó a tu casa! 🦥`);
};
$("feedBtn").onclick = () => enviar("feed", { owner: address }, "¡Ñam! Tu perezoso comió y ganó vida. 🍃");
$("playBtn").onclick = () => enviar("play", { owner: address }, "¡Jugaron un rato! Está más feliz. 🌴");
$("refresh").onclick = () => cargar();

// ===== se actualiza solo cada 15 segundos =====
setInterval(() => { if (client && !document.hidden) cargar(); }, 15000);
