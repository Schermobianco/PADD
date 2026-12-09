# Come si gioca

[← README](../../README.md) · [<img src="../flags/it.svg" alt="" height="14"> **Italiano**](come-si-gioca.md) · [<img src="../flags/gb.svg" alt="" height="14"> English](../en/how-to-play.md)

- [L'attract e la partita](#lattract-e-la-partita)
- [Modalità](#modalità) e [bonus di NEXT](#bonus-di-next)
- [Tipi di racchetta](#tipi-di-racchetta-next)
- [Mosse speciali](#mosse-speciali-next)
- [NEXT: la scalata](#next-la-scalata)
- [Suono](#suono)
- [Comandi](#comandi)
- [Funzioni per versione](#funzioni-per-versione)
- [Schermate](#schermate)

## L'attract e la partita

All'accensione parte l'attract: auto-test e titolo (PADD e strisce fermi fin dal primo istante, con NEXT che si scrive sotto nel tipo
di partita NEXT) con la pallina che rimbalza su tutto ciò che è nero, la classifica e una partita dimostrativa, CPU contro CPU, nella modalità
scelta (nel menu sul PC, nell'OSD sul MiSTer; sul C64 non c'è), con il nome della modalità al
centro. In NEXT si vede l'avversario di un livello a caso della scalata. Sul PC, nel browser e sul
MiSTer, un giro sì e uno no, dopo il titolo c'è l'introduzione della storia (vedi
[La storia di PADD](storia.md)).

Con un gettone, o in Free Play, Start apre il menu (sul MiSTer avvia subito la partita con le
opzioni dell'OSD); ogni partita costa un credito, anche in due. La partita comincia dopo un conto
alla rovescia di 3 secondi. Dal menu si scelgono modalità (**GAME TYPE**: CLASSIC, EVO o NEXT),
in CLASSIC ed EVO i giocatori (**PLAYERS**: TWO e VS CPU, più ONE in CLASSIC; in NEXT la voce non
c'è), difficoltà e le altre opzioni, raggruppate in pagine: **CRT EFFECTS** (il filtro CRT, il tipo,
completo o LIGHT per le schede più lente, e le sue regolazioni), **VIDEO** (luminosità del bianco, ZOOM, in NEXT BACKGROUND, LASER FIELD, GLASS, GLASS REFLEX e STANDS, SCREEN SHAKE, schermo
intero, punteggi, FPS), **AUDIO** (volumi della musica e degli effetti, suoni dell'attract) e, dove ci
sono il mouse o gli encoder del cabinato, **CONTROLS** (MOUSE SPINNER, SWAP MICE e SENSITIVITY); BACK o Esc
tornano al menu. Le scelte restano per la volta dopo. La prima volta il
gioco parte in NEXT (sul C64 a ogni accensione). Se si torna al menu durante una partita,
**RESUME** la riprende.

## Modalità

- **CLASSIC**: Pong classico, 1 o 2 giocatori. In due vince chi arriva per primo a 11; in singolo
  si gioca contro un muro con 3 palle, ogni rimbalzo vale un punto e `TOP` è il record.
- **EVO** (2 giocatori): colpire la palla nell'area grigia al centro della racchetta la potenzia
  (l'area si restringe a ogni boost); lo scatto in avanti intercetta la palla e la rilancia.
- **NEXT**: la modalità arcade, come in un picchiaduro. Da soli si sale la scalata contro 7
  avversari CPU, e un secondo giocatore può entrare quando vuole a sfidare chi sta giocando (vedi
  [sotto](#next-la-scalata)). Le partite sono Classic con lo scatto in avanti e i bonus: prima
  ognuno sceglie la sua racchetta e 3 bonus su 6; le capsule partono dalla mezzeria e si raccolgono
  toccandole con la racchetta, poi si scelgono e si attivano dalla riserva in alto. Un bonus
  attivato che aspetta il suo momento (per esempio SMASH fino al prossimo tiro) resta al suo posto
  nella riserva e lampeggia finché non si usa: occupa il posto, e con la riserva piena le capsule
  passano oltre.
- **VS CPU**: da soli contro il computer in CLASSIC ed EVO (menu **PLAYERS: VS CPU**); la bravura
  della CPU segue la difficoltà.

### Bonus di NEXT

Prima della partita ognuno sceglie 3 bonus su 6 (su PC, web e MiSTer nella schermata arcade
**PICK 3 BONUSES**, con i tre slot scelti in basso e una breve descrizione del bonus sotto il
cursore). Ogni capsula mostra il simbolo del suo bonus:

| bonus | effetto |
|:---:|---|
| <img src="../icons/teleport.png" alt="" width="40" height="40"><br>**TELEPORT** | quando la palla in arrivo supera la metà campo, la racchetta si scompone a righe e si ricompone nel punto in cui arriverà la palla, in tempo per prenderla; da lì fino al colpo lo scatto non si usa |
| <img src="../icons/smash.png" alt="" width="40" height="40"><br>**SMASH** | il prossimo tiro parte più veloce e angolato, lontano dall'avversario |
| <img src="../icons/slow.png" alt="" width="40" height="40"><br>**SLOW** | la palla perde un terzo della velocità finché chi l'ha usato non la colpisce: allora riparte alla velocità di prima |
| <img src="../icons/curve.png" alt="" width="40" height="40"><br>**CURVE** | il prossimo tiro curva, e la curva si inverte a ogni rimbalzo |
| <img src="../icons/ghost.png" alt="" width="40" height="40"><br>**GHOST** | dopo il prossimo tiro la palla si vede solo a lampi |
| <img src="../icons/steer.png" alt="" width="40" height="40"><br>**STEER** | dopo il prossimo tiro i comandi su e giù guidano la palla, con una sterzata limitata, fino a 3/4 del campo (segnati in giallo sui bordi); intanto la racchetta resta ferma |
| <img src="../icons/super.png" alt="" width="40" height="40"><br>**SUPER** | raro, solo dalle capsule: tiro velocissimo, con un'animazione a caso tra racchetta che ruota, hit-stop e cometa che spacca la rete |
| <img src="../icons/bullet.png" alt="" width="40" height="40"><br>**BULLET** | raro, solo dalle capsule (circa una su 16): bullet time difensivo. Una volta attivato resta armato (il bordo giallo della racchetta lampeggia) finché la palla non entra nella propria metà campo, diretta verso di sé; allora, con un'entrata graduale, tutto rallenta tranne la propria racchetta: la racchetta avversaria, le capsule e i colpi del BLASTER avversario vanno a metà velocità, la palla (anche con CURVE e STEER) tanto più piano quanto più è veloce, da un quarto in meno se è lenta a sette ottavi in meno se è velocissima, fino alla ribattuta o al punto. Il resto del gioco diventa grigio e sfocato (sul MiSTer con bordi sfumati, sul C64 solo grigio) e la palla lascia una scia di immagini. Se si subisce un punto prima che scatti, il bonus non si consuma; se ne usa uno alla volta |

## Tipi di racchetta (NEXT)

Prima dei bonus ognuno sceglie la sua racchetta (ogni avversario della scalata ha la sua). Ogni tipo ha un vantaggio, un piccolo prezzo e l'astronave del suo personaggio, vista dall'alto, che lo fa
riconoscere in partita (nell'immagine le racchette sono in proporzione; sul C64 i disegni sono fermi).
La faccia che colpisce resta un bordo dritto, alto quanto la racchetta. Su PC e MiSTer i motori
fanno fuoco e, allo scatto in avanti, si accendono i booster: un lampo agli ugelli e un getto che
parte da dove era la racchetta e si accorcia in un quarto di secondo. Nella scelta della racchetta
e nello schermo VS, su PC (versione nativa) e MiSTer, ogni astronave mostra anche la sua mossa
tipica (capsula di ARCADE, riflesso corazzato di TITAN, martellata con onda rossa di HAMMER,
virata inclinata di TWIST, doppia raffica laser di BLASTER, scatto lungo con sagome di RUSH, muro
a 5 settori di GUARDIAN e cambio di forma di OMEGA). I tipi sono bilanciati perché
ognuno vinca circa metà dei punti contro la racchetta normale.

![I sette tipi di racchetta, in proporzione, con i loro segni](../icons/paddles.png)

Le astronavi, come compaiono nella schermata THE END del finale:

| | | |
|:---:|:---:|:---:|
| <img src="../../assets/ships/arcade.png" alt="ARCADE" width="260"><br>**ARCADE** | <img src="../../assets/ships/titan.png" alt="TITAN" width="260"><br>**TITAN** | <img src="../../assets/ships/hammer.png" alt="HAMMER" width="260"><br>**HAMMER** |
| <img src="../../assets/ships/twist.png" alt="TWIST" width="260"><br>**TWIST** | <img src="../../assets/ships/blaster.png" alt="BLASTER" width="260"><br>**BLASTER** | <img src="../../assets/ships/rush.png" alt="RUSH" width="260"><br>**RUSH** |
| <img src="../../assets/ships/guardian.png" alt="GUARDIAN" width="260"><br>**GUARDIAN** | | |

| tipo | vantaggio | prezzo |
|---|---|---|
| **ARCADE** | più capsule: partono ogni 3-4 s invece di 4-5 e due su tre vanno a lui (se l'avversario non è ARCADE); pausa più breve tra due bonus; con la riserva vuota un doppio clic su USE (entro 0,4 s) chiama subito una capsula verso di sé, se non ne sta già arrivando una | più corta (0,8) |
| **TITAN** | più alta (1,2) | più lenta (0,8) |
| **HAMMER** | i tiri partono più veloci (×1,4); con lo scatto che intercetta la palla i due boost si moltiplicano (×1,5 × 1,4 = ×2,1) | lenta (0,75) |
| **TWIST** | passa alla palla tre quarti della sua velocità verticale, fino a circa 60 gradi: colpendo in movimento si dà angolo; si inclina con la velocità | — |
| **BLASTER** | un po' più alta (1,1) e spara due fasci laser verdi dai cannoni alari: caricatore di 6 colpi, mostrato dal verde dell'astronave, che si spegne dall'alto a ogni colpo (si ricarica 3 s dopo il primo colpo); tenendo premuto il tasto i colpi vicini diventano un raggio continuo. I colpi raccolgono le capsule, anche quelle dirette all'avversario, e se prendono la racchetta avversaria la rallentano per 3 s: mezzo secondo a un quarto della velocità, poi a metà per 2,5 s (intanto la racchetta lampeggia di verde); finito il rallentamento ci sono 3 s di immunità allo stordimento, in cui un nuovo colpo (come un colpo mentre è già rallentata) rallenta solo a metà senza stordire di nuovo | niente scatto in avanti: spara con quel tasto |
| **RUSH** | scatto in avanti più lungo (×1,5), che prende la palla più spesso; dalla posizione avanzata i tiri partono più veloci (×1,15, anche lo scatto che intercetta la palla) e più vicini all'avversario; la racchetta avanzata è anche più rapida (×1,15) | più corta (0,85) |
| **GUARDIAN** | un muro a 5 settori dietro la racchetta, uno per partita: ogni palla mancata rimbalza sul settore all'altezza della palla, che poi sparisce | più corta (0,8) |

Con l'encoder (o con paddle e spinner sul MiSTer) i tipi più lenti seguono la manopola, ma con una
velocità massima. I valori sono nella sezione `next.paddles` della
[configurazione](configurazione.md).

## Mosse speciali (NEXT)

Mosse da picchiaduro che si fanno con un gesto del controllo. Sono sempre accese nelle partite
NEXT e nella demo dell'attract; sono le stesse per tutti i tipi di racchetta. Prima della partita la schermata
**HOW TO PLAY**, in pixel art come nei giochi Neo Geo, le presenta: il comando del controllo in uso
(tastiera, gamepad o stick arcade, spinner del cabinato, mouse o touch) si accende passo dopo passo,
la palla parte con l'effetto della mossa, e sotto ci sono il costo e i comandi dei bonus. Start (o
il clic, o un tocco) la salta; nella scalata compare solo prima del primo livello (e prima di ogni
allenamento).

La barra accanto alla riserva si riempie giocando: un po' a ogni colpo, il doppio con lo scatto
che intercetta la palla, di più quando si subisce un punto; non si svuota tra un punto e l'altro.
La barra ha due settori e una mossa ne spende quanti ne sono pieni: con mezza barra parte la mossa
normale, con la barra piena la **MAX**, più forte. Si può usare subito o aspettare la MAX,
rischiando che la palla giusta non torni. Quando una mossa è pronta la barra diventa gialla.
Armata la mossa, la barra resta com'è e lampeggia, bianca per STRAIGHT SHOT e gialla per RISING
STRIKE; si paga quando il tiro parte, e se prima arriva un punto la mossa si perde ma la barra
resta. Una
mossa alla volta, non durante la battuta e non con un bonus armato (e mentre una mossa è armata
non si attivano bonus).

| mossa | effetto |
|---|---|
| **STRAIGHT SHOT** | il prossimo tiro parte dritto, senza angolo, a una volta e mezza la spinta del colpo (il doppio la MAX); vale un tiro solo, e si perde se l'avversario lo intercetta con lo scatto |
| **RISING STRIKE** | il prossimo tiro parte dritto, più veloce (×1,25, la MAX ×1,5), e, passati i 5/8 del campo (i 7/8 la MAX), s'impenna di colpo a 45° lontano dalla racchetta avversaria: inganna chi si era già messo sulla traiettoria |

Anche a inizio scambio una mossa non parte lenta: al colpo la palla va almeno ai 3/4 della velocità
massima della difficoltà con STRAIGHT SHOT (che poi la moltiplica: la MAX parte almeno a una volta e
mezza la massima) e ai 5/8 con RISING STRIKE.

| comando | STRAIGHT SHOT | RISING STRIKE |
|---|---|---|
| tastiera | giù, su + scatto | su, giù + scatto |
| joystick (MiSTer, gamepad e stick arcade su PC, Raspberry e web) | ↓ ↘ → + **A** (→ = verso l'avversario) | → ↓ ↘ + **A** |
| joystick (C64) | ↓ ↘ → + fuoco (→ = verso l'avversario) | → ↓ ↘ + fuoco |
| encoder, paddle, spinner | la manopola gira veloce in giù e torna su, poi click (**A**) | gira veloce in su e torna giù, poi click (**A**) |
| mouse come spinner (PC e web) | il mouse scorre veloce in giù e torna su, poi clic sinistro | scorre veloce in su e torna giù, poi clic sinistro |
| touch (telefoni e tablet) | il dito che muove la racchetta scorre veloce in giù sullo schermo e torna su, poi un tocco con un secondo dito | lo stesso dito scorre veloce in su e torna giù, poi un tocco con un secondo dito |

Le direzioni vanno date entro 0,3 s l'una dall'altra e lo scatto entro 0,25 s dall'ultima. Lo
scatto che chiude il gesto diventa la mossa solo se la mossa può partire; altrimenti resta uno
scatto normale. Anche la CPU usa le mosse, quando è già sulla palla, e di solito aspetta la MAX;
quando un RISING STRIKE s'impenna, le serve il suo tempo di reazione per accorgersene, come a una
persona.

Sul C64 il fuoco che chiude la mezzaluna usa la mossa se può partire, altrimenti il bonus
selezionato (lo scatto è il joystick verso l'avversario); con i paddle la mossa si fa con la manopola (giù veloce e su, o su veloce e giù) e il click, e non c'è
la schermata HOW TO PLAY. Barra (anche il lampeggio della mossa armata) e suoni ci sono; la scritta della mossa
compare solo quando parte (il suo nome, giallo, nella metà di chi la tira), le voci urlate no (vedi [c64/README.md](../../c64/README.md)).

## NEXT: la scalata

Chi gioca NEXT da solo sale la scalata contro 7 avversari CPU (sul MiSTer OSD *Game type: NEXT*).
Si scelgono una volta racchetta e bonus, poi ogni livello presenta il suo avversario: un tipo di
racchetta diverso per livello, i suoi 3 bonus e una CPU sempre più forte, dall'ARCADE del primo
livello al GUARDIAN del boss finale. Ogni avversario entra a modo suo, mostrando quello che sa fare
(l'ARCADE prende al volo una raffica di capsule, il TITAN cresce dal pavimento, il BLASTER accende il
suo nome a colpi, il GUARDIAN si costruisce il muro...; sul C64 le stesse entrate a caratteri, più
semplici). Le partite sono NEXT a 5 punti. Sul PC, nel browser e sul MiSTer prima dello schermo VS
c'è la scheda dell'avversario: il suo cielo, il ritratto, mestiere e casa e la sua frase, scritta
lettera per lettera (Start la salta). La storia dei personaggi è in [La storia di PADD](storia.md).

Sul PC, nel browser e sul MiSTer ogni avversario ha il suo sfondo, nel suo colore e sempre scuro e lento perché
palla e racchette si leggano: stelle che scorrono (ARCADE), una galassia a spirale (TWIST),
asteroidi illuminati di rosso (HAMMER), un pianeta gigante con la luna (TITAN), una flotta di
incrociatori a cuneo (BLASTER), l'iperspazio (RUSH), uno scudo di esagoni che ondeggia a ogni colpo
(GUARDIAN) e, per OMEGA, un disturbo come quello di un televisore, con guasti di un attimo, che
cambia colore quando OMEGA cambia forma. **BACKGROUND** nel menu ne regola l'intensità (0, 25, 50,
75, 100%; 0 = nessuno sfondo; sul MiSTer *Background* nella pagina *Graphics* dell'OSD, con
*Off* al posto di 0). Con **LASER FIELD** (sul MiSTer *Laser field*) acceso mezzeria e punteggi prendono il colore
dell'avversario e si compongono durante il conto alla rovescia: una penna laser disegna la mezzeria
dall'alto in basso lasciando scintille, poi passa sui punteggi; riquadri dei bonus e barre delle
mosse restano bianchi. Spento, il campo resta bianco come sempre. Sul C64 c'è il campo al laser
(**LASER FIELD** nella pagina **GRAPHICS** del menu) ma non gli sfondi, e il campo si compone senza
penna: la mezzeria compare una cella alla volta, i punteggi una colonna alla volta, poi il lampo.

Sul PC e nel browser con **GLASS** acceso, sul MiSTer con *Glass* nell'OSD (e uno sfondo), il campo
è una lastra di vetro nello spazio: a inizio partita, alla fine del conto alla rovescia, un riflesso
di luce diagonale lo attraversa una volta, e mezzeria, racchette, palla e punteggi ci si riflettono,
tenui e a retino. GLASS ha tre valori: **OFF**, **CRACKS** (solo il passaggio di luce e le crepe dei
colpi MAX, senza riflessi: per le schede lente come il Raspberry Pi 2) e **FULL** (tutto).
**GLASS REFLEX** (*Glass reflex* sul MiSTer) regola l'intensità del riflesso: 50%, 100% (di
partenza), 150% o 200%. Con **STANDS** (*Stands* sul MiSTer), anche senza il vetro, lungo il bordo in basso, nella scalata, nelle
sfide, nelle partite online e nella demo di NEXT galleggiano due navi tribuna col pubblico, tenute
in posizione da piccoli razzi di manovra; a ogni punto il pubblico esulta con un boato e fa la ola
dal lato di chi ha segnato. Le partite NEXT a due giocatori fuori dalla scalata hanno lo sfondo, la
musica, il campo al laser di un avversario a caso e il vetro, senza le tribune né il loro boato.
Sul C64 le tribune non ci sono, ma nelle partite NEXT il pubblico si sente: a ogni punto un boato
con gli applausi, sull'unico SID.

- **Punti arcade**: colpi, scatti riusciti, SUPER e punti segnati, con un moltiplicatore che sale
  negli scambi lunghi (fino a ×8); a ogni livello vinto un premio, più un premio doppio per la
  partita perfetta, se l'avversario non ha fatto punti.
- **Continue**: perso un livello, 10 secondi per inserire un gettone (o premere Start in Free
  Play) e riprovare lo stesso livello, con i punti da zero.
- **Classifica**: i 10 migliori con le iniziali; a schermo, anche nell'attract, si vedono i primi 8,
  e un 9° o 10° posto appena fatto compare nell'ultima riga con il suo numero. Si accende con una
  palla che scende fra le righe e i punti che contano (sul C64 e sul MiSTer le cifre girano e si
  fermano una alla volta); su PC, web e MiSTer il primo posto ha la corona oro, ogni livello ha un
  badge nel colore dell'avversario raggiunto e il posto appena inserito spicca su una fascia
  giallo-arancio a scacchiera con stelline e riflesso (sul C64 ha le racchette ai lati e il riflesso
  giallo). Sul PC si salva in
  `padd_scores.json` accanto alla configurazione, nel browser nel `localStorage`, sul C64 nella
  flash della cartuccia; sul MiSTer nella SD (`PADD.nvm`, da solo con l'OSD *Autosave scores*
  o con *Save settings*), se il core è avviato dal `.mra`.
- **Nuovo sfidante**: durante la presentazione di un livello, la partita
  contro la CPU o il livello superato, un secondo giocatore con un credito (o in Free Play) preme
  il suo Start (sul PC `2`, o `1` se il campione gioca a destra) e compare **HERE COMES A NEW
  CHALLENGER!**. Sul touch tiene il dito per un secondo nella metà libera, e in partita dietro la
  racchetta della CPU, dove c'è la scritta P2 HOLD HERE. Lo sfidante sceglie racchetta e bonus e si
  gioca una sfida a 5 punti: chi vince riprende il livello contro la CPU dal suo lato, con un premio
  pari a quello del livello (il campione lo aggiunge ai suoi punti, lo sfidante parte da lì); chi
  perde scrive le iniziali se entra in classifica, e può rientrare subito. Per giocare in due fin
  dall'inizio basta entrare nella presentazione del primo livello; con due crediti (o in Free Play)
  c'è anche lo Start del giocatore 2 nell'attract (sul PC `2` o il secondo gamepad, sul Deck la sua
  manopola): sul MiSTer parte subito la sfida, sul PC si passa dal menu e PLAY comincia con la
  sfida (sul C64 non c'è). Sul PC il giocatore 2 può entrare anche nel menu (PLAY diventa
  **P1 VS P2**) e nelle scelte di racchetta e bonus prima della prima partita, con il suo Start o
  il clic del suo mouse o della sua manopola. Le sfide vinte di fila dal
  campione contano: **n WINS** compare a fine sfida dalla parte di chi ha vinto e nelle
  presentazioni dalla sua parte (chi batte il campione riparte da 1).
- **Finale**: battuto l'ultimo avversario arrivano CONGRATULATIONS e la voce "YOU WIN!", la
  sfilata dei sette avversari con il timbro DEFEATED (sul MiSTer la racchetta battuta si spegne),
  il punteggio finale con il premio del
  campione (la vittoria dell'ultimo livello, più la partita perfetta), "YOU ARE THE PADD
  CHAMPION" con i fuochi d'artificio, tra cui passa l'astronave del campione, che rallenta, carica e
  salta nell'iperspazio, il finale del personaggio scelto (un'illustrazione e due o tre righe, sul
  PC, nel browser e sul MiSTer), i titoli di coda e THE END con l'illustrazione della sua astronave, in
  circa un minuto, con una
  musica tutta sua; poi le iniziali. Start lo salta. La voce "YOU WIN!" si sente anche a ogni
  partita vinta contro la CPU. Se chi vince non ha lasciato neanche un punto all'avversario, al posto
  di YOU WIN (o di GAME OVER, in due) compare PERFECT, urlato dalla voce.
- **OMEGA**: chi sale la scalata a HARD o EXPERT dal primo livello senza usare continue, battuto
  il GUARDIAN non va al finale: scatta l'allarme WARNING! e arriva OMEGA, il boss segreto ("IT
  BECOMES THEM ALL"). Comincia come ARCADE e a ogni punto che subisce diventa l'avversario
  successivo della scala, fino al GUARDIAN: un lampo bianco, il nome della forma nuova per un
  secondo, la sua racchetta, i suoi bonus e la sua sezione della canzone. La rete segue il basso
  della musica. Si gioca a 7 punti, senza continue né sfidanti. Se lo batti prendi 50.000 punti (più
  il premio della partita perfetta) e gli si stacca la spina per riavviarlo: la spina salta via
  dalla presa con una scintilla e il suo rack, che governava anche le camere stagne, finisce alla
  deriva nello spazio e si spegne pezzo per pezzo fino all'occhio (sul C64 le due illustrazioni
  sono ferme e il rack si spegne in un colpo, a celle); il finale si chiude con OMEGA DEFEATED; in classifica il livello è ALL+. Se perdi vedi il finale
  normale.
- **Allenamento**: arrivati al finale almeno una volta, in NEXT il menu ha anche **OPPONENT** (sul
  MiSTer *Opponent* nell'OSD, sul C64 la riga al posto di PLAYERS). LADDER è la scalata; con uno dei
  sette avversari si gioca una partita sola contro di lui, con la sua racchetta, i suoi bonus e la
  sua CPU alla difficoltà del menu, senza punti, classifica, continue né sfidanti. Battuto OMEGA,
  anche lui è fra gli avversari, dopo il GUARDIAN (sul MiSTer *Opponent: Secret*, che senza lo
  sblocco non cambia niente). Gli sblocchi restano salvati: sul PC nella configurazione
  (`game.training`, `game.training_omega`, `game.jukebox`), nel browser nel `localStorage`, sul
  MiSTer nel file della classifica, sul C64 nella flash della cartuccia.
- **Jukebox**: battendo OMEGA, o scrivendo BAS come iniziali in classifica, il menu ha anche
  **JUKEBOX** (sul MiSTer la voce *Jukebox* dell'OSD, che compare solo sbloccata). Suona i temi
  dei sette avversari, il finale e OMEGA. Su PC, web e MiSTer ogni brano ha la sua stanza: lo
  sfondo animato del suo avversario, il ritratto, il nome e le tre voci del SID come tracce di
  oscilloscopio nel colore del personaggio (OMEGA nel suo viola, con la sezione che suona); sul C64
  tre oscilloscopi affiancati. Su e giù cambiano brano, il fuoco lo ferma e lo fa ripartire, Esc
  (sul C64 RUN/STOP) torna al menu. Sul C64 le onde si ricostruiscono da quello che il player
  scrive nel SID.
- **Voce**: nella presentazione una voce digitalizzata "da SID" annuncia il nome dell'avversario
  (su C64 e MiSTer con il trucco del registro del volume del SID; sul C64 dalla cartuccia). Su PC,
  web e MiSTer la stessa voce dice anche il nome della racchetta appena confermata nella scelta,
  sopra la musica, che non si ferma: la dice un secondo SID, come le voci urlate della partita.
- **Musiche degli avversari**: in partita contro la CPU ogni avversario ha il suo tema, sulle prime
  due voci del SID (la terza resta agli effetti); la sfida tra due giocatori suona il tema di un
  avversario a caso. Si spengono con **MUSIC VOLUME: 0%** nel menu
  (sul MiSTer *Music volume: 0%*, che spegne tutte le musiche); sul C64 il tema arriva con la voce,
  dalla cartuccia.

La scala cresce piano nella prima metà e si fa dura nella seconda: con il joystick a NORMAL chi gioca
bene vince quasi sempre i primi quattro livelli e batte il boss circa una volta su due. La difficoltà del menu sposta la velocità della palla e la bravura
degli avversari: a HARD ognuno gioca come quello dopo di lui, a EXPERT come quello due posti dopo
(il GUARDIAN ha due livelli in più tutti suoi), a EASY come quello prima. Chi la finisce con un
gettone a NORMAL trova la sfida vera a HARD ed EXPERT; con spinner o paddle conviene comunque
salire.

## Partita online

Nella versione web la voce **ONLINE** del menu fa giocare due persone da due posti diversi, ognuna
nel suo browser. La partita è una sfida di NEXT ai 5 punti: ognuno sceglie racchetta e bonus sul
suo schermo e vede le scelte dell'altro.

- **QUICK MATCH** cerca un giocatore che sta aspettando; se non c'è nessuno, aspetta il prossimo.
- **PUBLIC ROOMS** mostra le stanze pubbliche in attesa, con il nome della stanza e il nome e la
  bandiera di chi l'ha aperta. **CREATE A ROOM** ne apre una nuova e le dà un nome.
- **CREATE PRIVATE ROOM** apre una stanza con un codice di quattro lettere. L'altro giocatore entra
  con **JOIN WITH CODE**, oppure aprendo il link della pagina, che contiene il codice.
- **NAME** e **COUNTRY** sono il nome (fino a 8 lettere e cifre) e la nazione con cui gli altri ti
  vedono. Con COUNTRY su AUTO la nazione è quella da cui ti colleghi, dedotta dall'indirizzo di
  rete; si può sceglierne un'altra, o non mostrare nessuna bandiera. I nomi con parole offensive
  non sono accettati.

Il campo è quello dello schermo più stretto dei due: chi ha lo schermo più largo vede due bande ai
lati. Non c'è pausa, e Esc lascia la partita. Dopo il GAME OVER si torna alla scelta della racchetta
per la rivincita. I due browser si collegano direttamente tra loro: se una delle due reti non lo
permette, il gioco lo dice e la partita non comincia.

## Suono

Suoni e musiche passano per un **SID** (il chip del Commodore 64): sul MiSTer è quello del core C64
(OSD *Sound*: SID 8580 o SID 6581); su PC, Raspberry e web musiche, effetti e voci li suona in
tempo reale un SID scritto in Rust con lo stesso player (`rust/sid`), come il core MiSTer. Su PC,
Raspberry, web e MiSTer c'è anche un secondo SID, come nei C64 con due chip: dice le voci della
partita e fa il boato del pubblico, mentre il primo continua con musica ed effetti.

- **MUSIC VOLUME** ed **EFFECTS VOLUME** (PC, Raspberry e web; sul MiSTer *Music volume* ed
  *Effects volume* nell'OSD) regolano la musica e gli effetti
  (voci comprese) da 0% a 100%, a passi del 10%: destra e sinistra alzano e abbassano, la conferma
  (Invio, tocco, click) alza e dopo il 100% torna a 0%. Con la musica a 0% non suona nessuna
  canzone. Il volume della musica cambia subito anche per la canzone che suona; cambiando quello
  degli effetti si sente un colpo al volume nuovo.
- Sul C64 c'è un solo **VOLUME**, per musica ed effetti insieme (il SID ha un solo registro del
  volume), da 0% a 100% a passi del 10%, voci digitalizzate comprese (a 0% tacciono).
- **ATTRACT SOUND: OFF** rende muto l'attract, musica compresa, e spegne anche la musica del menu e
  delle scelte di bonus e racchetta.
- Nel browser, anche sui telefoni e sui tablet, i volumi sono quelli del PC: si abbassano dal
  menu.

Le musiche sono originali: il titolo, la presentazione dei livelli, il livello superato, il
continue, il game over, il campione e il finale; in partita solo gli effetti, tranne nella scalata di NEXT,
dove ogni avversario ha il suo tema. Il tema accelera al match point (×1,25, stesse note) e nel
bullet time rallenta di un'ottava, come un nastro a metà velocità. Alcune musiche usano il filtro
del SID (il basso di HAMMER, il titolo, TITAN, il finale) e sono pensate per l'8580.

## Comandi

### PC (Windows e Linux)

| | giocatore sinistro | giocatore destro |
|---|---|---|
| su / giù | `W` / `S` | `↑` / `↓` |
| scatto in avanti (EVO, NEXT) | `D` | `←` |
| NEXT: seleziona / attiva il bonus | `F` / `C` | `.` / `-` |
| NEXT: STRAIGHT SHOT / RISING STRIKE | `S` `W` + `D` / `W` `S` + `D` | `↓` `↑` + `←` / `↑` `↓` + `←` |
| mouse come spinner (opzione) | movimento verticale = posizione, sinistro = scatto, rotella = seleziona il bonus, destro = usa il bonus | con DOUBLE il secondo mouse, come il primo |

Doppio tocco su o giù = accelerazione rapida. `5` gettone, `Invio` / `Spazio` / `1` Start,
`P` pausa, `Esc` menu e uscita, `F11` schermo intero, `C` filtro CRT (non durante NEXT).
Il menu è una ruota: `↑` / `↓` la girano (la voce scelta resta al centro, gialla), `←` / `→`
cambiano il valore, `Invio` conferma. Nella scelta della racchetta `W` `A` `S` `D` (a sinistra) e le
frecce (a destra), come il joystick, muovono il cursore nella griglia: destra e sinistra scorrono le
racchette, su e giù passano all'altra riga; `C` / `-` conferma.

**Gamepad e stick arcade** (PC, Raspberry e web): il primo collegato è del giocatore di sinistra,
il secondo di quello di destra; se si gioca da soli con un solo gamepad, è di chi gioca. Levetta o
croce per muovere (la levetta analogica con le diagonali, per le mosse), **A** scatto e mosse
speciali, **B** seleziona e **C** (X o Y) usa il bonus, come nella HOW TO PLAY; **Start** pausa e
Start, **Select** gettone. Nei menu si usano le direzioni, **A** conferma e **B** torna indietro;
in pausa **A** riprende e **B** torna al menu. Funzionano anche gli stick arcade USB e le schede
encoder dei cabinati, che non hanno la levetta analogica (vedi
[rust/README.md](../../rust/README.md#gamepad-e-stick-arcade)).

**Mouse come spinner** (PC e web, menu **MOUSE SPINNER: SINGLE** o `mouse.spinner` nella
configurazione, spento di default): il mouse diventa la manopola del giocatore di sinistra, come
l'encoder del cabinato. Il cursore resta catturato nella finestra (su Windows si libera quando la
finestra passa in secondo piano) e il movimento verticale porta la racchetta all'altezza
corrispondente: `mouse.travel_pixels` pixel di mouse per tutta la corsa (**SENSITIVITY** nella
pagina CONTROLS: 100% sono 1000 pixel, 200% la metà). Clic sinistro = scatto in
avanti (e Start, conferma nel menu), rotella = seleziona il bonus (uno scatto o una passata è un
passo), destro (o centrale) = usa il bonus; mosse speciali come con lo spinner. Nei menu il movimento sceglie la voce e il clic la
usa. Il giocatore di destra resta sulla tastiera. Nel browser il cursore si cattura con il
Pointer Lock dopo il primo clic sulla pagina; `Esc` lo rilascia e un altro clic lo riprende.

**Due mouse** (PC Windows e Linux, menu **MOUSE SPINNER: DOUBLE** o anche `mouse.two_mice`): con due
mouse collegati, o il trackpad del portatile e un mouse, ognuno fa da manopola di un giocatore,
con i suoi tasti; sul trackpad il tocco è lo scatto, il tocco con due dita usa il bonus e lo
scorrimento a due dita lo seleziona. Il centrale qui non conta: il software di certi mouse lo
rimanda a Windows senza dire da quale mouse arriva. Il primo che si muove (o fa clic) è del giocatore di sinistra, il secondo di
quello di destra; **SWAP MICE** nel menu li scambia. Su Linux serve il permesso di leggere i
dispositivi di `/dev/input` (gruppo `input`: nell'immagine del Deck c'è già). Nel browser non si
può: il browser fonde tutti i mouse in uno.

### Cabinato Raspberry Pi

Encoder rotativi: rotazione = posizione della racchetta, click = scatto, click lungo = menu; nel
menu la manopola gira la ruota. Collegamenti in [deploy/raspberry/README.md](../../deploy/raspberry/README.md).

### Telefoni e tablet

La versione web, in orizzontale (in verticale chiede di ruotare il dispositivo). Da soli o contro
la CPU tutto lo schermo è del giocatore; in due ognuno ha la sua metà.

- la racchetta segue il dito, all'altezza del dito; con STEER il dito sopra o sotto la racchetta
  ferma sterza la palla;
- un secondo dito, mentre il primo tiene la racchetta, fa lo scatto in avanti;
- mosse speciali: il dito della racchetta scorre veloce in giù e torna su (o in su e torna giù),
  poi un tocco del secondo dito;
- NEXT: un tocco su una capsula della propria riserva in alto usa subito quel bonus;
- menu: si trascina la ruota col dito, un tocco sulla voce al centro la cambia o la usa;
- scelta dei bonus: si toccano i tre bonus (un altro tocco li toglie), poi OK in cima alla colonna;
- scelta della racchetta: un tocco sulla riga la mostra, poi OK in cima alla colonna la sceglie;
- nell'attract un tocco vale come Start;
- nuovo record: le iniziali si scrivono toccando le lettere della tastiera a schermo, DEL toglie
  l'ultima;
- pausa: un tocco sul simbolo ❚❚ in cima alla linea centrale; in pausa si tocca per riprendere o
  su MENU (nel menu RESUME riprende la partita);
- NEXT: lo sfidante entra tenendo il dito per un secondo dietro la racchetta della CPU (P2
  HOLD HERE).

Il primo tocco porta a schermo intero (Android, iPad) e lo schermo resta acceso; su iPhone lo
schermo intero si ottiene installando il gioco come app. La pagina
[install.html](https://schermobianco.github.io/PADD/install.html) ha il pulsante **INSTALLA**
(Chrome, Edge, Android) e spiega i passaggi su iPhone e iPad (*Condividi → Aggiungi alla schermata
Home*); si può fare anche dal menu del browser (*Installa app*). Una volta aperto, il gioco parte
anche senza rete. Con la rete prende sempre l'ultima versione.
L'audio parte al primo tocco. Nel browser del computer il mouse fa da dito (o da spinner) e
tastiera e gamepad funzionano come su PC. Le preferenze del menu e la classifica restano nel
browser (`localStorage`).

Sullo schermo di un telefono pallina e racchette sono sottili: **ZOOM** nel menu (125% o 150%) le
fa più spesse; il campo e l'altezza delle racchette restano gli stessi.

### MiSTer

Joystick su/giù (oppure paddle o spinner), **A** scatto in avanti, **B** rapido, **X** / **Y**
seleziona e usa il bonus (NEXT), **Start**, **Select** gettone; da tastiera `5` e `1`. Le mosse
speciali si fanno con le mezzelune del joystick + **A**. Le opzioni sono nell'OSD: nella prima
pagina modalità, giocatori o avversario, jukebox, Free Play, difficoltà e salvataggio della
classifica; poi le pagine *Graphics* (luminosità del bianco, punteggi dritti o verso i giocatori,
sfondo, campo al laser), *Audio* (volumi di musica ed effetti, suoni dell'attract, SID 8580 o
6581), *Controls* (joystick, paddle o spinner e la sua velocità) e *Video*. Dettagli in [mister/README.md](../../mister/README.md).

### Commodore 64

Versione in assembly 6502 che gioca la stessa partita del core Rust, bit per bit: un tick per
frame (50 Hz, sull'NTSC 60), campo di 320×200 pixel, musiche ed effetti sul SID vero. La cartuccia EasyFlash `padd-horizontal-pal.crt`, o `padd-horizontal-ntsc.crt` per i C64 NTSC (C64 Ultimate, EasyFlash vera scritta con EasyProg, VICE):
tutto in un file, avvio immediato e voce delle presentazioni della scalata senza caricamenti; la classifica si salva
nella flash della cartuccia e resta anche da spenti (in VICE con `-easyflashcrtwrite`).

Joystick nella porta 2 (sinistra) e 1 (destra), oppure una coppia di paddle nella porta 1. Su e giù
muovono la racchetta, il joystick verso l'avversario scatta in avanti (e spara con il BLASTER);
il fuoco in NEXT usa il bonus selezionato, che cambia da solo ogni secondo tra quelli in riserva,
e in EVO scatta in avanti. Con i paddle il pulsante scatta in avanti (tenuto premuto spara a raffica
con il BLASTER), il bonus selezionato cambia da solo ogni secondo e il **doppio click** del pulsante
lo attiva (restano anche `F` / `C` a sinistra e `.` / `-` a destra). Tasto **5** gettone, fuoco o **RETURN** Start, **RUN/STOP** pausa, **Q**
menu. Solo PAL; finora provata in VICE. Dettagli in [c64/README.md](../../c64/README.md).

## Funzioni per versione

| | Rust (PC, Raspberry, web) | MiSTer | Commodore 64 | Python |
|---|:---:|:---:|:---:|:---:|
| CLASSIC (1 o 2 giocatori) ed EVO | ✓ | ✓ | ✓ | ✓ |
| contro la CPU | ✓ | ✓ | ✓ | — |
| NEXT, bonus e tipi di racchetta | ✓ | ✓ | ✓ | — |
| mosse speciali | ✓ | ✓ | ✓ (joystick e paddle) | — |
| HOW TO PLAY | ✓ | ✓ | ✓ (joystick) | — |
| NEXT: scalata, classifica, nuovo sfidante, WINS e allenamento | ✓ | ✓ | ✓ | — |
| OMEGA e jukebox | ✓ | ✓ | ✓ | — |
| logo nel menu di NEXT | ✓ | — (menu nell'OSD) | — | — |
| demo nell'attract | modalità scelta | modalità scelta | — | — |
| musiche del SID | SID in Rust | SID del core C64 | SID vero | — |
| voci "da SID" | ✓ | ✓ | nome dell'avversario, READY?, GO!, YOU WIN! e PERFECT! | — |
| secondo SID (voci di partita e boato) | ✓ | ✓ | — (un SID solo) | — |
| filtro CRT | ✓ | uscita a 15 kHz | — | ✓ |
| ZOOM (pallina e racchette più spesse) | ✓ | — | — | — |
| partita online | solo web | — | — | — |
| sfondi degli avversari | ✓ | ✓ | — | — |
| campo al laser | ✓ | ✓ | ✓ (senza penna) | — |
| tribune e vetro | ✓ | ✓ | — | — |
| boato del pubblico | ✓ | ✓ | ✓ (sulla voce 3, in NEXT) | — |
| la storia | ✓ | ✓ | ✓ (illustrazioni a celle) | — |
| controlli | tastiera, gamepad, mouse, encoder, touch | joystick, paddle, spinner | joystick, paddle | tastiera, encoder |

## Schermate

| | |
|---|---|
| ![Titolo dell'attract con NEXT, con il filtro CRT](../screenshots/attract-crt.jpg) | ![Conto alla rovescia: il campo al laser si compone](../screenshots/countdown.png) |
| Titolo dell'attract con NEXT, con il filtro CRT | Conto alla rovescia nella scalata: la penna passa sui punteggi (TWIST) |
| ![NEXT: scelta dei bonus](../screenshots/next-pick.png) | ![NEXT: riserve, capsule e SUPER armato](../screenshots/next-game.png) |
| NEXT: ognuno sceglie 3 bonus su 6 | NEXT: riserve in alto, capsule in volo, racchetta che ruota con il SUPER |
| ![NEXT: presentazione delle mosse speciali](../screenshots/next-howto.png) | ![NEXT: STRAIGHT SHOT in volo](../screenshots/next-supers.png) |
| NEXT: HOW TO PLAY, le mosse speciali prima della partita | NEXT: barre delle mosse sotto le riserve, STRAIGHT SHOT in volo |
| ![NEXT: scelta della racchetta con i personaggi](../screenshots/next-paddles.png) | ![NEXT: BLASTER contro GUARDIAN nella scalata](../screenshots/next-kinds.png) |
| NEXT: scelta della racchetta, con la cella ingrandita e le mosse dei personaggi | La scalata: BLASTER contro GUARDIAN, con lo scudo di esagoni, il campo blu e le tribune |
| ![NEXT: lo schermo VS della scalata](../screenshots/challenge-intro.png) | ![NEXT: nuovo sfidante](../screenshots/challenge-challenger.png) |
| NEXT: lo schermo VS della scalata (BLASTER contro HAMMER), con i ritratti affrontati e le mosse delle racchette | NEXT: entra un secondo giocatore |
| ![La scalata: lo sfondo dell'avversario, il campo al laser e le tribune](../screenshots/challenge-backdrop.png) | ![Il campo al laser che si compone nel conto alla rovescia](../screenshots/laser-field.png) |
| La scalata: lo sfondo dell'avversario (gli asteroidi di HAMMER), il campo nel suo colore e le navi tribuna col pubblico sotto il vetro | Il campo al laser: nel conto alla rovescia la penna disegna la mezzeria (la flotta del BLASTER) |
| ![La scalata: schermata LEVEL CLEAR](../screenshots/challenge-clear.png) | ![La scalata: vittoria dell'avversario (HAMMER WINS)](../screenshots/challenge-wins.png) |
| La scalata: LEVEL CLEAR, riepilogo dei punti del livello | La scalata: quando vince l'avversario compare il suo nome (HAMMER WINS) |
| ![La storia: l'introduzione nell'attract](../screenshots/story-intro.png) | ![La storia: la scheda dell'avversario prima del VS](../screenshots/story-card.png) |
| La storia: l'introduzione nell'attract, il campo di vetro nello spazio ([La storia](storia.md)) | La storia: la scheda dell'avversario prima dello schermo VS (BLASTER) |
| ![Finale: la sfilata degli avversari battuti](../screenshots/ending-parade.png) | ![Finale: FINAL SCORE](../screenshots/ending-score.png) |
| Finale della scalata: gli avversari battuti, timbrati DEFEATED | Finale della scalata: FINAL SCORE, il riepilogo finale dei punti |
| ![Finale: l'astronave del campione salta nell'iperspazio](../screenshots/ending-warp.png) | ![Finale: THE END con l'astronave del campione](../screenshots/ending-the-end.png) |
| Finale: tra i fuochi l'astronave del campione salta nell'iperspazio | Finale: THE END con l'illustrazione dell'astronave |
| ![Classifica arcade HIGH SCORES](../screenshots/challenge-scores.png) | ![Core MiSTer: titolo](../screenshots/mister-title.png) |
| Classifica della scalata (HIGH SCORES), con il livello raggiunto per ogni riga | Core MiSTer a 320×240: titolo dopo il gettone |
| ![Core MiSTer: scelta della racchetta](../screenshots/mister-pick.png) | ![Core MiSTer: la scalata con lo sfondo e il campo al laser](../screenshots/mister-game.png) |
| Core MiSTer: scelta della racchetta, con i personaggi e le mosse delle racchette | Core MiSTer: la scalata con lo sfondo dell'avversario, il campo al laser, il passaggio di luce sul vetro e le tribune (GUARDIAN) |
| ![Commodore 64: titolo](../screenshots/c64-title.png) | ![Commodore 64: scelta dei bonus](../screenshots/c64-pick.png) |
| Commodore 64: titolo in Free Play (uguale nelle due cartucce) | Commodore 64: scelta dei bonus (la CPU ha già scelto; uguale nelle due cartucce) |
| ![Commodore 64, cartuccia verticale: scelta della racchetta](../screenshots/c64-vertical-paddles.png) | ![Commodore 64, cartuccia orizzontale: scelta della racchetta](../screenshots/c64-paddles.png) |
| Commodore 64, cartuccia verticale (campo girato): scelta della racchetta, con le astronavi della partita | Commodore 64, cartuccia orizzontale: scelta della racchetta, con i personaggi |
| ![Commodore 64, cartuccia verticale: lo schermo VS](../screenshots/c64-vertical-challenge.png) | ![Commodore 64, cartuccia orizzontale: lo schermo VS](../screenshots/c64-challenge.png) |
| Commodore 64, cartuccia verticale (campo girato): lo schermo VS della scalata | Commodore 64, cartuccia orizzontale: lo schermo VS della scalata |
| ![Commodore 64, cartuccia verticale: partita NEXT](../screenshots/c64-vertical-next.png) | ![Commodore 64, cartuccia orizzontale: partita NEXT](../screenshots/c64-next.png) |
| Commodore 64, verticale: NEXT contro TITAN, col campo al laser e l'HUD a destra | Commodore 64, orizzontale: NEXT contro HAMMER, col campo al laser e lo sfondo animato |

Le schermate PC vengono da `padd --screenshot-tour DIR` (versione Rust), quelle MiSTer dalla
simulazione del core con Verilator (`mister/sim/frames`), quelle C64 da VICE (`c64/shot.ps1`).
