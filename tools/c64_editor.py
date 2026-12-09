"""Server locale per l'editor di immagini del C64 (tools/c64_editor.html), per quello degli sprite
delle racchette (tools/paddle_editor.html) e per quello degli sfondi a sprite del C64
(tools/backdrop_editor.html).

Serve la pagina e legge e scrive i PNG del repository, così l'editor funziona anche dove il
browser non lascia aprire e salvare file: nel Simple Browser di VS Code e nelle altre anteprime
incorporate. Ascolta solo su 127.0.0.1; scrive solo file .png dentro il repository, e solo con
l'intestazione X-C64Edit (una pagina di un altro sito non la può mandare senza un preflight, a cui
il server non risponde).

Uso:  .venv\\Scripts\\python tools\\c64_editor.py [--port 8064] [--no-browser]
                                             [--paddle | --paddle-c64 | --paddle-c64h |
                                              --backdrop [TEMA] [--scene3]]
Poi in VS Code: Ctrl+Maiusc+P, "Simple Browser: Show", http://127.0.0.1:8064/ (oppure il browser
che si apre da solo). L'editor delle racchette è http://127.0.0.1:8064/paddle_editor.html: con
--paddle si apre quello, con --paddle-c64 sugli sprite della cartuccia orizzontale del C64
(sprites/c64/, paddle_editor.html?plat=c64), con --paddle-c64h su quelli della cartuccia verticale
(sprites/c64hires/).

L'editor degli sfondi è http://127.0.0.1:8064/backdrop_editor.html (--backdrop, eventualmente con il
tema da aprire). Il server gli dà l'elenco dei temi di tools/gen_c64_backdrops.py, la scena
(c64/gen/backdrops/<tema>.json), le righe di contatto e i nomi delle celle presi dallo strumento, il
disegno dello strumento (per "Ripristina"); salva il foglio (assets/backdrops/c64/<tema>.png) solo
se lo strumento lo accetta (load_sheet e righe di contatto) e con "Rigenera e controlla" lancia
gen_c64_backdrops.py <tema> --preview --check con il Python di .venv. Il tema è sempre uno
dell'elenco dello strumento, mai una stringa presa dalla richiesta, e la pagina si apre per tema
(File, Apri: l'elenco con il percorso del foglio, poi foglio e scena insieme; la scena è un'uscita
dello strumento e non si sceglie a parte). Le scene sono quelle a 3 celle per fascia (formato 2). Con --backdrop --scene3 lavora sulla copia di prova in
local/c64-backdrops/scene3 (fogli, gen, anteprime) e rigenera con --scene3: i file veri non si toccano.
"""

from __future__ import annotations

import argparse
import importlib
import io
import json
import os
import subprocess
import sys
import threading
import webbrowser
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from urllib.parse import parse_qs, urlparse

ROOT = Path(__file__).resolve().parent.parent
PAGE = ROOT / "tools" / "c64_editor.html"
PADDLE_PAGE = ROOT / "tools" / "paddle_editor.html"
BACKDROP_PAGE = ROOT / "tools" / "backdrop_editor.html"
BACKDROP_TOOL = ROOT / "tools" / "gen_c64_backdrops.py"
PORTRAITS = ROOT / "assets" / "characters" / "portraits" / "portraits.json"
SKIP = {".git", ".venv", "target", "node_modules", "dist", "build", "__pycache__", ".pytest_cache"}
READABLE = {".png", ".gif", ".bmp", ".jpg", ".jpeg", ".webp"}
MAX_BODY = 20 * 1024 * 1024
PNG_SIG = b"\x89PNG\r\n\x1a\n"


def repo_path(rel: str) -> Path | None:
    """Il percorso dentro il repository, o None se ne esce."""
    p = (ROOT / rel).resolve()
    return p if p.is_relative_to(ROOT) else None


def paddle_info(q: dict) -> dict:
    """Per l'editor delle racchette: i colori dei personaggi (portraits.json) e, con kind e h, la
    racchetta disegnata oggi dal gioco (tools/paddle_shapes.py) come [u, v, ruolo]."""
    sys.path.insert(0, str(ROOT / "tools"))
    import paddle_shapes as ps
    accent = json.loads(PORTRAITS.read_text(encoding="utf-8"))["accent"]
    out = {"accent": {k: accent[k] for k in ps.KINDS}}
    if "kind" in q and "h" in q:
        kind, h = int(q["kind"][0]), int(q["h"][0])
        if 0 <= kind < len(ps.KINDS) and 4 <= h <= 200:
            out["shape"] = [[u, v, r] for (u, v), r in ps.render(kind, h).items()]
    return out


# --------------------------------------------------------------------------------- sfondi del C64

_gen_lock = threading.Lock()      # lo strumento importato e i disegni già fatti
_regen_lock = threading.Lock()    # una sola "Rigenera e controlla" alla volta
_gen_state: dict = {"mod": None, "mtime": None, "built": {}, "scene3": False}


def scene3_setup(g) -> None:
    """Con --scene3: lo strumento sulla copia di prova delle scene in local/c64-backdrops/scene3 (fogli,
    gen, anteprime), come gen_c64_backdrops.py --scene3."""
    g.SHEETS, g.GEN, g.PREVIEW = g.SCENE3_DIR / "fogli", g.SCENE3_DIR / "gen", g.SCENE3_DIR / "anteprime"


def gen():
    """tools/gen_c64_backdrops.py importato, ricaricato se il file è cambiato."""
    with _gen_lock:
        mtime = BACKDROP_TOOL.stat().st_mtime
        if _gen_state["mod"] is None:
            sys.path.insert(0, str(BACKDROP_TOOL.parent))
            _gen_state["mod"] = importlib.import_module("gen_c64_backdrops")
            if _gen_state["scene3"]:
                scene3_setup(_gen_state["mod"])
        elif _gen_state["mtime"] != mtime:
            _gen_state["mod"] = importlib.reload(_gen_state["mod"])
            _gen_state["built"] = {}
            if _gen_state["scene3"]:
                scene3_setup(_gen_state["mod"])
        _gen_state["mtime"] = mtime
        return _gen_state["mod"]


def built(g, name: str):
    """Il tema come lo disegna lo strumento (HAMMER ci mette qualche secondo: si tiene)."""
    with _gen_lock:
        th = _gen_state["built"].get(name)
    if th is None:
        th = g.build(name)
        with _gen_lock:
            _gen_state["built"][name] = th
    return th


def theme_names(g) -> list[str]:
    return list(g.THEMES)


def theme_of(q: dict) -> str | None:
    """Il tema della richiesta, preso dall'elenco dello strumento (None se non c'è)."""
    want = q.get("theme", [""])[0]
    return next((n for n in theme_names(gen()) if n == want), None)


def backdrop_themes() -> dict:
    g = gen()
    out = []
    for n in theme_names(g):
        if _gen_state["scene3"]:
            note = "scena a 3 celle, copia di prova (local/c64-backdrops/scene3)"
        else:
            note = "nel gioco (scena a 3 celle; su NTSC le fasce di \"tv\" nel json)"
        out.append({"name": n, "note": note, "sheet": (g.SHEETS / f"{n}.png").relative_to(ROOT).as_posix()})
    return {"themes": out, "scene3": _gen_state["scene3"]}


def backdrop_info(name: str) -> dict:
    g = gen()
    th = built(g, name)
    png = g.SHEETS / f"{name}.png"
    sc = g.GEN / f"{name}.json"
    return {
        "theme": name, "scene3": _gen_state["scene3"],
        "sheet": png.relative_to(ROOT).as_posix(), "sheet_exists": png.is_file(),
        "scene_path": sc.relative_to(ROOT).as_posix(),
        "scene": json.loads(sc.read_text(encoding="utf-8")) if sc.is_file() else None,
        "contact_rows": list(g.CONTACT_ROWS), "names": th.sheet.names, "used": len(th.sheet.cells),
        "tool_hash": g.pixel_hash(g.sheet_image(th.sheet)),
        "edited": g.sheet_edited(png) if png.is_file() else False,
        "pepto": g.PEPTO, "gap_rgb": g.GAP_RGB,
    }


def backdrop_tool_png(name: str) -> bytes:
    """Il foglio come lo disegna oggi lo strumento, con la sua impronta (come save_sheet)."""
    g = gen()
    im = g.sheet_image(built(g, name).sheet)
    info = g.PngImagePlugin.PngInfo()
    info.add_text("paddws-bg", g.pixel_hash(im))
    buf = io.BytesIO()
    im.save(buf, format="PNG", pnginfo=info)
    return buf.getvalue()


def backdrop_check(name: str, path: Path) -> list[str]:
    """Quello che lo strumento rifiuterebbe nel foglio path: geometria, load_sheet, righe di contatto."""
    g = gen()
    try:
        im = g.Image.open(path)
        im.load()
    except Exception as e:  # noqa: BLE001 - qualsiasi PNG illeggibile
        return [f"PNG illeggibile: {e}"]
    want = (1 + 25 * 8, 1 + 22 * 4)
    if im.mode != "P":
        return ["serve un PNG a palette"]
    if im.size != want:
        return [f"il foglio è {im.size[0]}x{im.size[1]}, deve essere {want[0]}x{want[1]}"]
    sc = g.GEN / f"{name}.json"
    scene = json.loads(sc.read_text(encoding="utf-8")) if sc.is_file() else None
    used = scene["images"] if scene else len(built(g, name).sheet.cells)
    try:
        sheet = g.load_sheet(path, used)
    except AssertionError as e:
        return [str(e)]
    return g.check_contact_images(scene, sheet) if scene else []


def python_exe() -> str:
    """Il Python di .venv (Windows o Linux), altrimenti quello che fa girare il server."""
    for p in (ROOT / ".venv" / "Scripts" / "python.exe", ROOT / ".venv" / "bin" / "python"):
        if p.is_file():
            return str(p)
    return sys.executable


def backdrop_regen(name: str) -> dict:
    """gen_c64_backdrops.py <tema> --preview --check (con --scene3 se l'editor è sulla copia di
    prova): risultato, messaggi e la gif dell'anteprima."""
    g = gen()
    opts = [name, "--preview", "--check"] + (["--scene3"] if _gen_state["scene3"] else [])
    cmd = [python_exe(), str(BACKDROP_TOOL)] + opts
    env = dict(os.environ, PYTHONIOENCODING="utf-8")
    try:
        r = subprocess.run(cmd, cwd=ROOT, capture_output=True, text=True, encoding="utf-8",
                           errors="replace", timeout=1800, env=env)
        out, rc = r.stdout + r.stderr, r.returncode
    except subprocess.TimeoutExpired:
        out, rc = "lo strumento non ha finito in 30 minuti", -1
    gif = g.PREVIEW / f"{name}.gif"
    png = g.SHEETS / f"{name}.png"
    return {"ok": rc == 0, "rc": rc, "output": out,
            "cmd": " ".join(["python", "tools/gen_c64_backdrops.py"] + opts),
            "gif": gif.relative_to(ROOT).as_posix() if gif.is_file() else None,
            "edited": g.sheet_edited(png) if png.is_file() else False}


def list_images(every: bool) -> list[str]:
    """I PNG del repository; con every anche le altre immagini (per Importa e converti)."""
    ext = READABLE if every else {".png"}
    out = []
    for dirpath, dirs, files in os.walk(ROOT):
        dirs[:] = sorted(d for d in dirs if d not in SKIP and not d.startswith("."))
        for f in sorted(files):
            if Path(f).suffix.lower() in ext:
                out.append(Path(dirpath, f).relative_to(ROOT).as_posix())
        if len(out) > 5000:
            break
    return out


class Handler(BaseHTTPRequestHandler):
    server_version = "c64edit"

    def log_message(self, fmt, *args):  # solo gli errori
        if args and str(args[1]).startswith(("4", "5")):
            super().log_message(fmt, *args)

    def send(self, code: int, body: bytes, ctype: str) -> None:
        self.send_response(code)
        self.send_header("Content-Type", ctype)
        self.send_header("Content-Length", str(len(body)))
        self.send_header("Cache-Control", "no-store")
        self.end_headers()
        self.wfile.write(body)

    def json(self, obj, code: int = 200) -> None:
        self.send(code, json.dumps(obj).encode("utf-8"), "application/json; charset=utf-8")

    def host_ok(self) -> bool:
        # contro il DNS rebinding: solo richieste rivolte a questo server
        host = (self.headers.get("Host") or "").split(":")[0]
        if host in ("127.0.0.1", "localhost"):
            return True
        self.json({"error": "host non ammesso"}, 403)
        return False

    def do_GET(self):
        if not self.host_ok():
            return
        url = urlparse(self.path)
        q = parse_qs(url.query)
        if url.path in ("/", "/index.html", "/c64_editor.html"):
            self.send(200, PAGE.read_bytes(), "text/html; charset=utf-8")
        elif url.path == "/paddle_editor.html":
            self.send(200, PADDLE_PAGE.read_bytes(), "text/html; charset=utf-8")
        elif url.path == "/backdrop_editor.html":
            self.send(200, BACKDROP_PAGE.read_bytes(), "text/html; charset=utf-8")
        elif url.path.startswith("/api/backdrop/"):
            self.backdrop_get(url.path, q)
        elif url.path == "/api/paddle":
            self.json(paddle_info(q))
        elif url.path == "/api/ping":
            self.json({"root": str(ROOT), "name": ROOT.name})
        elif url.path == "/api/files":
            self.json({"files": list_images(q.get("all", ["0"])[0] == "1")})
        elif url.path == "/api/file":
            p = repo_path(q.get("path", [""])[0])
            if not p or p.suffix.lower() not in READABLE or not p.is_file():
                self.json({"error": "file non trovato"}, 404)
                return
            self.send(200, p.read_bytes(), "application/octet-stream")
        else:
            self.json({"error": "non trovato"}, 404)

    def backdrop_get(self, path: str, q: dict) -> None:
        try:
            if path == "/api/backdrop/themes":
                self.json(backdrop_themes())
                return
            name = theme_of(q)
            if name is None:
                self.json({"error": "tema sconosciuto"}, 404)
            elif path == "/api/backdrop/info":
                self.json(backdrop_info(name))
            elif path == "/api/backdrop/tool":
                self.send(200, backdrop_tool_png(name), "image/png")
            else:
                self.json({"error": "non trovato"}, 404)
        except Exception as e:  # noqa: BLE001 - l'errore va alla pagina, il server resta su
            self.json({"error": f"{type(e).__name__}: {e}"}, 500)

    def do_POST(self):
        if not self.host_ok():
            return
        url = urlparse(self.path)
        n = int(self.headers.get("Content-Length") or 0)
        if n < 0 or n > MAX_BODY:
            self.close_connection = True
            self.json({"error": "dimensione non valida"}, 400)
            return
        if n:
            self.rfile.read(n)
        if url.path != "/api/backdrop/regen" or self.headers.get("X-C64Edit") != "1":
            self.json({"error": "richiesta non ammessa"}, 403)
            return
        name = theme_of(parse_qs(url.query))
        if name is None:
            self.json({"error": "tema sconosciuto"}, 404)
            return
        if not _regen_lock.acquire(blocking=False):
            self.json({"error": "lo strumento sta già girando"}, 409)
            return
        try:
            print(f"rigenero e controllo {name}")
            self.json(backdrop_regen(name))
        except Exception as e:  # noqa: BLE001
            self.json({"error": f"{type(e).__name__}: {e}"}, 500)
        finally:
            _regen_lock.release()

    def put_sheet(self, q: dict, body: bytes) -> None:
        """Il foglio di un tema: scritto solo se lo strumento lo accetta, con rinomina atomica."""
        name = theme_of(q)
        if name is None:
            self.json({"error": "tema sconosciuto"}, 404)
            return
        if not body.startswith(PNG_SIG):
            self.json({"error": "non è un PNG"}, 400)
            return
        g = gen()
        p = g.SHEETS / f"{name}.png"
        p.parent.mkdir(parents=True, exist_ok=True)
        tmp = p.with_name(p.name + ".tmp")
        tmp.write_bytes(body)
        try:
            err = backdrop_check(name, tmp)
        except Exception as e:  # noqa: BLE001
            err = [f"{type(e).__name__}: {e}"]
        if err:
            tmp.unlink(missing_ok=True)
            self.json({"error": "lo strumento rifiuterebbe il foglio", "errors": err}, 400)
            return
        os.replace(tmp, p)
        rel = p.relative_to(ROOT).as_posix()
        print(f"salvato {rel}")
        self.json({"ok": True, "path": rel, "edited": g.sheet_edited(p)})

    def do_PUT(self):
        if not self.host_ok():
            return
        url = urlparse(self.path)
        n = int(self.headers.get("Content-Length") or 0)
        if n <= 0 or n > MAX_BODY:
            self.close_connection = True
            self.json({"error": "dimensione non valida"}, 400)
            return
        body = self.rfile.read(n)          # letto sempre: se no il client trova la connessione chiusa
        if url.path not in ("/api/file", "/api/backdrop/sheet") or self.headers.get("X-C64Edit") != "1":
            self.json({"error": "richiesta non ammessa"}, 403)
            return
        if url.path == "/api/backdrop/sheet":
            self.put_sheet(parse_qs(url.query), body)
            return
        rel = parse_qs(url.query).get("path", [""])[0]
        p = repo_path(rel)
        if not p or p.suffix.lower() != ".png" or p == ROOT:
            self.json({"error": "si scrivono solo file .png dentro il repository"}, 400)
            return
        if not p.parent.is_dir():
            self.json({"error": f"la cartella {p.parent.relative_to(ROOT).as_posix()} non esiste"}, 400)
            return
        if not body.startswith(PNG_SIG):
            self.json({"error": "non è un PNG"}, 400)
            return
        tmp = p.with_suffix(".png.tmp")
        tmp.write_bytes(body)
        os.replace(tmp, p)
        print(f"salvato {p.relative_to(ROOT).as_posix()}")
        self.json({"ok": True, "path": p.relative_to(ROOT).as_posix()})


def main() -> None:
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--port", type=int, default=8064)
    ap.add_argument("--no-browser", action="store_true", help="non aprire il browser")
    ap.add_argument("--paddle", action="store_true", help="apri l'editor delle racchette")
    ap.add_argument("--paddle-c64", action="store_true",
                    help="apri l'editor sugli sprite del C64 orizzontale (assets/ships/sprites/c64)")
    ap.add_argument("--paddle-c64h", action="store_true",
                    help="apri l'editor sugli sprite del C64 verticale (assets/ships/sprites/c64hires)")
    ap.add_argument("--backdrop", nargs="?", const="", default=None, metavar="TEMA",
                    help="apri l'editor degli sfondi del C64 (assets/backdrops/c64), sul tema TEMA")
    ap.add_argument("--scene3", action="store_true",
                    help="con --backdrop: la copia di prova delle scene (local/c64-backdrops/scene3)")
    args = ap.parse_args()
    if args.scene3 and args.backdrop is None:
        ap.error("--scene3 va con --backdrop")
    _gen_state["scene3"] = args.scene3
    if args.backdrop and args.backdrop not in theme_names(gen()):
        ap.error(f"tema sconosciuto: {args.backdrop} (uno di {', '.join(theme_names(gen()))})")
    srv = ThreadingHTTPServer(("127.0.0.1", args.port), Handler)
    page = ("paddle_editor.html?plat=c64h" if args.paddle_c64h else "paddle_editor.html?plat=c64" if args.paddle_c64
            else "paddle_editor.html" if args.paddle else "")
    if args.backdrop is not None:
        page = "backdrop_editor.html" + (f"?theme={args.backdrop}" if args.backdrop else "")
    url = f"http://127.0.0.1:{args.port}/" + page
    print(f"Editor: {url}  (in VS Code: Simple Browser: Show). Ctrl+C per fermarlo.")
    if not args.no_browser:
        webbrowser.open(url)
    try:
        srv.serve_forever()
    except KeyboardInterrupt:
        pass


if __name__ == "__main__":
    main()
