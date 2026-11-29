# Despliega Perezoso Pura Vida en testnet y genera los bindings de TypeScript.
# Uso (desde la raiz del proyecto, en PowerShell):  .\scripts\deploy_testnet.ps1
# Si PowerShell bloquea el script, antes corre:  Set-ExecutionPolicy -Scope Process Bypass

$ErrorActionPreference = "Stop"

function Check($paso) {
    if ($LASTEXITCODE -ne 0) { throw "FALLO el paso: $paso (codigo $LASTEXITCODE). Revisa el mensaje de arriba." }
}

# Reglas del juego (1 ledger = unos 5 segundos)
$LIFE     = 1440   # el perezoso vive 2 horas despues de comer
$COOLDOWN = 60     # pausa de 5 minutos entre acciones

Write-Host "0) Comprobando la Stellar CLI..."
stellar --version
Check "stellar --version (instala la CLI con: winget install --id Stellar.StellarCLI)"

Write-Host "1) Compilando el contrato..."
stellar contract build
Check "stellar contract build"

Write-Host "2) Cuenta de prueba con fondos falsos (si ya existe, se reutiliza)..."
$existentes = stellar keys ls
if ($existentes -notcontains "admin") { stellar keys generate admin --network testnet --fund; Check "crear cuenta admin" }
$ADMIN = stellar keys address admin
Write-Host "admin: $ADMIN"

Write-Host "3) Desplegando en testnet..."
$WASM = "target/wasm32v1-none/release/perezoso_pura_vida.wasm"
if (-not (Test-Path $WASM)) { throw "No existe $WASM. Revisa el paso de compilacion." }
$ID = stellar contract deploy --wasm $WASM --source-account admin --network testnet --alias perezoso
Check "stellar contract deploy"
Write-Host "ID DEL CONTRATO: $ID"

Write-Host "4) Inicializando las reglas del juego..."
stellar contract invoke --id $ID --source-account admin --network testnet -- initialize --admin $ADMIN --life $LIFE --cooldown $COOLDOWN
Check "initialize"

Write-Host "5) Prueba rapida: adoptar y consultar..."
stellar contract invoke --id $ID --source-account admin --network testnet -- adopt --owner $ADMIN --name Pancho
Check "adopt"
stellar contract invoke --id $ID --source-account admin --network testnet -- get_pet --owner $ADMIN
Check "get_pet"

Write-Host "6) Generando los bindings de TypeScript..."
stellar contract bindings typescript --network testnet --contract-id $ID --output-dir packages/perezoso --overwrite
Check "bindings typescript"
Push-Location packages/perezoso
npm install
npm run build
Pop-Location

Write-Host "Listo. Guarda el ID del contrato en el README: $ID"
