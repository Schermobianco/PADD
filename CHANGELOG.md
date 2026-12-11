# Changelog

Tutte le modifiche rilevanti di PADD. Il formato segue
[Keep a Changelog](https://keepachangelog.com/it-IT/1.1.0/) e la numerazione
[Semantic Versioning](https://semver.org/lang/it/):

- **MAJOR**: riscritture o modifiche incompatibili (es. configurazione da migrare);
- **MINOR**: nuove funzionalità compatibili;
- **PATCH**: correzioni.

Le voci nuove vanno sotto **Non rilasciato**; `python tools/release.py minor`
(o `major` / `patch`) le sposta nella nuova versione, aggiorna `paddws/__init__.py`,
crea il commit e il tag `vX.Y.Z`.

## [Non rilasciato]

## [4.10.1] - 2026-12-09

### Aggiunto
- PC, web e Raspberry Pi, nel menu la pagina **CONTROLS**: MOUSE SPINNER e SWAP MICE passano qui
  dal menu principale, e la voce nuova **SENSITIVITY** sceglie la corsa della manopola per portare la
  racchetta da un bordo all'altro: con gli encoder del cabinato (il Deck) da 2 giri a 1/4 di giro,
  con il mouse come spinner dal 50% al 400%. Si salva in `encoder.turns_per_travel` e
  `mouse.travel_pixels`.
- PC, web, Raspberry Pi e MiSTer, nel menu VIDEO (sul MiSTer nella pagina Graphics dell'OSD) la voce
  **GLASS REFLEX** (*Glass reflex*): l'intensità del riflesso nel vetro, 50%, 100% (quella di
  prima), 150% o 200%. Su PC si salva in `game.reflection_gain`.

### Modificato
- PC, web, Raspberry Pi e MiSTer, le crepe sul vetro ai colpi MAX: otto forme invece di tre, due
  sole a raggiera (le altre: frattura diagonale, Y, arco, zig-zag, reticolo, fulmine), scelte a caso
  e a caso capovolte, e grigie invece che bianche.
- PC, web, Raspberry Pi e MiSTer, il riflesso delle racchette nel vetro: intero invece che alto la
  metà, e profondo la metà (spostato di 2 pixel invece che di 3 e 4 come gli altri oggetti).
- Raspberry Pi e Deck: il pulsante USA del giocatore 2 passa da GPIO25 (pin 22) a GPIO1 (pin 28,
  accanto alla massa dei pulsanti sul pin 30), come è cablato il Deck; schemi e README aggiornati.
  I pin 0 e 1 si trovano anche con i nomi ID_SDA e ID_SCL che hanno sul Raspberry Pi.
- Schemi di collegamento in PNG invece che in SVG (`tools/gen_wiring.py`), e nel README del Deck la
  sezione Collegamenti con lo schema nuovo dell'amplificatore PAM8403 e degli altoparlanti.

### Corretto
- MiSTer, PADD e PADD 77: con il vetro, l'accorciamento del riflesso delle racchette tagliava anche
  quello degli altri oggetti nelle loro colonne: i punteggi con la racchetta avanzata (con il RUSH
  tutte e due le cifre), i bonus in riserva e la barra della mossa con la racchetta arretrata.
- Raspberry Pi e Deck: i pulsanti (scatto, SELEZIONA, USA) hanno un antirimbalzo loro,
  `encoder.button_debounce_us` (20 ms), che resta anche con gli encoder ottici (`debounce_us: 0`).
  Sul Deck un rimbalzo dava due click: lo scatto in avanti tornava subito indietro. Non ritarda la
  pressione: il primo fronte vale subito e per quel tempo i rimbalzi si ignorano.
- Raspberry Pi e Deck, con i giocatori di fronte (SCORES : FACING): nelle schermate di scelta
  (personaggi, bonus, menu) la manopola del giocatore 2 girava al contrario; ora il cursore va dalla
  stessa parte per tutti e due. In partita il verso non cambia.

## [4.10.0] - 2026-12-09

### Aggiunto
- **PADD 77**, lo stesso gioco in stile Neon Noir: grafiche, ritratti, astronavi, scritte, colori,
  storia (Neo Arcadia, colonia orbitale, e la Grid League su un pavimento di vetro) e musica nuovi,
  con le stesse regole di PADD. Pacchetti `padd77-X.Y.Z` per Windows, Linux (x86_64, aarch64,
  armv7) e web, e il core MiSTer PADD77 (anche con update_all, nello stesso database di PADD);
  niente C64.
- Web, sul sito la scelta tra PADD e PADD 77 all'apertura, come sul Deck: con un tocco o un click
  sulla fascia, i tasti o il gamepad. PADD 77 sta nella sottocartella `77/`, l'ultima scelta resta
  nel browser e QUIT nel menu torna alla scelta. Negli zip web, che hanno un gioco solo, la scelta
  non c'è.
- PC, web e Raspberry Pi, nella pagina **VIDEO** la voce **FPS**: in basso al centro i frame al
  secondo e il frame più lungo in millisecondi, per vedere se la scheda tiene il ritmo.
- Deck, all'accensione la scelta tra PADD e PADD 77, che ora sono tutti e due nell'immagine: la
  manopola sceglie, il click conferma, e dopo 5 secondi senza comandi parte l'ultimo scelto. QUIT
  nel menu torna alla scelta.

### Modificato
- PC, web, Raspberry Pi e MiSTer, **STANDS & GLASS** diventa due voci, **GLASS** e **STANDS**: le
  tribune si possono tenere senza il vetro e il vetro senza le tribune.
- Raspberry Pi, i fronti degli encoder si leggono a blocchi invece che uno per volta.
- PC, web e Raspberry Pi, **GLASS** ha tre valori: **OFF**, **CRACKS** (solo le crepe, senza
  riflesso; `game.reflection` a `false`) e **FULL** (crepe e riflesso).
- PC, web e Raspberry Pi, il disegno interrompe meno la scheda video (buffer riallocati invece di
  riscritti mentre li usa, tribune dipinte da un thread a parte su tre texture a turno, sfondo
  preparato prima del frame, riflesso schiacciato senza cambiare destinazione) e l'attesa della
  scheda video dopo ogni frame si spegne da sola quando la partita non ci sta. Sul Deck (Pi 2) si
  sta a 60 fps con sfondo, vetro completo e tribune, anche con CRT TYPE LIGHT, e l'immagine parte
  con **GLASS : FULL** e **STANDS : ON**.
- PC, web e Raspberry Pi, **ZOOM** cambiato dal menu vale subito anche per la partita lasciata in
  pausa.

### Corretto
- PC, web, Raspberry Pi e MiSTer, la mezzeria si interrompe sotto la scritta del bonus invece di
  attraversarla. PC, web e Raspberry Pi, con i punteggi rivolti ai giocatori la scritta del bonus e
  il titolo della mossa speciale stanno sotto le cifre invece di coprirle.
- PC, web, Raspberry Pi e MiSTer, la palla non si riflette più nel vetro in nessuna forma (scie,
  cometa, immagini del bullet time, colpo speciale; sul MiSTer anche le righe dello STRAIGHT e
  l'alone dello SLOW).

## [4.9.0] - 2026-12-07

### Aggiunto
- PC, web e Raspberry Pi, in **CRT EFFECTS** la voce **CRT TYPE**: **FULL** è il filtro di sempre,
  **LIGHT** solo righe di scansione e maschera (regolazioni SCANLINES e MASK), senza curvatura, per
  le schede su cui quello completo va a scatti. Nell'immagine del Deck è già LIGHT.
- Web, **partita online** tra due giocatori (voce **ONLINE** del menu, solo nel browser): una sfida
  di NEXT ai 5 punti, in cui ognuno sceglie racchetta e bonus sul suo schermo. **QUICK MATCH** fa
  incontrare due giocatori che cercano una partita; **PUBLIC ROOMS** elenca le stanze pubbliche in
  attesa, con il nome che ha dato loro chi le ha aperte; una stanza privata ha un codice di quattro
  lettere, da dare all'altro giocatore insieme al link della pagina (`?room=`). Ogni giocatore
  sceglie un nome (fino a 8 lettere e cifre), mostrato con la bandiera della nazione nelle scelte,
  nel VS e nel conto alla rovescia. La nazione è quella da cui ci si collega (dall'indirizzo di
  rete), ma si può sceglierne un'altra o nessuna; i nomi con parole offensive non sono accettati.
  Sul touch nome, codice e nome della stanza si scrivono con una tastiera a schermo. Le due pagine
  si parlano direttamente (WebRTC) e si scambiano solo i comandi: ognuna prevede quelli dell'altro
  e si corregge quando arrivano (crate `paddws-net`). Il campo è quello dello schermo più stretto
  dei due. Non c'è pausa, Esc lascia la partita. Serve un server che faccia incontrare i giocatori:
  il suo indirizzo si dà alla compilazione (`PADDWS_NET_SERVER`), e senza la voce ONLINE non
  compare.
- PC e web, **sfondi degli avversari** nella scalata di NEXT contro la CPU, ognuno nel colore del
  suo avversario, scuri e lenti: stelle in tre strati (ARCADE), galassia a spirale (TWIST),
  asteroidi illuminati di rosso (HAMMER), pianeta gigante con la luna (TITAN), flotta di
  incrociatori a cuneo (BLASTER), iperspazio (RUSH), scudo di esagoni con un'onda a ogni colpo
  (GUARDIAN), disturbo televisivo con guasti di un attimo che cambia colore con la forma (OMEGA).
  Voce del menu **BACKGROUND** (0, 25, 50, 75, 100%; 0 = nessuno sfondo), `game.background`.
- PC e web, **campo al laser** (voce del menu **LASER FIELD**, `game.laser_field`): nella scalata di
  NEXT mezzeria e punteggi prendono il colore dell'avversario e si compongono durante il conto alla
  rovescia, con una penna laser che disegna la mezzeria dall'alto in basso lasciando scintille e poi
  passa sui punteggi. Riquadri dei bonus e barre delle mosse restano bianchi.
- MiSTer, **sfondi degli avversari** e **campo al laser** come su PC e web, con le voci dell'OSD
  *Background* (75% di partenza, 100, 50, 25%, *Off*) e *Laser field* nella pagina *Graphics*. Lo
  sfondo è a piena risoluzione, 320x240 a 16 colori, con le misure del PC: il firmware RISC-V a ogni
  frame manda i comandi (pixel, righe anche a retino, linee) a un piccolo motore di disegno
  (`bg_render.v`), che li esegue in uno dei due banchi mentre l'altro si vede, e i due banchi si
  scambiano insieme agli oggetti delle schermate; la mezzeria al laser la scopre `pong_render` riga
  per riga.
- C64, **campo al laser** (voce **LASER FIELD**): nella scalata e nell'allenamento mezzeria e
  punteggi nel colore dell'avversario; nel conto alla rovescia la mezzeria compare una cella alla
  volta, poi i punteggi una colonna alla volta, poi il lampo bianco. Senza penna né scintille, e
  senza sfondi (non c'è né memoria né tempo di frame).
- Sfondi e campo al laser sono solo grafica, con un generatore casuale loro: la partita non cambia.
  Con l'easter egg RED campo al laser e sfondi sono tutti rossi, qualunque sia l'avversario.
- PC, web e MiSTer: anche la **sfida tra due giocatori** ha sfondo e campo al laser, quelli
  dell'avversario di cui suona il tema (scelto a caso a ogni sfida). A GAME OVER lo sfondo si spegne
  insieme alla mezzeria, prima che le racchette si accorcino: sopra lo sfondo non restano riquadri
  neri.
- PC, web e MiSTer, **nuovo JUKEBOX**: ogni brano ha la sua stanza, con lo sfondo animato del suo
  avversario, il ritratto, il nome disegnato e le tre voci del SID come tracce di oscilloscopio una
  sotto l'altra, nel colore del personaggio. OMEGA ha il suo logo, la sezione che suona e le tracce
  nel suo viola, con lo sfondo nel colore della forma della sezione; il finale i sette ritratti.
- PC, web e MiSTer, **tribune e vetro** (voce del menu **STANDS & GLASS** nella pagina VIDEO,
  `game.stands`; sul MiSTer *Stands & glass* nella pagina *Graphics* dell'OSD): nelle partite con lo sfondo il campo diventa una lastra di vetro nello spazio.
  Sotto, lungo il bordo in basso, galleggiano due navi tribuna col pubblico (alieni e caschi; una
  coi colori dell'avversario), con paraurti a strisce, ponte di comando, luci di bordo e razzi di
  manovra che le tengono in posizione; a ogni punto la ola parte dal lato di chi ha segnato, con i
  flash e i razzi tutti insieme. Mezzeria, racchette, palla e punteggi si riflettono nel vetro. In
  stile Neo Geo: colori pieni, niente trasparenze (il riflesso è scuro e a retino a scacchi). Con
  BACKGROUND a 0 non ci sono neanche le tribune.
- PC, web e MiSTer, **secondo SID**: un altro chip accanto a quello della musica (nel core il
  `sid_top` in doppio, con il filtro a turni), per il pubblico e le voci di partita.
- PC, web e MiSTer, **boato del pubblico** a ogni punto con le tribune accese, suonato dalle tre voci
  del secondo SID: un muro di voci (rumore nel passa-banda, con il taglio che si sposta piano), applausi a raffiche e
  qualche fischio che sale e scivola giù, al volume degli effetti. Stesse scritture nei registri su
  PC (`paddws-sid`, roar.rs) e MiSTer (`roar.v`). C'è anche nelle demo di NEXT e della scalata, se
  l'attract ha i suoni.
- PC, web e MiSTer, **nuova fine di OMEGA**: al posto della racchetta che si spezzava, due
  illustrazioni a 16 colori (sul MiSTer nella DDR3 con il firmware, disegnate nello sfondo). La spina di OMEGA strappata dalla presa con una scintilla viola, poi il suo rack da
  supercomputer alla deriva nello spazio che si spegne: i circuiti in tre scatti, poi l'occhio, piano,
  con due sussulti, mentre la storia racconta che la spina è stata staccata per riavviarlo e che
  OMEGA governava anche le camere stagne. Le immagini restano quelle, cambiano solo i colori, come
  sulle schede arcade.
- PC, web e MiSTer, **la storia** ([docs/it/storia.md](docs/it/storia.md)): il torneo su una lastra
  di vetro nello spazio, diretto da OMEGA, con il premio THE GLASS CUP. Nell'attract, dopo il titolo
  un giro sì e uno no, un'introduzione in quattro pagine illustrate; prima di ogni schermo VS la scheda
  dell'avversario (il suo cielo, ritratto, mestiere, casa e la sua frase, scritta lettera per lettera;
  contro il proprio personaggio la copia di OMEGA); due righe sotto l'allarme di OMEGA; dopo YOU ARE
  THE PADD WS CHAMPION il finale del personaggio scelto, con la sua illustrazione. Testi e
  illustrazioni sono comuni (`assets/story`); sul MiSTer le illustrazioni stanno compresse nel
  firmware.
- C64, **la storia** come su PC, web e MiSTer, su tutte e quattro le cartucce (anche nelle verticali
  queste schermate sono orizzontali, come la scelta della racchetta e lo schermo VS): l'introduzione
  nell'attract, un giro sì e uno no; la scheda dell'avversario prima di ogni presentazione della
  scala (ritratto multicolor, nome a lettere grandi, mestiere, casa e la sua frase lettera per
  lettera, su fondo nero; Start la salta dopo un secondo), con la fanfara della presentazione che
  parte con la scheda; le due righe sotto WARNING!; il finale del personaggio; con OMEGA battuto la
  spina strappata e il rack alla deriva che si spegne. Le illustrazioni sono bitmap multicolor
  160x176 ferme, ritagliate immagine per immagine, che entrano ed escono a celle in un ordine a
  caso; sotto, tre righe di testo con le lettere della ROM. Testi e tempi da `story.json`, a 50
  frame al secondo anche sull'NTSC. Dati e codice nei banchi 46-62 della cartuccia
  (`tools/gen_c64_story.py`, `assets/story/c64/`).
- C64, **boato del pubblico** in tutte le partite NEXT: a ogni punto, finito l'effetto del punto, la
  voce 3 del SID fa il rumore della folla, con la frequenza che sale e scende piano e gli applausi; un colpo o un
  muro lo chiude. Senza fischi, e su un SID solo.
- C64, **sfondi animati degli avversari** nelle cartucce col campo orizzontale: nelle partite NEXT
  della scalata e nell'allenamento, dietro al campo, lo sfondo dell'avversario fatto di sprite che si muovono (le navi della flotta del
  BLASTER, profilo basso con lo scafo grigio scuro e la scia verde del motore, e un tema per ogni
  altro avversario e per OMEGA), in fasce sotto il punteggio. Si spegne con **BACKGROUND** nella
  pagina GRAPHICS del menu. Le cartucce col campo girato non li hanno. Per disegnarli c'è un editor
  (`tools/backdrop_editor.html`, servito da `tools/c64_editor.py --backdrop`).
- PC, web e MiSTer, **passaggio di luce sul vetro** a inizio partita NEXT (con STANDS & GLASS e uno
  sfondo accesi): alla fine del conto alla rovescia, a campo al laser già disegnato e prima della
  prima battuta, una doppia fascia diagonale (una larga a cuore chiaro e una sottile parallela, con
  bordi a retino a scacchi in stile Neo Geo) attraversa una volta tutto il campo in 0,70 s (42 frame
  a 60 Hz), sommandosi con saturazione a quello che c'è sotto. Stessa geometria in pixel arcade su
  PC/web (`SHEEN_FRAGMENT`) e MiSTer (`pong_top.v`).
- PC, web e MiSTer, **effetti grafici di partita** in stile Neo Geo (puramente visivi, senza cambiare
  la logica né il gioco online):
  - **scossa dello schermo** sui colpi forti (mosse speciali MAX, punti segnati e SMASH: 1-2 pixel
    arcade per 6-8 frame decrescenti sul campo; la fascia HUD in alto e il punteggio arcade restano
    fermi), accesa di partenza e disattivabile dalla pagina **VIDEO** (**SCREEN SHAKE**,
    `game.screen_shake`) e dall'OSD del MiSTer (*Graphics -> Screen shake*, `status[48]`);
  - **flash fotografici nelle tribune**: lampi bianchi di un frame sparsi a caso fra il pubblico,
    radi in gioco normale, più fitti al match point e a raffica sul punto decisivo;
  - **crepa sul vetro al colpo MAX**: con il vetro acceso, una piccola crepa bianca radiale (~12 px
    di raggio) nel punto dell'impatto, che sparisce in circa 0,5 s (30 frame) dai rami esterni con
    retino a scacchiera;
  - **scintille d'impatto** proporzionali alla forza del colpo (poche sul colpo normale, di più su
    scatto/boost/mossa di livello 1, pioggia su MAX/SMASH/SUPER);
  - **materializzazione della palla alla battuta**: prima di ogni servizio la palla entra al centro
    riga per riga come il TELEPORT in circa 0,3 s invece di comparire lampeggiando;
  - **tribune uguali, moto 3D, propulsori correttivi ed entrata sfalsata**: entrambe le navi tribuna
    hanno le stesse proporzioni (22 righe, 3 file di pubblico), ondeggiano più ampiamente (±2 px)
    con periodi indipendenti, si avvicinano e si allontanano piano insieme (larghezza, altezza e
    luminosità: le due navi hanno sempre la stessa misura),
    correggono la deriva con razzi su tutti e sei gli assi (fiamme tremolanti e brevi sbuffi di
    stazionamento) ed entrano dal basso in modo sfalsato durante il conto alla rovescia, frenando
    con fiamme lunghe prima del passaggio di luce sul vetro. Identiche pixel per pixel tra PC e
    MiSTer.
- PC (versione nativa) e MiSTer, **mosse tipiche delle racchette nella scelta e nello schermo VS**:
  nella scelta del pilota (`PICK YOUR PILOT`, dopo ~0,5 s di sosta del cursore e poi ogni
  3 s; cambiando personaggio riparte subito) e nello schermo VS (una volta per lato, sfalsate di
  qualche frame dopo l'entrata dei ritratti, prima di tornare al volo leggero con fiamme vive),
  ogni astronave esegue una breve azione dimostrativa in stile Neo Geo (colori pieni, stessa
  geometria 320x240 e stessi tempi a 60 Hz su PC e sul firmware del MiSTer, senza modifiche all'RTL
  né alla logica di partita; la versione web resta invariata):
  - **ARCADE**: gettone dorato nella cabina e lancio di una capsula SUPER lampeggiante;
  - **TITAN**: avanzata pesante coi booster, riflesso metallico lungo i 48 px di corazza e due
    stelline sulle piastre alta e bassa;
  - **HAMMER**: carica col pistone, martellata in avanti con lampo, onda d'urto rossa e scintille;
  - **TWIST**: virata acrobatica a S su e giù con inclinazione dinamica, getti RCS, scia viola e
    onda alle punte;
  - **BLASTER**: doppia raffica di fasci laser verdi dai cannoni alari con rinculo, lampo e pop;
  - **RUSH**: carica turbo e scatto lungo in avanti lasciando tre sagome-scia ciano e scie alari;
  - **GUARDIAN**: avanzata e alzata del muro a 5 settori blu dietro di sé con scansione e lampo;
  - **OMEGA** (nel proprio VS, mantenendo intatta la presentazione precedente): breve cambio rapido
    di forma (`HAMMER` -> `TITAN` -> `BLASTER` -> `ARCADE`) con lampi viola e bianchi.

### Cambiato
- PC, web e MiSTer, STANDS & GLASS: la **palla non ha più il riflesso** nel vetro e il **riflesso delle racchette è alto la metà**;
  la **mezzeria** e i punteggi sono disegnati sopra racchette e palla.
- PC, web e MiSTer: le **crepe del vetro** dei colpi MAX **restano fino a fine partita**, in tre forme che si alternano
  (sul PC e sul web fino a nove, sul MiSTer tre: la quarta prende il posto della prima) invece di sparire dopo mezzo secondo.
- C64, **mosse speciali con i paddle**: in NEXT, con i paddle nella porta 1, STRAIGHT SHOT si fa girando
  la manopola veloce in giù e poi in su e premendo il pulsante, RISING STRIKE in su e poi in giù e
  il pulsante (stessi tempi del joystick, per entrambi i giocatori). Un tratto è veloce da circa
  1/40 della corsa al frame; il click che completa la mossa fa anche lo scatto. Tratti lenti, click in ritardo, barra vuota o palla non in gioco: resta uno scatto normale.
- C64, **bonus con i paddle tramite doppio click**: in NEXT, con i paddle nella porta 1, il bonus
  selezionato ruota da solo ogni secondo (come con il joystick) e si attiva con un doppio click del
  pulsante entro 15 frame (0,30 s PAL, 0,25 s NTSC), per entrambi i giocatori. Il primo click scatta
  subito (nessun ritardo nello scatto) e il secondo attiva il bonus senza scattare di nuovo; con la
  riserva vuota resta uno scatto normale. Per il BLASTER, un primo click tenuto oltre 8 frame
  chiude la finestra del doppio click così la raffica tenuta non attiva bonus per sbaglio, e un
  doppio click breve sopprime lo sparo finché il secondo click non viene rilasciato. I tasti da
  tastiera (`F`/`C` e `.`/`-`) continuano a funzionare; gettone, Start, menu e scelte restano un
  click semplice.
- Tutte le versioni (PC, web, MiSTer, C64): la schermata di scelta del personaggio si chiama
  **`PICK YOUR PILOT`** (al posto di `PICK YOUR PADDLE`), e su PC, web e MiSTer il sottotitolo di
  `CHAMPION!` diventa **`YOU BEAT EVERY PILOT`** (al posto di `YOU BEAT EVERY PADDLE`). Sul C64
  i titoli restano in testo semplice 1x senza strisce (`PICK 3 BONUSES` resta invariato ovunque).
- PC, web e MiSTer: **titoli di schermata a 1x con le tre strisce gialle corte del logo PADD** e
  **numeri grandi 2x piatti**: tutte le schermate (`HIGH SCORES`, `PICK 3 BONUSES`, `LEVEL CLEAR` /
  `CHAMPION!` / `OMEGA CLEAR!`, `FINAL SCORE`, `PICK YOUR PILOT`, `YOUR OPPONENTS`, `HOW TO PLAY`,
  `JUKEBOX`, `NEW RECORD!`, `ONLINE` sul web, `CONTINUE?`) condividono il titolo Press Start 2P 8x8
  a 1x giallo piatto `#FFD225` senza ombra affiancato da tre strisce gialle alte 2 px con 1 px di
  stacco lunghe 32 px per lato (8 px di stacco dal testo), al posto delle targhe rosse e del testo
  2x sfumato (via anche scintille laterali del titolo e pilastri a scacchiera di `FINAL SCORE`); i
  numeri grandi 2x (`SCORE` di `LEVEL CLEAR` e `TOTAL` di `FINAL SCORE`) sono gialli piatti `#FFD225`
  con ombra netta `(+2, +2)`. Stessa geometria al pixel in 320x240 tra PC, web e firmware del MiSTer
  (senza modifiche all'RTL e con l'easter egg RED invariato).
- Tutte le versioni (PC, web, MiSTer, C64): **il gioco si chiama PADD** (via "WS" da loghi, titolo,
  auto-test, finali, storia, pagina web, eseguibile `padd`, pacchetti `padd-*`, cartucce C64
  `padd-*.crt` e core MiSTer `PADD`). Le iniziali predefinite della classifica passano da `PWS` a
  `PAD` (i record già salvati restano validi).
- PC, web e MiSTer: **nuove schermate arcade** in stile Neo Geo (320x240, colori pieni, fasce
  orizzontali e ombre a un pixel, stessa grafica su PC/web e sul firmware del MiSTer senza modifiche
  all'RTL):
  - **HIGH SCORES**: titolo a 1x con le strisce gialle corte, angolari rossi esterni,
    otto righe a strisce alterne con tratteggio guida e badge del livello nel colore dell'avversario
    raggiunto (ARCADE giallo, TWIST viola, HAMMER rosso, TITAN arancio, BLASTER verde, RUSH ciano,
    GUARDIAN blu, ALL oro, OMEGA/ALL+ magenta) con barretta laterale; corona e cifre a fasce oro sul
    primo posto, argento sul secondo; il posto appena inserito spicca su una fascia giallo-arancio
    con estremità a scacchiera, stelline lampeggianti e riflesso diagonale; `INSERT COIN` / `PRESS
    START` in basso fra due filetti oro.
  - **LEVEL CLEAR** (e **CHAMPION!** / **OMEGA CLEAR!**): titolo a 1x con le strisce gialle corte,
    nastro scuro `WIN BONUS` con barrette laterali nel colore dell'avversario, nastro dorato
    `PERFECT` con due scintille esterne (solo quando il bonus è presente) e `SCORE` centrato con
    cifre 2x gialle piatte con ombra netta.
  - **FINAL SCORE**: titolo a 1x con le strisce gialle corte, `SCORE` e `CHAMPION BONUS` (in ciano)
    con tratteggio guida, e grande riquadro blu ad angoli tagliati per `TOTAL` con cifre 2x gialle
    piatte con ombra netta e due scintille laterali.
  - **PICK 3 BONUSES**: titolo a 1x con le strisce gialle corte, angolari rossi esterni, due
    colonne affiancate P1 (oro) e P2/CPU (ciano) con intestazione a nastro (`n/3`, nome/bandiera
    online e pulsante touch `OK`), sei righe a strisce alterne con capsule bianche 13x13 (piene in
    negativo se scelte o sotto cursore), fascia cursore a scacchiera e badge numerati `1`/`2`/`3`,
    vassoi `PICKS` a tre slot in basso, riquadro di descrizione breve in inglese del bonus puntato
    (o dell'equipaggiamento fissato della CPU/campione) e nastro dorato `READY!` lampeggiante con
    scintille a scelta completata.
- PC, web e MiSTer: nella **scelta del pilota** (`PICK YOUR PILOT`) la cella sotto il
  cursore si ingrandisce da 32x32 a 40x40 (+4 px per lato in 4 frame a 60 Hz, senza bordo giallo)
  con un contorno di 1 pixel arcade nel colore del giocatore (giallo/oro per P1, ciano per P2/CPU,
  diviso in due L uguali — alto+sinistra P1 e basso+destra P2 — quando i due cursori stanno sulla
  stessa cella) più 1 pixel nero esterno per staccarlo dalle celle vicine; le etichette 1P/2P/CPU
  non hanno più lo sfondo nero ma il contorno nero di un pixel intorno alle lettere (sul MiSTer
  senza modifiche all'RTL).
- PC, web e MiSTer: nella scalata di NEXT contro la CPU, quando l'avversario vince un livello
  (tutti e sette gli avversari e OMEGA), al posto di **CPU WINS** compare al centro **il nome
  grafico dell'avversario** (con i suoi colori e due brevi lampi bianchi d'entrata) seguito da
  **WINS** scritto lettera per lettera sotto con il cursore, prima del continue (o del finale dopo
  OMEGA). Restano invariati YOU WIN, P1/P2 WINS, PERFECT, GAME OVER e CPU WINS fuori dalla scalata
  (allenamento, CLASSIC, EVO).
- Tutte le versioni (PC, web, MiSTer, C64): **laser del BLASTER**: lo stordimento iniziale (un quarto
  della velocità) scende da 1 s a 0,5 s (il rallentamento resta di 3 s: 0,5 s a un quarto, 2,5 s a
  metà), e dopo la fine di un rallentamento la racchetta ha 3 s di immunità allo stordimento: un
  colpo in quella finestra, o mentre è già rallentata, applica solo la parte a metà velocità (2,5 s,
  senza allungare un eventuale stordimento in corso) e alla fine l'immunità riparte da capo; si
  azzera al punto. Su PC il vecchio valore `blaster_stun_seconds` (`1.0`) in `padd_config.json` passa
  da solo a `0.5` e si aggiunge `blaster_guard_seconds` (`3.0`).
- Tutte le versioni (PC, web, MiSTer, C64): **il bonus armato resta al suo posto nella riserva** e
  lampeggia lì finché non si usa, invece dell'icona accanto alla racchetta. Il posto resta occupato:
  con un bonus armato e due in riserva la capsula successiva passa oltre. Con STEER la racchetta
  resta grigia e ferma, senza il volante.
- Tutte le versioni (PC, web, MiSTer, C64): **la barra delle mosse speciali si paga quando il tiro
  parte**, non quando la mossa si arma: mentre la mossa è armata la barra resta com'è e lampeggia,
  bianca per STRAIGHT SHOT e gialla per RISING STRIKE, contro il grigio scuro. Se un punto arriva
  prima del tiro la mossa si perde senza costare niente. Niente più icona accanto alla racchetta né
  scritta con la mossa armata: il nome della mossa compare al colpo.
- PC e web: la **barra delle mosse** sta sotto la riserva, come sul MiSTer (a 4:3 copriva il
  punteggio).
- MiSTer: con i punteggi girati la scritta della mossa al colpo è più in basso, sotto le cifre.
- PC, web e MiSTer: il **riflesso degli oggetti nel vetro** (STANDS & GLASS) è più tenue e schiarisce
  lo sfondo invece di coprirlo: prima i suoi pixel scuri facevano dei buchi sullo sfondo
  dell'avversario.
- PC, web e MiSTer: le **partite NEXT a due giocatori fuori dalla scalata** prendono a ogni partita
  un tema a caso fra i sette avversari (musica in ripetizione, sfondo e colore del campo al laser
  seguono lo stesso tema), con il vetro (riflesso degli oggetti e passaggio di luce) se STANDS &
  GLASS è acceso ma senza le tribune né il loro boato. Vetro e tribune sono separati.
- C64, **paddle**: ogni paddle si tara da solo sulla corsa che legge (minimo e massimo, da capo
  all'accensione e quando si rimette PADDLE nel menu), così la racchetta copre tutto il campo anche
  con i paddle a corsa corta, come quelli veri sull'Ultimate 64. Un filtro (mediana degli ultimi tre
  valori e una piccola zona morta) tiene ferma la racchetta con i potenziometri rumorosi.
- Tutte le versioni (PC, web, MiSTer, C64): **NEXT più difficile da NORMAL in su**: nella seconda
  metà della scalata (TITAN, BLASTER, RUSH e GUARDIAN, e i livelli del GUARDIAN a HARD ed EXPERT) la
  CPU sbaglia meno la mira, manca meno palle, reagisce prima e usa più spesso bonus e scatto. Con il
  giocatore simulato esperto, a NORMAL il boss si batte una volta su due invece di due su tre, a HARD
  una su tre (prima una su due), a EXPERT poco più di una su quattro (prima quasi due su cinque). La
  prima metà della scalata non cambia; a EASY gli ultimi tre avversari, che giocano con il livello di
  quello prima di loro, sono un po' più bravi anche loro.
- Tutte le versioni (PC, web, MiSTer, C64): **il laser del BLASTER rallenta di più**: la racchetta
  colpita resta stordita per un secondo a un quarto della velocità, poi va a metà per altri due (3 s
  in tutto, prima 2 s a metà). Su PC il vecchio valore scritto in `padd_config.json` passa da solo
  al nuovo.
- Tutte le versioni (PC, web, MiSTer, C64): **HAMMER colpisce più forte**: i suoi tiri partono a
  ×1,4 invece di ×1,25, e con lo scatto che intercetta la palla i due boost si moltiplicano (×2,1,
  il tiro più forte dopo la SMASH) invece di valere solo quello dello scatto. Su PC il vecchio valore
  scritto in `padd_config.json` passa da solo al nuovo.
- Tutte le versioni (PC, web, MiSTer, C64): nella **scelta della racchetta** e nello **schermo VS**
  di CHALLENGE non c'è più la mezzeria tratteggiata fra le due navi.
- PC, web e MiSTer: nella **scelta della racchetta** le due navi sotto la griglia salgono e scendono
  piano di due pixel, sfasate fra loro; quando si passa a un altro personaggio la nave nuova accende
  i booster come nello scatto, e alla conferma li tiene accesi il doppio.
- C64: i **ritratti grandi** (scelta della racchetta, schermo VS, scheda della storia) sfumano a
  retino verso il nero sui lati dove il disegno è tagliato dal bordo, come su PC e MiSTer.
- C64: nella presentazione di CHALLENGE la scheda della storia passa subito allo **schermo VS**, che
  dice il nome dell'avversario come su PC e MiSTer; la schermata intermedia con la voce resta solo
  per OMEGA. Nello schermo VS non c'è l'invito per il secondo giocatore, che può comunque entrare.
- PC, web e MiSTer: le **voci di partita** (urla delle mosse speciali, READY e GO, YOU WIN, PERFECT, il
  nome della racchetta nella scelta) le dice il secondo SID con il trucco di $D418, come il nome
  dell'avversario: musica ed effetti continuano sul primo. Una voce nuova interrompe quella in corso;
  mentre parla il pubblico tace, e se il punto era appena arrivato (YOU WIN) dopo la voce esulta di
  nuovo. Prima erano campioni sommati all'uscita.
- Web: il pacchetto ha le istruzioni anche in inglese (`README.txt` accanto a `LEGGIMI.txt`); la
  descrizione dell'app installata e la lingua della pagina sono in inglese, come il gioco, e il
  messaggio di un browser senza WebAssembly segue la lingua del browser, come la pagina di
  installazione.
- PC, web e MiSTer: il **TITAN** non ha più l'ombra staccata sul campo (la sua sagoma ripetuta più
  in basso): ora che il vetro riflette le navi, ha l'ombra di un pixel come le altre.
- PC, web e MiSTer: una nave colpita dal **laser del BLASTER**, finché è rallentata, lampeggia di
  verde (il corpo bianco), come sul C64, invece dell'alone verde intorno.
- PC, web e MiSTer: le **demo dell'attract di NEXT e della scalata** sembrano partite vere, con lo
  sfondo e il campo al laser dell'avversario di destra, le tribune, la ola a ogni punto e il boato (se
  l'attract ha i suoni). Le demo CLASSIC ed EVO restano come prima.
- MiSTer, **il firmware nella DDR3**: codice e costanti del processore RISC-V (`paddws_fw.rom`) stanno
  nella DDR3 come la grafica dei personaggi, caricati dal `.mra` dallo stesso `paddws.zip`, e il
  processore li legge attraverso una cache da 32 KB (`rom_cache.v`); nella memoria dell'FPGA restano
  solo dati e stack (da 160 a 32 KB). È lo spazio per lo sfondo a piena risoluzione. Senza
  `paddws.zip` il core non parte.
- PC e web, **menu a pagine**: nel menu principale restano modalità, giocatori o avversario,
  difficoltà, mouse come spinner e le azioni; le opzioni sono raggruppate in **CRT EFFECTS**
  (il filtro CRT e le sue regolazioni, prima CRT FILTER e la pagina CRT SETTINGS), **VIDEO**
  (luminosità del bianco, ZOOM, BACKGROUND, LASER FIELD e STANDS & GLASS in NEXT, schermo intero,
  punteggi) e
  **AUDIO** (volumi e suoni dell'attract).
- MiSTer, **OSD a pagine**: nella prima pagina restano modalità, avversario, jukebox, giocatori,
  Free Play, difficoltà e salvataggio della classifica; il resto va nelle pagine *Graphics*
  (luminosità del bianco, punteggi, sfondo, campo al laser), *Audio*, *Controls* e *Video*. I bit
  dello status delle voci di prima non cambiano: i CFG salvati restano validi.
- C64, **menu a pagine**: nella pagina principale GAME, PLAYERS o OPPONENT, DIFFICULTY, CONTROL,
  FREE PLAY, PLAY e JUKEBOX; **GRAPHICS** (BORDER, LASER FIELD) e **AUDIO** (VOLUME, ATTRACT SOUND)
  sono pagine a sé, con BACK. Testi e tabelle del menu sono passati in un banco della cartuccia,
  copiati nella bitmap all'apertura: così il campo al laser ci sta anche nella cartuccia NTSC col
  campo girato, la più piena.
- PC e web: niente più riquadro nero dietro il numero del conto alla rovescia e dietro le scritte
  dei bonus e delle mosse speciali (la scritta si apre come un televisore direttamente sul campo);
  la scia della palla sfuma fino a sparire invece che verso il nero. Si vedono lo sfondo e la
  mezzeria. Con la scia dietro la palla non ha più l'ombra portata, che sopra la scia chiara
  lasciava un bordo nero di un pixel. Sul MiSTer lo stesso per il conto alla rovescia e le scritte dei bonus e dei colpi.
- C64: la cifra del conto alla rovescia non cancella più la mezzeria accanto a sé: i suoi caratteri
  vuoti non si scrivono (nella cartuccia col campo girato restava un buco a destra della cifra,
  anche a sinistra dell'1; in quella orizzontale la mezzeria accanto all'1).
- PC: con il mouse come spinner (o gli encoder del cabinato), dopo il menu aperto con Esc e
  RESUME la racchetta restava quasi ferma: il menu usava la manopola per le sue voci e la partita
  non la rimetteva per sé. Ora la riprende, dalla posizione della racchetta.
- PC, **due mouse**: con MOUSE SPINNER a **DOUBLE** due mouse (o il trackpad del portatile e un mouse)
  fanno ognuno da manopola di un giocatore, con i propri tasti; il primo che si muove è del
  giocatore di sinistra, **SWAP MICE** li scambia (`mouse.two_mice`). Su Windows con Raw Input,
  su Linux dai dispositivi di `/dev/input`; nel browser non si può. La voce diventa OFF / SINGLE /
  DOUBLE.
- PC e web, mouse come spinner: la rotella seleziona il bonus (uno scatto o una passata di due dita
  sul trackpad è un passo) e il destro lo usa; prima il destro selezionava e il centrale usava. Il
  centrale usa ancora il bonus con un mouse solo; con due no, perché il software di certi mouse lo
  rimanda a Windows senza il dispositivo e arriverebbe all'altro giocatore.
- NEXT: il giocatore 2 può entrare anche prima della prima partita, nelle scelte di racchetta e
  bonus (PC, web e MiSTer) e sul PC anche nel menu (PLAY diventa **P1 VS P2**), con il suo Start
  (tasto 2 o joystick 2) o il clic del suo mouse o della sua manopola; paga come uno sfidante e la
  scalata comincia con la sfida.
- PC, web e MiSTer: **RUSH**, il pilota agitato, non vibra più di continuo (lo sprite si impastava):
  la nave sta ferma e ogni tanto fa un tic di un pixel in avanti, a intervalli irregolari, e il
  postbruciatore è sempre su di giri, con una fiamma che salta di lunghezza. Lo sprite di RUSH è
  ridisegnato.
- C64, **scritte delle mosse speciali** più semplici: il nome della mossa compare in giallo nella
  metà di chi la tira quando parte, per un secondo, senza i trattini della mossa armata e senza le
  fasi del colpo. Libera spazio per la storia e alleggerisce i frame (il più pesante con le mosse,
  sul PAL, da 19.195 a 15.707 cicli).
- C64: l'allarme di OMEGA dura 5,5 secondi come sul PC, con le righe della storia.
- PC, web e MiSTer: il logo di **OMEGA** ha le righe, il sigillo e l'ombra nel suo viola invece che
  rossi.
- Campo al laser contro **ARCADE** (PC, web, MiSTer e C64): mezzeria e punteggi restano bianchi (il suo
  giallo sul campo era troppo); su PC e MiSTer la penna che li disegna resta gialla, sul C64 si
  compongono a scatti come per gli altri.
- PC e web: con il mouse come spinner il suono del TELEPORT ripartiva a ogni tick fino al colpo
  (il mouse riportava la racchetta altrove e il core la rimetteva sul punto d'arrivo con un altro
  salto): ora si sente e si anima solo il primo salto di ogni palla.

### Corretto
- Raspberry Pi, immagine del Deck: la manopola del giocatore 1 non muove più la racchetta al
  contrario.
- PC e Raspberry Pi, con gli encoder o il mouse spinner: dalla **pausa** (per esempio tornando
  alla partita dal menu) si riprende con il click, il pulsante DASH sul Deck, e la pressione lunga
  torna al menu.
- MiSTer: dietro **NOME WINS** non resta più il riquadro nero (come già su PC e web): la mezzeria
  e lo sfondo restano visibili.
- PC, web e MiSTer: nella **schermata VS** (scalata, sfida tra due giocatori e OMEGA) e nella
  **scelta del personaggio** i ritratti grandi guardano sempre verso il centro dello schermo e verso
  l'avversario: i personaggi rivolti a sinistra nell'immagine originale (HAMMER, TWIST e ARCADE) si
  specchiano sul lato sinistro e restano dritti sul lato destro, così anche il martello di HAMMER
  punta verso il centro; BLASTER, RUSH, TITAN, GUARDIAN e OMEGA restano invariati.
- MiSTer: nel **JUKEBOX** gli oscilloscopi delle tre voci restavano piatti (dalla 4.8.0-beta.1, con il
  secondo SID): il filtro, che serve a turno i due chip, riscriveva le onde anche nel passaggio del
  secondo, muto nel JUKEBOX, e l'oscilloscopio vedeva solo quelle. Ora prende quelle del primo.
- C64: nella **scelta del personaggio** girando il paddle le immagini si rovinavano: la riga si
  calcolava con tabelle che in quella schermata sono coperte dal disegno, e il cursore usciva dalle
  righe valide. Ora per cambiare riga bisogna anche passare il confine di un margine, così il paddle
  fermo non fa saltare il cursore.
- PC e web: in NEXT, con YOU WIN e CPU WINS, sotto la scritta restava la palla ferma al centro del
  campo dopo l'ultimo punto.
- Tutte le versioni (PC, web, MiSTer, C64): uno scatto mentre il TELEPORT teneva la racchetta sul
  punto d'arrivo poteva portarla avanti oltre una palla già passata, che si perdeva, e il punto
  d'arrivo cambiato faceva saltare di nuovo il TELEPORT. Ora, da quando il TELEPORT tiene la
  racchetta fino al colpo, lo scatto non fa niente.
- Tutte le versioni: lo scatto che intercetta la palla (EVO e NEXT) conta anche il rimbalzo sul
  bordo verso cui va la palla, come la previsione del punto d'arrivo: vicino ai bordi non fa più
  perdere una palla che la racchetta ferma avrebbe preso dopo il rimbalzo.
- PC, web e MiSTer: il TWIST non resta più inclinato dopo il salto del TELEPORT. Mentre il bonus lo tiene
  sul punto d'arrivo il core lo rimette lì a ogni tick, ma il movimento ricevuto nel frattempo
  restava nella sua velocità: ora, finché è tenuto fermo, sta dritto e i propulsori sono spenti.

## [4.7.1] - 2026-11-26

### Aggiunto
- Web, **installabile come app** (PWA): con il service worker `rust/web/sw.js` il gioco parte
  anche senza rete e Chrome, Edge e Android lo offrono da installare. Con la rete i file arrivano
  sempre dal sito, quindi dopo una release non si gioca con la versione vecchia. La pagina
  `install.html` (<https://schermobianco.github.io/PaddWS/install.html>) ha il pulsante INSTALLA e
  su iPhone e iPad spiega *Condividi → Aggiungi alla schermata Home*. Il manifest ha `id`, lingua e
  categoria.

### Cambiato
- C64, cartuccia orizzontale: in NEXT le astronavi delle racchette sono ridisegnate con i pixel
  multicolore veri, larghi due e alti uno, invece di quelli quadrati: il doppio delle righe. Lo
  sprite della racchetta non è più espanso e viene usato due volte nello stesso frame, per la metà
  alta e per la metà bassa, con un interrupt del raster a metà racchetta. Vale in partita, nella
  scelta della racchetta e nel VS. Nella presentazione di OMEGA e nel finale (i fuochi e THE END,
  dove l'astronave è grande il doppio) le due metà stanno in due sprite. Le racchette compaiono
  qualche frame dopo il campo e READY si sente poco dopo, perché le immagini arrivano dalla
  cartuccia prima della voce. Nel salto del TELEPORT e nello spegnimento del GAME OVER l'astronave
  è la stessa a mezza risoluzione. Le inclinazioni della TWIST sono simmetriche rispetto al
  centro. Il vecchio disegno a pixel quadrati non c'è più.
- Editor delle racchette: per il C64 restano due piattaforme, "C64 orizzontale" (gli sprite di
  `assets/ships/sprites/c64`, ora 24 colonne per le righe vere della racchetta) e "C64 verticale".

### Corretto
- C64, cartuccia verticale: le frecce dell'icona della mossa speciale armata puntano verso
  l'avversario, in alto per chi gioca in basso e in basso per chi gioca in alto (prima erano
  orizzontali, come nell'altra cartuccia).

## [4.7.0] - 2026-11-26

### Aggiunto
- C64: una seconda cartuccia con il campo girato di 90 gradi (`paddws-vertical-pal.crt`, e
  `paddws-vertical-ntsc.crt` per l'NTSC, nello stesso pacchetto del C64). Le racchette stanno in
  basso e in alto e le astronavi sono in alta risoluzione: bianco a un pixel sopra uno strato
  multicolore. Il campo è largo 240 pixel; a destra c'è una fascia con nomi, punteggi, riserve,
  barre del SUPER e punti. Le scritte delle mosse speciali stanno nella metà di chi le fa, i laser
  del BLASTER vanno in verticale. La palla attraversa il campo in circa l'86% del tempo dell'altra
  cartuccia, le racchette nello stesso tempo (240 pixel invece di 200), sul PAL e sull'NTSC. Nel
  salto del TELEPORT l'astronave si scompone a colonne dove era e si ricompone
  dove arriva, con una maschera di caratteri neri e a puntini nel colore del personaggio. Anche
  nella scelta della racchetta, nel VS, nella presentazione di OMEGA e nel finale si vedono le
  astronavi della partita. Manca la rotazione della racchetta con il SUPER armato; la TWIST ha
  tre inclinazioni, che scattano appena la racchetta prende velocità. Le mosse speciali si fanno
  per tutti e due come il giocatore sinistro dell'altra cartuccia (↓ ↘ → e → ↓ ↘ + fuoco), e
  STRAIGHT SHOT accelera la palla di 1,25 e 1,5 volte (invece di 1,5 e 2) come RISING STRIKE.
- Editor delle racchette: la piattaforma "C64 girato", per le astronavi del campo girato, con due
  livelli (il bianco hires e il multicolore sotto) che si disegnano e si cancellano ognuno per conto
  suo, e "Parti dallo sprite del PC".

### Cambiato
- C64: le cartucce cambiano nome. `paddws.crt` diventa `paddws-horizontal-pal.crt` e
  `paddws-ntsc.crt` diventa `paddws-horizontal-ntsc.crt`; quelle del campo girato sono
  `paddws-vertical-pal.crt` e `paddws-vertical-ntsc.crt`. Anche il nome scritto dentro il `.crt`,
  che VICE e il C64 Ultimate mostrano, dice quale è (`PADD WS HORIZONTAL PAL` e così via). Il gioco
  nelle due cartucce di prima è lo stesso.

### Corretto
- C64: nella scelta della racchetta e nel VS i personaggi finiscono sulla stessa riga e i nomi stanno
  più vicini a metà fra i ritratti e la frase, come su PC e MiSTer dalla 4.6.4. I ritratti scendono
  di una cella (TITAN resta qualche pixel più su: i ritratti multicolor si spostano solo a celle
  intere).
- C64: nel VS le icone dei bonus sono bianche, come su PC e MiSTer.
- C64: RUSH vibra avanti e indietro di un pixel, come su PC e MiSTer.
- Web, touch: le iniziali di un nuovo record si scrivono toccando una tastiera a schermo, con DEL
  per togliere l'ultima lettera. Prima un tocco nella metà alta cambiava lettera e uno nella metà
  bassa la confermava, senza nessuna indicazione: le tre lettere stanno in basso, e chi le toccava
  per scrivere salvava AAA. Nel browser del computer il primo click apre la tastiera.

## [4.6.5] - 2026-11-24

### Aggiunto
- Editor delle racchette: lo sfondo della tela si può scegliere, per vedere bene i pixel scuri; sugli
  sprite del C64 c'è l'aggancio motore, il punto da cui partirebbe la fiamma (in gioco non si vede).

### Modificato
- C64: le immagini delle racchette di NEXT sono già pronte nella cartuccia invece di essere
  disegnate nel conto alla rovescia. Il programma ha più memoria libera e i frame della partita
  sono un po' più leggeri; a schermo non cambia nulla. Quando OMEGA cambia forma, le immagini della
  forma nuova arrivano dalla cartuccia nella pausa dopo il punto.

## [4.6.4] - 2026-11-23

### Modificato
- Astronavi delle racchette di NEXT ritoccate: TITAN, TWIST e BLASTER (canne più corte di un
  pixel) su PC, web e MiSTer, tutte e sette sul Commodore 64.
- Schermo VS e scelta della racchetta (PC, web e MiSTer): il nome disegnato di ogni personaggio sta
  a metà fra il fondo del suo ritratto e la riga sotto, invece di stare in basso.
- Ritratti grandi (PC, web e MiSTer): il busto tagliato in basso sfuma verso il nero a retino.
- SUPER armato (PC, web e MiSTer): mentre la racchetta ruota, due archi di righe girano attorno a
  lei, bianchi vicino alla punta, poi grigi e a scacchi.
- Scelta della racchetta, scelta dei bonus e schermo VS: dietro c'è uno sfondo disegnato dal
  programma. Su PC e web è il cielo visto da un'astronave: stelle bianche che scorrono piano dal
  centro verso i bordi, il cielo che rolla di qualche grado a destra e a sinistra, e ogni tanto una
  stella cadente con la coda nel colore dello sfidante (nello schermo VS l'avversario del campione,
  nelle scelte il personaggio di destra; per OMEGA il viola). Sul MiSTer le stelle sono meno (gli
  oggetti dello schermo sono 128 in tutto) e la griglia in prospettiva non c'è più.
- Schermo VS: la scritta VS è dorata con il riflesso che l'attraversa di tanto in tanto, come PERFECT;
  le icone dei bonus sono bianche; il bordo della selezione è più sottile.
- GUARDIAN (PC, web e MiSTer): i quattro angoli del suo campo sono nel suo azzurro, non più gialli.
- YOU WIN e CPU WINS (PC, web e MiSTer): la palla ferma al centro, rimasta dopo l'ultimo punto, non resta più
  sotto la scritta; si vede solo quella che salta sulle lettere.
- OMEGA: la racchetta ha il corpo di tutte le altre e i segni nel viola di OMEGA, in partita, nello
  schermo VS e nel finale.
- Attract (PC, web, MiSTer e C64): le strisce non arrivano più e il logo non compare più dall'alto con il
  raster e il lampo. Dopo l'auto-test il titolo c'è subito, con le strisce, PADD e WS fermi, e la
  pallina che rimbalza come prima. Con il tipo di partita NEXT sotto il logo escono le lettere di NEXT, una
  dopo l'altra a righe sfalsate che si assestano, e la riga larga come il logo si allarga dal centro; ogni
  lettera ha il suo colpo e la riga il suo lampo. PRESS START non c'è più nel titolo: resta INSERT COIN
  senza crediti (e non in NEXT, dove sta NEXT). Sul C64 NEXT non si anima: c'è, con la sua riga, o non
  c'è. La versione Python, congelata, non cambia.
- C64: i laser del BLASTER escono dalle bocche dei cannoni dell'astronave, entro un pixel, e
  passano anche sopra punteggi, barre, riserve e riga di metà campo senza cancellarli: lì il
  tratto prende il colore di quello che attraversa.
- C64: ogni frame di partita ha più margine. Sul PAL nessuno supera il 90% del tempo del frame,
  sull'NTSC ne restano pochi (circa tre su mille nel caso peggiore); musica ed effetti sonori
  partono a inizio frame, a un'ora fissa.

### Aggiunto
- Banco di prova del C64: `frames` conta i cicli veri, compresi quelli che il VIC-II ruba per le
  righe dei caratteri e per gli sprite (modello tarato su VICE con `tools/c64_vice_frames.py`), e
  verifica i laser pixel per pixel; golden test per toccare il disegno senza cambiare quello che
  si vede.

### Corretto
- Scelta della racchetta (PC e web): la scansione del GUARDIAN segue un orologio vero, non il tempo
  della scena.
- C64: la musica non perde più passi nei frame pesanti nemmeno sull'NTSC.
- C64: una cella della riga di metà campo restava del colore sbagliato se il bullet time
  cominciava o finiva mentre un laser la attraversava.

## [4.6.3] - 2026-11-22

### Modificato
- Le racchette di NEXT sono gli sprite delle astronavi viste dall'alto, disegnati a mano
  (`assets/ships/sprites`), con più dettagli delle forme di prima e le stesse animazioni attaccate
  ai motori e alle armi: fiamme e booster, getti di manovra di TWIST, rinculo e lampo dei cannoni
  del BLASTER, piastre del GUARDIAN che si montano e si rompono (PC, web, Deck e MiSTer). Il
  BLASTER ha i cannoni che sporgono davanti, da cui partono i colpi, e mostra i colpi nel
  caricatore con il verde dell'astronave al posto della barra dietro la racchetta.
- Anche sul C64 le racchette di NEXT sono le astronavi, ridisegnate a mano per lo sprite
  multicolore (`assets/ships/sprites/c64`): la TWIST si inclina, il BLASTER spegne il verde
  dall'alto con i colpi nel caricatore, il GUARDIAN ha lo scudo a cinque settori che diventano
  grigi quando si perdono.
- Il salto del TELEPORT ha un effetto nuovo: la racchetta si scompone a righe dove si trova, con le
  righe che passano per il colore del personaggio e tremano, e si ricompone allo stesso modo nel
  punto d'arrivo; niente più portali (PC, web, Deck, MiSTer e C64).
- Niente più conto alla rovescia nella scelta della racchetta e dei bonus: si gioca quando tutti
  hanno scelto (PC, web, Deck, MiSTer e C64).
- I getti di manovra di TWIST sono più piccoli (PC, web, Deck e MiSTer).

### Aggiunto
- `tools/paddle_editor.html`: editor degli sprite delle racchette (si apre con
  `tools/c64_editor.py --paddle`), con la griglia alla misura di ogni tipo, i pixel di aggancio per
  fiamme, armi e getti, la guida dei settori del GUARDIAN, l'anteprima come in partita, la
  selezione con taglia, copia e incolla e la conversione da un'immagine di riferimento; con
  `--paddle-c64` gli sprite del C64 (12 pixel doppi, i tre colori dello sprite multicolore).
- C64: la racchetta colpita dal laser del BLASTER lampeggia di verde finché è rallentata.

### Corretto
- C64 (PAL): la musica non rallenta più nei frame pesanti, come le raffiche del BLASTER: il passo
  che non trovava il tempo a fine frame si perdeva, ora si suona all'inizio del frame dopo.
- C64: il muro del GUARDIAN lampeggia nel colore del GUARDIAN, non più giallo e arancione.

## [4.6.2] - 2026-11-22

### Modificato
- C64: i ritratti della scelta della racchetta, dello schermo VS e della sfilata del finale sono in
  bitmap multicolor, con i grigi per luce e ombra al posto del bianco pieno; le scritte restano in
  hires. Nel VS i ritratti partono una riga più in basso (sotto il livello); nella sfilata il timbro
  DEFEATED ha lettere nuove, più alte.

### Corretto
- C64: la racchetta del GUARDIAN mostra subito i settori persi del muro; prima l'immagine poteva
  restare quella del muro intero anche per molti secondi.
- C64: dopo il salto del TELEPORT la racchetta non resta rovinata dal pezzo dell'animazione (si
  vedeva con il GUARDIAN che aveva perso dei settori).

## [4.6.1] - 2026-11-21

### Modificato
- Ritratti dei personaggi ridisegnati: scelta della racchetta, schermo VS e sfilata del finale (PC,
  web, Deck, MiSTer e C64).
- La CPU con il BLASTER, mentre la palla va verso l'avversario, si mette alla sua altezza per
  colpirlo con il laser; prima sparava solo se ci si trovava già per caso (PC, web, Deck, MiSTer e
  C64).
- MiSTer: la racchetta colpita dal laser del BLASTER ha l'alone verde che lampeggia finché resta
  rallentata, come sul PC; l'ombra del TITAN è più scura, come sul PC.
- MiSTer: i ritratti grandi e medi e le illustrazioni delle astronavi stanno nella DDR3 invece che
  nella memoria interna dell'FPGA, che era piena al 99%. La grafica è nel file `paddws.zip`, da
  mettere in `games/mame/` (è nello zip della release e in update_all): il `.mra` la carica all'avvio.
- Lo sparo del BLASTER ha il suo suono, un laser, al posto di quello del colpo della racchetta
  (PC, web, Deck, MiSTer e C64).
- Continue: il rimbalzo della pallina non è più nella canzone ma è un effetto che parte quando la
  pallina tocca terra, al cambio del numero, così suono e pallina vanno insieme (PC, web, Deck,
  MiSTer e C64).
- La scia dello scatto in avanti è più leggera: le fiamme restano della loro lunghezza e dietro
  resta solo una linea tratteggiata scura che si accorcia (PC e MiSTer).

## [4.6.0] - 2026-11-21

### Aggiunto
- **Astronavi** (PC, web, Deck, MiSTer e C64): le racchette di NEXT diventano le astronavi dei
  personaggi viste dall'alto, con la faccia che colpisce sempre dritta. Su PC e MiSTer i motori
  fanno fuoco e allo scatto in avanti si accendono i booster di tutte le racchette: un lampo agli
  ugelli e un getto che parte da casa e si accorcia mentre la racchetta avanza. Sul C64 ogni
  astronave ha il suo colore. Le illustrazioni delle astronavi sono nella guida.
- I personaggi sono ridisegnati come equipaggi spaziali, nella scelta, nello schermo VS e nella
  sfilata del finale (tutte le versioni).
- Finale (PC, MiSTer e C64): fuochi d'artificio nuovi, di sei tipi, con una salva finale; tra i
  fuochi passa l'astronave del campione, che rallenta, carica e salta nell'iperspazio; THE END
  mostra la sua astronave.
- **BLASTER**: spara due fasci laser verdi, con un caricatore di 6 colpi mostrato da una barra
  verde; tenendo premuto il tasto (o il pulsante del paddle, o il joystick verso l'avversario sul
  C64) continua a sparare e i colpi vicini diventano un raggio continuo. Un colpo che prende la
  racchetta avversaria la rallenta a metà per 2 s.
- **ARCADE**: con la riserva vuota, un doppio clic su USE chiama subito una capsula verso di sé.
- La CPU di NEXT usa le due novità: il BLASTER spara anche alla racchetta avversaria quando la
  palla va verso di lei, l'ARCADE con la riserva vuota chiama le capsule con il doppio clic.

### Modificato
- RUSH: la fiamma del postbruciatore è più viva (lunghezza che cambia, alone che pulsa, diamanti
  d'urto che scorrono, scintille).
- BULLET: la palla rallenta tanto più quanto è veloce (da un quarto in meno se è lenta a sette
  ottavi in meno se è velocissima), così anche i tiri più veloci diventano prendibili.
- TWIST: passa alla palla tre quarti della sua velocità verticale (prima metà), fino a circa 60
  gradi.
- Mosse speciali: STRAIGHT SHOT parte almeno ai 3/4 della velocità massima e RISING STRIKE ai 5/8;
  RISING STRIKE parte anche più veloce (×1,25, la MAX ×1,5).
- PC: la scritta del bonus sta in alto al centro, sotto i punteggi, come sul MiSTer.

### Corretto
- PC e MiSTer: il salto del TELEPORT finisce sempre prima che la palla arrivi, anche con la racchetta in
  posizione di scatto (e con quello lungo del RUSH).

## [4.5.0] - 2026-11-19

### Aggiunto
- **I personaggi** (PC, web, Deck, MiSTer e C64): ogni racchetta di NEXT ha un volto.
  - La scelta della racchetta diventa quella di un picchiaduro: ritratti grandi ai lati, la
    griglia dei volti (OMEGA è un "?" finché non lo batti), i cursori 1P/2P e le due racchette
    vere nel campo.
  - Prima di ogni livello della scalata c'è lo schermo VS animato, al posto delle entrate dei
    singoli avversari, anche nelle sfide tra due giocatori. OMEGA si mostra prima con le sue
    forme e il sigillo, poi si svela nel VS.
  - Nel finale sfilano i ritratti degli avversari battuti, timbrati DEFEATED; OMEGA è svelato
    se l'hai battuto, se no resta in sagoma.
- **Racchette dei personaggi** in NEXT (PC, web, Deck, MiSTer e C64): ogni tipo ha il suo
  disegno, come i segni del suo personaggio visti dall'alto. La zona che colpisce la palla non
  cambia. Su PC e MiSTer le racchette sono in rilievo, con l'ombra, e hanno piccoli effetti: le
  scintille dell'HAMMER sul colpo potente, l'anello della TWIST a ogni colpo, il rinculo del
  BLASTER quando spara, il muro del GUARDIAN che si crepa e crolla. Sul PC anche la palla di NEXT
  è in rilievo. Sul C64 i disegni sono fermi, con i colori di sempre.
- **C64 NTSC**: nella release c'è anche la cartuccia `paddws-ntsc.crt` per i C64 NTSC, a 60
  frame al secondo con i parametri del core a 60 Hz. Finora è stata provata solo in VICE.
- PC, Raspberry e web: pagina **CRT SETTINGS** nel menu, con il filtro acceso o spento,
  SCANLINES, SHARPNESS, CURVATURE, MASK (in percento del default), LINES (righe emulate) e
  DEFAULTS; le modifiche si vedono subito e si salvano in `crt_effects`.

### Modificato
- Scelta della racchetta (PC, MiSTer e C64): con il joystick destra e sinistra scorrono le
  racchette, su e giù passano all'altra riga della griglia (mai sulla casella di OMEGA).
- PC e MiSTer: la scritta YOU WIN non ha più il riquadro nero, sta direttamente sopra il campo.
- C64: frame più leggeri nelle partite con il BLASTER e il TELEPORT e contro OMEGA. I colpi del
  BLASTER costano circa la metà, e la CPU non rifà a ogni tick i conti della battuta.

### Corretto
- MiSTer: l'ombra della racchetta di sinistra era larga 2 pixel e quella di destra finiva sotto
  la racchetta; ora è 1 pixel dietro e 1 sotto per tutte e due.

## [4.4.1] - 2026-11-16

### Aggiunto
- NEXT, MiSTer e PC/web/Deck: con due crediti (o in Free Play) lo Start del giocatore 2 nell'attract
  (joystick 2 o tasto 2; sul PC anche il secondo gamepad, sul Deck la manopola del giocatore 2) fa
  cominciare la scalata con la sfida tra i due giocatori, con la scelta di racchetta e bonus di
  tutti e due; chi vince continua la scalata dal suo lato. Sul MiSTer parte subito, sul PC si passa
  dal menu (PLAY in NEXT). Non sul C64.
- NEXT, tutte le versioni tranne Python: il conto alla rovescia del continue mostra i crediti
  rimasti (CREDIT n), tranne in Free Play.

## [4.4.0] - 2026-11-16

### Aggiunto
- **OMEGA, il boss segreto** (PC, web, Deck, MiSTer e C64): chi sale la scalata di NEXT a HARD o
  EXPERT dal primo livello senza usare continue, battuto il GUARDIAN trova l'allarme WARNING! e la
  presentazione di OMEGA ("IT BECOMES THEM ALL", con la sua voce). OMEGA comincia come ARCADE e a
  ogni punto che subisce diventa l'avversario successivo della scala (TWIST, HAMMER, TITAN, BLASTER,
  RUSH, GUARDIAN), con un lampo bianco e il nome della forma nuova per un secondo. Si gioca a 7
  punti, senza continue né sfidanti. La rete tratteggiata segue il basso della sua canzone dubstep,
  una sezione per forma, con il wobble del filtro del SID. Se lo batti prendi 50.000 punti (più il
  premio della partita perfetta), la sua racchetta si spezza nelle sette degli avversari e il finale
  si chiude con OMEGA DEFEATED; in classifica il livello è ALL+. Se perdi vedi il finale normale.
  Battere OMEGA lo sblocca nell'allenamento e sblocca anche il jukebox.
- **JUKEBOX** (PC, web, Deck, MiSTer e C64): si sblocca battendo OMEGA o scrivendo BAS come
  iniziali in classifica. Suona i temi dei sette avversari, il finale e OMEGA, con tre
  oscilloscopi, uno per voce del SID. Sul MiSTer è una voce dell'OSD che compare solo a jukebox
  sbloccato; sul C64 le onde si ricostruiscono da quello che il player scrive nel SID.
- **Logo nel menu di NEXT** (PC, web e Deck): il logo PADD al posto della scritta MAIN MENU.

### Modificato
- **MiSTer, nuova struttura video**: le schermate (attract, presentazioni, scelte, HOW TO PLAY,
  classifica, finale e scritte in partita) le disegna un motore a oggetti in hardware, riempito
  ogni frame dal firmware RISC-V, al posto dei renderer dedicati; il campo di gioco resta in
  hardware. Il core usa meno logica (23.959 ALM, 57%, prima 31.500; 50 DSP invece di 104) e più
  memoria (412 blocchi su 553). Fuori dalla partita, un gettone o un comando che arriva nelle
  ultime righe del frame si vede un frame dopo.
- MiSTer: nella sfilata del finale c'è il timbro inclinato DEFEATED, come su PC e C64, al posto del
  K.O. *Opponent* nell'OSD ha il valore *Secret*: a OMEGA sbloccato fa giocare contro di lui,
  altrimenti non cambia niente. Una classifica con un posto ALL+ non si legge con i core fino alla
  4.3.0.
- C64: le voci digitalizzate seguono il VOLUME del menu (a 0% tacciono). Il moltiplicatore dei
  punti della scalata sta accanto al punteggio invece che sopra.

### Corretto
- C64: con la CURVE la coda della palla riparte al colpo e segue la curva nuova.
- C64: nel conto alla rovescia di NEXT la racchetta poteva mostrare per un frame l'immagine
  sbagliata (per esempio la TWIST inclinata al posto dell'ARCADE).

## [4.3.0] - 2026-11-15

### Aggiunto
- **MiSTer con update_all**: il core si installa e si aggiorna da solo con update_all (o downloader),
  aggiungendo due righe a `downloader.ini` (vedi il README del MiSTer).

### Modificato
- **Font arcade per tutte le scritte** (PC, web, Deck e MiSTer): Press Start 2P al posto di Munro,
  in pixel interi e senza sfumature. Il font del punteggio non cambia. Tutto è a grandezza normale
  (8 pixel del campo), tranne GAME OVER, YOU WIN e PERFECT, che sono al doppio; anche il nome
  dell'avversario, HERE COMES / A NEW CHALLENGER!, HIGH SCORES, P1/P2 WINS e CPU WINS sono più
  piccoli di prima. Le disposizioni sono state rifatte perché nessuna scritta sia tagliata, si
  sovrapponga o esca dal campo, anche nel campo largo, nella modalità da tavolo e nei titoli di coda.
- **Titoli disegnati** (PC, web, Deck, MiSTer e C64): i nomi dei 7 avversari nelle presentazioni,
  HERE COMES A NEW CHALLENGER! e PERFECT sono grafiche a pixel invece del font, ognuna con il suo
  stile: ARCADE a due toni, TITAN fra due travi, HAMMER pesante, TWIST sull'onda, BLASTER e RUSH in
  corsivo con le scie, GUARDIAN fatto di mattoni, la targa rossa del nuovo sfidante, PERFECT
  cromato. Le entrate degli avversari e il timbro di PERFECT restano; sul C64 le grafiche sono
  semplificate (un colore per cella) e si caricano dalla cartuccia solo quando servono.
- **C64**: le scritte usano il font della ROM dei caratteri della macchina, letto all'avvio (la
  cartuccia non ne contiene una copia); anche le lettere grandi si costruiscono da lì.
- **Classifica a 8 righe** con colonne più distanziate e "LV7" al posto di "L7"; si salvano sempre
  10 posti, e chi entra al 9° o 10° si vede nell'ultima riga con il suo numero.
- Titoli di coda: "PRESS START 2P FONT  CODEMAN38" al posto della riga di Munro (sul C64 la riga
  è tolta). Munro resta solo nella versione Python.
- Pacchetti: accanto al gioco c'è `OFL-PressStart2P.txt` al posto di `OFL-Munro.txt`; quello del
  C64 non ha più testi di font.
- MiSTer: un po' meno logica occupata (30.905 ALM, 74%, prima 31.532); le grafiche dei titoli
  stanno in 12 blocchi di memoria. Nella modalità da tavolo PERFECT non ha più il timbro: copriva
  il punteggio. In NEXT i punti della scalata stanno in fondo al campo e sono grigi, per non
  distrarre; la scritta del bonus passa in alto, sotto i punteggi, come sul PC. La cifra del
  continue usa il font dei punteggi, grande, come sul PC e sul C64.
  Le scritte ruotate sono più vicine a chi legge.
- Le presentazioni degli avversari sul C64 mostrano per intero motto, bonus e FIRST TO prima di
  finire (prima alcune si interrompevano).
- Comandi touch nella scelta dei bonus: "TAP BONUS = USE".

## [4.2.0] - 2026-11-14

### Aggiunto
- **NEXT diventa la modalità arcade, come in un picchiaduro** (PC, web, Deck, MiSTer e C64): da
  soli si sale la scalata contro i 7 avversari (quella che era la CHALLENGE), e un secondo
  giocatore entra quando vuole a sfidare chi gioca; per giocare in due fin dall'inizio basta entrare
  nella presentazione del primo livello. Non c'è più la partita NEXT a due "libera".
- **WINS**: le sfide vinte di fila dal campione si contano. "n WINS" compare a fine sfida dalla
  parte di chi ha vinto e nelle presentazioni dalla sua parte; chi batte il campione riparte da 1.
- **Allenamento**: arrivati al finale della scalata, in NEXT si sblocca la voce OPPONENT (sul
  MiSTer *Opponent* nell'OSD): una partita sola contro l'avversario scelto, con la sua racchetta, i
  suoi bonus e la sua CPU, senza punti, classifica, continue né sfidanti. Lo sblocco si salva (PC e
  web nella configurazione, MiSTer nel file della classifica, C64 nella flash) e le classifiche già
  salvate restano valide.

### Modificato
- Menu: GAME TYPE è CLASSIC, EVO o NEXT; PLAYERS c'è solo in CLASSIC (TWO, VS CPU, ONE) ed EVO
  (TWO, VS CPU). Una configurazione salvata con CHALLENGE parte in NEXT. Sul MiSTer *Game type* è
  NEXT, EVO o Classic, su bit nuovi dell'OSD (un CFG vecchio parte in NEXT), e *Players* si nasconde
  in NEXT.
- La classifica si chiama HIGH SCORES, e la demo dell'attract della scalata NEXT.
- C64: niente più demo CPU contro CPU nell'attract (titolo, classifica, strisce); lo spazio è
  servito per WINS e allenamento.

## [4.1.1] - 2026-11-14

### Modificato
- **In NEXT da soli si gioca solo la CHALLENGE** (tutte le versioni tranne Python, che non ha
  NEXT): niente più NEXT VS CPU. PLAYERS propone solo le scelte del tipo di gioco (CLASSIC: TWO,
  VS CPU, ONE; EVO: TWO, VS CPU; NEXT: TWO, CHALLENGE) e non cambia più GAME TYPE da solo; prima
  ONE passava a CLASSIC e CHALLENGE a NEXT. Una configurazione salvata con NEXT VS CPU parte in
  CHALLENGE. Sul MiSTer NEXT è sempre in due, da soli c'è *Game type: Challenge*.
- MiSTer, finale della CHALLENGE: nella sfilata degli avversari un K.O. rosso sulla racchetta, che
  si spegne, al posto del timbro inclinato DEFEATED. A 320x240 il timbro era più largo delle
  colonne, si sovrapponeva a quelli vicini e a 1 bit la scritta non si leggeva.
- Difficoltà NORMAL un po' più dura nelle partite contro la CPU (tutte le versioni tranne Python):
  la CPU sbaglia apposta meno palle, reagisce prima e usa più spesso scatto e bonus. Con gli umani
  simulati di `paddws-trace` un giocatore medio vince il 56% dei punti in EVO e il 47% in NEXT,
  contro il 64% e il 54% di prima; HARD resta più dura.
- **CHALLENGE: la difficoltà del menu cambia anche la bravura degli avversari** (PC, web, MiSTer e
  C64), non più solo la velocità della palla: a HARD ogni avversario gioca come quello dopo di
  lui, a EXPERT come quello due posti dopo, a EASY come quello prima. Per il GUARDIAN ci sono due
  livelli nuovi oltre il boss, e a NORMAL è un po' più duro di prima. Con gli umani simulati un
  giocatore esperto finisce la scala senza perdere un livello circa 37 volte su 100 a NORMAL, 22 a
  HARD e 7 a EXPERT (prima circa 39 sia a NORMAL sia a HARD).
- **Classifica animata** della CHALLENGE (PC, web e MiSTer): una palla scende rimbalzando fra i
  bordi e accende le righe che tocca; i punti di ogni riga contano da zero mentre si accende (sul
  MiSTer le cifre girano e si fermano una alla volta); poi due racchette gialle affiancano il posto
  appena inserito e un riflesso lo attraversa. Sul C64 come sul MiSTer, con le cifre che girano.
- GAME OVER: dopo la chiusura da televisore lo schermo resta nero per due secondi, prima di passare
  oltre (PC, web, MiSTer e C64).
- Scelta della racchetta: confermata, se ne sente il nome sopra la musica, che non si ferma (PC,
  web e MiSTer; non sul C64).
- CHALLENGE: la sfida tra due giocatori suona il tema di un avversario a caso (PC, web, MiSTer e
  C64).
- Scelta della racchetta al tocco (web e Deck): un tocco sulla riga la mostra e la conferma è un
  pulsante OK in cima alla colonna, come nella scelta dei bonus (prima: un secondo tocco sulla riga).
- PERFECT si stampa più lentamente: ogni grandezza del timbro dura qualche frame invece di uno.
- MiSTer: il core occupa il 72% della FPGA invece del 78% (stesse immagini, pixel per pixel), con
  più margine sui tempi.
- Mosse speciali: l'urlo con il nome della mossa ("STRAIGHT SHOT!", "RISING STRIKE!") parte al colpo,
  insieme al tiro e alla scritta, non più quando la mossa viene armata.
- CHALLENGE, continue: accanto al numero una pallina rimbalza e tocca terra a ogni secondo, gialla
  negli ultimi tre; Start vale già con il 9, dopo un quarto di secondo invece di un
  secondo. Il GAME OVER del continue scaduto si scrive con il cursore e si chiude come un televisore,
  come quello a fine partita.
- MiSTer: la scritta del bonus e della mossa in basso è più piccola (scala 1) e passa sotto le
  racchette; anche su PC le racchette stanno sopra le scritte.
- NEXT: prima si sceglie la racchetta, poi i bonus (anche lo sfidante della CHALLENGE).
- **Reti degli avversari**: nella CHALLENGE contro la CPU ogni avversario ha la sua rete: quadratini
  come capsule (ARCADE), trattini inclinati che si piegano verso la palla (TWIST), rete doppia che
  vibra ai colpi dell'HAMMER, trattini lunghi (TITAN), due file di puntini (BLASTER), trattini che
  scorrono (RUSH), mattoni e angoli del campo gialli (GUARDIAN). Nelle sfide fra due giocatori e
  nelle altre modalità resta la rete di sempre. Sul C64 a caratteri: la rete del TWIST si inclina
  tutta insieme e il GUARDIAN non ha gli angoli gialli (lì c'è il punteggio).
- **Scritte animate**, su tutte le versioni tranne Python:
  - la scritta del bonus attivato ("P1 SMASH!") si accende e si spegne come un vecchio televisore:
    una riga bianca che si allarga e si apre in altezza, alla fine il contrario fino al puntino;
  - mosse speciali: quando la mossa parte, sotto le lettere del suo nome si disegnano dei trattini
    (due righe con la MAX) dal lato di chi l'ha fatta, che diventano gialli mentre la palla arriva
    verso di lui; al colpo per un attimo blocchi bianchi al posto delle lettere, poi la scritta;
  - GAME OVER: la mezzeria si spegne dall'alto, palla e racchette se ne vanno, GAME OVER e chi ha
    vinto si scrivono con un cursore e alla fine lo schermo si chiude come un televisore;
  - PERFECT si stampa enorme, il riquadro trema e poi un riflesso giallo attraversa le lettere;
  - YOU WIN: la palla parte dalla racchetta del giocatore e salta da una lettera all'altra,
    accendendole; CPU WINS (livello perso della CHALLENGE) si scrive con il cursore.

  Sul C64 a celle di carattere: il televisore si accende con una riga che si allarga, poi i blocchi
  e il testo; PERFECT è un riquadro di blocchi che si stringe, trema e lascia passare il riflesso;
  l'urlo della mossa non c'è (il C64 non ha le voci di partita).
- **Presentazioni della CHALLENGE**: sopra il livello una scala di sette trattini (i livelli battuti
  in bianco, quello in corso in giallo) e ogni avversario entra a modo suo: l'ARCADE prende al volo
  una raffica di capsule, il TWIST corre inclinandosi e il suo nome oscilla, l'HAMMER ribatte la
  palla fortissimo e il nome cade come un peso, il TITAN cresce lento dal pavimento, il BLASTER
  accende il nome a colpi e colpisce al volo i bonus, il RUSH entra con uno scatto lunghissimo, il
  GUARDIAN si costruisce il muro e rimanda una palla. Sul C64 le stesse entrate, più semplici: il
  TITAN sale dal pavimento invece di crescere, le racchette non si inclinano, niente polvere.
- Release in due tempi: `build_onforge.bat` mette i pacchetti in `dist\` senza pubblicarli e, dopo
  le prove, `build_onforge.bat -PublishOnly` pubblica quelli senza ricostruirli.

### Corretto
- NEXT e CHALLENGE (PC, web, MiSTer e C64): lo scatto in avanti, e il ritorno a casa,
  non prendevano le capsule che stavano nel tratto saltato. La racchetta salta in un tick e la
  capsula restava dietro, o la racchetta le passava sopra a schermo senza prenderla. Ora, nel tick
  dello scatto, la racchetta tocca tutto il tratto fra casa e la posizione avanzata.
- MiSTer: il timbro di PERFECT non si vedeva (durava due frame, sotto il lampo del punto).
- C64 (4.1.1-beta.4): nella CHALLENGE, se la presentazione arrivava in fondo, il livello si giocava
  con le tabelle delle moltiplicazioni ancora coperte dall'entrata dell'avversario. Rimbalzi
  sbagliati, la CPU che mancava molti colpi, salti del TELEPORT strani.
- C64 (4.1.1-beta.4): dopo una partita NEXT o CHALLENGE la chiusura del GAME OVER, il pavimento della
  pallina del continue e le righe delle scritte animate mostravano pezzi della capsula del BULLET,
  che prendeva in prestito proprio quei caratteri; dopo la CHALLENGE il puntino finale della
  chiusura era un pezzo della rete dell'avversario.
- C64 (4.1.1-beta.4): alla prima scelta della racchetta dopo l'accensione a volte mancava
  l'anteprima della racchetta di P1.
- Web: con il campo largo (nel browser fino a 2,2:1) le schermate della CHALLENGE finivano con le
  ultime righe sotto il bordo e sopra il punteggio; ora la loro scala non supera l'altezza.
- C64: la scritta della mossa speciale non compariva quando la mossa si armava e partiva nello
  stesso tick (con la racchetta avanti): ora parte dal colpo, come sul PC.
- C64: nella HOW TO PLAY le palline dei joystick non erano tonde e le frecce si mangiavano un pezzo
  del joystick dopo (troppi colori nella stessa cella 8x8 della bitmap). Joystick, frecce e
  pulsante sono ridisegnati sulla griglia delle celle, e il generatore controlla che nessuna
  cella perda pixel.
- Rust, con il campo largo (nel browser fino a 2,2:1): nella presentazione dell'avversario
  "FIRST TO" finiva sopra il punteggio, e nelle altre schermate della CHALLENGE le ultime righe
  scendevano verso il bordo. Ora queste schermate restano dentro l'altezza del campo.

## [4.1.0] - 2026-11-10

### Aggiunto
- Sviluppo: **`create_forge.bat`** crea da zero la VM forge in VMware Workstation, senza domande.
  Scarica l'immagine cloud di Debian 13, la configura con cloud-init (utente con la chiave ssh del
  PC, `sudo` senza password), lancia `tools/forge/setup.sh` e alla fine aggiunge forge a
  `~/.ssh/config` e scrive `forge.local.psd1`. `tools/forge/deck-cache.sh` (o `--deck`, o
  `forge-deck` sulla VM) prepara la cache per l'immagine della SD del Deck: Raspberry Pi OS Lite,
  kernel e Mesa. Guida di forge anche in inglese.
- Documentazione in inglese anche per il cabinato Raspberry Pi (`deploy/raspberry`) e per l'immagine
  della SD del Deck.
- **PERFECT** quando un giocatore vince senza che l'avversario faccia un punto, come il bonus
  PERFECT dei livelli della CHALLENGE, su tutte le versioni tranne Python. Contro la CPU la scritta
  PERFECT prende il posto di YOU WIN; in due va al posto di GAME OVER, sopra P1 WINS o P2 WINS (sul
  MiSTer, con le scritte ruotate verso i giocatori, solo dal lato di chi ha vinto). In tutti e due i
  casi lo urla una voce nuova, "PEEERFECT!" come nei picchiaduro (`assets/sounds/voice/perfect.*`).
  Non vale quando vince la CPU. Sul C64 la scelta fra YOU WIN e PERFECT è passata nella cartuccia,
  come la classifica e il finale, e la scritta usa per il GAME OVER i caratteri di INSERT COIN e
  PRESS START: nel programma i byte liberi passano da 7 a 88.

### Modificato
- PC, Raspberry e web: **effetti e voci li suona il SID Rust** come il MiSTer, al posto dei WAV
  (tolti da `assets/sounds/sid` e `assets/sounds/voice`; `tools/gen_voices.py` non li scrive più e
  `render.ps1` vuole sempre la cartella). Gli effetti vanno sulla voce 3 del SID: uno per frame,
  scelto con le priorità del MiSTer, e quello nuovo interrompe quello in corso; nel bullet time
  rallentano con le regole del MiSTer, e al match point restano a 50 Hz mentre la canzone accelera.
  Il nome dell'avversario nella presentazione della CHALLENGE usa il trucco del volume (`$D418`):
  intanto il jingle tace, gli effetti aspettano, e la voce si ferma se la presentazione finisce
  prima. Le urla delle mosse, READY, GO, YOU WIN e PERFECT si sommano all'uscita del SID. Voci ed
  effetti seguono EFFECTS VOLUME; le voci hanno il livello del MiSTer, più basso di prima (il nome
  circa 12 dB, le voci di partita circa 5 dB). Il SID Rust ha ora il bit di test, un guadagno per
  voce e il passo degli effetti separato da quello della canzone; `paddws-sid compare fx:EFFETTO` e
  `voice:NOME` confrontano effetti e voci con le registrazioni del core simulato.
- NEXT: la palla e la sua scia passano **sopra** le scritte del bonus e delle mosse speciali, invece
  di finirci sotto (sul C64 era già così: la palla è uno sprite). Sul PC la palla si ridisegna solo
  quando tocca una scritta, così nel bullet time resta sfocata con il campo.
- Documentazione: le guide sono in `docs/it/` e `docs/en/`, ognuna con il suo PDF sull'angolo della
  palla, ora collegato dal README; schermate, icone e bandiere restano in comune in `docs/`.
- `build_onforge.bat`: se forge non risponde perché il DHCP di VMware le ha dato un altro indirizzo,
  lo chiede a VMware e va avanti con quello; se forge è già accesa non prova più ad accenderla.

### Corretto
- PC, Raspberry e web: il salto del **TELEPORT** suonava spesso il boost due volte, una sopra
  l'altra (con il bonus attivato nello stesso tick o pochi tick prima), e sembrava un suono
  rallentato o con l'eco. Ora, con gli effetti sul SID, suona una volta sola come sul MiSTer.
- C64: gli eventi di NEXT e dei tipi di racchetta suonano come sul MiSTer: capsula e barriera del
  GUARDIAN il muro, sparo del BLASTER il colpo, bonus attivato e TELEPORT il boost, SUPER il punto.
  Prima restavano muti.
- MiSTer: la classifica di CHALLENGE ha l'elenco centrato sullo schermo come il titolo; era spostato
  di 14 pixel a sinistra.

## [4.0.1] - 2026-11-08

### Aggiunto
- **`check_ongithub.bat`**: i controlli prima di un push con le GitHub Action, per chi non ha la
  macchina forge. I file come sono ora, anche non committati, vanno in un commit temporaneo su un
  ramo `check/...`; partono Rust, Python, C64 e MiSTer (sintesi compresa, `-NoSynth` per saltarla) e
  lo script le segue fino alla fine, poi cancella il ramo. Sui rami le Action non pubblicano nulla.

### Corretto
- PC, Raspberry e web: alla fine della partita, al posto di YOU WIN e del GAME OVER, lo schermo
  restava bianco per tutti i 3 secondi della schermata: il lampo del punto decisivo non si spegneva
  più, perché a partita finita il suo tempo non scendeva.
- Web, con MOUSE SPINNER acceso: dopo Esc (che libera il mouse) il gioco chiedeva di nuovo di
  catturarlo a ogni frame; il browser rifiutava tutte le richieste, mostrava una raffica di errori e
  alla fine le bloccava. Ora il mouse si cattura una volta all'avvio e poi solo con un clic sulla
  pagina, e non si chiede più di liberarlo a ogni frame quando l'opzione è spenta.

## [4.0.0] - 2026-11-08

### Aggiunto
- NEXT, mosse speciali: **animazione della racchetta** al colpo della mossa. La racchetta rincula verso
  il fondo e torna, lampeggia in giallo e lancia un'onda d'urto davanti a sé: due righe per STRAIGHT
  SHOT, un gallone a 45 gradi per RISING STRIKE (che non dice da che parte s'impennerà). Con la MAX
  il rinculo è più ampio, il lampo va a scatti giallo e bianco, dietro restano due immagini della
  racchetta e lo schermo trema un istante (solo PC). Sul C64 rinculo e lampo (due con la MAX).
- Raspberry Pi: l'eseguibile **`paddws-X.Y.Z-linux-armv7.tar.gz`** per Raspberry Pi OS a 32 bit, che serve
  al Pi 2 v1.1 (processore solo a 32 bit) e a chi usa un Pi 3 o 4 con il sistema a 32 bit. Lo
  costruisce forge come l'aarch64, in compilazione incrociata (`arm-linux-gnueabihf`, glibc al massimo
  2.36); i controlli fanno anche clippy per `armv7-unknown-linux-gnueabihf`.
- **`hardware/deck`**: il Deck, una console da tavolo stampata in 3D per il Raspberry Pi con il display
  ufficiale da 7", due encoder ottici e i pulsanti DASH, SELECT e USE: modello SolidCraft (`deck.sc`),
  STEP, progetto per Bambu Studio con i 6 piatti (`deck-bambu-studio.3mf`), pezzi separati e istruzioni di montaggio.
  Il piano si stampa a faccia in giù (il sopra prende la texture della piastra), con la battuta del vetro
  in una cornice incollata da sotto e i tubi degli inserti sotto il piano.
- **Immagine della SD del Deck** (`paddws-X.Y.Z-deck-pi2.img.xz`, `deploy/raspberry/deck`): Raspberry
  Pi OS Lite a 32 bit ridotto per il Pi 2 con il display da 7", che parte dritto nel gioco in circa 8
  secondi dall'accensione, senza scritte né cursori, e sopporta la corrente tolta in qualsiasi momento
  (sistema in sola lettura con un overlay in RAM, configurazione e classifiche in una partizione
  piccola scritta subito). Il gioco gira nativo Wayland sotto cage e parte prima di systemd, con un
  kernel su misura e un Mesa senza LLVM. WiFi (chiavetta USB) e chiavi ssh da `secret\wifi.txt` e
  `secret\ssh.txt` nella partizione di boot; `write-sd.ps1` scrive e verifica la SD da Windows.
- PC, Raspberry e web: la voce **ZOOM** del menu (`game.zoom`, 100% di default, poi 125, 150, 175 e
  200%) ingrandisce lo spessore della pallina (anche col boost) e delle racchette, per gli schermi
  piccoli come il 7" del Deck, dove a 100% la pallina è di 2 mm. Vale anche per gli urti; l'altezza
  delle racchette, il campo e le velocità restano gli stessi. Si vede subito nelle demo dell'attract,
  la partita lasciata per il menu tiene il suo. Nell'immagine del Deck parte al 125%. MiSTer e
  C64 restano come sono.
- PC, Raspberry e web: le voci **MUSIC VOLUME** ed **EFFECTS VOLUME** del menu, da 0% a 100% a
  passi del 10% (`game.music_volume`, `game.effects_volume`, 100 di default), al posto di MUSIC:
  ON/OFF. Destra e sinistra alzano e abbassano fermandosi agli estremi, la conferma (Invio, tocco,
  click, encoder) alza e dopo il 100% torna a 0%. Il guadagno è il quadrato del valore (50% = un
  quarto), così i passi si sentono simili. La musica cambia volume subito, anche a metà canzone, e
  a 0% non suona; EFFECTS VOLUME vale anche per le voci "da SID" e fa sentire un colpo al volume
  nuovo. Un `game.music: false` di prima (o le chiavi ancora più vecchie che spegnevano la musica)
  diventa `music_volume: 0` e sparisce dal file.
- MiSTer: le opzioni OSD **Music volume** ed **Effects volume** (bit 31:28 e 35:32), da 100%, il
  default, a 0% a passi del 10%, al posto di *Music: On/Off* (bit 26, ora libero). Ogni voce del SID
  ha un guadagno (`vol_gain` in `rtl/pong_sid.v`, 64 = 1, il quadrato del volume come nel gioco
  Rust) che scala il suo inviluppo in `rtl/sid/sid_voice.sv` (moltiplicazione 8×7 in logica: i DSP
  sono tutti usati), senza toccare il DC delle voci né il $D418, quindi senza colpi. Voci 1 e 2
  della musica, voce 3 degli effetti mentre ne suona uno; la voce digitalizzata (voci 2 e 3) e le
  voci di partita seguono gli effetti. A 0% la musica non parte proprio. Al 100% tutto è come
  prima: gli effetti WAV registrati da `mister/sim/sid/render.ps1` restano identici.
- C64: la voce **VOLUME** del menu, da 0% a 100% a passi del 10% (100% all'accensione), per
  musica ed effetti insieme: il SID ha un solo volume. I passi vanno sui livelli di `$D418` (0, 1,
  2, 3, 4, 5, 7, 8, 10, 12, 15, più fitti in basso); il volume vale subito, anche a metà canzone, e
  il player lo mette anche nelle scritture di `$D418` degli strumenti nel filtro (`sid_set_vol`),
  quindi al 100% le scritture restano quelle del player Verilog. Dopo una voce digitalizzata il
  SID torna al volume del menu (`VOICE_VOL` = $FFF3) invece che a 15; le voci stesse, che usano
  `$D418` per i campioni, restano al loro livello. `paddws-c64 ui` prova passi, testo e `$D418`.
- Web, **schermo intero sui dispositivi touch** (`rust/web/fullscreen.js`): il primo tocco porta
  la pagina a schermo intero (il browser lo concede solo dentro un gesto) e su Android blocca
  l'orientamento in orizzontale; quel tocco non arriva al gioco. Se si esce, il tocco dopo ci
  rientra. Lo schermo resta acceso (Screen Wake Lock, in https). La voce FULLSCREEN del menu
  mostra lo stato vero della pagina e lo cambia; con OFF il tocco non lo richiede più. Su iPhone
  Safari non lo concede: resta "Aggiungi a Home". Con mouse e tastiera non cambia niente.
- Touch, **dove si mette in pausa**: un simbolo ❚❚ in cima alla linea centrale, appena visibile
  in partita, e durante il conto alla rovescia la scritta TAP TO / PAUSE sotto di lui (solo PAUSE
  nei campi 4:3 con i punteggi girati, dove TAP TO non ci sta). La zona sensibile scende un po'
  per contenerla (fino a 72 righe su 480).
- **RESUME** nel menu: dalla partita, MENU in pausa (touch o B del gamepad), Esc o il click
  dell'encoder lasciano la partita da parte invece di buttarla; RESUME, già al centro, la
  riprende in pausa (in CHALLENGE con livello e punti). PLAY, Esc verso l'attract o un cambio di
  GAME TYPE, PLAYERS, DIFFICULTY o SUPER MOVES la scartano.
- Touch, CHALLENGE: **lo sfidante entra anche in partita**, tenendo il dito per un secondo dietro
  la racchetta della CPU, tra lei e il bordo (anche nella fascia nera fuori dal campo), dove c'è
  la scritta P2 HOLD HERE in verticale; quel dito non muove la racchetta di P1.
- GAME TYPE e PLAYERS del menu si salvano con le altre preferenze (`game.game_type`,
  `game.players`; nel browser nel localStorage) e tornano all'accensione, anche per la demo.
- Web, **menu con il mouse**: la rotella gira la ruota del menu, una voce per scatto (al più
  una ogni 60 ms, così un trackpad non la fa correre), e il click usa sempre la voce attiva, in
  qualunque punto dello schermo; vale anche con MOUSE SPINNER acceso. Il tocco resta com'era.
- C64: la schermata **HOW TO PLAY** delle mosse speciali, come su PC e MiSTer: con SUPER MOVES:
  ON dopo la scelta della racchetta (joystick; non con i paddle né per lo sfidante), una bitmap
  hires dalla cartuccia (banchi 24-25, `gen/howto.bin` da `tools/gen_c64_assets.py`) con le due
  mosse, i passi del joystick, il tiro, la barra e i comandi; 8 s, il fuoco la salta.
- PC, Raspberry e web: il **finale della CHALLENGE** (`rust/game/src/ending_ui.rs`), quando si
  batte l'ultimo avversario, al posto della schermata CHAMPION: CONGRATULATIONS! e la voce
  "YOU WIN!", la sfilata dei sette avversari (racchette vere e nome, uno al secondo) con il timbro
  rosso DEFEATED, il punteggio finale (SCORE che sale, CHAMPION BONUS = premio di vittoria e di
  partita perfetta dell'ultimo livello, TOTAL), "YOU ARE THE PADD WS CHAMPION" con sei tipi di
  fuochi d'artificio (anello, salice, palma, crisantemo, crepitio, cometa che si divide, con il
  razzo e la gravità), i titoli di coda e THE END; poi le iniziali. Circa 57 s, Start lo salta.
  Solo bianco, giallo e rosso: le scintille si diradano invece di scurirsi. Musica: la canzone
  ENDING della ROM del SID se c'è, altrimenti CHAMPION; le canzoni si cercano ora per nome nel
  `sid_music.vh`. Una scena per parte nel giro delle schermate (`9_ending_*`).
- La canzone **ENDING** del finale nella ROM del SID (`tools/gen_sid_music.py`): techno melodica
  in fa diesis minore a 125 BPM, circa un minuto, con un motivo ipnotico a sedicesimi nel filtro
  che si apre piano, una pausa con il wobble sul basso profondo e il drop a metà. Strumenti nuovi
  14 (basso senza filtro) e 15 (motivo nel filtro). Sta dopo i temi, come le mosse speciali: i
  numeri dei temi non cambiano e nel C64 resta fuori da `sid_music.bin`. La ROM è a 4093 byte su
  4096.
- PC, Raspberry e web: la voce **"YOU WIN!"** quando si vince una partita contro la CPU (Classic,
  EVO, NEXT e livelli della CHALLENGE), con la scritta del GAME OVER.
- MiSTer: il **finale della CHALLENGE** (`mister/rtl/ending_render.v`, modo `M_ENDING`) come su PC,
  al posto della schermata CHAMPION e prima delle iniziali: CONGRATULATIONS! e YOU WIN!, la sfilata
  dei sette avversari (racchette con i segni del tipo e nome, disegnate da `next_render.v`) con il
  timbro DEFEATED e i colpi di muro e racchetta, SCORE che sale, CHAMPION BONUS e TOTAL, YOU ARE THE
  PADD WS CHAMPION con i sei tipi di fuochi d'artificio, i titoli di coda e THE END; circa 57 s,
  Start lo salta. Solo bianco, giallo e rosso. Grafica da `tools/gen_ending_assets.py`: scritte in
  Munro su righe di bitmap con una mappa delle righe (i titoli scorrono nella mappa), i punti dei
  fuochi già calcolati per ogni frame a 15 Hz e disegnati in un framebuffer 160x120 a due pagine;
  nessuna divisione in HDL. Musica: la canzone ENDING del SID (la 14), spenta con *Music: Off*.
  Simulatore dei frame: scenario `ending`.
- MiSTer: la voce **"YOU WIN!"** con il GAME OVER di ogni partita vinta contro la CPU (Classic, EVO,
  NEXT e livelli della CHALLENGE) e all'inizio del finale, dalla ROM delle voci di partita
  (`tools/gen_voices.py --mister`: 12 voci, 17.086 byte, indirizzi a 15 bit in `pong_sid.v`).
- PC, Raspberry e web: **gamepad e stick arcade** (`rust/game/src/gamepad.rs`), con
  [gilrs](https://crates.io/crates/gilrs) su Windows, Linux e Raspberry Pi e la Gamepad API del
  browser nel web (`rust/web/gamepad.js`). Due gamepad = due giocatori (il primo a sinistra, il
  secondo a destra; con un gamepad solo e un solo giocatore è suo, da qualunque lato); i tasti
  restano. Levetta o croce muovono la racchetta (doppio tocco = rapido), **A** scatto, **B**
  seleziona e **C** (X o Y) usa il bonus, come nella HOW TO PLAY; **Start** pausa e Start,
  **Select** gettone. La levetta analogica diventa una direzione a 8 vie con zona morta del 35%;
  croce, "cappello" e assi digitali degli stick arcade e delle schede encoder vanno bene così, e
  i pulsanti senza mappatura SDL valgono per numero (1 A, 2 B, 3 C, 9 Select, 10 Start). Mosse
  speciali con le mezzelune del MiSTer (↓ ↘ → + A, → ↓ ↘ + A, `gesture::Stick`, stessi tempi), e
  la HOW TO PLAY mostra i comandi del joystick quando l'ultimo comando usato è un gamepad. Nei
  menu, nelle scelte, nelle iniziali e nelle schermate della CHALLENGE i gamepad valgono come i
  tasti del loro giocatore (`rust/game/src/input.rs`, una mappa per scena), con le direzioni
  tenute che si ripetono: A conferma, B torna indietro; in pausa A riprende e B torna al menu;
  lo Start del gamepad del lato libero fa entrare un nuovo sfidante. Su Linux serve `libudev`
  (`libudev-dev` per compilare: CI e immagine di forge aggiornate).
- Web: le **preferenze del menu** e la classifica della CHALLENGE restano nel `localStorage`
  (`rust/web/storage.js`): lo stesso JSON di `padd_config.json` e `padd_scores.json`, con il nome
  del file come chiave, letto all'avvio e scritto con le stesse chiavi di `save_preferences`.
- C64: il **finale della CHALLENGE** (`c64/src/ending.s`) come su PC, al posto della schermata
  CHAMPION e prima delle iniziali: CONGRATULATIONS! e YOU WIN! con la voce del SID, la sfilata dei
  sette avversari (le racchette vere negli sprite, una al secondo, con il nome) e il timbro rosso
  DEFEATED, SCORE che sale, CHAMPION BONUS e TOTAL, YOU ARE THE PADD WS CHAMPION con i fuochi
  d'artificio (razzi negli sprite che salgono rallentando, sei tipi di scoppio con la gravità:
  anello, salice, palma, crisantemo, crepitio, croce che si divide, a 16,7 passi al secondo in
  caratteri multicolore su due schermi), i titoli di coda a sezioni con lo scorrimento fine e THE
  END; circa 57 s, Start lo salta. Solo bianco, giallo e rosso sul nero (le scintille si diradano),
  bordo nero come nelle altre schermate. Musica: la canzone ENDING della ROM del SID
  (`gen/ending.bin`, canzone `SID_SONG_ENDING` del player). Quasi tutto sta nella cartuccia (banchi
  14-15, l'uscita `paddws.prg.end` di ld65) e gira nella bitmap dell'attract e al posto del set di
  caratteri, che il finale rimette; nel programma, con YOU WIN, 32 byte in più. Nessun frame
  oltre i 16.800 cicli. `paddws-c64 frames` (e `paddws-c64 ending`, solo lui) gioca il finale da capo con
  i controlli di parti, colori e uscita; `ui` lo salta in quattro punti (prima di mezzo secondo no); `sid` confronta la canzone
  con il player Rust. Per le schermate: `.\c64\build.ps1 -Name autoend -Define ENDTEST`.
- C64: la voce **"YOU WIN!"** con il GAME OVER di ogni partita vinta contro la CPU (Classic, EVO,
  NEXT e livelli della CHALLENGE, non l'ultimo: la dice il finale), come su PC. Sta nel banco 13
  della cartuccia con il player delle voci (`tools/make_crt.py`), che il GAME OVER copia due pagine
  per frame; i campioni vanno dove ci sono le tabelle dei quadrati, che poi si rifanno.
- C64: opzione **BORDER** nel menu (BLACK o GRAY, GRAY all'accensione). Con GRAY il bordo è grigio
  scuro in partita e nella demo, così si vedono i limiti del campo, e segue la partita: bianco nel
  lampo del punto (come lo schermo), giallo con il SUPER o una mossa speciale MAX in volo, grigio
  pulsante nel bullet time, rosso lento al match point (lo stesso stato che accelera la musica).
  Con BLACK il bordo di sempre. Si scrive solo quando cambia, nel vblank.
- C64: nella classifica di CHALLENGE (attract e fine della scala) **barre di colore nel bordo**:
  due sfumature che scendono, un colore ogni due righe. Nel bordo in alto il raster si stabilizza
  al ciclo e i colori cambiano nel ritorno orizzontale; accanto allo schermo a metà riga, solo
  nelle righe pari (mai badline): nessun cambio a metà del bordo né "grey dot". La musica resta
  quella di sempre e il bordo torna nero prima della fine del frame.
- C64: le **mosse speciali** di NEXT e CHALLENGE (STRAIGHT SHOT e RISING STRIKE, normali e MAX),
  con la voce **SUPER MOVES** nel menu (spenta all'accensione), identiche al core Rust tick per
  tick: barra, costo, livelli, tiro dritto e più veloce, impennata alla soglia, CPU che le usa e
  che rifà il tempo di reazione all'impennata. Gesto del joystick come sul MiSTer (↓ ↘ → + fuoco,
  → ↓ ↘ + fuoco, con avanti verso l'avversario, tempi a 50 Hz): il fuoco che chiude il gesto usa la
  mossa solo se può partire, altrimenti il bonus selezionato. Con i paddle nessun gesto (il
  riconoscitore della manopola non ci sta). A schermo la barra accanto alle riserve (gialla per
  settore pieno), l'icona gialla della mossa armata accanto alla racchetta, la racchetta gialla con
  la MAX, la scritta "P1 MAX RISING STRIKE!", la palla gialla con la coda nel tiro e a lampi
  all'impennata; suoni MOVE e SPECIAL della ROM della musica (effetti 6 e 7 del player, tracce da
  `mister/rtl/gen/c64`). Il codice sta quasi tutto nella cartuccia e la scelta di NEXT lo copia
  nella RAM del secondo schermo (`$C400`), che in partita non serve; il programma arriva a
  `$BC9F` (le variabili salgono a `$BCA0`) e qualche routine sta da `$0284`. Il banco di prova
  `paddws-c64` gioca 8 partite NEXT con le mosse (CPU contro CPU e giocatori al joystick letti dal
  6502) contro il core, prova 18 gesti in `ui` e misura i frame con le mosse in `frames`.
- MiSTer, C64, PC, Raspberry e web: il **filtro del SID** nelle musiche. Comandi nuovi nelle
  tracce (`tools/gen_sid_music.py`): il taglio (`0xA0` + i 3 bit bassi, poi gli 8 alti) e la sua
  scivolata a ogni passo della canzone (`0xB0` e 16 bit con segno, in 1/32 di passo: il taglio è
  tenuto a 16 bit, senza saturazione, con i limiti controllati dal generatore); negli strumenti, nei
  byte 6 e 7 finora vuoti, il $D417 (risonanza e la voce, che mette il generatore) e il $D418 (modo,
  volume 15). Il filtro vale solo sulle voci 1 e 2: la voce 3, quella degli effetti, non ci passa
  mai. I tre player (`pong_sid.v`, il port Rust e `c64/src/sid.s`, scritture identiche:
  `c64/test/sid_reference.txt`, `rust/sid/tests/writes_*.txt`) riscrivono taglio, $D417 e $D418
  solo quando una nota di uno strumento nel filtro li cambia; a ogni canzone nuova $D418 = $0F e
  $D417 = 0 (una scrittura in più per canzone). Durante la voce della CHALLENGE il filtro è spento
  ($D417 = 0 all'inizio della voce, sul MiSTer e nel file voce del C64) e la prima nota nel filtro
  dopo la voce lo riscrive tutto. Le musiche: il basso di **HAMMER** nel passa-basso risonante, con
  un "reese" leggero (il taglio sale in quattro battute e torna giù in due) e il "wobble" nelle
  ultime due (il taglio riparte alto a ogni nota e si chiude); un'apertura della melodia nel
  **titolo**; un respiro della melodia di **TITAN**. Pensate per l'8580, provate anche con il 6581.
- SID Rust (`rust/sid`): il **filtro dell'8580**, port del modo 8580 di `sid_filter.sv` del MiSTer
  (state variable a 12 dB/ottava, taglio lineare di circa 6 Hz per passo, 1/Q = 2^((4 - res)/8),
  aritmetica intera), un passo ogni 2 cicli del SID e solo quando ci sono voci nel filtro.
- MiSTer, CHALLENGE: **musica dinamica** nel player del SID (`pong_sid.v`) con le regole del SID
  Rust: al match point la canzone avanza a 62,5 Hz (gli effetti restano a 50 Hz, con un divisore
  loro), nel bullet time un passo su due e un'ottava sotto, con le note in corso che cambiano
  ottava subito; insieme si sommano. Scritture ai registri identiche al player Rust nei casi match
  point, bullet time e insieme (`mister/sim/sid/writes.cpp fast|slow|both`), invariate nel caso
  normale (`c64/test/sid_reference.txt`). Le scivolate degli effetti rallentati scrivono ora prima
  il byte alto, come il player Rust.
- MiSTer, CHALLENGE: la **classifica si salva sulla SD**, nella NVRAM dei core arcade
  (`<nvram index="4" size="192"/>` nel `PaddWS.mra`, file `/media/fat/config/nvram/PaddWS.nvm`,
  `mister/rtl/ch_nvram.v`). Si salva con *Save settings* dell'OSD o, con la nuova opzione
  *Autosave scores* (accesa di default), all'apertura dell'OSD dopo un nuovo posto in classifica.
  Un file che manca, incompleto o guasto (intestazione, somma di controllo, campi, ordine dei
  punti) lascia la classifica iniziale. Provato nel simulatore dei frame con un `hps_io` finto
  (scenario `nvram`).
- MiSTer, CHALLENGE: nella **presentazione dell'avversario** la sua racchetta ha i segni del tipo
  come su PC (estremità gialle del TITAN, bande dell'HAMMER, TWIST inclinata, smussi, canne e
  caricatore del BLASTER, immagini dello scatto del RUSH, pezzo di muro del GUARDIAN) ed è rivolta
  verso il giocatore; prima era un rettangolo bianco. La disegna `next_render.v` con la logica
  dell'anteprima della scelta della racchetta. Lo scenario `challenge` del simulatore dei frame
  salva anche gli avversari di tutti i livelli (`ch_lvl*.ppm`).
- MiSTer: la logica di gioco e le CPU avversarie sono il **core Rust vero, eseguito da un
  processore RISC-V** (VexRiscv RV32IM a 60 MHz, licenza MIT) invece che una seconda versione in
  Verilog: libera la gran parte degli ALM e dei DSP del core. Firmware `rust/mister-fw` (crate
  `paddws-mister-fw`, no_std), immagine della BRAM da 64 KB in `mister/rtl/gen/pong_fw_b*.hex`
  (`tools/gen_mister_fw.py`, `--check` per l'impronta dei sorgenti), modulo
  `mister/rtl/pong_logic_rv.v` con le porte della logica in Verilog di prima, seconda uscita della
  PLL a 60 MHz. Verifiche: il firmware su un emulatore contro le 29 tracce (`paddws-fw-sim`, in
  `mister/sim/run.ps1` e `run.sh`), il modulo con Verilator contro le tracce
  (`mister/sim/rv/rv.ps1`; durante il passaggio anche porta per porta contro la logica di prima), i
  frame del core completo prima e dopo. La codifica delle parole di stato delle tracce è ora quella del firmware
  (`paddws_mister_fw::words`).
- NEXT, mosse speciali: chi le esegue **urla il nome della mossa** ("STRAIGHT SHOT!", "RISING
  STRIKE!", voce "da SID" a 4 bit, `tools/gen_voices.py`) e due effetti SID propri: una carica
  che sale all'attivazione e uno schiocco con discesa al colpo (`MOVE` e `SPECIAL` in
  `tools/gen_sid_music.py`, in fondo alla ROM; il C64 li prende da lì per le sue mosse speciali).
- CHALLENGE: la voce dice **"READY?"** all'inizio del conto alla rovescia e **"GO!"** al via.
- MiSTer: anche qui le **urla delle mosse speciali** e **"READY?" / "GO!"** della CHALLENGE, come
  campioni a 4 bit sommati all'uscita audio (SID o campioni originali) senza zittire musica ed
  effetti; ROM delle voci con 11 voci e indice a 4 bit (`tools/gen_voices.py --mister`).
- CHALLENGE: un **tema musicale per ogni avversario**, originale, durante la partita contro la CPU
  (non nella sfida con lo sfidante né nella demo), su PC, web, Raspberry, MiSTer e C64. Suona sulle
  voci 1 e 2 del SID, la 3 resta agli effetti (`tools/gen_sid_music.py`, canzoni 7-13). Si spegne
  con **MUSIC: ON/OFF** nel menu (`game.match_music`) o con l'OSD *Match music* del MiSTer. Sul C64
  il tema viaggia nel file voce dell'avversario e si copia a `$F800`: c'è con il `.d64` e la
  cartuccia, non con il solo `.prg`, e non si può spegnere.
- PC, Raspberry e web: le musiche le suona in tempo reale un **SID scritto in Rust** (crate
  `rust/sid`, `paddws-sid`, licenza MIT, niente reSID) invece delle registrazioni del core MiSTer
  simulato. Il player è il port di quello Verilog (`pong_sid.v`, senza la voce digitalizzata) e
  legge la stessa ROM (`mister/rtl/gen/sid_music.hex`): le scritture ai registri sono identiche
  frame per frame al riferimento `c64/test/sid_reference.txt` (`cargo test -p paddws-sid`). Il SID
  ha solo quello che usano le musiche: tre voci, triangolo, dente di sega, impulso a 12 bit, rumore
  (LFSR a 23 bit), ADSR con le tabelle dei tempi del chip e il contatore esponenziale, DAC
  dell'8580, niente filtro; clock a 1 MHz e media dei cicli su ogni campione d'uscita, come la
  registrazione. Contro le registrazioni (`paddws-sid compare`): livello entro 0,03 dB, RMS per
  frame da 20 ms entro 0,1 dB di media, spettro per ottave entro 0,6 dB fino a 8 kHz. CPU: circa 2,4 ms per
  secondo di musica su PC. Nativo: la sintesi gira nel mixer di quad-snd, copiata in
  `rust/vendor/quad-snd` con una sorgente continua (`set_stream`), sullo stesso dispositivo degli
  effetti; web: `rust/web/sid_audio.js`, uno ScriptProcessor nell'AudioContext degli effetti. Gli
  effetti restano WAV. Tolti gli OGG e `tools/encode_sid_songs.py` (e lewton dalle dipendenze): il
  wasm passa da circa 4,1 a 1,9 MB. Il tema di HAMMER ora gira senza salto (l'OGG durava 768 frame,
  che non sono un multiplo dei 536 del basso).
- CHALLENGE, tema della partita (PC, Raspberry e web): al **match point**, quando uno dei due è a
  un punto dalla vittoria, il tempo accelera di ×1,25 con le note alla stessa altezza e resta così
  fino alla fine della partita; nel **bullet time** la musica rallenta come un nastro a metà
  velocità, un'ottava sotto, e torna normale alla fine (anche nella rampa d'entrata è già a metà).
  Regole di tempo per il MiSTer e il C64 (`rust/sid/src/engine.rs` e `player.rs`):
  - normale: un passo del player ogni 20.000 cicli del SID a 1 MHz (50 Hz);
  - match point: un passo ogni 16.000 cicli (62,5 Hz). MiSTer: il divisore del frame del player
    conta fino a 319.999 invece di 399.999 (a 20 MHz). C64, con il player legato al frame da
    50 Hz: 5 passi ogni 4 frame, meglio con il passo in più a metà frame (stessa sequenza di
    scritture; il tempo regolare conta per le note da un frame della cassa);
  - rallentata: come `fx_slow` per gli effetti, i canali 0-2 della canzone sono serviti un passo
    su due (un `skip` che si alterna a ogni passo e si azzera all'entrata, così il primo passo si
    serve) e scrivono la frequenza dimezzata, prima il byte alto `freq >> 9` e poi il basso
    `freq >> 1`. A ogni cambio, entrata e uscita, al passo dopo (dopo la gestione della canzone
    nuova, prima dei canali) i canali attivi della canzone riscrivono la frequenza in corso,
    dimezzata o intera, con le regole di scrittura di sempre (la voce 3 tace se suona un effetto);
    non serve se la canzone è appena ripartita;
  - le due cose si sommano: nel bullet time al match point un passo su due di quelli da 62,5 Hz.
    La fase degli arpeggi avanza a ogni passo, come ora; gli effetti restano a 50 Hz con le loro
    regole (nel gioco Rust sono campioni WAV e non cambiano).
- CHALLENGE: nella presentazione di ogni livello una voce digitalizzata "da SID" annuncia il nome
  dell'avversario (PC, web, MiSTer e C64). Le voci sono sintetizzate con espeak-ng e ridotte a
  4 bit e 5 kHz (`tools/gen_voices.py`); MiSTer e C64 le suonano con il trucco del registro del
  volume del SID (`$D418`), con l'offset delle voci in test perché si sentano anche sull'8580, e
  il jingle tace durante la voce. Sul C64 la voce di turno si carica dal disco (`paddws.d64`, circa
  8 s con un 1541 senza fast loader); con il solo `paddws.prg` non c'è.
- C64: nuova versione su cartuccia **`paddws.crt`** (EasyFlash) nel pacchetto `-c64.zip`: tutto in
  un file, avvio immediato e voci dalla flash senza caricamenti. Sulla cartuccia la classifica di
  CHALLENGE resta finché il C64 è acceso.
- NEXT: nuovo bonus raro **BULLET** (bullet time) su PC, web, Raspberry, MiSTer e C64. Arriva solo dalle capsule, circa una su 16 (il SUPER resta
  una su 8): per 2 secondi tutto va a metà velocità, con rampe a 3/4 all'inizio e alla fine, tranne
  la racchetta di chi lo attiva. Rallentano la palla (anche CURVE e STEER), la racchetta
  avversaria (anche con l'encoder), le capsule e i colpi del BLASTER avversario; si rallenta il passo
  di ogni tick e non la velocità, così dopo tutto torna come prima. Non lo interrompe un colpo,
  finisce allo scadere o al punto; uno alla volta. La CPU lo tiene per le palle veloci che non
  prenderebbe. A schermo: il bianco diventa grigio tranne la racchetta di chi lo usa, bordata di
  giallo, la palla lascia una scia di immagini e i suoni scendono di un'ottava. Parametri
  `next.bullet_*`; `paddws-trace --bonus-stats` misura palle e punti salvati. Nelle tracce MiSTer
  i bonus della riserva sono ora codici a 4 bit (8 = vuoto).
- CHALLENGE: **HERE COMES A NEW CHALLENGER!**: un secondo giocatore entra e sfida chi sta giocando (Rust, MiSTer e C64).
  Durante la presentazione di un livello, la partita contro la CPU o il livello superato (tranne
  l'ultimo) un secondo giocatore entra con un credito (o in Free Play) premendo lo Start del lato
  libero: `2` o `1` sul PC, il click dell'encoder sul Raspberry, un dito tenuto 1 s nella metà
  libera sul web, lo Start del joystick sul MiSTer, il fuoco del joystick o il pulsante della
  paddle sul C64. Nelle presentazioni lo invita una scritta lampeggiante. Lo sfidante sceglie
  bonus e racchetta, poi sfida a 5 punti con il campione; il vincitore riprende il livello dal
  suo lato contro la CPU (che ora può giocare anche a sinistra), con un premio pari a quello del
  livello: il campione lo somma ai suoi punti, lo sfidante parte da lì. Il perdente scrive le
  iniziali se entra in classifica. Regole nel core (`Score::duel_bonus`, `Score::after_duel`,
  `Rung::sides`); simulatore dei frame MiSTer: scenario `challenger`.
- Mosse speciali in NEXT e CHALLENGE (Rust e MiSTer; sul C64 vedi sopra), con l'opzione **SUPER MOVES**
  nel menu e *Super moves* nell'OSD (spenta di default). Una barra per giocatore si riempie con i
  colpi, gli scatti che intercettano e i punti subiti; ogni mossa costa mezza barra.
  **STRAIGHT SHOT** (↓ ↘ → + A sul joystick, giù-su + scatto su tastiera, manopola e touch):
  il prossimo tiro parte dritto con la spinta raddoppiata. **RISING STRIKE** (→ ↓ ↘ + A, su-giù
  + scatto): la racchetta salta verso la palla e, se la colpisce entro mezzo secondo, tira a 45°.
  Prima della partita la schermata **HOW TO PLAY** presenta le mosse con il comando del proprio
  dispositivo (Start la salta). Anche la CPU le usa, nelle partite e nella demo. Tracce MiSTer con
  `paddws-trace --supers`; simulatore dei frame: scenario `supers`. Parametri `next.super_*` nella
  configurazione del PC.
- Demo dell'attract per ogni modalità (Rust e MiSTer): dopo la classifica una partita CPU contro
  CPU nella modalità scelta (menu sul PC, OSD sul MiSTer), CLASSIC, EVO, NEXT con bonus e racchette
  a caso per tutti e due, CHALLENGE contro l'avversario di un livello a caso (racchetta, bonus, CPU
  e velocità del livello). Nel riquadro al centro INSERT COIN / PRESS START si alterna al nome
  della modalità; in NEXT e CHALLENGE i crediti vanno in basso, dove non coprono le riserve. Sul
  PC la demo prima non c'era. Sul MiSTer le scritte della demo e del GAME OVER restano sopra la
  grafica di NEXT. Simulatore dei frame: scenario `demo`.
- Versione **Commodore 64** (anteprima, solo PAL), in assembly 6502: `paddws-X.Y.Z-c64.zip` con
  `paddws.prg` e `paddws.d64`. Gioca la stessa partita del core Rust bit per bit (Q16.16 a 32 bit,
  un tick per frame a 50 Hz, campo 320×200), verificata tick per tick nel banco di prova
  `rust/c64` (emulatore 6502) e nella GitHub Action `C64`. C'è tutto: attract con auto-test,
  strisce, logo, titolo e demo; gettoni e menu; Classic, EVO e singolo; contro la CPU (la stessa
  del core, comando per comando); NEXT con scelte, riserve, capsule, tipi di racchetta (con
  l'anteprima) ed effetti; CHALLENGE con la classifica salvata su disco (`PADDWS.HI` sul drive da
  cui parte il programma); musiche ed effetti con il SID vero (player identico a quello del
  MiSTer). Joystick nelle due porte o paddle. Con il joystick basta un pulsante: verso
  l'avversario si scatta in avanti (il BLASTER spara) e in NEXT il bonus selezionato cambia da
  solo ogni secondo, il fuoco lo usa. Mancano NTSC e le prove sull'hardware vero (provata in VICE).
- Sintesi del core MiSTer in locale con lo stesso container Docker della CI (immagine fissata per
  digest in `mister/quartus-image.txt`): `mister/synth.ps1` (Docker Desktop) e `mister/synth.sh`
  (Linux o macchina virtuale, circa 16 minuti con 4 core). In CI la sintesi parte solo sui tag o
  a mano.
- Release in locale, senza GitHub Action: `build_onforge.bat` manda il commit alla macchina virtuale
  *forge* (Debian 13 con Docker, `tools/forge`), che fa gli stessi controlli e gli stessi pacchetti
  della CI nell'immagine `paddws-build` (Ubuntu 22.04 con Rust, MinGW, compilazione incrociata
  aarch64, wasm, PowerShell, cc65, Icarus Verilog, Python) e sintetizza il core MiSTer con Quartus;
  i pacchetti tornano in `dist\`, `-Publish` pubblica la release con `gh`. VMware accende e spegne
  forge da solo (`vmrun`). Sulla VM una console con lo stato dal vivo (lavoro in corso, ultima
  build e sintesi, immagini, risorse) e i comandi `forge-stato`, `forge-build`, `forge-sintesi`.
- `build_ongithub.bat`: la release online di prima in un comando (controlli, `tools/release.py`,
  push, Action seguite fino alla fine); senza versione rilancia le Action del tag.
- Modalità **CHALLENGE** (versione Rust e core MiSTer, *Players: Challenge*): da soli contro 7
  avversari CPU, ognuno con un tipo di racchetta diverso, i suoi bonus e un livello proprio della
  CPU; partite NEXT a 7 punti. Punti arcade (colpi, scatti, SUPER e punti con un moltiplicatore
  che sale negli scambi lunghi, premi per la vittoria e la partita perfetta), continue con un
  gettone dallo stesso livello (punteggio azzerato), classifica dei 10 migliori con le iniziali
  (`padd_scores.json`, anche nell'attract). Scala tarata con `paddws-trace --challenge-stats`; la
  difficoltà del menu sposta la velocità della palla (con spinner e paddle conviene HARD). Sul
  MiSTer i livelli della CPU di CHALLENGE sono verificati con una traccia nuova (`trace_ladder`) e
  la classifica resta finché il core è acceso.
- Suoni e musiche del **SID**: sul MiSTer il SID 6581/8580 del core C64 (opzione *Sound*), con un
  player che suona 6 musiche originali (titolo, presentazione del livello, livello superato,
  continue, game over, campione) e gli effetti; su PC, Raspberry e web gli stessi suoni registrati
  dal player simulato (voce SOUND del menu, `game.sid_sound`). Musiche in `tools/gen_sid_music.py`.
- `paddws-trace`: giocatori umani simulati per le statistiche di bilanciamento (`--human`,
  `--skill`, `--human-stats`), con tempi di reazione, ritardo visivo, errori di stima e di
  movimento presi dai modelli del controllo motorio; tre profili (principiante, medio, esperto).
- NEXT, tipi di racchetta (versione Rust e core MiSTer, logica e CPU verificate tick per tick con
  cinque tracce nuove): dopo i bonus si sceglie la racchetta in
  una schermata come quella dei bonus, con l'anteprima a grandezza reale (la CPU sceglie a caso);
  in partita ogni tipo ha il suo segno, i colpi del BLASTER, il suo caricatore (dietro la
  racchetta) e la barriera del GUARDIAN si vedono. Tipi: ARCADE (più capsule: partono ogni 3-4 s
  invece di 4-5 e due su tre vanno a lui; pausa più breve tra due bonus; un po' più corta), TITAN
  (più alta e più lenta), HAMMER (lenta, colpi più veloci), TWIST (passa alla palla parte della sua
  velocità), BLASTER (senza scatto: caricatore da 3 colpi da sparare di fila, che torna pieno 3 s
  dopo il primo colpo; i colpi raccolgono le capsule, anche quelle dell'avversario), RUSH (più
  corta, scatto più lungo; dalla posizione avanzata la racchetta è più rapida e i tiri, anche lo
  scatto che intercetta la palla, partono più veloci) e GUARDIAN (più corta, barriera che rimanda
  una palla mancata e torna ogni 6 punti). Con l'encoder i tipi lenti seguono la manopola con una velocità massima. Valori
  nella sezione `next.paddles` della configurazione, bilanciati con `paddws-trace --paddle-stats N`
  (ogni tipo contro la racchetta senza tipo, CPU contro CPU, tutti i livelli e comandi). Le
  partite NEXT senza tipo restano come prima.
- Avversario controllato dal computer (per ora nella versione Rust): voce **PLAYERS: VS CPU** del
  menu, in Classic, EVO e NEXT. Il livello segue la difficoltà: da EASY, che insegue la palla e la
  manca spesso, a EXPERT, che ne prevede il punto d'arrivo e sbaglia di rado; usa lo scatto in
  avanti, raccoglie le capsule e attiva i bonus. Logica deterministica e senza divisioni in
  `core/src/cpu.rs`, pronta per MiSTer e Python; `paddws-trace --next-stats N --cpu` misura le
  partite tra due CPU.
- Modalità **NEXT** (anteprima, per ora solo nella versione Rust): Classic con lo scatto in avanti
  e i bonus. Scelta di 3 bonus su 5 prima della partita, capsule dalla mezzeria da raccogliere con
  la racchetta, riserva di 3 posti, SUPER raro con tre animazioni; palla più lenta che accelera
  piano. Core deterministico e senza divisioni (`core/src/next.rs`), pronto per Python e MiSTer;
  `paddws-trace --next-stats` per regolarne i valori.
- La versione Python entra nelle release (`paddws-X.Y.Z-python.zip`, GitHub Action `Python` con i
  test); Python, Rust e MiSTer hanno ora un unico numero di versione, aggiornato insieme da
  `tools/release.py` (che accetta anche le anteprime `X.Y.Z-alpha.N`).
- Core MiSTer: modalità **NEXT** e partite **contro la CPU**. Logica di NEXT in `pong_logic.v`,
  verificata bit per bit contro il core Rust con due tracce NEXT da 4 minuti giocate da due CPU
  (`paddws-trace --next`); scelta dei bonus, riserve, capsule ed effetti in `next_render.v`
  (icone e scritte da `tools/gen_next_assets.py`). OSD: *Game type* Classic/EVO/NEXT, *Players*
  Two/One/Vs CPU; pulsanti X (seleziona il bonus) e Y (usa il bonus); Start e gettone passano
  ai pulsanti 9 e 10 del joystick. La demo la giocano due CPU.
- Core MiSTer: CPU in Verilog (`cpu_player.v`), traduzione della CPU Rust verificata comando per
  comando contro le tracce giocate da due CPU (`paddws-trace --cpu-play`, anche in Classic ed EVO).
- Release MiSTer in un unico zip, `PaddWS_MiSTer_AAAAMMGG.zip`, da scompattare nella radice della SD.
- Suono del gettone (`assets/sounds/coin.wav`, generato da `tools/gen_coin_sound.py`) in tutte le
  versioni.
- Opzione per togliere i suoni dell'attract e della demo (gettone e Start si sentono sempre):
  `game.attract_sound` e voce ATTRACT SOUND nel menu del PC, *Attract sound* nell'OSD del MiSTer.
- Conto alla rovescia di 3 secondi (3, 2, 1 con un bip al secondo, poi il via) prima del primo
  servizio, in tutte le versioni; sul MiSTer la cifra segue l'opzione *Scores*.
- Lo scatto in avanti si vede: la racchetta scivola in circa 5 frame invece di teletrasportarsi
  (solo grafica, la logica resta istantanea), in tutte le versioni.
- NEXT: i parametri di palla, capsule e bonus si regolano nella nuova sezione `next` di
  `padd_config.json` (versione Rust): velocità della palla per difficoltà, capsule, probabilità
  del SUPER, moltiplicatori di SMASH, SUPER e SLOW, effetto di CURVE, pause e hit-stop. Se il file
  non ha ancora la sezione, il gioco la aggiunge con i default, che sono quelli del core MiSTer
  (con valori diversi il PC non coincide più con l'FPGA).
- A fine partita in due, sotto GAME OVER, compare chi ha vinto: **P1 WINS** / **P2 WINS**, o
  contro la CPU **YOU WIN** / **CPU WINS** (versione Rust e MiSTer; sul MiSTer anche ruotato verso
  ciascun giocatore con i punteggi verso i giocatori); in NEXT nel colore di accento. Scritte
  negli asset dell'attract.
- Colore di accento `colors.accent` (versione Rust, default il giallo dell'attract; sul MiSTer
  fisso al giallo, stessi punti tranne il menu, che lì è l'OSD), usato con
  parsimonia solo in NEXT: titolo e voce selezionata del menu (con GAME TYPE: NEXT), titolo,
  cursore e READY! della scelta dei bonus, scritta del bonus
  attivato, freccetta del bonus selezionato nella riserva, linee dei portali di TELEPORT, capsula
  del SUPER (in volo e nella riserva) e palla del SUPER in volo, compresa la testa della cometa. Come la
  sezione `next`, viene aggiunto da solo ai file di configurazione che non lo hanno.
- Luminosità del bianco: opzione OSD *White level* sul MiSTer e voce WHITE LEVEL nel menu del PC
  (`game.white_level`), 100%, 87%, 75% o 62%; tutta l'immagine scala in proporzione, così il
  grigio resta distinguibile dal bianco.
- MiSTer: la palla COMETA del SUPER spacca la rete come su PC: i trattini della mezzeria vicini
  alla palla schizzano di lato nel verso del tiro e tornano al loro posto in circa un secondo.
- NEXT: nuovo bonus **STEER** (icona del volante), versione Rust e MiSTer: dopo il colpo su e giù
  guidano la palla fino a 3/4 del campo, con la racchetta ferma; la sterzata (`steer_accel`) porta
  la palla fino a circa 63 gradi. La scelta diventa di 3 bonus su 6. Il tiro guidato fa punto nel
  19-24% dei casi, come SMASH e CURVE (`paddws-trace --bonus-stats`).
- README: tabella dei bonus con le loro icone (PNG, della stessa misura anche nell'app GitHub).
- MiSTer: paddle e spinner (opzioni OSD *Paddle control* e *Spinner speed*). Il paddle dà la
  posizione della racchetta su tutta la corsa (0 = in alto); lo spinner la sposta (gli
  spostamenti positivi la fanno scendere) e lascia funzionare il joystick quando è fermo; con STEER il paddle guida la palla
  girato lontano dalla racchetta, lo spinner con il verso della rotazione. La logica applica la
  posizione come l'encoder del core Rust, verificata con due nuove tracce (EVO con il giocatore
  sinistro all'encoder, NEXT con la CPU sinistra allo spinner).
- Versione web (WebAssembly) per browser, telefoni e tablet Android e iOS (`tools/build-web.ps1`,
  per ora da provare in locale): racchetta che segue il dito, secondo dito per lo scatto,
  tocco su una capsula della riserva per usare il bonus, menu e scelta dei bonus da toccare, pausa
  al centro in alto; in verticale chiede di ruotare il dispositivo; il campo prende le proporzioni
  dello schermo (fino a 2,2:1); manifest per *Aggiungi a Home*. Nel browser del computer il mouse
  fa da dito.
- Versione Rust sul cabinato Raspberry Pi: encoder rotativi con pulsante letti dai GPIO del kernel
  (`/dev/gpiochip*`, Pi 4 e Pi 5, senza il demone pigpio) con gli stessi pin e comandi della
  versione Python, più i pulsanti SELEZIONA e USA di NEXT per giocatore (`e1_select_pin`,
  `e1_activate_pin`, `e2_select_pin`, `e2_activate_pin`); servizio `paddws-rust.service`, che si
  alterna con quello Python; schema di collegamento in `deploy/raspberry/wiring.svg`
  (`tools/gen_wiring.py`).
- Encoder ottici da 360 e 600 impulsi per giro (NPN open collector, per esempio LPD3806) oltre ai
  KY-040, con lo stesso programma: chiavi `pulses_per_revolution` (oltre 30 conta ogni transizione,
  movimento continuo), `turns_per_travel` (giri per tutta la corsa) e `debounce_us` (0 per gli
  ottici) nella sezione `encoder`; lo scatto in avanti va su un pulsante a parte. Schema
  `deploy/raspberry/wiring_optical.svg`.
- Simulatore dei frame MiSTer (`mister/sim/frames/frames.ps1`): ricompila solo quando cambia
  l'RTL e riparte da un checkpoint Verilator a inizio partita; i frame da salvare si scelgono a
  riga di comando.
- PC e web: **mouse come spinner** del giocatore di sinistra (menu **MOUSE SPINNER**, chiave
  `mouse.spinner`, spenta di default; sensibilità `mouse.travel_pixels`). Il cursore resta
  catturato (nella finestra su PC, Pointer Lock nel browser) e il movimento verticale fa da
  encoder ottico: posizione della racchetta, voci dei menu e gesti delle mosse speciali come la
  manopola del cabinato; sinistro = scatto e conferma, destro = seleziona, centrale = usa il
  bonus. Quando è acceso il mouse non fa più da dito nel browser.

### Corretto
- MiSTer: la **coda della palla** con un effetto restava per qualche frame piegata sul percorso
  d'arrivo dopo il colpo (e nel colore del nuovo tiro), per esempio con STRAIGHT SHOT sulla palla di
  un RISING STRIKE; ora riparte a ogni colpo, anche su PC. Nel frame del colpo le righe di velocità di
  STRAIGHT SHOT comparivano davanti alla palla, e coda e righe potevano stare un pixel accanto alla
  palla (arrotondamento diverso da quello del disegno della palla).
- HOW TO PLAY delle mosse speciali (PC, MiSTer e C64): i **pulsanti** sembravano tagliati sotto; il
  fianco del pulsante ora si chiude con un bordo curvo dentro il suo incavo.
- MiSTer: con un filtro **gamma** del framework acceso (qualsiasi curva) i colori si rovinavano: il
  giallo diventava quasi bianco e comparivano frange colorate. Il `gamma_corr` di `arcade_video`
  legge R, G e B uno dopo l'altro e vuole almeno 4 colpi di clock per pixel, il core ne dà 3: B
  prendeva la curva di G e G quella del pixel prima. Ora il gamma lo fa `gamma_fast` in
  `PaddWS.sv`, con le tre curve lette insieme (due blocchi di RAM in più).
- Linux e Raspberry sotto Wayland (`PADDWS_WAYLAND=1`, miniquad copiata in `rust/vendor/miniquad/`):
  il gioco non si blocca più all'avvio quando il compositor non ha dispositivi di input, e la
  classifica non resta nera (superficie senza canale alfa).
- PC e Raspberry: il gioco non si ferma più per qualche secondo quando l'ora di sistema salta in
  avanti (per esempio quando il Raspberry la prende dalla rete dopo l'avvio): i tempi di miniquad
  vengono da un orologio monotono.
- PC, Raspberry e web: con i punteggi dritti (il default) il titolo delle mosse speciali di NEXT,
  per esempio MAX STRAIGHT SHOT, copriva il punteggio del suo lato; ora sta sotto i punteggi.
- Web, Android: **"glBindTexture called with an already deleted texture"** nel riquadro degli
  errori. I titoli delle mosse speciali di NEXT si ingrandiscono e a ogni frame mettevano nell'atlante
  dei caratteri di macroquad le lettere a una dimensione nuova: l'atlante cresceva senza fine e,
  raddoppiando, cancellava la texture già usata nel frame. Ora durante lo zoom le lettere si
  rasterizzano una volta e si scalano (`Renderer::text_centered_zoom`); il messaggio, innocuo
  quando l'atlante cresce per una nuova dimensione dello schermo, non compare più nel riquadro.
- C64: la **coda della palla** a volte compariva davanti alla palla invece che dietro. Dopo un
  rimbalzo, o quando un effetto ripartiva, si riusava l'immagine della coda di prima, con la palla
  nell'angolo della direzione vecchia, finché il frame non aveva il tempo di disegnare quella
  nuova (nei frame carichi, come quelli del colpo, anche per diversi frame). Ora l'immagine di
  prima si usa solo se la palla va nella stessa direzione; se no si vede la palla semplice finché
  la coda nuova non è pronta. Vale anche per la cometa del SUPER, che già si disegnava dalle
  posizioni vere della palla. Il banco `paddws-c64 frames` controlla che non succeda più.
- C64: nelle **iniziali** la lettera in corso spariva per 2,5 secondi ogni 5 (il lampeggio usava il
  bit 7 del contatore dei frame), anche mentre la si cambiava. Ora lampeggia come cursore: spenta
  0,16 s ogni 0,64 s.
- C64: **scritte centrate** nelle schermate prima e dopo la partita: LEVEL n OF 7 e il nome della
  racchetta nella presentazione del livello (8 pixel a sinistra), la classifica di CHALLENGE (16
  pixel a sinistra), WIN BONUS, PERFECT e SCORE di LEVEL CLEAR, SCORE di NEW RECORD, il punteggio
  finale del finale di CHALLENGE e la riga RUN/STOP del menu. Le scritte con un numero dispari di
  caratteri restano mezzo carattere (4 pixel) a sinistra: il set di caratteri è pieno.
- Web, **touch**: macroquad tiene una sola fase per dito e per frame, e quando l'appoggio cadeva
  nello stesso frame del primo movimento o del distacco andava perso. Nel menu a volte la ruota non
  scorreva o il tocco sulla voce gialla non la usava; in partita la racchetta poteva non seguire
  il dito. Ora le dita si leggono una volta per frame (`touch::poll`) e ogni dito arriva sempre
  come appoggio, movimento e distacco.
- Web, **schermo nero su iPhone, iPad e Mac**: macroquad aspetta che ogni suono sia decodificato
  prima di far partire il gioco, e su Safari, con l'audio ancora sospeso prima del primo tocco, la
  decodifica può non finire mai. Ora `audio.js` (copia di quad-snd in `rust/vendor`) legge da sé i
  WAV PCM senza `decodeAudioData`; un suono che non si decodifica, o un browser senza Web Audio,
  danno un gioco muto invece di una pagina ferma. Gli errori della pagina e i panic del gioco
  compaiono in un riquadro rosso in basso (su iPhone la console non si vede senza un Mac).
- Release, pacchetto web: `tools/build-web.ps1` non svuotava `rust/target/web`, e nello zip della
  4.0.0-beta.16 è finito anche un `.wasm` di una build vecchia, mai usato dalla pagina. Ora la
  cartella si ricrea a ogni build.
- C64: nel conto alla rovescia di NEXT un frame poteva superare il budget (circa 18.900 cicli)
  quando l'immagine di una racchetta e una della rotazione del SUPER (circa 10.400 cicli) si
  preparavano nello stesso frame: la rotazione ora parte solo con il frame sotto circa 5.000 cicli.
- EVO e NEXT, **scatto in avanti** che intercetta la palla:
  - con palle veloci in diagonale lo scatto la perdeva spesso, anche quando la racchetta ferma
    l'avrebbe presa: si guardava solo se in quell'istante la palla era all'altezza della
    racchetta. Ora conta tutto il tratto che le resta fino al retro della racchetta di casa;
    il test `rust/core/tests/dash.rs` lo verifica su 4.350 scatti;
  - la palla presa a metà strada riparte dalla faccia della racchetta avanzata e non più da
    dietro.
- NEXT, **GHOST**: la coda della palla restava visibile e tradiva la palla nascosta; con GHOST non
  si disegna più.
- MiSTer, NEXT: con **GHOST** la coda degli effetti (e la scia della cometa e le immagini della palla
  del BULLET) restava disegnata e tradiva dove fosse la palla nascosta: ora non si disegna finché
  GHOST è attivo, come su PC; con la palla nascosta spariscono anche la testa della cometa e le righe
  di STRAIGHT SHOT (`next_render.v`, ingresso `ball_hidden`). Scenario `ghost` del simulatore dei
  frame.
- C64: un pixel grigio lampeggiava nel bordo in basso in tutte le schermate. Bordo e sfondo si
  riscrivevano a ogni frame mentre il raster li disegnava (il "grey dot" del VIC-II); ora si
  scrivono solo quando cambiano.
- C64: il caricatore del BLASTER calava parecchi frame dopo il colpo, perché il disegno dello sprite
  aspettava un frame leggero. Ora le immagini da 0 a 4 colpi si preparano durante il conto alla
  rovescia e cambia solo il puntatore dello sprite.
- CRT del gioco Rust: le linee sottili, come le celle vuote della riserva, sparivano a tratti
  perché lo shader prendeva un solo texel per pixel emulato. Ora il campo viene prima ridotto alle
  righe emulate con la media dei texel.
- C64: in CHALLENGE nessun punteggio entrava in classifica con la classifica iniziale o letta dal
  disco (il posto si calcolava leggendo i punti dal byte sbagliato), quindi le iniziali non
  comparivano mai. Nella scelta dei bonus, con nessun bonus preso la colonna di destra era
  bianca invece che grigia. Il banco di prova controlla tutti e due.
- `mister/sim/run.ps1` si ferma se manca Icarus Verilog invece di ripetere l'esito vecchio.
- C64: il salto del TELEPORT non si vedeva (la racchetta spariva e ricompariva). L'animazione dei
  portali veniva sempre rimandata perché il controllo del raster scattava troppo presto; ora si
  disegna dopo la scena se il frame resta sotto circa 16.000 cicli, con il disegno dei pezzi più
  leggero. Il banco di prova controlla che pezzi e portali compaiano.
- C64: la cometa del SUPER segue la traiettoria vera della palla, con il sistema della coda
  nuova (prima otto comete precalcolate a direzione fissa, ora tolte: 512 byte liberi a `$E000`).
- C64: con TITAN o TWIST la racchetta mostrava un'immagine a strisce gialle e in cima allo schermo
  comparivano pezzi di icone: l'immagine preparata a inizio partita finiva sullo schermo invece
  che nel suo sprite (il puntatore stava in una variabile che il disegno di TITAN e TWIST usa).
  Il banco di prova (`ui`) prepara le immagini di tutti i tipi e controlla che gli schermi restino
  intatti.
- C64: in CHALLENGE (e a volte in NEXT) la racchetta del giocatore non si vedeva. La preparazione
  delle immagini delle racchette a inizio partita usava come lato la riga del raster e rifaceva
  vuota l'immagine sinistra. Il banco di prova ora controlla in NEXT e CHALLENGE che le immagini
  preparate siano pronte e che la racchetta sinistra si veda sempre.
- SID del MiSTer: quando la musica si ferma (inizio partita, attract senza suoni) le voci chiudono
  il gate; prima l'ultima nota della musica restava tenuta.
- Eseguibili Linux compilati su Ubuntu 22.04, così girano anche su Raspberry Pi OS Bookworm
  (glibc 2.36): quelli di 4.0.0-alpha.5 chiedevano la 2.39. La CI fallisce se l'eseguibile chiede
  una glibc più recente della 2.36.
- Versione Rust: salvando le preferenze dal menu `padd_config.json` non viene più riordinato in
  ordine alfabetico; le chiavi restano nell'ordine del file.
- NEXT, scelta dei bonus su PC: i tasti di ciascun giocatore sono centrati sotto la sua colonna
  (prima erano un'unica scritta tagliata dalla mezzeria); contro la CPU compaiono solo quelli di P1.
- MiSTer: l'auto-test non compariva all'accensione (il reset del caricamento del core lo saltava).
- MiSTer: con i punteggi verso i giocatori, INSERT COIN / PRESS START e GAME OVER finivano sopra la
  racchetta avanzata; ora stanno tra la racchetta e la mezzeria.
- MiSTer: il reset dall'OSD azzera anche i crediti.
- MiSTer: il conto alla rovescia è centrato anche con i punteggi verso i giocatori (le cifre del
  font occupano metà della cella e, ruotate in versi opposti, finivano sfalsate).
- MiSTer: in singolo, con i punteggi verso i giocatori, GAME OVER e conto alla rovescia compaiono
  solo verso il giocatore di sinistra.
- MiSTer: il doppio tocco partiva da solo con le piccole correzioni del joystick: ora serve un
  primo tocco breve (fino a ~130 ms) e il secondo entro 200 ms dal rilascio.
- Attract anni '80 al posto dello splash, uguale in Python, Rust e MiSTer (tempi e bitmap 1 bit
  in `assets/attract/`, generati da `tools/gen_attract_assets.py`): auto-test all'accensione,
  strisce che entrano, logo disegnato dal raster con lampo, titolo di 8 s con INSERT COIN /
  PRESS START lampeggianti, crediti e pallina che rimbalza su tutto ciò che è nero.
- Partite a gettoni: un credito per partita (anche in due), tasto **5** o **Select** per il
  gettone; Free Play (default sul PC, opzione OSD sul MiSTer). Fine partita al primo che arriva a
  11 in due, dopo 3 palle perse in singolo (`BALLS n` a schermo), poi GAME OVER e attract.
  Nuove chiavi `game.free_play`, `game.points_to_win`, `game.lives`, `game.self_test`.
- Core MiSTer: attract in hardware (`attract_render.v`) con partita dimostrativa CPU contro CPU
  (solo sul MiSTer), gettoni da joystick e tastiera, file `PaddWS.mra`: il core si installa in
  `_Arcade/` (`.mra`) e `_Arcade/cores/` (`.rbf`); nella release sono in un unico zip,
  `PaddWS_MiSTer_AAAAMMGG.zip`, da scompattare nella radice della SD.
- Core MiSTer provato su DE10-Nano: funziona.
- Difficoltà a 4 livelli (EASY, NORMAL, HARD, EXPERT), con valori separati per il singolo e per la
  partita in due (in due NORMAL è il gioco di prima): accelerazione della palla a ogni colpo e
  velocità massima. Chiave `game.difficulty`, voce DIFFICULTY nel menu del PC, opzione OSD sul
  MiSTer; tabelle nel core Rust, generate per l'HDL da `paddws-trace` e verificate con 3 nuove
  tracce.
- Core MiSTer: doppio tocco su/giù per l'accelerazione rapida, come nell'originale (il tasto B
  resta); opzione OSD *Scores*: verso i giocatori (tavolo, come prima, con GAME OVER e PRESS START
  ripetuti e ruotati per ciascuno) oppure dritti (cabinato, punteggi in alto).
- Icona del gioco (sfondo giallo dello splash, due racchette nere sfalsate), disegnata a parte per
  ogni dimensione da 16 a 1024 px (`tools/gen_icons.py`): incorporata nell'eseguibile Windows
  della versione Rust e usata come icona della finestra in Rust e Python.
- Versione nativa Rust **4.0.0** in `rust/` (anteprime 4.0.0-alpha.1 e alpha.2) (Windows, Linux x86_64, Linux ARM64):
  - `paddws-core`: logica di gioco `no_std` deterministica, solo interi (Q16.16), tick a 240 Hz,
    RNG xorshift32, input esplicito per tick: modello di riferimento per il core MiSTer;
  - `paddws`: gioco completo con macroquad (splash, menu, partita, CRT, 4:3), asset inclusi
    nell'eseguibile, stesso `padd_config.json`;
  - ritmo dei frame: aggancio del dt al refresh, rilevamento del vsync, sincronizzazione GPU
    adattiva, GPU dedicata sui portatili ibridi, priorità MMCSS su Windows.
- GitHub Action che compila e verifica la versione Rust sulle tre piattaforme e allega gli
  eseguibili alle release.
- `tools/rust-env.ps1`: attiva la toolchain Rust portable nella sola sessione corrente.
- Preparazione del core MiSTer ([mister/README.md](mister/README.md)): risoluzione 320×240p a
  15,7 kHz, specifica dell'aritmetica e del formato dei vettori di test.
- `paddws-trace`: genera dal core Rust i parametri Verilog (`pong_params.vh`) e i vettori di test
  tick per tick per il testbench HDL.
- Core MiSTer: `mister/rtl/pong_logic.v`, la logica di gioco in Verilog (FSM, max 7 cicli per
  tick), verificata con `mister/sim/run.ps1` su 5 tracce identiche bit per bit al core Rust.
- Core MiSTer completo: video 320×240p a 15,7 kHz (`video_timing`, `pong_render`), audio dai WAV
  originali (`pong_audio`), joystick e opzioni OSD (`PaddWS.sv` su Template_MiSTer), ROM di font e
  suoni generate da `tools/gen_mister_assets.py`; GitHub Action `MiSTer` con verifica della logica
  e sintesi in Quartus 17.0.2 (Docker), che produce il `.rbf` e lo allega alla release insieme
  agli eseguibili Rust quando il tag coincide con la versione di `rust/Cargo.toml`.
- Opzione `--height` del gioco Rust: con `--width 320 --height 240` si prova sul PC la logica
  del core MiSTer.
- C64, scelta dei bonus di NEXT: il nome e il cursore stavano circa 4 pixel più in alto del centro
  della capsula accanto (2×2 caratteri, con il centro tra due righe). Ora si abbassano di 4 pixel
  con le metà delle lettere, che la cartuccia mette per la scelta al posto delle scritte grandi
  (il set di caratteri è pieno) e che tornano com'erano dopo.
- C64, GHOST: la palla nascosta restava sempre visibile (il disegno ignorava `ghost_phase`).
  Ora si vede solo a lampi come su PC e MiSTer, senza effetti né coda, che la tradirebbero.

### Modificato
- Script della release: `build.bat` si chiama ora **`build_onforge.bat`** e `forge-check.bat`
  **`check_onforge.bat`**, accanto a `build_ongithub.bat`.
- NEXT, mosse speciali: **velocità minima del tiro**. A inizio scambio, con la palla ancora lenta,
  una mossa partiva quasi ferma: ora al colpo la velocità orizzontale sale almeno a metà della
  massima della difficoltà con STRAIGHT SHOT (la MAX parte così almeno alla velocità massima dello
  scambio) e ai 3/8 con RISING STRIKE, che conta più sulla sorpresa. Prima del boost della mossa; da
  lì lo scambio continua a quella velocità. Opzioni `super_min_speed_straight` e
  `super_min_speed_rise` (0,5 e 0,375). Uguale nel core, sul MiSTer e sul C64.
- Struttura: la versione Python sta tutta in **`python/`** (il pacchetto `python/paddws`, i test,
  `main.py`, `pyproject.toml`, `requirements.txt`), accanto a `rust/`, `c64/` e `mister/`; asset e
  `padd_config.json` restano nella radice, comuni a tutte le versioni. Il nome del pacchetto non cambia
  (`python -m paddws`). Lo zip della release ha la stessa struttura: `pip install -r
  python/requirements.txt`, poi `python python/main.py`. Sul Raspberry, chi aveva installato la
  versione Python da un clone del repository rifà `pip install -e "./python[pi]"`.
- **Si parte in NEXT con CHALLENGE**: PC, Raspberry e web di default (`game.game_type: "next"`,
  `game.players: "challenge"`; chi ha già salvato una scelta la ritrova), il MiSTer con *Game
  type: Challenge* come primo valore dell'OSD (ora Challenge, NEXT, EVO, Classic: un CFG di prima
  legge i valori al contrario), il C64 a ogni accensione.
- **Mosse speciali sempre accese** in NEXT, nella CHALLENGE e nelle loro demo, su PC, Raspberry,
  web, MiSTer e C64; quindi la schermata HOW TO PLAY compare prima di ogni partita NEXT (in
  CHALLENGE solo prima del primo livello, come prima).
- Web: **niente più volumi ridotti sui telefoni e sui tablet** (effetti all'8%, musica al 4% e
  canzoni pareggiate a quella dei temi): si sente come su PC, e i volumi si abbassano dal menu.
- PC, Raspberry e web: filtro CRT con **`crt_effects.resolution_scale` 2.5** di default (576 righe
  emulate invece di 1440); un `1.0` rimasto nel file, il default di prima, passa
  da solo a 2.5. Anche il `padd_config.json` del pacchetto, letto pure dalla versione Python, ha
  2.5.
- Web, **campo più largo sui telefoni**: la larghezza segue la tela finché si è nell'attract
  (rotazione del telefono, barre di Safari) invece di restare quella dell'apertura della pagina,
  spesso ancora in verticale; sui telefoni restano ai lati due fasce per le dita del 7% ciascuna,
  tra il 4:3 e il 2,2:1.
- Web, **volumi sui telefoni e sui tablet** (puntatore principale il dito): effetti a 0,08, voci
  a un quarto degli effetti (i loro WAV sono circa 5 volte più forti), musica a 0,04 con ogni
  canzone portata al livello medio dei temi della partita (tabella in `rust/game/src/music.rs`,
  controllata da un test sulla ROM). Il browser del PC suona come la versione nativa.
- ATTRACT SOUND: OFF spegne anche il titolo nel menu e nelle scelte di bonus e racchetta.
- PC, Raspberry e web, **filtro CRT**: `crt_effects.resolution_scale` passa da 6.0 a 1.0 (righe
  emulate 3 × altezza del campo / valore: da 240 a 1.440, scanline molto più fitte) e la
  bombatura scende di un quarto (0,01172 e 0,015625; in `padd_config.json` 0,015 e 0,0225). Chi
  ha nel file la bombatura di prima, mai cambiata a mano, passa alla nuova.
- **YOU WIN** al posto di GAME OVER: quando chi gioca batte la CPU (Classic, EVO, NEXT e livelli
  della CHALLENGE) la partita finisce con la sola scritta YOU WIN, invece di GAME OVER con YOU WIN
  sotto; con la CPU che vince e in due restano GAME OVER e sotto chi ha vinto. Su PC, web,
  Raspberry, MiSTer e C64 (nel giro delle schermate del PC `5_game_over_win`).
- **Punteggi dritti** di default, così non si presume un tavolo con i giocatori seduti ai lati:
  sul PC, web e Raspberry la voce **SCORES** del menu (`game.scores_upright`, UPRIGHT o FACING):
  dritti in alto ai lati della linea centrale, record e palle del singolo a destra, come sul
  MiSTer; FACING è la disposizione di prima, rivolta ai giocatori. Sul MiSTer l'opzione *Scores*
  dell'OSD ora parte da *Upright* (chi aveva salvato una scelta la trova invertita). Il C64 li ha
  sempre dritti.
- **GAME OVER in CHALLENGE** solo quando la partita è finita davvero: a un livello perso si vede
  solo CPU WINS (si può ancora continuare), e GAME OVER, con la sua musica e per il suo tempo,
  quando il CONTINUE scade (o si esce), prima delle iniziali o della classifica. Prima GAME OVER
  compariva prima del CONTINUE e mancava alla fine. Su PC, web, Raspberry, MiSTer e C64 (nel giro
  delle schermate del PC `8_challenge_lost` e `8_challenge_continue_over`).
- C64: la classifica di CHALLENGE non ha più le barre di colore nel bordo, che resta nero.
- Web, **touch** nelle scelte prima della partita: il primo tocco su una racchetta la mostra
  (anteprima e descrizione), un secondo tocco sulla stessa riga la sceglie; il terzo bonus non
  chiude più la scelta, si conferma toccando **OK** in cima alla propria colonna (fino ad allora
  i bonus si possono ancora togliere). Il trascinamento della ruota del menu parte dopo una
  corsa un po' più lunga, così un tocco un po' mosso resta un tocco.
- **Licenza**: il codice di PADD WS (Rust, C64, Python, strumenti) passa dalla MIT alla **GNU GPL
  v3 o successiva** (`LICENSE`): chi lo distribuisce, anche a pagamento e modificato, deve dare i
  sorgenti con la stessa licenza. Il core MiSTer resta GPL v2 o successiva, compatibile perché il
  framework del MiSTer lo è. Le versioni fino alla 4.0.0-beta.16 restano MIT per chi le ha già.
- C64: la CPU usa il BULLET come gli altri bonus, come nel core Rust: prima lo teneva solo per le
  emergenze, e con la riserva piena di BULLET non usava più niente. Si salta al bonus dopo solo con
  un BULLET già armato o in corso.
- C64: il codice della classifica di CHALLENGE sta nella cartuccia (segmento `HSCODE`, copiato a
  `$E000` nel primo frame di disegno della classifica): circa 330 byte liberati nel programma.
- C64, attract: il bordo è giallo anche nei frame in cui si pulisce la bitmap prima delle strisce.
- PC, Raspberry e web: il **menu principale è una ruota** verticale. La voce scelta resta al
  centro, gialla e a 40 px; le altre stanno sopra e sotto su un rullo (0,30 rad per voce), a 30 px
  le vicine e a 20 le altre, sempre più scure verso i bordi; niente riquadri né frecce. Lo
  scorrimento dura 0,18 s e rallenta all'arrivo, la ruota si ferma alla prima e all'ultima voce.
  Su e giù la girano, sinistra e destra cambiano il valore, Invio conferma; la manopola degli
  encoder e il mouse come spinner la fanno girare; sul touch si trascina col dito, un tocco sulla
  voce al centro la cambia o la usa e uno su un'altra voce la porta al centro. Titolo e versione
  restano; le voci sono GAME TYPE, PLAYERS, DIFFICULTY, SUPER MOVES (in NEXT), MUSIC, ATTRACT
  SOUND, WHITE LEVEL, FULLSCREEN, CRT FILTER, MOUSE SPINNER, PLAY e QUIT.
- PC, Raspberry e web: **MUSIC** accende e spegne tutte le musiche (titolo, menu, presentazioni,
  temi della CHALLENGE, livello superato, continue, iniziali, game over), sempre nel menu e non
  solo in CHALLENGE; gli effetti restano. ATTRACT SOUND resta il silenzio di tutto l'attract:
  lì la musica suona solo se sono accese tutte e due. Configurazione: `game.music` al posto di
  `game.sid_sound` e `game.match_music`, che spariscono dal file; se una delle due era `false` la
  musica resta spenta.
- Versione Python: gli effetti WAV "classici" (`ping`, `pong`, `boost`, `error` e `coin.wav`)
  passano da `assets/sounds/` a `paddws/sounds/`, con `tools/gen_sounds.py` e
  `tools/gen_coin_sound.py` che li generano lì: li usa solo lei.
- MiSTer: l'opzione OSD *Match music* diventa **Music: On/Off** (stesso bit 26 dello status) e
  spegne tutte le canzoni del SID, non solo i temi della CHALLENGE: titolo, scelta di NEXT, HOW TO
  PLAY, presentazione, livello superato, continue, iniziali, classifica e game over. Effetti, nome
  dell'avversario e voci di partita restano. *Attract sound: Off* resta il silenzio di tutto
  l'attract (musica ed effetti, non gettone e Start); le due opzioni si sommano. Lo scenario
  `music` del simulatore dei frame controlla che con *Music: Off* non parta nessuna canzone e gli
  effetti sì; lo scenario `mute` guarda ora il player del SID.
- MiSTer: la schermata **HOW TO PLAY** delle mosse speciali è rifatta in stile Neo Geo come quella
  del gioco Rust: per STRAIGHT SHOT e RISING STRIKE la frase dell'effetto, il gesto del controllo
  scelto nell'OSD (joystick arcade di tre quarti inclinato ↓ ↘ → e → ↓ ↘, oppure con paddle e
  spinner la manopola vista dall'alto con la freccia curva della rotazione), "+", il pulsante A
  rosso e DASH, e a destra la palla che parte dritta o che s'impenna; sotto HALF = MOVE e
  FULL = MAX, la legenda dei pulsanti e PRESS START TO SKIP. L'animazione gira di continuo: i passi
  del gesto si accendono uno dopo l'altro con le freccette gialle, poi A si abbassa e la palla
  parte. Nuovo `howto_render.v` con la grafica di `tools/gen_howto_assets.py` (righe delle scritte e
  figurine in 13 M10K, il resto in logica); la vecchia schermata esce da `next_render.v`. Nel
  simulatore dei frame lo scenario `howto`.
- C64: dopo un tick pesantissimo (colpo con le previsioni da rifare, capsula nuova e BULLET nello
  stesso tick), se il frame è già oltre circa 14.800 cicli restano gli sprite del frame prima e il
  resto aspetta come sempre: così anche quei frame restano nel budget (nel banco di prova 6 frame su
  circa 52.000). Il codice delle mosse speciali si copia negli ultimi frame di READY della scelta.
- Effetti sonori dell'opzione **Samples** (PC, web, Raspberry, MiSTer e versione Python): colpo,
  bordo, boost e punto sono ora suoni originali in stile 1972, onde quadre generate da
  `tools/gen_sounds.py` (il gettone era già generato da `tools/gen_coin_sound.py`); la ROM dei
  suoni del MiSTer è rigenerata con `tools/gen_mister_assets.py`.
- NEXT, **GUARDIAN**: al posto della barriera unica che tornava dopo 6 punti c'è un **muro a 5
  settori**, uno per partita. Ogni palla mancata rimbalza sul settore in cui si trova e quel settore
  sparisce. Il muro parte sotto la banda delle riserve: sul MiSTer non copre più la barra delle
  mosse speciali. Il testo della scelta diventa "FIVE-PIECE WALL". Con umani simulati il GUARDIAN
  vince il 53% delle partite contro ARCADE (prima il 45%; con 6 settori il 57%). Su PC, web,
  Raspberry, MiSTer e C64.
- MiSTer, OSD: **Challenge** è ora un valore di "Game type" (Classic, EVO, NEXT, Challenge) e
  non più di "Players", dove con Classic o EVO faceva partire comunque la CHALLENGE.
- MiSTer: le prove delle tracce controllano solo il firmware RISC-V.
- NEXT: velocità massima della palla al livello normale da 9 a 10.
- NEXT, **BLASTER**: caricatore da 4 colpi invece di 3, colpi più veloci (14 px per tick a 60 Hz
  invece di 10). Al posto della barra che si ricaricava dietro la racchetta ci sono le munizioni,
  un rettangolino giallo per colpo in un tratto della racchetta. Su PC, web, Raspberry e MiSTer.
- NEXT, **RUSH**: lo scatto in avanti lascia immagini gialle della racchetta, che sfumano, invece
  delle righe di velocità; anche nella scelta e nella presentazione dell'avversario.
- NEXT, **BULLET**: il bordo giallo della racchetta resta solo mentre è armato.
- NEXT, **SLOW**: il rallentamento dura fino al colpo di chi l'ha usato, non più fino alla fine
  del punto; a quel colpo la palla riparte alla velocità di prima (mai oltre la massima). L'alone
  dura quanto il rallentamento.
- CHALLENGE: nuovi temi.
  - **TITAN**: sempre lento e pesante, ma eroico, in maggiore invece che in do minore.
  - **HAMMER**: drum and bass a circa 180 BPM. Una voce è tutta di batteria (cassa che scende di
    tono a note da un frame, rullante e charleston col rumore), l'altra di un basso profondo.
  - **RUSH** e **BLASTER**: la cassa e il rullante entrano nella voce del basso.
  Il player SID (MiSTer e C64) ha ora 16 strumenti invece di 8, con l'indice a 4 bit.
- CRT del gioco Rust: bombatura dimezzata (le configurazioni con i valori vecchi passano da sole
  ai nuovi).
- CHALLENGE: la voce che annuncia l'avversario è ora urlata, acuta e veloce (circa mezzo secondo),
  come le mosse speciali, invece che grave e lenta.
- NEXT, **mosse speciali**:
  - Ogni mossa spende tutti i settori pieni della barra. Con la barra piena è la **MAX**, più
    forte, con la scritta "MAX" e la racchetta gialla quando è armata.
  - **STRAIGHT SHOT** vale x1,5, x2 la MAX.
  - **RISING STRIKE** non è più un salto della racchetta per salvare le palle lontane, che faceva
    quasi lo stesso lavoro di TELEPORT. Ora è un colpo d'attacco: parte dritto e s'impenna di colpo
    a 45° lontano dalla racchetta avversaria, ai 5/8 del campo (7/8 la MAX). La CPU ci mette il
    suo tempo di reazione ad accorgersene.
  - Le CPU usano le due mosse quando sono già sulla palla, e di solito aspettano la MAX.
  - Tiri vincenti, CPU contro CPU: RISING 14-25%, STRAIGHT 10-24%, tiro normale 11-13%, SUPER
    36-38%.
  - Opzioni `super_rise_max` e `super_rise_seconds` tolte.
- Controlli prima di un push anche sulla macchina forge con i file non ancora committati:
  `check_onforge.bat` (`-Synth` per la sintesi del MiSTer), lontano dall'antivirus del PC.
- NEXT: il **BULLET** cambia. Attivato resta armato finché la palla entra nella metà campo di
  chi l'ha lanciato venendo verso di lui (provato anche l'ultimo terzo: durava troppo poco); allora scatta e dura fino alla ribattuta o al punto, non più
  2 secondi fissi (rampa solo in entrata; un punto prima dello scatto non lo consuma). Il gioco
  diventa grigio e sfocato tranne la racchetta di chi lo usa su PC, web e Raspberry; sul MiSTer
  con bordi sfumati; sul C64 solo la logica. Il bordo giallo della racchetta lampeggia mentre è
  armato e sparisce quando scatta. Tolto `next.bullet_seconds`; nelle tracce MiSTer il
  bit 13 della parola 22 dice se è scattato.
- CHALLENGE: i livelli si vincono a 5 punti invece di 7 (Rust, MiSTer e C64). Le percentuali di
  vittoria restano quasi uguali (`paddws-trace --challenge-stats`), le partite durano circa il
  30% in meno. Nella presentazione dell'avversario i suoi bonus hanno anche l'icona, nella
  capsula, sopra il nome.
- C64: con il joystick si rientra dallo scatto spingendo dalla parte opposta all'avversario; verso
  l'avversario si scatta solo con la racchetta a casa (prima la stessa direzione andava e
  tornava). Il banco di prova (`ui`) controlla i quattro casi.
- Il progetto si chiama **PADD WS** (repository `PaddWS`): nuovo logo PADD nello stesso stile
  (splash, attract di Python, Rust, MiSTer e C64, ridisegnato da `tools/gen_splash_logo.py`),
  pacchetti, eseguibili, core MiSTer (`PaddWS.rbf`, `PaddWS.mra`), `.prg`/`.d64`, servizi systemd e
  variabili `PADDWS_*` con il nome nuovo. La configurazione è `padd_config.json` e la classifica
  `padd_scores.json`: al primo avvio i file con il vecchio nome (`pong_config.json`,
  `pong_scores.json`) vengono rinominati. Sul C64 la classifica è `PADDWS.HI` e riparte vuota.
  La cartella `archive/` non è più nel repository. Release e tag precedenti sono stati tolti da
  GitHub: si riparte da 4.0.0-beta.7.
- C64: la coda della palla segue la traiettoria vera. Prima era un'immagine precalcolata in otto
  direzioni (solo 0° e 45° per gli angoli veri della palla); ora è fatta dalle posizioni della
  palla negli ultimi 5 frame, come su PC e MiSTer, piega del rimbalzo compresa. Si prepara a fine
  frame con una cache di 4 sprite: se la forma è già pronta (al più 1 pixel di differenza) basta
  puntarla, altrimenti si disegna con tabelle precalcolate, solo se il frame ha ancora il tempo.
  La firma si aggiorna da quella del frame prima con somme a 8 bit, e il disegno aspetta se il
  frame supererebbe circa 16.500 cicli. Nel banco di prova si disegna nel 12% dei frame con la
  coda, in media +310 cicli per frame di gioco, e il frame più pesante resta quello di prima della
  coda.
- NEXT (Rust, MiSTer, C64): con boost, curva, STEER o SLOW la palla lascia una coda larga quanto
  lei che sfuma dal grigio al nero (0,1 s), al posto dei puntini. Sul C64 la coda è grigia e si
  dirada a retino (sprite della palla multicolore), attaccata alla palla anche in diagonale.
- EVO (Rust, MiSTer, C64): il colpo veloce scatta ogni volta che la palla normale colpisce la
  racchetta dentro la banda grigia; prima serviva il 60% centrale della banda (la soglia dipendeva
  dalla velocità orizzontale) e dalla banda spesso non partiva. La versione Python resta com'era.
- CPU più facile ai livelli NORMAL, HARD ed EXPERT (tutte le versioni tranne Python; EASY resta
  com'era): più errore di mira, più palle mancate e reazione più lenta, perché a NORMAL il
  giocatore medio vinca. Con `paddws-trace --human-stats` il giocatore simulato medio fa circa
  l'84% dei punti a EASY, il 63% a NORMAL, il 44% a HARD e il 27% a EXPERT (prima 84 / 37 / 17 /
  7, media fra tastiera e joystick; a 50 Hz, `--c64`, 86 / 66 / 44 / 29). I livelli di CHALLENGE
  non cambiano.
- CPU (tutte le versioni): dopo lo scatto in avanti resta avanzata 0,3 s mentre la palla si
  allontana, poi torna a casa, così lo scatto si vede; prima tornava subito. Core Rust, CPU del
  MiSTer (`P_CPU_RETURN_TICKS`) e C64 verificati sulle tracce; nella scala di CHALLENGE il livello
  del RUSH diventa un po' più difficile (il giocatore medio lo vince nel 23% delle partite invece
  del 30%).
- NEXT, dopo le prove sul MiSTer: la palla accelera di più a ogni colpo e arriva più veloce ai
  livelli alti (`ball_speedup` 1,06 / 1,10 / 1,14 / 1,18, `ball_max_speed` 7 / 9 / 11 / 13 invece
  di 1,04-1,12 e 6-9), così le partite durano meno e la difficoltà si sente.
- NEXT: TELEPORT salta dove arriverà la palla (previsione con i rimbalzi sui bordi, rifatta a ogni
  tick, quindi segue anche le palle a effetto) invece che alla sua altezza; prende ancora tutte le
  palle. L'animazione segue la palla: la racchetta affonda nel portale mentre la palla va da metà
  campo a 4/10, poi esce dal portale sul punto d'arrivo ed è tutta fuori quando la palla è a 2/10
  del campo, prima che arrivi (su PC e MiSTer).
- Lo scatto in avanti che intercetta la palla non scivola più a schermo: la racchetta compare
  subito sulla palla, che prima sembrava rimbalzare prima del colpo (soprattutto con la CPU).
- MiSTer: le scelte di NEXT (bonus e racchetta) si confermano con **A** invece che con Y.
- NEXT: bonus regolati con partite simulate tra due CPU (`paddws-trace --bonus-stats N`), dove un
  tiro normale vince il 10% delle volte: SMASH (×2,2 e angolata lontano dalla racchetta
  avversaria), CURVE (effetto più forte, che si inverte al rimbalzo) e GHOST (la palla si vede
  solo a lampi per tutto il volo) vincono circa il doppio, SUPER (×3,2 a 45°) il triplo; SLOW toglie un terzo della velocità fino alla fine del punto, per
  raffreddare uno scambio troppo veloce. Scambi da circa 17 s e 9 colpi.
- NEXT: il bonus AIM diventa **TELEPORT**. AIM spostava la racchetta a velocità fissa e contro
  SMASH e SUPER prendeva solo il 71% e il 53% delle palle; ora, quando la palla in arrivo passa
  la metà campo, la racchetta salta alla sua altezza e la segue fino al colpo (prima si muove
  come sempre), e le prende tutte a ogni velocità (`paddws-trace --teleport-stats N`). Il salto ha
  la sua animazione, su PC e MiSTer: la racchetta affonda in una linea orizzontale (il portale)
  ed esce da un'altra all'altezza della palla, in circa 0,2 s, con il suono del boost. Nuova
  icona (due portali e una freccia); con TELEPORT armato la racchetta lampeggia e mostra l'icona
  come con gli altri bonus. Nuovo evento `Teleport` (bit 7), verificato nelle tracce MiSTer.
- Simulazioni dei bonus con tre modi di comandare la racchetta (`--control spinner|joystick|keyboard`,
  anche diversi per i due giocatori): i bonus pesano di più contro tastiera e joystick che contro
  uno spinner; la regolazione è tarata sul joystick.
- CPU più umana: tempo di reazione, errori e palle mancate che crescono con la velocità della
  palla, niente previsione con CURVE e GHOST, scatto in avanti solo quando intercetta davvero.
- Attract: auto-test, strisce e logo durano il doppio (4,8 s, 2,4 s e 2,2 s).
- Accelerazione rapida della racchetta (doppio tocco, tasto B) dimezzata:
  `paddle.fast_acceleration` passa da 2 a 1.
- In singolo il muro non accelera più la palla: accelerano solo i colpi del giocatore, quindi la
  velocità cresce la metà di prima. Le chiavi `ball.kspeed`, `ball.max_speed_1p` e
  `ball.max_speed_2p` sono sostituite da `game.difficulty` (nei vecchi file vengono ignorate).
- Core Rust senza divisioni nel passo di simulazione (reciproci precalcolati, tabella dei
  livelli dell'area boost, punto medio per il contatto), come richiesto dall'hardware.
- Core Rust: dimensioni arrotondate al pixel più vicino e velocità non più troncate all'intero
  (a 320×240 la troncatura rendeva uguali palla normale e potenziata e rallentava il gioco).
- PC, web e Raspberry: la schermata **HOW TO PLAY** delle mosse speciali è rifatta in pixel art
  a 320×240 come nei giochi Neo Geo. Per ogni mossa il comando del controllo in uso si accende
  passo dopo passo (tasti disegnati, con quelli di P2 in due sulla tastiera; manopola dello
  spinner con la freccia curva; mouse; dito che scorre e tocco del secondo dito), poi il pulsante
  si abbassa e nel riquadro a destra la palla parte dritta (STRAIGHT SHOT) o s'impenna (RISING
  STRIKE). Sotto: mezza barra = mossa, barra piena = MAX, i comandi dei bonus e la scritta per
  saltare adatta al controllo. Il giro delle schermate (`--screenshot-tour`) la salva per ogni
  controllo, compreso il joystick con i pulsanti A, B, C del MiSTer.
- C64: la classifica di CHALLENGE della cartuccia EasyFlash **si salva nella sua flash** (prima
  restava in RAM fino allo spegnimento): un posto da 128 byte per salvataggio nel banco 16, con
  riconoscimento e controllo, e la cancellazione del settore (circa 1 s) ogni 32 salvataggi o se
  il posto non è cancellato; un salvataggio interrotto dallo spegnimento lascia quello di prima.
  Comandi dell'Am29F040 nel modo Ultimax, senza l'EAPI (VICE con `-easyflashcrtwrite`, C64
  Ultimate). Le routine che leggono e scrivono la flash stanno nella RAM della cartuccia
  (`c64/src/ef.s`, copiate all'avvio), la classifica a `$0200`. Il banco di prova emula la
  EasyFlash (banchi, modi e comandi della flash) e prova i salvataggi, la cancellazione, un posto
  scritto a metà, dati di prima nella flash e una flash che non si scrive.
- C64: memoria del programma liberata: il titolo dell'attract arriva dalla cartuccia (via il
  decompressore e il titolo compresso); le routine che servono solo all'avvio (`clear_vars`,
  `math_init`, `irq_init`, `video_init`, `input_init`, `sid_init` e l'auto-test dell'accensione)
  stanno nella flash e girano da `$F800`, dove le copia `title_unpack`; la classifica iniziale e la
  sua lettura nel segmento dell'avvio. I caratteri della capsula del BULLET arrivano dalla
  cartuccia. Restano circa 450 byte liberi nel programma (erano una cinquantina nel `.prg` per il
  disco), con lo scatto nuovo e il tempo dinamico della musica già dentro, e circa 780 nel segmento
  dell'avvio.
- C64: **tempo dinamico della musica**, con le regole del SID Rust: al match point la canzone va a
  62,5 Hz (5 passi ogni 4 frame: il passo in più in un frame che ha tempo), nel bullet time avanza
  un passo su due un'ottava sotto, con le note in corso che cambiano ottava al passo dopo; le due
  regole si sommano, gli effetti restano a 50 Hz. `paddws-c64 sid` confronta passo per passo il
  6502 con il player Rust in 6 canzoni, `frames` conta i frame al match point e nel bullet time.
- C64: lo scatto segue il core: la palla presa riparte dalla faccia della racchetta avanzata, e la
  presa guarda il tratto fino al retro della racchetta di casa un tick alla volta (fino a 64
  passi). Il 6502 segue un solo margine verticale e si ferma appena l'esito è deciso: al massimo
  circa 7.300 cicli. `paddws-c64 game` prova anche 4.000 scatti a caso contro il core.

### Rimosso
- PC, Raspberry e web: le voci **SUPER MOVES** e **MUSIC** del menu (al posto di MUSIC i due
  volumi); la chiave `next.super_moves` sparisce dal file. MiSTer: le opzioni OSD *Super moves*
  (il bit 25 dello status resta libero) e *Music: On/Off* (al suo posto i due volumi). C64: la voce SUPER MOVES del menu (al suo posto VOLUME).
- PC, Raspberry e web: la voce **SOUND: SID / SAMPLES** e i campioni originali (normali e
  rallentati per il bullet time): effetti sempre del SID. Le voci di partita (urla, READY, GO e il
  nome dell'avversario) restano.
- MiSTer: il valore **Samples** dell'opzione *Sound* (i WAV originali al posto del SID) con il
  player di campioni `rtl/pong_audio.v`, la ROM `rtl/gen/pong_sounds.hex` e `.vh` e la parte dei
  suoni di `tools/gen_mister_assets.py`, che ora genera solo i font. *Sound* è il bit 23 (SID 8580
  o SID 6581): un CFG di prima con Samples suona con l'8580. Le voci di partita (urla delle mosse,
  READY e GO) si sommano all'uscita del SID con tutti e due i filtri, come prima; il nome
  dell'avversario, che solo con i campioni si sommava a parte, resta nel volume del SID.
- MiSTer: la logica di gioco e le CPU in Verilog di prima (`mister/rtl/pong_logic.v`,
  `cpu_player.v`, il testbench `mister/sim/tb_pong_logic.v`), l'opzione `-Old` di
  `mister/sim/rv/rv.ps1` e, da `pong_params.vh`, le tabelle e i parametri che servivano solo a loro
  (restano quelli dei renderer e di `pong_top`); `P_CPU` da `trace_config.vh`. Icarus Verilog non è
  più nell'immagine di forge.
- C64: le versioni su disco (`paddws.d64`) e in `.prg` dal pacchetto `-c64.zip`, con
  `tools/make_d64.py`, il caricamento delle voci da disco e il salvataggio della classifica con il
  KERNAL: resta la cartuccia EasyFlash `paddws.crt`. Il `.prg` si assembla ancora per il banco di
  prova; `c64/shot.ps1` avvia sempre la cartuccia (opzione `-Write` per tenere la flash scritta).
- Gioco Rust: le musiche registrate in OGG (`assets/sounds/sid/*.ogg`) e `tools/encode_sid_songs.py`,
  sostituite dal SID in tempo reale; `soundfile` dalle dipendenze di sviluppo Python.
- MiSTer: `clean.bat` e `rtl/pll/pll_0002_q13.qip` del template, non usati.

## [3.1.0] - 2026-10-28

### Aggiunto
- Supporto per monitor 4:3 e qualsiasi altro formato: con `resolution.width = 0` (nuovo
  default) il campo prende le proporzioni dello schermo (640×480 su 4:3, 853×480 su 16:9).
- Versioning: changelog, tag git, script di rilascio, versione mostrata nel menu e nel log.

### Modificato
- Lo splash viene ritagliato invece che deformato su schermi con proporzioni diverse.
- Il record in singolo (`TOP`) è più grande, leggibile anche con il filtro CRT, e centrato
  sul punteggio.

## [3.0.0] - 2026-10-28

Riordino completo del progetto e motore riscritto.

### Aggiunto
- Package `paddws` con logica di gioco pura in `paddws/core`, test pytest, `pyproject.toml`.
- Fisica a passo fisso (240 Hz) con interpolazione, un aggiornamento per frame presentato,
  rilevamento del vsync ignorato dal driver, sincronizzazione GPU adattiva.
- Filtro CRT a risoluzione interna limitata (720p), voce CRT nel menu.
- Pausa (`P`), attesa alla battuta, opzioni da riga di comando, servizio systemd per il Pi.

### Corretto
- Punteggio in singolo (mancare la palla dava punti, il record non si aggiornava).
- Encoder rotativi di nuovo funzionanti in menu e in partita.
- Schermo intero con proporzioni corrette, scaling HiDPI su Windows.
- Lampo bianco al punto, palla che attraversava le racchette veloci, suono del boost in avanti.
- Contesto OpenGL ES su Raspberry Pi (OpenGL 3.3 non disponibile).

## Versioni precedenti

Ricostruite dalle cartelle di backup in `archive/` (date indicative).

- **2.7** (2025-07) – porting su Arcade con filtro CRT a shader (`archive/v2.7-arcade-original`).
- **2.6** (2025-07) – regolazione del rumore CRT e delle modalità video.
- **2.5** (2025-07) – effetto CRT di pixelazione al posto del bagliore.
- **2.4** (2025-07) – effetti CRT software (`crt_effects.py`).
- **2.3** (2025-07) – taratura dell'accelerazione rapida e del boost in avanti.
- **2.2** (2025-07) – boost in avanti nella modalità EVO.
- **2.1** (2025-07) – scaling automatico sulla risoluzione e configurazione JSON.
- **2.0** (2025-07) – accelerazione progressiva delle racchette e doppio tocco.
- **1.8** (2021-11) – aggiornamento alle nuove API di pygame-menu, build PyInstaller.
- **1.7** (2020-12) – collisioni e punteggio in funzioni dedicate, taratura di palla e racchette.
- **1.6** (2020-08) – loop di menu e di gioco separati, spegnimento del Pi dal menu.
- **1.5** (2020-08) – versione per Raspberry Pi con encoder rotativi.
- **1.1 – 1.4** (2020-08) – prime versioni pygame: menu, modalità CLASSIC ed EVO, suoni, splash.

[Non rilasciato]: https://github.com/Schermobianco/PADD/compare/v4.10.1...HEAD
[4.10.1]: https://github.com/Schermobianco/PADD/compare/v4.10.0...v4.10.1
[4.10.0]: https://github.com/Schermobianco/PADD/compare/v4.9.0...v4.10.0
[4.9.0]: https://github.com/Schermobianco/PADD/compare/v4.9.0-beta.4...v4.9.0
[4.7.1]: https://github.com/Schermobianco/PaddWS/compare/v4.7.0...v4.7.1
[4.7.0]: https://github.com/Schermobianco/PaddWS/compare/v4.6.5...v4.7.0
[4.6.5]: https://github.com/Schermobianco/PaddWS/compare/v4.6.4...v4.6.5
[4.6.4]: https://github.com/Schermobianco/PaddWS/compare/v4.6.3...v4.6.4
[4.6.3]: https://github.com/Schermobianco/PaddWS/compare/v4.6.2...v4.6.3
[4.6.2]: https://github.com/Schermobianco/PaddWS/compare/v4.6.1...v4.6.2
[4.6.1]: https://github.com/Schermobianco/PaddWS/compare/v4.6.0...v4.6.1
[4.6.0]: https://github.com/Schermobianco/PaddWS/compare/v4.6.0-dev...v4.6.0
[4.5.0]: https://github.com/Schermobianco/PaddWS/compare/v4.4.1...v4.5.0
[4.4.1]: https://github.com/Schermobianco/PaddWS/compare/v4.4.0...v4.4.1
[4.4.0]: https://github.com/Schermobianco/PaddWS/compare/v4.3.0...v4.4.0
[4.3.0]: https://github.com/Schermobianco/PaddWS/compare/v4.2.0...v4.3.0
[4.2.0]: https://github.com/Schermobianco/PaddWS/compare/v4.1.1...v4.2.0
[4.1.1]: https://github.com/Schermobianco/PaddWS/compare/v4.1.1-beta.5...v4.1.1
[4.1.0]: https://github.com/Schermobianco/PaddWS/compare/v4.1.0-beta.2...v4.1.0
[4.0.1]: https://github.com/Schermobianco/PaddWS/compare/v4.0.0...v4.0.1
[4.0.0]: https://github.com/Schermobianco/PaddWS/compare/v4.0.0-beta.22...v4.0.0
