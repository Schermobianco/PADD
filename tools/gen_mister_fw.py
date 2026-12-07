"""Compila il firmware RISC-V del core MiSTer (rust/mister-fw) e scrive l'immagine della ROM.

Uscite in mister/rtl/gen/ (vanno nel repository, così la sintesi non richiede Rust):
  padd_fw.rom    codice e costanti (la ROM del firmware, dall'indirizzo 0), lungo esattamente
                 ROM_BYTES (il resto a zero): il .mra lo carica nella DDR3 prima di padd_gfx.rom,
                 che quindi comincia sempre allo stesso posto (rtl/gfx_ddr.v). Il processore lo legge
                 attraverso la cache L2 di rtl/rom_cache.v; .bss e stack stanno nella BRAM di
                 rtl/pong_logic_rv.v (RAM_BYTES), subito dopo la ROM negli indirizzi
  pong_fw.vh     dimensioni (ROM, RAM, immagine, .bss) e impronta dei sorgenti

L'impronta è uno SHA-256 dei sorgenti che entrano nel firmware (rust/core, rust/mister-fw tranne il
banco di prova, il profilo del workspace senza la versione), con i fine riga normalizzati: non
dipende dal sistema né dalla versione del gioco, mentre i byte compilati potrebbero cambiare con il
percorso o con la versione (simboli). `--check` controlla solo l'impronta: dice se i file generati
sono rimasti indietro rispetto ai sorgenti. Che l'immagine sia giusta lo dice paddws-fw-sim, che la
esegue contro le tracce (mister/sim/run.ps1 e run.sh).

Con `--theme padd77` (tools/mister_theme.py) il firmware del core PADD77: feature cargo padd77 (le
schermate con rust/mister-ui/src/assets77.rs) e uscite in mister/rtl/gen77/.

Uso:
    python tools/gen_mister_fw.py [--theme padd77]           compila (cargo, target riscv32im-unknown-none-elf) e scrive
    python tools/gen_mister_fw.py --check   esce con 1 se i file generati non corrispondono ai sorgenti

Richiede la toolchain Rust con il target riscv32im-unknown-none-elf (portable: tools/rust-env.ps1).
"""

from __future__ import annotations

import hashlib
import re
import struct
import subprocess
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import mister_theme as theme  # noqa: E402

ROOT = Path(__file__).resolve().parent.parent
RUST = ROOT / "rust"
FW = RUST / "mister-fw"
UI = RUST / "mister-ui"
OUT = theme.GEN
# gli assets dell'altro tema non entrano nel firmware
OTHER_ASSETS = UI / "src" / ("assets.rs" if theme.P77 else "assets77.rs")
TARGET = "riscv32im-unknown-none-elf"
ELF = RUST / "target" / TARGET / "fw" / "paddws-mister-fw"

ROM_BYTES = 512 * 1024
RAM_BYTES = 32 * 1024
RAM_BASE = ROM_BYTES
# spazio minimo per lo stack sopra .bss: il picco misurato da paddws-fw-sim (7,7 KB per la logica,
# 8,8 KB per le schermate di rust/mister-ui con `--ui`, nella 4.8) con un margine
STACK_MIN = 16 * 1024


def source_files() -> list[Path]:
    files = [RUST / "Cargo.toml"]
    files += sorted((RUST / "core").rglob("*.rs")) + [RUST / "core" / "Cargo.toml"]
    files += [FW / "Cargo.toml", FW / "build.rs", FW / "link.x"]
    files += sorted(p for p in (FW / "src").rglob("*.rs") if "bin" not in p.relative_to(FW / "src").parts)
    # schermate dello schermo a oggetti (rust/mister-ui), senza il banco di prova
    files += [UI / "Cargo.toml"]
    files += sorted(p for p in (UI / "src").rglob("*.rs")
                    if "bin" not in p.relative_to(UI / "src").parts and p != OTHER_ASSETS)
    return files


def fingerprint() -> str:
    h = hashlib.sha256()
    for p in source_files():
        text = p.read_bytes().replace(b"\r\n", b"\n")
        if p == RUST / "Cargo.toml":
            # la versione del workspace cambia a ogni release ma non il firmware
            text = re.sub(rb'(?m)^version = "[^"]*"\n', b"", text)
        h.update(p.relative_to(ROOT).as_posix().encode() + b"\0" + text + b"\0")
    return h.hexdigest()[:16]


def check_ram_size() -> None:
    """ROM e RAM devono avere le stesse dimensioni nello script del linker e nella mappa dei registri."""
    link = (FW / "link.x").read_text(encoding="utf-8")
    for name, origin, size in (("ROM", 0, ROM_BYTES), ("RAM", RAM_BASE, RAM_BYTES)):
        m = re.search(name + r"\s*:\s*ORIGIN\s*=\s*(0x[0-9A-Fa-f]+),\s*LENGTH\s*=\s*(\d+)K", link)
        if not m or int(m.group(1), 16) != origin or int(m.group(2)) * 1024 != size:
            sys.exit(f"link.x: {name} deve partire da {origin:#x} ed essere di {size // 1024}K")
    mp = (FW / "src" / "map.rs").read_text(encoding="utf-8")
    for name, size in (("ROM_SIZE", ROM_BYTES), ("RAM_SIZE", RAM_BYTES)):
        m = re.search(name + r": u32 = (\d+) \* 1024", mp)
        if not m or int(m.group(1)) * 1024 != size:
            sys.exit(f"map.rs: {name} deve essere {size // 1024} * 1024")


def build() -> None:
    subprocess.run(
        ["cargo", "build", "-q", "--profile", "fw", "-p", "paddws-mister-fw", "--bin", "paddws-mister-fw",
         "--target", TARGET] + (["--features", "padd77"] if theme.P77 else []),
        cwd=RUST, check=True,
    )


def read_elf(path: Path) -> tuple[bytes, int]:
    """Immagine dei segmenti caricabili (da 0) e fine di .bss (simbolo __bss_end)."""
    b = path.read_bytes()
    if b[:4] != b"\x7fELF" or b[4] != 1 or struct.unpack_from("<H", b, 0x12)[0] != 0xF3:
        sys.exit(f"{path}: non è un ELF32 RISC-V")
    phoff, shoff = struct.unpack_from("<II", b, 0x1C)
    phentsize, phnum, shentsize, shnum, shstrndx = struct.unpack_from("<HHHHH", b, 0x2A)
    image = bytearray()
    for i in range(phnum):
        p_type, off, vaddr, _, filesz, memsz, _, _ = struct.unpack_from("<8I", b, phoff + i * phentsize)
        if p_type != 1 or filesz == 0:
            continue
        end = vaddr + filesz
        if len(image) < end:
            image.extend(bytes(end - len(image)))
        image[vaddr:end] = b[off:off + filesz]
    # tabella dei simboli: __bss_end
    sections = [struct.unpack_from("<10I", b, shoff + i * shentsize) for i in range(shnum)]
    bss_end = None
    for sh in sections:
        if sh[1] != 2:  # SHT_SYMTAB
            continue
        strtab = sections[sh[6]]
        for k in range(sh[5] // 16):
            name_off, value = struct.unpack_from("<II", b, sh[4] + k * 16)
            start = strtab[4] + name_off
            name = b[start:b.index(b"\0", start)]
            if name == b"__bss_end":
                bss_end = value
    if bss_end is None:
        sys.exit(f"{path}: manca il simbolo __bss_end")
    while len(image) % 4:
        image.append(0)
    return bytes(image), bss_end


def header(image: bytes, bss_end: int, fp: str) -> str:
    return (
        "// Generato da tools/gen_mister_fw.py: non modificare a mano.\n"
        f"// Firmware RISC-V (rust/mister-fw), impronta dei sorgenti {fp}\n"
        f"localparam integer FW_ROM_BYTES = {ROM_BYTES};   // ROM nella DDR3 (padd_fw.rom): codice e costanti\n"
        f"localparam integer FW_RAM_BYTES = {RAM_BYTES};   // BRAM: .bss e stack, dall'indirizzo FW_ROM_BYTES\n"
        f"localparam integer FW_IMAGE_BYTES = {len(image)};   // byte usati di padd_fw.rom\n"
        f"localparam integer FW_BSS_END = {bss_end};   // fine di .bss: sopra c'è lo stack\n"
    )


def main() -> None:
    check = "--check" in sys.argv[1:]
    check_ram_size()
    fp = fingerprint()
    if check:
        vh = OUT / "pong_fw.vh"
        have = vh.read_text(encoding="utf-8") if vh.exists() else ""
        if f"impronta dei sorgenti {fp}" not in have:
            print(f"{OUT.relative_to(ROOT).as_posix()}/padd_fw.rom non aggiornato: python tools/gen_mister_fw.py"
                  + (" --theme padd77" if theme.P77 else ""))
            sys.exit(1)
        print(f"firmware aggiornato (impronta {fp})")
        return
    build()
    image, bss_end = read_elf(ELF)
    if len(image) > ROM_BYTES:
        sys.exit(f"firmware troppo grande: {len(image)} byte di codice e costanti, la ROM ne ha {ROM_BYTES}")
    ram_end = RAM_BASE + RAM_BYTES
    if not RAM_BASE <= bss_end <= ram_end or ram_end - bss_end < STACK_MIN:
        sys.exit(f".bss fino a {bss_end:#x}, restano {ram_end - bss_end} byte per lo stack (ne servono {STACK_MIN})")
    OUT.mkdir(parents=True, exist_ok=True)
    (OUT / "padd_fw.rom").write_bytes(image + bytes(ROM_BYTES - len(image)))
    (OUT / "pong_fw.vh").write_text(header(image, bss_end, fp), encoding="utf-8", newline="\n")
    for old in OUT.glob("pong_fw_b?.hex"):
        old.unlink()   # immagine della BRAM di prima della 4.8
    print(f"firmware: {len(image)} byte di codice e costanti su {ROM_BYTES}, .bss {bss_end - RAM_BASE} byte, "
          f"stack {ram_end - bss_end} byte; impronta {fp}")


if __name__ == "__main__":
    main()
