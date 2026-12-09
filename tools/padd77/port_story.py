"""PADD 77: testi della storia (assets/padd77/story/story.json) e l'illustrazione dei piloti (intro_group.png).

story.json ha la struttura completa di assets/story/story.json (tempi e campi di PADD, letti dal gioco
e da tools/gen_mister_ui.py) con i testi di local/padd77/texts/story_77.json, senza ironia, e le
illustrazioni di PADD 77: intro_city, intro_arena, intro_omega, intro_group e i sette ending_*.
intro_group.png è local/padd77/group/intro_group_77.png (320x240, 16 colori), già nel formato giusto.

Gruppi di colori delle illustrazioni (`images`): per intro_group i colori dei piloti; per le altre
(fatte da tools/padd77/gen_*) quelli di `images` in tools/padd77/story_groups_77.json, o del file
indicato con --groups; un'illustrazione che lì non c'è resta senza gruppi.

Uso (dalla radice del repository): python tools/padd77/port_story.py [--groups FILE]
"""

from __future__ import annotations

import argparse
import json
import shutil
import sys
from pathlib import Path

from PIL import Image

sys.path.insert(0, str(Path(__file__).resolve().parent))
from padd77_common import OUT, ROOT, SRC, rel, write_json  # noqa: E402

TEXT_KEYS = ["intro", "cards", "mirror", "warning", "endings", "omega_ending"]
KINDS = ["arcade", "titan", "hammer", "twist", "blaster", "rush", "guardian"]
IMAGES = ["intro_city", "intro_arena", "intro_omega", "intro_group"] + [f"ending_{k}" for k in KINDS]
# intro_group_77.png: un colore per pilota negli indici 8-15
GROUP_COLORS = ["red", "orange", "gold", "green", "cyan", "blue", "purple", "omega"]
MAX_LINE = 36


def lines_of(text: dict) -> list[str]:
    """Tutte le righe dei testi, per controllarne la lunghezza."""
    out = [line for page in text["intro"] for _, line in page["lines"]]
    for card in text["cards"].values():
        out += [card["job"], card["home"], *card["quote"]]
    out += text["mirror"] + [line for _, line in text["warning"]]
    out += [line for lines in text["endings"].values() for _, line in lines]
    out += [line for lines in text["omega_ending"].values() for _, line in lines]
    return out


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--groups", type=Path, default=ROOT / "tools/padd77/story_groups_77.json",
                        help="gruppi di colori delle illustrazioni (chiave images)")
    args = parser.parse_args()
    base = json.loads((ROOT / "assets/story/story.json").read_text(encoding="utf-8"))
    text = json.loads((SRC / "texts" / "story_77.json").read_text(encoding="utf-8"))
    long = [line for line in lines_of(text) if len(line) > MAX_LINE]
    assert not long, f"righe oltre {MAX_LINE} caratteri: {long}"
    spec = dict(base)
    spec["comment"] = (
        "Storia di PADD 77 (tools/padd77/port_story.py): Neo Arcadia, la Grid League di OMEGA. Stessa struttura, "
        "tempi e regole di assets/story/story.json; testi di local/padd77/texts/story_77.json."
    )
    for key in TEXT_KEYS:
        assert set(text[key]) == set(base[key]) if isinstance(base[key], dict) else True, key
        spec[key] = text[key]
    out = OUT / "story"
    extra = json.loads(args.groups.read_text(encoding="utf-8"))["images"] if args.groups.is_file() else {}
    unknown = set(extra) - set(IMAGES)
    assert not unknown, f"gruppi di illustrazioni sconosciute: {unknown}"
    images = {name: extra.get(name, {}) for name in IMAGES}
    images["intro_group"] = {c: {"range": [8 + i, 9 + i], "anim": "none"} for i, c in enumerate(GROUP_COLORS)}
    used = {page["image"] for page in spec["intro"]}
    assert used <= set(IMAGES), f"illustrazioni sconosciute: {used - set(IMAGES)}"
    spec["images"] = images
    write_json(out / "story.json", spec)

    group = SRC / "group" / "intro_group_77.png"
    im = Image.open(group)
    assert im.mode == "P" and im.size == (320, 240) and max(im.getdata()) < 16, group.name
    shutil.copyfile(group, out / "intro_group.png")
    print(f"{rel(out)}: story.json, intro_group.png")


if __name__ == "__main__":
    main()
