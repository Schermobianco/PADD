"""PADD 77: panoramica per l'utente di tutte le grafiche della parte C (non va nel gioco).

Scrive in review/C (C:/DEV/padd77-wt/review/C, fuori dal repository) panoramica_storia_77.png
(le dieci illustrazioni della storia e le due della fine di OMEGA con i testi, a 2x) e
panoramica_ritratti_icone_77.png. Le anteprime singole a 3x le scrivono i generatori.

Uso:  C:\\DEV\\PongWS\\.venv\\Scripts\\python tools\\padd77\\gen_review_77.py   (dopo i generatori)
"""

from __future__ import annotations

import json

from PIL import Image

from art_77 import OUT, REVIEW
from gen_story_77 import ACCENTS, SCENES, STORY_TEXT, preview, texts_for


def main() -> None:
    spec = json.loads(STORY_TEXT.read_text(encoding="utf-8"))
    names = list(SCENES)
    cols = 3
    rows = (len(names) + cols - 1) // cols
    sheet = Image.new("RGB", (cols * 652, rows * 492), (30, 30, 46))
    for i, name in enumerate(names):
        im = Image.open(OUT / f"{name}.png")
        acc = ACCENTS.get(name.split("_")[-1], (255, 255, 255))
        pv = preview(name, im, texts_for(name, spec), acc).resize((640, 480), Image.NEAREST)
        sheet.paste(pv, ((i % cols) * 652 + 6, (i // cols) * 492 + 6))
    sheet.save(REVIEW / "panoramica_storia_77.png")
    print(f"panoramica in {REVIEW}")


if __name__ == "__main__":
    main()
