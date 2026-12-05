"""Bandiere delle nazioni per la partita online: da una cartella di PNG 16x11 con il nome della
sigla ISO 3166-1 (it.png, fr.png...) fa `assets/flags/flags.png`, con tutte le bandiere in una
griglia di 16 colonne, e `assets/flags/flags.txt`, con una riga per bandiera nell'ordine della
griglia: la sigla, uno spazio e il nome della nazione in inglese.

  .venv\\Scripts\\python tools\\gen_flag_assets.py CARTELLA_DEI_PNG

Le bandiere sono quelle di famfamfam (Mark James, pubblico dominio), dalla cartella dist/png di
https://github.com/legacy-icons/famfamfam-flags. Si prendono solo quelle elencate qui sotto: il
set ha anche bandiere che non sono di nazioni, due di stati che non esistono più e una (gg) con
un'altra licenza. Le nazioni nate dopo il set (per esempio il Sudan del Sud) non ci sono.
"""
import sys
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "assets" / "flags"
W, H, COLS = 16, 11, 16

# sigla del file -> (sigla mostrata, nome). L'Unione Europea ha la sigla riservata EU.
NAMES = {
    "ad": "ANDORRA", "ae": "UNITED ARAB EMIRATES", "af": "AFGHANISTAN", "ag": "ANTIGUA AND BARBUDA",
    "ai": "ANGUILLA", "al": "ALBANIA", "am": "ARMENIA", "ao": "ANGOLA", "ar": "ARGENTINA",
    "as": "AMERICAN SAMOA", "at": "AUSTRIA", "au": "AUSTRALIA", "aw": "ARUBA", "ax": "ALAND ISLANDS",
    "az": "AZERBAIJAN", "ba": "BOSNIA AND HERZEGOVINA", "bb": "BARBADOS", "bd": "BANGLADESH",
    "be": "BELGIUM", "bf": "BURKINA FASO", "bg": "BULGARIA", "bh": "BAHRAIN", "bi": "BURUNDI",
    "bj": "BENIN", "bm": "BERMUDA", "bn": "BRUNEI", "bo": "BOLIVIA", "br": "BRAZIL", "bs": "BAHAMAS",
    "bt": "BHUTAN", "bv": "BOUVET ISLAND", "bw": "BOTSWANA", "by": "BELARUS", "bz": "BELIZE",
    "ca": "CANADA", "cc": "COCOS ISLANDS", "cd": "DR CONGO", "cf": "CENTRAL AFRICAN REPUBLIC",
    "cg": "CONGO", "ch": "SWITZERLAND", "ci": "IVORY COAST", "ck": "COOK ISLANDS", "cl": "CHILE",
    "cm": "CAMEROON", "cn": "CHINA", "co": "COLOMBIA", "cr": "COSTA RICA", "cu": "CUBA",
    "cv": "CAPE VERDE", "cx": "CHRISTMAS ISLAND", "cy": "CYPRUS", "cz": "CZECHIA", "de": "GERMANY",
    "dj": "DJIBOUTI", "dk": "DENMARK", "dm": "DOMINICA", "do": "DOMINICAN REPUBLIC", "dz": "ALGERIA",
    "ec": "ECUADOR", "ee": "ESTONIA", "eg": "EGYPT", "eh": "WESTERN SAHARA", "er": "ERITREA",
    "es": "SPAIN", "et": "ETHIOPIA", "europeanunion": "EUROPEAN UNION", "fi": "FINLAND", "fj": "FIJI",
    "fk": "FALKLAND ISLANDS", "fm": "MICRONESIA", "fo": "FAROE ISLANDS", "fr": "FRANCE", "ga": "GABON",
    "gb": "UNITED KINGDOM", "gd": "GRENADA", "ge": "GEORGIA", "gf": "FRENCH GUIANA", "gh": "GHANA",
    "gi": "GIBRALTAR", "gl": "GREENLAND", "gm": "GAMBIA", "gn": "GUINEA", "gp": "GUADELOUPE",
    "gq": "EQUATORIAL GUINEA", "gr": "GREECE", "gs": "SOUTH GEORGIA", "gt": "GUATEMALA", "gu": "GUAM",
    "gw": "GUINEA-BISSAU", "gy": "GUYANA", "hk": "HONG KONG", "hm": "HEARD ISLAND", "hn": "HONDURAS",
    "hr": "CROATIA", "ht": "HAITI", "hu": "HUNGARY", "id": "INDONESIA", "ie": "IRELAND", "il": "ISRAEL",
    "in": "INDIA", "io": "BRITISH INDIAN OCEAN TERR.", "iq": "IRAQ", "ir": "IRAN", "is": "ICELAND",
    "it": "ITALY", "je": "JERSEY", "jm": "JAMAICA", "jo": "JORDAN", "jp": "JAPAN", "ke": "KENYA",
    "kg": "KYRGYZSTAN", "kh": "CAMBODIA", "ki": "KIRIBATI", "km": "COMOROS",
    "kn": "SAINT KITTS AND NEVIS", "kp": "NORTH KOREA", "kr": "SOUTH KOREA", "kw": "KUWAIT",
    "ky": "CAYMAN ISLANDS", "kz": "KAZAKHSTAN", "la": "LAOS", "lb": "LEBANON", "lc": "SAINT LUCIA",
    "li": "LIECHTENSTEIN", "lk": "SRI LANKA", "lr": "LIBERIA", "ls": "LESOTHO", "lt": "LITHUANIA",
    "lu": "LUXEMBOURG", "lv": "LATVIA", "ly": "LIBYA", "ma": "MOROCCO", "mc": "MONACO", "md": "MOLDOVA",
    "me": "MONTENEGRO", "mg": "MADAGASCAR", "mh": "MARSHALL ISLANDS", "mk": "NORTH MACEDONIA",
    "ml": "MALI", "mm": "MYANMAR", "mn": "MONGOLIA", "mo": "MACAO", "mp": "NORTHERN MARIANA ISLANDS",
    "mq": "MARTINIQUE", "mr": "MAURITANIA", "ms": "MONTSERRAT", "mt": "MALTA", "mu": "MAURITIUS",
    "mv": "MALDIVES", "mw": "MALAWI", "mx": "MEXICO", "my": "MALAYSIA", "mz": "MOZAMBIQUE",
    "na": "NAMIBIA", "nc": "NEW CALEDONIA", "ne": "NIGER", "nf": "NORFOLK ISLAND", "ng": "NIGERIA",
    "ni": "NICARAGUA", "nl": "NETHERLANDS", "no": "NORWAY", "np": "NEPAL", "nr": "NAURU", "nu": "NIUE",
    "nz": "NEW ZEALAND", "om": "OMAN", "pa": "PANAMA", "pe": "PERU", "pf": "FRENCH POLYNESIA",
    "pg": "PAPUA NEW GUINEA", "ph": "PHILIPPINES", "pk": "PAKISTAN", "pl": "POLAND",
    "pm": "SAINT PIERRE AND MIQUELON", "pn": "PITCAIRN", "pr": "PUERTO RICO", "ps": "PALESTINE",
    "pt": "PORTUGAL", "pw": "PALAU", "py": "PARAGUAY", "qa": "QATAR", "re": "REUNION", "ro": "ROMANIA",
    "rs": "SERBIA", "ru": "RUSSIA", "rw": "RWANDA", "sa": "SAUDI ARABIA", "sb": "SOLOMON ISLANDS",
    "sc": "SEYCHELLES", "sd": "SUDAN", "se": "SWEDEN", "sg": "SINGAPORE", "sh": "SAINT HELENA",
    "si": "SLOVENIA", "sj": "SVALBARD AND JAN MAYEN", "sk": "SLOVAKIA", "sl": "SIERRA LEONE",
    "sm": "SAN MARINO", "sn": "SENEGAL", "so": "SOMALIA", "sr": "SURINAME",
    "st": "SAO TOME AND PRINCIPE", "sv": "EL SALVADOR", "sy": "SYRIA", "sz": "ESWATINI",
    "tc": "TURKS AND CAICOS ISLANDS", "td": "CHAD", "tf": "FRENCH SOUTHERN TERR.", "tg": "TOGO",
    "th": "THAILAND", "tj": "TAJIKISTAN", "tk": "TOKELAU", "tl": "TIMOR-LESTE", "tm": "TURKMENISTAN",
    "tn": "TUNISIA", "to": "TONGA", "tr": "TURKEY", "tt": "TRINIDAD AND TOBAGO", "tv": "TUVALU",
    "tw": "TAIWAN", "tz": "TANZANIA", "ua": "UKRAINE", "ug": "UGANDA", "um": "US MINOR OUTLYING ISLANDS",
    "us": "UNITED STATES", "uy": "URUGUAY", "uz": "UZBEKISTAN", "va": "VATICAN CITY",
    "vc": "SAINT VINCENT", "ve": "VENEZUELA", "vg": "BRITISH VIRGIN ISLANDS", "vi": "US VIRGIN ISLANDS",
    "vn": "VIETNAM", "vu": "VANUATU", "wf": "WALLIS AND FUTUNA", "ws": "SAMOA", "ye": "YEMEN",
    "yt": "MAYOTTE", "za": "SOUTH AFRICA", "zm": "ZAMBIA", "zw": "ZIMBABWE",
}
CODES = {"europeanunion": "EU"}


def main():
    source = Path(sys.argv[1])
    flags = sorted((CODES.get(stem, stem.upper()), stem, name) for stem, name in NAMES.items())
    missing = [stem for _, stem, _ in flags if not (source / f"{stem}.png").exists()]
    if missing:
        sys.exit(f"mancano: {' '.join(missing)}")
    rows = (len(flags) + COLS - 1) // COLS
    atlas = Image.new("RGBA", (COLS * W, rows * H), (0, 0, 0, 0))
    for i, (_, stem, _) in enumerate(flags):
        flag = Image.open(source / f"{stem}.png").convert("RGBA")
        while flag.height > H:
            # una riga di troppo (Montenegro): si toglie quella di mezzo, così il bordo resta
            mid = flag.height // 2
            lower = flag.crop((0, mid + 1, flag.width, flag.height))
            flag = flag.crop((0, 0, flag.width, flag.height - 1))
            flag.paste(lower, (0, mid))
        if flag.width > W or flag.height > H:
            sys.exit(f"{stem}.png è {flag.size}, più di {W}x{H}")
        # le bandiere più strette (Svizzera, Nepal) stanno al centro della casella
        at = (i % COLS * W + (W - flag.width) // 2, i // COLS * H + (H - flag.height) // 2)
        atlas.paste(flag, at)
    OUT.mkdir(parents=True, exist_ok=True)
    atlas.save(OUT / "flags.png", optimize=True)
    text = "".join(f"{code} {name}\n" for code, _, name in flags)
    (OUT / "flags.txt").write_bytes(text.encode("ascii"))
    print(f"{len(flags)} bandiere in {OUT / 'flags.png'} ({atlas.width}x{atlas.height})")


if __name__ == "__main__":
    main()
