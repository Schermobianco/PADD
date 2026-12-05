#!/usr/bin/env python3
"""Temi degli sfondi animati del C64 per il motore (c64/src/bgeng.s): geometria e dati.

Uso (dalla radice del repository, con il Python di .venv; lo chiama c64/build.ps1 nelle build
con -Define BACKDROPS):

    python tools/gen_c64_bgtheme.py OUTDIR

Legge c64/gen/backdrops/<tema>.json (tools/gen_c64_backdrops.py) per ogni tema che ha il suo codice
in c64/src/bg/<tema>.s, e scrive in OUTDIR:

- bgthemes.s: BG_THEMES (un bit per tipo con tema) e, per tipo, lo .scope bgk<tipo> con i
  segmenti BGB<tipo> (blocco in RAM), BGR<tipo> (ROM) e BGI<tipo> (ROM, i blocchi delle immagini
  dopo le BG_IMGUSED del tema: suoi dati), la geometria, il motore e il tema;
- <tema>.inc: la geometria delle fasce (costanti BG_*, comuni a tutti i temi) e i dati del tema
  (per ARCADE le costanti BGA_*).

Le scene sono a 3 celle (json con "format": 2): la geometria, i valori iniziali e il codice dei
gestori delle fasce li scrive gen2 (vedi il commento sopra HW2; contratto in
.claude/notes/c64-sfondi.md, "Contratto a 3 celle").
"""

from __future__ import annotations

import json
import os
import random
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SCENES = ROOT / "c64" / "gen" / "backdrops"
THEME_SRC = ROOT / "c64" / "src" / "bg"
# solo prove: una cartella con temi (<tema>.s, e se c'è <tema>.json) che valgono al posto di quelli
# del repository (per esempio un TITAN di prova prima del tema vero)
TEST_DIR = Path(os.environ["PADDWS_BG_TEST"]) if os.environ.get("PADDWS_BG_TEST") else None


def theme_src(theme: str) -> Path:
    """Il sorgente del tema: quello di prova (PADDWS_BG_TEST) se c'è, se no quello del repository."""
    if TEST_DIR is not None and (TEST_DIR / f"{theme}.s").exists():
        return TEST_DIR / f"{theme}.s"
    return THEME_SRC / f"{theme}.s"


def scene_json(theme: str) -> Path:
    """Il json del tema (anche questo di prova, se c'è)."""
    if TEST_DIR is not None and (TEST_DIR / f"{theme}.json").exists():
        return TEST_DIR / f"{theme}.json"
    return SCENES / f"{theme}.json"
THEMES = ["arcade", "titan", "hammer", "twist", "blaster", "rush", "guardian", "omega"]
# Tema di un tipo che non ha ancora il suo (c64/src/bg/<tema>.s con il json): per ora ARCADE per
# tutti; None = tema vuoto, cioè niente sfondo contro quel tipo (il suo bit di BG_THEMES a 0)
FALLBACK: str | None = "arcade"
MAXB = 8
# fascia a contatto: la prima riga delle immagini uguali sopra e sotto (CONTACT_ROWS di
# tools/gen_c64_backdrops.py, che disegna il TITAN su quelle righe)
CONTACT_ROW = min(int(r) for r in re.search(r"^CONTACT_ROWS = \(([\d, ]+)\)", (ROOT / "tools" / "gen_c64_backdrops.py").read_text(encoding="utf-8"), re.M).group(1).split(","))
if os.environ.get("PADDWS_BG_CONTACT_ROW"):     # (solo prove)
    CONTACT_ROW = int(os.environ["PADDWS_BG_CONTACT_ROW"])


def fail(msg: str) -> None:
    sys.exit(f"gen_c64_bgtheme: {msg}")


def kind_themes() -> list[str | None]:
    """Per tipo di avversario (0-7) il tema del suo banco: il suo, se c'è, se no FALLBACK (anche
    tools/make_crt.py, per le immagini)."""
    def ready(theme: str | None) -> bool:
        return theme is not None and theme_src(theme).exists() and scene_json(theme).exists()
    return [t if ready(t) else (FALLBACK if ready(FALLBACK) else None) for t in THEMES]


def rush_path(o: dict, span: int) -> list[tuple[int, int, int, int]]:
    """RUSH: la corsa di una scia dalla rinascita (d0 = respawn[0], dy0) all'uscita, frame per
    frame come il simulatore di tools/gen_c64_backdrops.py: (d, dy, immagine a sinistra, a
    destra) dopo ogni passo, finché d <= dmax, dy nella fascia e lo sprite sullo schermo (X del
    VIC 172 +- d fra 0 e 343)."""
    ra = o["radial"]
    xf = (ra["cx"] + ra["respawn"][0] - 12) * 256
    dyf = ra["dy0"] * 256
    out = []
    while True:
        d = abs(xf // 256 + 12 - ra["cx"])
        i = min(d // ra["step"], len(ra["speed"]) - 1)
        xf += ra["speed"][i]
        dyf += ra["vy"][min(i, len(ra["vy"]) - 1)]
        d = abs(xf // 256 + 12 - ra["cx"])
        dy = dyf >> 8
        if d > ra["dmax"] or not 0 <= dy <= span - 21 or d > 171:
            return out
        i = min(d // ra["step"], len(ra["imgs"]) - 1)
        out.append((d, dy, ra["imgs"][i], ra["imgs_r"][i]))


# Scene a 3 celle (json con "format": 2, contratto in .claude/notes/c64-sfondi.md, "Contratto a 3
# celle"): le celle sugli sprite 5, 6, 7 ("hw"), al più una per sprite in ogni fascia. Per TV
# l'elenco delle fasce ("tv": {"ntsc": [{"band", "y"}, ...]}, senza: tutte), senza quelle vuote.
# Il generatore scrive per TV la geometria, i valori iniziali delle celle e il codice dei gestori
# delle fasce (macro bg_hcode, nel blocco in RAM): solo le celle che la fascia ha, i valori fermi
# come operandi (o niente, se lo sprite li ha già dalla fascia prima nello stesso frame), quelli
# del tema dalle tabelle T_P, T_X, T_Y, T_010.

HW2 = [5, 6, 7]                      # sprite hardware della cella j
# comportamenti che muovono X (o spengono l'oggetto, che si nasconde con X = 0), Y, il puntatore
MOVE_X = ("segs", "radial", "lattice", "snow", "follow", "wrap", "blink", "fade", "clip")
MOVE_Y = ("vdy", "segs_vdy", "dylim")
MOVE_P = ("anim", "radial", "lattice", "snow", "alt")
# spazio per i gestori nel blocco in RAM: 768 byte meno il resto del blocco (misurato sulla mappa,
# segmento BGB del tipo: 319 byte più T_CM, più T_C con i colori per fascia; con le fasce a
# comparsa il loro costo a parte: TITAN NTSC a 3 fasce 595 byte, OMEGA e GUARDIAN di prova 683 e
# 706, alle 22:30; più 6 di bg_off per la catena robusta); il linker lo controlla
HBLOCK = 768
HFIXED = 325
if os.environ.get("PADDWS_BG_HBUDGET"):         # (solo prove: per esempio "400")
    HBLOCK, HFIXED = int(os.environ["PADDWS_BG_HBUDGET"]), 0


LATCH_BYTES = 24                     # bg_run con BG_LATCH_HIT (misurato sul listato)


def hbudget(nb: int, percol: bool) -> int:
    """Byte per i gestori (e la parte a tabelle) nel blocco in RAM."""
    return HBLOCK - HFIXED - (nb + 3 * MAXB * percol if HFIXED else 0)


def tab_bytes(nb: int) -> int:
    """La parte a tabelle (bg_com, T_SL, T_N), se c'è una fascia a tabelle."""
    return 93 + 2 * nb                # (misurato sulla mappa, 21:25, più 4: le Y prima)
COSTS_ONLY = False                   # (--costi: niente errore se non stanno)


# Disposizione NTSC per tema: il numero di fasce di una delle "ntsc_layouts" della scena; senza
# voce vale l'elenco "tv". PADDWS_BG_NTSC (per esempio "titan=4,omega=2") la cambia per le prove.
NTSC_LAYOUT: dict[str, str] = {}


def ntsc_layout(theme: str) -> str | None:
    """La disposizione NTSC scelta per il tema (None: l'elenco "tv")."""
    env = os.environ.get("PADDWS_BG_NTSC", "")
    for item in filter(None, (s.strip() for s in env.split(","))):
        name, _, n = item.partition("=")
        if name == theme:
            return n
    return NTSC_LAYOUT.get(theme)


def tv_scene(scene: dict, tv: str, layout: str | None = None) -> dict:
    """La scena per la TV: le fasce dell'elenco "tv" (o di "ntsc_layouts"[layout], o tutte), con
    la y nuova, senza quelle vuote; gli oggetti con "band" = indice nell'elenco (K del motore),
    "jb" la fascia del json."""
    bands = scene["bands"]
    sel = scene.get("tv", {}).get(tv)
    if tv == "ntsc" and layout is not None:
        sel = scene.get("ntsc_layouts", {}).get(layout)
        if sel is None:
            fail(f"{scene['theme']}: disposizione NTSC a {layout} fasce che non c'è")
    if sel is None:
        sel = [{"band": k} for k in range(len(bands))]
    used = {o["band"] for o in scene["objects"]}
    out_b, remap = [], {}
    for s in sel:
        jb = s["band"]
        if not 0 <= jb < len(bands):
            fail(f"{scene['theme']}: tv {tv}: fascia {jb} che non c'è")
        if jb not in used:
            continue
        b = dict(bands[jb])
        if b.get("contact"):
            if not out_b or out_b[-1]["jb"] != jb - 1:
                fail(f"{scene['theme']}: tv {tv}: la fascia a contatto {jb} senza quella sopra")
            b["y"] = out_b[-1]["y"] + 21
        elif "y" in s:
            b["y"] = s["y"]
        b["jb"] = jb
        remap[jb] = len(out_b)
        out_b.append(b)
    objs = []
    for o in scene["objects"]:
        if o["band"] in remap:
            o2 = dict(o)
            o2["jb"] = o["band"]
            o2["band"] = remap[o["band"]]
            objs.append(o2)
    sc = dict(scene)
    sc["bands"], sc["objects"], sc["tv"] = out_b, objs, tv
    return sc


def fixed_fields(o: dict) -> tuple[bool, bool, bool]:
    """X, Y, puntatore fermi (regole del contratto a 3 celle)."""
    fx = not o.get("vx") and not any(k in o for k in MOVE_X) and not o.get("wait") and o.get("on", 1)
    fy = (not any(k in o for k in MOVE_Y) and "dy" not in o.get("wrap", {}) and "ddy" not in o.get("follow", {})
          and "vy" not in o.get("radial", {}) and "rows" not in o.get("lattice", {}))
    segimg = any(s[2] >= 0 and s[2] != o["img"] for s in o.get("segs", []))
    fp = not any(k in o for k in MOVE_P) and not segimg and "imgs" not in o.get("wrap", {}) \
        and "anims" not in o.get("wrap", {})
    return bool(fx), bool(fy), bool(fp)


class Asm:
    """Righe di codice con byte e cicli (senza salti presi e attraversamenti di pagina)."""
    SIZE = {"imm": 2, "abs": 3, "imp": 1, "rel": 2}
    CYC = {("lda", "imm"): 2, ("lda", "abs"): 4, ("sta", "abs"): 4, ("and", "imm"): 2, ("ora", "imm"): 2,
           ("eor", "abs"): 4, ("cli", "imp"): 2, ("pla", "imp"): 4, ("rti", "imp"): 6, ("jmp", "abs"): 3,
           ("bne", "rel"): 2, ("beq", "rel"): 2, ("bcs", "rel"): 2, ("bmi", "rel"): 2, ("cmp", "imm"): 2,
           ("stx", "abs"): 4, ("ldx", "imm"): 2, ("pha", "imp"): 3}

    def __init__(self) -> None:
        self.lines: list[str] = []
        self.size = 0
        self.cyc = 0

    def op(self, mn: str, mode: str, arg: str = "", count: bool = True) -> None:
        self.lines.append(f"    {mn} {arg}".rstrip())
        self.size += self.SIZE[mode]
        if count:
            self.cyc += self.CYC[(mn, mode)]

    def label(self, name: str) -> None:
        self.lines.append(f"{name}:")

    def raw(self, line: str) -> None:
        self.lines.append(line)


_ROWS: dict[str, list[int] | None] = {}


def image_rows(theme: str) -> list[int] | None:
    """Per immagine del tema l'ultima riga non vuota (0-20, -1 tutta vuota), dal suo img.bin;
    None se non c'è (allora 20)."""
    if theme not in _ROWS:
        f = scene_json(theme).with_suffix(".img.bin")
        rows = None
        if f.exists():
            img = f.read_bytes()
            rows = []
            for i in range(len(img) // 64):
                b = img[64 * i: 64 * i + 63]
                rows.append(max((r for r in range(21) if any(b[3 * r: 3 * r + 3])), default=-1))
        _ROWS[theme] = rows
    return _ROWS[theme]


def object_images(o: dict) -> set[int]:
    """Le immagini che una cella può mostrare: img, ogni elenco "imgs..." (wrap, anim, radial...),
    le immagini dei segs."""
    out = {o["img"]}

    def walk(x) -> None:
        if isinstance(x, dict):
            for key, v in x.items():
                if key.startswith("imgs") and isinstance(v, list):
                    out.update(i for i in v if isinstance(i, int) and i >= 0)
                elif key == "segs" and isinstance(v, list):
                    out.update(sg[2] for sg in v if isinstance(sg, list) and len(sg) > 2 and sg[2] >= 0)
                else:
                    walk(v)
        elif isinstance(x, list):
            for v in x:
                walk(v)
    walk({key: v for key, v in o.items() if key != "img"})
    return out


def geometry2(scene: dict) -> dict:
    """Geometria di una scena per TV (formato 2): fasce, celle, campi fermi, interrupt."""
    th = scene["theme"]
    bands = scene["bands"]
    nb = len(bands)
    if not 1 <= nb <= MAXB:
        fail(f"{th} ({scene['tv']}): {nb} fasce (1-{MAXB})")
    for k, b in enumerate(bands):
        if b["h"] != 21 or b.get("span", 21) < 21:
            fail(f"{th}: fascia {b['jb']}: alta 21 righe, span almeno 21 (niente espansione)")
    by = [50 + b["y"] for b in bands]
    be = [50 + b["y"] + b.get("span", b["h"]) - 1 for b in bands]
    contact = [bool(b.get("contact")) for b in bands]
    # l'ultima riga delle celle della fascia che si vede: con la Y ferma quella dell'oggetto, se no
    # la fine dello span (l'interrupt della fascia dopo viene subito dopo: più tempo per le sue Y).
    # Le righe vuote in fondo alle immagini non contano (image_rows), ma il gestore dopo cambia il
    # puntatore mentre la cella di sopra finisce le sue righe: contano anche le righe in fondo
    # delle immagini della fascia dopo sullo stesso sprite.
    rows = image_rows(th)
    last = (lambda o: max(rows[i] for i in object_images(o))) if rows else (lambda o: 20)
    bend = []
    for k, b in enumerate(bands):
        ends = []
        low = {o["hw"]: last(o) for o in scene["objects"] if o["band"] == k + 1}
        for o in scene["objects"]:
            if o["band"] == k:
                r = max(last(o), low.get(o["hw"], -1))
                ends.append(by[k] + o.get("dy", 0) + r if fixed_fields(o)[1] else be[k] - (20 - r))
        bend.append(max(ends) if ends else be[k])
    for o in scene["objects"]:
        if o.get("pop"):
            fail(f"{scene['theme']}: oggetto {o['id']}: a comparsa solo fasce intere (\"pop\" sulla fascia)")
    if any(b.get("pop") for b in bands) and any(contact):
        fail(f"{scene['theme']}: fasce a comparsa e fascia a contatto insieme")
    bt = [by[0] - 8] + [by[k - 1] + CONTACT_ROW - 1 if contact[k] else bend[k - 1] + 1 for k in range(1, nb)]
    bt = [t - 1 if k and not contact[k] and t & 7 == 3 else t for k, t in enumerate(bt)]
    if contact[0]:
        fail(f"{th}: la prima fascia non può essere a contatto")
    for k in range(1, nb):
        if contact[k]:
            if by[k] != by[k - 1] + 21 or bands[k - 1].get("span", 21) != 21:
                fail(f"{th}: fascia {bands[k]['jb']}: a contatto vuole la fascia sopra alta 21 righe, attaccata")
            if bt[k] & 7 == 3:
                fail(f"{th}: fascia {bands[k]['jb']}: l'interrupt del contatto (riga {bt[k]}) cade su una badline")
        elif by[k] - bt[k] < 5:
            fail(f"{th} ({scene['tv']}): fascia {bands[k]['jb']}: {by[k] - bt[k]} righe fra le fasce (almeno 5)")
        elif by[k] - bt[k] < 7 and not COSTS_ONLY:
            print(f"avviso: {th} ({scene['tv']}): fascia {bands[k]['jb']}: {by[k] - bt[k]} righe fra "
                  "l'interrupt e la cella (consigliate 7: righe vuote in fondo alle immagini di sopra)",
                  file=sys.stderr)
    if bt[0] < 30 or by[-1] + 21 > 250:
        fail(f"{th} ({scene['tv']}): fasce fuori dal campo")
    cells: list[dict] = [{} for _ in range(nb)]
    byid = {o["id"]: o for o in scene["objects"]}
    for o in scene["objects"]:
        k = o["band"]
        if o.get("hw") not in HW2:
            fail(f"{th}: oggetto {o['id']}: hw {o.get('hw')} (5, 6 o 7)")
        j = HW2.index(o["hw"])
        if j in cells[k]:
            fail(f"{th}: oggetto {o['id']}: lo sprite {o['hw']} è già usato nella fascia {o['jb']}")
        if o.get("xexp") or o.get("yexp"):
            fail(f"{th}: oggetto {o['id']}: niente espansione (scelta dell'utente)")
        cells[k][j] = o
    for k in range(nb):
        imps = [cells[k][j]["imp"] for j in sorted(cells[k])]
        if imps != sorted(imps):
            fail(f"{th}: fascia {bands[k]['jb']}: imp fuori ordine (sul 7 il più importante)")
        if contact[k]:
            for j, o in cells[k].items():
                up = byid.get(o.get("pair"))
                if up is None or up["band"] != k - 1 or up["hw"] != o["hw"]:
                    fail(f"{th}: oggetto {o['id']}: nella fascia a contatto vuole pair sopra sullo stesso sprite")
                if fixed_fields(o)[:2] != (True, True) or fixed_fields(up)[0] is not True or o["x"] != up["x"]:
                    fail(f"{th}: oggetto {o['id']}: a contatto solo celle ferme, con la X del pair")
            if set(cells[k]) != set(cells[k - 1]):
                fail(f"{th}: fascia {bands[k]['jb']}: a contatto, ogni sprite di sopra con il suo pair")
    hwcol = scene.get("hwcol", {})
    # colori: con hwcol uno per sprite (operandi BG_COLn), se no quello dell'oggetto (fisso)
    col = []
    for k in range(nb):
        row = {}
        for j, o in cells[k].items():
            c = hwcol.get(str(HW2[j]))
            if c is not None:
                if isinstance(c, list):
                    c = c[0]
                c = scene["color"] if c == 16 else c
                if o["col"] not in (c, 16) and str(HW2[j]) in hwcol:
                    pass                         # (il tema lo cambia nel tempo: vale l'operando)
            elif any(key in o for key in ("cols", "fade")) or "cols" in o.get("wrap", {}):
                fail(f"{th}: oggetto {o['id']}: colore che cambia senza hwcol")
            row[j] = None if str(HW2[j]) in hwcol else o["col"]
        col.append(row)
    first = {j: next((k for k in range(nb) if j in cells[k]), None) for j in range(3)}
    hwc = []
    for j in range(3):
        c = hwcol.get(str(HW2[j]))
        if c is not None:
            c = c[0] if isinstance(c, list) else c
            c = scene["color"] if c == 16 else c
        elif first[j] is not None:
            c = cells[first[j]][j]["col"]
        hwc.append(c or 0)
    percol = any(col[k][j] is not None and col[k][j] != hwc[j] for k in range(nb) for j in cells[k])
    span = bt[-1] - bt[0]
    d = [bt[k + 1] - bt[k] for k in range(nb - 1)] + [f"TV_LINES - {span}"]
    sl = [f"{d[(k + 1) % nb]} - 1" for k in range(nb)] if nb > 1 else [f"TV_LINES - 1"]
    for k in range(nb - 1):
        if isinstance(d[k], int) and not 0 < d[k] < 256:
            fail(f"{th}: intervallo fra le fasce {k} e {k + 1} fuori misura")
    return {"nb": nb, "by": by, "be": be, "bt": bt, "contact": contact, "cells": cells, "col": col,
            "hwc": hwc, "hwcol": hwcol, "percol": percol, "first": first, "d0": d[0] if nb > 1 else "TV_LINES", "sl": sl,
            "bands": bands}


def cell_values(g: dict) -> dict:
    """Valori iniziali delle celle (registri) e campi fermi: (k, j) -> dict."""
    vals = {}
    for k in range(g["nb"]):
        for j, o in g["cells"][k].items():
            x = o["x"] + 24
            if not 0 <= x < 512:
                fail(f"oggetto {o['id']}: x fuori misura")
            fx, fy, fp = fixed_fields(o)
            on = o.get("on", 1) and not o.get("wait")
            if not on:
                x = 0                               # (spento: dietro al bordo)
            vals[(k, j)] = {"x": x & 255, "hi": x >> 8, "y": g["by"][k] + o.get("dy", 0), "p": 96 + o["img"],
                            "fx": fx, "fy": fy, "fp": fp, "o": o}
    return vals


def handler_code(g: dict, vals: dict, table: set[int], tcol: bool = False) -> tuple[Asm, list[dict]]:
    """Il codice di tutte le fasce (nel blocco): ingressi, gestori. table: le fasce che passano dal
    gestore a tabelle (bg_com); tcol: bg_com scrive anche i colori (da T_C, BG_TCOL). Ritorna il
    codice e, per fascia, byte e cicli (senza DMA)."""
    nb, cells = g["nb"], g["cells"]
    a = Asm()
    stats = []
    # ingressi, in una pagina (bgeng.s lo controlla)
    a.label("bg_slots")
    for k in range(nb):
        a.op("pha", "imp")
        a.op("lda", "abs", "$d019")
        a.op("bmi", "rel", "bg_r")
        a.op("jmp", "abs", f"bg_{'ct' if g['contact'][k] else 'h'}{k}")
    a.label("bg_r")
    a.op("jmp", "abs", "::irq_stage", count=False)
    entry = 7 + 3 + 4 + 2 + 3                       # interrupt e ingresso
    # stato dei registri degli sprite 5-7 noto a inizio frame (bg_rcopy): le Y delle prime fasce
    # (se ferme) e i colori senza hwcol
    known: dict[str, int | None] = {}
    pop = [bool(b.get("pop")) for b in g["bands"]]
    anypop = any(pop)
    for j in range(3):
        k0 = g["first"][j]
        if k0 is not None and vals[(k0, j)]["fy"] and not pop[k0]:
            known[f"y{j}"] = vals[(k0, j)]["y"]
        if str(HW2[j]) not in g["hwcol"]:
            known[f"c{j}"] = g["hwc"][j]
    for k in range(nb):
        s0, c0 = a.size, a.cyc
        nxt = f"bg_slots + 9 * {(k + 1) % nb}"
        js = sorted(cells[k])
        cm = sum(1 << HW2[j] for j in js)
        if k in table:
            a.label(f"bg_h{k}")
            a.op("stx", "abs", "bg_epx + 1")
            a.op("ldx", "imm", f"#{k} + 1")
            a.op("jmp", "abs", "bg_com")
            a.raw(f"bg_sl{k} = T_SL + {k}")
            # dopo: tutti i campi dalle tabelle (i fermi hanno il loro valore)
            for j in js:
                v = vals[(k, j)]
                for f, fixed in (("p", v["fp"]), ("x", v["fx"]), ("y", v["fy"])):
                    known[f"{f}{j}"] = v[f] if fixed else None
                known[f"h{j}"] = v["hi"] if v["fx"] else None
                if g["col"][k].get(j) is not None:   # (scritto da bg_com, o già quello: vedi gen2)
                    known[f"c{j}"] = g["col"][k][j]
            if pop[k]:
                for j in js:
                    for f in "pxyhc":
                        known.pop(f"{f}{j}", None)
            stats.append({"k": k, "bytes": a.size - s0 + 9, "cyc": entry + 166 - 19 + 6 * anypop + 24 * tcol,
                          "kind": "tabelle",
                          "cells": len(js)})
            continue
        if g["contact"][k]:
            # le Y per prime, prima ancora di $DC0D e cli (con celle cedute: bg_w<k>)
            a.label(f"bg_ct{k}")
            a.op("lda", "abs", f"T_W + {k}")
            a.op("bne", "rel", f"bg_w{k}")
            ys = [(j, vals[(k, j)]) for j in js]
            emit_y(a, ys, known)
            a.op("lda", "abs", "$dc0d")
            a.op("cli", "imp")
            a.raw(f":   lda $d012                   ; i puntatori non prima della riga BT + 1")
            a.raw(f"    cmp #BG_BT{k} + 1")
            a.raw("    bcs :+")
            a.raw("    bmi :-")
            a.raw(":")
            a.size += 9
            a.cyc += 10
            for j in js:
                v = vals[(k, j)]
                emit_field(a, known, f"p{j}", v["p"] if v["fp"] else None, f"T_P + BG_MAXB * {j} + {k}", f"::SPR_PTR + {5 + j}")
            a.op("lda", "imm", f"#<(BG_SL{k})")
            a.raw(f"bg_sl{k} = * - 1")
            a.op("sta", "abs", "$dc06")
            a.op("lda", "imm", f"#<({nxt})")
            a.op("sta", "abs", "$fffe")
            a.op("pla", "imp")
            a.label(f"bg_hr{k}")
            a.op("rti", "imp")
            cyc = a.cyc - c0
            a.label(f"bg_w{k}")
            a.op("lda", "abs", "$dc0d", count=False)
            a.op("cli", "imp", count=False)
            a.op("lda", "imm", f"#<(BG_SL{k})", count=False)
            a.op("sta", "abs", "$dc06", count=False)
            a.op("lda", "imm", f"#<({nxt})", count=False)
            a.op("sta", "abs", "$fffe", count=False)
            a.op("stx", "abs", "bg_epx + 1", count=False)  # (bg_spec rilegge T_W)
            a.op("ldx", "imm", f"#{k} + 1", count=False)
            a.op("jmp", "abs", "bg_spec", count=False)
            stats.append({"k": k, "bytes": a.size - s0 + 9, "cyc": entry + cyc, "kind": "contatto", "cells": len(js)})
            continue
        # le Y per prime, prima ancora di $DC0D e cli: T_W (con celle cedute C = 1, si salta alle
        # Y e dopo il latch a bg_w<k>), le Y. Una Y scritta dopo la riga del confronto perde la
        # cella per tutta la fascia (un puntatore o una X in ritardo sbagliano al più la prima riga)
        a.label(f"bg_h{k}")
        a.op("lda", "abs", f"T_W + {k}")
        a.op("cmp", "imm", "#1")
        a.op("bcs", "rel", f"bg_a{k}")
        n0 = len(a.lines)
        emit_y(a, [(j, vals[(k, j)]) for j in js], known)
        if len(a.lines) == n0:                      # (nessuna Y da scrivere: niente salto)
            a.lines.pop()
            a.size -= 2
            a.cyc -= 2
        a.label(f"bg_a{k}")
        a.op("lda", "abs", "$dc0d")
        a.op("cli", "imp")
        if anypop:
            a.op("lda", "abs", f"T_SL + {k}")  # (catena che cambia: dalle tabelle)
            a.raw(f"bg_sl{k} = T_SL + {k}")
            a.op("sta", "abs", "$dc06")
            a.op("lda", "abs", f"T_SH + {k}")
            a.op("sta", "abs", "$dc07")
            a.op("lda", "abs", f"T_N + {k}")
            a.op("sta", "abs", "$fffe")
        else:
            a.op("lda", "imm", f"#<(BG_SL{k})")
            a.raw(f"bg_sl{k} = * - 1")
            a.op("sta", "abs", "$dc06")
            a.op("lda", "imm", f"#<({nxt})")
            a.op("sta", "abs", "$fffe")
        a.op("bcs", "rel", f"bg_w{k}")             # (celle cedute: C dal confronto di T_W)
        for j in js:
            v = vals[(k, j)]
            emit_field(a, known, f"p{j}", v["p"] if v["fp"] else None, f"T_P + BG_MAXB * {j} + {k}", f"::SPR_PTR + {5 + j}")
        for j in js:
            v = vals[(k, j)]
            emit_field(a, known, f"x{j}", v["x"] if v["fx"] else None, f"T_X + BG_MAXB * {j} + {k}", f"$d00a + {2 * j}")
        # bit alti: fermi tutti (fusi con operandi, o niente) o dal tema (T_010)
        mask = cm
        if all(vals[(k, j)]["fx"] for j in js):
            want = {j: vals[(k, j)]["hi"] for j in js}
            if any(known.get(f"h{j}") != want[j] for j in js):
                bits = sum(1 << HW2[j] for j in js if want[j])
                a.op("lda", "abs", "$d010")
                if bits != mask:
                    a.op("and", "imm", f"#${(~mask) & 255:02x}")
                if bits:
                    a.op("ora", "imm", f"#${bits:02x}")
                a.op("sta", "abs", "$d010")
            for j in js:
                known[f"h{j}"] = want[j]
        else:
            a.op("lda", "abs", f"T_010 + {k}")
            a.op("eor", "abs", "$d010")
            a.op("and", "imm", f"#${mask:02x}")
            a.op("eor", "abs", "$d010")
            a.op("sta", "abs", "$d010")
            for j in js:
                known[f"h{j}"] = vals[(k, j)]["hi"] if vals[(k, j)]["fx"] else None
        for j in js:
            c = g["col"][k].get(j)
            if c is not None and known.get(f"c{j}") != c:
                a.op("lda", "imm", f"#{c}")
                a.op("sta", "abs", f"$d02c + {j}")
                known[f"c{j}"] = c
        a.op("pla", "imp")
        a.label(f"bg_hr{k}")
        a.op("rti", "imp")
        if pop[k]:
            for j in js:
                for f in "pxyhc":
                    known.pop(f"{f}{j}", None)
        cyc = a.cyc - c0
        a.label(f"bg_w{k}")
        a.op("stx", "abs", "bg_epx + 1", count=False)  # (bg_spec rilegge T_W)
        a.op("ldx", "imm", f"#{k} + 1", count=False)
        a.op("jmp", "abs", "bg_spec", count=False)
        stats.append({"k": k, "bytes": a.size - s0 + 9, "cyc": entry + cyc, "kind": "srotolato", "cells": len(js)})
    return a, stats


def emit_field(a: Asm, known: dict, key: str, fixed: int | None, table: str, reg: str) -> None:
    """Un campo: fermo (operando, o niente se il registro ha già quel valore) o dal tema."""
    if fixed is None:
        a.op("lda", "abs", table)
        a.op("sta", "abs", reg)
        known[key] = None
    elif known.get(key) != fixed:
        a.op("lda", "imm", f"#{fixed}")
        a.op("sta", "abs", reg)
        known[key] = fixed


def emit_y(a: Asm, ys: list, known: dict) -> None:
    """Le Y per ultime: quelle del tema, poi le ferme raggruppate per valore (una lettura)."""
    for j, v in ys:
        if not v["fy"]:
            emit_field(a, known, f"y{j}", None, f"T_Y + BG_MAXB * {j} + {v['k']}", f"$d00b + {2 * j}")
    groups: dict[int, list[int]] = {}
    for j, v in ys:
        if v["fy"] and known.get(f"y{j}") != v["y"]:
            groups.setdefault(v["y"], []).append(j)
    for y, js in groups.items():
        a.op("lda", "imm", f"#{y}")
        for j in js:
            a.op("sta", "abs", f"$d00b + {2 * j}")
            known[f"y{j}"] = y


def gen2(scene: dict, theme_data, layout: str | None = "") -> tuple[list[str], dict]:
    """Il .inc di una scena in formato 2: per TV (.ifdef NTSC) geometria, valori iniziali, codice
    dei gestori e i dati del tema. Ritorna anche i costi per TV (per --costi). layout: la
    disposizione NTSC ("" quella scelta per il tema, None l'elenco "tv")."""
    out = []
    report = {}
    parts = {}
    if layout == "":
        layout = ntsc_layout(scene["theme"])
    for tv in ("ntsc", "pal"):
        sc = tv_scene(scene, tv, layout)
        g = geometry2(sc)
        vals = cell_values(g)
        for (k, j), v in vals.items():
            v["k"] = k
        nb = g["nb"]
        # fasce a tabelle (bg_com) se lo spazio non basta: prima quelle che costano di più
        # srotolate (le piene, senza contatto e senza colori da scrivere)
        pop = [bool(b.get("pop")) for b in g["bands"]]

        def col_in(k: int, j: int):
            """Il colore dello sprite j entrando nella fascia k: quello dell'ultima fascia sopra
            che ha la cella j e un colore suo (le fasce a tabelle hanno i colori di quella che le
            precede), se no quello di bg_rcopy. Una fascia a comparsa di un altro colore (spenta
            non lo scrive): -1, nessuno."""
            for kk in range(k - 1, -1, -1):
                c = g["col"][kk].get(j) if j in g["cells"][kk] else None
                if c is not None:
                    return c if not pop[kk] or col_in(kk, j) == c else -1
            return g["hwc"][j]

        def candidates(st: list, tcol: bool) -> list:
            """Le fasce piene srotolate che possono passare a tabelle, prima quelle che costano di
            più: bg_com non scrive i colori, quindi quelle con i colori che gli sprite hanno già
            entrando; con tcol li scrive (T_C), quindi quelle senza hwcol."""
            ok = (lambda k, j: g["col"][k].get(j) is not None) if tcol else                  (lambda k, j: g["col"][k].get(j) is None or g["col"][k][j] == col_in(k, j))
            return sorted((s for s in st if s["cells"] == 3 and s["kind"] == "srotolato"
                           and all(ok(s["k"], j) for j in range(3))), key=lambda s: -s["bytes"])

        anypop = any(pop)
        # con le fasce a comparsa: T_SL, T_SH, T_N sempre, BG_RK e BG_RM, e bg_rcopy più lunga;
        # con BG_TCOL bg_com scrive i colori (18 byte)
        # fasce a comparsa con fasce a tabelle: il blocco vero (listato, PAL di OMEGA e GUARDIAN, 4 fasce)
        # è 2 * nb - 2 byte più grande del conto (bg_com con T_SH: 6 byte); il risparmio non c'è
        total = lambda c, t, tc=False: c.size + (tab_bytes(nb) + 18 * tc if t else 0) +             (3 * nb + 4 + 26) * anypop
        # i dati del tema prima: con BG_LATCH_HIT il latch del colpo (bg_run, nel blocco) prende spazio
        tlines = theme_data(sc, g, vals) if theme_data is not None else []
        HBUDGET = hbudget(nb, g["percol"]) - LATCH_BYTES * ("BG_LATCH_HIT = 1" in tlines)

        def pick(tcol: bool) -> tuple:
            table, (code, stats) = set(), handler_code(g, vals, set(), tcol)
            cand = candidates(stats, tcol)
            while total(code, table, tcol) > HBUDGET and cand:
                t2 = table | {cand.pop(0)["k"]}
                c2, s2 = handler_code(g, vals, t2, tcol)
                if total(c2, t2, tcol) < total(code, table, tcol) or not table:
                    table, code, stats = t2, c2, s2
            # poi di nuovo srotolate quelle che ci stanno ancora (la scelta a passi ne prende di troppo)
            for k in sorted(table):
                t2 = table - {k}
                c2, s2 = handler_code(g, vals, t2, tcol)
                if total(c2, t2, tcol) <= HBUDGET:
                    table, code, stats = t2, c2, s2
            return table, code, stats

        # prima bg_com senza colori; se non basta e ci sono colori per fascia, bg_com che li scrive
        # (24 cicli in più per fascia a tabelle, ma ogni fascia piena può andarci)
        tcol = False
        table, code, stats = pick(False)
        if total(code, table) > HBUDGET and g["percol"]:
            alt = pick(True)
            if total(alt[1], alt[0], True) < total(code, table):
                (table, code, stats), tcol = alt, bool(alt[0])
        code_size = total(code, table, tcol)
        if code_size > HBUDGET and not COSTS_ONLY:
            fail(f"{scene['theme']} ({tv}): i gestori non stanno nel blocco ({code_size} byte, {HBUDGET} liberi)")
        lines = [f"BG_NB = {nb}", f"BG_TABS = {int(bool(table))}", f"BG_PERCOL = {int(g['percol'])}",
                 f"BG_TCOL = {int(tcol)}"]
        popm = sum(1 << k for k in range(nb) if g["bands"][k].get("pop"))
        lines += [f"BG_ANYPOP = {int(anypop)}", f"BG_POPMASK = ${popm:02x}", f"BG_NPMASK = ${((1 << nb) - 1) & ~popm:02x}"]
        for k in range(nb):
            cm = sum(1 << HW2[j] for j in g["cells"][k])
            lines += [f"BG_BT{k} = {g['bt'][k]}",
                      f"BG_SL{k} = {g['sl'][k]}", f"BG_CONTACT{k} = {int(g['contact'][k])}", f"BG_CM{k} = ${cm:02x}",
                      f"BG_POP{k} = ${(cm | 1) if g['bands'][k].get('pop') else 0:02x}"]
        lines.append(f"BG_D0 = {g['d0']}")
        hw = 0
        for k in range(nb):
            for j in g["cells"][k]:
                hw |= 1 << HW2[j]
        lines.append(f"BG_HWMASK = ${hw:02x}")
        for j in range(3):
            lines.append(f"BG_HWCOL{j} = {g['hwc'][j]}")
        # primo valore delle Y a inizio frame (bg_rcopy): sprite j dalla sua prima fascia
        lines.append(".macro bg_ycopy")
        for j in range(3 * (not anypop)):
            k0 = g["first"][j]
            if k0 is None:
                continue
            v = vals[(k0, j)]
            lines += [".scope", "    lda BG_WM", f"    and #${1 << HW2[j]:02x}", "    beq no",
                      f"    lda #{v['y']}" if v["fy"] else f"    lda T_Y + BG_MAXB * {j} + {k0}",
                      f"    sta $d00b + {2 * j}", "no:", ".endscope"]
        lines.append(".endmacro")
        # valori iniziali delle celle (indice K + BG_MAXB * j), bit alti per fascia
        ix, iy, ip, ih = [0] * (3 * MAXB), [0] * (3 * MAXB), [0] * (3 * MAXB), [0] * MAXB
        ic = [0] * (3 * MAXB)
        for (k, j), v in vals.items():
            i = k + MAXB * j
            ix[i], iy[i], ip[i] = v["x"], v["y"], v["p"]
            ih[k] |= v["hi"] << HW2[j]
            c = g["col"][k].get(j)
            ic[i] = g["hwc"][j] if c is None else c
        row = lambda name, v: [f"{name}:"] + ["    .byte " + ", ".join(str(x) for x in v[i:i + 24]) for i in range(0, len(v), 24)]
        lines.append(".macro bg_initdata")
        lines += row("bgi_x", ix) + row("bgi_y", iy) + row("bgi_p", ip) + row("bgi_hi", ih)
        lines.append(".endmacro")
        lines.append(".macro bg_coldata")
        lines += row("T_C", ic)
        lines.append(".endmacro")
        lines.append(".macro bg_hcode")
        lines += code.lines
        lines.append(".endmacro")
        # geometria per la ROM (fase 2, bg_wplan)
        lines += poptab(nb, g["cells"], popm)
        lines.append(".macro bg_geotab")
        lines.append("bg_cm:")
        lines.append("    .byte " + ", ".join(f"${sum(1 << HW2[j] for j in g['cells'][k]):02x}" for k in range(nb)))
        lines.append(".endmacro")
        lines += tlines
        parts[tv] = lines
        fixed_cost = sum(s["cyc"] for s in stats)
        report[tv] = {"stats": stats, "code": code_size, "budget": HBUDGET, "nb": nb, "g": g, "vals": vals,
                      "handlers": fixed_cost}
    out += [".ifdef NTSC"] + parts["ntsc"] + [".else"] + parts["pal"] + [".endif"]
    return out, report


def poptab(nb: int, cells: list, popm: int) -> list[str]:
    """Le catene delle fasce a comparsa già fatte, per la ROM (bg_pchain e bg_pfirst di bgeng.s):
    per ogni maschera m delle fasce accese (indice, 0 .. 2^nb - 1) le colonne bgp_n<k>, bgp_sl<k>,
    bgp_sh<k> (la catena: per la fascia accesa k l'ingresso della accesa dopo, n, e le righe da n
    alla accesa dopo ancora, meno 1; 0 per le spente), bgp_rk<j> e bgp_rm (la prima fascia accesa di
    ogni sprite, come indice in T_Y, e gli sprite che ne hanno una), bgp_tz0-3 e bgp_fk (la prima
    fascia accesa: riga, righe fino alla seconda meno 1, ingresso, riga + TV_LINES - 2). Con le
    espressioni dei simboli dell'assembler, come le calcolava il motore."""
    if not popm:
        return [".macro bg_poptab", ".endmacro"]
    masks = range(1 << nb)

    def nxt(m: int, k: int) -> tuple[int, bool]:
        """La accesa dopo k in m (in giro) e se ha fatto il giro."""
        for d in range(1, nb + 1):
            n = (k + d) % nb
            if m >> n & 1:
                return n, k + d >= nb
        raise AssertionError

    def rows(m: int, k: int) -> str:
        """Righe dalla fascia k alla accesa dopo, meno 1."""
        n, wrap = nxt(m, k)
        return f"BG_BT{n} - BG_BT{k}" + (" + TV_LINES" if wrap else "") + " - 1"

    cols: dict[str, list[str]] = {}
    for m in masks:
        on = [k for k in range(nb) if m >> k & 1]
        for k in range(nb):
            if k in on:
                n, _ = nxt(m, k)
                cols.setdefault(f"bgp_n{k}", []).append(f"<(bg_slots + 9 * {n})")
                cols.setdefault(f"bgp_sl{k}", []).append(f"<({rows(m, n)})")
                cols.setdefault(f"bgp_sh{k}", []).append(f">({rows(m, n)})")
            else:
                for c in ("n", "sl", "sh"):
                    cols.setdefault(f"bgp_{c}{k}", []).append("0")
        rm = 0
        for j in range(3):
            first = next((k for k in on if j in cells[k]), None)
            cols.setdefault(f"bgp_rk{j}", []).append(str(first + MAXB * j) if first is not None else "0")
            rm |= (1 << HW2[j]) if first is not None else 0
        cols.setdefault("bgp_rm", []).append(f"${rm:02x}")
        if on:
            f = on[0]
            vals = [f"BG_BT{f}", f"<({rows(m, f)})", f">({rows(m, f)})", f"<(bg_slots + 9 * {f})",
                    f"<(BG_BT{f} + TV_LINES - 2)"]
        else:
            vals = ["0"] * 5
        for name, v in zip(("bgp_tz0", "bgp_tz1", "bgp_tz2", "bgp_tz3", "bgp_fk"), vals):
            cols.setdefault(name, []).append(v)
    out = [".macro bg_poptab"]
    for name, v in cols.items():
        out.append(f"{name}:")
        out += ["    .byte " + ", ".join(v[i:i + 8]) for i in range(0, len(v), 8)]
    out.append(".endmacro")
    return out


def dma_cost(cells: int) -> int:
    """DMA degli sprite in una fascia di 21 righe (cicli rubati alla CPU): 2 a riga per sprite più
    3 di apertura (stima, il banco misura circa 190 per 3 sprite)."""
    return cells * (2 * 21 + 21) if cells else 0


def costs(paths: list[Path]) -> None:
    """--costi: per tema e TV il costo dello sfondo a frame (gestori, DMA, inizio frame)."""
    global COSTS_ONLY
    COSTS_ONLY = True
    print("tema       TV     fasce celle  gestori  DMA   bg_rcopy  totale  byte/liberi  fasce (celle, tipo, cicli)")
    for p in paths:
        scene = json.loads(p.read_text(encoding="utf-8"))
        if scene.get("format") != 2:
            continue
        runs = [("pal", None, "pal"), ("ntsc", None, "ntsc")]
        runs += [("ntsc", n, f"ntsc{n}") for n in sorted(scene.get("ntsc_layouts", {}), reverse=True)]
        for tv, lay, name in runs:
            _, rep = gen2(scene, None, lay)
            r = rep[tv]
            cells = sum(s["cells"] for s in r["stats"])
            dma = sum(dma_cost(s["cells"]) for s in r["stats"])
            rc = 110
            det = " ".join(f"{s['cells']}{s['kind'][0]}{s['cyc']}" + ("p" if r["g"]["bands"][s["k"]].get("pop") else "")
                           for s in r["stats"])
            # a riposo: senza le fasce a comparsa (niente interruzione, niente DMA)
            rest = sum(s["cyc"] + dma_cost(s["cells"]) for s in r["stats"] if not r["g"]["bands"][s["k"]].get("pop"))
            print(f"{scene['theme']:10} {name:6} {r['nb']:4} {cells:5} {r['handlers']:8} {dma:5} {rc:9} "
                  f"{r['handlers'] + dma + rc:7} {r['code']:5}/{r['budget']:<5} {det}   a riposo {rest + (rc if rest else 0)}")
    print("(tipo: s srotolata, t a tabelle, c a contatto; p a comparsa)")


def titan2(sc: dict, g: dict, vals: dict) -> list[str]:
    """TITAN in formato 2 (scena "titan 2c"): stelle ferme sul 5, stelle che scorrono piano verso
    sinistra sul 6 e sul 7 ("wrap": rientrano a destra con un'immagine nuova; l'attesa del json, al
    più 200 frame su un giro di 9-18 mila, non c'è), la luna in orbita (segs, segs_vdy, blink) e
    il pianeta fermo sulla coppia a contatto. Costanti BGT_* e le macro bgt_data, bgt_mtab."""
    nb = g["nb"]
    hz = 60 if sc["tv"] == "ntsc" else 50
    moons = [(k, j) for (k, j), v in vals.items() if "segs" in v["o"]]
    if len(moons) != 1:
        fail("titan: una luna (segs)")
    mk, mj = moons[0]
    mo = vals[(mk, mj)]["o"]
    stars = sorted(((k, j) for (k, j), v in vals.items() if "wrap" in v["o"]), key=lambda kj: (kj[0], kj[1]))
    for (k, j), v in vals.items():
        o = v["o"]
        extra = set(o) - {"id", "band", "jb", "hw", "imp", "xexp", "yexp", "x", "vx", "img", "col", "on", "wait",
                          "dy", "pair", "k"} - ({"segs", "segs_vdy", "seg", "segt", "blink"} if (k, j) == (mk, mj)
                                                else {"wrap"} if (k, j) in stars else set())
        if extra:
            fail(f"titan: oggetto {o['id']}: comportamenti che il tema non fa ({', '.join(sorted(extra))})")
    speeds = sorted({abs(vals[s]["o"]["vx"]) for s in stars})
    if len(speeds) > 2 or any(not 0 < sp <= 31 for sp in speeds) or any(vals[s]["o"]["vx"] > 0 for s in stars):
        fail("titan: stelle verso sinistra, al più due velocità fino a 31/256 di pixel per frame")
    imgs = None
    for s in stars:
        w = vals[s]["o"]["wrap"]
        if (w["lo"], w["hi"]) != (-24, 320) or (imgs is not None and w["imgs"] != imgs):
            fail("titan: le stelle rientrano da 320 a -24, con le stesse immagini")
        imgs = w["imgs"]
    dys = [s for s in stars if "dy" in vals[s]["o"]["wrap"]]
    if len(dys) > 1:
        fail("titan: al più una stella con la Y a caso al rientro")
    rnd = random.Random(sc["seed"])
    out = [f"BGT_MK = {mk}", f"BGT_MJ = {mj}", f"BGT_MBIT = ${1 << HW2[mj]:02x}", f"BGT_NS = {len(stars)}",
           f"BGT_NI = {len(imgs or [0])}", f"BGT_NC = {len(speeds)}"]
    # luna: il primo giro, frame per frame come gen_c64_backdrops.py (Scene.step)
    segs, vdy, bl = mo["segs"], mo["segs_vdy"], mo["blink"]
    mp, mon = bl["period"], bl["on"]
    xf, dyf = mo["x"] * 256, mo.get("dy", 0) * 256
    seg = mo.get("seg", 0)
    segt = segs[seg][0] - mo.get("segt", 0)
    path = []
    for n in range(mp):
        dyf += vdy[seg]
        vx = segs[seg][1]
        if segs[seg][2] not in (-1, mo["img"]):
            fail("titan: la luna ha un'immagine sola")
        segt -= 1
        if segt <= 0:
            seg = (seg + 1) % len(segs)
            segt = segs[seg][0]
        xf += vx
        path.append((xf // 256, dyf >> 8))
    n0 = (mp - bl.get("t", 0)) % mp
    span = g["bands"][mk].get("span", 21)
    f = hz / 50
    p, on, u0 = round(mp * f), round(mon * f), round((mp - n0) * f) % round(mp * f)
    nidx = (on + 1) // 2
    if nidx > 256:
        fail("titan: tratto visibile della luna oltre 512 frame")
    xs, ys, his = [], [], []
    for i in range(nidx):
        x, dy = path[(n0 + int(2 * i / f)) % mp]
        if not 0 <= dy <= span - 21:
            fail("titan: la luna esce dalla sua fascia")
        xr = max(0, x + 24)
        xs.append(xr & 255)
        ys.append(g["by"][mk] + dy)
        his.append(xr >> 8)
    mhn = his.count(1)
    if his != [1] * mhn + [0] * (nidx - mhn):
        fail("titan: la luna deve andare solo a sinistra mentre si vede")
    out += [f"BGT_MP = {p}", f"BGT_MON = {on}", f"BGT_MU0 = {u0}", f"BGT_MHN = {mhn}"]
    row = lambda name, v: [f"{name}:"] + ["    .byte " + ", ".join(str(x) for x in v[i:i + 20]) for i in range(0, len(v), 20)]         if v else [f"{name}:"]
    out.append(".macro bgt_mtab")
    out += row("bgt_mx", xs) + row("bgt_my", ys)
    out.append(".endmacro")
    # bit alti fermi per fascia (le celle ferme), e quelli iniziali delle stelle
    sh = [sum(v["hi"] << HW2[j] for (kk, j), v in vals.items() if kk == k and v["fx"]) for k in range(nb)]
    dh = [sum(vals[(kk, j)]["hi"] << HW2[j] for (kk, j) in stars if kk == k) for k in range(nb)]
    mul = [f * sp for sp in speeds for f in range(9)]
    dyt = []
    if dys:
        a, b = vals[dys[0]]["o"]["wrap"]["dy"]
        if b + 21 > span:
            fail("titan: la stella con la Y a caso esce dalla sua fascia")
        dyt = [g["by"][dys[0][0]] + a + rnd.randrange(b - a + 1) for _ in range(32)]
    out.append(f"BGT_DYS = {stars.index(dys[0]) if dys else 255}")
    out.append(".macro bgt_data")
    out += row("bgt_si", [k + MAXB * j for k, j in stars]) + row("bgt_sk", [k for k, j in stars])         + row("bgt_sb", [1 << HW2[j] for k, j in stars])         + row("bgt_sc", [9 * speeds.index(abs(vals[s]["o"]["vx"])) for s in stars])         + row("bgt_sx0", [vals[s]["x"] for s in stars]) + row("bgt_sh", sh) + row("bgt_dh", dh)         + row("bgt_mul", mul) + row("bgt_img", [96 + i for i in (imgs or [])]) + row("bgt_dyt", dyt)
    out.append(".endmacro")
    return out


def arcade2(sc: dict, g: dict, vals: dict) -> list[str]:
    """ARCADE in formato 2: stelle su tre piani che scorrono a sinistra, uno per sprite (5 lento, 6
    medio, 7 veloce): una classe di velocità per sprite, la media dei vx delle sue celle (per la
    TV: sul NTSC 5/6 a frame). Y ferme (operandi dei gestori), X e puntatori dal tema. Ogni cella
    tiene il byte basso della sua X nel tema (TV_XL), la classe i bit alti per fascia; uscita a
    sinistra (registro X sotto 0) rientra a destra oltre 344 con l'attesa a caso del json fatta
    pixel (bga_rx: 344 + attesa * v / 256, nascosta finché non scende sotto 344) e un'immagine a
    caso (bga_img). Costanti BGA_* e la macro bga_data (tabelle per cella, per classe e per TV)."""
    hz = 60 if sc["tv"] == "ntsc" else 50
    rnd = random.Random(sc["seed"])
    cells = sorted(vals, key=lambda kj: (kj[1], kj[0]))          # per classe (sprite), poi fascia
    if len(cells) > 20:
        fail("arcade: al più 20 stelle (le X nelle variabili del tema)")
    classes = []
    for c in range(3):
        objs = [vals[kj]["o"] for kj in cells if kj[1] == c]
        if not objs:
            fail(f"arcade: nessuna stella sullo sprite {HW2[c]}")
        imgs = objs[0]["wrap"]["imgs"] if "wrap" in objs[0] else None
        for o in objs:
            w = o.get("wrap")
            extra = set(o) - {"id", "band", "jb", "hw", "imp", "xexp", "yexp", "x", "vx", "img", "col", "on",
                              "wait", "wrap"}
            if (o["vx"] >= 0 or not w or w["lo"] != -24 or w["hi"] != 320 or o.get("wait") or extra
                    or set(w) - {"lo", "hi", "delay", "imgs"} or w.get("imgs") != imgs or not o.get("on", 1)):
                fail(f"arcade: oggetto {o['id']}: il tema vuole stelle accese con vx < 0, wrap da -24 a 320, "
                     "le stesse immagini per sprite, niente wait né dy")
        v = sum(-o["vx"] for o in objs) / len(objs)
        a = min(o["wrap"].get("delay", [0, 0])[0] for o in objs)
        b = max(o["wrap"].get("delay", [0, 0])[1] for o in objs)
        # rientro: X del VIC 344 + l'attesa del json in pixel alla velocità della classe (a 50 Hz:
        # la stessa strada su tutte e due le TV)
        rx = [344 + round((a + rnd.randrange(b - a + 1)) * v / 256) for _ in range(16)]
        if max(rx) > 487:
            fail("arcade: attesa al rientro oltre il bordo destro (X del VIC fino a 487)")
        im = [96 + rnd.choice(imgs) for _ in range(16)]
        classes.append((round(v * 50 / hz), rx, im))
        if not 1 <= classes[-1][0] <= 255:
            fail("arcade: velocità di una classe fuori da 1-255/256 di pixel a frame")
    out = [f"BGA_N = {len(cells)}"]
    for c, (v, _, _) in enumerate(classes):
        first = next(n for n, kj in enumerate(cells) if kj[1] == c)
        last = max(n for n, kj in enumerate(cells) if kj[1] == c)
        out += [f"BGA_V{c} = {v}", f"BGA_F{c} = {first}", f"BGA_E{c} = {last + 1}"]
    for n, (k, j) in enumerate(cells):
        out += [f"BGA_K{n} = {k}", f"BGA_O{n} = {k + MAXB * j}"]
    hi0 = [sum(vals[kj]["hi"] << kj[0] for kj in cells if kj[1] == c) for c in range(3)]
    out += [f"BGA_HI{c} = ${hi0[c]:02x}" for c in range(3)]
    row = lambda name, v: [f"{name}:"] + ["    .byte " + ", ".join(str(x) for x in v[i:i + 16]) for i in range(0, len(v), 16)]
    out.append(".macro bga_data")
    out += row("bga_x0", [vals[kj]["x"] for kj in cells])
    out += row("bga_cc", [kj[1] for kj in cells])
    out += row("bga_ck", [kj[0] for kj in cells])
    out += row("bga_kb", [1 << kj[0] for kj in cells])
    out += row("bga_co", [kj[0] + MAXB * kj[1] for kj in cells])
    out += row("bga_rx", [x - 256 for _, rx, _ in classes for x in rx])
    out += row("bga_img", [p for _, _, im in classes for p in im])
    out.append(".endmacro")
    return out


def rush2(sc: dict, g: dict, vals: dict) -> list[str]:
    """RUSH in formato 2: ogni scia (oggetto "radial", una cella) è una funzione del tempo t (frame
    a 50 Hz, 8 bit; sul NTSC avanza di 5/6 a frame). La scia tiene l'inizio del suo giro L
    (TV_L): t' = t - L è il frame della corsa (rush_path: T frame dalla rinascita all'uscita),
    visibile se t' < T; finita la corsa il giro dopo comincia T + s frame dopo (s a caso, l'attesa
    "delay" del json) e il lato è il bit 0 di L (il "flip" del json: a caso a ogni giro). Dalla
    corsa, a metà risoluzione (u = t' >> 1): la distanza d dal centro (tabelle bgr_d*, condivise
    se una è l'inizio dell'altra), X del VIC 172 + d a destra o 172 - d a sinistra (il bit alto dal
    riporto), dy da un'altra tabella (bgr_y*, condivise allo stesso modo), l'immagine da due soglie su u (a destra quelle
    del json "imgs_r", a sinistra "imgs": la differenza deve essere la stessa in tutta la corsa).
    Costanti BGR_*, tabelle nella macro bgr_tables."""
    hz = 60 if sc["tv"] == "ntsc" else 50
    rnd = random.Random(sc["seed"])
    cells = sorted(vals, key=lambda kj: (kj[0], kj[1]))
    if len(cells) > 18 or g["nb"] > 6:
        fail("rush: al più 18 scie in 6 fasce (le variabili del tema)")
    tabs: list[list[int]] = []
    dtabs: list[list[int]] = []

    def table(v: list[int], tabs: list[list[int]]) -> int:
        for i, t in enumerate(tabs):
            if t[:len(v)] == v:
                return i
            if v[:len(t)] == t:
                tabs[i] = v
                return i
        tabs.append(v)
        return len(tabs) - 1

    out = [f"BGR_N = {len(cells)}", f"BGR_PF = {4 if hz == 50 else 3}"]
    waits = set()
    for i, (k, j) in enumerate(cells):
        o = vals[(k, j)]["o"]
        ra = o.get("radial")
        extra = set(o) - {"id", "band", "jb", "hw", "imp", "xexp", "yexp", "x", "vx", "img", "col", "on", "wait",
                          "dy", "radial"}
        if not ra or o["xexp"] or o["yexp"] or extra or ra["cx"] != 160 or "cols" in ra:
            fail(f"rush: oggetto {o['id']}: il tema vuole solo scie radial non espanse, centro 160, senza cols")
        span = g["bands"][k].get("span", 21)
        path = rush_path(o, span)
        n = len(path)
        if not 4 <= n <= 200:
            fail(f"rush: oggetto {o['id']}: corsa di {n} frame (4-200)")
        nu = (n + 1) // 2
        dyt = table([path[2 * u][1] for u in range(nu)], dtabs)
        du = [path[2 * u][0] for u in range(nu)]
        if max(du) > 171:
            fail(f"rush: oggetto {o['id']}: oltre il bordo")
        tab = table(du, tabs)
        seq = [path[2 * u][2] for u in range(nu)]               # immagini a sinistra (imgs)
        offs = {path[2 * u][3] - path[2 * u][2] for u in range(nu)}
        if len(offs) != 1:
            fail(f"rush: oggetto {o['id']}: imgs_r non a distanza fissa da imgs")
        cuts = [u for u in range(1, nu) if seq[u] != seq[u - 1]]
        if len(cuts) > 2:
            fail(f"rush: oggetto {o['id']}: troppi cambi d'immagine")
        segs = [0] + cuts
        img = [seq[u] for u in segs] + [seq[segs[-1]]] * (3 - len(segs))
        cuts += [255] * (2 - len(cuts))
        waits |= set(range(ra["delay"][0], ra["delay"][1] + 1))
        # all'accensione: a metà di una corsa a caso, dal lato del json (il bit 0 di L)
        side = int(ra["dir"] > 0)
        t0 = rnd.randrange(n)
        if t0 & 1 != side:
            t0 = t0 + 1 if t0 + 1 < n else t0 - 1
        v = {"K": k, "J": j, "T": n, "TAB": tab, "DYT": dyt, "Y0": g["by"][k], "CA": cuts[0], "CB": cuts[1], "I0": 96 + img[0], "I1": 96 + img[1],
             "I2": 96 + img[2], "OR": offs.pop() & 255, "L0": (-t0) & 255}
        out += [f"BGR_{a}{i} = {x}" for a, x in v.items()]
    if not waits or max(waits) > 31:
        fail("rush: attesa fra le corse da 0 a 31 frame")
    wl = sorted(waits)
    out.append(".macro bgr_tables")
    for i, t in enumerate(tabs):
        out.append(f"bgr_d{i}:")
        out += ["    .byte " + ", ".join(str(x) for x in t[a:a + 16]) for a in range(0, len(t), 16)]
    for i, t in enumerate(dtabs):
        out.append(f"bgr_y{i}:")
        out += ["    .byte " + ", ".join(str(x) for x in t[a:a + 16]) for a in range(0, len(t), 16)]
    out.append("bgr_jit:")                                   # attese fra le corse (64 valori)
    jit = [rnd.choice(wl) for _ in range(64)]
    out += ["    .byte " + ", ".join(str(x) for x in jit[a:a + 16]) for a in range(0, 64, 16)]
    out.append(".endmacro")
    return out


def twist2(sc: dict, g: dict, vals: dict) -> list[str]:
    """TWIST in formato 2: stelle ferme (tutti i campi negli operandi dei gestori: il tema non le
    tocca) e la galassia in una fascia, pezzi con la stessa animazione "anim" (le pose del mezzo
    giro) che cambiano immagine tutti insieme; X e Y ferme, solo i puntatori dalle tabelle.
    Costanti BGW_* (fascia K della galassia, pose, periodo per la TV, pezzi presenti) e la macro
    bgw_tabs (per sprite j i puntatori delle pose)."""
    gal = sorted((k, j) for (k, j), v in vals.items() if "anim" in v["o"])
    if not gal or len({k for k, _ in gal}) != 1:
        fail("twist: i pezzi della galassia (anim) in una fascia sola")
    gk = gal[0][0]
    for (k, j), v in vals.items():
        o = v["o"]
        extra = set(o) - {"id", "band", "jb", "hw", "imp", "xexp", "yexp", "x", "vx", "img", "col", "on", "wait",
                          "dy", "anim", "k"}
        if extra or not (v["fx"] and v["fy"]) or (not v["fp"] and "anim" not in o):
            fail(f"twist: oggetto {o['id']}: il tema vuole oggetti fermi e accesi (solo anim)")
    anims = {j: vals[(k, j)]["o"]["anim"] for k, j in gal}
    a0 = anims[gal[0][1]]
    n, per = len(a0["imgs"]), a0["period"]
    for j, a in anims.items():
        if len(a["imgs"]) != n or a["period"] != per or a.get("t", 0) or a["imgs"][0] != vals[(gk, j)]["o"]["img"]:
            fail("twist: i pezzi della galassia vogliono le stesse pose, dall'immagine iniziale (t 0)")
    hz = 60 if sc["tv"] == "ntsc" else 50
    per = round(per * hz / 50)
    if n < 2 or not 9 <= per <= 200:
        fail("twist: la galassia vuole almeno due pose e un periodo da 9 a 200 frame")
    row = lambda name, v: [f"{name}:"] + ["    .byte " + ", ".join(str(x) for x in v[i:i + 20]) for i in range(0, len(v), 20)]
    out = [f"BGW_GK = {gk}", f"BGW_NPOSE = {n}", f"BGW_PER = {per}"]
    out += [f"BGW_G{j} = {int(j in anims)}" for j in range(3)]
    out.append(".macro bgw_tabs")
    for j in sorted(anims):
        out += row(f"bgw_g{j}", [96 + i for i in anims[j]["imgs"]])
    out.append(".endmacro")
    return out


def hammer2(sc: dict, g: dict, vals: dict) -> list[str]:
    """HAMMER in formato 2 (scena a 3 celle): asteroidi che vanno alla deriva verso sinistra ("wrap":
    piccoli e medi su una cella, grandi su due con il pezzo destro che segue a +24), ruotano ("anim")
    e scendono piano nelle fasce più basse ("vdy", "dylim"); stelle ferme. Il mobile m ha la posizione
    q a 9 bit (registro X della cella più a destra), che scende di un pixel nei frame in cui lo
    nominano le tabelle hm_ea e hm_eb (giro di 128 frame, al più due passi per frame, la velocità del
    json arrotondata a 2/256 di pixel); da HM_QT in su è fuori dallo schermo a destra (l'attesa del
    json diventa cammino: niente stato in più); sotto 0 riparte da QT più una pausa a caso, con uno scarto nuovo (0-3: righe in più nelle fasce che
    scendono e fase della rotazione). Posa e righe scese sono funzioni di q: tabella hm_e<m> per
    mobile, indice q / 4 + scarto (immagine nei bit 3-7, righe nei bit 0-2). Costanti HM_*, le macro
    hm_data e hm_hcode (per fascia il byte di T_010 dallo stato dei mobili)."""
    nb = g["nb"]
    ntsc = sc["tv"] == "ntsc"
    rnd = random.Random(sc["seed"] ^ 0x4A11 ^ (1 if ntsc else 0))
    fix = [0] * nb                       # bit alti delle celle ferme, per fascia
    leads = []
    byid = {v["o"]["id"]: (k, j) for (k, j), v in vals.items()}
    for (k, j), v in sorted(vals.items()):
        o = v["o"]
        if "wrap" in o:
            leads.append((k, j))
        elif "follow" in o:
            if o["follow"]["obj"] not in byid or byid[o["follow"]["obj"]][0] != k:
                fail(f"hammer: oggetto {o['id']}: segue un oggetto di un'altra fascia")
        else:
            if not (v["fx"] and v["fy"] and v["fp"]):
                fail(f"hammer: oggetto {o['id']}: senza wrap né follow, solo stelle ferme")
            fix[k] |= v["hi"] << HW2[j]
    smalls, bigs = [], []
    for k, j in leads:
        v = vals[(k, j)]
        o = v["o"]
        w = o["wrap"]
        fol = [(kk, jj) for (kk, jj), vv in vals.items() if vv["o"].get("follow", {}).get("obj") == o["id"]]
        if o["vx"] >= 0 or w["hi"] != 320 or o.get("wait") or "anim" not in o:
            fail(f"hammer: oggetto {o['id']}: il tema vuole vx < 0, wrap fino a 320, anim, niente attesa")
        an = o["anim"]
        if len(an["imgs"]) > 32 or any(not 0 <= i < 32 for i in an["imgs"]):
            fail(f"hammer: oggetto {o['id']}: immagini")
        if fol:
            if len(fol) != 1:
                fail(f"hammer: oggetto {o['id']}: un pezzo destro solo")
            f = vals[fol[0]]["o"]
            fa = f.get("anim", {})
            if (f["follow"]["dx"] != 24 or f["follow"].get("ddy", 0) != 0 or w["lo"] != -48
                    or fa.get("imgs") != [i + 1 for i in an["imgs"]] or fa.get("period") != an["period"]
                    or fa.get("t") != an.get("t") or f.get("dy", 0) != o.get("dy", 0)):
                fail(f"hammer: oggetto {f['id']}: pezzo destro a +24, stessa Y, immagini dopo quelle del sinistro, wrap da -48")
            bigs.append((k, j, fol[0][1]))
        else:
            if w["lo"] != -24:
                fail(f"hammer: oggetto {o['id']}: wrap da -24")
            smalls.append((k, j, None))
    if len(smalls) > 11 or len(bigs) > 2:
        fail(f"hammer ({sc['tv']}): al più 11 mobili piccoli e 2 grandi, non {len(smalls)} e {len(bigs)}")
    movers = smalls + bigs
    ns = len(smalls)
    out = [f"HM_NS = {ns}", f"HM_NM = {len(movers)}"]
    hz = 60 if ntsc else 50
    T: dict[str, list] = {n: [] for n in ("qv", "tx", "lx", "k", "by", "dym", "q0", "f0", "d16")}
    etabs = []
    delays: list[int] = []
    steps = []
    for m, (k, j, jf) in enumerate(movers):
        v = vals[(k, j)]
        o = v["o"]
        w = o["wrap"]
        an = o["anim"]
        big = jf is not None
        qt = 320 - w["lo"]                       # 344 piccoli e medi, 368 grandi
        if qt % 4:
            fail("hammer: QT non multiplo di 4")
        vpal = -o["vx"]
        span = g["bands"][k].get("span", 21)
        fall = span - 21
        vdy = o.get("vdy", 0)
        if vdy < 0 or (vdy and o.get("dylim") != [0, fall]) or (not fall and vdy):
            fail(f"hammer: oggetto {o['id']}: vdy >= 0, dylim [0, righe in più della fascia]")
        wdy = w.get("dy", [0, 0])
        if wdy[0] != 0 or wdy[1] not in ((3,) if fall else (0,)):
            fail(f"hammer: oggetto {o['id']}: wrap.dy [0, 3] nelle fasce che scendono, [0, 0] nelle altre")
        n = len(an["imgs"])
        per = an["period"]

        def entry(b: int) -> int:
            u = qt - 4 * b - 2                   # pixel percorsi (il centro del gruppo di 4)
            pose = (u * 256 // (per * vpal)) % n
            rows = min(7, max(0, u * vdy // vpal)) if vdy else 0
            return an["imgs"][pose] << 3 | rows
        e = [entry(b) for b in range(qt // 4 + 3)]
        etabs.append(e)
        # all'inizio: q dal json, lo scarto che dà la Y del json (e la posa, se si può)
        q0 = o["x"] + 24 + (24 if big else 0)
        if not 0 < q0 < qt:
            fail(f"hammer: oggetto {o['id']}: all'inizio fuori dallo schermo")
        dy_j = o.get("dy", 0)
        best = None
        for off in range(4):
            ee = e[(q0 >> 2) + off]
            dy = min(fall, off + (ee & 7)) if fall else 0
            sc_ = (abs(dy - dy_j), (ee >> 3) != o["img"], off)
            if best is None or sc_ < best[0]:
                best = (sc_, off)
        off0 = best[1]
        mc = k + MAXB * (jf if big else j)       # la cella di destra (q)
        lc = k + MAXB * j if big else 255        # il pezzo sinistro dei grandi
        if vals[(k, jf if big else j)]["x"] != q0 & 255 or vals[(k, jf if big else j)]["hi"] != q0 >> 8:
            fail(f"hammer: oggetto {o['id']}: X iniziale diversa dal json")
        T["qv"].append(qt - 256)
        T["tx"].append(mc)
        T["lx"].append(lc)
        T["k"].append(k)
        T["by"].append(g["by"][k])
        T["dym"].append(fall)
        T["q0"].append(q0 & 255)
        T["f0"].append((q0 >> 8) << 7 | off0)
        T["d16"].append(16 * m)
        a, b = w.get("delay", [0, 0])
        for _ in range(16):
            px = round(rnd.randint(a, b) * vpal / 256)
            if qt + px > 511:
                fail(f"hammer: oggetto {o['id']}: pausa oltre il registro X 511")
            delays.append(px)
        vt = vpal * 50 / hz
        steps.append(max(1, round(vt / 2)))     # passi in 128 frame
    if len(movers) > 15:
        fail("hammer: troppi mobili")

    # passi nel giro: al più due per frame (il costo di th_tick), ognuno nel frame libero più vicino
    # al suo tempo ideale (un frame o due di scarto: a meno di 1/4 di pixel per frame non si vede)
    def sched(ph: list[float]) -> tuple:
        ev = [[] for _ in range(128)]
        want = sorted(((i + p) * 128 / s, m) for m, (s, p) in enumerate(zip(steps, ph)) for i in range(s))
        err = []
        for t, m in want:
            for d in sorted(range(-4, 5), key=lambda d: (abs(d), d)):
                f = int(t + 0.5 + d) & 127
                if len(ev[f]) < 2 and m not in ev[f]:
                    ev[f].append(m)
                    err.append(abs(round(t) + d - t))
                    break
            else:
                return None
        c = [len(x) for x in ev]
        return (max(err), max(c[f] + c[(f + 1) & 127] for f in range(128)), sum(e * e for e in err)), ev
    best = None
    for _ in range(400):
        r = sched([rnd.random() for _ in movers])
        if r and (best is None or r[0] < best[0]):
            best = r
    if best is None:
        fail(f"hammer ({sc['tv']}): passi che non stanno a due per frame")
    ev = best[1]
    # per frame il primo e il secondo passo ($ff: nessuno); i grandi prima
    ea = [sorted(x, key=lambda m: -m)[0] if x else 255 for x in ev]
    eb = [sorted(x, key=lambda m: -m)[1] if len(x) > 1 else 255 for x in ev]

    def row(name: str, v: list) -> list[str]:
        return [f"{name}:"] + ["    .byte " + ", ".join(str(x) for x in v[i:i + 24]) for i in range(0, len(v), 24)]
    out.append(".macro hm_data")
    for n_, v in T.items():
        out += row(f"hm_{n_}", v)
    out.append("hm_el:")
    out += [f"    .byte <hm_e{m}" for m in range(len(movers))]
    out.append("hm_eh:")
    out += [f"    .byte >hm_e{m}" for m in range(len(movers))]
    out += row("hm_ea", ea) + row("hm_eb", eb) + row("hm_dl", delays)
    for m, e in enumerate(etabs):
        out += row(f"hm_e{m}", e)
    out.append("hm_hlo:")
    out += [f"    .byte <(hm_h{k} - 1)" for k in range(nb)]
    out.append("hm_hhi:")
    out += [f"    .byte >(hm_h{k} - 1)" for k in range(nb)]
    out.append(".endmacro")
    # per fascia: A = T_010 dallo stato (bit 7 di F: il bit 8 di q, cioè il bit alto della cella di
    # destra; il pezzo sinistro di un grande ha il bit alto con q >= 280); X resta
    out.append(".macro hm_hcode")
    for k in range(nb):
        out.append(f"hm_h{k}:")
        out.append(f"    lda #${fix[k]:02x}")
        for m, (kk, j, jf) in enumerate(movers):
            if kk != k:
                continue
            if jf is None:
                out += [f"    ldy TV_F + {m}", "    bpl :+", f"    ora #${1 << HW2[j]:02x}", ":"]
            else:
                out += [f"    ldy TV_GF - HM_NS + {m}", "    bpl :+", f"    ora #${1 << HW2[jf]:02x}",
                        f"    ldy TV_GQL - HM_NS + {m}", "    cpy #24", "    bcc :+", f"    ora #${1 << HW2[j]:02x}", ":"]
        out.append("    rts")
    out.append(".endmacro")
    c = [len(x) for x in ev]
    out.append(f"; passi in un frame al più {max(c)}, in due frame di fila al più {best[0][1]}; media {sum(c) / 128:.2f}; "
               f"scarto dal tempo giusto al più {best[0][0]:.2f} frame")
    return out


def blaster2(sc: dict, g: dict, vals: dict) -> list[str]:
    """BLASTER in formato 2 (scena a 3 celle, tre navi): per fascia una nave di 2 o 3 pezzi ("wrap"
    sulla prua, gli altri pezzi la seguono a +24 e +48; la poppa con la scia che pulsa, "anim" sulla
    poppa), nelle lontane la luce rossa sulla punta ("follow" dx 0, "blink"); stelle ferme nelle
    altre fasce. Stato per nave: q a 9 bit (registro X della poppa), da QT in su fuori dallo schermo a
    destra (l'attesa del json diventa cammino). Un contatore C1 su BGB_L frame (multiplo del giro della
    pulsazione) con la lista degli eventi di quel frame: cambi d'immagine della poppa e passi delle
    navi (velocità arrotondate a un numero intero di passi in BGB_L frame); il lampeggio sugli stessi
    eventi se il suo periodo divide BGB_L, se no un contatore C2. Costanti BGB_*, macro bgb_data."""
    nb = g["nb"]
    ntsc = sc["tv"] == "ntsc"
    f12 = 1.2 if ntsc else 1.0
    rnd = random.Random(sc["seed"] ^ 0xB1A5 ^ (1 if ntsc else 0))
    fix = [0] * nb
    byid = {v["o"]["id"]: (k, j) for (k, j), v in vals.items()}
    ships = []
    for (k, j), v in sorted(vals.items()):
        o = v["o"]
        if "wrap" in o:
            ships.append((k, j))
        elif "follow" not in o:
            if not (v["fx"] and v["fy"] and v["fp"]):
                fail(f"blaster: oggetto {o['id']}: senza wrap né follow, solo stelle ferme")
            fix[k] |= v["hi"] << HW2[j]
        elif byid.get(o["follow"]["obj"], (None,))[0] != k:
            fail(f"blaster: oggetto {o['id']}: segue un oggetto di un'altra fascia")
    if not ships or len(ships) > 3:
        fail(f"blaster ({sc['tv']}): da 1 a 3 navi")
    if len({k for k, _ in ships}) != len(ships):
        fail("blaster: una nave per fascia")
    out = [f"BGB_NS = {len(ships)}"]
    ap = None
    an_len = None
    blink = None
    info = []
    for s, (k, j) in enumerate(ships):
        lead = vals[(k, j)]["o"]
        w = lead["wrap"]
        if lead["vx"] >= 0 or w["hi"] != 320 or lead.get("wait") or "anim" in lead:
            fail(f"blaster: oggetto {lead['id']}: prua con vx < 0, wrap fino a 320, senza attesa né anim")
        fol = {jj: vals[(kk, jj)]["o"] for (kk, jj), vv in vals.items()
               if kk == k and vv["o"].get("follow", {}).get("obj") == lead["id"]}
        pieces = [(j, lead)] + sorted(((jj, o) for jj, o in fol.items() if o["follow"]["dx"] > 0),
                                      key=lambda t: t[1]["follow"]["dx"])
        lights = [(jj, o) for jj, o in fol.items() if o["follow"]["dx"] == 0]
        n = len(pieces)
        if n not in (2, 3) or [o.get("follow", {}).get("dx", 0) for _, o in pieces] != [24 * p for p in range(n)]:
            fail(f"blaster: fascia {k}: la nave vuole 2 o 3 pezzi a 24 pixel l'uno")
        if w["lo"] != -24 * n:
            fail(f"blaster: oggetto {lead['id']}: wrap.lo {w['lo']} invece di {-24 * n}")
        for jj, o in pieces[1:] + lights:
            if o["follow"].get("ddy", 0) != 0 or o.get("dy", 0) != lead.get("dy", 0):
                fail(f"blaster: oggetto {o['id']}: stessa Y della prua")
        for jj, o in pieces[:-1]:
            if not vals[(k, jj)]["fp"]:
                fail(f"blaster: oggetto {o['id']}: solo la poppa cambia immagine")
        st = pieces[-1][1]
        an = st.get("anim")
        if not an or len(an["imgs"]) < 2:
            fail(f"blaster: fascia {k}: la pulsazione (anim) sulla poppa")
        if ap is None:
            ap = an["period"]
            an_len = len(an["imgs"])
        if an["period"] != ap or len(an["imgs"]) != an_len:
            fail("blaster: periodi o lunghezze della pulsazione diversi")
        if len(lights) > 1:
            fail(f"blaster: fascia {k}: al più una luce")
        lt = None
        if lights:
            lj, lo = lights[0]
            bl = lo.get("blink")
            if not bl or not vals[(k, lj)]["fp"]:
                fail(f"blaster: oggetto {lo['id']}: la luce lampeggia (blink), immagine ferma")
            if blink is not None and blink != (bl["period"], bl["on"]):
                fail("blaster: lampeggi diversi")
            blink = (bl["period"], bl["on"])
            lt = (lj, bl.get("t", 0))
        span = g["bands"][k].get("span", 21)
        wdy = w.get("dy", [0, 0])
        if wdy[0] < 0 or wdy[1] > span - 21:
            fail(f"blaster: oggetto {lead['id']}: wrap.dy fuori dalla fascia")
        info.append({"k": k, "pieces": [jj for jj, _ in pieces], "light": lt, "lead": lead, "anim": an,
                     "stern": pieces[-1][0], "dyr": wdy})
    ap_t = round(ap * f12)
    p1 = an_len * ap_t
    if p1 > 255:
        fail(f"blaster ({sc['tv']}): giro della pulsazione oltre 255 frame ({p1})")
    L = p1 * (255 // p1)                         # giro di C1: multiplo del giro della pulsazione
    if blink:
        p2, on = round(blink[0] * f12), round(blink[1] * f12)
        c2 = L % p2 != 0                         # lampeggio sul suo contatore
    else:
        p2, on, c2 = 1, 0, False
    out += [f"BGB_L = {L}", f"BGB_C2 = {int(c2)}", f"BGB_P2 = {p2}"]
    # eventi per valore di C1 (e di C2): (tipo, nave, dato); il valore c vale il frame n = c (mod giro)
    evs: list[list] = [[] for _ in range(L)]
    bev: list[list] = [[] for _ in range(p2)] if c2 else []
    for s, d in enumerate(info):
        ta = round(d["anim"].get("t", 0) * f12)
        imgs = d["anim"]["imgs"]
        for c in range(L):
            if (c + ta) % ap_t == 0:
                idx = (c + ta) % p1 // ap_t
                img = imgs[idx]
                if img != imgs[(idx - 1) % an_len]:
                    evs[c].append(("a", s, d["k"] + MAXB * d["stern"], 96 + img))
        if d["light"]:
            tb = round(d["light"][1] * f12)
            tgt = bev if c2 else evs
            for c in range(p2 if c2 else L):
                if (c + tb) % p2 in (0, on):
                    tgt[c].append(("b", s))
    # passi: Bresenham su L frame, fasi scelte per non sommarsi agli altri eventi
    st_n = [max(1, round(-d["lead"]["vx"] / f12 * L / 256)) for d in info]
    best = None
    for _ in range(400):
        ph = [rnd.randrange(L) for _ in info]
        cnt = [len(e) for e in evs]
        for s, (n_, p) in enumerate(zip(st_n, ph)):
            for c in range(L):
                if ((c + 1 + p) * n_ // L) - ((c + p) * n_ // L):
                    cnt[c] += 1
        sc_ = (max(cnt[c] + cnt[(c + 1) % L] for c in range(L)), max(cnt), sum(x * x for x in cnt))
        if best is None or sc_ < best[0]:
            best = (sc_, ph)
    for s, (n_, p) in enumerate(zip(st_n, best[1])):
        for c in range(L):
            if ((c + 1 + p) * n_ // L) - ((c + p) * n_ // L):
                evs[c].append(("s", s))
    aix, aev = [], [255]
    for c in range(L):
        if not evs[c]:
            aix.append(0)
            continue
        aix.append(len(aev))
        for e in evs[c]:
            if e[0] == "a":
                aev += [e[2], e[3]]              # indice di T_P (< $80), immagine
            elif e[0] == "s":
                aev.append(0x80 | e[1])          # passo della nave
            else:
                aev.append(0xC0 | e[1])          # bordo del lampeggio
        aev.append(255)
    if len(aev) > 255:
        fail(f"blaster ({sc['tv']}): troppi eventi ({len(aev)})")
    bedge = []
    if c2:
        for c in range(p2):
            if len(bev[c]) > 1:
                fail("blaster: due bordi del lampeggio nello stesso frame")
            bedge.append(bev[c][0][1] + 1 if bev[c] else 0)
    # per nave: costanti della fascia, dello stato iniziale, delle pause
    dl, dyt = [], []
    for s, d in enumerate(info):
        k = d["k"]
        n = len(d["pieces"])
        lead = d["lead"]
        qt = 344 + 24 * (n - 1)
        q0 = lead["x"] + 24 + 24 * (n - 1)
        if not 0 < q0 < qt:
            fail(f"blaster: oggetto {lead['id']}: all'inizio fuori dallo schermo")
        for p, jj in enumerate(d["pieces"]):
            r = q0 - 24 * (n - 1 - p)
            if vals[(k, jj)]["x"] != r & 255 or vals[(k, jj)]["hi"] != r >> 8:
                fail(f"blaster: fascia {k}: X iniziale diversa dal json")
        out += [f"BGB_K{s} = {k}", f"BGB_N{s} = {n}", f"BGB_QT{s} = {qt}", f"BGB_FIX{s} = ${fix[k]:02x}",
                f"BGB_BY{s} = {g['by'][k]}", f"BGB_Q0{s} = {q0}"]
        for p, jj in enumerate(d["pieces"]):
            out += [f"BGB_PX{s}_{p} = {k + MAXB * jj}", f"BGB_PB{s}_{p} = ${1 << HW2[jj]:02x}"]
        cells = d["pieces"] + ([d["light"][0]] if d["light"] else [])
        out += [f"BGB_YI{s}_{i} = {k + MAXB * jj}" for i, jj in enumerate(cells)]
        out.append(f"BGB_NY{s} = {len(cells)}")
        if d["light"]:
            lj, tb = d["light"]
            tb = round(tb * f12)
            out += [f"BGB_LX{s} = {k + MAXB * lj}", f"BGB_LB{s} = ${1 << HW2[lj]:02x}",
                    f"BGB_LON{s} = {int(tb % p2 < on)}"]
        else:
            out += [f"BGB_LX{s} = -1", f"BGB_LON{s} = 0"]
        ta = round(d["anim"].get("t", 0) * f12)
        out.append(f"BGB_SP{s} = {96 + d['anim']['imgs'][ta % p1 // ap_t]}")
        out.append(f"BGB_SX{s} = {k + MAXB * d['stern']}")
        a, b = lead["wrap"].get("delay", [0, 0])
        v = -lead["vx"]
        for _ in range(16):
            px = round(rnd.randint(a, b) * v / 256)
            if qt + px > 511:
                fail(f"blaster: oggetto {lead['id']}: pausa oltre il registro X 511")
            dl.append(px)
        y0, y1 = d["dyr"]
        dyt += [g["by"][k] + rnd.randint(y0, y1) for _ in range(16)]

    def row(name: str, v: list) -> list[str]:
        return [f"{name}:"] + ["    .byte " + ", ".join(str(x) for x in v[i:i + 24]) for i in range(0, len(v), 24)]
    out.append(".macro bgb_data")
    out += row("bgb_aix", aix) + row("bgb_aev", aev) + row("bgb_dl", dl) + row("bgb_dyt", dyt)
    if c2:
        out += row("bgb_bedge", bedge)
    out.append(".endmacro")
    cnt = [len(e) for e in evs]
    out.append(f"; eventi in un frame al più {max(cnt)}, in due frame di fila al più {best[0][0]}")
    return out


def omega2(sc: dict, g: dict, vals: dict) -> list[str]:
    """OMEGA in formato 2 (scena a 3 celle): stelle ferme nelle fasce fisse (le scrivono i gestori
    con i loro operandi), disturbi nelle fasce a comparsa ("pop": spente a riposo). Per fascia a
    comparsa: sullo sprite 7 una fetta a caso ("snow" ogni 2 frame), sul 6 la sua metà destra
    (follow a +24, stessa riga), sul 5 i pixel sporchi ("snow" con "strong", ogni 3 frame, solo
    nel cambio di forma). Costanti BGO_* e le macro bgo_tables (valori a caso letti con un indice
    a caso: X con il bit alto, immagini, righe per fascia, durate e attese dei disturbi) e
    bgo_mtab (cambio di forma: acceso o spento frame per frame)."""
    nb = g["nb"]
    hz = 60 if sc["tv"] == "ntsc" else 50
    gl = sc.get("glitch")
    if not gl or gl.get("bands") != 1:
        fail("omega: serve \"glitch\" con un disturbo in una fascia")
    hwcol = sc.get("hwcol", {})
    if any(hwcol.get(str(s)) != 16 for s in (5, 6, 7)):
        fail("omega: gli sprite 5, 6, 7 nel colore del tema (hwcol 16)")
    pop = [k for k in range(nb) if g["bands"][k].get("pop")]
    if not 1 <= len(pop) <= 2:
        fail(f"omega ({sc['tv']}): una o due fasce a comparsa ({len(pop)})")
    if min(gl["morph_bands"], len(pop)) != len(pop):
        fail("omega: il cambio di forma accende tutte le fasce a comparsa")
    sn7 = sn5 = None
    dys = []
    for k in range(nb):
        cells = g["cells"][k]
        if k not in pop:
            for j, o in cells.items():
                if vals[(k, j)]["fx"] is not True or not vals[(k, j)]["fy"] or not vals[(k, j)]["fp"]:
                    fail(f"omega: oggetto {o['id']}: nelle fasce fisse solo stelle ferme")
            continue
        if set(cells) != {0, 1, 2}:
            fail(f"omega: fascia {g['bands'][k]['jb']}: a comparsa vuole gli sprite 5, 6, 7")
        o7, o6, o5 = cells[2], cells[1], cells[0]
        s7, s6, s5 = o7.get("snow"), o6.get("snow"), o5.get("snow")
        if (not s7 or s7.get("strong") or s7["every"] != 2 or "follow" in o7
                or not s6 or o6.get("follow") != {"obj": o7["id"], "dx": 24, "ddy": 0} or s6["every"] != 2
                or not s5 or not s5.get("strong") or s5["every"] != 3 or "follow" in o5):
            fail(f"omega: fascia {g['bands'][k]['jb']}: fetta sul 7, la sua metà sul 6 (follow +24), sporco sul 5")
        if sn7 is None:
            sn7, sn6, sn5 = s7, s6, s5
        elif (s7["lo"], s7["hi"], s7["gimgs"], s6["gimgs"], s5["lo"], s5["hi"], s5["gimgs"]) != \
                (sn7["lo"], sn7["hi"], sn7["gimgs"], sn6["gimgs"], sn5["lo"], sn5["hi"], sn5["gimgs"]):
            fail("omega: le fasce a comparsa vogliono gli stessi disturbi (cambia solo l'altezza)")
        span = g["bands"][k].get("span", 21)
        for s in (s7, s5):
            a, b = s.get("dy", [0, 0])
            if a < 0 or b + 21 > span:
                fail(f"omega: fascia {g['bands'][k]['jb']}: snow.dy fuori dalla fascia")
        dys.append((k, s7.get("dy", [0, 0]), s5.get("dy", [0, 0])))
    if sn7["lo"] < 0 or sn7["hi"] + 48 > 320 or sn5["lo"] < 0 or sn5["hi"] + 24 > 320:
        fail("omega: disturbi fuori dal campo")
    rnd = random.Random(sc["seed"] * 7 + 1)
    n = 64
    x7 = [24 + sn7["lo"] + rnd.randrange(sn7["hi"] - sn7["lo"] + 1) for _ in range(n)]
    x5 = [24 + sn5["lo"] + rnd.randrange(sn5["hi"] - sn5["lo"] + 1) for _ in range(n)]
    p7 = [96 + rnd.choice(sn7["gimgs"]) for _ in range(n)]
    p6 = [96 + rnd.choice(sn6["gimgs"]) for _ in range(n)]
    p5 = [96 + rnd.choice(sn5["gimgs"]) for _ in range(n)]
    h76 = [(x >> 8) << 7 | ((x + 24) >> 8) << 6 for x in x7]
    h5 = [(x >> 8) << 5 for x in x5]
    ys = []
    for k, (a7, b7), (a5, b5) in dys:
        by = g["by"][k]
        ys.append(([by + a7 + rnd.randrange(b7 - a7 + 1) for _ in range(n)],
                   [by + a5 + rnd.randrange(b5 - a5 + 1) for _ in range(n)]))
    if len(ys) == 1:
        ys.append(ys[0])
    sc_t = lambda f: max(1, round(f * hz / 50))
    lens = [sc_t(gl["len"][0] + rnd.randrange(gl["len"][1] - gl["len"][0] + 1)) for _ in range(n)]
    waits = [sc_t(gl["every"][0] + rnd.randrange(gl["every"][1] - gl["every"][0])) for _ in range(n)]
    gband = [rnd.randrange(len(pop)) for _ in range(n)]
    # cambio di forma: il frame t del tema (0 = quello del cambio) è il frame t + 1 dell'arte
    # (morph prima di step): spenti i frame con (t50 // 2) dispari e i 4 di mezzo
    mlen, mid = gl["morph_len"], gl["morph_len"] // 2
    mv = sc_t(mlen) - 1
    on = []
    for t in range(mv):
        t50 = (t + 1) * 50 // hz
        on.append(int(not ((t50 // 2) % 2 == 1 or mid - 2 <= t50 < mid + 2)))
    w0 = sc_t(gl["every"][0])
    seed = (sc["seed"] & 0xFFFF) | 0x100            # (byte alto mai 0: il generatore non si ferma)
    ka, kb = pop[0], pop[-1]
    out = [f"BGO_NP = {len(pop)}", f"BGO_KA = {ka}", f"BGO_KB = {kb}", f"BGO_MA = ${1 << ka:02x}",
           f"BGO_MB = ${1 << kb:02x}", f"BGO_MV = {mv}", f"BGO_W0 = {w0}", f"BGO_SEED = {seed}"]
    if max(waits) >= 32768 or max(lens) > 100:
        fail("omega: attese o durate fuori misura")

    def rows(name: str, v: list[int]) -> list[str]:
        return [f"{name}:"] + ["    .byte " + ", ".join(str(x) for x in v[i:i + 16]) for i in range(0, len(v), 16)]

    out.append(".macro bgo_tables")
    for name, v in (("bgo_x7", [x & 255 for x in x7]), ("bgo_x6", [(x + 24) & 255 for x in x7]),
                    ("bgo_h76", h76), ("bgo_p7", p7), ("bgo_p6", p6), ("bgo_x5", [x & 255 for x in x5]),
                    ("bgo_h5", h5), ("bgo_p5", p5), ("bgo_ya", ys[0][0]), ("bgo_y5a", ys[0][1]),
                    ("bgo_yb", ys[1][0]), ("bgo_y5b", ys[1][1]), ("bgo_len", lens),
                    ("bgo_wl", [w & 255 for w in waits]), ("bgo_wh", [w >> 8 for w in waits]), ("bgo_gb", gband),
                    ("bgo_on", on)):
        out += rows(name, v)
    out.append(".endmacro")
    return out

def guardian2(sc: dict, g: dict, vals: dict) -> list[str]:
    """GUARDIAN in formato 2 (scena a 3 celle): a riposo nessuna fascia accesa (tutte "pop"); da
    ogni colpo di racchetta un cerchio che si allarga ("ripple" con "delay"). In ogni fascia che il
    cerchio raggiunge l'esagono sul fronte (sprite 7), quello dietro (6, "trail") e l'altro punto
    del cerchio (5, "back"), come gen_c64_backdrops.py: per ognuna delle due file della fascia il
    punto del cerchio alla sua altezza, poi la fila con la cella più vicina a quel punto.
    Costanti BGG_* (per fascia k e fila r: centro BGG_YCkr, slot BGG_Skr, Y BGG_Ykr), la macro
    bgg_ttab (per TV, per t = frame dal colpo + 1: raggio, raggio al quadrato, immagini del fronte
    e della scia; la prima fascia per riga del colpo; centri e Y delle file) e bgg_tables
    (quadrati, radici, X delle celle per slot: nel segmento delle immagini)."""
    import math
    from collections import Counter
    nb = g["nb"]
    hz = 60 if sc["tv"] == "ntsc" else 50
    rp = sc.get("ripple")
    if not rp or rp.get("max") != 1:
        fail("guardian: serve \"ripple\" con un'onda sola")
    if nb > 4:
        fail("guardian: al più 4 fasce")
    delay = rp.get("delay", 0)
    lat0 = None
    lev = {}
    for k in range(nb):
        if not g["bands"][k].get("pop"):
            fail(f"guardian: fascia {g['bands'][k]['jb']}: tutte le fasce a comparsa")
        cells = g["cells"][k]
        if set(cells) != {0, 1, 2}:
            fail(f"guardian: fascia {g['bands'][k]['jb']}: servono gli sprite 5, 6, 7")
        for j, role in ((2, "front"), (1, "trail"), (0, "back")):
            o = cells[j]
            la = o.get("lattice")
            if (not la or la.get("src") != "ripple" or la.get("k", 0) or la.get("kk", 0) or la.get("shift", 0)
                    or la.get("fdx") or la.get("fo", 0) or la.get("side") or la.get("shape") != "circle"
                    or la.get("cols") or any(key in o for key in ("snow", "follow", "wrap", "segs", "radial"))):
                fail(f"guardian: oggetto {o['id']}: solo il lattice del ripple (cerchio)")
            want = {"front": (0, 0), "trail": (1, 0), "back": (0, 1)}[role]
            if (la.get("trail", 0), la.get("back", 0)) != want:
                fail(f"guardian: oggetto {o['id']}: sullo sprite {HW2[j]} il {role}")
            key = (la["pitch"], tuple(la["off"]), tuple(map(tuple, la["rows"])), la["step"])
            if lat0 is None:
                lat0 = key
            elif key != lat0:
                fail("guardian: lattice diversi fra le celle")
            if lev.setdefault(role, la["levels"]) != la["levels"]:
                fail("guardian: livelli diversi fra le fasce")
    pitch, offs, rws, step = lat0
    if pitch != 16 or len(rws) != 2 or rws[0][0] != 0:
        fail("guardian: passo 16, due file (la prima in cima alla fascia)")
    if lev["back"] != lev["front"]:
        fail("guardian: l'altro punto con i livelli del fronte")
    f = hz / 50
    v = round(rp["v"] / f)                      # 1/256 di pixel per frame della TV
    life = round(rp["life"] * f)
    # t = frame dal colpo + 1 (1 nel frame del colpo): età dell'arte t - delay, a schermo da 1
    tend = life + delay
    if tend > 120:
        fail("guardian: onda troppo lunga")
    R = [max(0, t - delay) * v // 256 for t in range(tend)]
    if R[-1] > 199:
        fail("guardian: raggio oltre 199")

    def lvl(levels: list[int], t: int) -> int:
        age = t - delay
        if age < 1:
            return 0
        i = round(age / f) // step
        return 96 + levels[i] if i < len(levels) and levels[i] >= 0 else 0

    ip = [lvl(lev["front"], t) for t in range(tend)]
    it = [lvl(lev["trail"], t) for t in range(tend)]
    if any(t > delay and not ip[t] for t in range(tend)):
        fail("guardian: il fronte si spegne prima della fine dell'onda")
    # per fascia K e fila r (indice K + 4 r): centro della fila (riga del campo), V dello slot
    # (TV_V + 2 s: V = hx + 52 - 8 s), base dello slot nelle X (64 s), Y della cella
    yc, vo, sb, yr = [0] * 8, [0] * 8, [0] * 8, [0] * 8
    consts = []
    for k in range(nb):
        jb = g["bands"][k]["jb"]
        for r, (rdy, rsh) in enumerate(rws):
            roff = offs[jb] + rsh
            if roff not in (4, 12, 20):
                fail("guardian: file a 4, 12 o 20 pixel dal passo")
            s = (roff - 4) // 8
            consts += [f"BGG_YC{k}{r} = {g['by'][k] - 50 + rdy + 10}", f"BGG_S{k}{r} = {s}", f"BGG_Y{k}{r} = {g['by'][k] + rdy}"]
            yc[k + 4 * r] = g["by"][k] - 50 + rdy + 10
            vo[k + 4 * r] = 2 * s
            sb[k + 4 * r] = 64 * s
            yr[k + 4 * r] = g["by"][k] + rdy
            if rdy + 21 > g["bands"][k].get("span", 21):
                fail("guardian: fila fuori dalla fascia")
    # la prima fascia (raggiunta entro l'età 2), per riga del colpo / 2: K, o $FF
    r2 = R[min(tend - 1, delay + 2)]
    first = []
    for h2 in range(128):
        ks = set()
        for hy in (2 * h2, 2 * h2 + 1):
            for k in range(nb):
                if any(abs(yc[k + 4 * r] - hy) <= r2 for r in range(2)):
                    ks.add(k)
        if len(ks) > 1:
            fail("guardian: due fasce nella prima onda")
        first.append(ks.pop() if ks else 255)
    out = ["BG_LATCH_HIT = 1", f"BGG_TEND = {tend}", f"BGG_VIS = {delay + 1}"] + consts

    def rows(name: str, vv: list[int]) -> list[str]:
        return [f"{name}:"] + ["    .byte " + ", ".join(str(x) for x in vv[i:i + 16]) for i in range(0, len(vv), 16)]

    out.append(".macro bgg_ttab")
    out += rows("bgg_r", R) + rows("bgg_r2l", [x * x & 255 for x in R]) + rows("bgg_r2h", [x * x >> 8 for x in R])
    out += rows("bgg_ip", ip) + rows("bgg_it", it) + rows("bgg_first", first)
    out += rows("bgg_yc", yc) + rows("bgg_yr", yr)
    out.append(".endmacro")
    # radici (floor, la più frequente nel gruppo): N < 256 esatta; N < 1024 da N >> 2; N < 16384 da
    # N >> 6; oltre da N >> 8
    rmax = max(R)

    def sq(lo: int, sh: int) -> int:
        return Counter(math.isqrt(nn) for nn in range(lo << sh, (lo + 1) << sh)).most_common(1)[0][0]

    s0 = [math.isqrt(nn) for nn in range(256)]
    s1 = [sq(i, 2) for i in range(64, 256)]
    s2 = [sq(i, 6) for i in range(16, 256)]
    s3 = [sq(i, 8) for i in range(64, max(64, (rmax * rmax >> 8)) + 1)]
    # X delle celle per slot s (roff = 4 + 8 s) e indice i = w >> 3 (0-63): X = 16 (i >> 1) + roff - 36;
    # a schermo se 1 <= X <= 343, se no 0; bit alto $E0 (ogni cella prende il suo)
    xl, xh = [], []
    for s in range(3):
        for i in range(64):
            x = 16 * (i >> 1) + 4 + 8 * s - 36
            ok = 1 <= x <= 343
            xl.append(x & 255 if ok else 0)
            xh.append(0xE0 if ok and x >= 256 else 0)
    out.append(".macro bgg_tables")
    out += rows("bgg_sql", [d * d & 255 for d in range(rmax + 1)]) + rows("bgg_sqh", [d * d >> 8 for d in range(rmax + 1)])
    out += rows("bgg_s0", s0) + rows("bgg_s1", s1) + rows("bgg_s2", s2) + rows("bgg_s3", s3)
    out += rows("bgg_xl", xl) + rows("bgg_xh", xh) + rows("bgg_e", [abs(m - 8) for m in range(16)])
    out += rows("bgg_kbit", [1, 2, 4, 8]) + rows("bgg_sb2", [0, 0, 64, 0, 128])
    out.append(".endmacro")
    return out


TW_GAL_DY = 2                        # righe in più della galassia (una riga di dato espansa)
TW_STAR_DY = 3                       # righe in più delle stelle dalla seconda fascia

# dati dei temi: funzione (scena della TV, geometria, valori iniziali) -> righe del .inc
THEME_DATA: dict = {"titan": titan2, "arcade": arcade2, "rush": rush2, "twist": twist2,
                    "hammer": hammer2, "blaster": blaster2, "omega": omega2, "guardian": guardian2}


def main() -> None:
    if len(sys.argv) >= 2 and sys.argv[1] == "--costi":
        costs([Path(a) for a in sys.argv[2:]] or sorted(SCENES.glob("*.json")))
        return
    if len(sys.argv) != 2 or sys.argv[1].startswith("-"):
        # (anche --help o -h: l'uso, senza farne una cartella)
        sys.exit(__doc__)
    out = Path(sys.argv[1])
    out.mkdir(parents=True, exist_ok=True)
    head = "; generato da tools/gen_c64_bgtheme.py: non modificare\n"
    mask = 0
    wrap = []
    for kind, theme in enumerate(kind_themes()):
        if theme is None:
            continue
        scene = json.loads(scene_json(theme).read_text(encoding="utf-8"))
        if scene["kind"] != THEMES.index(theme):
            fail(f"{theme}: tipo {scene['kind']} invece di {THEMES.index(theme)}")
        if scene.get("format") != 2:
            fail(f"{theme}: la scena non è a 3 celle (\"format\": 2)")
        consts, _ = gen2(scene, THEME_DATA.get(theme))
        consts.append(f"BG_IMGUSED = {scene['images']}")  # immagini usate: dopo, i dati del tema (BG_SEG_IMG)
        # parti del motore che solo alcuni temi chiamano: le altre non si assemblano
        src = theme_src(theme).read_text(encoding="utf-8")
        consts += [f"BG_USE_TINIT = {int('jsr bg_tinit' in src)}", f"BG_USE_ROOM = {int('jsr bg_room' in src)}"]
        (out / f"{theme}.inc").write_text(head + "\n".join(consts) + "\n", encoding="utf-8")
        mask |= 1 << kind
        if theme_src(theme).parent != THEME_SRC:
            (out / f"prova_{theme}.s").write_bytes(theme_src(theme).read_bytes())
        wrap += [f".scope bgk{kind}", f"BG_KIND = {kind}", f'.define BG_SEG_RAM "BGB{kind}"',
                 f'.define BG_SEG_ROM "BGR{kind}"', f'.define BG_SEG_IMG "BGI{kind}"', f'.include "{theme}.inc"', '.include "bgeng.s"',
                 f'.include "bg/{theme}.s"' if theme_src(theme).parent == THEME_SRC else f'.include "prova_{theme}.s"', ".ifndef th_init2", "th_init2 = bg_sec", ".endif",
                 ".ifndef BG_ROOM_INIT", "BG_ROOM_INIT = 46", ".endif",
                 ".undefine BG_SEG_RAM", ".undefine BG_SEG_ROM", ".undefine BG_SEG_IMG", ".endscope"]
    if not mask:
        fail("nessun tema (c64/src/bg/<tema>.s con c64/gen/backdrops/<tema>.json)")
    text = head + f"BG_THEMES = %{mask:08b}\n" + "\n".join(wrap) + "\n"
    (out / "bgthemes.s").write_text(text, encoding="utf-8")


if __name__ == "__main__":
    main()
