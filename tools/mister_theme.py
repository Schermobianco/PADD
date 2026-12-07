"""Tema dei generatori del core MiSTer: PADD (senza opzioni) o PADD 77 (`--theme padd77`).

Con `--theme padd77` sulla riga di comando (anche `--theme=padd77`) i generatori leggono le grafiche
di PADD 77 e scrivono uscite separate, così il core PADD non cambia:
  - grafiche: un file in assets/padd77/<percorso> prende il posto di assets/<percorso> (come la
    feature padd77 del gioco, rust/game/build.rs); se in assets/padd77 non c'è, resta quello di PADD;
  - file generati per l'RTL: mister/rtl/gen77/ al posto di mister/rtl/gen/ (il progetto Quartus
    PADD77.qsf e il simulatore dei frame cercano prima lì, poi in gen/: in gen77 ci sono solo i file
    che cambiano);
  - assets del firmware: rust/mister-ui/src/assets77.rs al posto di assets.rs (feature padd77 del
    crate paddws-mister-ui).

L'opzione si toglie da sys.argv all'importazione, così gli argparse dei generatori non la vedono.
Senza l'opzione tutto è come prima: stessi percorsi, stessi file.
"""

from __future__ import annotations

import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent


def _take_theme(argv: list[str]) -> str:
    theme = "padd"
    for i, a in enumerate(list(argv)):
        if a == "--theme" and i + 1 < len(argv):
            theme = argv[i + 1]
            del argv[i:i + 2]
            break
        if a.startswith("--theme="):
            theme = a.split("=", 1)[1]
            del argv[i]
            break
    if theme not in ("padd", "padd77"):
        raise SystemExit(f"tema sconosciuto: {theme} (padd o padd77)")
    return theme


THEME = _take_theme(sys.argv)
P77 = THEME == "padd77"

# cartella dei file generati per l'RTL, e quella di PADD (per i file che il tema non cambia)
GEN = ROOT / "mister" / "rtl" / ("gen77" if P77 else "gen")
GEN_PADD = ROOT / "mister" / "rtl" / "gen"
# assets del firmware delle schermate
UI_ASSETS = ROOT / "rust" / "mister-ui" / "src" / ("assets77.rs" if P77 else "assets.rs")


def asset(rel: str | Path) -> Path:
    """Il file assets/<rel> del tema (in PADD 77 quello di assets/padd77 se c'è)."""
    if P77:
        p = ROOT / "assets" / "padd77" / rel
        if p.exists():
            return p
    return ROOT / "assets" / rel


def gen_in(name: str) -> Path:
    """Un file generato da leggere: quello del tema se c'è, se no quello di PADD (gen77 ha solo i file
    che cambiano)."""
    p = GEN / name
    return p if p.exists() else GEN_PADD / name
