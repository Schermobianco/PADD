"""Parole che non si accettano nei nomi dei giocatori e negli alias delle stanze della partita
online: dalle liste di LDNOOBW fa `assets/online/blocked.txt`, una parola per riga.

  .venv\\Scripts\\python tools\\gen_name_filter.py CARTELLA_DI_LDNOOBW

La cartella è una copia di
https://github.com/LDNOOBW/List-of-Dirty-Naughty-Obscene-and-Otherwise-Bad-Words ("List of Dirty,
Naughty, Obscene, and Otherwise Bad Words", Shutterstock, licenza CC BY 4.0), con un file per
lingua. Si prendono le lingue di `LANGS`: le liste hanno molte voci con un altro significato
comune (in francese "peter", in portoghese "inferno"), che vanno tolte a mano con `SKIP`, e le
altre lingue non le abbiamo riviste.

Nomi e alias hanno solo lettere maiuscole, cifre e spazi, quindi di ogni voce si tengono le
lettere senza accenti e si scartano quelle più lunghe di un alias o di meno di tre lettere. Chi
confronta (`online::allowed` nel gioco) legge le cifre come le lettere che sembrano (0 O, 1 I,
3 E, 4 A, 5 S, 7 T). Nel file:
- `PAROLA*` si cerca anche dentro una parola più lunga: sono quelle di almeno `INSIDE` lettere e
  quelle di `ROOTS`;
- `PAROLA` si cerca solo come parola intera: le parole corte stanno dentro troppe parole
  innocenti.
"""
import sys
import unicodedata
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "assets" / "online" / "blocked.txt"
# copia per il servizio dell'elenco delle stanze, se in questa copia del progetto c'è
LOBBY = ROOT / "deploy" / "multiplayer" / "lobby" / "src" / "blocked.txt"
LANGS = ["en", "it", "es", "fr", "fr-CA-u-sd-caqc", "de", "pt"]
MIN, MAX, INSIDE = 3, 12, 6

# Parole corte, o inizi di parola, che si cercano anche dentro una parola più lunga.
ROOTS = {
    "FUCK", "CUNT", "NIGG", "BITCH", "WHORE", "PUSSY", "PORN",
    "CAZZ", "MERD", "FOTT", "STRONZ", "PUTTAN", "COGLION", "MINCHI", "FANCULO",
}
# Parole che nelle liste non ci sono.
EXTRA = {
    "HITLER", "SHITHEAD", "DIPSHIT",
    "PORCODIO", "DIOPORCO", "DIOCANE", "DIOCAN", "DIOBOIA",
}
# Voci delle liste che in un nome o in un alias sono innocenti: hanno un altro significato comune
# (cose, animali, cibi, nomi propri, parole dei giochi), o sono troppo blande, o non sono insulti.
SKIP = set("""
    BIGBLACK BIMBO DOMINATION ESCORT GIRLON GODDAMN HARDCORE HOOKER LOLITA PLAYBOY POOF RAPING SANTORUM
    SCAT SHOTA SKEET SNATCH SNOWBALLING SUCK SUCKS SWINGER TAINTEDLOVE TIGHTWHITE TOPLESS TWINKIE XXX
    BAGNARSI BALLE BATTERE BIGA BOIATA BORDELLO CADAVERE CASCI COZZA DITALINO FAVA FEMMINUCCIA
    FINOCCHIO GOLDONE GUARDONE LECCHINO LOFARE LOFFA LOFFARE MANNAGGIA MONA MONTA MONTARE MUSSA
    NAVESCUOLA PADULO PALLE PALLOSO PATACCA PECORINA PESCE PICIO PINCARE PIPI PIPPA PIPPONE
    PISELLO PISTOLOTTO POMICIARE POMPA PORCA PORCO QUAGLIA REGINA RIZZARSI RUFFIANO SBATTERE
    SBATTERSI SEGA SPAGNOLA SVELTINA TARZANELLO TIRARE TOPA VACCA VANGARE ZIOCANTANTE
    ASESINATO ASNO CONCHA CONO HEROINA INFIERNO MACIZA MALDITO MARTILLO TIABUENA TRIO VERGA
    BAISER BANDER BITE BITTE BORDEL BOURRE BOURREE CALICE CHATTE CON CRISS CRISSE FOLLE GERBE
    GERBER GUEULE MALPT MEUF OSTI PEDALE PETER RAMONER TANCHE TAPETTE TRIQUE TRONCHER ZIZI
    BONZE FRATZE ISCHE KIMME LUMMEL MOPSE MOSE MUFTI POPEL POPPEN REUDIG ROSETTE SCHABRACKE
    SCHIESSER VOGELN
    AMADOR ARANHA ARIANO BALALAO BISCATE BISSEXUAL BUMBUM BURRO CAMISINHA CERVEJA COMER CONSOLO
    CORNO DUMRAIO FRANGOASSADO GOZAR GRELHO HETEROSEXUAL HOMEMGAY HOMOEROTIC HOMOEROTICO
    HOMOSEXUAL INFERNO LESBICA MAMA PAU PINTO QUECA SACO TORNEIRA TRANSAR XANA
""".split())


def letters(entry):
    """Le lettere maiuscole della voce, senza accenti; None se ha caratteri di altri alfabeti."""
    plain = unicodedata.normalize("NFKD", entry.strip())
    plain = "".join(c for c in plain if not unicodedata.combining(c)).upper()
    out = "".join(c for c in plain if c.isalnum())
    if not out or not all("A" <= c <= "Z" for c in out):
        return None
    return out


def main():
    source = Path(sys.argv[1])
    words = set(EXTRA)
    for lang in LANGS:
        for entry in (source / lang).read_text(encoding="utf-8").splitlines():
            word = letters(entry)
            if word and MIN <= len(word) <= MAX and word not in SKIP:
                words.add(word)
    unknown = sorted(SKIP - {letters(e) for lang in LANGS for e in (source / lang).read_text(encoding="utf-8").splitlines()})
    if unknown:
        print("in SKIP ma non nelle liste:", " ".join(unknown))
    # cercate dappertutto: le lunghe e quelle di ROOTS; una parola che ne contiene un'altra già
    # cercata dappertutto non serve
    inside = {w for w in words if len(w) >= INSIDE} | ROOTS
    inside = {w for w in inside if not any(o != w and o in w for o in inside)}
    whole = {w for w in words if len(w) < INSIDE and not any(o in w for o in inside)}
    lines = sorted([w + "*" for w in inside] + list(whole))
    text = (
        "# Parole non accettate nei nomi e negli alias della partita online (tools/gen_name_filter.py).\n"
        '# Da "List of Dirty, Naughty, Obscene, and Otherwise Bad Words" di Shutterstock, CC BY 4.0,\n'
        "# https://github.com/LDNOOBW/List-of-Dirty-Naughty-Obscene-and-Otherwise-Bad-Words\n"
        "# Cambiate: sei lingue, solo lettere senza accenti, tolte le voci con un altro significato\n"
        "# comune, aggiunte alcune parole. Con * la parola si cerca anche dentro una più lunga.\n"
        + "".join(line + "\n" for line in lines)
    )
    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_bytes(text.encode("utf-8"))
    if LOBBY.parent.exists():
        LOBBY.write_bytes(text.encode("utf-8"))
    print(f"{len(lines)} parole ({len(inside)} cercate dappertutto) in {OUT}, {len(text)} byte")


if __name__ == "__main__":
    main()
