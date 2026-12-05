"""Genera mister/rtl/gen/pong_next.vh: icone e scritte della modalità NEXT per il core MiSTer.

Uso:
    python tools/gen_next_assets.py

Le icone 9x9 sono le stesse di rust/game/src/next_ui.rs (stesso ordine dei codici dei bonus:
0 TELEPORT, 1 SMASH, 2 SLOW, 3 CURVE, 4 GHOST, 5 SUPER, 6 STEER, 7 BULLET); le scritte usano Press Start 2P
a 8 px come quelle dell'attract (`text_mask` di tools/gen_attract_assets.py), celle di 8x8 pixel. Per le mosse
speciali: i loro nomi e "MAX" davanti al nome della mossa di livello 2 (la mossa armata non ha un
segno accanto alla racchetta: lampeggia la sua barra). La schermata HOW TO PLAY ha un generatore suo,
tools/gen_howto_assets.py.
"""

from __future__ import annotations

import math
from pathlib import Path

from PIL import Image

from gen_attract_assets import text_mask, verilog_rom

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "mister" / "rtl" / "gen" / "pong_next.vh"

ICONS = [
    ["#.......#", "#.......#", "#....#..#", "#.....#.#", "#.#######", "#.....#.#", "#....#..#", "#.......#", "#.......#"],
    ["......##.", ".....##..", "....##...", "...##....", "..######.", "....##...", "...##....", "..##.....", ".##......"],
    ["#########", ".#.....#.", "..#...#..", "...#.#...", "....#....", "...#.#...", "..#.#.#..", ".#.###.#.", "#########"],
    ["......###", ".....####", "....#.###", "...#.....", "..#......", "..#......", "..#......", "...#.....", "....####."],
    ["..#.#.#..", ".........", "#.......#", ".........", "#...#...#", ".........", "#.......#", ".........", "..#.#.#.."],
    ["#...#...#", ".#..#..#.", "..#.#.#..", "...###...", "#########", "...###...", "..#.#.#..", ".#..#..#.", "#...#...#"],
    ["..#####..", ".#.....#.", "#.......#", "#.......#", "#########", "#...#...#", "#...#...#", ".#..#..#.", "..#####.."],
    ["..#......", ".#..#....", "#..#.....", "#.#.####.", "#.#.#####", "#.#.####.", "#..#.....", ".#..#....", "..#......"],
]

# BULLET (codice 7) arriva solo dalle capsule; nel core MiSTer i codici dei bonus sono a 4 bit e il
# posto vuoto è 8 (vedi rust/trace, `bonus_code`)
NAMES = ["TELEPORT", "SMASH", "SLOW", "CURVE", "GHOST", "SUPER", "STEER", "BULLET"]
# mosse speciali, nell'ordine dei codici di `Special` meno 1
MOVES = ["STRAIGHT SHOT", "RISING STRIKE"]
# tipi di racchetta, nell'ordine di `PaddleKind`, con la frase della schermata di scelta
KINDS = ["ARCADE", "TITAN", "HAMMER", "TWIST", "BLASTER", "RUSH", "GUARDIAN"]
TAGS = ["MORE BONUSES", "TALL BUT SLOW", "POWER SHOTS", "TILTS WITH SPEED", "SHOOTS CAPSULES", "LONG DASH",
        "FIVE-PIECE WALL"]
STRINGS = {
    "nx_pick": "PICK 3 BONUSES",
    "nx_ready": "READY!",
    "nx_p1": "P1",
    "nx_p2": "P2",
    "nx_cpu": "CPU",
    "nx_of3": "/3",
    "nx_cursor": ">",
    "nx_bang": "!",
    **{f"nx_name{i}": name for i, name in enumerate(NAMES)},
    "nx_ppick": "PICK YOUR PADDLE",
    "nx_ok": "OK",
    **{f"nx_kind{i}": name for i, name in enumerate(KINDS)},
    **{f"nx_tag{i}": tag for i, tag in enumerate(TAGS)},
    **{f"nx_move{i}": name for i, name in enumerate(MOVES)},
    "nx_max": "MAX",
}


def text_masks() -> dict[str, Image.Image]:
    return {name: text_mask(text) for name, text in STRINGS.items()}


def icon_rom() -> str:
    lines = ["// icone 9x9 dei bonus: riga `row` dell'icona `bonus` (bit 8 = colonna di sinistra)",
             "function [8:0] icon_row(input [2:0] bonus, input [3:0] row);", "    case ({bonus, row})"]
    for b, icon in enumerate(ICONS):
        for r, text in enumerate(icon):
            bits = text.replace("#", "1").replace(".", "0")
            if "1" in bits:
                lines.append(f"        {{3'd{b}, 4'd{r}}}: icon_row = 9'b{bits};")
    lines += ["        default: icon_row = 9'd0;", "    endcase", "endfunction",
              "function icon_lit(input [2:0] bonus, input [9:0] dx, input [9:0] dy);",
              "    reg [8:0] r;",
              "    begin",
              "        r = icon_row(bonus, dy[3:0]);",
              "        icon_lit = (dx < 9 && dy < 9) ? r[8 - dx] : 1'b0;",
              "    end",
              "endfunction"]
    return "\n".join(lines) + "\n"


def names_rom(masks: dict[str, Image.Image], func: str, prefix: str, count: int, arg: str, bits: int) -> str:
    """Scritta per codice (nome di un bonus, di un tipo di racchetta, frase): larghezza e pixel acceso."""
    lines = [f"function [{bits - 1}:0] {func}_w(input [2:0] {arg});", f"    case ({arg})"]
    lines += [f"        3'd{i}: {func}_w = {masks[f'{prefix}{i}'].size[0]};" for i in range(count)]
    lines += [f"        default: {func}_w = 0;", "    endcase", "endfunction",
              f"function {func}_lit(input [2:0] {arg}, input [9:0] dx, input [9:0] dy);",
              f"    case ({arg})"]
    lines += [f"        3'd{i}: {func}_lit = {prefix}{i}_lit(dx, dy);" for i in range(count)]
    lines += [f"        default: {func}_lit = 1'b0;", "    endcase", "endfunction"]
    return "\n".join(lines) + "\n"


def cols_rom(name: str, mask: Image.Image) -> str:
    """Colonne con almeno un pixel acceso: sotto di loro i trattini e, al colpo, i blocchi della
    scritta della mossa speciale (come le lettere di `ink_boxes` in rust/game/src/render.rs)."""
    w, h = mask.size
    bits = "".join("1" if any(mask.getpixel((x, y)) for y in range(h)) else "0" for x in range(w))
    return "\n".join([f"localparam [{w - 1}:0] {name.upper()}_COLS = {w}'b{bits};",
                      f"function {name}_col(input [9:0] dx);",
                      f"    {name}_col = (dx < {w}) ? {name.upper()}_COLS[{w - 1} - dx] : 1'b0;",
                      "endfunction"]) + "\n"


def kind_letters_rom(masks: dict[str, Image.Image]) -> str:
    """Lettere dei nomi dei tipi di racchetta (gruppi di colonne accese separati da colonne vuote):
    `kind_l1(kind, i)` è la colonna dopo la lettera i, `kind_letters(kind)` quante sono. Le usano le
    presentazioni della CHALLENGE, che scrivono il nome una lettera alla volta."""
    spans = []
    for i in range(len(KINDS)):
        mask = masks[f"nx_kind{i}"]
        w, h = mask.size
        cur, start = [], None
        for x in range(w + 1):
            lit = x < w and any(mask.getpixel((x, y)) for y in range(h))
            if lit and start is None:
                start = x
            elif not lit and start is not None:
                cur.append((start, x))
                start = None
        spans.append(cur)
    lines = ["function [6:0] kind_l1(input [2:0] kind, input [3:0] i);", "    case ({kind, i})"]
    for k, s in enumerate(spans):
        lines += [f"        {{3'd{k}, 4'd{i}}}: kind_l1 = 7'd{b};" for i, (_, b) in enumerate(s)]
    lines += ["        default: kind_l1 = 7'd127;", "    endcase", "endfunction",
              "function [3:0] kind_letters(input [2:0] kind);", "    case (kind)"]
    lines += [f"        3'd{k}: kind_letters = 4'd{len(s)};" for k, s in enumerate(spans)]
    lines += ["        default: kind_letters = 4'd0;", "    endcase", "endfunction"]
    return "\n".join(lines) + "\n"


# scritte della mossa speciale: colonne occupate (`cols_rom`)
COL_MASKS = ["nx_p1", "nx_p2", "nx_max", "nx_move0", "nx_move1", "nx_bang"]


def sin_rom() -> str:
    """Seno in Q8 (256 = 1) su 64 passi per giro: la racchetta che ruota con il SUPER."""

    lines = ["function signed [9:0] sin_q8(input [5:0] i);", "    case (i)"]
    lines += [f"        6'd{i}: sin_q8 = {round(256 * math.sin(2 * math.pi * i / 64))};" for i in range(64)]
    lines += ["    endcase", "endfunction"]
    return "\n".join(lines) + "\n"


def main() -> None:
    masks = text_masks()
    parts = ["// Generato da tools/gen_next_assets.py: non modificare a mano.\n", icon_rom(), sin_rom()]
    parts += [verilog_rom(name, mask) for name, mask in masks.items()]
    parts += [cols_rom(name, masks[name]) for name in COL_MASKS]
    parts.append(kind_letters_rom(masks))
    parts.append(names_rom(masks, "name", "nx_name", len(NAMES), "bonus", 6))
    parts.append(names_rom(masks, "kind_name", "nx_kind", len(KINDS), "kind", 7))
    parts.append(names_rom(masks, "tag", "nx_tag", len(TAGS), "kind", 7))
    parts.append(names_rom(masks, "move", "nx_move", len(MOVES), "move", 7))
    OUT.write_text("\n".join(parts), encoding="utf-8")
    sizes = ", ".join(f"{n} {m.size[0]}x{m.size[1]}" for n, m in masks.items())
    print(f"{OUT}: {len(ICONS)} icone, {sizes}")


if __name__ == "__main__":
    main()
