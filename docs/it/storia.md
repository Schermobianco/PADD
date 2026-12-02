# La storia di PADD WS

PADD WS è il torneo di paddle di whitescreen: WS sta per *whitescreen*, il soprannome dell'autore.
Nel gioco la storia si racconta come in un arcade anni '90: rivalità urlate, punti esclamativi,
«THE ULTIMATE TOURNAMENT!». Poi l'ultima riga sgonfia tutto con una battuta.

La storia c'è su PC, nel browser, sul MiSTer e sul Commodore 64. Sul C64 le illustrazioni sono in
bitmap multicolor, ferme, ed entrano ed escono a celle; la scheda dell'avversario è su fondo nero
(il C64 non ha gli sfondi) e su tutte e quattro le cartucce queste schermate sono orizzontali.

## L'ambientazione

Da qualche parte nello spazio profondo galleggia una lastra di vetro, il campo del torneo. Nessuno sa
chi l'abbia costruita. Il pubblico alieno arriva da ogni galassia e la segue dalle tribune-astronave.

Ogni sfidante gioca in casa: a ogni livello la lastra salta nel cielo dell'avversario. Per questo lo
sfondo cambia, e ogni sfondo racconta il mestiere di chi ci vive.

Il torneo lo dirige OMEGA, la macchina definitiva. Tiene i punti, chiama le palle e traccia il campo:
la penna del campo al laser è sua. Ha guardato tutte le partite della storia e ha imparato a giocare
come chiunque. Il premio è **THE GLASS CUP**, la coppa fatta dello stesso vetro del campo.

## I personaggi

| | Mestiere e cielo | Frase |
|---|---|---|
| **ARCADE** | Aggiusta cabinati in tutta la galassia, pagato in gettoni. È sempre in viaggio: le stelle scorrono. | I'VE GOT COINS FOR EVERY CONTINUE! / ...AND A HOLE IN MY POCKET. |
| **TWIST** | Corriere che consegna i pacchi attraverso i wormhole. Viene dalla galassia a spirale. | I CAN BEND SPACE ITSELF! / I STILL CAN'T FOLD A MAP. |
| **HAMMER** | Spacca asteroidi: la cintura rossa. | MY SHOTS CAN SPLIT A PLANET! / ...MOSTLY SMALL ONES. |
| **TITAN** | Rimorchia lune per i pianeti che ne vogliono una nuova: il gigante arancione. | I MOVED A MOON ALL BY MYSELF! / IT ONLY TOOK ELEVEN YEARS. |
| **BLASTER** | Sergente della flotta verde, venuta in blocco a fare il tifo. | MY FLEET HAS NEVER LOST A BATTLE! / IT HAS NEVER FOUND ONE, EITHER. |
| **RUSH** | Pilota di corse nell'iperspazio: le scie. | I BROKE THE SPEED OF LIGHT! / I'M STILL PAYING THE FINE. |
| **GUARDIAN** | Custode del vetro: lo scudo di esagoni protegge la lastra. È l'ultimo muro della scala. | NOTHING GETS PAST MY WALL! / LUNCH BREAK IS FROM 12 TO 1. |
| **OMEGA** | Dirige il torneo da dentro la macchina: il disturbo e i guasti. «IT BECOMES THEM ALL». | FOOLISH PLAYER! I AM ALL OF THEM! / PREPARE TO BE DELETED! |

Nella scala si incontrano tutti e sette gli avversari, quindi anche il proprio personaggio. Quello è
una copia costruita da OMEGA: «OMEGA MADE A COPY OF YOU! / IT EVEN COPIED YOUR BAD HABITS.»

## Dove si vede

- **Introduzione**, nell'attract dopo il titolo, un giro sì e uno no: il campo di vetro con il
  pubblico, OMEGA sopra il campo («IT HAS NEVER BLINKED. NOT ONCE.») e i sette sfidanti con OMEGA in
  sagoma. Gettone e Start funzionano come nel resto dell'attract.
- **Scheda dell'avversario**, prima di ogni schermo VS della scala: il suo cielo, il ritratto, il
  nome, mestiere e casa (JOB, HOME) e la sua frase, scritta lettera per lettera. Start la salta.
- **Allarme di OMEGA**: sotto WARNING! le righe «A NEW CHALLENGER? NO... / THE MACHINE ITSELF WANTS
  TO PLAY!», poi la scheda di OMEGA.
- **Finale del personaggio**, dopo YOU ARE THE PADD WS CHAMPION e prima dei titoli di coda:
  un'illustrazione e due o tre righe per il personaggio scelto dal giocatore.
- **Fine di OMEGA**: per riavviarlo, dopo la sconfitta, qualcuno gli stacca la spina («THE ULTIMATE
  MACHINE HAS FALLEN! / TIME FOR A REBOOT! UNPLUG IT!»). Nessuno sapeva che OMEGA governava anche le
  camere stagne: il suo rack finisce alla deriva nello spazio («OMEGA ALSO RAN THE AIRLOCKS! /
  NOBODY READ THE MANUAL.»).

| | | |
|---|---|---|
| ![Introduzione: il campo di vetro nello spazio](../screenshots/story-intro.png) | ![Scheda dell'avversario: BLASTER](../screenshots/story-card.png) | ![Finale di HAMMER](../screenshots/story-ending.png) |
| L'introduzione nell'attract | La scheda di BLASTER prima dello schermo VS | Il finale di HAMMER |

## I finali

| | |
|---|---|
| ARCADE | ARCADE TYPED THE WINNING INITIALS / AT THE TOP OF THE TABLE, FOREVER! / ...A A A. THE STICK WAS STUCK. |
| TWIST | TWIST HAD ONE LAST PARCEL: / TO: THE PADD WS CHAMPION. / IT WAS THE CUP. SIGNED FOR! |
| HAMMER | HAMMER CELEBRATED WITH ONE SWING! / THE GLASS CUP WAS IN THE WAY. |
| TITAN | TITAN IS TOWING THE GLASS CUP HOME! / EXPECTED ARRIVAL: IN NINE YEARS. |
| BLASTER | THE GREEN FLEET'S FIRST VICTORY! / IT WAS A TABLE GAME. IT COUNTS. |
| RUSH | RUSH WON IN RECORD TIME! / THE ONLY PHOTO IS A BLUE BLUR. |
| GUARDIAN | GUARDIAN WON THE GLASS CUP / AND NOW GUARDS IT DAY AND NIGHT. / NOBODY HAS SEEN IT SINCE. |

## Per chi modifica il gioco

Testi, tempi e illustrazioni sono in `assets/story/` e sono gli stessi per tutte le versioni:
`story.json` per testi e tempi, i PNG per le illustrazioni. Il PC li legge in `rust/game/src/story.rs`.
Per il MiSTer `tools/gen_mister_ui.py` li porta nel firmware, con le illustrazioni compresse, e
scrive i tempi in `mister/rtl/gen/pong_story.vh`.

- Righe in inglese, maiuscole, al massimo di 36 caratteri: sul MiSTer lo schermo è largo 40.
- Le illustrazioni sono a 320x240 con 16 colori indicizzati; il colore 0 è il nero. Sono ferme:
  entrano dal nero (`fade_in`) ed escono nel nero (`fade_out`). In `story.json`, sotto `images`, ogni
  gruppo di colori potrebbe avere un'animazione della tavolozza (`cycle`, `pulse`, `shine`); oggi
  sono tutte `none`.
- Ogni scena dura un numero fisso di frame (`page_frames`, `card_frames`, `ending_frames`), che
  pong_top conta allo stesso modo. Dopo una modifica: `tools/gen_mister_ui.py`, poi
  `tools/gen_ending_assets.py` e `tools/gen_mister_fw.py`.
- Per il C64 `tools/gen_c64_story.py convert` converte le illustrazioni dagli originali grandi
  (ritaglio e confronto dei colori scelti immagine per immagine) in `assets/story/c64/`, PNG che
  l'editor del C64 apre e che si possono ritoccare; `tools/gen_c64_story.py` ne fa i banchi della
  cartuccia con i testi e i tempi di `story.json`, poi `c64/build.ps1`.
