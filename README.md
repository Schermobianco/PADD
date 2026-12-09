[<img src="docs/flags/it.svg" alt="" height="14"> **Italiano**](README.md) · [<img src="docs/flags/gb.svg" alt="" height="14"> English](README.en.md)

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/padd-logo-dark.png">
    <img src="docs/padd-logo-light.png" alt="PADD" width="800">
  </picture>
</p>

Pong da tavolo per due giocatori seduti ai lati opposti dello schermo, con l'attract dei cabinati
anni '80, le partite a gettoni e una modalità arcade come nei picchiaduro: una scalata contro sette
avversari, con bonus e mosse speciali, in cui un amico può entrare a sfidarti quando vuole. Gira su
PC, nel browser, su un cabinato Raspberry Pi, sul MiSTer FPGA e sul Commodore 64, e ovunque si gioca
la stessa identica partita.

<p align="center"><img src="docs/badges/powered-by-sid.svg" alt="Powered by SID 6581 / 8580" width="250"></p>

Musica, effetti e voci escono da un SID, il chip sonoro del Commodore 64: quello vero sul C64,
quello del core C64 sul MiSTer e un SID scritto in Rust su PC, Raspberry e web. Su PC, Raspberry,
web e MiSTer c'è anche un secondo SID, come nei C64 con due chip, per le voci della partita e il
boato del pubblico.

## Gioca subito

**<https://schermobianco.github.io/PADD/>**: nel browser, dal computer, dal telefono o dal tablet
(in orizzontale). Sul telefono la racchetta segue il dito; sul computer si gioca con tastiera,
gamepad o mouse. Si può anche installare come app, che parte a schermo intero e funziona senza
rete: **<https://schermobianco.github.io/PADD/install.html>**. All'apertura si sceglie tra PADD e
PADD 77, lo stesso gioco in stile Neon Noir. Senza la scelta: PADD
<https://schermobianco.github.io/PADD/?go>, PADD 77 <https://schermobianco.github.io/PADD/77/?go>.

## Schermate

| | |
|---|---|
| ![Titolo dell'attract con NEXT, con il filtro CRT](docs/screenshots/attract-crt.jpg) | ![NEXT: scelta della racchetta con i personaggi](docs/screenshots/next-paddles.png) |
| Titolo dell'attract con NEXT, con il filtro CRT | NEXT: scelta della racchetta, con la cella ingrandita e le mosse dei personaggi |
| ![NEXT: lo schermo VS della scalata](docs/screenshots/challenge-intro.png) | ![NEXT: BLASTER contro GUARDIAN nella scalata](docs/screenshots/next-kinds.png) |
| La scalata: lo schermo VS prima di ogni avversario, con i ritratti affrontati e le mosse | La scalata: BLASTER contro GUARDIAN, con lo scudo di esagoni, il campo blu e le tribune |
| ![La scalata: lo sfondo dell'avversario, il campo al laser e le tribune](docs/screenshots/challenge-backdrop.png) | ![Il campo al laser che si compone nel conto alla rovescia](docs/screenshots/laser-field.png) |
| La scalata: lo sfondo dell'avversario (gli asteroidi di HAMMER), il campo nel suo colore e le navi tribuna col pubblico sotto il vetro | Il campo al laser: nel conto alla rovescia la penna disegna la mezzeria (la flotta del BLASTER) |
| ![La scalata: schermata LEVEL CLEAR](docs/screenshots/challenge-clear.png) | ![Classifica arcade HIGH SCORES](docs/screenshots/challenge-scores.png) |
| La scalata: schermata LEVEL CLEAR con il riepilogo dei punti del livello | La classifica arcade (HIGH SCORES), con il livello raggiunto per ogni riga |
| ![La storia: l'introduzione nell'attract](docs/screenshots/story-intro.png) | ![La storia: la scheda dell'avversario prima del VS](docs/screenshots/story-card.png) |
| La storia: l'introduzione nell'attract, il campo di vetro nello spazio | La storia: la scheda dell'avversario prima dello schermo VS (BLASTER) |
| ![Core MiSTer: titolo](docs/screenshots/mister-title.png) | ![Core MiSTer: la scalata con lo sfondo e il campo al laser](docs/screenshots/mister-game.png) |
| Core MiSTer a 320×240: titolo dopo il gettone | Core MiSTer: la scalata con lo sfondo dell'avversario, il campo al laser, il passaggio di luce sul vetro e le tribune (GUARDIAN) |
| ![Commodore 64, cartuccia verticale: lo schermo VS](docs/screenshots/c64-vertical-challenge.png) | ![Commodore 64, cartuccia orizzontale: lo schermo VS](docs/screenshots/c64-challenge.png) |
| Commodore 64, cartuccia verticale (campo girato): lo schermo VS della scalata | Commodore 64, cartuccia orizzontale: lo schermo VS della scalata |
| ![Commodore 64, cartuccia verticale: partita NEXT](docs/screenshots/c64-vertical-next.png) | ![Commodore 64, cartuccia orizzontale: partita NEXT](docs/screenshots/c64-next.png) |
| Commodore 64, verticale: NEXT contro TITAN, col campo al laser e l'HUD a destra | Commodore 64, orizzontale: NEXT contro HAMMER, col campo al laser e lo sfondo animato |

Altre schermate in [Come si gioca](docs/it/come-si-gioca.md#schermate).

## Modalità

**NEXT**, la modalità principale, funziona come l'arcade di un picchiaduro:

- da soli si sale una scalata contro 7 avversari CPU, ognuno con la sua racchetta, i suoi bonus e
  il suo tema, fino al boss finale; ci sono punti arcade, continue, classifica e un finale;
- un secondo giocatore entra quando vuole (*HERE COMES A NEW CHALLENGER!*): chi vince la sfida
  continua la scalata, e le sfide vinte di fila si contano;
- 7 tipi di racchetta, 6 bonus che arrivano in capsule da raccogliere e due mosse speciali da fare
  con una sequenza di comandi;
- finita la scalata si sblocca l'allenamento contro l'avversario che si vuole;
- chi la finisce a HARD o EXPERT senza continue trova OMEGA, il boss segreto che diventa tutti
  gli altri, e battendolo sblocca il jukebox con i temi del gioco;
- c'è una storia: il torneo su una lastra di vetro nello spazio diretto da OMEGA, la scheda di
  ogni avversario e il finale del proprio personaggio ([La storia](docs/it/storia.md));
- nel browser si gioca anche online, in due da posti diversi
  ([Partita online](docs/it/come-si-gioca.md#partita-online)).

Ci sono anche **CLASSIC**, il Pong di sempre (in due, contro la CPU o da soli contro un muro), ed
**EVO**, in due o contro la CPU, dove la palla colpita al centro della racchetta si potenzia e lo
scatto in avanti la intercetta.

Regole, bonus, racchette, mosse e comandi: **[Come si gioca](docs/it/come-si-gioca.md)**.

## Versioni

| versione | dove gira | si scarica |
|---|---|---|
| **Web** (Rust in WebAssembly) | browser su computer, Android, iPhone e iPad | si gioca [online](https://schermobianco.github.io/PADD/), oppure `padd-X.Y.Z-web.zip` |
| **Rust** (macroquad), un eseguibile | Windows, Linux x86_64, Raspberry Pi (Linux ARM64 e ARM a 32 bit) | `padd-X.Y.Z-windows-x86_64.zip`, `-linux-x86_64.tar.gz`, `-linux-aarch64.tar.gz`, `-linux-armv7.tar.gz`: si avvia direttamente |
| **Core MiSTer** FPGA, 320×240 a 15 kHz | DE10-Nano con MiSTer | `PADD_MiSTer_AAAAMMGG.zip`: si scompatta nella radice della SD (`/media/fat`), compare tra i titoli arcade; oppure con update_all ([come](mister/README.md#installazione)) |
| **Commodore 64** (PAL e NTSC), assembly 6502 | C64, C64 Ultimate, VICE | `padd-X.Y.Z-c64.zip`: le cartucce EasyFlash `padd-horizontal-pal.crt` e `padd-horizontal-ntsc.crt`, e quelle con il campo girato, `padd-vertical-pal.crt` e `padd-vertical-ntsc.crt` |
| **PADD 77**, lo stesso gioco in stile Neon Noir | web, Windows, Linux, Raspberry Pi, MiSTer (non C64 né Python) | si gioca [online](https://schermobianco.github.io/PADD/77/?go), oppure `padd77-X.Y.Z-*` come i pacchetti di PADD; il core MiSTer è `PADD77_MiSTer_AAAAMMGG.zip` (`PADD77.mra`), anche con update_all |
| **Python** (Arcade 3.3), la prima versione | Windows, Linux, macOS, Raspberry Pi | `padd-X.Y.Z-python.zip`: `pip install -r python/requirements.txt`, poi `python python/main.py` |

Tutto è nelle [release](https://github.com/Schermobianco/PADD/releases). La versione Python è
congelata: ha CLASSIC ed EVO, senza CPU né NEXT. Cosa c'è su ogni versione:
[tabella](docs/it/come-si-gioca.md#funzioni-per-versione).

La logica di gioco di riferimento è il core Rust: deterministico, solo interi in virgola fissa.
Il core MiSTer e la versione C64 ne riproducono lo stato tick per tick, verificato bit per bit.

## Comandi in breve

| | tasti |
|---|---|
| PC, giocatore sinistro | `W` / `S` su e giù, `D` scatto, `F` / `C` seleziona e usa il bonus |
| PC, giocatore destro | `↑` / `↓`, `←` scatto, `.` / `-` bonus |
| PC, generali | `5` gettone, `Invio` o `1` Start, `P` pausa, `Esc` menu, `F11` schermo intero, `C` filtro CRT (fuori da NEXT) |
| gamepad e stick arcade | levetta o croce, **A** scatto, **B** / **C** bonus, **Start**, **Select** gettone |
| telefono e tablet | la racchetta segue il dito, un secondo dito fa lo scatto, un tocco su ❚❚ mette in pausa |
| MiSTer | joystick, paddle o spinner; opzioni nell'OSD |
| Commodore 64 | joystick nelle porte 2 e 1, oppure due paddle nella porta 1 |

Tutti i comandi, mouse come spinner ed encoder del cabinato compresi:
[Come si gioca](docs/it/come-si-gioca.md#comandi).

## Console da stampare

[![Render del Deck montato](hardware/deck/previews/render.png)](hardware/deck/README.md)

Il [Deck](hardware/deck/README.md) è una console da tavolo da stampare in 3D: un Raspberry Pi con
il display ufficiale da 7", una manopola su encoder ottico a ogni capo e i pulsanti DASH, SELECT e
USE. Ci sono il modello per SolidCraft e in STEP, il progetto per Bambu Studio con i pezzi già divisi
nei piatti (nessun supporto, un colore per piatto) e le istruzioni di montaggio. Per il Pi 2 c'è
l'[immagine della SD](deploy/raspberry/deck/README.md) già pronta (`padd-X.Y.Z-deck-pi2.img.xz`
nelle release): parte nel gioco in circa 8 secondi e si spegne togliendo la corrente.

| | |
|---|---|
| ![Il Deck visto dall'alto](hardware/deck/previews/top.png) | ![Il Deck con il piano trasparente](hardware/deck/previews/inside.png) |
| Dall'alto: manopole con le 20 tacche, DASH, SELECT e USE ai due capi | Dentro: colonnine, barre del display e code di rondine tra le due metà |

## Documentazione

- [Come si gioca](docs/it/come-si-gioca.md): modalità, bonus, racchette, mosse speciali, la scalata di NEXT,
  suono, comandi di ogni versione.
- [La storia](docs/it/storia.md): l'ambientazione, i personaggi, le loro frasi e i finali.
- [Configurazione](docs/it/configurazione.md): `padd_config.json`, difficoltà, parametri di NEXT,
  cabinato Raspberry Pi.
- [Sviluppo](docs/it/sviluppo.md): struttura, compilazione, test e verifiche, release.
- [L'angolo della palla](docs/it/angolo-palla.pdf) (PDF): come si sceglie la direzione al lancio e al
  colpo, la racchetta TWIST e il confronto con il Pong del 1972.
- Le singole versioni: [Rust](rust/README.md), [core MiSTer](mister/README.md),
  [Commodore 64](c64/README.md), [cabinato Raspberry Pi](deploy/raspberry/README.md).
- [Console da stampare](hardware/README.md): il Deck, pezzi, componenti e montaggio.
- Le novità di ogni versione: [CHANGELOG.md](CHANGELOG.md).

## Contribuire

Errori e proposte si segnalano con una issue, le modifiche con una pull request, in italiano o in
inglese. Come si lavora e quali controlli servono è spiegato in [CONTRIBUTING.md](CONTRIBUTING.md). Per le domande ci sono
le [Discussions](https://github.com/Schermobianco/PADD/discussions); chi partecipa segue il
[codice di condotta](CODE_OF_CONDUCT.md), e i problemi di sicurezza si segnalano in privato
([SECURITY.md](SECURITY.md)).

## Sostenere il progetto

PADD è gratuito e lo resterà. Chi vuole offrire un caffè può farlo su Ko-fi:

<a href="https://ko-fi.com/P5P1D4YFE"><img src="https://storage.ko-fi.com/cdn/kofi6.png?v=6" alt="Offrimi un caffè su Ko-fi" height="36"></a>

## Licenza

Copyright © 2020-2026 Schermobianco.

Il codice di PADD (Rust, C64, Python, strumenti) è software libero: si può ridistribuire e
modificare secondo la [GNU General Public License v3](LICENSE) o, a scelta, una versione successiva.
Chi lo distribuisce, anche a pagamento e anche modificato, deve dare i sorgenti con la stessa
licenza. Il core MiSTer è GPL v2 o successiva, perché costruito sul framework del MiSTer
([mister/LICENSE](mister/LICENSE)), e include l'emulazione del SID del core C64 del MiSTer, in parte
con licenza CERN-OHL-S v2. Font, dipendenze e le altre parti di terzi sono elencati in
[THIRD_PARTY.md](THIRD_PARTY.md), con le loro licenze. Fino alla 4.0.0-beta.16 il codice era
distribuito con licenza MIT.
