"""La storia di PADD sul C64 (docs/it/storia.md, assets/story/story.json): illustrazioni, testi e
tempi per c64/src/story.s.

Due passi:

    python tools/gen_c64_story.py convert   # originali -> assets/story/c64/*.png (una volta)
    python tools/gen_c64_story.py           # assets/story/c64 + story.json -> c64/gen/story.*

convert: le illustrazioni in bitmap multicolor 160x176 (pixel doppi: il PNG è largo 320 con le
coppie uguali, come i ritratti di assets/characters/portraits/c64mc, con il blocco tEXt "c64mode"
per l'editor del C64), dagli originali grandi (local/story/*.png, local/omega-ending/*.jpg: non sono nel
repository, quindi questo passo si fa solo dove ci sono). Ritaglio "A" scelto con l'utente
(2026-12-01): tutta la larghezza, tagliate sopra e sotto al rapporto dello schermo (320x176) a
un'altezza scelta immagine per immagine, poi la metà dei pixel in larghezza; in ogni cella 4x8 il
nero dello sfondo e al più 3 colori della tavolozza Colodore, con il retino ordinato. Due modi di
confrontare i colori, scelti immagine per immagine: RGB pesato (come local/story/c64.py) o CIELAB.
Un PNG ritoccato a mano (blocco tEXt "c64edit") resta com'è.

Il resto (a ogni build): c64/gen/story.bin, i banchi della cartuccia da ST_BANK (src/ef.inc), 16 KB
l'uno (ROML e ROMH come pagine $80-$BF):
- uno per illustrazione (ST_IMAGES, nell'ordine di IMAGES): la bitmap delle righe di celle 0-21 da
  $8000 (7040 byte), i colori dello schermo da $9C00 e quelli della RAM del colore da $A000 (880
  byte l'uno, una cella per byte, nell'ordine dello schermo); nel banco del rack anche i colori
  del rack spento (stessa bitmap: viola -> grigio scuro, bianco e grigio chiaro -> grigio) da $A400
  e $A800;
- ST_CODE_REL: il codice (src/story.s, segmenti STCODE, STCODE2...: un blocco da 1 KB per scena,
  da $8000; li mette lì tools/make_crt.py) e da $9000 i testi;
- ST_CARD_REL e il dopo: i ritratti della scheda dell'avversario (assets/characters/portraits/
  c64mc, 11x13 celle), due per banco, ognuno in 26 pagine: la bitmap delle righe di celle 0-13 a
  tutta larghezza (il ritratto nelle righe 1-13, colonne 14-24), i colori dello schermo e della RAM
  del colore (1024 byte l'uno, zero fuori dal ritratto), da copiare a pagine intere.
c64/gen/story.inc: banchi, indirizzi dei testi e tempi.

Testi (identici a story.json, righe al più di 36 caratteri): blocchi di righe [riga, colonna,
colore, lunghezza, caratteri ASCII...], finiti da uno 0. Le righe stanno in fondo allo schermo
(righe di celle 22-24, l'ultima riga sempre la 24) e centrate.

Tempi: story.json li dà in frame a 60 Hz; sul C64 le scene vanno a 50 frame al secondo (anche
sull'NTSC, fuori dalla partita): n * 50 / 60, arrotondato.
"""
from __future__ import annotations

import itertools
import json
import os
import sys
from pathlib import Path

import numpy as np
from PIL import Image
from PIL.PngImagePlugin import PngInfo

ROOT = Path(__file__).resolve().parent.parent
STORY = ROOT / "assets" / "story"
OUT_PNG = STORY / "c64"
GEN = ROOT / "c64" / "gen"
PORTRAITS = ROOT / "assets" / "characters" / "portraits" / "c64mc"

# tavolozza Colodore (come tools/gen_portraits.py)
PAL = np.array([
    (0x00, 0x00, 0x00), (0xFF, 0xFF, 0xFF), (0x96, 0x28, 0x2E), (0x5B, 0xD6, 0xCE),
    (0x9F, 0x2D, 0xAD), (0x41, 0xB9, 0x36), (0x27, 0x24, 0xC4), (0xEF, 0xF3, 0x47),
    (0x9F, 0x48, 0x15), (0x5E, 0x35, 0x00), (0xDA, 0x5F, 0x66), (0x47, 0x47, 0x47),
    (0x78, 0x78, 0x78), (0x91, 0xFF, 0x84), (0x68, 0x64, 0xFF), (0xAE, 0xAE, 0xAE)], float)
MC_MODE = json.dumps({"v": 1, "mode": "mb", "gx": 0, "gy": 0, "cw": 8, "ch": 8, "bg": 0})

# nome: (originale, altezza del taglio da 0 = in alto a 1 = in basso, confronto dei colori)
IMAGES = {
    "intro_glass": ("local/story/intro_glass.png", 0.75, "rgb"),
    "intro_omega": ("local/story/intro_omega.png", 0.5, "lab"),
    "intro_group": ("assets/characters/group_locked.jpg", 0.5, "rgb"),
    "ending_arcade": ("local/story/ending_arcade.png", 0.25, "lab"),
    "ending_titan": ("local/story/ending_titan.png", 0.25, "rgb"),
    "ending_hammer": ("local/story/ending_hammer.png", 0.375, "lab"),
    "ending_twist": ("local/story/ending_twist.png", 0.375, "rgb"),
    "ending_blaster": ("local/story/ending_blaster.png", 0.75, "lab"),
    "ending_rush": ("local/story/ending_rush.png", 0.625, "rgb"),
    "ending_guardian": ("local/story/ending_guardian.png", 0.75, "rgb"),
    "omega_plug": ("local/omega-ending/presa_gemini.jpg", 0.5, "lab"),
    "omega_rack": ("local/omega-ending/rack_acceso_gemini.jpg", 0.5, "lab"),
}
KINDS = ["arcade", "titan", "hammer", "twist", "blaster", "rush", "guardian"]   # PaddleKind
CARDS = KINDS + ["omega"]
# il rack spento: i colori che cambiano (circuiti e occhio viola, il bianco dell'occhio)
RACK_OFF = {4: 11, 1: 12, 15: 12}

W, H = 160, 176                 # pixel multicolor dell'illustrazione
ROWS, COLS = H // 8, 40         # 22 righe di celle
CELLS = ROWS * COLS             # 880

BANKS_IMAGES = len(IMAGES)
CODE_SIZE = 0x1000              # banco del codice: 4 blocchi da 1 KB (src/story.s), poi i testi
CARD_BM_PAGES = 18              # la bitmap delle righe di celle 0-13 (4480 byte), poi 4 + 4 dei colori
CARD_PAGES = CARD_BM_PAGES + 8
CARD_ROW0, CARD_COL0, CARD_W, CARD_H = 1, 14, 11, 13
CARDS_PER_BANK = 2

# colori del C64 delle righe (story.json): bianco, giallo, il colore del personaggio, il viola di
# OMEGA; i personaggi come kind_col di src/video.s
COL = {"white": 1, "yellow": 7, "omega": 4, "grey": 12}
KIND_COL = {"arcade": 7, "titan": 8, "hammer": 2, "twist": 4, "blaster": 5, "rush": 3, "guardian": 14, "omega": 4}


# ------------------------------------------------------------------ conversione

BAYER = np.array([[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]]) / 16.0 - 0.5
W8 = np.array([0.30, 0.59, 0.11])
TRIPLES = np.array(list(itertools.combinations(range(1, 16), 3)))


def lab(rgb: np.ndarray) -> np.ndarray:
    """sRGB (0-255) -> CIELAB (D65)."""
    c = rgb / 255.0
    c = np.where(c > 0.04045, ((c + 0.055) / 1.055) ** 2.4, c / 12.92)
    m = np.array([[0.4124, 0.3576, 0.1805], [0.2126, 0.7152, 0.0722], [0.0193, 0.1192, 0.9505]])
    xyz = c @ m.T / np.array([0.95047, 1.0, 1.08883])
    f = np.where(xyz > 0.008856, np.cbrt(xyz), 7.787 * xyz + 16 / 116)
    return np.stack([116 * f[..., 1] - 16, 500 * (f[..., 0] - f[..., 1]), 200 * (f[..., 1] - f[..., 2])], -1)


def solve(img: np.ndarray, mode: str) -> np.ndarray:
    """Pixel multicolor (h x w x 3) -> indici dei colori del C64: per cella 4x8 il nero e i 3 colori
    che sbagliano meno, con il retino ordinato (24 in RGB, 16 in CIELAB)."""
    h, w, _ = img.shape
    yy, xx = np.mgrid[0:h, 0:w]
    img = np.clip(img + (24.0 if mode == "rgb" else 16.0) * BAYER[yy % 4, xx % 4][..., None], 0, 255)
    if mode == "lab":
        dist = ((lab(img)[:, :, None, :] - lab(PAL)[None, None]) ** 2).sum(-1)
    else:
        dist = (((img[:, :, None, :] - PAL[None, None]) ** 2) * W8).sum(-1)
    out = np.zeros((h, w), int)
    cand = np.concatenate([np.zeros((len(TRIPLES), 1), int), TRIPLES], 1)
    for cy in range(0, h, 8):
        for cx in range(0, w, 4):
            dcell = dist[cy:cy + 8, cx:cx + 4].reshape(-1, 16)
            best = cand[dcell[:, cand].min(2).sum(0).argmin()]
            out[cy:cy + 8, cx:cx + 4] = best[dcell[:, best].argmin(1)].reshape(8, 4)
    return out


def source(path: str) -> Image.Image:
    im = Image.open(ROOT / path).convert("RGB")
    if path.endswith("group_locked.jpg"):
        # il gruppo ha i bordi neri: si ritaglia prima il contenuto
        im = im.crop(im.convert("L").point(lambda v: 255 if v > 40 else 0).getbbox())
    return im


def fit(im: Image.Image, w: int, h: int, dy: float) -> np.ndarray:
    """Ritaglio al rapporto w:h (centrato in x, a dy in y) e riduzione."""
    sw, sh = im.size
    if sw * h > sh * w:
        nw = sh * w // h
        im = im.crop(((sw - nw) // 2, 0, (sw - nw) // 2 + nw, sh))
    else:
        nh = sw * h // w
        y0 = int((sh - nh) * dy)
        im = im.crop((0, y0, sw, y0 + nh))
    return np.asarray(im.resize((w, h), Image.LANCZOS))


def hand_edited(path: Path) -> bool:
    return path.exists() and "c64edit" in Image.open(path).info


def convert() -> None:
    OUT_PNG.mkdir(parents=True, exist_ok=True)
    for name, (src, dy, mode) in IMAGES.items():
        path = OUT_PNG / f"{name}.png"
        if hand_edited(path):
            print(f"{path.name}: ritoccato a mano, resta com'è")
            continue
        if not (ROOT / src).exists():
            sys.exit(f"{src}: manca l'originale (non è nel repository)")
        # prima il rapporto dello schermo (320x176), poi la metà dei pixel in larghezza
        wide = fit(source(src), 2 * W, H, dy)
        half = np.asarray(Image.fromarray(wide).resize((W, H), Image.LANCZOS)).astype(float)
        idx = np.repeat(solve(half, mode), 2, axis=1).astype(np.uint8)
        im = Image.fromarray(idx, "P")
        im.putpalette([int(v) for v in PAL.reshape(-1)] + [0] * (768 - 48))
        info = PngInfo()
        info.add_text("c64mode", MC_MODE)
        im.save(path, optimize=True, pnginfo=info)
        print(f"{path.relative_to(ROOT)}: {src}, taglio {dy}, {mode}")


# ------------------------------------------------------------------ banchi

def mc_cells(idx: np.ndarray) -> tuple[bytes, bytes, bytes]:
    """Indici (h x 2w, coppie uguali) -> bitmap, colori dello schermo e della RAM del colore, una
    cella 4x8 per volta (bitmap nell'ordine del VIC: cella per cella, 8 righe). %01 il nibble alto
    dello schermo, %10 il basso, %11 la RAM del colore; %00 il nero dello sfondo."""
    h, w2 = idx.shape
    if (idx[:, 0::2] != idx[:, 1::2]).any():
        raise ValueError("pixel non doppi")
    px = idx[:, 0::2]
    rows, cols = h // 8, px.shape[1] // 4
    bitmap, screen, cram = bytearray(), bytearray(), bytearray()
    for r in range(rows):
        for c in range(cols):
            cell = px[r * 8:r * 8 + 8, c * 4:c * 4 + 4]
            colors = sorted(set(int(v) for v in cell.reshape(-1)) - {0})
            if len(colors) > 3:
                raise ValueError(f"cella {r},{c}: {len(colors)} colori oltre il nero")
            colors += [0] * (3 - len(colors))
            code = {0: 0, colors[0]: 1, colors[1]: 2, colors[2]: 3} if colors[0] else {0: 0}
            for line in cell:
                b = 0
                for v in line:
                    b = b << 2 | code[int(v)]
                bitmap.append(b)
            screen.append(colors[0] << 4 | colors[1])
            cram.append(colors[2])
    return bytes(bitmap), bytes(screen), bytes(cram)


def load_png(path: Path, w: int, h: int) -> np.ndarray:
    im = Image.open(path)
    if im.mode != "P" or im.size != (w, h):
        sys.exit(f"{path}: serve un PNG a tavolozza {w}x{h} (convert)")
    idx = np.asarray(im)
    if idx.max() > 15:
        sys.exit(f"{path}: colori oltre il 15")
    return idx


def image_bank(name: str) -> bytes:
    bitmap, screen, cram = mc_cells(load_png(OUT_PNG / f"{name}.png", 2 * W, H))
    bank = bytearray(0x4000)
    bank[0:len(bitmap)] = bitmap
    bank[0x1C00:0x1C00 + CELLS] = screen
    bank[0x2000:0x2000 + CELLS] = cram
    if name == "omega_rack":
        off = lambda v: RACK_OFF.get(v, v)    # noqa: E731
        bank[0x2400:0x2400 + CELLS] = bytes(off(b >> 4) << 4 | off(b & 15) for b in screen)
        bank[0x2800:0x2800 + CELLS] = bytes(off(b) for b in cram)
    return bytes(bank)


def card_image(kind: str) -> bytes:
    """Ritratto della scheda, CARD_PAGES pagine: la bitmap delle righe di celle 0-13 a tutta
    larghezza (il ritratto nelle righe 1-13, colonne 14-24; si copia a pagine intere dalla riga 0),
    poi i colori dello schermo intero e della RAM del colore (zero fuori dal ritratto)."""
    idx = load_png(PORTRAITS / f"{kind}.png", 8 * CARD_W, 8 * CARD_H)
    bitmap, screen, cram = mc_cells(idx)
    full_b = bytearray(CARD_BM_PAGES * 256)
    full_s, full_c = bytearray(1024), bytearray(1024)
    for r in range(CARD_H):
        for c in range(CARD_W):
            cell = r * CARD_W + c
            at = (CARD_ROW0 + r) * COLS + CARD_COL0 + c
            full_b[at * 8:at * 8 + 8] = bitmap[cell * 8:cell * 8 + 8]
            full_s[at] = screen[cell]
            full_c[at] = cram[cell]
    assert (CARD_ROW0 + CARD_H) * 320 <= len(full_b)
    return bytes(full_b + full_s + full_c)


def frames(n: int) -> int:
    """Frame a 60 Hz -> frame a 50 Hz, allo stesso tempo."""
    return (n * 50 + 30) // 60


def line_block(lines: list[tuple[int, str]], bottom: int = 24) -> bytes:
    """Righe (colore, testo) centrate, l'ultima nella riga di celle `bottom`."""
    out = bytearray()
    for i, (color, text) in enumerate(lines):
        assert len(text) <= 36 and all(32 <= ord(ch) < 96 for ch in text), text
        row = bottom - (len(lines) - 1 - i)
        out += bytes([row, (40 - len(text)) // 2, color, len(text)]) + text.encode("ascii")
    return bytes(out + b"\0")


def ink(name: str, accent: int) -> int:
    return accent if name == "accent" else COL[name]


def build() -> None:
    spec = json.loads((STORY / "story.json").read_text(encoding="utf-8"))
    bank_images = b"".join(image_bank(name) for name in IMAGES)
    # testi: dopo i blocchi di codice nel banco del codice
    texts = bytearray()
    consts: list[str] = []

    def put(label: str, data: bytes) -> None:
        consts.append(f"{label} = ${0x8000 + CODE_SIZE + len(texts):04X}")
        texts.extend(data)

    names = list(IMAGES)
    for i, page in enumerate(spec["intro"]):
        put(f"ST_INTRO{i}", line_block([(COL[c], t) for c, t in page["lines"]]))
    # scheda: le righe di JOB e HOME (etichetta grigia, valore bianco) subito, poi la frase
    for i, kind in enumerate(CARDS):
        card = spec["cards"][kind]
        fixed = bytearray()
        for row, (label, value) in ((18, ("JOB:", card["job"])), (19, ("HOME:", card["home"]))):
            text = f"{label} {value}"
            col = (40 - len(text)) // 2
            fixed += bytes([row, col, COL["grey"], len(label)]) + label.encode("ascii")
            fixed += bytes([row, col + len(label) + 1, COL["white"], len(value)]) + value.encode("ascii")
        put(f"ST_CARD_FIXED{i}", bytes(fixed + b"\0"))
        put(f"ST_CARD_QUOTE{i}", line_block([(KIND_COL[kind], card["quote"][0]), (COL["white"], card["quote"][1])]))
        # il nome a lettere grandi: colore (nel nibble alto: giallo, OMEGA viola), lettere, ASCII
        name = kind.upper()
        put(f"ST_CARD_NAME{i}", bytes([(COL["omega"] if kind == "omega" else COL["yellow"]) << 4, len(name)]) + name.encode("ascii"))
    # la copia di OMEGA (contro il proprio personaggio): la prima riga nel colore del personaggio,
    # che mette il codice (colore 0 = quello della scheda)
    put("ST_CARD_MIRROR", line_block([(0, spec["mirror"][0]), (COL["white"], spec["mirror"][1])]))
    for i, kind in enumerate(KINDS):
        put(f"ST_ENDING{i}", line_block([(ink(c, KIND_COL[kind]), t) for c, t in spec["endings"][kind]]))
    put("ST_PLUG", line_block([(ink(c, 4), t) for c, t in spec["omega_ending"]["plug"]]))
    put("ST_RACK", line_block([(ink(c, 4), t) for c, t in spec["omega_ending"]["rack"]]))
    if CODE_SIZE + len(texts) > 0x4000:
        sys.exit("testi oltre il banco del codice")
    code_bank = bytearray(0x4000)
    code_bank[CODE_SIZE:CODE_SIZE + len(texts)] = texts
    cards = b"".join(card_image(k) for k in CARDS)
    card_banks = bytearray()
    for i in range(0, len(CARDS), CARDS_PER_BANK):
        chunk = cards[i * CARD_PAGES * 256:(i + CARDS_PER_BANK) * CARD_PAGES * 256]
        card_banks += chunk.ljust(0x4000, b"\0")
    data = bank_images + bytes(code_bank) + bytes(card_banks)
    GEN.mkdir(parents=True, exist_ok=True)
    (GEN / "story.bin").write_bytes(data)
    # costanti
    inc = [
        "; La storia sul C64: generato da tools/gen_c64_story.py, non modificare.",
        f"ST_IMAGES     = {len(IMAGES)}",
        f"ST_BANKS      = {len(data) // 0x4000}",
        f"ST_CODE_REL   = {BANKS_IMAGES}            ; banco del codice e dei testi (da ST_BANK)",
        f"ST_CARD_REL   = {BANKS_IMAGES + 1}            ; ritratti della scheda, {CARDS_PER_BANK} per banco",
        f"ST_CARD_PAGES = {CARD_PAGES}",
        f"ST_CARD_BM_PAGES = {CARD_BM_PAGES}",
        f"ST_CARDS_PER_BANK = {CARDS_PER_BANK}",
        f"ST_CARD_ROW0  = {CARD_ROW0}",
        f"ST_CARD_COL0  = {CARD_COL0}",
        f"ST_CARD_W     = {CARD_W}",
        f"ST_CARD_H     = {CARD_H}",
    ]
    inc += [f"ST_IMG_{n.upper()} = {i}" for i, n in enumerate(names)]
    inc.append("; pagine dell'introduzione: l'illustrazione di ognuna")
    inc.append(".define ST_INTRO_IMG " + ", ".join(str(names.index(p["image"])) for p in spec["intro"]))
    inc.append(f"ST_INTRO_PAGES = {len(spec['intro'])}")
    inc += consts
    # le righe sotto WARNING! (a caratteri, src/story.s: warn_lines)
    (ca, ta), (cb, tb) = spec["warning"]
    assert (ca, cb) == ("white", "omega"), "allarme: la prima riga bianca, la seconda di OMEGA"
    inc += [
        "; le righe sotto WARNING! (bianca, poi viola)",
        f'.define ST_WARN_A "{ta}"',
        f'.define ST_WARN_B "{tb}"',
        f"ST_WARN_A_LEN = {len(ta)}",
        f"ST_WARN_B_LEN = {len(tb)}",
    ]
    inc += [
        "; tempi in frame a 50 Hz (story.json a 60 Hz, n * 50 / 60)",
        f"ST_PAGE_FRAMES   = {frames(spec['page_frames'])}",
        f"ST_CARD_FRAMES   = {frames(spec['card_frames'])}",
        f"ST_ENDING_FRAMES = {frames(spec['ending_frames'])}",
        f"ST_UNPLUG_FRAMES = {frames(spec['unplug_frames'])}",
        f"ST_RACK_AT       = {frames(spec['rack_at'])}",
        f"ST_WARNING_FRAMES = {frames(spec['warning_frames'])}",
        f"ST_TYPE_AT       = {frames(spec['type_at'])}",
        f"ST_CARD_TYPE_AT  = {frames(spec['card_type_at'])}",
        f"ST_CARD_SKIP     = {frames(60)}             ; Start salta la scheda dopo un secondo (CARD_SKIP_AFTER)",
        f"ST_PLUG_TYPE_AT  = {frames(14)}             ; ending_ui.rs: PLUG_TYPE_AT",
        f"ST_RACK_TYPE_AT  = {frames(36)}             ; ending_ui.rs: RACK_TYPE_AT",
        "ST_RACK_OFF_AT   = 85             ; il rack si spegne (solo sul C64: celle a caso verso i colori spenti)",
        "; le lettere escono 3 ogni 5 frame (char_frames = 2 a 60 Hz: 30 al secondo)",
        f"ST_CHAR_NUM      = {spec['char_frames'] and 3}",
        "ST_CHAR_DEN      = 5",
    ]
    assert spec["char_frames"] == 2, "lettere: 3 ogni 5 frame valgono per char_frames = 2"
    (GEN / "story.inc").write_text("\n".join(inc) + "\n", encoding="utf-8", newline="\n")
    print(f"c64/gen/story.bin: {len(data) // 0x4000} banchi; testi {len(texts)} byte")


if __name__ == "__main__":
    if sys.argv[1:] == ["convert"]:
        convert()
    elif not sys.argv[1:]:
        build()
    else:
        sys.exit(__doc__)
