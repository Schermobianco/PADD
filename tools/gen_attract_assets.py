"""Genera gli asset della sequenza attract (comuni a Python, Rust e MiSTer).

Tutto è definito su uno schermo virtuale 320x240 (la risoluzione del core MiSTer): le
versioni desktop lo ingrandiscono di altezza/240 intorno al centro dello schermo.

Uscite:
  assets/attract/attract.json   tempi (in frame a 60 Hz), posizioni e colori
  assets/attract/*.png          bitmap a 1 bit (bianco su trasparente, da colorare al disegno):
                                logo PADD, testi e cifre in Press Start 2P
                                a 8 px (assets/fonts, SIL OFL 1.1)
  mister/rtl/gen/pong_attract.vh  le stesse bitmap come funzioni ROM Verilog

Con --theme padd77 (tools/mister_theme.py) scrive solo mister/rtl/gen77/pong_attract.vh, dalle bitmap
e dai tempi di PADD 77 in assets/padd77/attract (li fa tools/padd77/gen_attract_77.py).

Uso:  .venv\\Scripts\\python tools\\gen_attract_assets.py [--theme padd77]   (richiede Pillow)
"""

from __future__ import annotations

import json
import sys
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

sys.path.insert(0, str(Path(__file__).resolve().parent))
import mister_theme as theme  # noqa: E402

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "assets" / "attract"
VERILOG = ROOT / "mister" / "rtl" / "gen" / "pong_attract.vh"

W, H = 320, 240

BOOT_LINES = ["PADD  V4.10", "", "RAM ........ OK", "ROM ........ OK", "VIDEO 240P .. OK", "AUDIO ...... OK"]
# PADD 77: la prima riga dell'auto-test con il suo nome e la stessa versione
BOOT_LINES_77 = ["PADD 77" + BOOT_LINES[0][4:]] + BOOT_LINES[1:]
STRINGS = {
    "insert_coin": "INSERT COIN",
    "press_start": "PRESS START",
    "credit": "CREDIT ",
    "free_play": "FREE PLAY",
    "copyright": "© 2026 SCHERMOBIANCO",
    "game_over": "GAME OVER",
    # chi ha vinto, sotto GAME OVER: in due, o contro la CPU
    "p1_wins": "P1 WINS",
    "p2_wins": "P2 WINS",
    "you_win": "YOU WIN",
    "cpu_wins": "CPU WINS",
    # vittoria senza punti dell'avversario: al posto di YOU WIN, o di GAME OVER sopra chi ha vinto
    "perfect": "PERFECT",
    "balls": "BALLS ",
    # modalità della demo, alternate a INSERT COIN / PRESS START
    "mode_classic": "CLASSIC",
    "mode_evo": "EVO",
    "mode_next": "NEXT",
    "mode_challenge": "CHALLENGE",
    **{f"boot_{i}": line for i, line in enumerate(BOOT_LINES) if line},
}

# animazione delle strisce: easeOutBack, con il superamento limitato al 4%
SLIDE_FRAMES = 42


def ease_out_back(x: float) -> float:
    c = 1.6
    return 1 + (c + 1) * (x - 1) ** 3 + c * (x - 1) ** 2


def splash_masks() -> Image.Image:
    """Logo PADD (nero dello splash tra le strisce)."""
    im = Image.open(ROOT / "assets/images/splash.png").convert("RGB")
    small = im.resize((400, 240), Image.NEAREST).crop((40, 0, 360, 240))     # "cover" a 320x240
    px = small.load()
    black = lambda x, y: sum(px[x, y]) < 200
    logo = Image.new("1", (152, 51), 0)
    for y in range(51):
        for x in range(152):
            logo.putpixel((x, y), 1 if black(82 + x, 94 + y) else 0)
    return logo


# NEXT sotto il logo (solo con il tipo di partita NEXT): quattro lettere disegnate a pixel, alte 10 e
# larghe 8 con il tratto da 2 (come PADD), a passo 18. Compaiono una dopo l'altra a righe sfalsate che
# si assestano (`NEXT_*`), poi una riga larga come il logo si allarga dal centro.
NEXT_W, NEXT_H, NEXT_PITCH = 62, 10, 18
NEXT_X, NEXT_Y = 127, 166          # angolo del blocco: l'inchiostro è centrato sul logo (centro a 158)
NEXT_START, NEXT_STEP, NEXT_LETTER_FRAMES = 15, 8, 24
NEXT_LINE_X, NEXT_LINE_Y, NEXT_LINE_HALF, NEXT_LINE_H = 158, 181, 76, 2
NEXT_LINE_START, NEXT_LINE_FRAMES = 54, 22


def next_letter_rows(name: str) -> list[list[int]]:
    rows = []
    for r in range(NEXT_H):
        row = [0] * 8

        def on(a: int, b: int) -> None:
            for x in range(a, b + 1):
                row[x] = 1

        if name == "N":
            on(0, 1)
            on(6, 7)
            a = 2 + round(r * 2 / 9)
            on(a, a + 1)
        elif name == "E":
            on(0, 1)
            if r in (0, 1, 8, 9):
                on(0, 7)
            if r in (4, 5):
                on(0, 6)
        elif name == "X":
            a = round(r * 6 / 9)
            on(a, a + 1)
            on(6 - a, 7 - a)
        elif name == "T":
            on(3, 4)
            if r in (0, 1):
                on(0, 7)
        rows.append(row)
    return rows


def next_mask() -> Image.Image:
    mask = Image.new("1", (NEXT_W, NEXT_H), 0)
    for i, name in enumerate("NEXT"):
        for y, row in enumerate(next_letter_rows(name)):
            for x, v in enumerate(row):
                if v:
                    mask.putpixel((i * NEXT_PITCH + x, y), 1)
    return mask


def next_spec() -> dict:
    """Tempi e tabelle dell'ingresso di NEXT, in interi: lo stesso calcolo su ogni versione.

    Lettera i parte al frame `start + step * i`; per `letter_frames` frame (k = frame - partenza) è a
    righe sfalsate, poi intera. A ogni coppia di frame s = k >> 1 (0..11) la riga y (0..9) c'è se
    `noise[(y*7 + s*29 + i*61) & 255] < present[s]` ed è spostata di `noise[(indice + 131) & 255] %
    (2*amp[s] + 1) - amp[s]` pixel. La riga larga come il logo parte da `line.start` e dopo
    `line.frames` frame è intera: a ogni frame, mezza larghezza `line.half[q]` a destra e a sinistra
    del centro."""
    import random
    rnd = random.Random(7)
    noise = [rnd.randrange(256) for _ in range(256)]
    steps = NEXT_LETTER_FRAMES // 2
    xs = [(2 * s + 1) / NEXT_LETTER_FRAMES for s in range(steps)]
    amp = [round(12 * (1 - x) ** 6) for x in xs]
    present = [min(256, round((0.08 + 0.92 * x) * 256)) for x in xs]
    half = [round(NEXT_LINE_HALF * (1 - (1 - (q + 1) / NEXT_LINE_FRAMES) ** 3)) for q in range(NEXT_LINE_FRAMES)]
    return {"x": NEXT_X, "y": NEXT_Y, "pitch": NEXT_PITCH, "start": NEXT_START, "step": NEXT_STEP,
            "letter_frames": NEXT_LETTER_FRAMES, "amp": amp, "present": present, "noise": noise,
            "line": {"x": NEXT_LINE_X, "y": NEXT_LINE_Y, "h": NEXT_LINE_H, "half": half,
                     "start": NEXT_LINE_START, "frames": NEXT_LINE_FRAMES}}


FONT = ROOT / "assets/fonts/PressStart2P-Regular.ttf"
CELL = 8          # Press Start 2P: celle 8x8, lettere di 7x7 pixel con la colonna e la riga di spazio
# scala delle scritte grandi della fine partita (GAME OVER, YOU WIN, PERFECT): 1 o 2; tutte le altre
# scritte sono a scala 1. Il core MiSTer la legge come BIG_SH (scorrimento: 0 o 1) da pong_attract.vh,
# e la usa anche tools/gen_ending_assets.py (YOU WIN! del finale)
BIG = 2
_FONT = None


def font() -> ImageFont.FreeTypeFont:
    global _FONT
    if _FONT is None:
        _FONT = ImageFont.truetype(str(FONT), CELL)
    return _FONT


def text_mask(text: str) -> Image.Image:
    """Scritta in Press Start 2P a 8 pixel, senza sfumature: un carattere ogni 8 pixel, alta 8 righe
    (le maiuscole nelle prime 7, la virgola scende nell'ottava). La colonna di spazio dopo l'ultimo
    carattere si toglie, così le scritte centrate hanno l'inchiostro al centro; resta se l'ultimo
    carattere è uno spazio (come in "CREDIT ", dove poi viene una cifra)."""
    img = Image.new("1", (CELL * len(text) + CELL, CELL), 0)
    draw = ImageDraw.Draw(img)
    draw.fontmode = "1"
    draw.text((0, 0), text, font=font(), fill=1)
    box = img.getbbox()
    w = CELL * len(text) if text.endswith(" ") else max(CELL * len(text) - 1, box[2] if box else 1)
    return img.crop((0, 0, w, CELL))


def text_masks() -> dict[str, Image.Image]:
    return {name: text_mask(text) for name, text in {**STRINGS, **{f"digit_{d}": str(d) for d in range(10)}}.items()}


def save_mask(mask: Image.Image, path: Path) -> None:
    rgba = Image.new("RGBA", mask.size, (255, 255, 255, 0))
    rgba.putalpha(mask.convert("L").point(lambda v: 255 if v else 0))
    rgba.save(path)


def verilog_rom(name: str, mask: Image.Image) -> str:
    w, h = mask.size
    row_bits = max(1, (h - 1).bit_length())
    lines = [f"localparam {name.upper()}_W = {w};", f"localparam {name.upper()}_H = {h};",
             f"function [{w - 1}:0] {name}_row(input [{row_bits - 1}:0] row);", "    case (row)"]
    for y in range(h):
        bits = "".join("1" if mask.getpixel((x, y)) else "0" for x in range(w))
        if "1" in bits:
            lines.append(f"        {row_bits}'d{y}: {name}_row = {w}'b{bits};")
    lines += [f"        default: {name}_row = {w}'d0;", "    endcase", "endfunction"]
    # pixel acceso a distanza (dx, dy) dall'angolo: uno scostamento negativo, a 10 bit, diventa
    # un numero grande e cade fuori dalla bitmap, quindi basta sottrarre l'origine
    lines += [f"function {name}_lit(input [9:0] dx, input [9:0] dy);",
              f"    reg [{w - 1}:0] r;",
              "    begin",
              f"        r = {name}_row(dy[{row_bits - 1}:0]);",
              f"        {name}_lit = (dx < {w} && dy < {h}) ? r[{w - 1} - dx] : 1'b0;",
              "    end",
              "endfunction"]
    return "\n".join(lines) + "\n"


# scritte della fine partita che il core MiSTer anima lettera per lettera (`verilog_letters`)
LETTER_TEXTS = ["game_over", "p1_wins", "p2_wins", "you_win", "cpu_wins", "perfect"]


def verilog_letters(name: str, mask: Image.Image) -> str:
    """Lettere di una scritta, come `letters` di rust/game/src/attract.rs: gruppi di colonne accese
    separati da colonne vuote. `<nome>_l0(i)` è la prima colonna della lettera i, `<nome>_l1(i)` la
    colonna dopo l'ultima; oltre l'ultima lettera valgono quanto la larghezza."""
    w, h = mask.size
    spans, start = [], None
    for x in range(w + 1):
        lit = x < w and any(mask.getpixel((x, y)) for y in range(h))
        if lit and start is None:
            start = x
        elif not lit and start is not None:
            spans.append((start, x))
            start = None
    lines = [f"localparam {name.upper()}_LETTERS = {len(spans)};"]
    for k, label in ((0, "l0"), (1, "l1")):
        lines += [f"function [6:0] {name}_{label}(input [3:0] i);", "    case (i)"]
        lines += [f"        4'd{i}: {name}_{label} = 7'd{s[k]};" for i, s in enumerate(spans)]
        lines += [f"        default: {name}_{label} = 7'd{w};", "    endcase", "endfunction"]
    return "\n".join(lines) + "\n"


def verilog_table(name: str, values: list[int], index_bits: int) -> str:
    lines = [f"function [8:0] {name}(input [{index_bits - 1}:0] i);", "    case (i)"]
    lines += [f"        {index_bits}'d{i}: {name} = 9'd{v};" for i, v in enumerate(values)]
    lines += [f"        default: {name} = 9'd{values[-1]};", "    endcase", "endfunction"]
    return "\n".join(lines) + "\n"


def verilog_timing(spec: dict, ease: list[int]) -> str:
    """Tempi in frame e tabelle precalcolate: l'hardware non deve dividere né moltiplicare."""
    fr, b, st, lg, t = spec["frames"], spec["boot"], spec["stripes"], spec["logo"], spec["title"]
    values = {
        "AT_BOOT_FRAMES": fr["boot"], "AT_STRIPES_FRAMES": fr["stripes"], "AT_LOGO_FRAMES": fr["logo"],
        "AT_TITLE_FRAMES": fr["title"], "AT_DEMO_FRAMES": fr["demo"], "AT_GAME_OVER_FRAMES": fr["game_over"],
        "AT_BOOT_X": b["x"], "AT_BOOT_Y": b["y"], "AT_BOOT_STEP": b["line_step"], "AT_BOOT_LINE_FRAMES": b["line_frames"],
        "AT_BOOT_GRID_FROM": b["grid_from"],
        # reciproco (2^16 / frame per riga, per eccesso): frame / line_frames = frame * R >> 16
        "AT_BOOT_LINE_RECIP": -(-65536 // b["line_frames"]), "AT_STRIPE_START_STEP": st["start_step"], "AT_SLIDE_LAST": len(ease) - 1,
        "AT_STRIPE_H": st["height"], "AT_LOGO_X": lg["x"], "AT_LOGO_Y": lg["y"], "AT_WIPE_FRAMES": lg["wipe_frames"],
        "AT_FLASH_FRAMES": lg["flash_frames"],
        "AT_LABEL_Y": t["label_y"], "AT_CREDIT_Y": t["credit_y"], "AT_COPYRIGHT_Y": t["copyright_y"],
        "AT_LABEL_FROM": t["label_from"], "AT_BLINK_PERIOD": t["blink_period"], "AT_BLINK_ON": t["blink_on"],
        "AT_DEMO_LABEL_Y": spec["demo"]["label_y"], "AT_GAME_OVER_Y": spec["game_over"]["label_y"],
        "AT_WINNER_Y": spec["game_over"]["winner_y"], "AT_GAME_OVER_BLACK": spec["game_over"]["black_frames"],
        # suoni di NEXT: un colpo a ogni lettera, un lampo alla riga
        "AT_NEXT_START": spec["next"]["start"], "AT_NEXT_STEP": spec["next"]["step"],
        "AT_NEXT_LINE_START": spec["next"]["line"]["start"],
    }
    lines = [f"localparam integer {k} = {v};" for k, v in values.items()]
    lines += [f"localparam integer AT_STRIPE_ROW_{i} = {r};" for i, r in enumerate(st["rows"])]
    out = "\n".join(lines) + "\n"
    # strisce: bordo destro di quella sinistra e bordo sinistro di quella destra a ogni frame
    slide_bits = (len(ease) - 1).bit_length()
    out += verilog_table("stripe_left_end", [round(st["left_end"] * v / 1000) for v in ease], slide_bits)
    out += verilog_table("stripe_right_start", [round(W - (W - st["right_start"]) * v / 1000) for v in ease], slide_bits)
    # righe del logo già disegnate durante il raster
    wipe_bits = (lg["wipe_frames"] - 1).bit_length()
    out += verilog_table("logo_wipe_rows", [51 * f // lg["wipe_frames"] for f in range(lg["wipe_frames"])], wipe_bits)
    return out


def main() -> None:
    OUT.mkdir(parents=True, exist_ok=True)
    logo = splash_masks()
    texts = text_masks()
    images = {"logo": logo, "next": next_mask(), **texts}
    for name, mask in images.items():
        save_mask(mask, OUT / f"{name}.png")

    ease = [round(min(ease_out_back(k / SLIDE_FRAMES), 1.04) * 1000) if k else 0 for k in range(SLIDE_FRAMES + 1)]
    spec = {
        "screen": [W, H],
        "colors": {"yellow": [255, 210, 37], "black": [0, 0, 0], "white": [255, 255, 255],
                   "phosphor": [212, 247, 200], "gray": [180, 180, 180]},
        "frames": {"boot": 288, "stripes": 144, "logo": 132, "title": 480, "demo": 1200, "game_over": 180},
        "boot": {"lines": [f"boot_{i}" if line else None for i, line in enumerate(BOOT_LINES)],
                 "x": 40, "y": 60, "line_step": 14, "line_frames": 30, "cursor": [5, 8], "cursor_period": 20,
                 "grid_from": 228, "grid_step": 16},
        "stripes": {"rows": [96, 115, 134], "height": 12, "left_end": 75, "right_start": 241,
                    "start_step": 12, "slide": ease},
        "logo": {"x": 82, "y": 94, "wipe_frames": 84, "flash_frames": 3},
        "title": {"label_y": 172, "label_scale": 1, "credit_y": 204, "copyright_y": 222,
                  "blink_period": 60, "blink_on": 37, "label_from": 54,
                  "ball": {"x": 10, "y": 60, "vx": 1.6, "vy": 1.1667, "size": 4}},
        "next": next_spec(),
        "demo": {"label_y": 112, "box_pad": 6, "credit_x": 8, "credit_y": 6},
        # black_frames: dopo la chiusura del GAME OVER lo schermo resta nero (Rust e MiSTer)
        "game_over": {"label_y": 112, "winner_y": 132, "black_frames": 120},
        "texts": {name: list(mask.size) for name, mask in images.items()},
    }
    (OUT / "attract.json").write_text(json.dumps(spec, indent=2) + "\n", encoding="utf-8")

    VERILOG.write_text(verilog_text(spec, images, ease), encoding="utf-8")
    print(f"{len(images)} bitmap in {OUT}; tabella delle strisce {ease}")


def verilog_text(spec: dict, images: dict[str, Image.Image], ease: list[int], head: str = "") -> str:
    parts = ["// Generato da tools/gen_attract_assets.py: non modificare a mano.\n" + head,
             f"// scala dei titoli grandi: 1 << BIG_SH\nlocalparam integer BIG_SH = {BIG.bit_length() - 1};\n",
             verilog_timing(spec, ease)]
    parts += [verilog_rom(name, mask) for name, mask in images.items() if not name.startswith("digit_")]
    parts += [verilog_letters(name, images[name]) for name in LETTER_TEXTS]
    return "\n".join(parts)


def load_mask(path: Path) -> Image.Image:
    """Bitmap a 1 bit da un PNG di save_mask (bianco su trasparente): acceso dove l'alfa c'è."""
    alpha = Image.open(path).convert("RGBA").split()[-1]
    return alpha.point(lambda v: 255 if v else 0).convert("1")


def main_77() -> None:
    """PADD 77: pong_attract.vh in mister/rtl/gen77 dalle bitmap e dai tempi di assets/padd77/attract.
    Il segnaposto ATTRACT_77 fa fallire la sintesi del core 77 se trovasse il file di PADD."""
    src = ROOT / "assets" / "padd77" / "attract"
    spec = json.loads((src / "attract.json").read_text(encoding="utf-8"))
    images = {name: load_mask(src / f"{name}.png") for name in spec["texts"]}
    for name, size in spec["texts"].items():
        assert list(images[name].size) == size, (name, images[name].size, size)
    head = "// PADD 77 (--theme padd77): assets/padd77/attract, tools/padd77/gen_attract_77.py\n" \
           "localparam integer ATTRACT_77 = 1;\n"
    theme.GEN.mkdir(parents=True, exist_ok=True)
    out = theme.GEN / "pong_attract.vh"
    out.write_text(verilog_text(spec, images, spec["stripes"]["slide"], head), encoding="utf-8", newline="\n")
    print(f"{len(images)} bitmap da {src}; logo {images['logo'].size} -> {out}")


if __name__ == "__main__":
    main_77() if theme.P77 else main()
