# Compila, se serve, ed esegue il simulatore dei frame del core completo (Verilator).
# Uso:  .\mister\sim\frames\frames.ps1 [-Theme padd77] [scenario] [frame o intervalli ...] [-f]
#   .\mister\sim\frames\frames.ps1 next 1300 1400-1420
# Con -Theme padd77 il core PADD77 (macro PADD77, file di rtl/gen77 prima di quelli di rtl/gen):
# modello in obj77, immagini e checkpoint in mister\sim\frames\77.
# Gli argomenti passano a frames.exe (vedi frames.cpp); le immagini PPM e i checkpoint restano
# in mister\sim\frames. Verilator riscrive solo i file C++ che cambiano, quindi make ricompila
# il modello solo quando cambia l'RTL (circa 15 s).
# Richiede la OSS CAD Suite e MinGW in C:\DEV\@Compiler (oppure in $env:PADDWS_COMPILERS).

$theme = "padd"
$rest = @($args)
if ($rest.Count -ge 2 -and $rest[0] -eq "-Theme") { $theme = $rest[1]; $rest = @($rest | Select-Object -Skip 2) }
if ($theme -notin @("padd", "padd77")) { Write-Host "tema sconosciuto: $theme (padd o padd77)"; exit 1 }
$p77 = $theme -eq "padd77"
$ErrorActionPreference = "Continue"   # gli avvisi su stderr non devono fermare lo script
$PSNativeCommandArgumentPassing = "Legacy"   # PowerShell 7: stesse virgolette di Windows PowerShell
$dir = $PSScriptRoot
$compilers = if ($env:PADDWS_COMPILERS) { $env:PADDWS_COMPILERS } else { "C:\DEV\@Compiler" }
# con le barre normali: make passa i percorsi a sh, che toglierebbe le barre rovesciate
$env:VERILATOR_ROOT = "$compilers\oss-cad-suite\share\verilator" -replace '\\', '/'
$env:PATH = "$compilers\oss-cad-suite\bin;$compilers\oss-cad-suite\lib;$compilers\mingw64\bin;" + $env:PATH
# verilated.mk usa sh, uname e xargs: si prendono quelli di Git per Windows
$git = Get-Command git -ErrorAction SilentlyContinue
if ($git) { $env:PATH += ";" + (Join-Path (Split-Path (Split-Path $git.Source)) "usr\bin") }

Push-Location $dir
try {
    $rtl = Get-ChildItem ..\..\rtl\*.v | ForEach-Object { "../../rtl/$($_.Name)" }
    $rtl += Get-ChildItem ..\..\rtl\sid\*.sv | ForEach-Object { "../../rtl/sid/$($_.Name)" }
    $rtl += "../../rtl/vexriscv/VexRiscv.v"
    if ($p77) {
        # il modello gira in frames\77: i file letti all'avvio sono un livello più in su
        $obj = "obj77"
        $themeArgs = @('-DPADD77', '-CFLAGS', '-DPADD77', '-I../../rtl/gen77',
            '-GSID_ROM=\"../../../rtl/gen/sid_music_77.hex\"', '-GVOICE_ROM=\"../../../rtl/gen/sid_voices.hex\"',
            '-GENDING_FW_ROM=\"../../../rtl/gen77/ending_fw.hex\"', '-GUI_FONT_ROM=\"../../../rtl/gen77/ui_font.hex\"',
            '-GUI_GFX_ROM=\"../../../rtl/gen77/ui_gfx.hex\"', '-GUI_GFX_ROM2=\"../../../rtl/gen77/ui_gfx2.hex\"')
    } else {
        $obj = "obj"
        $themeArgs = @('-GSID_ROM=\"../../rtl/gen/sid_music.hex\"', '-GVOICE_ROM=\"../../rtl/gen/sid_voices.hex\"',
            '-GENDING_FW_ROM=\"../../rtl/gen/ending_fw.hex\"', '-GUI_FONT_ROM=\"../../rtl/gen/ui_font.hex\"',
            '-GUI_GFX_ROM=\"../../rtl/gen/ui_gfx.hex\"', '-GUI_GFX_ROM2=\"../../rtl/gen/ui_gfx2.hex\"')
    }
    $out = & verilator_bin --cc --exe --savable --public-ignore -O3 --x-assign fast --x-initial fast `
        -Wno-fatal -Wno-lint -Wno-style -Wno-SELRANGE @themeArgs `
        '-I../../rtl/gen' --top-module pong_top --Mdir $obj -o frames.exe public.vlt $rtl frames.cpp 2>&1 |
        ForEach-Object { "$_" }
    if ($LASTEXITCODE -ne 0) { $out; exit 1 }
    # un frames.exe rimasto acceso (simulazione interrotta) bloccherebbe il link
    Get-Process frames -ErrorAction SilentlyContinue |
        Where-Object { $_.Path -eq (Join-Path $dir "$obj\frames.exe") } | Stop-Process -Force
    $make = { & mingw32-make -s -C $obj -j8 -f Vpong_top.mk OPT_FAST=-O2 OPT_SLOW=-O1 OPT_GLOBAL=-O2 2>&1 |
        ForEach-Object { "$_" } }
    $out = & $make
    if ($LASTEXITCODE -ne 0 -and ($out -match "pch|PCH")) {
        # intestazione precompilata rovinata da una compilazione interrotta: si rifà da capo
        Remove-Item $obj\*__pch.h.* -ErrorAction SilentlyContinue
        $out = & $make
    }
    if ($LASTEXITCODE -ne 0) { $out | Where-Object { $_ -match "error" }; exit 1 }
    if ($p77) {
        New-Item -ItemType Directory -Force 77 | Out-Null
        Push-Location 77
        try { & ..\obj77\frames.exe @rest } finally { Pop-Location }
    } else {
        & .\obj\frames.exe @rest
    }
    exit $LASTEXITCODE
} finally {
    Pop-Location
}
