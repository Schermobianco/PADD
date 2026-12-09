"""Percorsi e funzioni comuni dei generatori di PADD 77 (tools/padd77/port_*.py).

Le grafiche di partenza sono le prove approvate in local/padd77/ (fuori da git, solo sul PC di
sviluppo: copia ordinata di local/padd77-work); si può indicare un'altra cartella con la variabile
PADD77_SRC. I generatori scrivono in assets/padd77/, con gli stessi sottopercorsi di assets/: il
gioco compilato con la feature padd77 usa quei file al posto di quelli di PADD (rust/game/build.rs).
"""

from __future__ import annotations

import json
import os
from pathlib import Path

from PIL import Image, PngImagePlugin

ROOT = Path(__file__).resolve().parents[2]


def source_dir() -> Path:
    """Cartella delle grafiche approvate (local/padd77/ della copia principale del repository)."""
    env = os.environ.get("PADD77_SRC")
    if env:
        return Path(env)
    # nei worktree (C:\DEV\padd77-wt\...) local/padd77 non c'è: si usa quello della copia principale
    for base in (ROOT, Path(r"C:\DEV\PongWS")):
        if (base / "local" / "padd77").is_dir():
            return base / "local" / "padd77"
    raise SystemExit("local/padd77 non trovato: indicare la cartella con PADD77_SRC")


SRC = source_dir()
OUT = ROOT / "assets" / "padd77"


def write_json(path: Path, data: object) -> None:
    """JSON come quelli di assets/ (indentato di 2, a capo finale, UTF-8)."""
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(data, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")


def save_indexed(path: Path, im: Image.Image, text: dict[str, str] | None = None) -> None:
    """PNG a palette (modo P) così com'è, con gli indici invariati e i blocchi di testo `text`."""
    assert im.mode == "P", f"{path.name}: grafica a palette"
    path.parent.mkdir(parents=True, exist_ok=True)
    info = PngImagePlugin.PngInfo()
    for k, v in (text or {}).items():
        info.add_text(k, v)
    im.save(path, optimize=True, pnginfo=info)


def palette(im: Image.Image, n: int) -> list[list[int]]:
    """I primi `n` colori della tavolozza di un PNG a palette."""
    p = im.getpalette()
    return [list(p[i * 3:i * 3 + 3]) for i in range(n)]


def used(im: Image.Image) -> list[int]:
    return sorted(set(im.getdata()))


def rel(path: Path) -> str:
    return path.relative_to(ROOT).as_posix()
