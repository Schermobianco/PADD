# Sintesi del core in locale, con lo stesso container Docker della GitHub Action MiSTer
# (Quartus Prime Lite 17.0.2, immagine fissata per digest in quartus-image.txt): serve solo Docker
# Desktop (backend WSL2), nessun account Altera/Intel. Il .rbf esce in mister\output_files\PADD.rbf.
# Uso:  .\mister\synth.ps1

$ErrorActionPreference = "Stop"
$mister = $PSScriptRoot
$image = (Get-Content (Join-Path $mister "quartus-image.txt") -TotalCount 1).Trim()
& docker run --rm -v "${mister}:/project" -w /project $image quartus_sh --flow compile PADD
if ($LASTEXITCODE -ne 0) { Write-Host "Sintesi fallita"; exit 1 }
$out = Join-Path $mister "output_files"
Select-String -Path (Join-Path $out "PADD.fit.summary") -Pattern "Logic utilization|Total registers|Total block memory bits|Total DSP Blocks|Total pins" | ForEach-Object { $_.Line }
$sta = Join-Path $out "PADD.sta.summary"
Select-String -Path $sta -Pattern "^(Type|Slack|TNS)" | ForEach-Object { $_.Line }
if (Select-String -Path $sta -Pattern "^Slack\s*:\s*-" -Quiet) {
    Write-Host "Timing non rispettato (slack negativo): vedi output_files\PADD.sta.summary"
    exit 1
}
Write-Host (Join-Path $out "PADD.rbf")
