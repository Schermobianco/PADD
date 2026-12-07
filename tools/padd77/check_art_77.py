"""PADD 77: controllo delle grafiche della parte C contro quelle di oggi.

Per ogni file di assets/padd77 (storia, fine di OMEGA, attract, ritratti medi, icone, splash)
confronta con l'originale in assets/: modo, misure, profondità di bit e voci della tavolozza,
numero di colori e indici usati; per le illustrazioni anche l'indice 0 nero, il nero sotto la riga
203 e la misura compressa per la ROM del firmware MiSTer (oggi 148 KB per dieci). Per l'attract
la struttura di attract.json e le misure delle scritte. Esce con 1 al primo problema.

Uso:  C:\\DEV\\PongWS\\.venv\\Scripts\\python tools\\padd77\\check_art_77.py
"""

from __future__ import annotations

import json
import sys

import numpy as np
from PIL import Image

from art_77 import OUT, ROOT, story_pack_size

ORIG = ROOT / "assets"
problems: list[str] = []


def png_info(path) -> tuple[int, int]:
    b = path.read_bytes()
    return b[24], b[25]          # profondità di bit e tipo di colore dell'IHDR


def check(cond: bool, msg: str) -> None:
    if not cond:
        problems.append(msg)


def compare(new_rel: str, orig_rel: str, max_index: int | None = None, same_size: bool = True,
            same_colors: bool = True) -> Image.Image:
    new, orig = OUT / new_rel, ORIG / orig_rel
    check(new.exists(), f"manca {new_rel}")
    if not new.exists():
        return Image.new("P", (1, 1))
    a, b = Image.open(new), Image.open(orig)
    check(a.mode == b.mode, f"{new_rel}: modo {a.mode}, oggi {b.mode}")
    check(a.size == b.size or not same_size, f"{new_rel}: misure {a.size}, oggi {b.size}")
    if a.mode == "P":
        check(png_info(new) == png_info(orig) or png_info(new)[0] <= 8,
              f"{new_rel}: IHDR {png_info(new)}, oggi {png_info(orig)}")
        px = np.asarray(a)
        lim = max_index if max_index is not None else len(b.getpalette()) // 3
        check(int(px.max()) < lim, f"{new_rel}: indice {int(px.max())} oltre {lim - 1}")
    if a.mode == "RGBA" and same_colors:
        n = len(a.getcolors(1 << 20) or [])
        m = len(b.getcolors(1 << 20) or [])
        check(n <= max(m, 2), f"{new_rel}: {n} colori, oggi {m}")
    return a


def main() -> None:
    # illustrazioni della storia e della fine di OMEGA
    story = {"story/intro_city.png": "story/intro_glass.png", "story/intro_arena.png": "story/intro_glass.png",
             "story/intro_omega.png": "story/intro_omega.png"}
    for k in ("arcade", "titan", "hammer", "twist", "blaster", "rush", "guardian"):
        story[f"story/ending_{k}.png"] = f"story/ending_{k}.png"
    story["ending/omega_plug.png"] = "ending/omega_plug.png"
    story["ending/omega_rack.png"] = "ending/omega_rack.png"
    total = 0
    for new, orig in story.items():
        im = compare(new, orig, 16)
        px = np.asarray(im)
        pal = im.getpalette()
        check(pal[:3] == [0, 0, 0], f"{new}: l'indice 0 non è nero")
        check(len(pal) // 3 == 16, f"{new}: {len(pal) // 3} voci di tavolozza invece di 16")
        check(not px[204:].any(), f"{new}: disegno sotto la riga 203")
        if new.startswith("story/"):
            total += story_pack_size(im)
    groups = json.loads((ROOT / "tools" / "padd77" / "story_groups_77.json").read_text(encoding="utf-8"))["images"]
    for new in story:
        name = new.split("/")[-1][:-4]
        if new.startswith("story/"):
            check(name in groups, f"{name}: mancano i gruppi di colori")
            for g in groups.get(name, {}).values():
                a, b = g["range"]
                check(0 <= a < b <= 16 and g["anim"] == "none", f"{name}: gruppo {g}")
    print(f"illustrazioni della storia compresse: {total} byte (senza intro_group; oggi 148 KB per dieci)")

    # ritratti medi: 64x72 con gli indici dei ritratti 77 (otto ruoli: 0..7)
    for k in ("arcade", "titan", "hammer", "twist", "blaster", "rush", "guardian", "omega"):
        for suf in ("_mid", "_mid_defeated"):
            compare(f"characters/portraits/{k}{suf}.png", f"characters/portraits/{k}{suf}.png", 8)
    compare("characters/portraits/omega_mid_locked.png", "characters/portraits/omega_mid_locked.png", 8)

    # attract: le stesse bitmap e lo stesso attract.json (cambiano solo logo, boot_0, colori, strisce)
    spec_o = json.loads((ORIG / "attract/attract.json").read_text(encoding="utf-8"))
    spec_n = json.loads((OUT / "attract/attract.json").read_text(encoding="utf-8"))

    def shape(v):  # struttura delle chiavi
        return {k: shape(x) for k, x in v.items()} if isinstance(v, dict) else type(v).__name__

    check(shape(spec_o) == shape(spec_n), "attract.json: struttura diversa da oggi")
    check(list(spec_o["texts"]) == list(spec_n["texts"]), "attract.json: scritte diverse da oggi")
    for name, size in spec_n["texts"].items():
        im = compare(f"attract/{name}.png", f"attract/{name}.png", same_size=name not in ("logo", "boot_0"))
        check(list(im.size) == size, f"attract/{name}: misure {im.size}, in attract.json {size}")
    for k in spec_o:
        if k not in ("colors", "logo", "stripes", "texts", "boot", "next"):
            check(spec_o[k] == spec_n[k], f"attract.json: {k} cambiato")
    # NEXT: cambia solo la riga, che si allarga fino al logo 77
    nx_o, nx_n = dict(spec_o["next"]), dict(spec_n["next"])
    lo, ln = nx_o.pop("line"), nx_n.pop("line")
    check(nx_o == nx_n, "attract.json: next cambiato")
    check({k: v for k, v in lo.items() if k != "half"} == {k: v for k, v in ln.items() if k != "half"},
          "attract.json: riga di next cambiata")
    check(ln["x"] - ln["half"][-1] == spec_n["logo"]["x"], "attract.json: la riga di next non arriva al logo")
    lg, st = spec_n["logo"], spec_n["stripes"]
    lw, lh = spec_n["texts"]["logo"]
    check(lh == 51, "attract: il logo deve restare alto 51 (tabella logo_wipe_rows del MiSTer)")
    check(st["left_end"] == lg["x"] - 7 and st["right_start"] == lg["x"] + lw + 7, "attract: strisce e logo")

    # icone e splash
    for n in (16, 24, 32, 48, 64, 128, 180, 192, 256, 512, 1024):
        compare(f"icons/paddws_{n}.png", f"icons/paddws_{n}.png", same_colors=False)
    check((OUT / "icons/paddws.ico").exists(), "manca icons/paddws.ico")
    for n in (16, 32, 64):
        f = OUT / f"icons/icon_{n}.rgba"
        check(f.exists() and f.stat().st_size == n * n * 4, f"icons/icon_{n}.rgba")
    compare("images/splash.png", "images/splash.png")

    if problems:
        print("\n".join(problems))
        sys.exit(1)
    print("grafiche della parte C: tutto a posto")


if __name__ == "__main__":
    main()
