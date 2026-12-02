# Registra le scritture del boato del pubblico del core (rtl/roar.v, sul secondo SID) in
# rust\sid\tests\roar_writes.txt: il riferimento del player Rust (rust/sid/src/roar.rs), verificato da
# cargo test -p paddws-sid. Da rifare quando cambia roar.v (e quindi roar.rs).
# Uso:  .\mister\sim\sid\roar.ps1     Richiede la OSS CAD Suite e MinGW, come render.ps1.

$ErrorActionPreference = "Continue"
$PSNativeCommandArgumentPassing = "Legacy"
$dir = $PSScriptRoot
$root = (Resolve-Path "$dir\..\..\..").Path
$compilers = if ($env:PADDWS_COMPILERS) { $env:PADDWS_COMPILERS } else { "C:\DEV\@Compiler" }
$env:VERILATOR_ROOT = "$compilers\oss-cad-suite\share\verilator" -replace '\\', '/'
$env:PATH = "$compilers\oss-cad-suite\bin;$compilers\oss-cad-suite\lib;$compilers\mingw64\bin;" + $env:PATH
$git = Get-Command git -ErrorAction SilentlyContinue
if ($git) { $env:PATH += ";" + (Join-Path (Split-Path (Split-Path $git.Source)) "usr\bin") }

Push-Location $dir
try {
    $log = & verilator_bin --cc --exe -O3 -Wno-fatal -Wno-lint -Wno-style --top-module roar --Mdir obj_roar `
        -o roar.exe ../../rtl/roar.v roar.cpp 2>&1 | ForEach-Object { "$_" }
    if ($LASTEXITCODE -ne 0) { $log; exit 1 }
    $log = & mingw32-make -s -C obj_roar -j8 -f Vroar.mk OPT_FAST=-O2 OPT_SLOW=-O1 OPT_GLOBAL=-O2 2>&1 |
        ForEach-Object { "$_" }
    if ($LASTEXITCODE -ne 0) { $log | Where-Object { $_ -match "error" }; exit 1 }
    # con i fine riga LF, come gli altri riferimenti del test
    $out = Join-Path $root "rust\sid\tests\roar_writes.txt"
    $text = (& .\obj_roar\roar.exe) -join "`n"
    if ($LASTEXITCODE -ne 0) { exit 1 }
    [IO.File]::WriteAllText($out, $text + "`n")
    "scritto $out"
} finally {
    Pop-Location
}
