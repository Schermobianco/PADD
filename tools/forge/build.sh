#!/bin/sh
# Release sulla macchina forge, dai sorgenti di un commit in ~/forge/src (li manda build_onforge.bat):
#   1. immagine paddws-build (tools/forge/Dockerfile), ricostruita solo quando cambia;
#   2. controlli e pacchetti nel container forge-build (tools/forge/build-all.sh);
#   3. core MiSTer: sintesi con Quartus (mister/synth.sh, container quartus-synth) e zip della SD;
#   4. immagine della SD del Deck, se c'è ~/forge/deck-cache (deploy/raspberry/deck/build-image.sh).
# I pacchetti vanno in ~/forge/out, con BUILD.txt (versione, commit, esito) per lo stato della console.
#
#   sh build.sh [--no-check] [--check-only] [--no-mister] [--synth] [--padd77]
# --synth: con --check-only anche la sintesi del core MiSTer, senza pacchetti (check_onforge.bat -Synth).
# --padd77: i pacchetti di PADD 77 (build-all.sh con PADD77=1) e il core MiSTer PADD77 (mister/synth.sh
# --padd77, file di mister/rtl/gen77), senza l'immagine del Deck.
set -e
src=$(cd "$(dirname "$0")/../.." && pwd)
out=$HOME/forge/out
nocheck= checkonly= nomister= synth= padd77=
for a in "$@"; do
    case "$a" in
        --no-check) nocheck=1 ;;
        --check-only) checkonly=1 ;;
        --no-mister) nomister=1 ;;
        --synth) synth=1 ;;
        --padd77) padd77=1 ;;
        *) echo "opzione sconosciuta: $a" >&2; exit 2 ;;
    esac
done
version=$(sed -n 's/^version = "\(.*\)"/\1/p' "$src/rust/Cargo.toml" | head -1 | tr -d '\r')
started=$(date +%s)
rm -rf "$out" && mkdir -p "$out"
result() { printf 'versione=%s\n%s\nesito=%s\ninizio=%s\nfine=%s\n' "$version" "$(cat "$src/.source" 2>/dev/null)" "$1" \
    "$started" "$(date +%s)" > "$out/BUILD.txt"; }
# i container lavorano come root: sorgenti e pacchetti tornano all'utente (non il volume di target)
fixown() {
    docker run --rm -v "$src:/src" -v "$out:/out" paddws-build \
        find /src /out -xdev -exec chown "$(id -u):$(id -g)" {} + 2>/dev/null || true
}
# build interrotta (Ctrl+C, connessione caduta, build fermata dal PC): un segnale non passa dal trap
# di EXIT, quindi lo si trasforma in un'uscita; i container non vanno avanti da soli (Quartus
# continuerebbe la sintesi) e i file non restano di root (la build dopo non cancellerebbe src)
stopall() { docker stop -t 2 forge-build quartus-synth > /dev/null 2>&1 || true; }
trap 'stopall; fixown; result fallita' EXIT
trap 'exit 1' HUP INT TERM

echo "== immagine paddws-build"
ctx=$(mktemp -d)
cp "$src/tools/forge/Dockerfile" "$src/python/requirements.txt" "$ctx/"
docker build -q -t paddws-build "$ctx" > /dev/null
rm -rf "$ctx"

# rustup e le crate stanno nell'immagine e nel volume forge-cargo; target nel volume forge-target,
# così la build dopo ricompila solo quello che è cambiato
docker run --rm --name forge-build -e NOCHECK=$nocheck -e CHECKONLY=$checkonly -e PADD77=$padd77 \
    -v "$src:/src" -v "$out:/out" -v forge-cargo:/usr/local/cargo/registry -v forge-target:/src/rust/target \
    paddws-build sh tools/forge/build-all.sh

# PADD 77: il core PADD77 (macro PADD77, file di mister/rtl/gen77, zip padd77.zip)
core=PADD gen=gen setname=padd
[ -n "$padd77" ] && core=PADD77 gen=gen77 setname=padd77
if [ -z "$nomister" ] && { [ -z "$checkonly" ] || [ -n "$synth" ]; }; then
    echo
    echo "== core MiSTer $core: sintesi con Quartus (circa 16 minuti)"
    sh "$src/mister/synth.sh" ${padd77:+--padd77} > "$HOME/forge/synth.log" 2>&1 || { tail -30 "$HOME/forge/synth.log"; exit 1; }
    grep -E "Logic utilization" "$HOME/forge/synth.log" | sed 's/^/  /'
    grep -E "^Total (RAM Blocks|DSP Blocks)" "$src/mister/output_files/$core.fit.summary" | sed 's/^/  /'
    LC_ALL=C awk -F: '/^Slack/ { v = $2 + 0; if (n == 0 || v < m) m = v; n++ } END { printf "  slack peggiore %.3f ns su %d controlli\n", m, n }' \
        "$src/mister/output_files/$core.sta.summary"
fi
if [ -z "$checkonly" ] && [ -z "$nomister" ]; then
    # le cartelle della SD come nella CI: _Arcade con il .mra, il .rbf datato e le licenze, e
    # games/mame/padd.zip con il firmware e la grafica della DDR3
    day=$(date +%Y%m%d)
    sd=$(mktemp -d)
    lic=$sd/_Arcade/cores/${core}_licenses
    mkdir -p "$lic"
    cp "$src/mister/output_files/$core.rbf" "$sd/_Arcade/cores/${core}_$day.rbf"
    cp "$src/mister/$core.mra" "$sd/_Arcade/"
    # firmware e grafica dei personaggi che il core tiene nella DDR3: il .mra li carica da games/mame/padd.zip
    mkdir -p "$sd/games/mame"
    docker run --rm -v "$src/mister/rtl/$gen:/g:ro" -v "$sd:/sd" -w /g paddws-build zip -qj -X "/sd/games/mame/$setname.zip" padd_fw.rom padd_gfx.rom
    cp "$src/mister/LICENSE" "$lic/LICENSE-GPL-2.0.txt"
    cp "$src/LICENSE" "$lic/LICENSE-GPL-3.0.txt"          # il firmware Rust dentro il core
    cp "$src/mister/rtl/sid/LICENSE-CERN-OHL-S-2.0.txt" "$src/THIRD_PARTY.md" "$src/assets/fonts/OFL-PressStart2P.txt" "$lic/"
    cp "$src/mister/rtl/vexriscv/LICENSE" "$lic/LICENSE-VexRiscv-MIT.txt"
    pkg=PADD_MiSTer_$day.zip
    [ -n "$padd77" ] && pkg=padd77-$version-mister.zip
    docker run --rm -v "$sd:/sd" -v "$out:/out" -w /sd paddws-build zip -qr -X "/out/$pkg" _Arcade games
    rm -rf "$sd"
    echo "  $out/$pkg"
fi
# immagine della SD del Deck (deploy/raspberry/deck) dal pacchetto linux-armv7 appena fatto, con
# PADD 77 (out/deck, da build-all.sh) e la scelta del gioco all'avvio. La
# Lite, Mesa senza LLVM e il kernel del Deck si preparano una volta in ~/forge/deck-cache
# (lite.img, mesa.tar, kernel.tar): senza la cartella l'immagine si salta
deck=$HOME/forge/deck-cache
if [ -z "$checkonly" ] && [ -z "$padd77" ] && [ -f "$deck/lite.img" ]; then
    echo
    echo "== immagine della SD del Deck (circa 10 minuti)"
    img=$out/padd-$version-deck-pi2.img
    set -- "$deck/lite.img" "$out/padd-$version-linux-armv7.tar.gz" "$img"
    if [ -f "$deck/mesa.tar" ]; then set -- "$@" "$deck/mesa.tar"; else set -- "$@" -; fi
    [ -f "$deck/kernel.tar" ] && set -- "$@" "$deck/kernel.tar"
    sudo GAME77="$out/deck/padd77-linux-armv7.tar.gz" bash "$src/deploy/raspberry/deck/build-image.sh" "$@" \
        > "$HOME/forge/deck.log" 2>&1 ||
        { tail -30 "$HOME/forge/deck.log"; exit 1; }
    grep -E '^pronta' "$HOME/forge/deck.log" | sed 's/^/  /'
    rm -f "$img"
elif [ -z "$checkonly" ] && [ -z "$padd77" ]; then
    echo
    echo "== immagine del Deck saltata: manca $deck/lite.img"
fi
trap - EXIT
fixown
# PADD 77 per il Deck (build-all.sh): serviva solo all'immagine; i file sono del container fino a fixown
rm -rf "$out/deck"
result riuscita
echo
echo "== fatto in $(( ($(date +%s) - started) / 60 )) minuti"
ls -l "$out" | tail -n +2 | awk '{ printf "  %-45s %10d\n", $NF, $5 }'
