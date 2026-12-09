"""PADD 77: sprite delle sette racchette in assets/padd77/ships/sprites.

Partenza: local/padd77/paddles2/{nome}_77.png (compito 31: scafi in cromo scuro con la fascia di stato
più larga). Sono già nel formato del gioco (rust/game/src/ships.rs): indici = ruoli BODY, SHADE,
MARK..., 16-18 gli agganci, blocco di testo "paddedit" con `front`; la tavolozza del PNG è solo
un'anteprima. I colori veri vengono dai ruoli: in PADD 77 i grigi, il nero e l'ombra di
`theme::SHIP`, i segni da `mark_tones` di portraits.json (rust/game/src/theme.rs).

Uso (dalla radice del repository): python tools/padd77/port_ships.py
"""

from __future__ import annotations

import json
import sys
from pathlib import Path

from PIL import Image

sys.path.insert(0, str(Path(__file__).resolve().parent))
from padd77_common import OUT, ROOT, SRC, rel, save_indexed  # noqa: E402

KINDS = ["arcade", "titan", "hammer", "twist", "blaster", "rush", "guardian"]
ROLES = set(range(12)) | {16, 17, 18}


def main() -> None:
    out = OUT / "ships" / "sprites"
    for kind in KINDS:
        im = Image.open(SRC / "paddles2" / f"{kind}_77.png")
        base = Image.open(ROOT / "assets/ships/sprites" / f"{kind}.png")
        meta = json.loads(im.info["paddedit"])
        assert meta["kind"] == kind and im.mode == "P", kind
        assert im.size == base.size, f"{kind}: {im.size} invece di {base.size}"
        assert set(im.getdata()) <= ROLES, f"{kind}: indici fuori dai ruoli"
        save_indexed(out / f"{kind}.png", im, {"paddedit": im.info["paddedit"]})
    print(f"{rel(out)}: {len(KINDS)} sprite")


if __name__ == "__main__":
    main()
