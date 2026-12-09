# Costruisce la versione web (WebAssembly) in rust/target/web: padd.wasm, la pagina
# (rust/web, con sid_audio.js per la musica del SID), le icone e il JavaScript di miniquad e di
# quad-snd (le loro copie in rust/vendor).
# Uso:  .\tools\build-web.ps1            poi, per provarla:  .\tools\build-web.ps1 -Serve
# (-Serve avvia un server locale su http://localhost:8080 con Python; dal telefono sulla stessa
# rete si apre http://<indirizzo del PC>:8080). Gira anche nella CI (pwsh su Linux).
# -Padd77: PADD 77 (feature padd77, padd77.wasm) in rust/target/web77, con nome, icone (quelle di
# assets/padd77/icons se ci sono), cache del service worker e chiavi del localStorage sue.
#
# Partita online: l'indirizzo del server di signaling e i server STUN/TURN entrano nel wasm dalle
# variabili d'ambiente PADDWS_NET_SERVER (es. wss://play.example.org) e PADDWS_NET_ICE (JSON, es.
# [{"urls":"stun:play.example.org:3478"}]). Se mancano si leggono da deploy/multiplayer/web.env
# (righe NOME=valore), che non sta nel repository. Senza server la voce ONLINE non compare.
# L'elenco delle stanze pubbliche si chiede allo stesso server (https://.../rooms);
# PADDWS_NET_LOBBY dà un altro indirizzo, per le prove in locale.

param([switch]$Serve, [switch]$Padd77)

$ErrorActionPreference = "Continue"   # cargo scrive su stderr anche quando va tutto bene
$root = (Resolve-Path "$PSScriptRoot/..").Path
if (-not $env:CI) { . "$root/tools/rust-env.ps1" | Out-Null }   # in locale: toolchain portable

$netEnv = "$root/deploy/multiplayer/web.env"
if (Test-Path $netEnv) {
    foreach ($line in Get-Content $netEnv -Encoding utf8) {
        if ($line -match '^\s*(PADDWS_NET_\w+)\s*=\s*(.*)$' -and -not (Test-Path "Env:$($Matches[1])")) {
            Set-Item "Env:$($Matches[1])" $Matches[2].Trim()
        }
    }
}

Push-Location "$root/rust"
try {
    # PADD o PADD 77: eseguibile, cartella e icone
    if ($Padd77) {
        cargo build --release -p paddws --features padd77 --bin padd77 --target wasm32-unknown-unknown
        $bin = "padd77"; $out = "$root/rust/target/web77"
    } else {
        cargo build --release -p paddws --bin padd --target wasm32-unknown-unknown
        $bin = "padd"; $out = "$root/rust/target/web"
    }
    if ($LASTEXITCODE -ne 0) { exit 1 }
    # il mq_js_bundle.js distribuito con macroquad 0.4.16 non parte: si compone dai sorgenti, gl.js
    # e audio.js delle nostre copie di miniquad e quad-snd (rust/vendor)
    $js = @((Get-Content "$root/rust/vendor/miniquad/js/gl.js" -Raw), (Get-Content "$root/rust/vendor/quad-snd/js/audio.js" -Raw))

    # cartella ricreata da zero: file rimasti da build vecchie finirebbero nello zip della release
    if (Test-Path $out) { Remove-Item -Recurse -Force $out }
    New-Item -ItemType Directory -Force $out | Out-Null
    Copy-Item "$root/rust/web/*" $out
    Set-Content "$out/mq_js_bundle.js" ($js -join "`n") -Encoding utf8 -NoNewline
    Copy-Item "$root/rust/target/wasm32-unknown-unknown/release/$bin.wasm" $out
    foreach ($n in 64, 180, 192, 512) {
        $icon = "$root/assets/icons/paddws_$n.png"
        if ($Padd77 -and (Test-Path "$root/assets/padd77/icons/paddws_$n.png")) { $icon = "$root/assets/padd77/icons/paddws_$n.png" }
        Copy-Item $icon "$out/icon-$n.png"
    }
    if ($Padd77) {
        # la pagina di PADD con il nome, il wasm e la cache di PADD 77 (UTF-8 senza BOM)
        $utf8 = New-Object System.Text.UTF8Encoding $false
        $swaps = @(
            @("index.html", @(@('load("padd.wasm")', 'load("padd77.wasm")'), @('fetch("77/index.html"', 'fetch("../index.html"'), @("<title>PADD</title>", "<title>PADD 77</title>"), @('content="PADD"', 'content="PADD 77"'))),
            @("install.html", @(@("<title>PADD - installa</title>", "<title>PADD 77 - installa</title>"), @('content="PADD"', 'content="PADD 77"'), @("<h1>PADD</h1>", "<h1>PADD 77</h1>"), @(": PADD compare", ": PADD 77 compare"), @(": PADD appears", ": PADD 77 appears"), @('"PADD - installa"', '"PADD 77 - installa"'), @('"PADD - install"', '"PADD 77 - install"'))),
            @("manifest.webmanifest", @(@('"name": "PADD"', '"name": "PADD 77"'), @('"short_name": "PADD"', '"short_name": "PADD 77"'))),
            @("sw.js", @(@('"padd.wasm"', '"padd77.wasm"'), @('const CACHE = "padd-" + VERSION;', 'const CACHE = "padd77-" + VERSION;'), @('(key.startsWith("padd-") || key.startsWith("paddws-"))', 'key.startsWith("padd77-")')))
        )
        foreach ($f in $swaps) {
            $path = "$out/$($f[0])"
            $text = [System.IO.File]::ReadAllText($path, $utf8)
            foreach ($pair in $f[1]) {
                if (-not $text.Contains($pair[0])) { throw "$($f[0]): manca $($pair[0])" }
                $text = $text.Replace($pair[0], $pair[1])
            }
            [System.IO.File]::WriteAllText($path, $text, $utf8)
        }
    }
    # service worker: versione del gioco e impronta del wasm, che cambiano a ogni build; il browser
    # vede un sw.js diverso, lo installa e butta le copie vecchie. Letto e scritto in UTF-8 senza BOM
    # (Get-Content di PowerShell 5.1 senza -Encoding rovinerebbe le lettere accentate dei commenti)
    $version = (Select-String -Path "$root/rust/Cargo.toml" -Pattern '^version = "(.*)"' | Select-Object -First 1).Matches[0].Groups[1].Value
    $hash = (Get-FileHash "$out/$bin.wasm" -Algorithm SHA256).Hash.Substring(0, 12).ToLower()
    $sw = (Get-Content "$out/sw.js" -Raw -Encoding utf8).Replace("__PADDWS_VERSION__", "$version-$hash")
    [System.IO.File]::WriteAllText("$out/sw.js", $sw, (New-Object System.Text.UTF8Encoding $false))
    Write-Host "Versione web in $out"
} finally {
    Pop-Location
}

if ($Serve) {
    python -m http.server 8080 --directory $(if ($Padd77) { "$root/rust/target/web77" } else { "$root/rust/target/web" })
}
