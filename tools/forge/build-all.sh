#!/bin/sh
# Dentro l'immagine paddws-build (tools/forge/Dockerfile), con i sorgenti di un commit in /src e i
# pacchetti in /out: gli stessi controlli e gli stessi pacchetti delle GitHub Action, tranne il
# core MiSTer (Quartus ha il suo container: tools/forge/build.sh).
#   NOCHECK=1     senza i controlli
#   CHECKONLY=1   solo i controlli
#   PADD77=1      i pacchetti di PADD 77 (feature padd77, eseguibile padd77) invece di quelli di PADD;
#                 ai controlli si aggiungono clippy e test con la feature
# Le righe "== ..." sono le fasi: tools/forge/status.sh le mostra mentre il container lavora.
set -e
cd /src
version=$(sed -n 's/^version = "\(.*\)"/\1/p' rust/Cargo.toml | head -1 | tr -d '\r')
step() { echo; echo "== $*"; }
licenses="LICENSE THIRD_PARTY.md assets/fonts/OFL-PressStart2P.txt"

# nome dei pacchetti: padd-VERSIONE-..., con PADD77=1 padd77-VERSIONE-...
game=padd
[ -n "$PADD77" ] && game=padd77

# cartella $game-$version-$1 in /tmp/pkg con i file indicati dopo
stage() {
    dir=/tmp/pkg/$game-$version-$1
    rm -rf "$dir" && mkdir -p "$dir"
    shift
    cp -r "$@" "$dir/"
}
zipdir() { (cd /tmp/pkg && zip -qr -X "/out/$1.zip" "$1"); echo "  /out/$1.zip"; }
tardir() { (cd /tmp/pkg && tar czf "/out/$1.tar.gz" "$1"); echo "  /out/$1.tar.gz"; }

# la glibc più recente chiesta dall'eseguibile: al massimo quella di Raspberry Pi OS Bookworm
glibc() {
    need=$($1 -T "$2" | grep -o 'GLIBC_[0-9.]*' | sort -uV | tail -1)
    echo "  glibc richiesta: $need"
    [ "$(printf '%s\n' "$need" GLIBC_2.36 | sort -V | tail -1)" = GLIBC_2.36 ]
}

if [ -z "$CHECKONLY" ] && [ -z "$PADD77" ]; then
    # per primo, prima che i test lascino __pycache__ nei sorgenti: gli stessi file della CI
    step "pacchetto Python"
    # la cartella python/ intera, come nel repository: il pacchetto trova asset e configurazione due
    # cartelle sopra di sé
    stage python python assets deploy padd_config.json README.md README.en.md \
        CHANGELOG.md LICENSE THIRD_PARTY.md
    zipdir "padd-$version-python"
fi

if [ -z "$NOCHECK" ]; then
    step "controlli Rust: clippy e test"
    cd rust
    cargo clippy --all-targets --release -q -- -D warnings
    cargo clippy --release -q -p paddws --target wasm32-unknown-unknown -- -D warnings
    # Raspberry Pi a 32 bit (Pi 2 v1.1): usize e puntatori a 32 bit
    PKG_CONFIG_ALLOW_CROSS=1 PKG_CONFIG_PATH=/usr/lib/arm-linux-gnueabihf/pkgconfig \
        cargo clippy --release -q -p paddws --target armv7-unknown-linux-gnueabihf -- -D warnings
    cargo test --release -q > /tmp/test.log 2>&1 || { cat /tmp/test.log; exit 1; }
    grep -E "test result" /tmp/test.log | awk '{ p += $4; f += $6 } END { print "  test: " p " passati, " f " falliti" }'
    if [ -n "$PADD77" ]; then
        # PADD 77: lo stesso gioco con la feature padd77
        cargo clippy --all-targets --release -q -p paddws --features padd77 -- -D warnings
        cargo clippy --release -q -p paddws --features padd77 --target wasm32-unknown-unknown -- -D warnings
        PKG_CONFIG_ALLOW_CROSS=1 PKG_CONFIG_PATH=/usr/lib/arm-linux-gnueabihf/pkgconfig             cargo clippy --release -q -p paddws --features padd77 --target armv7-unknown-linux-gnueabihf -- -D warnings
        cargo test --release -q -p paddws --features padd77 > /tmp/test77.log 2>&1 || { cat /tmp/test77.log; exit 1; }
        grep -E "test result" /tmp/test77.log | awk '{ p += $4; f += $6 } END { print "  test PADD 77: " p " passati, " f " falliti" }'
    fi
    cd ..

    step "controlli C64: banco di prova contro il core Rust (PAL e NTSC, campo di oggi e girato)"
    gens="c64/gen/params.inc c64/gen/ntsc/params.inc c64/gen/rotated/params.inc c64/gen/rotated/ntsc/params.inc"
    # shellcheck disable=SC2086
    before=$(md5sum $gens)
    (cd rust && cargo run --release -q -p paddws-c64 -- params --check > /dev/null)
    # shellcheck disable=SC2086
    [ "$(md5sum $gens)" = "$before" ] || { echo "i params.inc di c64/gen non sono aggiornati"; exit 1; }
    for rot in "" --rotated; do
        sh c64/build.sh $rot
        sh c64/build.sh $rot --ntsc
        for tv in "" --ntsc; do
            for c in math game sid ui frames; do
                # shellcheck disable=SC2086
                (cd rust && cargo run --release -q -p paddws-c64 -- $rot $tv $c) > /tmp/c64.log 2>&1 || { cat /tmp/c64.log; exit 1; }
                echo "  ${rot:+girato }${tv:+NTSC }$c: $(tail -1 /tmp/c64.log)"
            done
        done
    done

    step "controlli MiSTer: tracce contro il core Rust"
    bash mister/sim/run.sh > /tmp/traces.log 2>&1 || { tail -30 /tmp/traces.log; exit 1; }
    echo "  $(grep -c '^PASS' /tmp/traces.log) prove del firmware identiche al core Rust"
    # firmware RISC-V ricompilato qui: se i byte non sono quelli in mister/rtl/gen lo si dice e basta
    # (l'impronta dei sorgenti l'ha già controllata run.sh, le tracce l'immagine nel repository)
    cp -r mister/rtl/gen /tmp/fwgen
    python3 tools/gen_mister_fw.py > /dev/null
    if diff -q /tmp/fwgen mister/rtl/gen > /dev/null; then echo "  firmware ricompilato: identico"
    else echo "  attenzione: il firmware ricompilato su Linux ha byte diversi da mister/rtl/gen"; cp /tmp/fwgen/* mister/rtl/gen/; fi

    step "controlli Python: pytest"
    (cd python && python3 -m pytest -q -p no:cacheprovider tests 2>&1 | tail -1)
fi
[ -n "$CHECKONLY" ] && exit 0

if [ -n "$PADD77" ]; then
    # PADD 77: eseguibile padd77 (feature padd77) con padd77_config.json; niente C64 (non c'è) e
    # niente pacchetto Python (la versione Python è solo PADD)
    feat="-p paddws --features padd77 --bin padd77"
    step "PADD 77 Windows x86_64 (MinGW)"
    # shellcheck disable=SC2086
    (cd rust && cargo build --release -q $feat --target x86_64-pc-windows-gnu)
    stage windows-x86_64 rust/target/x86_64-pc-windows-gnu/release/padd77.exe padd77_config.json $licenses
    zipdir "padd77-$version-windows-x86_64"

    step "PADD 77 Linux x86_64"
    # shellcheck disable=SC2086
    (cd rust && cargo build --release -q $feat)
    glibc objdump rust/target/release/padd77
    stage linux-x86_64 rust/target/release/padd77 padd77_config.json $licenses
    tardir "padd77-$version-linux-x86_64"

    step "PADD 77 Linux aarch64 (compilazione incrociata)"
    # shellcheck disable=SC2086
    (cd rust && PKG_CONFIG_ALLOW_CROSS=1 PKG_CONFIG_PATH=/usr/lib/aarch64-linux-gnu/pkgconfig         cargo build --release -q $feat --target aarch64-unknown-linux-gnu)
    glibc aarch64-linux-gnu-objdump rust/target/aarch64-unknown-linux-gnu/release/padd77
    stage linux-aarch64 rust/target/aarch64-unknown-linux-gnu/release/padd77 padd77_config.json $licenses
    tardir "padd77-$version-linux-aarch64"

    step "PADD 77 Linux armv7 (compilazione incrociata, Raspberry Pi OS a 32 bit)"
    # shellcheck disable=SC2086
    (cd rust && PKG_CONFIG_ALLOW_CROSS=1 PKG_CONFIG_PATH=/usr/lib/arm-linux-gnueabihf/pkgconfig         cargo build --release -q $feat --target armv7-unknown-linux-gnueabihf)
    glibc arm-linux-gnueabihf-objdump rust/target/armv7-unknown-linux-gnueabihf/release/padd77
    stage linux-armv7 rust/target/armv7-unknown-linux-gnueabihf/release/padd77 padd77_config.json $licenses
    tardir "padd77-$version-linux-armv7"

    step "PADD 77 web"
    CI=1 pwsh -NoProfile -File tools/build-web.ps1 -Padd77 > /tmp/web.log 2>&1 || { tail -20 /tmp/web.log; exit 1; }
    stage web rust/target/web77/. $licenses
    zipdir "padd77-$version-web"
    exit 0
fi

step "Windows x86_64 (MinGW)"
(cd rust && cargo build --release -q -p paddws --target x86_64-pc-windows-gnu)
stage windows-x86_64 rust/target/x86_64-pc-windows-gnu/release/padd.exe padd_config.json $licenses
zipdir "padd-$version-windows-x86_64"

step "Linux x86_64"
(cd rust && cargo build --release -q -p paddws)
glibc objdump rust/target/release/padd
stage linux-x86_64 rust/target/release/padd padd_config.json $licenses
tardir "padd-$version-linux-x86_64"

step "Linux aarch64 (compilazione incrociata)"
(cd rust && PKG_CONFIG_ALLOW_CROSS=1 PKG_CONFIG_PATH=/usr/lib/aarch64-linux-gnu/pkgconfig \
    cargo build --release -q -p paddws --target aarch64-unknown-linux-gnu)
glibc aarch64-linux-gnu-objdump rust/target/aarch64-unknown-linux-gnu/release/padd
stage linux-aarch64 rust/target/aarch64-unknown-linux-gnu/release/padd padd_config.json $licenses
tardir "padd-$version-linux-aarch64"

step "Linux armv7 (compilazione incrociata, Raspberry Pi OS a 32 bit)"
(cd rust && PKG_CONFIG_ALLOW_CROSS=1 PKG_CONFIG_PATH=/usr/lib/arm-linux-gnueabihf/pkgconfig \
    cargo build --release -q -p paddws --target armv7-unknown-linux-gnueabihf)
glibc arm-linux-gnueabihf-objdump rust/target/armv7-unknown-linux-gnueabihf/release/padd
stage linux-armv7 rust/target/armv7-unknown-linux-gnueabihf/release/padd padd_config.json $licenses
tardir "padd-$version-linux-armv7"

# PADD 77 per l'immagine del Deck, che li ha tutti e due (scelta all'avvio): in /out/deck, non
# tra i pacchetti di PADD (PADD 77 non si pubblica con PADD)
step "PADD 77 Linux armv7 per il Deck"
(cd rust && PKG_CONFIG_ALLOW_CROSS=1 PKG_CONFIG_PATH=/usr/lib/arm-linux-gnueabihf/pkgconfig \
    cargo build --release -q -p paddws --features padd77 --bin padd77 --target armv7-unknown-linux-gnueabihf)
glibc arm-linux-gnueabihf-objdump rust/target/armv7-unknown-linux-gnueabihf/release/padd77
game=padd77
stage linux-armv7 rust/target/armv7-unknown-linux-gnueabihf/release/padd77 padd77_config.json $licenses
game=padd
mkdir -p /out/deck
(cd /tmp/pkg && tar czf /out/deck/padd77-linux-armv7.tar.gz "padd77-$version-linux-armv7")
echo "  /out/deck/padd77-linux-armv7.tar.gz"

step "web"
CI=1 pwsh -NoProfile -File tools/build-web.ps1 > /tmp/web.log 2>&1 || { tail -20 /tmp/web.log; exit 1; }
stage web rust/target/web/. $licenses
zipdir "padd-$version-web"

step "C64"
sh c64/build.sh
sh c64/build.sh --ntsc
sh c64/build.sh --rotated
sh c64/build.sh --rotated --ntsc
cp c64/build/paddws.crt /tmp/padd-horizontal-pal.crt
cp c64/build/ntsc/paddws.crt /tmp/padd-horizontal-ntsc.crt
cp c64/build/rotated/paddws.crt /tmp/padd-vertical-pal.crt
cp c64/build/rotated/ntsc/paddws.crt /tmp/padd-vertical-ntsc.crt
# il C64 scrive con il font della ROM della macchina: nessun font di terzi nella cartuccia; due
# cartucce (campo di oggi, horizontal, e girato, vertical), PAL e NTSC
stage c64 /tmp/padd-horizontal-pal.crt /tmp/padd-horizontal-ntsc.crt /tmp/padd-vertical-pal.crt /tmp/padd-vertical-ntsc.crt LICENSE THIRD_PARTY.md
zipdir "padd-$version-c64"
