# Prova il boato del pubblico del core (rtl/crowd.v) contro il modello rust/sid/src/crowd.rs: stessi
# campioni del test Rust (crowd.cpp, Verilator). Da rifare quando cambia uno dei due.
# Uso:  .\mister\sim\sid\crowd.ps1     Richiede la OSS CAD Suite e MinGW, come render.ps1.

$ErrorActionPreference = "Continue"
$PSNativeCommandArgumentPassing = "Legacy"
$dir = $PSScriptRoot
$compilers = if ($env:PADDWS_COMPILERS) { $env:PADDWS_COMPILERS } else { "C:\DEV\@Compiler" }
$env:VERILATOR_ROOT = "$compilers\oss-cad-suite\share\verilator" -replace '\\', '/'
$env:PATH = "$compilers\oss-cad-suite\bin;$compilers\oss-cad-suite\lib;$compilers\mingw64\bin;" + $env:PATH
$git = Get-Command git -ErrorAction SilentlyContinue
if ($git) { $env:PATH += ";" + (Join-Path (Split-Path (Split-Path $git.Source)) "usr\bin") }

Push-Location $dir
try {
    $log = & verilator_bin --cc --exe -O3 -Wno-fatal -Wno-lint -Wno-style --top-module crowd --Mdir obj_crowd `
        -o crowd.exe ../../rtl/crowd.v crowd.cpp 2>&1 | ForEach-Object { "$_" }
    if ($LASTEXITCODE -ne 0) { $log; exit 1 }
    $log = & mingw32-make -s -C obj_crowd -j8 -f Vcrowd.mk OPT_FAST=-O2 OPT_SLOW=-O1 OPT_GLOBAL=-O2 2>&1 |
        ForEach-Object { "$_" }
    if ($LASTEXITCODE -ne 0) { $log | Where-Object { $_ -match "error" }; exit 1 }
    & .\obj_crowd\crowd.exe
    exit $LASTEXITCODE
} finally {
    Pop-Location
}
