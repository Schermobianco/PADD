"""Genera le ROM dello schermo a oggetti del core MiSTer (rtl/ui_render.v) e i loro indirizzi per il
firmware delle schermate (rust/mister-ui). Da rilanciare quando cambiano le grafiche comuni
(assets/attract, assets/titles), le scritte di NEXT (tools/gen_next_assets.py), HOW TO PLAY
(tools/gen_howto_assets.py) o il finale (tools/gen_ending_assets.py); poi tools/gen_mister_fw.py.

Uscite (vanno nel repository, così la sintesi e il firmware non richiedono Python):
  mister/rtl/gen/ui_font.hex   font 8x8 (Press Start 2P, come le scritte delle altre versioni): 256
                               codici x 8 righe, un byte per riga, bit 7 = pixel a sinistra
  mister/rtl/gen/ui_gfx.hex    ROM grafica a parole da 32 bit: le immagini una dopo l'altra, righe a
                               passo potenza di due (in parole), pixel da sinistra a destra a partire
                               dai bit alti della parola (1, 2, 4 o 8 bit per pixel); in fondo le righe
                               delle scritte di HOW TO PLAY e del finale, scelte riga per riga dal firmware.
                               Le prime 32.768 parole; il resto in ui_gfx2.hex (almeno una parola): con
                               una sola memoria oltre l'indirizzo a 15 bit Quartus metteva in logica le
                               RAM del framework (circa 18.000 ALM in più)
  mister/rtl/gen/ui_gfx.vh     dimensioni delle due parti della ROM grafica
  rust/mister-ui/src/assets.rs codici del font (tabella ASCII), posto, misure e formato di ogni immagine,
                               costanti e tabelle delle schermate

Immagini: logo dell'attract, cifre dei punteggi (pong-score.ttf), icone dei bonus, titoli disegnati
(assets/titles: il ruolo del colore a 4 bit, come faceva tools/gen_mister_titles.py), figurine di HOW TO
PLAY, ritratti dei personaggi (assets/characters/portraits: scelta della racchetta, schermo VS,
sfilata del finale).

Codici del font: 0-9 le cifre, 10-35 A-Z, 36 spazio, 37 "+", 38 ".", 39 "x", 40 "!" (gli stessi delle
iniziali della classifica), poi gli altri caratteri ASCII stampabili e "©" (0x7F nella tabella ASCII).
Si controlla che ogni scritta delle altre versioni (tools/gen_attract_assets.py, gen_next_assets.py)
composta con le celle del font sia identica alla sua bitmap.

Con `--theme padd77` (tools/mister_theme.py) le grafiche di PADD 77 (assets/padd77, dove ci sono) e
le uscite in mister/rtl/gen77 e rust/mister-ui/src/assets77.rs (feature padd77 del firmware). I titoli
di PADD 77 hanno i loro colori per ruolo (`colors` di titles.json): qui diventano i valori della
tavolozza del firmware, vedi `title_px`; i ritratti hanno 8 colori per personaggio, vedi `portrait_px`.

Uso:  .venv\Scripts\python tools\gen_mister_ui.py [--theme padd77]   (richiede Pillow)
"""

from __future__ import annotations

import sys
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

sys.path.insert(0, str(Path(__file__).resolve().parent))
import mister_theme as theme  # noqa: E402
import gen_attract_assets as attract  # noqa: E402

ROOT = Path(__file__).resolve().parent.parent
OUT = theme.GEN
RUST = theme.UI_ASSETS
FONTS = ROOT / "assets" / "fonts"
TITLES = theme.asset("titles")

LEGACY = "0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ +.x!"
CHARS = LEGACY + "".join(chr(c) for c in range(0x21, 0x7F) if chr(c) not in LEGACY) + "©"
assert len(CHARS) <= 256


def glyph(c: str) -> list[int]:
    """Cella 8x8 di un carattere: come text_mask di gen_attract_assets.py, un byte per riga."""
    img = Image.new("1", (16, 8), 0)
    draw = ImageDraw.Draw(img)
    draw.fontmode = "1"
    draw.text((0, 0), c, font=attract.font(), fill=1)
    rows = []
    for y in range(8):
        rows.append(sum((1 << (7 - x)) for x in range(8) if img.getpixel((x, y))))
        assert not any(img.getpixel((x, y)) for x in range(8, 16)), f"{c!r} esce dalla cella"
    return rows


def check_texts(glyphs: dict[str, list[int]]) -> int:
    """Ogni scritta composta con le celle deve essere identica alla bitmap di gen_attract_assets (e
    alle scritte di gen_next_assets)."""
    import gen_next_assets
    n = 0
    texts = list(attract.STRINGS.values()) + list(gen_next_assets.STRINGS.values())
    for text in texts:
        mask = attract.text_mask(text)
        for y in range(8):
            for x in range(mask.size[0]):
                c = text[x // 8]
                bit = (glyphs[c][y] >> (7 - x % 8)) & 1
                assert bit == mask.getpixel((x, y)), f"{text!r}: pixel ({x}, {y}) diverso"
        n += 1
    return n


class Gfx:
    """ROM grafica: immagini a 1, 2, 4 o 8 bit per pixel, righe a passo 2^stride_sh parole."""

    def __init__(self) -> None:
        self.words: list[int] = []
        self.images: list[tuple[str, int, int, int, int, int]] = []   # nome, base, w, h, bpp_sh, stride_sh

    def add(self, name: str, px: list[list[int]], bpp: int) -> None:
        h, w = len(px), len(px[0])
        bpp_sh = {1: 0, 2: 1, 4: 2, 8: 3}[bpp]
        per_word = 32 // bpp
        need = -(-w // per_word)
        stride_sh = max(0, (need - 1).bit_length())
        stride = 1 << stride_sh
        base = len(self.words)
        for row in px:
            words = [0] * stride
            for u, v in enumerate(row):
                assert 0 <= v < (1 << bpp), (name, v)
                k, s = divmod(u, per_word)
                words[k] |= v << (32 - bpp * (s + 1))
            self.words += words
        self.images.append((name, base, w, h, bpp_sh, stride_sh))

    def drop_last(self) -> None:
        """Toglie l'ultima immagine aggiunta (con `add`), e le sue parole in fondo alla ROM."""
        name, base, w, h, bpp_sh, stride_sh = self.images.pop()
        del self.words[base:]

    def add_packed(self, name: str, px: list[list[int]], bpp: int) -> int:
        """Immagine con le righe una dopo l'altra, senza il passo potenza di due: il firmware la legge
        con la tabella delle righe (riga della sorgente in parole dalla base). Restituisce le parole
        per riga."""
        h, w = len(px), len(px[0])
        per_word = 32 // bpp
        assert w % per_word == 0, (name, w)
        row_words = w // per_word
        base = len(self.words)
        for row in px:
            words = [0] * row_words
            for u, v in enumerate(row):
                assert 0 <= v < (1 << bpp), (name, v)
                k, s = divmod(u, per_word)
                words[k] |= v << (32 - bpp * (s + 1))
            self.words += words
        self.images.append((name, base, w, h, {1: 0, 2: 1, 4: 2, 8: 3}[bpp], 0))
        return row_words


def mask_px(mask: Image.Image) -> list[list[int]]:
    return [[1 if mask.getpixel((x, y)) else 0 for x in range(mask.size[0])] for y in range(mask.size[1])]


def score_digits() -> list[list[list[int]]]:
    """Cifre dei punteggi (pong-score.ttf a 22 pixel), come rasterize di gen_mister_assets.py."""
    font = ImageFont.truetype(str(FONTS / "pong-score.ttf"), 22)
    ascent, descent = font.getmetrics()
    chars = "0123456789"
    width = max(round(font.getlength(c)) for c in chars)
    cells = []
    for c in chars:
        im = Image.new("L", (width, ascent + descent), 0)
        ImageDraw.Draw(im).text((0, 0), c, font=font, fill=255)
        cells.append([[1 if im.getpixel((x, y)) > 127 else 0 for x in range(width)] for y in range(ascent + descent)])
    rows = [y for y in range(ascent + descent) if any(any(cell[y]) for cell in cells)]
    top, bottom = rows[0], rows[-1]
    assert width == 22 and bottom - top + 1 == 22, (width, top, bottom)
    return [cell[top:bottom + 1] for cell in cells]


def title_px(name: str) -> list[list[int]]:
    im = Image.open(TITLES / f"{name}.png")
    assert im.mode == "P", name
    px = [[im.getpixel((x, y)) for x in range(im.size[0])] for y in range(im.size[1])]
    return title_px_77(name, px) if theme.P77 else px


# PADD 77: i titoli hanno i loro colori per ruolo (`colors` di titles.json), il firmware una tavolozza
# per base (pal.rs): ogni pixel prende il valore del colore più vicino della tavolozza con cui si disegna.
#  - TL77 (pal::TL, e TL_HI e TL_GLINT con il bianco giallo e il giallo bianco): CHALLENGER, PERFECT e
#    WARNING!, ruoli 1-8 come in PADD (nero, bianco, giallo, oro, acciaio, ciano, rosso, magenta);
#  - TL77_GOLD (pal::TL_GOLD): il VS;
#  - i nomi dei sette: la tavolozza del ritratto del personaggio (pal::PORTRAIT + 8 k, vedi PORTRAIT_SLOTS);
#  - il logo di OMEGA: i suoi colori dal valore 2 (pal::TL_OMEGA + 2 ...), il ruolo r al valore r + 1.
TL77 = [(4, 5, 14), (248, 250, 255), (255, 230, 36), (200, 148, 16), (52, 65, 102), (24, 240, 255),
        (230, 40, 40), (255, 42, 133)]
TL77_GOLD = [(4, 5, 14), (255, 246, 154), (255, 230, 36), (200, 148, 16), (52, 65, 102), (94, 62, 8),
             (255, 42, 133), (4, 5, 14)]
# ritratti di PADD 77: 8 colori per personaggio (portraits.json: nero, notte, base scura, base, base chiara,
# accento scuro, accento, accento chiaro) in 7 posti, come i 7 ruoli di PADD (OMEGA arriva a PORTRAIT +
# 63, prima delle racchette): il nero va con la notte, e i posti hanno il senso di quelli di PADD (2 il
# chiaro, 6 l'accento, 7 l'accento scuro: li usano le scie delle stelle, il laser e la storia)
PORTRAIT_SLOTS = [1, 4, 3, 2, 7, 6, 5]          # indice della tavolozza di portraits.json per il posto 1-7
PORTRAIT_VALUE = [1, 1, 4, 3, 2, 7, 6, 5]       # posto (valore del pixel) per indice del PNG


def _near(c: tuple[int, int, int], cols: list[tuple[int, int, int]]) -> tuple[int, int]:
    """Indice del colore più vicino in `cols` e la distanza al quadrato."""
    d = [sum((a - b) ** 2 for a, b in zip(c, q)) for q in cols]
    i = min(range(len(cols)), key=lambda k: d[k])
    return i, d[i]


def _portrait_spec() -> dict:
    import json
    return json.loads((PORTRAITS / "portraits.json").read_text(encoding="utf-8"))


def title_px_77(name: str, px: list[list[int]]) -> list[list[int]]:
    import json
    spec = json.loads((TITLES / "titles.json").read_text(encoding="utf-8"))["titles"][name]
    roles = spec["colors"]
    if name == "name_omega":
        remap = {r: r + 1 for r in range(1, 9) if roles[r]}
        assert max(remap.values()) <= 7, "il logo di OMEGA va oltre pal::TL_OMEGA + 7"
    else:
        if name.startswith("name_"):
            pal = _portrait_spec()["palettes"][name[5:]]
            cols, base = [tuple(pal[i]) for i in PORTRAIT_SLOTS], 1
        else:
            cols, base = (TL77_GOLD if name == "vs" else TL77), 1
        remap = {}
        for r in range(1, len(roles)):
            if roles[r]:
                i, d = _near(tuple(roles[r]), cols)
                remap[r] = base + i
                if d > 0:
                    print(f"  {name}: ruolo {r} {tuple(roles[r])} -> {cols[i]} (distanza {d ** 0.5:.0f})")
    return [[remap.get(v, 0) if v else 0 for v in row] for row in px]


def theme77_consts() -> list[str]:
    """PADD 77: i colori delle tavolozze dei titoli, per pal.rs con la feature padd77."""
    h = lambda c: f"0x{c[0]:02X}{c[1]:02X}{c[2]:02X}"
    import json
    om = json.loads((TITLES / "titles.json").read_text(encoding="utf-8"))["titles"]["name_omega"]["colors"]
    omega = [(r + 1, tuple(c)) for r, c in enumerate(om) if c and r > 0]
    return ["", "/// PADD 77: colori dei titoli (tools/gen_mister_ui.py, `title_px_77`).", "pub mod theme77 {",
            "    /// ruoli 1-8 dei titoli (pal::TL)",
            "    pub const TL: [u32; 8] = [" + ", ".join(h(c) for c in TL77) + "];",
            "    /// ruoli 1-8 del VS (pal::TL_GOLD)",
            "    pub const TL_GOLD: [u32; 8] = [" + ", ".join(h(c) for c in TL77_GOLD) + "];",
            "    /// logo di OMEGA: (valore, colore) da pal::TL_OMEGA",
            f"    pub const TL_OMEGA: [(u8, u32); {len(omega)}] = [" + ", ".join(f"({v}, {h(c)})" for v, c in omega) + "];",
            "}"]


def logo_77() -> tuple[list[list[int]], list[tuple[int, int, int]]]:
    """PADD 77: il logo a colori dell'attract (assets/padd77/attract/logo.png) a 4 bit per pixel: 0
    trasparente, poi i suoi colori in ordine di RGB (al più 15). Restituisce pixel e tavolozza, che
    il firmware carica sopra pal::PORTRAIT nel titolo (`PalBank::Title`)."""
    im = Image.open(theme.asset("attract/logo.png")).convert("RGBA")
    w, h = im.size
    px = [[im.getpixel((x, y)) for x in range(w)] for y in range(h)]
    pal = sorted({p[:3] for row in px for p in row if p[3]})
    assert len(pal) <= 15, len(pal)
    return [[pal.index(p[:3]) + 1 if p[3] else 0 for p in row] for row in px], pal


def attract_consts() -> list[str]:
    """Tempi e posizioni dell'attract (assets/attract/attract.json), come pong_attract.vh."""
    import json
    spec = json.loads(theme.asset("attract/attract.json").read_text(encoding="utf-8"))
    fr, b, st, lg, t = spec["frames"], spec["boot"], spec["stripes"], spec["logo"], spec["title"]
    ease = st["slide"]
    values = {
        "BOOT_X": b["x"], "BOOT_Y": b["y"], "BOOT_STEP": b["line_step"], "BOOT_GRID_FROM": b["grid_from"],
        "BOOT_LINE_RECIP": -(-65536 // b["line_frames"]), "STRIPE_START_STEP": st["start_step"],
        "SLIDE_LAST": len(ease) - 1, "STRIPE_H": st["height"], "LOGO_X": lg["x"], "LOGO_Y": lg["y"],
        "WIPE_FRAMES": lg["wipe_frames"], "FLASH_FRAMES": lg["flash_frames"],
        "LABEL_Y": t["label_y"], "CREDIT_Y": t["credit_y"], "COPYRIGHT_Y": t["copyright_y"],
        "LABEL_FROM": t["label_from"], "BLINK_ON": t["blink_on"], "DEMO_LABEL_Y": spec["demo"]["label_y"],
        "GAME_OVER_Y": spec["game_over"]["label_y"], "WINNER_Y": spec["game_over"]["winner_y"],
    }
    boot_lines = attract.BOOT_LINES_77 if theme.P77 else attract.BOOT_LINES
    out = ["", "/// Attract (assets/attract/attract.json, come pong_attract.vh).", "pub mod at {"]
    out += [f"    pub const {k}: i32 = {v};" for k, v in values.items()]
    out.append(f"    pub const STRIPE_ROWS: [i32; 3] = {st['rows']};")
    # NEXT sotto il logo (spec["next"], vedi next_spec di tools/gen_attract_assets.py)
    nx = spec["next"]
    for name, v in (("NEXT_X", nx["x"]), ("NEXT_Y", nx["y"]), ("NEXT_PITCH", nx["pitch"]), ("NEXT_START", nx["start"]),
                    ("NEXT_STEP", nx["step"]), ("NEXT_LETTER_FRAMES", nx["letter_frames"]),
                    ("NEXT_LINE_X", nx["line"]["x"]), ("NEXT_LINE_Y", nx["line"]["y"]), ("NEXT_LINE_H", nx["line"]["h"]),
                    ("NEXT_LINE_START", nx["line"]["start"]), ("NEXT_LINE_FRAMES", nx["line"]["frames"])):
        out.append(f"    pub const {name}: i32 = {v};")
    out.append(f"    pub const NEXT_AMP: [u8; {len(nx['amp'])}] = {nx['amp']};")
    out.append(f"    pub const NEXT_PRESENT: [u16; {len(nx['present'])}] = {nx['present']};")
    out.append(f"    pub const NEXT_NOISE: [u8; {len(nx['noise'])}] = {nx['noise']};")
    out.append(f"    pub const NEXT_LINE_HALF: [u8; {len(nx['line']['half'])}] = {nx['line']['half']};")
    out.append(f"    pub const BOOT_LINES: [&[u8]; 6] = [{', '.join('b' + json.dumps(boot_lines[i]) for i in range(6))}];")
    left = [round(st["left_end"] * v / 1000) for v in ease]
    right = [round(320 - (320 - st["right_start"]) * v / 1000) for v in ease]
    out.append(f"    pub const STRIPE_LEFT_END: [i32; {len(left)}] = {left};")
    out.append(f"    pub const STRIPE_RIGHT_START: [i32; {len(right)}] = {right};")
    if theme.P77:
        # PADD 77: il fondo del titolo e il testo dell'auto-test (colors di attract.json)
        c = spec["colors"]
        out.append(f"    pub const TITLE_BG: u32 = 0x{c['yellow'][0]:02X}{c['yellow'][1]:02X}{c['yellow'][2]:02X};")
        out.append(f"    pub const PHOSPHOR: u32 = 0x{c['phosphor'][0]:02X}{c['phosphor'][1]:02X}{c['phosphor'][2]:02X};")
        out.append(f"    pub const STRIPE_LEFT: i32 = {st['left_end']};")
        out.append(f"    pub const STRIPE_RIGHT: i32 = {st['right_start']};")
        # il logo a colori: la sua tavolozza e i valori dei colori di strisce e scritte (title77)
        _, pal = logo_77()
        t7 = spec["title77"]
        out.append("    /// tavolozza del logo a colori (valori 1..), caricata sopra pal::PORTRAIT nel titolo")
        out.append(f"    pub const LOGO_PAL: [u32; {len(pal)}] = [" +
                   ", ".join(f"0x{r:02X}{g:02X}{b:02X}" for r, g, b in pal) + "];")
        for name, key in (("LOGO_STRIPE", "stripe"), ("LOGO_ACCENT", "accent"), ("LOGO_TEXT", "text")):
            c = tuple(t7[key])
            assert c in pal, (key, c)
            out.append(f"    pub const {name}: u8 = {pal.index(c) + 1};")
    out.append("}")
    return out


def howto_assets(gfx: Gfx) -> list[str]:
    """HOW TO PLAY (dai file di tools/gen_howto_assets.py): righe delle scritte a 2 bit per pixel, una
    dopo l'altra (20 parole), più una vuota; mappa {controllo, y} -> riga; figurine 32x32; freccetta."""
    import re
    vh = theme.gen_in("pong_howto.vh").read_text(encoding="utf-8")
    nrows = int(re.search(r"HT_TEXT_ROWS = (\d+);", vh).group(1))
    text = [int(v, 16) for v in theme.gen_in("howto_text.hex").read_text().split()]
    rows = [int(v, 16) for v in theme.gen_in("howto_rows.hex").read_text().split()]
    spr = [int(v, 16) for v in theme.gen_in("howto_sprites.hex").read_text().split()]
    base = len(gfx.words)
    for r in range(nrows + 1):
        px = text[320 * r:320 * r + 320] if r < nrows else [0] * 320
        words = [0] * 20
        for u, v in enumerate(px):
            words[u // 16] |= v << (30 - 2 * (u % 16))
        gfx.words += words
    for s in range(10):
        gfx.add(f"ht_sprite_{s}", [spr[1024 * s + 32 * y:1024 * s + 32 * y + 32] for y in range(32)], 4)
    arrow = [re.search(rf"3'd{r}: ht_arrow_row = 5'b([01]+);", vh).group(1) for r in range(7)]
    gfx.add("ht_arrow", [[int(c) for c in a] for a in arrow], 1)
    consts = {k: int(v) for k, v in re.findall(r"(HT_[A-Z0-9_]+) = (\d+)[,;]", vh)}
    out = ["", "/// HOW TO PLAY (mister/rtl/gen/pong_howto.vh e i suoi file).", "pub mod howto {"]
    out += [f"    pub const {k[3:]}: i32 = {v};" for k, v in consts.items()]
    out.append(f"    /// prima parola delle righe delle scritte (20 parole per riga; la riga {nrows} è vuota)")
    out.append(f"    pub const TEXT_BASE: u32 = {base};")
    out.append("    /// riga delle scritte di ogni riga dello schermo, per controllo (joystick, paddle, spinner)")
    out.append("    pub const ROWS: [[u8; 240]; 3] = [")
    for c in range(3):
        m = [rows[256 * c + y] & 0xFF if rows[256 * c + y] & 0x100 else nrows for y in range(240)]
        out.append("        [" + ", ".join(str(v) for v in m) + "],")
    out += ["    ];", "}"]
    return out


def paddle_images(gfx: Gfx) -> list[str]:
    """Racchette dei personaggi fuori dalla partita, ferme (tools/paddle_shapes.py: gli sprite e gli
    effetti di kind_px di next_render.v), rivolte a destra (a sinistra si specchiano), a grandezza reale.
    PREVIEW per la scelta e lo schermo VS: TWIST inclinata e le immagini dello scatto del RUSH;
    PLAIN per le forme di OMEGA e la sua rottura nel finale (le stesse, tranne TWIST dritta e RUSH
    senza le immagini). 8 bit per pixel: il colore è la base
    della tavolozza (pal::PADS, o pal::PADS_OMEGA con il corpo di OMEGA) più il valore del pixel, da
    1 a PAL_COLORS (PAL: i colori comuni, poi i tre toni di ogni personaggio)."""
    import json
    import re
    import paddle_shapes as ps
    vh = theme.gen_in("pong_params.vh").read_text(encoding="utf-8")
    heights = [int(re.search(rf"3'd{k}: kind_px_h = (\d+);", vh).group(1)) for k in range(7)]
    pw = int(re.search(r"P_PAD_WIDTH = (\d+);", vh).group(1)) >> 16
    assert pw in (4, 5), "corpo largo 4 (MiSTer) o 5 (PC)"
    spec = json.loads((PORTRAITS / "portraits.json").read_text(encoding="utf-8"))
    accents = [tuple(spec["accent"][k]) for k in KINDS]
    # valori dei pixel: i ruoli comuni, poi i tre toni del personaggio k da 13 + 3 k
    shared = [ps.BODY, ps.SHADE, ps.GRAY, ps.GRAY_LIGHT, ps.DARK, ps.DARK_DEEP, ps.BLACK, ps.SIGNAL, ps.SHADOW,
              ps.GHOST1, ps.GHOST2, ps.GHOST3]
    marks = [ps.MARK, ps.MARK_DARK, ps.MARK_LIGHT]
    rush = accents[ps.RUSH]
    colors = [ps.RGB[r] for r in shared[:9]]
    # immagini dello scatto del RUSH: il suo colore al 18, 36 e 54% sul nero, come su PC
    colors += [tuple(round(c * 0.18 * k) for c in rush) for k in (1, 2, 3)]
    for a in accents:
        ramp = ps.mark_ramp(a)
        colors += [ramp[m] for m in marks]

    def value(kind: int, role: int) -> int:
        if role in marks:
            return 1 + len(shared) + 3 * kind + marks.index(role)
        return 1 + shared.index(role)

    out = ["", "/// Racchette fuori dalla partita: immagine, prima colonna t (0 = retro del corpo) e prima riga r.",
           "pub mod pads {", "    use crate::Img;"]
    for name, preview in (("PREVIEW", True), ("PLAIN", False)):
        entries = []
        for k in range(7):
            h = heights[k]
            px = ps.render(k, h, tilt=3 if preview and k == ps.TWIST else 0, pw=pw)
            if preview and k == ps.RUSH:
                # immagini dello scatto dietro, come la scelta del PC (sotto l'intercettore): la sagoma
                # dello sprite
                s = ps.ship(k)
                su0, su1 = s.u_range()
                for g, role in ((1, ps.GHOST1), (2, ps.GHOST2), (3, ps.GHOST3)):
                    off = -2 * pw * (4 - g)
                    for u in range(su0, su1 + 1):
                        c = ps.col(u, pw)
                        if c is None:
                            continue
                        for v in range(h):
                            if s.at(u, v * s.h // h) != ps.NONE:
                                px.setdefault((c + off, v), role)
            u0, u1 = min(p[0] for p in px), max(p[0] for p in px) + 1
            v0, v1 = min(p[1] for p in px), max(p[1] for p in px) + 1
            img = [[value(k, px[(u, v)]) if (u, v) in px else 0 for u in range(u0, u1)] for v in range(v0, v1)]
            gfx.add(f"pad_{name.lower()}_{k}", img, 8)
            n, base, w, hh, bs, ss = gfx.images[-1]
            entries.append(f"(Img {{ base: {base}, w: {w}, h: {hh}, bpp_sh: {bs}, stride_sh: {ss} }}, {u0 + 3}, {v0})")
            if not preview and k not in (ps.TWIST, ps.RUSH):
                entries[-1] = previews[k]
                gfx.drop_last()
        if preview:
            previews = entries
        out.append(f"    pub const {name}: [(Img, i32, i32); 7] = [")
        out += [f"        {e}," for e in entries]
        out.append("    ];")
    # booster accesi nella scelta (come Shape::dash di paddle_ui.rs partendo da dove si è, senza scia):
    # solo i pixel che cambiano rispetto a PREVIEW, da disegnare sopra; nelle fasi 2 e 1 senza scia le
    # fiamme sono le stesse, quindi due immagini per tipo: l'accensione (fase 3) e le fiamme lunghe
    out.append("    /// Booster accesi sopra PREVIEW: [0] accensione con il lampo agli ugelli, [1] fiamme lunghe.")
    out.append("    pub const BOOST: [[(Img, i32, i32); 7]; 2] = [")
    for stage in (3, 2):
        entries = []
        for k in range(7):
            h, tilt = heights[k], 3 if k == ps.TWIST else 0
            base = ps.render(k, h, tilt=tilt, pw=pw)
            lit = ps.render(k, h, ps.Anim(boost_stage=stage), tilt=tilt, pw=pw)
            assert all(p in lit for p in base), f"booster del tipo {k}: pixel da cancellare"
            diff = {p: r for p, r in lit.items() if base.get(p) != r} or {(0, 0): None}
            u0, u1 = min(p[0] for p in diff), max(p[0] for p in diff) + 1
            v0, v1 = min(p[1] for p in diff), max(p[1] for p in diff) + 1
            img = [[value(k, diff[(u, v)]) if diff.get((u, v)) is not None else 0 for u in range(u0, u1)]
                   for v in range(v0, v1)]
            gfx.add(f"pad_boost{stage}_{k}", img, 8)
            n, base_w, w, hh, bs, ss = gfx.images[-1]
            entries.append(f"(Img {{ base: {base_w}, w: {w}, h: {hh}, bpp_sh: {bs}, stride_sh: {ss} }}, {u0 + 3}, {v0})")
        out.append("        [")
        out += [f"            {e}," for e in entries]
        out.append("        ],")
    out.append("    ];")
    out.append(f"    /// Colori dei valori 1..={len(colors)} dei pixel (a partire da pal::PADS + 1).")
    out.append(f"    pub const PAL: [u32; {len(colors)}] = [")
    for i in range(0, len(colors), 8):
        out.append("        " + " ".join(f"0x{r:02X}{g:02X}{b:02X}," for r, g, b in colors[i:i + 8]))
    out.append("    ];")
    # OMEGA: il corpo è quello di tutte le racchette, i segni sono nel suo viola (anche con l'easter egg
    # RED): i tre toni (pieno, scurito, schiarito) prendono il posto di quelli di ogni tipo
    om = ps.mark_ramp(tuple(spec["accent"]["omega"]))
    out.append("    /// I tre toni dei segni di OMEGA, nel suo viola; in PADS_OMEGA stanno a ogni terzo posto da MARKS_AT.")
    out.append("    pub const OMEGA_MARKS: [u32; 3] = [" + ", ".join(
        f"0x{om[m][0]:02X}{om[m][1]:02X}{om[m][2]:02X}" for m in marks) + "];")
    out.append(f"    /// Primo dei colori dei segni dei tipi in PAL (indice da 0: il valore del pixel meno uno).")
    out.append(f"    pub const MARKS_AT: usize = {len(shared)};")
    out.append("}")
    return out


def ending_assets(gfx: Gfx) -> list[str]:
    """Finale (dai file di tools/gen_ending_assets.py): righe di bitmap a 1 bit da 320 pixel (10 parole,
    una dopo l'altra: si scelgono con la tabella delle righe), mappa delle righe e costanti."""
    import re
    vh = theme.gen_in("pong_ending.vh").read_text(encoding="utf-8")
    consts = {k: int(v) for k, v in re.findall(r"END_([A-Z0-9_]+) = (\d+)[,;]", vh)}
    text = [int(v, 16) for v in theme.gen_in("ending_text.hex").read_text().split()]
    words = [int(v, 16) for v in theme.gen_in("ending_map.hex").read_text().split()]
    base = len(gfx.words)
    for r in range(consts["TEXT_ROWS"]):
        row = text[40 * r:40 * r + 40]
        for k in range(10):
            w = 0
            for b in range(4):
                byte = row[4 * k + b]
                for bit in range(8):          # nel file il bit 0 è il pixel a sinistra
                    if byte >> bit & 1:
                        w |= 1 << (31 - (8 * b + bit))
            gfx.words.append(w)
    out = ["", "/// Finale della scalata (mister/rtl/gen/pong_ending.vh e i suoi file).", "pub mod ending {"]
    out += [f"    pub const {k}: i32 = {v};" for k, v in consts.items()]
    out.append(f"    /// prima parola delle righe di bitmap (10 parole per riga)")
    out.append(f"    pub const TEXT_BASE: u32 = {base};")
    out.append("    /// mappa delle righe: [8:0] riga, [12:9] riga del glifo, [21:13] x, [23:22] scala, [25:24] colore,")
    out.append("    /// [27:26] gruppo, [29:28] riga del punteggio")
    out.append(f"    pub const MAP: [u32; {len(words)}] = [")
    for k in range(0, len(words), 8):
        out.append("        " + " ".join(f"0x{w:08X}," for w in words[k:k + 8]))
    out += ["    ];", "}"]
    return out


# BLASTER è in corsivo (tools/gen_title_assets.py, blaster()): la lettera j, senza l'inclinazione,
# parte dalla colonna BL_X0 + BL_STEP * j; la riga v è spostata a destra di int((h - 1 - v) * BL_K).
# Si controlla sul PNG che ogni pixel delle lettere cada nella sua cella.
BL_X0, BL_STEP, BL_K, BL_LETTERS = 22, 9, 0.34, 7


def guardian_starts(px: list[list[int]]) -> list[int]:
    """GUARDIAN: prima colonna di ogni lettera (gruppi di colonne accese separati da colonne vuote)."""
    w = len(px[0])
    lit = [any(row[x] for row in px) for x in range(w)]
    starts = [x for x in range(w) if lit[x] and (x == 0 or not lit[x - 1])]
    assert len(starts) == 8, starts
    return starts


def blaster_slant(h: int) -> list[int]:
    return [int((h - 1 - v) * BL_K) for v in range(h)]


def check_blaster(px: list[list[int]]) -> None:
    """Ogni pixel a destra delle scie sta nella cella di una delle sette lettere (8 colonne su 9)."""
    h, w = len(px), len(px[0])
    slant = blaster_slant(h)
    used = set()
    for v in range(h):
        for u in range(w):
            if not px[v][u]:
                continue
            d = u - slant[v] - BL_X0
            if d < 0:
                assert u < BL_X0 - 1, (u, v)        # scie di velocità, a sinistra della B
                continue
            assert d % BL_STEP < BL_STEP - 1 and d // BL_STEP < BL_LETTERS, (u, v)
            used.add(d // BL_STEP)
    assert used == set(range(BL_LETTERS)), used


def game_consts() -> list[str]:
    """Misure del gioco (pong_params.vh, dal core), scritte di NEXT e lettere dei titoli disegnati."""
    import re
    import gen_next_assets as nxt
    vh = theme.gen_in("pong_params.vh").read_text(encoding="utf-8")
    heights = [int(re.search(rf"3'd{k}: kind_px_h = (\d+);", vh).group(1)) for k in range(7)]
    pw = int(re.search(r"P_PAD_WIDTH = (\d+);", vh).group(1)) >> 16
    shots = int(re.search(r"P_BLASTER_SHOTS = (\d+);", vh).group(1))
    cap = 2 * (int(re.search(r"P_CAPSULE_HALF = (\d+);", vh).group(1)) >> 16)
    bl_h = len(title_px("name_blaster"))
    if theme.P77:
        # PADD 77: GUARDIAN in una cornice e BLASTER con un altro corsivo; il firmware non usa queste
        # colonne (le lettere animate sono del C64), restano solo perché il modulo sia lo stesso
        gw = len(title_px("name_guardian")[0])
        g = [gw * i // 8 for i in range(8)]
    else:
        g = guardian_starts(title_px("name_guardian"))
        check_blaster(title_px("name_blaster"))
    slant = blaster_slant(bl_h)
    sin = [round(256 * __import__("math").sin(2 * __import__("math").pi * i / 64)) for i in range(64)]
    q = lambda xs: "[" + ", ".join("b" + __import__("json").dumps(x) for x in xs) + "]"
    return [
        "",
        "/// Misure del gioco (mister/rtl/gen/pong_params.vh) e scritte di NEXT (tools/gen_next_assets.py).",
        "pub mod game {",
        f"    /// altezza in pixel delle racchette di ogni tipo (PaddleKind)",
        f"    pub const KIND_H: [i32; 7] = {heights};",
        f"    pub const PW: i32 = {pw};",
        f"    pub const BLASTER_SHOTS: i32 = {shots};",
        f"    /// lato delle capsule in partita (e nella scelta dei bonus)",
        f"    pub const CAP: i32 = {cap};",
        f"    pub const BONUS_NAMES: [&[u8]; 8] = {q(nxt.NAMES)};",
        f"    pub const KIND_NAMES: [&[u8]; 7] = {q(nxt.KINDS)};",
        f"    pub const KIND_TAGS: [&[u8]; 7] = {q(nxt.TAGS)};",
        f"    pub const MOVE_NAMES: [&[u8]; 2] = {q(nxt.MOVES)};",
        f"    /// GUARDIAN: prima colonna di ogni lettera del nome disegnato",
        f"    pub const GUARDIAN_X: [i32; 8] = {g};",
        f"    /// BLASTER (in corsivo): lettera j dalla colonna BLASTER_X0 + BLASTER_STEP j, riga v spostata di",
        f"    /// BLASTER_SLANT[v]",
        f"    pub const BLASTER_X0: i32 = {BL_X0};",
        f"    pub const BLASTER_STEP: i32 = {BL_STEP};",
        f"    pub const BLASTER_LETTERS: i32 = {BL_LETTERS};",
        f"    pub const BLASTER_SLANT: [i32; {bl_h}] = {slant};",
        f"    pub const BLASTER_CX0: i32 = {BL_X0 + (BL_STEP - 2) // 2 + slant[bl_h // 2]};",
        f"    /// seno in Q8 (sin_q8 di pong_next.vh)",
        f"    pub const SIN_Q8: [i32; 64] = {sin};",
        "}",
    ]


# parole della prima memoria della ROM grafica (indirizzo a 15 bit)
GFX_SPLIT = 32768
# finestra della DDR3 nello spazio delle immagini (ui_render.v): 4 ritratti grandi (2 mostrati e 2 in
# preparazione), o i medi della sfilata (8 mostrati e uno in preparazione), o un'astronave
WIN_BASE = 0x8000
WIN_WORDS = 5184

# nomi degli avversari nell'ordine di PaddleKind
KINDS = ["arcade", "titan", "hammer", "twist", "blaster", "rush", "guardian"]
PORTRAITS = theme.asset("characters/portraits")


def portrait_px(name: str, size: tuple[int, int], cut: bool = False) -> list[list[int]]:
    """Ritratto a ruoli (tools/gen_portraits.py, la variante dei PC): l'indice del PNG è il ruolo del
    colore; qui il ruolo + 1, perché 0 è trasparente. Con `cut` (i ritratti grandi, che stanno sulla
    griglia delle schermate prima della partita) il nero collegato ai bordi, lo sfondo, è trasparente."""
    im = Image.open(PORTRAITS / f"{name}.png")
    assert im.mode == "P" and im.size == size, (name, im.mode, im.size)
    w, h = im.size
    px = [[im.getpixel((x, y)) + 1 for x in range(w)] for y in range(h)]
    if theme.P77:
        # PADD 77: dagli 8 colori ai 7 posti (PORTRAIT_VALUE); 0 per lo sfondo da togliere, poi sotto
        assert max(max(r) for r in px) <= 8, name
        px = [[(0 if cut and v == 1 else PORTRAIT_VALUE[v - 1]) for v in row] for row in px]
        if cut:
            # come sotto: solo il nero collegato ai bordi è sfondo; il resto del nero torna notte
            seen = [[False] * w for _ in range(h)]
            todo = [(x, y) for y in range(h) for x in range(w) if x in (0, w - 1) or y in (0, h - 1)]
            while todo:
                x, y = todo.pop()
                if not (0 <= x < w and 0 <= y < h) or seen[y][x] or px[y][x] != 0:
                    continue
                seen[y][x] = True
                todo += [(x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)]
            px = [[1 if v == 0 and not seen[y][x] else v for x, v in enumerate(row)] for y, row in enumerate(px)]
        return px
    if cut:
        todo = [(x, y) for y in range(h) for x in range(w) if x in (0, w - 1) or y in (0, h - 1)]
        while todo:
            x, y = todo.pop()
            if not (0 <= x < w and 0 <= y < h) or px[y][x] != 1:
                continue
            px[y][x] = 0
            todo += [(x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)]
    return px


def portrait_assets(gfx: Gfx, ddr: Gfx) -> list[str]:
    """Ritratti della scelta della racchetta, dello schermo VS e della sfilata del finale: grandi
    (88x104, i sette tipi e OMEGA svelato) con le righe una dopo l'altra (11 parole: il firmware le
    sceglie con la tabella delle righe, senza il passo di 16 parole), caselle della griglia (32x32, i
    sette tipi e OMEGA in sagoma), medi della sfilata (64x72, normali e sconfitti, e OMEGA in sagoma).
    4 bit per pixel: il ruolo + 1; i colori dei ruoli di ogni personaggio vanno nella tavolozza.
    Grandi e medi stanno nella DDR3 (`ddr`, file padd_gfx.rom: la base è la parola nel file), le
    caselle nella ROM grafica."""
    import json
    spec = json.loads((PORTRAITS / "portraits.json").read_text(encoding="utf-8"))
    roles = spec["roles"]
    n_roles = len(PORTRAIT_SLOTS) if theme.P77 else len(roles)
    big, small, mid = tuple(spec["big"]), (spec["small"], spec["small"]), tuple(spec["mid"])
    names = KINDS + ["omega"]
    row_words = {ddr.add_packed(f"pt_big_{n}", portrait_px(n, big, cut=True), 4) for n in names}
    assert len(row_words) == 1
    small_px_words = []
    for n in KINDS:
        spx = portrait_px(f"{n}_small", small)
        gfx.add(f"pt_small_{n}", spx, 4)
        words = []
        for row in spx:
            for k in range(4):
                w = 0
                for s in range(8):
                    w |= row[k * 8 + s] << (28 - 4 * s)
                words.append(w)
        small_px_words.append(words)
    gfx.add("pt_small_omega", portrait_px("omega_small", small), 4)

    # Maschere 1 bpp del contorno nero (1 px in 8 direzioni) per le etichette 1P, 2P, CPU nella scelta
    # della racchetta: 9 righe (glifo 0..=6 dilatato a -1..=7), larghezza 8*len + 2 (bit 31 = x 0).
    tag_halos = []
    for tag in ("1P", "2P", "CPU"):
        tw = 8 * len(tag)
        grid = [[0] * tw for _ in range(8)]
        for ci, ch in enumerate(tag):
            grows = glyph(ch)
            for y in range(8):
                for x in range(8):
                    if (grows[y] >> (7 - x)) & 1:
                        grid[y][ci * 8 + x] = 1
        hwords = []
        for hy in range(9):
            gy = hy - 1
            w = 0
            for hx in range(tw + 2):
                gx = hx - 1
                lit = False
                for oy in (-1, 0, 1):
                    for ox in (-1, 0, 1):
                        nx, ny = gx + ox, gy + oy
                        if 0 <= nx < tw and 0 <= ny < 8 and grid[ny][nx]:
                            lit = True
                            break
                    if lit:
                        break
                if lit:
                    w |= 1 << (31 - hx)
            hwords.append(w)
        tag_halos.append(hwords)
    for n in names:
        ddr.add(f"pt_mid_{n}", portrait_px(f"{n}_mid", mid), 4)
        ddr.add(f"pt_mid_{n}_defeated", portrait_px(f"{n}_mid_defeated", mid), 4)
    ddr.add("pt_mid_omega_locked", portrait_px("omega_mid_locked", mid), 4)

    def rgb(c: list[int]) -> str:
        return f"0x{c[0]:02X}{c[1]:02X}{c[2]:02X}"

    pal = []
    for n in names:
        if theme.P77:
            pal.append("[" + ", ".join(rgb(spec["palettes"][n][i]) for i in PORTRAIT_SLOTS) + "]")
            continue
        accent = spec["accent"][n]
        cols = []
        for role in roles:
            if role == "accent":
                cols.append(rgb(accent))
            elif role == "accent_dark":
                cols.append(rgb([int(c * spec["dark"] + 0.5) for c in accent]))  # come round() di Rust
            else:
                cols.append(rgb(spec["grays"][role]))
        pal.append("[" + ", ".join(cols) + "]")
    out = ["", "/// Ritratti dei personaggi (assets/characters/portraits, tools/gen_portraits.py): 4 bit per pixel,",
           "/// il ruolo del colore + 1; i tipi nell'ordine di PaddleKind, poi OMEGA.", "pub mod portraits {",
           "    use crate::Img;", "    use crate::assets::*;",
           "    /// grandi (nella DDR3): righe di BIG_ROW_WORDS parole una dopo l'altra (tabella delle righe);",
           "    /// OMEGA svelato",
           "    pub const BIG: [Img; 8] = [" + ", ".join(rust_name(f"pt_big_{n}") for n in names) + "];",
           f"    pub const BIG_ROW_WORDS: i32 = {row_words.pop()};",
           "    /// caselle della griglia; OMEGA in sagoma",
           "    pub const SMALL: [Img; 8] = [" + ", ".join(rust_name(f"pt_small_{n}") for n in names) + "];",
           "    /// sfilata del finale (nella DDR3): normale e sconfitto",
           "    pub const MID: [[Img; 2]; 8] = [" + ", ".join(
               f"[{rust_name(f'pt_mid_{n}')}, {rust_name(f'pt_mid_{n}_defeated')}]" for n in names) + "];",
           "    pub const MID_LOCKED: Img = IMG_PT_MID_OMEGA_LOCKED;",
           "    /// riga dopo l'ultima con il disegno in ogni ritratto grande (art_bottom di portraits.json):",
           "    /// i nomi dello schermo VS e della scelta ci centrano sotto",
           "    pub const ART_BOTTOM: [i32; 8] = [" + ", ".join(str(spec["art_bottom"][n]) for n in names) + "];",
           "    /// la più bassa: i ritratti scendono di ART_BASE - ART_BOTTOM e finiscono tutti sulla stessa riga",
           f"    pub const ART_BASE: i32 = {spec['art_base']};",
           f"    /// colori RGB dei ruoli 1-{n_roles} di ogni personaggio",
           f"    pub const PAL: [[u32; {n_roles}]; 8] = [{', '.join(pal)}];",
           "    /// pixel 32x32 (4 bpp, 4 parole per riga) dei 7 ritratti selezionabili, per lo zoom in GRAM",
           "    pub const SMALL_PX: [[u32; 128]; 7] = [",
           *[
               "        [" + ", ".join(f"0x{w:08X}" for w in ws) + "],"
               for ws in small_px_words
           ],
           "    ];",
           "    /// contorno nero a 8 direzioni (1 bpp, 9 righe, bit 31 = x 0) per 1P, 2P e CPU",
           "    pub const TAG_HALO: [[u32; 9]; 3] = [",
           *[
               "        [" + ", ".join(f"0x{w:08X}" for w in hw) + "],"
               for hw in tag_halos
           ],
           "    ];",
           "}"]
    return out


SHIPS_DIR = ROOT / "assets" / "ships"
SHIP_W, SHIP_H = 160, 90


def ship_assets(ddr: Gfx) -> list[str]:
    """Illustrazioni isometriche delle astronavi (assets/ships/*.png, 160x90 a 4 bit per pixel):
    indice 0 trasparente (sfondo nero), 1..15 i 15 colori principali di ciascuna nave; righe
    impaccate (20 parole per riga, usate con ltrow nella schermata THE END). Nella DDR3."""
    row_words_set = set()
    pals = []
    for n in KINDS:
        src = Image.open(theme.asset(f"ships/{n}.png")).convert("RGB")
        # campionamento nativo 5:1 (224x126), poi riduzione pulita a 160x90
        nat = src.resize((src.width // 5, src.height // 5), Image.NEAREST)
        small = nat.resize((SHIP_W, SHIP_H), Image.NEAREST)
        px_rgb = list(small.getdata())
        counts: dict[tuple[int, int, int], int] = {}
        for c in px_rgb:
            if c != (0, 0, 0):
                counts[c] = counts.get(c, 0) + 1
        # fino a 15 colori più frequenti (quasi tutte le navi ne hanno 14-16 non neri)
        top = [c for c, _ in sorted(counts.items(), key=lambda kv: -kv[1])[:15]]
        while len(top) < 15:
            top.append((0, 0, 0))

        def nearest(c: tuple[int, int, int]) -> int:
            if c == (0, 0, 0):
                return 0
            best_i, best_d = 1, 10**9
            for idx, tc in enumerate(top, start=1):
                d = (c[0] - tc[0]) ** 2 + (c[1] - tc[1]) ** 2 + (c[2] - tc[2]) ** 2
                if d < best_d:
                    best_d, best_i = d, idx
            return best_i

        cache = {c: nearest(c) for c in counts}
        grid = [[0 if small.getpixel((x, y)) == (0, 0, 0) else cache[small.getpixel((x, y))]
                 for x in range(SHIP_W)] for y in range(SHIP_H)]
        row_words_set.add(ddr.add_packed(f"ship_{n}", grid, 4))
        pals.append("[" + ", ".join(f"0x{r:02X}{g:02X}{b:02X}" for r, g, b in top) + "]")
    assert len(row_words_set) == 1
    out = [
        "",
        "/// Illustrazioni isometriche delle astronavi (assets/ships/*.png, 160x90 a 4 bpp) per THE END,",
        "/// nella DDR3.",
        "pub mod ships {",
        "    use crate::Img;",
        "    use crate::assets::*;",
        "    pub const ART: [Img; 7] = [" + ", ".join(rust_name(f"ship_{n}") for n in KINDS) + "];",
        f"    pub const ROW_WORDS: i32 = {row_words_set.pop()};",
        "    /// Tavolozza 1..=15 di ciascuna astronave (caricata in pal::SHIP durante THE END).",
        "    pub const PAL: [[u32; 15]; 7] = [",
        *[f"        {p}," for p in pals],
        "    ];",
        "}",
    ]
    return out


STREAK_DEGREES = (32, 18, 28)
STREAK_LENGTH = 70


def streak_px(deg: int) -> list[list[int]]:
    """Scia di una stella cadente che va in basso a destra con l'angolo `deg`: la testa bianca 2x2 nell'angolo
    in basso a destra, dietro la coda (valori dei colori del personaggio: 6 l'accento, 7 l'accento scuro) lunga
    STREAK_LENGTH pixel, con un contorno scuro di un pixel (come `shooting_stars` di rust/game/src/space.rs)."""
    import math
    a = math.radians(deg)
    dx, dy = math.cos(a), math.sin(a)
    w, h = round(STREAK_LENGTH * dx) + 4, round(STREAK_LENGTH * dy) + 4
    px = [[0] * w for _ in range(h)]
    prio = {0: 0, 7: 1, 6: 2, 2: 3}

    def put(x: int, y: int, v: int) -> None:
        if 0 <= x < w and 0 <= y < h and prio[v] > prio[px[y][x]]:
            px[y][x] = v

    hx, hy = w - 2, h - 2
    for i in range(STREAK_LENGTH * 2 + 1):
        t = i / 2
        x, y = hx + 0.5 - dx * t, hy + 0.5 - dy * t
        v = 6 if t < STREAK_LENGTH / 2 else 7
        put(int(x), int(y), v)
        if t < STREAK_LENGTH * 0.8:
            put(int(x - dy), int(y + dx), 7)
            put(int(x + dy), int(y - dx), 7)
    for y in (hy, hy + 1):
        for x in (hx, hx + 1):
            put(x, y, 2)
    return px


def space_consts() -> list[str]:
    """Sfondo spaziale (rust/mister-ui/src/space.rs, come rust/game/src/space.rs ma con meno stelle: gli
    oggetti sono pochi): per ogni stella la fase del suo avvicinamento (0..255 del ciclo di 1024 frame), il
    coseno e il seno della sua direzione (x 127) ; la tabella di 300 * u^1.5 per u da 0 a 255 / 256; il
    rollio (31 * sin: circa 7 gradi su 256); le stelle cadenti: frame di partenza nel ciclo, partenza dal
    centro, coseno e seno x 256 della direzione, lunghezza, scia (indice di STREAK_DEGREES) e se si specchia
    in orizzontale o in verticale."""
    import math
    stars = 36
    s = 5

    def nxt() -> float:
        nonlocal s
        s = (s * 1103515245 + 12345) & 0x7FFFFFFF
        return s / 0x7FFFFFFF

    phase, cos, sin = [], [], []
    for i in range(stars):
        angle = math.tau * ((i * 0.618034) % 1.0)
        ph, _twinkle = nxt(), nxt()
        phase.append(int(ph * 256) & 255)
        cos.append(round(127 * math.cos(angle)))
        sin.append(round(127 * math.sin(angle)))
    pow15 = [round(300 * (u / 256) ** 1.5) for u in range(256)]
    roll = [round(31 * math.sin(math.tau * k / 64)) for k in range(64)]
    shooting = [(0.04, (-63, -116), 32, 210), (0.24, (77, -116), 148, 210), (0.43, (-193, -78), 18, 240),
                (0.62, (192, -106), 162, 240), (0.82, (-43, 85), -28, 210)]
    rows = []
    for start, (x0, y0), deg, length in shooting:
        a = math.radians(deg)
        base = abs(deg) if deg > 0 else -deg
        if base > 90:
            base = 180 - base
        rows.append(f"Shot {{ start: {round(start * 1024)}, x0: {x0}, y0: {y0}, dx: {round(256 * math.cos(a))}, "
                    f"dy: {round(256 * math.sin(a))}, length: {length}, streak: {STREAK_DEGREES.index(base)}, "
                    f"flip_x: {str(math.cos(a) < 0).lower()}, flip_y: {str(math.sin(a) < 0).lower()} }}")
    out = ["", "/// Sfondo spaziale (tools/gen_mister_ui.py, `space_consts`).", "pub mod space {",
           f"    pub const STARS: usize = {stars};",
           f"    pub const PHASE: [u8; {stars}] = {phase};",
           f"    pub const COS: [i8; {stars}] = {cos};",
           f"    pub const SIN: [i8; {stars}] = {sin};",
           f"    pub const POW15: [u16; 256] = {pow15};",
           f"    pub const ROLL: [i8; 64] = {roll};",
           f"    pub const SHOOT_FRAMES: i32 = {round(0.045 * 1024)};",
           "    /// Una stella cadente: frame di partenza nel ciclo, partenza dal centro, coseno e seno x 256 della",
           "    /// direzione, lunghezza del percorso, scia (indice di IMG_STREAK) e specchio della scia in x e in y.",
           "    pub struct Shot {",
           "        pub start: i32,", "        pub x0: i32,", "        pub y0: i32,", "        pub dx: i32,", "        pub dy: i32,",
           "        pub length: i32,", "        pub streak: usize,", "        pub flip_x: bool,", "        pub flip_y: bool,",
           "    }",
           f"    pub const SHOOTING: [Shot; {len(shooting)}] = ["]
    out += [f"        {r}," for r in rows]
    out += ["    ];", "}"]
    return out


# Sfondo degli avversari a piena risoluzione (rust/mister-ui/src/bg.rs, come rust/game/src/backdrop.rs con il
# campo largo 320): misure e tabelle che sul PC sono in virgola mobile.
BG_W, BG_H = 320, 240
# indici della tavolozza dello sfondo (bg.rs): 1-3 stelle, 4-10 l'accento dal più scuro al pieno
# (ACC_RAMP / 26 dell'accento), 11 l'accento chiaro, 12-15 i colori del tema
BG_ACC = 4
BG_ACC_RAMP = [3, 5, 8, 11, 15, 20, 26]


def bayer(x: int, y: int) -> float:
    """Soglia del retino ordinato 4x4 (come `bayer` di backdrop.rs)."""
    m = [0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5]
    return (m[(y & 3) * 4 + (x & 3)] + 0.5) / 16


def ramp_index(k: float) -> int:
    """Gradino della rampa dell'accento più vicino alla luminosità `k` (0 = nero: niente pixel)."""
    if k <= 0.06:
        return 0
    best = min(range(len(BG_ACC_RAMP)), key=lambda i: abs(BG_ACC_RAMP[i] / 26 - k))
    return BG_ACC + best


def bg_consts() -> list[str]:
    """Tabelle dello sfondo degli avversari (rust/mister-ui/src/bg.rs):
    - POW75: 105 * u^0,75 per u da 0 a 255 / 256 (raggio delle particelle della galassia del TWIST);
    - GAUSS: 256 * exp(-(d / 26)^2) per d da 0 a 127 pixel (onda dello scudo del GUARDIAN; con d * 2 quella
      larga 13 dei colpi);
    - GLOW: bagliore della stella dell'HAMMER, a retino come il PC: per i due gradini di luce e per le otto
      densità del retino (2, 4, ... 16 su 16), la x da cui comincia la riga (fino al bordo destro), riga per
      riga; 320 = niente;
    - TITAN: il pianeta (centro a 0,42 della larghezza, 215 righe sotto il campo, raggio 270), righe da
      TITAN_TOP: prima x e numero di pixel di ogni riga (TITAN_ROWS, con l'inizio in TITAN_PX), per ogni pixel
      la longitudine x 5 in 256esimi di giro (byte basso) e la luce a retino 0-6 (byte alto); per ogni riga la
      latitudine x 60 e x 8 in 256esimi di giro (TITAN_LAT); il colore per (fascia, luce) in TITAN_IDX;
    - MOON: la luna del TITAN, disco di raggio 5 illuminato da in alto a sinistra a retino: per ogni pixel
      dell'11x11 il colore (0 nero, 1-2 stelle, 12 grigio) o 255 fuori dal disco."""
    import math
    out = ["", "/// Sfondo degli avversari (tools/gen_mister_ui.py, `bg_consts`).", "pub mod bg {"]
    pow75 = [round(105 * ((u + 0.5) / 256) ** 0.75) for u in range(256)]
    gauss = [round(256 * math.exp(-(d / 26) ** 2)) for d in range(128)]
    out += [f"    pub const POW75: [u8; 256] = {pow75};", f"    pub const GAUSS: [u16; 128] = {gauss};"]

    # HAMMER: v = (1 - dist)^2 * 0,42, dist = hypot((350 - x) / 170, (y - 72) / 220); gradino L (1, 2) acceso
    # dove v * 6 + bayer >= L, cioè con densità (v * 6 - (L - 1)) * 16: la densità d dove v * 6 >= L - 1 + (d - 1) / 16
    cx, cy, rx, ry = BG_W + 30, BG_H * 0.3, 170, 220
    glow = []
    for level in (1, 2):
        for d in range(2, 17, 2):
            t = level - 1 + (d - 1) / 16
            dmax = 1 - math.sqrt(t / 2.52)
            row = []
            for y in range(BG_H):
                dy = (y + 0.5 - cy) / ry
                if dmax <= 0 or abs(dy) >= dmax:
                    row.append(BG_W)
                    continue
                w = rx * math.sqrt(dmax * dmax - dy * dy)
                row.append(max(0, min(BG_W, math.ceil(cx - w - 0.5))))
            glow.append(row)
    out.append(f"    pub static GLOW: [[u16; {BG_H}]; 16] = [")
    out += [f"        {r}," for r in glow]
    out.append("    ];")

    # TITAN, come titan_cells e titan_paint di backdrop.rs
    pcx, pcy, pr = BG_W * 0.42, BG_H + 215.0, 270.0
    top = int(BG_H + 215.0 - 270.0)
    lv = [-0.45, -0.75, 0.5]
    n = math.sqrt(sum(c * c for c in lv))
    lv = [c / n for c in lv]
    rows, pix, lat = [], [], []
    for y in range(top, BG_H):
        first, count = None, 0
        for x in range(BG_W):
            nx, ny = (x - pcx) / pr, (y - pcy) / pr
            q2 = 1 - nx * nx - ny * ny
            if q2 <= 0:
                if first is not None:
                    break
                continue
            nz = math.sqrt(q2)
            light = (max(0.0, nx * lv[0] + ny * lv[1] + nz * lv[2]) * 0.55 + 0.07) * nz ** 0.35
            q = min(6, math.floor(light * 6 + bayer(x, y)))
            lon = math.atan2(nx, nz)
            lonu = round(lon * 5 * 256 / math.tau) & 255
            if first is None:
                first = x
            pix.append(lonu | q << 8)
            count += 1
        rows.append((first if first is not None else 0, count, len(pix) - count))
        la = math.asin(-(y - pcy) / pr)
        lat.append((round(la * 60 * 256 / math.tau) & 255, round(la * 8 * 256 / math.tau) & 255))
    # colore per fascia (0 chiara, 1 media, 2 scura) e luce 0-6: base dell'accento scurita verso il bruno
    idx = []
    for k in (1.0, 0.72, 0.45):
        idx.append([ramp_index(k * q / 6) for q in range(7)])
    out += [f"    pub const TITAN_TOP: i32 = {top};",
            f"    /// prima x, pixel, posto del primo in TITAN_PX, per riga da TITAN_TOP",
            f"    pub const TITAN_ROWS: [(u16, u16, u16); {len(rows)}] = {[tuple(r) for r in rows]};".replace("[(", "[\n        (").replace("), (", "),\n        (").replace(")]", "),\n    ]"),
            f"    pub const TITAN_LAT: [(u8, u8); {len(lat)}] = {lat};",
            f"    pub const TITAN_IDX: [[u8; 7]; 3] = {idx};",
            f"    pub static TITAN_PX: [u16; {len(pix)}] = ["]
    for k in range(0, len(pix), 24):
        out.append("        " + " ".join(f"{v}," for v in pix[k:k + 24]))
    out.append("    ];")

    # luna: disco di raggio 5 illuminato da (-0,6, -0,6), luce a retino in 4 gradini; 255 fuori dal disco
    moon = []
    for y in range(-5, 6):
        for x in range(-5, 6):
            if x * x + y * y > 25:
                moon.append(255)
                continue
            nz = math.sqrt(max(0.0, 1 - (x * x + y * y) / 25))
            l = max(0.0, (x / 5) * -0.6 + (y / 5) * -0.6 + nz * 0.5) * 0.8 + 0.1
            q = math.floor(l * 4 + bayer(x + 64, y + 64))
            moon.append([0, 1, 1, 2, 12][min(4, q)])
    out.append(f"    pub const MOON: [u8; 121] = {moon};")
    out.append("}")
    return out


def unplug_consts() -> list[str]:
    """Fine di OMEGA (Part::Unplug di rust/game/src/ending_ui.rs, assets/ending): la spina strappata e il rack,
    320x240 a 16 colori. Per ognuna i pixel a 4 bit, 8 per parola con il primo nei bit bassi (il comando PX8 di
    bg_render.v), e la tavolozza RGB; l'indice 0 è il nero (niente sfondo)."""
    out = ["", "/// Fine di OMEGA (tools/gen_mister_ui.py, `unplug_consts`).", "pub mod unplug {"]
    for name in ("plug", "rack"):
        im = Image.open(theme.asset(f"ending/omega_{name}.png"))
        assert im.mode == "P" and im.size == (320, 240), name
        px = list(im.getdata())
        assert max(px) < 16, name
        pal = im.getpalette()[:48]
        cols = [(pal[3 * i] << 16) | (pal[3 * i + 1] << 8) | pal[3 * i + 2] for i in range(16)]
        words = [sum(px[k + j] << (4 * j) for j in range(8)) for k in range(0, len(px), 8)]
        out.append(f"    pub const {name.upper()}_PAL: [u32; 16] = [" + ", ".join(f"0x{c:06X}" for c in cols) + "];")
        out.append(f"    pub static {name.upper()}: [u32; {len(words)}] = [")
        for k in range(0, len(words), 10):
            out.append("        " + " ".join(f"0x{w:08X}," for w in words[k:k + 10]))
        out.append("    ];")
    out.append("}")
    return out


# ------------------------------------------------------------------ storia

# Illustrazioni della storia nella ROM del firmware, compresse: pixel a 4 bit uno dopo l'altro, in
# gettoni di byte. Un byte c < 0x80: c + 1 pixel letterali, che seguono due per byte (il primo nei 4 bit
# alti). Un byte c >= 0x80: una copia di ((c >> 2) & 31) + 3 pixel da d pixel prima, con d =
# ((c & 3) << 8) | il byte dopo (1-1023). Il decodificatore del firmware (rust/mister-ui/src/story.rs)
# tiene gli ultimi 1024 pixel in un anello e scrive l'immagine nello sfondo a pezzi, qualche riga per frame.
STORY_WIN = 1023
STORY_MIN, STORY_MAX = 3, 34
STORY_INKS = {"white": 0, "yellow": 1, "accent": 2, "omega": 3}
STORY_ANIMS = {"none": 0, "cycle": 1, "pulse": 2, "shine": 3}
STORY_KINDS = ["arcade", "titan", "hammer", "twist", "blaster", "rush", "guardian"]


def story_pack(px: list[int]) -> bytes:
    """Comprime i pixel (vedi sopra): avido, con le posizioni recenti di ogni terna di pixel."""
    out = bytearray()
    lit: list[int] = []
    heads: dict[tuple[int, int, int], list[int]] = {}

    def flush() -> None:
        while lit:
            run = lit[:128]
            del lit[:128]
            out.append(len(run) - 1)
            for k in range(0, len(run), 2):
                out.append((run[k] << 4) | (run[k + 1] if k + 1 < len(run) else 0))

    def remember(at: int) -> None:
        if at + 2 < len(px):
            heads.setdefault((px[at], px[at + 1], px[at + 2]), []).append(at)

    i, n = 0, len(px)
    while i < n:
        best, best_d = 0, 0
        if i + 2 < n:
            cands = heads.get((px[i], px[i + 1], px[i + 2]), [])
            for j in reversed(cands[-64:]):
                d = i - j
                if d > STORY_WIN:
                    break
                ln = 0
                while ln < STORY_MAX and i + ln < n and px[j + ln] == px[i + ln]:
                    ln += 1
                if ln > best:
                    best, best_d = ln, d
                    if ln == STORY_MAX:
                        break
        if best >= STORY_MIN:
            flush()
            out.append(0x80 | ((best - STORY_MIN) << 2) | (best_d >> 8))
            out.append(best_d & 0xFF)
            for k in range(i, i + best):
                remember(k)
            i += best
        else:
            lit.append(px[i])
            remember(i)
            i += 1
    flush()
    return bytes(out)


def story_unpack(data: bytes, n: int) -> list[int]:
    """Il decodificatore del firmware, per controllare la compressione."""
    px: list[int] = []
    k = 0
    while len(px) < n:
        c = data[k]
        k += 1
        if c < 0x80:
            run = c + 1
            for j in range(run):
                b = data[k + j // 2]
                px.append(b >> 4 if j % 2 == 0 else b & 15)
            k += (run + 1) // 2
        else:
            ln = ((c >> 2) & 31) + STORY_MIN
            d = ((c & 3) << 8) | data[k]
            k += 1
            for _ in range(ln):
                px.append(px[-d])
    return px


def story_consts() -> list[str]:
    """La storia (assets/story/story.json, rust/game/src/story.rs): testi, tempi e illustrazioni compresse
    per rust/mister-ui/src/story.rs; scrive anche rtl/gen/pong_story.vh con i tempi per pong_top."""
    import json
    spec = json.loads(theme.asset("story/story.json").read_text(encoding="utf-8"))
    names = ["intro_glass", "intro_omega", "intro_group"] + [f"ending_{k}" for k in STORY_KINDS]
    if theme.P77:
        # PADD 77: la città e l'arena al posto del vetro (le illustrazioni nell'ordine di story.json)
        names = list(spec["images"])
        assert names[-len(STORY_KINDS):] == [f"ending_{k}" for k in STORY_KINDS], names
        # e le città dietro il campo (assets/padd77/backdrops, il livello fermo di backdrop77.rs: test
        # mister_stills_77), nell'ordine di PaddleKind e poi OMEGA, da story::CITY
        city0 = len(names)
        names += [f"city_{k}" for k in STORY_KINDS + ["omega"]]

    def text(s: str) -> str:
        assert len(s) <= 36 and all(" " <= c <= "Z" or c in "'!?.,:%-" for c in s), s
        return 'b"' + s.replace("\\", "\\\\").replace('"', '\\"') + '"'

    def lines(ls: list) -> str:
        return "&[" + ", ".join(f"({STORY_INKS[c]}, {text(s)})" for c, s in ls) + "]"

    out = ["", "/// Storia (assets/story/story.json; tools/gen_mister_ui.py, `story_consts`).", "pub mod story {",
           "    /// colori delle righe: bianco, giallo, colore del personaggio, viola di OMEGA",
           "    pub const WHITE: u8 = 0;", "    pub const YELLOW: u8 = 1;", "    pub const ACCENT: u8 = 2;",
           "    pub const OMEGA: u8 = 3;", "    pub type Line = (u8, &'static [u8]);"]
    for key in ("char_frames", "type_at", "card_type_at", "page_frames", "card_frames", "ending_frames",
                "unplug_frames", "rack_at", "warning_frames", "fade_in", "fade_out"):
        out.append(f"    pub const {key.upper()}: i32 = {spec[key]};")
    # illustrazioni
    total = 0
    for idx, name in enumerate(names):
        im = Image.open(theme.asset(f"backdrops/{name[5:]}.png" if name.startswith("city_") else f"story/{name}.png"))
        assert im.mode == "P" and im.size == (320, 240), name
        px = list(im.getdata())
        assert max(px) < 16, name
        data = story_pack(px)
        assert story_unpack(data, len(px)) == px, name
        total += len(data)
        pal = im.getpalette()[:48]
        cols = [(pal[3 * i] << 16) | (pal[3 * i + 1] << 8) | pal[3 * i + 2] for i in range(16)]
        groups = sorted(((g["range"][0], g["range"][1], STORY_ANIMS[g["anim"]])
                         for g in spec["images"].get(name, {}).values()), key=lambda g: g[0])
        out.append(f"    pub const {name.upper()}: usize = {idx};")
        out.append(f"    pub const {name.upper()}_PAL: [u32; 16] = [" + ", ".join(f"0x{c:06X}" for c in cols) + "];")
        out.append(f"    pub const {name.upper()}_GROUPS: &[(u8, u8, u8)] = &[" +
                   ", ".join(f"({a}, {b}, {m})" for a, b, m in groups) + "];")
        out.append(f"    pub static {name.upper()}_DATA: [u8; {len(data)}] = [")
        for k in range(0, len(data), 24):
            out.append("        " + " ".join(f"{b}," for b in data[k:k + 24]))
        out.append("    ];")
    if theme.P77:
        out.append("    /// PADD 77: prima delle città dietro il campo (PaddleKind, poi OMEGA): i colori 8, 9 e 10 sono i")
        out.append("    /// tre toni dell'accento (4, 8 e 13 sedicesimi, `Acc` di backdrop77.rs)")
        out.append(f"    pub const CITY: usize = {city0};")
    out.append(f"    /// le illustrazioni: dati compressi ({total} byte in tutto), tavolozza e gruppi di colori animati")
    out.append("    pub type Image = (&'static [u8], [u32; 16], &'static [(u8, u8, u8)]);")
    out.append("    pub static IMAGES: [Image; %d] = [" % len(names))
    for name in names:
        u = name.upper()
        out.append(f"        (&{u}_DATA, {u}_PAL, {u}_GROUPS),")
    out.append("    ];")
    # testi
    pages = spec["intro"]
    out.append(f"    /// pagine dell'introduzione: illustrazione (-1 nessuna) e righe")
    out.append(f"    pub const INTRO: [(i32, &[Line]); {len(pages)}] = [")
    for pg in pages:
        img = names.index(pg["image"]) if pg["image"] else -1
        out.append(f"        ({img}, {lines(pg['lines'])}),")
    out.append("    ];")
    order = STORY_KINDS + ["omega"]
    cards = spec["cards"]
    out.append("    /// schede: mestiere, casa e frase (PaddleKind, poi OMEGA)")
    out.append("    pub const JOB: [&[u8]; 8] = [" + ", ".join(text("JOB: " + cards[k]["job"]) for k in order) + "];")
    out.append("    pub const HOME: [&[u8]; 8] = [" + ", ".join(text("HOME: " + cards[k]["home"]) for k in order) + "];")
    out.append("    pub const QUOTE: [[&[u8]; 2]; 8] = [" + ", ".join(
        "[" + ", ".join(text(q) for q in cards[k]["quote"]) + "]" for k in order) + "];")
    assert all(len(cards[k]["quote"]) == 2 for k in order) and len(spec["mirror"]) == 2
    out.append("    pub const MIRROR: [&[u8]; 2] = [" + ", ".join(text(q) for q in spec["mirror"]) + "];")
    out.append(f"    pub const WARNING: &[Line] = {lines(spec['warning'])};")
    out.append(f"    pub const PLUG: &[Line] = {lines(spec['omega_ending']['plug'])};")
    out.append(f"    pub const RACK: &[Line] = {lines(spec['omega_ending']['rack'])};")
    out.append("    /// finali dei personaggi (PaddleKind)")
    out.append("    pub const ENDING: [&[Line]; 7] = [" + ", ".join(lines(spec["endings"][k]) for k in STORY_KINDS) + "];")
    out.append("}")
    pages_frames = spec["page_frames"] * len(pages)
    assert pages_frames < 2048 and spec["unplug_frames"] < 512 and spec["warning_frames"] < 2048
    (OUT / "pong_story.vh").write_text(
        "// Generato da tools/gen_mister_ui.py (assets/story/story.json): non modificare a mano.\n"
        "// Tempi della storia in frame (rust/game/src/story.rs).\n"
        f"localparam [10:0] STORY_INTRO_FRAMES = 11'd{pages_frames};   // introduzione dell'attract (M_STORY)\n"
        f"localparam [10:0] STORY_CARD_FRAMES = 11'd{spec['card_frames']};   // scheda dell'avversario (M_INTRO)\n"
        f"localparam [10:0] STORY_WARNING_FRAMES = 11'd{spec['warning_frames']};   // allarme di OMEGA\n"
        f"localparam integer STORY_ENDING_FRAMES = {spec['ending_frames']};   // finale del personaggio\n"
        f"localparam [8:0]  STORY_UNPLUG_FRAMES = 9'd{spec['unplug_frames']};   // fine di OMEGA\n",
        encoding="ascii", newline="\n")
    print(f"storia: {len(names)} illustrazioni, {total} byte compresse")
    return out


def rust_name(name: str) -> str:

    return "IMG_" + name.upper()


def main() -> None:
    glyphs = {c: glyph(c) for c in CHARS}
    checked = check_texts(glyphs)

    gfx = Gfx()
    if theme.P77:
        # PADD 77: il logo a colori, a 4 bit (256 pixel = 32 parole per riga)
        gfx.add("logo", logo_77()[0], 4)
    else:
        gfx.add("logo", mask_px(attract.splash_masks()), 1)
    gfx.add("next", mask_px(attract.next_mask()), 1)
    for d, cell in enumerate(score_digits()):
        gfx.add(f"score_{d}", cell, 1)
    import gen_next_assets
    for b, icon in enumerate(gen_next_assets.ICONS):
        gfx.add(f"icon_{b}", [[1 if ch == "#" else 0 for ch in row] for row in icon], 1)
    # titoli disegnati (assets/titles): 4 bit per pixel, il ruolo del colore (0 trasparente)
    # (dalla 4.4.0 anche la targa WARNING! e il sigillo di OMEGA)
    for name in ["challenger", "perfect"] + [f"name_{k}" for k in KINDS] + ["warning", "name_omega"]:
        px = title_px(name)
        if name == "name_omega" and not theme.P77:
            # il logo di OMEGA si disegna con la sua tavolozza (pal::TL_OMEGA, il rosso nel suo viola),
            # che sta negli ultimi indici liberi: rosso e rosso scuro (ruoli 7 e 8) passano ai ruoli 4 e
            # 5, che il logo non usa, così la tavolozza non va oltre l'indice 255
            assert not any(v in (4, 5) for row in px for v in row), "il logo di OMEGA usa i ruoli 4 o 5"
            px = [[{7: 4, 8: 5}.get(v, v) for v in row] for row in px]
        gfx.add(name, px, 4)
    paddles = paddle_images(gfx)
    # mezzeria delle schermate di scelta (trattini di 4 righe ogni 8, larghi 2) e bordo delle capsule
    gfx.add("pick_net", [[1, 1] if y % 8 < 4 else [0, 0] for y in range(160)], 1)
    cap = 12
    gfx.add("cap_frame", [[1 if x in (0, cap - 1) or y in (0, cap - 1) else 0 for x in range(cap)] for y in range(cap)], 1)
    # VS dello schermo VS (assets/titles/vs.png, ruoli dei colori come PERFECT, qui in oro): a scala 1, 2 e
    # 3 (lo schermo a oggetti ingrandisce solo di 2, 4 e 8, e dei pixel in più non ne fa)
    vs_art = title_px("vs")
    for s in (1, 2, 3):
        gfx.add(f"vs{s}", [[v for v in row for _ in range(s)] for row in vs_art for _ in range(s)], 4)
    # scie delle stelle cadenti dello sfondo spaziale, per angolo (le altre si ottengono specchiando)
    for deg in STREAK_DEGREES:
        gfx.add(f"streak_{deg}", streak_px(deg), 4)
    howto = howto_assets(gfx)
    ending = ending_assets(gfx)
    # immagini nella DDR3 (file padd_gfx.rom, caricato dal .mra all'avvio): il firmware le copia
    # nella finestra (WIN_BASE) quando servono; la loro base è la parola nel file
    ddr = Gfx()
    portraits = portrait_assets(gfx, ddr)
    ships = ship_assets(ddr)
    assert len(gfx.words) <= WIN_BASE, f"ROM grafica oltre la finestra della DDR3 ({len(gfx.words)} parole)"

    OUT.mkdir(parents=True, exist_ok=True)
    font_rom = [glyphs[c][y] if i < len(CHARS) else 0 for i, c in enumerate(CHARS + "\0" * (256 - len(CHARS)))
                for y in range(8)]
    (OUT / "ui_font.hex").write_text("".join(f"{b:02x}\n" for b in font_rom), encoding="ascii", newline="\n")
    # due memorie: le prime GFX_SPLIT parole e il resto (vedi l'intestazione)
    low, high = gfx.words[:GFX_SPLIT], gfx.words[GFX_SPLIT:] or [0]
    (OUT / "ui_gfx.hex").write_text("".join(f"{w:08x}\n" for w in low), encoding="ascii", newline="\n")
    (OUT / "ui_gfx2.hex").write_text("".join(f"{w:08x}\n" for w in high), encoding="ascii", newline="\n")
    # DDR3: parole a 32 bit little endian, nell'ordine del file (due per parola a 64 bit della DDR3)
    (OUT / "padd_gfx.rom").write_bytes(b"".join(w.to_bytes(4, "little") for w in ddr.words))
    (OUT / "ui_gfx.vh").write_text(
        "// Generato da tools/gen_mister_ui.py: non modificare a mano.\n"
        f"localparam integer UI_GFX_WORDS = {len(gfx.words)};\n"
        f"localparam integer UI_GFX_AW = {max(1, (len(gfx.words) - 1).bit_length())};\n"
        f"// prima parte (ui_gfx.hex) e seconda (ui_gfx2.hex, dall'indirizzo {GFX_SPLIT})\n"
        f"localparam integer UI_GFX1_WORDS = {len(low)};\n"
        f"localparam integer UI_GFX2_WORDS = {len(high)};\n"
        f"localparam integer UI_GFX2_AW = {max(1, (len(high) - 1).bit_length())};\n"
        f"// finestra della DDR3: base nello spazio delle immagini e parole\n"
        f"localparam integer UI_WIN_BASE = {WIN_BASE};\n"
        f"localparam integer UI_WIN_WORDS = {WIN_WORDS};\n"
        f"// file padd_gfx.rom (parole a 32 bit)\n"
        f"localparam integer UI_DDR_WORDS = {len(ddr.words)};\n",
        encoding="ascii", newline="\n")

    # il carattere 0x7F (DEL) è "©"
    ascii_map = [CHARS.index(chr(c)) if chr(c) in CHARS else CHARS.index(" ") for c in range(128)]
    ascii_map[0x7F] = CHARS.index("©")
    lines = [
        "//! Generato da tools/gen_mister_ui.py: non modificare a mano.",
        "//! Codici del font 8x8 e immagini della ROM grafica dello schermo a oggetti.",
        "",
        "use crate::Img;",
        "",
        "/// Codice del font di ogni carattere ASCII (quelli che mancano diventano spazi; 0x7F è \"©\").",
        "pub const FONT_MAP: [u8; 128] = [",
    ]
    for k in range(0, 128, 16):
        lines.append("    " + " ".join(f"{v}," for v in ascii_map[k:k + 16]))
    lines += ["];", f"/// Codice di \"©\".", f"pub const CODE_COPY: u8 = {CHARS.index('©')};"]
    cols = [0] * 256
    for i, c in enumerate(CHARS):
        cols[i] = 0
        for y in range(8):
            cols[i] |= glyphs[c][y]
    lines.append("/// Colonne con l'inchiostro di ogni codice del font (bit 7 = colonna 0): le lettere delle")
    lines.append("/// scritte animate sono gruppi di colonne accese, come `verilog_letters` di gen_attract_assets.py.")
    lines.append("pub const FONT_COLS: [u8; 256] = [")
    for k in range(0, 256, 16):
        lines.append("    " + " ".join(f"{v}," for v in cols[k:k + 16]))
    lines += ["];", ""]
    for name, base, w, h, bpp_sh, stride_sh in gfx.images:
        lines.append(f"pub const {rust_name(name)}: Img = Img {{ base: {base}, w: {w}, h: {h}, "
                     f"bpp_sh: {bpp_sh}, stride_sh: {stride_sh} }};")
    lines.append("// immagini nella DDR3: `base` è la parola nel file padd_gfx.rom; si disegnano dopo averle")
    lines.append("// copiate nella finestra (`Win`)")
    for name, base, w, h, bpp_sh, stride_sh in ddr.images:
        lines.append(f"pub const {rust_name(name)}: Img = Img {{ base: {base}, w: {w}, h: {h}, "
                     f"bpp_sh: {bpp_sh}, stride_sh: {stride_sh} }};")
    lines.append("/// Finestra della DDR3 nello spazio delle immagini: base e parole (ui_render.v).")
    lines.append(f"pub const WIN_BASE: u16 = {WIN_BASE};")
    lines.append(f"pub const WIN_WORDS: u16 = {WIN_WORDS};")
    lines.append("/// Parole del file padd_gfx.rom.")
    lines.append(f"pub const DDR_WORDS: u32 = {len(ddr.words)};")
    lines += attract_consts()
    lines += space_consts()
    lines += bg_consts()
    lines += unplug_consts()
    lines += story_consts()
    if theme.P77:
        lines += theme77_consts()
    lines.append("/// Cifre dei punteggi (22x22), dalla 0 alla 9.")
    lines.append("pub const IMG_SCORE: [Img; 10] = [" + ", ".join(rust_name(f"score_{d}") for d in range(10)) + "];")
    lines += game_consts()
    lines += howto
    lines += paddles
    lines += ending
    lines += portraits
    lines += ships
    lines.append("/// Icone 9x9 dei bonus (codici dei bonus).")
    lines.append("pub const IMG_ICON: [Img; 8] = [" + ", ".join(rust_name(f"icon_{b}") for b in range(8)) + "];")
    lines.append("/// Nomi disegnati degli avversari (PaddleKind).")
    lines.append("pub const IMG_NAME: [Img; 7] = [" + ", ".join(rust_name(f"name_{k}") for k in KINDS) + "];")
    lines.append(f"pub const IMG_STREAK: [Img; {len(STREAK_DEGREES)}] = [" + ", ".join(
        rust_name(f"streak_{deg}") for deg in STREAK_DEGREES) + "];")
    RUST.parent.mkdir(parents=True, exist_ok=True)
    RUST.write_text("\n".join(lines) + "\n", encoding="utf-8", newline="\n")
    print(f"font: {len(CHARS)} caratteri, {checked} scritte controllate; grafica: {len(gfx.images)} immagini, "
          f"{len(gfx.words)} parole ({-(-len(gfx.words) * 32 // 10240)} M10K); DDR3: {len(ddr.images)} immagini, "
          f"{len(ddr.words)} parole, finestra {WIN_WORDS} parole ({-(-WIN_WORDS * 32 // 10240)} M10K)")


if __name__ == "__main__":
    main()
