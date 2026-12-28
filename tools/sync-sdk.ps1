# Coloca em mods/<mod>/.horizon/sdk o codigo da API do SDK que o manifesto fixa, para `cargo test`.
# Baixa da release oficial e confere cada arquivo com SHA256SUMS. O launcher nao usa esta copia:
# ele compila contra o SDK proprio, com assinatura verificada.
param([string]$Mod = 'frg')
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$manifest = Get-Content (Join-Path $root "mods\$Mod\horizon-mod.toml") -Raw
if ($manifest -notmatch '(?m)^horizon\s*=\s*"([0-9a-f]{40})"') { throw 'horizon-mod.toml sem pin' }
$build = $Matches[1]
$cache = Join-Path $root ".cache\sdk\$build"
New-Item -ItemType Directory -Force $cache | Out-Null
$base = "https://github.com/horizon-rust/horizon/releases/download/sdk-$build"
$files = 'SHA256SUMS', 'sdk.json', 'api-source.tar.xz'
foreach ($file in $files) {
    $path = Join-Path $cache $file
    if (-not (Test-Path $path)) { & curl.exe -sSfL --max-time 120 -o $path "$base/$file"; if ($LASTEXITCODE) { throw "falha ao baixar $file" } }
}
$sums = Get-Content (Join-Path $cache 'SHA256SUMS')
foreach ($file in $files | Select-Object -Skip 1) {
    $hash = (Get-FileHash (Join-Path $cache $file) -Algorithm SHA256).Hash.ToLower()
    if (-not ($sums -match "^$hash\s+\*?$([regex]::Escape($file))$")) { throw "SHA-256 diferente: $file" }
}
$sdk = Join-Path $root "mods\$Mod\.horizon\sdk"
$api = Join-Path $sdk 'api'
if (-not (Test-Path (Join-Path $api 'crates\horizon-mod-api\Cargo.toml')) -or (Get-Content (Join-Path $sdk 'build') -ErrorAction SilentlyContinue) -ne $build) {
    New-Item -ItemType Directory -Force $api | Out-Null
    & "$env:SystemRoot\System32\tar.exe" -xf (Join-Path $cache 'api-source.tar.xz') -C $api
    if ($LASTEXITCODE) { throw 'falha ao extrair o SDK' }
    Copy-Item (Join-Path $cache 'sdk.json') $sdk
    Set-Content (Join-Path $sdk 'build') $build -Encoding ascii
}
"SDK $build pronto em $sdk"
