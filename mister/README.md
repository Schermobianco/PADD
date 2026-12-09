[<img src="../docs/flags/it.svg" alt="" height="14"> **Italiano**](README.md) · [<img src="../docs/flags/gb.svg" alt="" height="14"> English](README.en.md)

# PADD – core MiSTer

Il core FPGA di PADD per il MiSTer (DE10-Nano): video 320×240p a 15,7 kHz e 60 Hz, l'attract
anni '80, musiche ed effetti con un SID emulato (8580 o 6581), joystick, paddle e spinner. Ci sono
tutte le modalità, Classic, EVO e NEXT con la scalata, gli sfidanti e l'allenamento, e
nell'attract una demo giocata da due CPU.
Regole e comandi completi sono in [Come si gioca](../docs/it/come-si-gioca.md).

La logica di gioco non è riscritta in Verilog: è il core Rust ([`rust/core`](../rust/core)),
compilato per RV32IM ed eseguito da un processore VexRiscv a 60 MHz dentro il core (firmware in
[`rust/mister-fw`](../rust/mister-fw)). Così il MiSTer gioca la stessa partita delle altre versioni,
tick per tick. L'RTL si occupa del resto: video, attract, schermate, audio e comandi. Il codice del
firmware sta nella DDR3, come nei core grandi: nella memoria dell'FPGA restano una cache e i dati.

Il core è stato provato su DE10-Nano quando la logica era ancora in Verilog. La versione con il
RISC-V passa le prove in simulazione e la sintesi, ma va ancora provata sull'hardware, come paddle
e spinner.

## Installazione

Lo zip della release, `PADD_MiSTer_AAAAMMGG.zip`, si scompatta nella radice della SD
(`/media/fat/`): mette `PADD.mra` in `_Arcade/`, `PADD_AAAAMMGG.rbf` in `_Arcade/cores/` (con i
testi delle licenze in `_Arcade/cores/PADD_licenses/`) e `padd.zip` in `games/mame/`. Lo zip
contiene il firmware del core e la grafica dei personaggi (ritratti e astronavi), che il core carica
nella DDR3 all'avvio: non sono ROM di un altro gioco, fanno parte di PADD, e senza lo zip il core
non parte. Il gioco compare tra i titoli arcade.

Con update_all (o downloader) il core si installa e si aggiorna da solo: basta aggiungere in fondo a
`/media/fat/downloader.ini` queste due righe, poi lanciare update_all come al solito. A ogni nuova
versione il `.rbf` vecchio viene sostituito. Arriva anche PADD 77 (`PADD77.mra`), lo stesso gioco in
stile Neon Noir.

```ini
[Schermobianco/PaddWS]
db_url = https://raw.githubusercontent.com/Schermobianco/PADD/db/db.json.zip
```

## Classifica sulla SD

La classifica della scalata di NEXT, insieme agli sblocchi (allenamento, OMEGA, jukebox), si salva
nella NVRAM,
come nei core arcade:
`/media/fat/config/nvram/PADD.nvm`. Con *Autosave scores: On* (il default), dopo ogni modifica il
MiSTer la salva la prossima volta che si apre l'OSD; con *Off* solo con *Save settings* del menu di
sistema. Funziona solo avviando il core dal `.mra`: dal `.rbf` la classifica dura finché il core
resta acceso. Un file guasto viene ignorato e resta la classifica iniziale. I core fino alla 4.3.0
scartano un file con un posto ALL+ (OMEGA battuto).

## Comandi e opzioni

Su e giù muovono la racchetta (un doppio tocco veloce dà il movimento rapido), **A** è lo scatto in
avanti, **B** il rapido, **X** e **Y** scelgono e usano il bonus in NEXT, **Start** avvia e
**Select** mette un gettone. Da tastiera `5` è il gettone e `1` lo Start, come nei core arcade. Le
mosse speciali si fanno con le mezzelune del joystick, o con un giro avanti e indietro della
manopola, più **A**.

Nell'OSD (F12) ci sono la modalità (*Game type*: NEXT, EVO, Classic), i giocatori (*Players*, solo
in Classic ed EVO), l'avversario dell'allenamento (*Opponent*, solo in NEXT e dopo averlo
sbloccato arrivando al finale; *Secret* è OMEGA, e finché non è sbloccato non cambia niente), il
jukebox (*Jukebox*, nascosto finché non è sbloccato; con *On* il core mostra solo il jukebox),
Free Play, la difficoltà e il salvataggio della classifica. Il resto è in quattro pagine:
*Graphics* (luminosità del bianco, punteggi dritti o rivolti ai giocatori per il tavolo, sfondo
dell'avversario in NEXT, *Background* 25-100% o *Off*, campo al laser, *Laser
field*, riflesso, passaggio di luce e crepa sul vetro, *Glass*, intensità del riflesso, *Glass reflex*, tribune col pubblico, *Stands*, e scossa sui
colpi forti, *Screen shake*), *Audio* (volumi di musica ed effetti, suoni dell'attract, SID 8580 o 6581), *Controls*
(joystick, paddle o spinner, e la velocità dello spinner) e *Video* (proporzioni e scandoubler).
Scanline e filtri sono quelli del MiSTer.

## Compilare

La sintesi usa Quartus Prime Lite 17.0.2 dentro il container Docker
`theypsilon/quartus-lite-c5`, fissato per digest in `quartus-image.txt`: serve solo Docker, non
l'account Intel. Il `.rbf` esce in `mister/output_files/PADD.rbf`.

```powershell
.\mister\synth.ps1        # Windows con Docker Desktop
sh mister/synth.sh        # Linux o una VM con Docker
```

I due script stampano risorse e slack, e falliscono se il timing non è rispettato.

Di solito la sintesi la fa la VM *forge* ([tools/forge](../tools/forge/README.md)): `build_onforge.bat`
dal PC per tutta la release, `forge-sintesi` sulla VM per il solo core (circa 16 minuti). In
alternativa c'è la GitHub Action `MiSTer`, che parte solo a mano e dura circa mezz'ora.

I file in `rtl/gen/` sono generati e stanno nel repository, così la sintesi non richiede né Rust né
Python. Non si modificano a mano: si cambia il generatore e si rilancia.

| file | generatore |
|---|---|
| `padd_fw.rom`, `pong_fw.vh` (firmware) | `tools/gen_mister_fw.py` |
| `pong_params.vh` | `paddws-trace` (scritto in `sim/trace/`, da copiare in `rtl/gen/`) |
| `pong_fonts.vh` | `tools/gen_mister_assets.py` |
| `pong_attract.vh` | `tools/gen_attract_assets.py` |
| `pong_next.vh` | `tools/gen_next_assets.py` |
| `howto_*.hex`, `pong_howto.vh` | `tools/gen_howto_assets.py` |
| `ending_*.hex`, `pong_ending.vh` | `tools/gen_ending_assets.py` |
| `ui_font.hex`, `ui_gfx.hex`, `ui_gfx2.hex`, `ui_gfx.vh` (e `rust/mister-ui/src/assets.rs`) | `tools/gen_mister_ui.py` (da `assets/titles`, `pong_*.vh`, `howto_*`, `ending_*`) |
| `sid_music.hex`, `sid_music.vh` | `tools/gen_sid_music.py` |
| `sid_voices.hex`, `sid_voices.vh` | `tools/gen_voices.py --mister` |

Il firmware richiede Rust con il target `riscv32im-unknown-none-elf` (l'ambiente portable di
`tools\rust-env.ps1`). Dopo ogni modifica a `rust/core` va rigenerato con
`python tools/gen_mister_fw.py`, altrimenti il core MiSTer resta alla logica vecchia.

## Prove

```powershell
.\mister\sim\run.ps1
```

Rigenera con `paddws-trace` le 31 tracce di riferimento del core Rust (Classic, EVO, NEXT, tipi di
racchetta, mosse speciali, CPU, spinner, OMEGA) e le fa giocare al firmware su un emulatore RV32IM
(`paddws-fw-sim`): lo stato deve coincidere bit per bit a ogni tick. Controlla anche, con
`gen_mister_fw.py --check`, che il firmware in `rtl/gen` sia allineato ai sorgenti. Su Linux, nella
CI e su forge si usa `sim/run.sh`.

Per vedere il core completo c'è il simulatore dei frame, con Verilator:

```powershell
.\mister\sim\frames\frames.ps1 [scenario] [frame o intervalli...] [-f] [-u]
.\mister\sim\frames\frames.ps1 next 1300 1400-1420
```

Ricompila il modello solo se l'RTL è cambiato, va a circa 0,4-0,8 frame al secondo (la DDR3 è
simulata ciclo per ciclo: conviene partire il più avanti possibile) e salva le immagini
PPM in `mister/sim/frames/`. Al primo frame di partita salva un checkpoint, da cui ripartono le
esecuzioni seguenti; `-f` lo ignora, `-u` mette le scritte dritte. Gli scenari più utili:

- nessuno: accensione, gettone, demo e partita a un giocatore fino al GAME OVER;
- `demo`: le demo delle modalità, una per giro dell'attract;
- `next`, `kinds`: una partita NEXT libera contro la CPU, che l'OSD non offre più (tipo di partita
  2, solo per il simulatore); `kinds` prende i tipi di racchetta dalla variabile `PONG_KINDS`
  (codici di `PaddleKind`, `4,6` se manca);
- `supers`, `howto`: le mosse speciali in partita e la schermata HOW TO PLAY;
- `bullet`, `ghost`, `warp`, `steer`: i singoli bonus;
- `challenge`, `challenger`, `ending`: la scalata di NEXT, l'ingresso di un secondo giocatore e il
  finale (con lo sblocco dell'allenamento);
- `wins`, `train`: il contatore delle sfide vinte di fila e l'allenamento;
- `duelstart`: la sfida subito dall'attract, con due crediti e lo Start del giocatore 2;
- `nvram`: la classifica e lo sblocco sulla SD con un `hps_io` finto;
- `omega`, `jukebox`: OMEGA dal GAME OVER del GUARDIAN a HARD fino al finale, e il jukebox;
- `story`, `endstory`, `card`, `unplug`: la storia, entrando subito nella scena: l'introduzione
  dell'attract, il finale del personaggio `PONG_KIND`, la scheda dell'avversario del livello
  `PONG_LEVEL` e la fine di OMEGA; `demonext`: la demo di NEXT (`PONG_DEMO=2`) o della scalata (3);
- `win`, `perfect`, `paddle`, `spin`, `mute`, `music`: fine partita, paddle e spinner, audio.

L'elenco completo, con quello che ogni scenario controlla, è in testa a `sim/frames/frames.cpp`.
Le simulazioni lunghe si possono interrompere: con `PONG_SAVE_EVERY=N` lo stato si salva ogni N
frame e con `PONG_RESUME=1` si riparte dall'ultimo salvataggio. Le schermate del firmware si
provano anche senza Verilator, sulle foto dello stato registrate con `PONG_UILOG`:
`cargo run -p paddws-mister-ui --bin paddws-ui-sim -- LOG ...`.

Altri banchi di prova, più lenti o più specifici:

- `.\mister\sim\rv\rv.ps1 [-Traces trace,...] [-Ticks N]`: il VexRiscv vero con il firmware contro
  le tracce di `run.ps1`, ciclo per ciclo, con i tempi di ogni tick (tutte: circa un'ora);
- `.\mister\sim\sid\render.ps1 CARTELLA [-Voice]`: canzoni, effetti e voci del SID in WAV, i
  riferimenti del SID Rust (`paddws-sid compare`); con `-Voice` anche il secondo SID, boato e voci
  di partita (`crowd.wav`);
- `.\mister\sim\sid\roar.ps1`: le scritture del boato nei registri del secondo SID, il riferimento
  del boato Rust;
- `.\mister\sim\sid\writes.ps1`: le scritture del player nei registri del SID, il riferimento del
  player Rust e di quello del C64.

Gli script cercano la OSS CAD Suite (Verilator) e MinGW in `C:\DEV\@Compiler`, o nella cartella
indicata da `PADDWS_COMPILERS`.

## Sorgenti

- `PADD.sv`: collegamento al framework `sys/` di Template_MiSTer (OSD, joystick, PLL, video, audio).
- `rtl/pong_top.v`: sequenza attract, partite, gettoni, scalata e allenamento; i 4 tick a 240 Hz di ogni frame.
- `rtl/pong_logic_rv.v`: il processore (`rtl/vexriscv/`), la RAM del firmware e i registri.
- `rtl/pong_render.v`, `rtl/next_render.v`: il campo di gioco e le aggiunte di NEXT;
  `rtl/ending_render.v`: i fuochi d'artificio del finale.
- `rtl/ui_render.v` e `rust/mister-ui`: lo schermo a oggetti (rettangoli, scritte e immagini su
  un buffer di riga) e le schermate che il firmware ci scrive ogni frame.
- `rtl/bg_render.v` e `rust/mister-ui/src/bg.rs`: lo sfondo dell'avversario, un'immagine di 320x240
  a 16 colori in due banchi, disegnata a ogni frame dal motore di bg_render con i comandi del firmware.
- `rtl/rom_cache.v`, `rtl/ddr_arb.v`, `rtl/gfx_ddr.v`: la DDR3 (caricamento dal `.mra`, cache della
  ROM del firmware, copie della grafica).
- `rtl/sid_scope.v`: le voci del SID per la rete di OMEGA e gli oscilloscopi del jukebox.
- `rtl/pong_sid.v` e `rtl/sid/`: player musicale e voci, con il SID del core C64 del MiSTer, in
  doppio: il secondo dice le voci di partita e fa il boato del pubblico (`rtl/roar.v`).
- `rtl/stands_render.v`: le navi tribuna col pubblico sotto il campo e la ola.
- `rtl/ch_nvram.v`: la classifica sulla SD.
- `sim/`: tracce, simulatore dei frame, banchi di prova del processore e del SID.

## Da sapere

- Niente divisioni né moduli nell'RTL: i renderer calcolano posizioni e limiti una volta per
  frame, poi solo confronti.
- I 4 tick di un frame partono all'inizio del vblank e devono finire prima della fotografia della
  riga 261, che i renderer usano per tutto il frame successivo. Dopo i tick il firmware costruisce
  le schermate da una foto dello stato: un ingresso fuori partita che arriva dopo la foto si vede
  un frame dopo.
- I bit 24, 25 e 26 dello status dell'OSD sono liberi, ma nei CFG vecchi possono valere 1: non
  vanno riusati.
- `sim/tb_pong_top.v` (Icarus) non è più allineato alle porte di `pong_top`: al suo posto si usa il
  simulatore dei frame.

## Licenza

Il framework `sys/` di Template_MiSTer è GPL v2, quindi il core è GPL v2 o successiva
([LICENSE](LICENSE)). Il SID in `rtl/sid` è in parte CERN-OHL-S v2
([rtl/sid/README.md](rtl/sid/README.md)), il VexRiscv è MIT. Il resto del progetto, firmware
compreso, è GPL v3 o successiva: vedi [THIRD_PARTY.md](../THIRD_PARTY.md).
