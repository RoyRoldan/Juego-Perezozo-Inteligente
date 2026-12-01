# 🦥 Perezoso Pura Vida

Minijuego en Stellar (Soroban) para **Pura Vida Arcade**: adoptas un perezoso, lo alimentas y juegas con él.
Si lo descuidas, **sus datos expiran (TTL) y se va a la selva**. Entonces puedes adoptar otro, pero tu récord
de tiempo vivo se queda guardado para siempre.

- **Juega aquí:** https://royroldan.github.io/Juego-Perezozo-Inteligente/
- **Contrato en Testnet:** `CDLUHBY7O5HI5Q6OO6LBHBURHDBV2A6O3WQTSV77WFJMADNXDMLIF4VG`
  ([verlo en Stellar Expert](https://stellar.expert/explorer/testnet/contract/CDLUHBY7O5HI5Q6OO6LBHBURHDBV2A6O3WQTSV77WFJMADNXDMLIF4VG))

> Para jugar necesitas una wallet de Stellar configurada en **Testnet** con un poco de XLM de prueba
> (se piden gratis en el Friendbot de Stellar Laboratory).

## Cómo se juega

1. Pulsa **Conectar wallet** y elige tu wallet (Freighter, xBull, Albedo o Lobstr).
2. **Adopta** un perezoso y ponle nombre (hasta 24 letras).
3. Cuida a tu perezoso:
   - **Alimentar 🍃:** baja el hambre a 0, sube la felicidad (+10) y la experiencia (+5), y **le renueva la vida**.
     Es lo único que lo mantiene vivo.
   - **Jugar 🌴:** sube la felicidad (+15) y la experiencia (+10), pero **no alarga su vida**. Con 80 % de hambre o más
     está muy débil y no puede jugar.
4. Entre una acción y la siguiente hay una **pausa corta**. Si pulsas muy rápido, el contrato te pide esperar.
5. Si pasa demasiado tiempo sin comer, **se va a la selva** y puedes adoptar otro.
6. El **Hall of Fame** muestra el perezoso que más tiempo ha vivido entre todos los jugadores y tu récord personal.

Tiempos de esta versión de prueba (1 ledger ≈ 5 segundos): el perezoso vive **2 horas** después de comer
y la pausa entre acciones es de **5 minutos**. Se configuran al inicializar el contrato.

## Cómo usé el TTL y por qué

En Soroban todo dato guardado tiene un **TTL** (tiempo de vida medido en ledgers). Si nadie lo renueva, deja de existir
(en el almacenamiento temporal) o se archiva (en el persistente). Elegí el tipo de almacenamiento según **qué quiero que
pase con cada dato cuando nadie lo toque**:

| Dato | Almacenamiento | Qué hago con su TTL | Por qué |
|---|---|---|---|
| **El perezoso** (nombre, hambre, felicidad, xp) | **Temporal** | `adopt` y `feed` lo renuevan a `life` ledgers (`extend_ttl`). `play` guarda datos pero **no** lo renueva. | Su vida **es** el TTL: si nadie lo alimenta, el dato desaparece solo. No hay código que "mate" al perezoso. |
| **Pausas entre acciones** | **Temporal** | Una llave que dura solo `cooldown` ledgers. | Cuando expira, la acción vuelve a estar disponible sin tener que limpiar nada. |
| **Récord personal y mejor perezoso** | **Persistente** | Se renueva 30 días cada vez que se lee o se escribe. | Tiene que **sobrevivir a la muerte del perezoso**; por eso no puede estar en el almacenamiento temporal. |
| **Reglas del juego** (admin, `life`, `cooldown`) | **Instancia** | Se renueva 30 días en cada llamada. | Son datos globales y pequeños; si el contrato se usa, no expira. |

Otras decisiones con el TTL:

- **`set_pet` y `renew_pet` están separadas** a propósito. Cambiar los datos del perezoso no debe alargar su vida;
  solo comer lo hace. El test `jugar_no_alarga_la_vida` lo comprueba.
- **El contrato no puede leer su propio TTL**, así que el hambre y el tiempo restante se calculan con el ledger actual
  y el ledger en que comió por última vez.
- **Límites de configuración:** la vida máxima es de 7 días (muy por debajo del máximo de la red) y la pausa mínima
  es de 20 ledgers, porque el almacenamiento temporal dura como mínimo unos 16.
- **El récord cuenta hasta tu última visita** (comer o jugar): el contrato no se ejecuta solo, así que no puede medir
  una edad que nadie vio.

## Funciones del contrato

| Función | Qué hace |
|---|---|
| `initialize(admin, life, cooldown)` | Define las reglas del juego (una sola vez) |
| `get_config()` | Devuelve las reglas |
| `adopt(owner, name)` | Adopta un perezoso (nace en almacenamiento temporal) |
| `get_pet(owner)` | Estado: hambre, felicidad, xp, edad y vida restante |
| `feed(owner)` | Alimenta: renueva la vida, con pausa |
| `play(owner)` | Juega: felicidad y xp, sin alargar la vida, con pausa |
| `get_record(owner)` | Mayor edad que alcanzó un perezoso del jugador |
| `get_best()` | El mejor perezoso de todos (Hall of Fame) |

**Errores** (con código): `AlreadyInitialized` (1), `NotInitialized` (2), `InvalidConfig` (3), `AlreadyHasPet` (4),
`PetNotFound` (5), `TooSoon` (6), `EmptyName` (7), `NameTooLong` (8), `TooHungry` (9).

**Eventos:** `adopt`, `feed`, `play` y `record`.

## Estructura del proyecto

```
src/
├── lib.rs       # #[contract] y funciones públicas
├── storage.rs   # DataKey, almacenamiento temporal / persistente / instancia y extend_ttl
├── errors.rs    # #[contracterror]
├── events.rs    # eventos
├── types.rs     # Config, Pet, PetStatus, BestPet, Action
└── test.rs      # 23 pruebas (varias mueven el reloj del ledger)
packages/perezoso/   # bindings de TypeScript generados con la Stellar CLI
frontend/            # página del juego (Vite + TypeScript + Stellar Wallets Kit)
scripts/deploy_testnet.ps1
.github/workflows/deploy.yml   # publica el frontend en GitHub Pages
```

## Pruebas

```bash
cargo test
```

Son 23 pruebas. Las que mueven el tiempo (`avanzar` adelanta el ledger) comprueban lo más importante del TTL:

- El hambre crece con los ledgers y la vida restante baja.
- **Si no come, el perezoso se va a la selva** (su dato temporal expira) y se puede adoptar otro.
- **Alimentar alarga la vida más allá de la original.**
- **Jugar no alarga la vida.**
- La pausa entre acciones expira sola y vuelve a permitir la acción.
- **El récord sobrevive a la muerte del perezoso** (almacenamiento persistente).
- Reglas de configuración, nombres inválidos, un solo perezoso por jugador y errores del contrato.

## Cómo correrlo

Requisitos: [Rust](https://www.rust-lang.org/tools/install), el target `wasm32v1-none`, la
[Stellar CLI](https://developers.stellar.org/docs/tools/cli) y Node.js. En Windows también hacen falta las
C++ Build Tools de Visual Studio.

```bash
# 1. Probar el contrato
cargo test

# 2. Compilar y desplegar en testnet (genera los bindings de TypeScript)
.\scripts\deploy_testnet.ps1        # PowerShell

# 3. Correr el frontend en local
cd frontend
npm install
npm install @jsr/creit-tech__stellar-wallets-kit
npm run dev
```

Nota: si `cargo test` falla con un error de `ed25519-dalek`, corre
`cargo update -p ed25519-dalek@3.0.0 --precise 2.2.0` y vuelve a probar (el repositorio ya incluye un `Cargo.lock`
que lo evita).

## Posibles mejoras

- Que la vida del perezoso dependa también de su felicidad.
- Ranking con los 10 mejores, en vez de solo el mejor.
- Más acciones (bañarlo, dormirlo) con pausas distintas.
