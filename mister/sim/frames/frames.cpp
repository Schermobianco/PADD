// Istantanee del core completo con Verilator: segue la sequenza dall'accensione,
// inserisce una moneta, guarda la demo, avvia una partita a un giocatore senza
// toccare la racchetta fino al GAME OVER, e salva in PPM i frame elencati sotto.
// Argomento "up": scritte dritte (opzione OSD "Upright"). Argomento "mute": suoni dell'attract
// spenti dal frame 300 (si contano i cicli con il SID attivo: canzone o effetto), partita a due e
// fine al conto alla rovescia.
// Argomento "music": opzione OSD "Music volume: 0%" dall'accensione, titolo, partita a un giocatore senza
// toccare la racchetta e GAME OVER: si contano i cicli con una canzone del SID (attesi 0) e quelli
// con un effetto (attesi > 0).
// Tipi di partita (porta game_type di pong_top): 0 Classic, 1 EVO, 3 NEXT (la scalata, la CHALLENGE
// fino alla 4.1), 2 NEXT libera contro la CPU, che l'OSD non ha: la usano gli scenari "next", "warp",
// "steer", "kinds", "supers", "bullet", "ghost" e "howto". Players non conta in NEXT.
// Argomento "next": NEXT contro la CPU; il giocatore sceglie TELEPORT, SMASH e SLOW con il joystick.
// Argomento "warp": come "next" ma più lunga, salva i frame dei primi salti del TELEPORT. Con
// PONG_WARP_MORPH=1 la racchetta del giocatore cambia forma a ogni punto della CPU come OMEGA e i salti
// arrivano dopo la seconda trasformazione (racchetta e portale devono essere della forma attuale).
// Argomento "steer": come "warp", ma il giocatore sceglie STEER, TELEPORT e SMASH (salva la scelta
// in pick_*.ppm) e la CPU riceve STEER armato a ogni palla in arrivo: salva i primi due tiri guidati.
// Argomento "kinds": come "next", poi nella scelta della racchetta i tipi dei due lati vengono da
// PONG_KINDS ("4,6" se manca: BLASTER contro GUARDIAN, codici di `PaddleKind`) e il giocatore
// conferma con Y; salva la scelta in kpick_*.ppm e la partita ogni 40 frame in k_*.ppm (con
// PONG_KINDS_EVERY=1 anche ogni frame da 300 a 340, durante la raffica di scatti: booster accesi).
// PONG_KINDS_SUPER=1: SUPER armato a tutti e due dopo 150 frame di partita (racchette che ruotano).
// Argomenti "win" e "winup": partita a due portata a 10-10, salva il GAME OVER con il vincitore
// (punteggi verso i giocatori o dritti). "perfect" e "perfectup": la stessa portata a 11-0, che il primo
// suono della partita chiude: il GAME OVER con PERFECT al posto di GAME OVER sopra P1 WINS; stampa le
// voci PERFECT (attesa 1).
// Argomenti "paddle" e "spin": partita a un giocatore con la racchetta comandata dal paddle (avanti e
// indietro su tutta la corsa) o dallo spinner (3 passi per frame in un verso, poi nell'altro, poi
// fermo con il joystick su): stampa la posizione attesa e quella della racchetta.
// Prima della partita prova il doppio tocco: su, su di nuovo entro 300 ms -> rapido.
// Argomento "demo": un gettone e nessuno Start; a ogni giro dell'attract l'OSD passa a un'altra
// modalità (NEXT libera, NEXT della scalata, CLASSIC, EVO) e la demo la segue: le due NEXT hanno la
// stessa scritta.
// Argomento "supers": NEXT contro la CPU con l'opzione Super moves. Salva la schermata HOW TO PLAY
// col joystick e con la manopola (howto_*.ppm), la salta con Start; in partita il giocatore insegue
// la palla, le barre si riempiono ogni secondo, il giocatore fa la mezzaluna + A (STRAIGHT SHOT) e,
// con la palla in arrivo, avanti-giù-giù/avanti + A (RISING STRIKE, armata per il colpo, che
// s'impenna oltre i 7/8 del campo): salva sup_*.ppm e stampa le mosse.
// Argomento "armed": come "supers", ma prima della mossa il bonus armato del giocatore tiene a turno
// i tre posti della riserva e lampeggia (arm_s<posto>_*.ppm), poi la CPU guida un tiro con STEER
// (arm_steer_*.ppm); la barra della mossa armata, senza scritta, è nei sup_q*.ppm (STRAIGHT SHOT) e
// sup_r*.ppm (RISING STRIKE); la scritta della mossa al colpo nei sup_hit*.ppm (anche in "supers").
// Argomento "howto": la schermata HOW TO PLAY delle mosse speciali da subito (niente attract né
// scelte), un giro dell'animazione col joystick, uno con lo spinner e un pezzo col paddle (a ogni cambio
// un frame fuori dalla schermata, così l'animazione riparte): howto_joy_*, howto_spin_* e
// howto_paddle_*.ppm, col numero del frame dall'inizio del giro (circa 260 frame in tutto).
// Argomento "challenge": la scalata di NEXT contro la CPU, un fotogramma per schermata (ch_*.ppm); nella prima
// presentazione anche le racchette degli avversari di tutti i livelli (ch_lvl1..7.ppm, e due rivolte
// a destra, ch_lvl5_right e ch_lvl6_right).
// Argomento "anim": come "challenge", ma nella prima presentazione i sette avversari a più frame
// dello schermo VS (an_in<livello>_<frame>.ppm, con _r se il giocatore è a destra), poi nella prima
// partita la fine partita animata forzata a più frame: YOU WIN con la palla sulle lettere, PERFECT con
// il timbro, CPU WINS scritto, GAME OVER con il campo che si spegne e la chiusura (an_<tipo>_<frame>.ppm).
// Argomento "challenger": CHALLENGE in corso, durante la partita del primo livello gettone e Start sul
// joystick 2: HERE COMES A NEW CHALLENGER!, scelta dello sfidante (solo joystick 2), sfida tra i due
// giocatori automatici (dopo lo schermo VS della sfida, chl_vs) vinta dallo sfidante a destra, iniziali del campione (solo joystick 1, il suo
// punteggio si forza alto), poi la scalata riprende con lo sfidante a destra e la CPU a sinistra fino
// al livello superato: salva chl_*.ppm e stampa lato, sfida e punti a ogni cambio di modo.
// In "challenge" e "challenger" si stampa anche la canzone del SID a ogni cambio e, in partita, si
// controlla il tema: quello dell'avversario contro la CPU, silenzio nella sfida tra due giocatori.
// Argomento "bullet": NEXT contro la CPU; il giocatore insegue la palla, riceve un BULLET nella riserva
// (e una capsula BULLET parte verso la CPU) e lo usa con Y con la palla in arrivo ancora nella metà
// della CPU: resta armato finché la palla passa la mezzeria, poi scatta fino alla ribattuta. Salva
// bul_*.ppm ogni 4 frame da armato, nel bullet time e poco dopo, e stampa gli stati del BULLET.
// Argomento "ghost": NEXT contro la CPU; il giocatore insegue la palla (e riceve SLOW armato), la CPU
// riceve GHOST armato a ogni palla verso di sé. Dal primo GHOST la palla risulta potenziata in ogni
// frame (parola visibile del boost), così la coda degli effetti è accesa. Con GHOST in volo salva
// gh1_<frame>.ppm ogni 3 frame e conta i pixel grigi o gialli attorno alla palla, fuori da lei e dal
// suo alone: devono essere zero (niente coda); nei 40 frame dopo GHOST (ghpost_*.ppm) la coda c'è.
// Argomento "nvram": la classifica della scalata sulla SD (ch_nvram.v) con un hps_io finto. Dal titolo
// manda tre file da scartare (somma sbagliata, punti in ordine crescente, file troncato) e ne rilegge
// ogni volta l'immagine, che deve restare la classifica iniziale; poi un file buono, che deve tornare
// identico, e la classifica (nv_scores.ppm). Controlla anche che senza modifiche non ci sia una
// richiesta di salvataggio; "challenge" controlla che ci sia dopo le iniziali. Lo sblocco
// dell'allenamento (byte 4): il file buono di prima (byte 4 a zero) lo lascia spento, uno con il bit 0
// lo accende e torna identico, poi di nuovo il file di prima non lo spegne (riletto con il byte 4 a 1).
// Argomento "ending": il finale della CHALLENGE. Livello 1 vinto (la voce "YOU WIN!" con il GAME OVER),
// poi la presentazione del livello 2 diventa quella dell'ultimo livello (punti forzati a 123456), vinto
// 7-0: niente voce al GAME OVER, poi il finale (modo 15). Salva end_*.ppm in ogni parte; le parti
// lunghe si accorciano portando avanti il contatore del finale (e lo scorrimento dei titoli). In THE END
// Start salta alle iniziali. Stampa le voci "YOU WIN!" (attesa 1, il finale), la canzone del SID e i punti, e alla
// fine lo sblocco dell'allenamento e la richiesta di salvarlo (attesi 1 e 1).
// Argomento "omega": OMEGA, il boss segreto (4.4.0), a difficoltà HARD. Per fare presto la scala non si
// gioca: al frame 32 (scelta dei bonus) il core passa al GAME OVER del GUARDIAN vinto 5-0 (scala fatta
// senza continue), poi da solo l'allarme (om_warn_*, saltato con A dopo un secondo), la presentazione
// di OMEGA (om_intro_*, saltata con A al frame 290), la partita: ogni 90 frame il giocatore segna (la
// palla portata oltre la CPU con PATCH_BALL_X: il core conta il punto e OMEGA si trasforma davvero),
// om_morph<punti>_<frame dalla trasformazione> (0: l'ultimo frame prima; 1: il lampo bianco del punto;
// 2: il primo con la forma nuova, il lampo della racchetta e il nome, che devono arrivare insieme; 8:
// finito il lampo). Dopo il secondo punto (OMEGA è HAMMER, che ha il
// TELEPORT) OMEGA riceve TELEPORT armato con la palla in arrivo: il salto (om_warp_*, un frame ogni 2)
// deve avere la racchetta e il portale della forma attuale. Poi i punti riprendono, fino a 7: OMEGA
// CLEAR! (om_clear), la fine speciale (om_unplug_*: la spina strappata, il rack che si spegne,
// DISCONNECTED), il finale accorciato (om_p*) con OMEGA DEFEATED in THE END, le iniziali.
// Stampa forma, canzone del SID e alla fine gli sblocchi (attesi 1 e 1).
// Argomento "jukebox": il JUKEBOX (sblocco forzato al frame 2, voce dell'OSD accesa): i brani con giù
// (jb_<brano>), OMEGA, fermo con A (jb_stop). Stampa brano e canzone del SID.
// Argomento "train": l'allenamento di NEXT (sblocco forzato al frame 2, con PONG_TRAIN_OMEGA=1 anche
// quello di OMEGA; Opponent da PONG_TRAIN, 3 se
// manca: HAMMER). Due giri: scelta, presentazione (tr_intro*), partita senza punti arcade (tr_game*)
// in cui gettone e Start del joystick 2 non devono portare uno sfidante, vinta dal giocatore (YOU WIN,
// tr_over1) e poi persa (GAME OVER con CPU WINS, tr_over2); dopo ciascuna si torna all'attract. Stampa
// e conta come errori le canzoni (tema dell'avversario, game over), lo sfidante e lo stato dopo.
// Argomento "wins": il contatore "n WINS" dei duelli. Nella presentazione del livello 1 entra uno
// sfidante dal joystick 2, il campione a sinistra vince il duello (w_over1, "1 WINS" a sinistra), poi
// un altro (w_intro2 e w_over2 con "2 WINS"; w_over2_12 e w_intro3_12 con il contatore forzato a 12),
// poi un terzo sfidante vince da destra (w_over3, "1 WINS" a destra, e w_intro3). Stampa il contatore
// a ogni cambio di modo e conta gli errori.
// Argomento "duelstart": la sfida subito dall'attract, con le mosse speciali. Dal titolo due gettoni
// (joystick 1 e 2) e lo Start del joystick 2: scelta di tutti e due senza CPU (ds_pick), HOW TO PLAY
// vista da tutti e due, lo schermo VS della sfida (ds_vs), sfida senza CPU (ds_duel) vinta da P2, poi la presentazione del livello 1 con
// P2 campione a destra, "1 WINS" e il premio del livello (ds_intro). Stampa lo stato e conta gli errori.
// Argomento "pickjoin": come "duelstart", ma con lo Start del joystick 1 (la scalata da solo, contro la
// CPU) e poi, nella scelta, lo Start del joystick 2: P2 entra (pick_join), paga un credito e la scelta
// riparte per tutti e due senza CPU (pj_join), poi la sfida come sopra.
// Argomento "egg": l'easter egg delle iniziali. Dal titolo (giallo) le iniziali di un record forzato:
// il giocatore scrive "RED" con il joystick (su dalla A porta al "!") e la classifica che segue ha
// giallo e rosso scambiati; poi strisce, logo, titolo, una CHALLENGE (scelta, presentazione del RUSH,
// partita con una capsula BULLET) e di nuovo "RED", che lo spegne. Salva egg_*.ppm, stampa a ogni
// fotografia i pixel gialli (FFD225) e rossi (E62828) e la canzone del SID (il finale al posto del
// titolo con l'easter egg acceso).
// Dopo lo scenario si possono indicare i frame da salvare al posto di quelli predefiniti, singoli o
// a intervalli ("1300 1400-1420"): la simulazione si ferma all'ultimo. "-f" ignora il checkpoint.
// "-u" mette le scritte dritte (OSD "Scores: Upright", il default del core) in qualunque scenario:
// per le schermate del README.
//
// Checkpoint: al primo frame di partita (modo M_GAME, dopo la scelta dei bonus in NEXT) lo stato
// del modello e di questo programma va in ckpt_<scenario>.bin. Le esecuzioni seguenti ripartono da
// lì se tutti i frame richiesti vengono dopo. La chiave in ckpt_<scenario>.txt è l'hash
// dell'eseguibile, della ROM della musica del SID, del firmware, delle ROM dello schermo a oggetti e dello
// scenario: cambia a ogni ricompilazione del modello (RTL o questo file) e a ogni firmware nuovo, e
// allora il checkpoint si rigenera da capo.
// PONG_UILOG=file: le foto dello stato delle schermate per paddws-ui-sim (rust/mister-ui), con il
// tempo di ogni frame del firmware (righe "#").
//
// Compilazione ed esecuzione: frames.ps1 (da mister/sim/frames, ~3,5 frame al secondo).
// public.vlt rende pubblici solo i segnali usati qui sotto.
//
// Lo stato della partita è nel firmware di pong_logic_rv (il core Rust nella RAM del processore): gli
// scenari lo cambiano con le modifiche di prova del modulo (`patch`, vedi rust/mister-fw/src/map.rs),
// che il firmware applica all'inizio del tick successivo, e aggiornano subito la parola di stato
// visibile (`w`), così il frame che si fotografa in questa riga la mostra già, come quando si
// scrivevano i registri della logica in Verilog.

#include <algorithm>
#include <cctype>
#include <fcntl.h>
#include <cstdint>
#include <cstdio>
#include <cstdlib>
#include <set>
#include <string>
#include <vector>

#include "Vpong_top.h"
#include "Vpong_top___024root.h"
#include "verilated.h"
#include "verilated_save.h"
#include "../ddr3_model.h"

// PADD 77 (frames.ps1 -Theme padd77): i file generati di rtl/gen77 e la musica di PADD 77; immagini e
// checkpoint nella cartella frames/77, quindi i percorsi partono un livello più in su
#ifdef PADD77
#define GEN "../../../rtl/gen77/"
#define SID_HEX "../../../rtl/gen/sid_music_77.hex"
#else
#define GEN "../../rtl/gen/"
#define SID_HEX GEN "sid_music.hex"
#endif

static constexpr int W = 320, H = 240;

// clk_cpu (processore di pong_logic_rv) in multipli di clk: 3 = 60 MHz; 2 per il ripiego a 40 MHz
// (-DCPU_RATIO=2 in frames.ps1)
#ifndef CPU_RATIO
#define CPU_RATIO 3
#endif

// campi delle modifiche di prova (rust/mister-fw/src/map.rs) e parole di stato (words.rs)
enum { PATCH_SCORE = 1, PATCH_ARMED, PATCH_RESERVE, PATCH_SELECTED, PATCH_COOLDOWN, PATCH_METER, PATCH_CAPSULE,
       PATCH_CAPSULE_X, PATCH_CAPSULE_Y, PATCH_CAPSULE_VX, PATCH_CAPSULE_VY, PATCH_BALL_X };
enum { W_SCORES = 14, W_PLAYER0 = 23, W_CAPS = 25, W_SUPER0 = 75 };

// parola di stato i della logica
static uint32_t& word(Vpong_top___024root* r, int i) { return r->pong_top__DOT__logic_core__DOT__w[i]; }

// una modifica di prova per il firmware (al prossimo tick). Senza tick (GAME OVER, schermate) le
// modifiche restano in coda: una dello stesso campo prende il posto della precedente e oltre le
// PATCH_MAX voci di pong_logic_rv non se ne aggiungono (si scriverebbe fuori dall'array del modello)
static void patch(Vpong_top___024root* r, int field, int index, uint32_t value) {
    constexpr int patch_max = sizeof(r->pong_top__DOT__logic_core__DOT__patch) /
                              sizeof(r->pong_top__DOT__logic_core__DOT__patch[0]) / 2;
    auto& n = r->pong_top__DOT__logic_core__DOT__patch_n;
    auto& p = r->pong_top__DOT__logic_core__DOT__patch;
    const uint32_t key = uint32_t(field | index << 8);
    int i = 0;
    while (i < n && p[2 * i] != key) i++;
    if (i >= patch_max) return;
    p[2 * i] = key;
    p[2 * i + 1] = value;
    if (i == n) n++;
}

// punteggio di un lato, nel firmware e nella parola visibile
static void set_score(Vpong_top___024root* r, int side, int v) {
    patch(r, PATCH_SCORE, side, v);
    uint32_t& w = word(r, W_SCORES);
    w = side ? (w & 0xFFFF) | uint32_t(v) << 16 : (w & 0xFFFF0000u) | uint32_t(v);
}

// bonus armato di un lato (codice a 4 bit, 8 = nessuno) e posto che tiene nella riserva a schermo
// (NextPlayer::armed_slot, bit 30-31 della parola): senza posto quello dopo i bonus della riserva, come
// se fosse stato attivato l'ultimo (con la riserva piena il terzo bonus non si vede)
static int armed(Vpong_top___024root* r, int side) { return (word(r, W_PLAYER0 + side) >> 16) & 15; }
static void set_armed(Vpong_top___024root* r, int side, int code, int slot = -1) {
    uint32_t& w = word(r, W_PLAYER0 + side);
    if (slot < 0) {
        slot = 0;
        for (int k = 0; k < 3; k++) slot += ((w >> (4 * k)) & 8) == 0;
        slot = std::min(slot, 2);
    }
    if (code >= 8) slot = 0;
    patch(r, PATCH_ARMED, side, uint32_t(code | slot << 4));
    w = (w & ~0xC00F0000u) | uint32_t(code) << 16 | uint32_t(slot) << 30;
}

// barra delle mosse speciali
static int meter(Vpong_top___024root* r, int side) { return word(r, W_SUPER0 + side) & 0xFF; }
static void set_meter(Vpong_top___024root* r, int side, int v) {
    patch(r, PATCH_METER, side, v);
    uint32_t& w = word(r, W_SUPER0 + side);
    w = (w & ~0xFFu) | uint32_t(v);
}

// immagine della NVRAM della classifica (formato in ch_nvram.v): posti {iniziali, punti, livello}
struct NvEntry { const char* name; int score; int level; };
// byte 4: segni (bit 0 allenamento sbloccato)
static std::vector<uint8_t> nv_image(const std::vector<NvEntry>& t, uint8_t flags = 0) {
    std::vector<uint8_t> b(192, 0);
    b[0] = 'P'; b[1] = 'W'; b[2] = 'S'; b[3] = 1; b[4] = flags;
    for (size_t i = 0; i < t.size() && i < 10; i++) {
        uint8_t* e = &b[16 + 16 * i];
        for (int k = 0; k < 3; k++) {
            const char c = t[i].name[k];
            e[k] = (c >= 'A' && c <= 'Z') ? 10 + (c - 'A') : (c >= '0' && c <= '9') ? c - '0' : 36;
        }
        e[3] = uint8_t(t[i].level);
        for (int k = 0; k < 3; k++) e[4 + k] = uint8_t(t[i].score >> (8 * k));
        uint32_t bcd = 0;
        for (int v = t[i].score, k = 0; k < 7; k++, v /= 10) bcd |= uint32_t(v % 10) << (4 * k);
        for (int k = 0; k < 4; k++) e[7 + k] = uint8_t(bcd >> (8 * k));
    }
    uint8_t sum = 0;
    for (int i = 0; i < 191; i++) sum += b[i];
    b[191] = uint8_t(0x5A - sum);
    return b;
}

// richiesta dalle librerie di Verilator nei programmi senza SystemC
double sc_time_stamp() { return 0; }

// FNV-1a a 64 bit del contenuto di un file, a partire da h; 0 se il file non si legge
static uint64_t hash_file(const std::string& path, uint64_t h) {
    FILE* f = std::fopen(path.c_str(), "rb");
    if (!f) return 0;
    std::vector<unsigned char> buf(1 << 16);
    size_t n;
    while ((n = std::fread(buf.data(), 1, buf.size(), f)) > 0)
        for (size_t i = 0; i < n; i++) h = (h ^ buf[i]) * 0x100000001b3ULL;
    std::fclose(f);
    return h;
}

int main(int argc, char** argv) {
#ifdef _WIN32
    _set_fmode(_O_BINARY);   // VerilatedSave apre i file senza O_BINARY: in modo testo li rovinerebbe
#endif
    Verilated::commandArgs(argc, argv);
    Vpong_top top;
    auto* r = top.rootp;

    std::string arg;
    std::set<int> requested;
    bool fresh = false, upright = false;
    for (int i = 1; i < argc; i++) {
        const std::string a = argv[i];
        int lo, hi;
        if (a == "-f")
            fresh = true;
        else if (a == "-u")
            upright = true;
        else if (!std::isdigit(static_cast<unsigned char>(a[0])))
            arg = a;
        else if (std::sscanf(a.c_str(), "%d-%d", &lo, &hi) == 2)
            for (int n = lo; n <= hi; n++) requested.insert(n);
        else
            requested.insert(std::atoi(a.c_str()));
    }
    const bool mute_test = arg == "mute";
    const bool music_test = arg == "music";
    // "cd" e "cdup": solo fino al conto alla rovescia in singolo, verso il giocatore o dritto
    const bool countdown_only = arg == "cd" || arg == "cdup";
    const bool warp_test = arg == "warp";
    const bool steer_test = arg == "steer";
    const bool ghost_test = arg == "ghost";
    const bool kinds_test = arg == "kinds";
    // "challenge": scelta, presentazione, livello 1 vinto, livello 2 perso, continue scaduto,
    // iniziali e classifica; i punteggi e i tempi lunghi si forzano per fare in fretta
    const bool anim_test = arg == "anim";
    // "laser": come "challenge", ma la prima partita ha il conto alla rovescia (campo al laser, laser_*.ppm)
    const bool laser_test = arg == "laser";
    const bool ch_test = arg == "challenge" || anim_test || laser_test;
    // "armed": come "supers", con il bonus armato nella riserva e STEER alla CPU (vedi il blocco arm_shot)
    const bool armed_test = arg == "armed";
    const bool sup_test = arg == "supers" || armed_test;
    const bool howto_test = arg == "howto";
    const bool chal_test = arg == "challenger";
    const bool bul_test = arg == "bullet";
    const bool omega_test = arg == "omega";
    const bool jb_test = arg == "jukebox";
    const bool end_test = arg == "ending" || omega_test;
    const std::string end_pre = omega_test ? "om_" : "end_";   // nomi delle immagini del finale
    int om_intro_at = -1, om_points = 0;                       // "omega": inizio della presentazione, punti
    int om_next = -1, om_warp = 0, om_warp_f = 0, om_prev_warp = 0;   // prossimo punto, TELEPORT di OMEGA
    const bool egg_test = arg == "egg";
    const bool train_test = arg == "train";
    const bool wins_test = arg == "wins";
    // "pickjoin": come "duelstart", ma parte la scalata da solo e P2 entra nella scelta (pick_join)
    const bool pj_test = arg == "pickjoin";
    const bool ds_test = arg == "duelstart" || pj_test;
    int tr_round = 1, w_duels = 0, w_errors = 0;   // "train": giro; "wins": sfidanti entrati, errori
    const char* train_env = std::getenv("PONG_TRAIN");
    const int train_level = train_env ? std::atoi(train_env) : 3;
    int egg_round = 0, egg_paddle = -1, egg_errors = 0;   // "egg": giro delle iniziali, scelta della racchetta, errori
    int end_part = -1, end_at = -1, you_wins = 0;   // "ending": parte del finale, suo inizio, voci "YOU WIN!"
    const bool next_test = arg == "next" || warp_test || steer_test || ghost_test || kinds_test || ch_test || sup_test || chal_test ||
                           bul_test || end_test;
    int ch_at = -1, ch_mode = -1, ch_games = 0;   // "challenge": frame d'inizio del modo, modo, partite
    int ch_voice = 0;                             // "challenge": stato del player della voce del SID
    int sid_song = 0, song_errors = 0;            // "challenge" e "challenger": canzone del SID, errori
    const char* kinds_env = std::getenv("PONG_KINDS");
    const std::string kinds_arg = kinds_env ? kinds_env : "4,6";
    int kind_l = 4, kind_r = 6;
    std::sscanf(kinds_arg.c_str(), "%d,%d", &kind_l, &kind_r);
    int paddle_at = -1, game_at = -1;   // "kinds": inizio della scelta della racchetta e della partita
    int bonus_at = -1;                   // inizio della scelta dei bonus (dopo la racchetta)
    int howto_at = -1, qcf_at = -1, dp_at = -1;   // "supers": schermata HOW TO PLAY e gesti
    int bul_at = -1;                              // "bullet": frame in cui il giocatore lo attiva
    int bul_end = -1, bul_state = 0;              // frame in cui finisce, stato al frame prima
    const bool perfect_test = arg == "perfect" || arg == "perfectup";
    const bool win_test = arg == "win" || arg == "winup" || perfect_test;
    const bool paddle_test = arg == "paddle", spin_test = arg == "spin";
    const bool demo_test = arg == "demo";
    // "story": la storia dell'attract (M_STORY) subito, senza auto-test e titolo; un frame per pagina
    const bool story_test = arg == "story";
    // scenari diretti (dopo la rivoluzione il simulatore è lento): entrano subito nella scena da guardare.
    // "endstory": il finale del personaggio PONG_KIND (0-6), es<k>_<frame della storia>.ppm;
    // "unplug": la fine di OMEGA, up_<shat_f>.ppm; "demonext": la demo di NEXT (PONG_DEMO=2) o della
    // scalata (3) con sfondo, tribune e campo al laser, dn<tipo>_<frame della demo>.ppm; "card": la scheda
    // dell'avversario del livello PONG_LEVEL (0-6) e l'inizio dello schermo VS, card<livello>_<frame>.ppm
    const bool es_test = arg == "endstory", up_test = arg == "unplug", dn_test = arg == "demonext";
    const bool card_test = arg == "card";
    // "sheen": passaggio di luce sul vetro nella scalata (livello PONG_LEVEL, 6 = GUARDIAN);
    // "nextfree": partita NEXT a due fuori dalla scalata (sfondo a caso, vetro, niente tribune);
    // "effetti": entrata tribune + stazionamento, materializzazione palla, colpo MAX (shake+crepa+scintille),
    // flash al match point e sul punto decisivo;
    // "vince": livello della scalata (PONG_LEVEL, 2 = HAMMER, 7 = OMEGA) perso contro la CPU: nome grafico + WINS;
    // "schermate": cattura diretta delle tre nuove schermate arcade (HIGH SCORES, LEVEL CLEAR, FINAL SCORE);
    // "vsorient": cattura diretta degli schermi VS con HAMMER, BLASTER, RUSH e TWIST sui due lati;
    // "mosse": cattura diretta delle mosse tipiche (BLASTER, RUSH, HAMMER, GUARDIAN) nel VS e nella scelta;
    // "bonus": cattura diretta della schermata arcade PICK 3 BONUSES (a metà scelta, CPU e READY!);
    // "cella": cattura diretta di PICK YOUR PILOT con la cella ingrandita 40x40 (diverse, stessa 2P/CPU, riga bassa, transizione)
    const bool sheen_test = arg == "sheen", nf_test = arg == "nextfree", ef_test = arg == "effetti",
               vince_test = arg == "vince", sch_test = arg == "schermate", vs_orient_test = arg == "vsorient",
               mosse_test = arg == "mosse", bonus_test = arg == "bonus", cella_test = arg == "cella";
    const char* lv_env = std::getenv("PONG_LEVEL");
    const int card_level = lv_env ? std::atoi(lv_env) : (sheen_test || ef_test ? 6 : vince_test ? 2 : 0);
    int card_end = -1;   // "card": frame in cui finisce la scheda
    int sheen_jumped = 0;
    long long nf_stands_px = 0;
    const char* es_env = std::getenv("PONG_KIND");
    const int es_kind = es_env ? std::atoi(es_env) : 0;
    const char* dn_env = std::getenv("PONG_DEMO");
    const int dn_type = dn_env ? std::atoi(dn_env) : 2;
    const bool direct_test = es_test || up_test || dn_test || card_test || sheen_test || nf_test || ef_test || vince_test || sch_test || vs_orient_test || mosse_test || bonus_test || cella_test;
    int dn_at = -1, up_end = -1;   // "demonext": inizio della demo; "unplug": inizio del finale dopo la spina
    const bool nv_test = arg == "nvram";
    int howto_phase = 0, howto_from = 2;          // "howto": 0 joystick, 1 spinner, 2 paddle; inizio del giro
    int over_frames = 0;
    int an_from = -1;          // "anim": frame da cui partono le fine partita forzate
    int chal_bonus_at = -1;    // "challenger": inizio della schermata del premio
    std::set<int> wanted = (mute_test || countdown_only) ? std::set<int>{1650}
                               : (warp_test || steer_test || ghost_test || kinds_test || ch_test || sup_test || chal_test || bul_test || nv_test ||
                                  howto_test || music_test || end_test || egg_test || train_test || wins_test || ds_test || direct_test) ? std::set<int>{}
                               : next_test ? std::set<int>{1104, 1136, 1160, 1300, 1700, 2100, 2500, 2900, 3300, 3700}
                               : story_test ? std::set<int>{232, 532, 832, 1132}
                                           : std::set<int>{80, 250, 340, 500, 610, 660, 1050, 1650, 1900, 2300, 2400, 2850};
    // "warp", "steer" e "win" saltano l'attract: al frame 2 il core passa direttamente al titolo
    const bool skip_attract = warp_test || steer_test || ghost_test || kinds_test || ch_test || win_test || paddle_test || spin_test ||
                              sup_test || chal_test || bul_test || music_test || end_test || train_test || wins_test || ds_test;
    const int coin_at = (egg_test || story_test || direct_test) ? -1 : skip_attract ? 10 : 620,
              start_at = (egg_test || ds_test || story_test || direct_test) ? -1 : skip_attract ? 30 : next_test ? 1100 : demo_test ? -1 : 1600;
    int last = omega_test ? 9000 : jb_test ? 900 : (mute_test || countdown_only) ? 1660 : (win_test || music_test) ? 4000 : (warp_test || steer_test || ghost_test || kinds_test || ch_test || sup_test || chal_test || bul_test || end_test || train_test || wins_test || ds_test) ? 6000
             : demo_test ? 9400 : story_test ? 1140 : es_test ? 470 : up_test ? 600 : dn_test ? 1260 : card_test ? 360 : ef_test ? 260 : (sheen_test || nf_test || vince_test || sch_test || vs_orient_test || mosse_test || bonus_test) ? 120 : nv_test ? 60 : egg_test ? 3000 : howto_test ? 400 : next_test ? 3720 : (paddle_test || spin_test) ? start_at + 380 : 2900;
    if (!requested.empty()) {
        wanted = requested;
        last = *requested.rbegin();
    }
    int warps = 0, prev_warp = 0, warp_f = 0;
    int ghosts = 0, prev_ghost = 0, ghost_frames = 0, ghost_px = 0, post_px = 0, post_frames = 0;   // "ghost": GHOST in volo, pixel di coda
    int steers = 0, prev_steer = 0, steer_frames = 0;   // "steer": tiri guidati, guida al frame prima, frame del tiro
    long long loud_muted = 0, loud_coin = 0;   // cicli con il SID attivo con il muto, fuori e dentro il gettone
    long long music_cycles = 0, fx_cycles = 0; // "music": cicli con una canzone del SID e con un effetto
    int enc_prev = 0, pos_prev = 0;   // "paddle" e "spin": valore dato al frame prima, posizione di allora

    // senza input la partita a un giocatore finisce in fretta; la scalata di NEXT è il tipo 3, NEXT
    // libera contro la CPU il tipo 2 (solo qui: l'OSD non ce l'ha); in NEXT i giocatori non contano
    const bool ladder = ch_test || chal_test || end_test || egg_test || train_test || wins_test || ds_test;
    top.players_mode = (ladder || next_test || mute_test || win_test || nf_test) ? 0 : 1;
    top.game_type = (ladder || es_test || up_test || card_test || sheen_test || ef_test || vince_test || sch_test || vs_orient_test) ? 3 : dn_test ? dn_type : (next_test || howto_test || nf_test) ? 2 : 0;
    top.train_level = train_test ? train_level : 0;
    top.free_play = 0;
    top.difficulty = (omega_test || up_test) ? 2 : 1;      // OMEGA solo a HARD o EXPERT
    top.jukebox = jb_test;
    top.bg_level = 3;                         // OSD: sfondo al 75% e campo al laser (i default)
    top.laser_field = 1;
    // OSD: tribune e vetro accesi (il default); PONG_NO_GLASS=1 spegne il vetro, PONG_NO_STANDS=1
    // le tribune
    top.stands_on = std::getenv("PONG_NO_STANDS") == nullptr;
    top.glass_en = std::getenv("PONG_NO_GLASS") == nullptr;
    top.screen_shake = 1;                     // OSD: scossa dello schermo accesa (il default)
    top.upright = upright || arg == "up" || arg == "cdup" || arg == "winup" || arg == "perfectup";
    top.joy0 = top.joy1 = 0;
    top.ps2_key = 0;
    top.control = paddle_test ? 1 : spin_test ? 2 : 0;
    top.spin_speed = 0;
    top.paddle0 = top.paddle1 = 0;
    top.spinner0 = top.spinner1 = 0;
    top.super_moves = sup_test || howto_test || ds_test;
    top.music_vol = music_test ? 10 : 0;   // Music volume: 0%
    top.nv_autosave = 1;
    top.ioctl_download = top.ioctl_upload = top.ioctl_wr = 0;
    top.ioctl_index = 0;
    top.ioctl_addr = 0;
    top.ioctl_dout = 0;
    top.reset = 1;   // come il MiSTer al caricamento del core: l'auto-test deve comparire lo stesso

    std::vector<uint8_t> frame(W * H * 3, 0);
    // le sole tribune (stands_render), per confrontarle con quelle del PC: st_<nome>.ppm accanto
    // alle foto, con il frame e il colore (rust/game/src/stands.rs, test stands_reference)
    std::vector<uint8_t> stands(W * H * 3, 0);
    // "nvram": file da mandare (download) o da rileggere (upload), un byte ogni 16 cicli dopo 16 cicli
    // di attesa; byte riletti, immagine iniziale riletta, esito
    const std::vector<NvEntry> nv_table = {{"ACE", 98765, 8}, {"BOB", 87654, 6}, {"CY ", 76543, 6},
                                           {"D2D", 54321, 5}, {"EVE", 43210, 4}, {"FOX", 32100, 3},
                                           {"GUS", 21000, 3}, {"HAL", 12345, 2}, {"IVY", 5000, 1},
                                           {"JO9", 4999, 0}};
    std::vector<uint8_t> nv_data, nv_got(192, 0), nv_default;
    bool nv_on = false, nv_up = false;
    int nv_i = 0, nv_sub = 0, nv_errors = 0;
    auto nv_start = [&](bool up, const std::vector<uint8_t>& data) {
        nv_on = true;
        nv_up = up;
        nv_data = data;
        nv_i = -1;
        nv_sub = 0;
        top.ioctl_index = 4;
        top.ioctl_addr = 0;
        (up ? top.ioctl_upload : top.ioctl_download) = 1;
    };
    // DDR3 (rtl/gfx_ddr.v, rom_cache.v, ddr_arb.v): modello comune (../ddr3_model.h) e caricamento dei
    // file del .mra all'avvio (ioctl, indice 0, rispettando ioctl_wait) con il reset alto, come
    // Main_MiSTer (status[0] alto mentre manda le ROM, tolto alla fine). Il file è padd_fw.rom
    // (sempre FW_ROM_BYTES) seguito da padd_gfx.rom: la ROM del firmware si copia subito nel modello,
    // la grafica passa dal caricamento vero, un byte ogni 2 cicli di clk dall'indirizzo FW_ROM_BYTES
    // (finisce dentro i 20 ms di reset, come prima della ROM nella DDR3: gli scenari non cambiano).
    // Il reset dura almeno 20 ms e comunque fino alla fine del caricamento; il processore parte solo
    // dopo (gfx_ok).
    Ddr3Model ddr;
    const std::vector<uint8_t> fw_file = read_file(GEN "padd_fw.rom");
    const std::vector<uint8_t> gfx_file = read_file(GEN "padd_gfx.rom");
    if (fw_file.empty() || gfx_file.empty()) {
        std::fprintf(stderr, "mancano rtl/gen/padd_fw.rom o padd_gfx.rom\n");
        return 1;
    }
    const size_t gfx_at = fw_file.size();   // FW_ROM_BYTES: la grafica comincia qui
    ddr.preload(fw_file, 0);
    size_t gfx_i = 0;
    int gfx_sub = 0;
    bool gfx_on = false;
    top.DDRAM_BUSY = 0;
    top.DDRAM_DOUT_READY = 0;
    top.DDRAM_DOUT = 0;
    // fronte di salita di clk_cpu (dopo eval): scritture, letture e dati della DDR3
    long long rom_misses = 0;
    // tempi del firmware, in cicli di clk: fine dei 4 tick dall'inizio del vblank (riga 240,
    // frame_start; devono finire prima della fotografia dei renderer alla riga 261) e frame dello schermo
    // a oggetti dalla foto dello stato (ui_seq) alla richiesta di scambio (flip_req, lo scambio si fa alla
    // riga 261 dopo). Frame con i tick in ritardo, foto arrivate prima che il firmware finisse la
    // precedente (frame saltati) e scambi persi per poco: frame finiti dopo la riga 261 del vblank
    // della loro foto quando la foto era arrivata prima (il frame si vede uno dopo).
    struct Timing {
        long long start = -1, ticks_worst = 0, snap = -1, ui_worst = 0;
        int ticks_worst_at = 0, ui_worst_at = 0, late = 0, dropped = 0, missed = 0, frames = 0, seq = -1;
        bool ticking = false, flip_q = false, pending = false;
        // per modo (pong_top `mode` alla foto): foto, foto saltate, frame delle schermate più lungo
        int snaps_m[16] = {}, dropped_m[16] = {};
        long long worst_m[16] = {};
        int snap_mode = 0;
    } tm;
    // (le richieste si prendono prima di eval: ddr_sample)
    auto ddr_sample = [&]() {
        ddr.sample(top.DDRAM_RD, top.DDRAM_WE, uint32_t(top.DDRAM_ADDR), top.DDRAM_BURSTCNT, top.DDRAM_DIN);
    };
    auto ddr_edge = [&]() {
        ddr.edge(top.DDRAM_BUSY, top.DDRAM_DOUT_READY, top.DDRAM_DOUT);
        if (r->pong_top__DOT__logic_core__DOT__rom__DOT__miss) rom_misses++;
    };
    int frames = 0, prev_mode = -1;
    long long cycle = 0;
    // registro PONG_UILOG: ultima foto vista (ui_seq), suo ciclo e richiesta di scambio del frame prima
    int ui_seq = -1, ui_req = 0;
    long long ui_at = 0;

    // variabili di questo programma salvate nel checkpoint insieme al modello
    const auto host_vars = [&](auto&& io) {
        io(&cycle, sizeof cycle); io(&frames, sizeof frames); io(&prev_mode, sizeof prev_mode);
        io(&ui_seq, sizeof ui_seq); io(&ui_req, sizeof ui_req); io(&ui_at, sizeof ui_at);
        io(&warps, sizeof warps); io(&prev_warp, sizeof prev_warp); io(&warp_f, sizeof warp_f);
        io(&over_frames, sizeof over_frames);
        io(&loud_muted, sizeof loud_muted); io(&loud_coin, sizeof loud_coin);
        io(&music_cycles, sizeof music_cycles); io(&fx_cycles, sizeof fx_cycles);
        io(&steers, sizeof steers); io(&prev_steer, sizeof prev_steer); io(&steer_frames, sizeof steer_frames);
        io(&enc_prev, sizeof enc_prev); io(&pos_prev, sizeof pos_prev);
        io(&paddle_at, sizeof paddle_at); io(&game_at, sizeof game_at); io(&bonus_at, sizeof bonus_at);
        io(&ch_at, sizeof ch_at); io(&ch_mode, sizeof ch_mode); io(&ch_games, sizeof ch_games);
        io(&howto_at, sizeof howto_at); io(&qcf_at, sizeof qcf_at); io(&dp_at, sizeof dp_at);
        io(&bul_at, sizeof bul_at); io(&bul_end, sizeof bul_end); io(&bul_state, sizeof bul_state); io(&ch_voice, sizeof ch_voice);
        io(&sid_song, sizeof sid_song); io(&song_errors, sizeof song_errors);
        io(&end_part, sizeof end_part); io(&end_at, sizeof end_at); io(&you_wins, sizeof you_wins);
        io(&egg_round, sizeof egg_round); io(&egg_paddle, sizeof egg_paddle); io(&egg_errors, sizeof egg_errors);
        io(&tr_round, sizeof tr_round); io(&w_duels, sizeof w_duels); io(&w_errors, sizeof w_errors);
        io(&howto_phase, sizeof howto_phase); io(&howto_from, sizeof howto_from);
        io(&ghosts, sizeof ghosts); io(&prev_ghost, sizeof prev_ghost); io(&ghost_frames, sizeof ghost_frames);
        io(&ghost_px, sizeof ghost_px); io(&post_px, sizeof post_px); io(&post_frames, sizeof post_frames);
        io(&nv_on, sizeof nv_on); io(&nv_up, sizeof nv_up); io(&nv_i, sizeof nv_i); io(&nv_sub, sizeof nv_sub);
        io(&nv_errors, sizeof nv_errors); io(&an_from, sizeof an_from); io(&chal_bonus_at, sizeof chal_bonus_at);
        io(frame.data(), frame.size());
        // DDR3: contenuto, caricamento e lettura in corso
        ddr.io(io);
        io(&gfx_i, sizeof gfx_i); io(&gfx_sub, sizeof gfx_sub); io(&gfx_on, sizeof gfx_on);
        io(&rom_misses, sizeof rom_misses);
        io(&tm, sizeof tm);
    };
    const std::string ckpt = "ckpt_" + (arg.empty() ? std::string("base") : arg) +
                             (kinds_test ? "_" + std::to_string(kind_l) + std::to_string(kind_r) : std::string()) +
                             (upright ? "_u" : "");
    uint64_t key = hash_file(argv[0], 0xcbf29ce484222325ULL);
    if (!key) key = hash_file(std::string(argv[0]) + ".exe", 0xcbf29ce484222325ULL);
    key = key ? hash_file(SID_HEX, key) : 0;
    // anche il firmware (le schermate sono sue) e le ROM dello schermo a oggetti: si leggono
    // all'avvio del modello, quindi cambiano senza ricompilare
    for (const char* f : {GEN "padd_fw.rom", GEN "ui_font.hex", GEN "ui_gfx.hex", GEN "ui_gfx2.hex", GEN "padd_gfx.rom"})
        key = key ? hash_file(f, key) : 0;
    for (const char c : arg + (kinds_test ? kinds_arg : std::string()))
        key = (key ^ static_cast<unsigned char>(c)) * 0x100000001b3ULL;
    if (!key) std::printf("checkpoint disattivato: eseguibile o ROM della musica illeggibili\n");
    int ckpt_frame = -1;   // frame del checkpoint valido, -1 se manca o non vale più
    if (key && !fresh) {
        if (FILE* f = std::fopen((ckpt + ".txt").c_str(), "r")) {
            unsigned long long k;
            int n;
            if (std::fscanf(f, "%llx %d", &k, &n) == 2 && k == key) ckpt_frame = n;
            std::fclose(f);
        }
    }
    // si riparte dal checkpoint solo se nessun frame richiesto viene prima
    bool ckpt_done = ckpt_frame >= 0 && (wanted.empty() || *wanted.begin() > ckpt_frame);
    bool ckpt_due = false;
    if (ckpt_done) {
        VerilatedRestore is;
        is.open(ckpt + ".bin");
        is >> top;
        host_vars([&](void* p, size_t n) { is.read(p, n); });
        is.close();
        std::printf("ripresa dal checkpoint %s.bin al frame %d\n", ckpt.c_str(), frames);
    }

    // Simulazione lunga interrompibile: con PONG_SAVE_EVERY=N ogni N frame lo stato completo va in
    // run_<scenario>_<frame>.bin, e run_<scenario>.txt (chiave dell'eseguibile e frame) indica l'ultimo
    // scritto per intero (il .bin prima, poi il .txt; quello vecchio si cancella dopo). Con PONG_RESUME=1
    // si riparte dall'ultimo, e il registro PONG_HASHLOG tiene le righe dei frame prima della ripresa.
    const int save_every = std::getenv("PONG_SAVE_EVERY") ? std::atoi(std::getenv("PONG_SAVE_EVERY")) : 0;
    const std::string run_ckpt = "run_" + ckpt.substr(5);
    bool run_due = false, resumed = false;
    if (key && std::getenv("PONG_RESUME")) {
        if (FILE* f = std::fopen((run_ckpt + ".txt").c_str(), "r")) {
            unsigned long long k;
            int n;
            const bool ok = std::fscanf(f, "%llx %d", &k, &n) == 2 && k == key;
            std::fclose(f);
            if (ok) {
                VerilatedRestore is;
                is.open(run_ckpt + "_" + std::to_string(n) + ".bin");
                is >> top;
                host_vars([&](void* p, size_t n) { is.read(p, n); });
                is.close();
                resumed = true;
                ckpt_done = true;
                std::printf("ripresa da %s al frame %d\n", run_ckpt.c_str(), frames);
            }
        }
    }
    FILE* hash_log = nullptr;
    if (const char* hp = std::getenv("PONG_HASHLOG")) {
        if (resumed) {
            std::string keep;
            if (FILE* f = std::fopen(hp, "r")) {
                char line[128];
                while (std::fgets(line, sizeof line, f))
                    if (std::atoi(line) < frames) keep += line;
                std::fclose(f);
            }
            hash_log = std::fopen(hp, "w");
            if (hash_log) std::fputs(keep.c_str(), hash_log);
        } else {
            hash_log = std::fopen(hp, "w");
        }
    }
    // registro PONG_UILOG: alla ripresa restano le foto dei frame fino a quello della ripresa (le righe
    // "#" vanno con la foto prima)
    FILE* ui_log = nullptr;
    if (const char* up = std::getenv("PONG_UILOG")) {
        std::string keep;
        if (resumed) {
            if (FILE* f = std::fopen(up, "r")) {
                static char line[4096];
                bool on = true;
                while (on && std::fgets(line, sizeof line, f)) {
                    if (line[0] != '#' && std::atoi(line) > frames)
                        on = false;
                    else
                        keep += line;
                }
                std::fclose(f);
            }
        }
        ui_log = std::fopen(up, "w");
        if (ui_log) std::fputs(keep.c_str(), ui_log);
    }
    int run_saved = resumed ? frames : -1;   // salvataggio da cancellare al prossimo

    while (frames < last) {
        // salvataggio periodico (vedi sopra), allo stesso punto del checkpoint
        if (run_due) {
            run_due = false;
            {
                VerilatedSave os;
                os.open(run_ckpt + "_" + std::to_string(frames) + ".bin");
                os << top;
                host_vars([&](void* p, size_t n) { os.write(p, n); });
            }
            if (FILE* f = std::fopen((run_ckpt + ".txt").c_str(), "w")) {
                std::fprintf(f, "%016llx %d\n", static_cast<unsigned long long>(key), frames);
                std::fclose(f);
            }
            if (run_saved >= 0) std::remove((run_ckpt + "_" + std::to_string(run_saved) + ".bin").c_str());
            run_saved = frames;
        }
        // al primo frame di partita: si salva qui, a fine ciclo di clock e prima delle righe visibili
        if (ckpt_due) {
            ckpt_due = false;
            {
                VerilatedSave os;
                os.open(ckpt + ".bin");
                os << top;
                host_vars([&](void* p, size_t n) { os.write(p, n); });
            }
            if (FILE* f = std::fopen((ckpt + ".txt").c_str(), "w")) {
                std::fprintf(f, "%016llx %d\n", static_cast<unsigned long long>(key), frames);
                std::fclose(f);
            }
            std::printf("checkpoint %s.bin al frame %d\n", ckpt.c_str(), frames);
        }
        top.reset = ++cycle < 400000 || gfx_on;   // 20 ms di reset, o fino alla fine del caricamento
        if (gfx_on && cycle > 4000000) {
            // 200 ms: sul MiSTer la barra del caricamento resterebbe ferma
            std::fprintf(stderr, "caricamento della grafica fermo al byte %zu di %zu (ioctl_wait %d)\n",
                         gfx_i, gfx_file.size(), int(top.ioctl_wait));
            return 1;
        }
        top.egg_clear = top.reset;      // come il reset del MiSTer al caricamento del core
        // mezzo ciclo di clk (20 MHz) con i fronti di clk_cpu (60 MHz, CPU_RATIO volte): clk_cpu scende,
        // sale e scende insieme a clk, come le uscite della stessa PLL
        for (int k = 1; k <= CPU_RATIO; k++) {
            top.clk_cpu = (k % 2 == 0);
            if (k == CPU_RATIO) top.clk = 0;
            if (top.clk_cpu) ddr_sample();
            top.eval();
            if (top.clk_cpu) ddr_edge();
        }
        // caricamento della grafica (dopo la ROM del firmware, già nel modello): dall'inizio, durante il
        // reset, un byte ogni 2 cicli di clk (fermo con ioctl_wait)
        if (!gfx_on && gfx_i == 0 && !nv_on) {
            gfx_on = true;
            top.ioctl_index = 0;
            top.ioctl_download = 1;
        }
        if (gfx_on) {
            top.ioctl_wr = 0;
            if (gfx_sub == 0 && !top.ioctl_wait) {
                if (gfx_i < gfx_file.size()) {
                    top.ioctl_addr = gfx_at + gfx_i;
                    top.ioctl_dout = gfx_file[gfx_i];
                    top.ioctl_wr = 1;
                    gfx_i++;
                } else {
                    gfx_on = false;
                    top.ioctl_download = 0;
                    std::printf("frame %d: firmware e grafica caricati nella DDR3 (%zu byte)\n", frames,
                                gfx_at + gfx_file.size());
                }
            }
            if (!top.ioctl_wait) gfx_sub = (gfx_sub + 1) % 2;
        }
        if (nv_on) {
            top.ioctl_wr = 0;
            const int n = int(nv_data.size());
            if (nv_i >= 0 && nv_i < n && nv_sub == 0) {
                top.ioctl_addr = nv_i;
                if (!nv_up) {
                    top.ioctl_dout = nv_data[nv_i];
                    top.ioctl_wr = 1;
                }
            }
            if (nv_up && nv_i >= 0 && nv_i < n && nv_sub == 8) nv_got[nv_i] = top.ioctl_din;
            if (++nv_sub == 16) {
                nv_sub = 0;
                if (++nv_i > n) {
                    nv_on = false;
                    top.ioctl_download = top.ioctl_upload = 0;
                }
            }
        }
        const bool ce = top.ce_pix;
        {
            const int thc = r->pong_top__DOT__hc, tvc = r->pong_top__DOT__vc;
            const bool tbusy = r->pong_top__DOT__busy || r->pong_top__DOT__ticks_left != 0;
            const bool flip = r->pong_top__DOT__ui__DOT__flip_req;
            const int seq = r->pong_top__DOT__ui_seq;
            if (ce && thc == 0 && tvc == 240 && !top.reset) {
                tm.start = cycle;
                tm.ticking = true;
                tm.frames++;
            } else if (tm.start >= 0) {
                if (tm.ticking && !tbusy && cycle - tm.start > 8) {
                    tm.ticking = false;
                    if (cycle - tm.start > tm.ticks_worst) { tm.ticks_worst = cycle - tm.start; tm.ticks_worst_at = frames; }
                }
                if (ce && thc == 0 && tvc == 261 && tm.ticking) tm.late++;
            }
            if (seq != tm.seq) {
                if (tm.seq >= 0 && tm.pending) {
                    tm.dropped++;
                    tm.dropped_m[tm.snap_mode]++;
                }
                tm.snap_mode = r->pong_top__DOT__mode & 15;
                tm.snaps_m[tm.snap_mode]++;
                tm.seq = seq;
                tm.snap = cycle;
                tm.pending = true;
            }
            if (flip && !tm.flip_q && tm.pending) {
                tm.pending = false;
                const long long lat = cycle - tm.snap;
                if (lat > tm.ui_worst) { tm.ui_worst = lat; tm.ui_worst_at = frames; }
                tm.worst_m[tm.snap_mode] = std::max(tm.worst_m[tm.snap_mode], lat);
                // foto prima della riga 261 di questo vblank, frame finito dopo: scambio perso
                const long long due = tm.start + 26712;
                if (tm.snap >= tm.start && tm.snap < due && cycle > due) tm.missed++;
            }
            tm.flip_q = flip;
        }
        const int hc = r->pong_top__DOT__hc, vc = r->pong_top__DOT__vc;
        if (ce && hc < W && vc < H) {
            const uint32_t c = top.rgb;
            uint8_t* p = &frame[(vc * W + hc) * 3];
            p[0] = c >> 16; p[1] = c >> 8; p[2] = c;
            const uint32_t s = r->pong_top__DOT__stands__DOT__px_on ? r->pong_top__DOT__stands__DOT__px_rgb : 0;
            if (nf_test && r->pong_top__DOT__mode == 5 && r->pong_top__DOT__stands__DOT__px_on) nf_stands_px++;
            uint8_t* q = &stands[(vc * W + hc) * 3];
            q[0] = s >> 16; q[1] = s >> 8; q[2] = s;
        }
        // canali del player del SID: 0-2 la canzone, 3 gli effetti (dal frame 302: la canzone del
        // titolo si ferma al passo del player dopo il muto)
        const int sid_active = r->pong_top__DOT__sid__DOT__active;
        if (mute_test && frames >= 302 && frames < start_at && sid_active != 0)
            (frames >= coin_at && frames < coin_at + 30 ? loud_coin : loud_muted)++;
        // "ending": la voce "YOU WIN!" parte (impulso di un ciclo)
        if (end_test && r->pong_top__DOT__call_go && r->pong_top__DOT__call_id == 11) {
            you_wins++;
            std::printf("frame %d: voce YOU WIN! nel modo %d\n", frames, int(r->pong_top__DOT__mode));
        }
        // "perfect": la voce "PERFECT!" (voce 12) con il GAME OVER, e nessuna YOU WIN (11)
        if (perfect_test && r->pong_top__DOT__call_go &&
            (r->pong_top__DOT__call_id == 12 || r->pong_top__DOT__call_id == 11))
            std::printf("frame %d: voce %s nel modo %d\n", frames,
                        r->pong_top__DOT__call_id == 12 ? "PERFECT!" : "YOU WIN!", int(r->pong_top__DOT__mode));
        // PONG_UILOG=file: a ogni foto dello stato delle schermate (pong_top, `uis`) il numero del frame
        // che il firmware ne costruisce (il prossimo) e i registri, per paddws-ui-sim
        {
            // fine del frame del firmware (richiesta di scambio): cicli dalla foto e riga del video
            if (ui_log && r->pong_top__DOT__ui__DOT__flip_req && !ui_req)
                std::fprintf(ui_log, "# %d cicli dalla foto, riga %d\n", int(cycle - ui_at), vc);
            if (ui_log) ui_req = r->pong_top__DOT__ui__DOT__flip_req;
            if (ui_log && int(r->pong_top__DOT__ui_seq) != ui_seq) {
                ui_seq = r->pong_top__DOT__ui_seq;
                ui_at = cycle;
                std::fprintf(ui_log, "%d", frames + 1);
                const auto& uis = r->pong_top__DOT__uis;
                for (size_t i = 0; i < sizeof(uis) / sizeof(uint32_t); i++)
                    std::fprintf(ui_log, " %08x", uint32_t(uis[i]));
                std::fprintf(ui_log, "\n");
                std::fflush(ui_log);
            }
        }
        if (music_test) {
            if ((sid_active & 7) != 0 || r->pong_top__DOT__sid__DOT__song_q != 0) music_cycles++;
            if (sid_active & 8) fx_cycles++;
        }
        if (ce && hc == 0 && vc == 261) {
            // PONG_HASHLOG=file: per ogni frame finito numero, modo e impronta FNV-1a dell'immagine, per
            // confrontare due versioni del core frame per frame (usare -f: dal checkpoint mancano i primi)
            if (hash_log) {
                uint64_t h = 0xcbf29ce484222325ULL;
                for (const uint8_t b : frame) h = (h ^ b) * 0x100000001b3ULL;
                std::fprintf(hash_log, "%d %d %016llx\n", frames, int(r->pong_top__DOT__mode),
                             static_cast<unsigned long long>(h));
                std::fflush(hash_log);
            }
            frames++;
            if (save_every > 0 && frames % save_every == 0) run_due = true;
            top.attract_mute = mute_test && frames >= 300;
            // "warp": a ogni palla in arrivo, non ancora oltre la mezzeria (anche alla battuta), riceve
            // TELEPORT armato, così salta alla mezzeria (la logica è ferma in questa riga del frame)
            // PONG_WARP_MORPH=1: la racchetta del giocatore (sinistra) cambia forma a ogni punto della CPU
            // come OMEGA (Match::set_morph), così i salti del TELEPORT arrivano dopo le trasformazioni
            const bool warp_morph = warp_test && std::getenv("PONG_WARP_MORPH");
            if (warp_morph && r->pong_top__DOT__mode == 7) r->pong_top__DOT__match_morph = 1;
            if (warp_test && r->pong_top__DOT__mode == 5 && armed(r, 0) == 8 &&
                int32_t(r->pong_top__DOT__ball_vx) < 0 && int32_t(r->pong_top__DOT__ball_x) >= (W / 2) * 65536 &&
                (!warp_morph || (word(r, W_SCORES) >> 16) >= 2))   // con le trasformazioni: dopo la seconda
                set_armed(r, 0, 0);
            // "steer": la CPU di destra riceve STEER armato a ogni palla verso di sé
            const int steer = (r->pong_top__DOT__next_flags >> 5) & 1;
            if (steer_test && r->pong_top__DOT__mode == 5 && armed(r, 1) == 8 &&
                int32_t(r->pong_top__DOT__ball_vx) > 0 && !steer)
                set_armed(r, 1, 6);
            if (steer_test && steer && !prev_steer) {
                steers++;
                steer_frames = 0;
            }
            if (!armed_test) prev_steer = steer;   // in "armed" lo aggiorna il suo blocco, più avanti
            const bool steer_shot = steer_test && steer && steers <= 2 && steer_frames++ % 4 == 0;
            if (steer_test && steers >= 2 && !steer) break;
            // "ghost": GHOST alla CPU, SLOW al giocatore (coda degli effetti); con GHOST in volo, nel frame
            // appena disegnato, pixel grigi o gialli attorno alla palla ma fuori da palla e racchette
            const int ghost = r->pong_top__DOT__next_flags & 1;
            int ghost_joy = 0;
            if (ghost_test && paddle_at < 0 && r->pong_top__DOT__pick_paddle) paddle_at = frames;
            if (ghost_test && r->pong_top__DOT__mode == 5) {
                const int vx = int32_t(r->pong_top__DOT__ball_vx);
                if (armed(r, 1) == 8 && vx > 0 && !ghost) set_armed(r, 1, 4);
                if (armed(r, 0) == 8 && vx < 0) set_armed(r, 0, 2);
                // palla potenziata (parola 4, boost 1,5) nel frame che si fotografa adesso: la coda
                // degli effetti è accesa sempre, con GHOST e dopo
                if (ghosts >= 1 || ghost) word(r, 4) = 0x18000;
                const int by = int32_t(r->pong_top__DOT__ball_y) >> 16, py = int32_t(r->pong_top__DOT__pad0_y) >> 16;
                if (by > py + 4) ghost_joy |= 0x08;
                else if (by < py - 4) ghost_joy |= 0x04;
            }
            if (ghost_test && ghost && !prev_ghost) {
                ghosts++;
                ghost_frames = 0;
            }
            prev_ghost = ghost;
            const bool ghost_shot = ghost_test && ((ghost && ghosts <= 1 && ghost_frames % 3 == 0) || (!ghost && ghosts >= 1 && post_frames % 10 == 0 && post_frames < 40));
            // pixel grigi o gialli (non bianchi) attorno alla palla, fuori dalla palla e dal suo alone, con la
            // palla lontana dalle racchette; con GHOST devono mancare, dopo GHOST (SLOW, boost) di solito no
            auto tail_px = [&]() {
                const int cx = int32_t(r->pong_top__DOT__ball_x) >> 16, cy = H - (int32_t(r->pong_top__DOT__ball_y) >> 16);
                if (cx < 80 || cx > W - 80) return -1;
                int n = 0;
                for (int yy = std::max(30, cy - 40); yy < std::min(H, cy + 40); yy++)
                    for (int xx = cx - 40; xx < cx + 40; xx++) {
                        if (std::abs(xx - cx) <= 12 && std::abs(yy - cy) <= 12) continue;
                        if (xx == W / 2 - 1 || xx == W / 2) continue;   // linea centrale
                        const uint8_t* q = &frame[(yy * W + xx) * 3];
                        if (q[0] != 0 && q[0] != 255 && (q[0] == q[1] || q[0] > q[2] + 40)) n++;
                    }
                return n;
            };
            if (ghost_test && ghost && ghosts <= 1) {
                const int n = tail_px();
                if (n > 0) ghost_px += n;
                ghost_frames++;
            }
            if (ghost_test && !ghost && ghosts >= 1 && post_frames < 40) {
                const int n = tail_px();
                if (n > 0) post_px += n;
                post_frames++;
            }
            if (ghost_test && ghosts >= 1 && !ghost && post_frames >= 40) {
                std::printf("ghost: %d GHOST, pixel di coda attorno alla palla %d (attesi 0); dopo GHOST %d (> 0 se la palla passa al centro del campo)\n",
                            ghosts, ghost_px, post_px);
                break;
            }
            // "win": a partita iniziata il punteggio va a 10-10, il prossimo punto la chiude
            if (story_test && frames == 30) {
                // dritti alla storia: la prima pagina comincia al frame 31
                r->pong_top__DOT__mode = 2;
                r->pong_top__DOT__mframe = 0;
            }
            if ((skip_attract || egg_test) && frames == 2) {
                r->pong_top__DOT__mode = 3;   // M_TITLE
                r->pong_top__DOT__mframe = 0;
            }
            // "nvram": file scartati, poi quello buono; ogni volta si rilegge l'immagine
            if (nv_test) {
                if (frames == 2) {
                    r->pong_top__DOT__mode = 3;   // M_TITLE
                    r->pong_top__DOT__mframe = 0;
                }
                const std::vector<uint8_t> good = nv_image(nv_table);
                std::vector<uint8_t> bad_sum = good, ascending, shortened(good.begin(), good.begin() + 100);
                bad_sum[50] ^= 0x01;
                std::vector<NvEntry> asc = nv_table;
                std::swap(asc[3], asc[4]);
                ascending = nv_image(asc);
                auto check = [&](const char* what, const std::vector<uint8_t>& want) {
                    const bool same = nv_got == want;
                    std::printf("nvram, %s: %s\n", what, same ? "OK" : "DIVERSA");
                    if (!same) {
                        nv_errors++;
                        for (int i = 0; i < 192; i++)
                            if (nv_got[i] != want[i]) std::printf("  byte %d: %02x, atteso %02x\n", i, nv_got[i], want[i]);
                    }
                };
                if (frames == 3) nv_start(true, std::vector<uint8_t>(192, 0));
                if (frames == 4) {
                    // classifica iniziale: intestazione, iniziali PAD e somma di controllo giuste
                    nv_default = nv_got;
                    uint8_t sum = 0;
                    for (uint8_t b : nv_got) sum += b;
                    const bool ok = nv_got[0] == 'P' && nv_got[1] == 'W' && nv_got[2] == 'S' && nv_got[3] == 1 &&
                                    nv_got[16] == 25 && nv_got[17] == 10 && nv_got[18] == 13 && sum == 0x5A;
                    std::printf("nvram, classifica iniziale riletta: %s\n", ok ? "OK" : "SBAGLIATA");
                    nv_errors += !ok;
                    nv_start(false, bad_sum);
                }
                if (frames == 5) nv_start(true, std::vector<uint8_t>(192, 0));
                if (frames == 6) { check("somma sbagliata scartata", nv_default); nv_start(false, ascending); }
                if (frames == 7) nv_start(true, std::vector<uint8_t>(192, 0));
                if (frames == 8) { check("punti in ordine crescente scartati", nv_default); nv_start(false, shortened); }
                if (frames == 9) nv_start(true, std::vector<uint8_t>(192, 0));
                if (frames == 10) { check("file troncato scartato", nv_default); nv_start(false, good); }
                if (frames == 11) nv_start(true, std::vector<uint8_t>(192, 0));
                if (frames == 12) {
                    check("file buono riletto identico", good);
                    const int req = top.ioctl_upload_req;
                    std::printf("nvram, richiesta di salvataggio senza modifiche: %d (attesa 0)\n", req);
                    nv_errors += req != 0;
                    const int un = r->pong_top__DOT__train_unlock_r;
                    std::printf("nvram, allenamento dopo il file senza sblocco: %d (atteso 0)\n", un);
                    nv_errors += un != 0;
                    nv_start(false, nv_image(nv_table, 1));
                }
                if (frames == 13) nv_start(true, std::vector<uint8_t>(192, 0));
                if (frames == 14) {
                    check("file con lo sblocco riletto identico", nv_image(nv_table, 1));
                    const int un = r->pong_top__DOT__train_unlock_r, req = top.ioctl_upload_req;
                    std::printf("nvram, allenamento sbloccato dal file: %d (atteso 1), richiesta di salvataggio %d (attesa 0)\n",
                                un, req);
                    nv_errors += un != 1 || req != 0;
                    nv_start(false, good);
                }
                if (frames == 15) nv_start(true, std::vector<uint8_t>(192, 0));
                if (frames == 16) check("il file senza sblocco non lo toglie", nv_image(nv_table, 1));
                if (frames == 30) {
                    r->pong_top__DOT__mode = 12;   // M_SCORES
                    r->pong_top__DOT__mframe = 0;
                }
                if (frames == 50) {
                    FILE* f = std::fopen("nv_scores.ppm", "wb");
                    std::fprintf(f, "P6\n%d %d\n255\n", W, H);
                    std::fwrite(frame.data(), 1, frame.size(), f);
                    std::fclose(f);
                    std::printf("nvram: %d errori (attesi 0)\n", nv_errors);
                    break;
                }
            }
            if (win_test && frames == start_at + 400) {
                set_score(r, 0, perfect_test ? 11 : 10);
                set_score(r, 1, perfect_test ? 0 : 10);
            }
            if (music_test && r->pong_top__DOT__mode == 6 && ++over_frames == 120) break;
            // GAME OVER (modo 6): il frame 30; con PERFECT anche il timbro a scala 8 e 4 (frame 5 e 9,
            // dopo il lampo del punto); senza, lo schermo nero dopo la chiusura (frame 200) e la durata,
            // AT_GAME_OVER_FRAMES + AT_GAME_OVER_BLACK
            if (win_test && r->pong_top__DOT__mode == 6) {
                ++over_frames;
                std::string name;
                if (over_frames == 30) name = "win_" + arg + ".ppm";
                if (perfect_test && (over_frames == 5 || over_frames == 9))
                    name = "win_" + arg + "_stamp" + std::to_string(over_frames) + ".ppm";
                if (!perfect_test && over_frames == 200) name = "win_" + arg + "_black.ppm";
                if (!name.empty()) {
                    FILE* f = std::fopen(name.c_str(), "wb");
                    std::fprintf(f, "P6\n%d %d\n255\n", W, H);
                    std::fwrite(frame.data(), 1, frame.size(), f);
                    std::fclose(f);
                }
                if (perfect_test && over_frames == 30) break;
            } else if (win_test && over_frames > 0) {
                std::printf("GAME OVER durato %d frame (attesi 300)\n", over_frames);
                break;
            }
            const int warp = r->pong_top__DOT__warp_on;
            if (warp_test && std::getenv("WARP_DEBUG") && frames % 20 == 0 && frames > start_at + 130)
                std::printf("f%d modo %d armato %d x %d vx %d warp %d\n", frames, int(r->pong_top__DOT__mode),
                            armed(r, 0), int(int32_t(r->pong_top__DOT__ball_x)) >> 16,
                            int(int32_t(r->pong_top__DOT__ball_vx)), warp);
            // salto del TELEPORT: un fotogramma ogni 2 finché la racchetta non è uscita, per 3 salti
            if (warp_test && warp && !prev_warp) {
                warps++;
                warp_f = 0;
                if (warp_morph)
                    std::printf("frame %d: salto %d del TELEPORT, racchetta sinistra di tipo %d (punti della CPU %d)\n", frames,
                                warps, int(word(r, 45) & 7), int(word(r, W_SCORES) >> 16));
            }
            const bool warp_end = warp_test && !warp && prev_warp;
            prev_warp = warp;
            const bool warp_shot = warp_test && warps <= 3 && warps > 0 && (warp || warp_end) && warp_f % 2 == 0;
            if (warp_test && warps >= 3 && warp_end) break;
            const bool pick_shot = steer_test && (frames == start_at + 25 || frames == start_at + 75);
            // "kinds": tipi imposti all'inizio della scelta della racchetta, poi A del giocatore
            if (kinds_test && paddle_at < 0 && r->pong_top__DOT__pick_paddle) paddle_at = frames;
            if (kinds_test && paddle_at >= 0 && frames == paddle_at + 5) {
                r->pong_top__DOT__kind_cur[0] = kind_l;
                r->pong_top__DOT__kind_cur[1] = kind_r;
            }
            if (kinds_test && game_at < 0 && r->pong_top__DOT__mode == 5) game_at = frames;
            // PONG_KINDS_SUPER=1: dopo 150 frame di partita tutti e due con il SUPER armato (codice 5): la
            // racchetta ruota e si vedono le righe di rotazione
            static const bool kinds_super = std::getenv("PONG_KINDS_SUPER") != nullptr;
            if (kinds_super && kinds_test && game_at >= 0 && r->pong_top__DOT__mode == 5 && frames > game_at + 150)
                for (int side = 0; side < 2; side++)
                    if (armed(r, side) != 5) set_armed(r, side, 5);
            const bool kpick_shot = kinds_test && paddle_at >= 0 && (frames == paddle_at + 20 || frames == paddle_at + 40);
            static const bool kinds_every = std::getenv("PONG_KINDS_EVERY") != nullptr;
            const bool kgame_shot = kinds_test && game_at >= 0 && frames > game_at + 180 &&
                                    ((frames - game_at) % 40 == 0 || (frames - game_at <= 480 && (frames - game_at) % 10 == 0) ||
                                     (kinds_every && frames - game_at >= 300 && frames - game_at <= 340));
            if (kinds_test && game_at >= 0 && frames > game_at + 1000) break;
            // "challenge": un fotogramma per schermata, poi si passa oltre
            bool ch_shot = false;
            std::string ch_name;
            if (anim_test) {
                // "anim": presentazioni (livello da 0, frame dell'entrata, giocatore a destra) e fine
                // partita (tipo, frame); a coppie di frame: nel primo si imposta, nel secondo si salva
                struct IntroShot { int lvl, age, right; };
                static const IntroShot intro_plan[] = {
                    {0, 20, 0}, {0, 50, 0}, {0, 86, 0}, {0, 126, 0}, {0, 170, 0},
                    {1, 20, 0}, {1, 28, 0}, {1, 40, 0}, {1, 70, 0}, {1, 120, 0},
                    {2, 46, 0}, {2, 50, 0}, {2, 66, 0}, {2, 74, 0}, {2, 112, 0},
                    {3, 20, 0}, {3, 50, 0}, {3, 80, 0}, {3, 95, 0}, {3, 130, 0}, {3, 170, 0},
                    {4, 20, 0}, {4, 30, 0}, {4, 45, 0}, {4, 80, 0}, {4, 100, 0}, {4, 115, 0}, {4, 30, 1},
                    {5, 10, 0}, {5, 17, 0}, {5, 19, 0}, {5, 32, 0}, {5, 46, 0}, {5, 62, 0}, {5, 100, 0}, {5, 32, 1},
                    {6, 14, 0}, {6, 40, 0}, {6, 70, 0}, {6, 84, 0}, {6, 100, 0}, {6, 104, 0}, {6, 160, 0},
                    // presentazioni finite (dopo FIRST TO n di TITAN, al 214)
                    {0, 230, 0}, {1, 230, 0}, {2, 230, 0}, {3, 230, 0}, {4, 230, 0}, {5, 230, 0}, {6, 230, 0}, {4, 230, 1},
                };
                struct OverShot { int kind, age; };   // 0 YOU WIN, 1 PERFECT, 2 CPU WINS, 3 GAME OVER
                static const OverShot over_plan[] = {
                    {0, 8}, {0, 16}, {0, 22}, {0, 30}, {0, 50}, {0, 60}, {0, 80},
                    {1, 4}, {1, 8}, {1, 12}, {1, 14}, {1, 30}, {1, 52}, {1, 56},
                    {2, 14}, {2, 22}, {2, 40},
                    {3, 24}, {3, 52}, {3, 60}, {3, 70}, {3, 100}, {3, 112}, {3, 125}, {3, 160}, {3, 166}, {3, 170}, {3, 176}, {3, 200},
                };
                static const char* over_names[] = {"youwin", "perfect", "cpuwins", "gameover"};
                const int n_intro = sizeof intro_plan / sizeof intro_plan[0];
                const int n_over = sizeof over_plan / sizeof over_plan[0];
                const int m = r->pong_top__DOT__mode;
                if (m != ch_mode) {
                    ch_mode = m;
                    ch_at = frames;
                    if (m == 5) ch_games++;
                }
                const int t = frames - ch_at;
                if (m == 8 && ch_games == 0 && t >= 2) {
                    const int i = (t - 2) / 2;
                    if (i < n_intro && (t - 2) % 2 == 0) {
                        r->pong_top__DOT__ch_level = intro_plan[i].lvl;
                        r->pong_top__DOT__ch_side = intro_plan[i].right;
                        r->pong_top__DOT__mframe = intro_plan[i].age - 1;
                    } else if (i < n_intro) {
                        ch_shot = true;
                        ch_name = "an_in" + std::to_string(intro_plan[i].lvl + 1) + "_" +
                                  std::to_string(intro_plan[i].age) + (intro_plan[i].right ? "_r" : "");
                    } else if (i == n_intro) {
                        r->pong_top__DOT__ch_level = 0;
                        r->pong_top__DOT__ch_side = 0;
                        r->pong_top__DOT__mframe = 235;                 // la presentazione finisce
                    }
                }
                if (m == 5 && t == 1) r->pong_top__DOT__mframe = 179;  // niente conto alla rovescia
                if ((m == 5 || m == 6) && ch_games == 1 && frames - ch_at >= 0) {
                    if (an_from < 0 && m == 5 && t == 60) an_from = frames;
                    if (an_from >= 0) {
                        const int k = frames - an_from, i = k / 2;
                        if (i >= n_over) break;
                        const OverShot& o = over_plan[i];
                        if (k % 2 == 0) {
                            set_score(r, 0, (o.kind <= 1) ? 7 : 1);
                            set_score(r, 1, (o.kind == 1) ? 0 : (o.kind == 0) ? 1 : 7);
                            r->pong_top__DOT__duel = o.kind == 3;
                            r->pong_top__DOT__mode = 6;
                            r->pong_top__DOT__mframe = o.age > 0 ? o.age - 1 : 0;
                        } else {
                            ch_shot = true;
                            ch_name = std::string("an_") + over_names[o.kind] + "_" + std::to_string(o.age);
                        }
                    }
                }
            } else if (ch_test) {
                const int m = r->pong_top__DOT__mode;
                if (m != ch_mode) {
                    ch_mode = m;
                    ch_at = frames;
                    if (m == 5) ch_games++;
                }
                const int t = frames - ch_at;
                // voce del SID nella presentazione (nome dell'avversario): stato del suo player a ogni
                // cambio (1 preparazione, 7 gate, 2 attacco, 3 campioni, 4-6 chiusura, 0 fermo)
                const int vs = r->pong_top__DOT__sid__DOT__vstate;
                if (vs != ch_voice) {
                    std::printf("frame %d: modo %d (frame %d del modo), voce del SID nello stato %d\n", frames, m, t, vs);
                    ch_voice = vs;
                }
                if (paddle_at < 0 && r->pong_top__DOT__pick_paddle) paddle_at = frames;
                if (m == 8 && t == 65) { ch_shot = true; ch_name = "ch_intro" + std::to_string(ch_games + 1); }
                // nella prima presentazione anche gli avversari degli altri livelli (uno per tipo di
                // racchetta, livello impostato un frame prima della fotografia) e due con il giocatore a
                // destra (racchetta rivolta a destra); poi il livello 1 e il lato sinistro come prima
                if (m == 8 && ch_games == 0 && t >= 66 && t < 84 && t % 2 == 0) {
                    const int k = (t - 66) / 2;
                    r->pong_top__DOT__ch_level = k < 7 ? k : k == 7 ? 4 : 5;
                    r->pong_top__DOT__ch_side = k >= 7;
                }
                if (m == 8 && ch_games == 0 && t >= 67 && t < 85 && t % 2 == 1) {
                    const int k = (t - 67) / 2;
                    ch_shot = true;
                    ch_name = k < 7 ? "ch_lvl" + std::to_string(k + 1) : "ch_lvl" + std::to_string(k == 7 ? 5 : 6) + "_right";
                }
                if (m == 8 && ch_games == 0 && t == 85) {
                    r->pong_top__DOT__ch_level = 0;
                    r->pong_top__DOT__ch_side = 0;
                }
                const bool cd_kept = laser_test && ch_games == 1;               // conto alla rovescia vero
                if (m == 5 && t == 1 && !cd_kept) r->pong_top__DOT__mframe = 179;  // niente conto alla rovescia
                if (m == 5 && cd_kept)
                    for (int lt : {30, 60, 92, 100, 115, 122, 136, 150, 240})
                        if (t == lt) { ch_shot = true; ch_name = "laser_" + std::to_string(lt); }
                if (m == 5 && t == 60 && !cd_kept) { ch_shot = true; ch_name = "ch_game" + std::to_string(ch_games); }
                if (m == 5 && t == (cd_kept ? 250 : 70)) {
                    // primo livello vinto, secondo perso
                    if (ch_games == 1) set_score(r, 0, 7);
                    else set_score(r, 1, 7);
                }
                if (m == 6 && t == 3) { ch_shot = true; ch_name = "ch_over" + std::to_string(ch_games); }  // perso: solo CPU WINS
                if (m == 6 && t == 5) r->pong_top__DOT__mframe = 175;          // GAME OVER breve
                if (m == 9 && t == 65) { ch_shot = true; ch_name = "ch_clear"; }
                if (m == 10 && t == 65) { ch_shot = true; ch_name = "ch_continue"; }
                if (m == 10 && t == 70) r->pong_top__DOT__mframe = 595;        // continue scaduto
                if (m == 10 && t == 80) { ch_shot = true; ch_name = "ch_cont_over"; }  // poi GAME OVER
                if (m == 10 && t == 81) r->pong_top__DOT__mframe = 175;        // GAME OVER breve
                if (m == 11 && (t == 20 || t == 75)) { ch_shot = true; ch_name = "ch_initials" + std::to_string(t); }
                if (m == 12 && t == 30) { ch_shot = true; ch_name = "ch_scores"; }
                if (m == 12 && t == 31) break;
            }
            // "supers": HOW TO PLAY con il joystick e con la manopola, poi Start; in partita barre piene
            // ogni secondo, mezzaluna + A e, con la palla vicina, avanti-giù-giù/avanti + A
            bool sup_shot = false;
            std::string sup_name;
            int sup_joy = 0;
            if (sup_test) {
                const int m = r->pong_top__DOT__mode;
                if (paddle_at < 0 && r->pong_top__DOT__pick_paddle) paddle_at = frames;
                if (m == 13 && howto_at < 0) howto_at = frames;
                if (m == 13) {
                    const int t = frames - howto_at;
                    top.control = (t >= 35 && t < 50) ? 2 : 0;
                    if (t == 30 || t == 45 || t == 55) {
                        sup_shot = true;
                        sup_name = t == 30 ? "howto_joy" : t == 45 ? "howto_knob" : "howto_skip";
                    }
                    if (t == 60) sup_joy = 0x100;    // Start salta la schermata
                }
                if (m == 5 && game_at < 0) game_at = frames;
                if (m == 5 && frames == game_at + 1) r->pong_top__DOT__mframe = 179;   // niente conto alla rovescia
                if (m == 5 && game_at >= 0) {
                    const int t = frames - game_at;
                    // il giocatore insegue la palla (y verso l'alto nella logica): anche con RISING STRIKE
                    // armata, che vale per il colpo successivo
                    const int by = int32_t(r->pong_top__DOT__ball_y) >> 16, py = int32_t(r->pong_top__DOT__pad0_y) >> 16;
                    if (by > py + 4) sup_joy |= 0x08;
                    else if (by < py - 4) sup_joy |= 0x04;
                    if (t % 60 == 0) {
                        set_meter(r, 0, 64);
                        set_meter(r, 1, 64);
                    }
                    // mezzaluna + A: giù, giù-avanti, avanti, avanti + A ("armed": dopo la guida della CPU)
                    const bool steered = steers >= 1 && !((r->pong_top__DOT__next_flags >> 5) & 1);
                    if (qcf_at < 0 && t >= 120 && int32_t(r->pong_top__DOT__ball_vx) > 0 &&
                        (!armed_test || steered || t > 1500))
                        qcf_at = frames;
                    if (qcf_at >= 0) {
                        const int q = frames - qcf_at;
                        if (q < 3) sup_joy = 0x04;
                        else if (q < 6) sup_joy = 0x05;
                        else if (q < 8) sup_joy = 0x01;
                        else if (q == 8) sup_joy = 0x11;
                    }
                    // avanti, giù, giù-avanti + A con la palla vicina e la racchetta lontana da lei
                    const int bx = int32_t(r->pong_top__DOT__ball_x) >> 16;
                    if (dp_at < 0 && qcf_at >= 0 && frames > qcf_at + 300 && int32_t(r->pong_top__DOT__ball_vx) < 0 &&
                        bx < 110 && bx > 60)
                        dp_at = frames;
                    if (dp_at >= 0) {
                        const int q = frames - dp_at;
                        if (q < 3) sup_joy = 0x01;
                        else if (q < 6) sup_joy = 0x04;
                        else if (q < 8) sup_joy = 0x05;
                        else if (q == 8) sup_joy = 0x15;
                    }
                    if (qcf_at >= 0 && frames - qcf_at <= 120 && (frames - qcf_at) % 4 == 0) {
                        sup_shot = true;
                        sup_name = "sup_q" + std::to_string(frames - qcf_at);
                    }
                    // RISING STRIKE armata, il colpo e l'impennata oltre i 7/8 del campo (livello 2)
                    if (dp_at >= 0 && frames - dp_at <= 160 && (frames - dp_at) % 4 == 0) {
                        sup_shot = true;
                        sup_name = "sup_r" + std::to_string(frames - dp_at);
                    }
                    if (t % 40 == 0) { sup_shot = true; sup_name = "sup_t" + std::to_string(t); }
                    // la scritta di una mossa, che c'è solo al colpo (la mossa armata non scrive niente):
                    // stampa quando comincia e la salva al frame 8, gialla (sup_hit<mossa>_<frame>)
                    const int lm = r->pong_top__DOT__label_move, lk = r->pong_top__DOT__label_kind;
                    if (lm && r->pong_top__DOT__label_frames && r->pong_top__DOT__label_age == 0)
                        std::printf("frame %d: mossa %d (%s), barre %d %d\n", frames, lm,
                                    lk == 2 ? "colpo" : "tipo inatteso", meter(r, 0), meter(r, 1));
                    if (lm && lk == 2 && r->pong_top__DOT__label_frames && r->pong_top__DOT__label_age == 8) {
                        sup_shot = true;
                        sup_name = "sup_hit" + std::to_string(lm) + "_" + std::to_string(frames);
                    }
                    if (dp_at >= 0 && frames > dp_at + 400) break;
                }
            }
            // "armed": nei frame 10-99 della partita la riserva del giocatore (a sinistra) ha CURVE e SUPER
            // e il bonus armato SMASH, riscritti a ogni frame, con il posto a schermo dello SMASH 0, 1 e 2
            // (30 frame ciascuno; selezionato il SUPER, il CURVE, il SUPER: il segno deve essere nel posto
            // 2, 0, 1): arm_s<posto>_<frame della partita> ogni 2 frame a metà di ogni posto (il lampeggio
            // cambia ogni 4). Al frame 100 riserva vuota e niente armato. Dal frame 100 la CPU riceve STEER
            // armato a ogni palla verso di sé finché non guida un tiro (arm_steer_<frame della guida>, ogni
            // 4 frame); finita la guida (o dal frame 1500) il giocatore fa le mosse di "supers" (sup_q*: la
            // barra bianca lampeggia con STRAIGHT SHOT armato, sup_r*: gialla con RISING STRIKE; sup_hit*: la
            // scritta al colpo). Finisce 60 frame dopo RISING STRIKE armata.
            bool arm_shot = false;
            std::string arm_name;
            if (armed_test && r->pong_top__DOT__mode == 5 && game_at >= 0) {
                const int t = frames - game_at;
                uint32_t& w0 = word(r, W_PLAYER0);
                if (t >= 10 && t < 100) {
                    const int slot = (t - 10) / 30, sel = slot == 1 ? 0 : 1;
                    const int res[3] = {3, 5, 8};   // CURVE, SUPER, posto vuoto
                    for (int k = 0; k < 3; k++) patch(r, PATCH_RESERVE, k, res[k]);
                    patch(r, PATCH_SELECTED, 0, sel);
                    // parola del giocatore: riserva e selezionato (restano animazione e pausa)
                    w0 = (w0 & 0x3FF0C000u) | 3u | 5u << 4 | 8u << 8 | uint32_t(sel) << 12;
                    set_armed(r, 0, 1, slot);   // SMASH
                    if ((t - 10) % 30 >= 10 && (t - 10) % 30 < 20 && t % 2 == 0) {
                        arm_shot = true;
                        arm_name = "arm_s" + std::to_string(slot) + "_" + std::to_string(t);
                    }
                }
                if (t == 100) {
                    for (int k = 0; k < 3; k++) patch(r, PATCH_RESERVE, k, 8);
                    patch(r, PATCH_SELECTED, 0, 0);
                    w0 = (w0 & 0x3FF0C000u) | 0x888u;
                    set_armed(r, 0, 8);
                }
                const int steer = (r->pong_top__DOT__next_flags >> 5) & 1;
                if (t >= 100 && steers == 0 && armed(r, 1) == 8 && int32_t(r->pong_top__DOT__ball_vx) > 0 && !steer)
                    set_armed(r, 1, 6);
                if (steer && !prev_steer) {
                    steers++;
                    steer_frames = 0;
                }
                prev_steer = steer;
                if (steer && steers == 1 && steer_frames++ % 4 == 0) {
                    arm_shot = true;
                    arm_name = "arm_steer_" + std::to_string(steer_frames - 1);
                }
                if (dp_at >= 0 && frames > dp_at + 60) break;
            }
            // "howto": HOW TO PLAY dal frame 2; i giri dell'animazione durano 145 frame col joystick e 132
            // con la manopola (moves_ui.rs a 60 Hz)
            bool ht_shot = false;
            std::string ht_name;
            if (howto_test) {
                static const int joy_at[] = {4, 17, 30, 43, 48, 56, 66, 110};
                static const int knob_at[] = {4, 17, 30, 35, 44, 56, 100};
                static const char* names[] = {"joy", "spin", "paddle"};
                if (frames == howto_from) {
                    r->pong_top__DOT__mode = 13;   // M_HOWTO
                    r->pong_top__DOT__mframe = 0;
                }
                const int t = frames - howto_from;
                top.control = howto_phase == 0 ? 0 : howto_phase == 1 ? 2 : 1;
                for (const int a : howto_phase == 0 ? std::vector<int>(joy_at, joy_at + 8) : std::vector<int>(knob_at, knob_at + 7))
                    if (t == a && (howto_phase < 2 || a == 44)) {
                        char nm[40];
                        std::snprintf(nm, sizeof nm, "howto_%s_%03d", names[howto_phase], t);
                        ht_shot = true;
                        ht_name = nm;
                    }
                if ((howto_phase == 0 && t == 112) || (howto_phase == 1 && t == 101)) {
                    r->pong_top__DOT__mode = 3;    // un frame di titolo: l'animazione riparte da capo
                    howto_phase++;
                    howto_from = frames + 1;
                }
                if (howto_phase == 2 && t == 45) break;
            }
            // "bullet": il giocatore insegue la palla; BULLET nella riserva e capsula BULLET verso la CPU,
            // poi Y con la palla in arrivo
            bool bul_shot = false;
            std::string bul_name;
            int bul_joy = 0;
            if (bul_test) {
                const int m = r->pong_top__DOT__mode;
                if (paddle_at < 0 && r->pong_top__DOT__pick_paddle) paddle_at = frames;
                if (m == 5 && game_at < 0) game_at = frames;
                if (m == 5 && frames == game_at + 1) r->pong_top__DOT__mframe = 179;   // niente conto alla rovescia
                if (m == 5 && game_at >= 0) {
                    const int t = frames - game_at;
                    const int by = int32_t(r->pong_top__DOT__ball_y) >> 16, py = int32_t(r->pong_top__DOT__pad0_y) >> 16;
                    if (by > py + 4) bul_joy |= 0x08;
                    else if (by < py - 4) bul_joy |= 0x04;
                    auto& lg = *r;
                    if (t == 200) {
                        // codici a 4 bit: 7 BULLET, 1 SMASH, 8 posto vuoto; selezionato il primo
                        const int res[3] = {7, 1, 8};
                        for (int k = 0; k < 3; k++) patch(r, PATCH_RESERVE, k, res[k]);
                        patch(r, PATCH_SELECTED, 0, 0);
                        patch(r, PATCH_ARMED, 0, 8);
                        patch(r, PATCH_COOLDOWN, 0, 0);
                        // parola del giocatore: riserva, selezionato, armato e pausa (resta l'animazione)
                        word(r, W_PLAYER0) = (word(r, W_PLAYER0) & 0xC000u) | 7u | 1u << 4 | 8u << 8 | 8u << 16;
                        // capsula BULLET dalla mezzeria verso la CPU (P_CAPSULE_SPEED, P_CAPSULE_DRIFT)
                        const uint32_t cap[4] = {uint32_t(W / 2) << 16, 70u << 16, 18432u, 2212u};
                        patch(r, PATCH_CAPSULE, 3, 7);
                        for (int k = 0; k < 4; k++) {
                            patch(r, PATCH_CAPSULE_X + k, 3, cap[k]);
                            word(r, W_CAPS + 15 + k) = cap[k];
                        }
                        word(r, W_CAPS + 19) = 8 | 7;
                    }
                    if (bul_at < 0 && t > 200 && lg.pong_top__DOT__serve_timer == 0 &&
                        int32_t(r->pong_top__DOT__ball_vx) < 0 && (int32_t(r->pong_top__DOT__ball_x) >> 16) < 240 &&
                        (int32_t(r->pong_top__DOT__ball_x) >> 16) > W / 2 + 20) {
                        bul_joy |= 0x80;
                        bul_at = frames;
                    }
                    // stato del BULLET: 0 spento, 1 armato, 2 scattato (bit 11 e 13 della parola 22)
                    const int flags = r->pong_top__DOT__next_flags;
                    const int bst = ((flags >> 13) & 1) ? 2 : ((flags >> 11) & 1) ? 1 : 0;
                    if (bul_at >= 0 && bst == 0 && bul_state != 0 && bul_end < 0) bul_end = frames;
                    if (bul_at >= 0 && (frames - bul_at) % 4 == 0 && (bul_end < 0 || frames - bul_end <= 8)) {
                        bul_shot = true;
                        char nm[32];
                        std::snprintf(nm, sizeof nm, "bul_%03d", frames - bul_at);
                        bul_name = nm;
                    }
                    if (bul_at >= 0 && (bst != bul_state || (frames - bul_at) % 20 == 2))
                        std::printf("frame %d (+%d): BULLET %s, rampa %d, lato %d, palla x %d, riserva %d %d %d\n", frames,
                                    frames - bul_at, bst == 2 ? "scattato" : bst == 1 ? "armato" : "spento",
                                    int(lg.pong_top__DOT__bullet_timer), int((flags >> 12) & 1),
                                    int32_t(r->pong_top__DOT__ball_x) >> 16,
                                    int(word(r, W_PLAYER0) & 15), int((word(r, W_PLAYER0) >> 4) & 15),
                                    int((word(r, W_PLAYER0) >> 8) & 15));
                    if (bul_at >= 0) bul_state = bst;
                    if (bul_at >= 0 && ((bul_end >= 0 && frames > bul_end + 10) || frames > bul_at + 600)) break;
                }
            }
            // "challenger": i giocatori automatici inseguono la palla (y verso l'alto nella logica)
            bool chal_shot = false;
            std::string chal_name;
            int chal_joy0 = 0, chal_joy1 = 0;
            if (chal_test) {
                const int m = r->pong_top__DOT__mode;
                if (m != ch_mode) {
                    ch_mode = m;
                    ch_at = frames;
                    if (m == 5) ch_games++;
                    std::printf("frame %d: modo %d, campione a %s, sfida %d, punti %d, bonus %02x %02x\n", frames, m,
                                r->pong_top__DOT__ch_side ? "destra" : "sinistra", int(r->pong_top__DOT__duel),
                                int(r->pong_top__DOT__ch_score), int(r->pong_top__DOT__pick_mask[0]),
                                int(r->pong_top__DOT__pick_mask[1]));
                }
                const int t = frames - ch_at;
                const int by = int32_t(r->pong_top__DOT__ball_y) >> 16;
                const int py0 = int32_t(r->pong_top__DOT__pad0_y) >> 16, py1 = int32_t(r->pong_top__DOT__pad1_y) >> 16;
                const int follow0 = by > py0 + 4 ? 0x08 : by < py0 - 4 ? 0x04 : 0;
                const int follow1 = by > py1 + 4 ? 0x08 : by < py1 - 4 ? 0x04 : 0;
                if (paddle_at < 0 && r->pong_top__DOT__pick_paddle) paddle_at = frames;
                if (m == 5 && t == 1) r->pong_top__DOT__mframe = 179;          // niente conto alla rovescia
                if (m == 5 && ch_games == 1) {
                    // primo livello: il campione a sinistra; poi gettone e Start del secondo giocatore
                    chal_joy0 = follow0;
                    if (t == 60) { chal_shot = true; chal_name = "chl_game1"; }
                    if (t == 80) { r->pong_top__DOT__ch_score = 25000; chal_joy1 = 0x200; }
                    if (t == 90) chal_joy1 = 0x100;
                }
                if (m == 14 && (t == 4 || t == 12 || t == 100)) {
                    chal_shot = true;
                    chal_name = "chl_new" + std::to_string(t);
                }
                if (m == 7 && r->pong_top__DOT__duel) {
                    // scelta dello sfidante col joystick 2 (il joystick 1 prova a cambiare quella del
                    // campione): prima la racchetta, poi i bonus, con i tempi dall'inizio dei bonus
                    if (!r->pong_top__DOT__pick_paddle) {
                        if (chal_bonus_at < 0) chal_bonus_at = frames;
                        const int bt = frames - chal_bonus_at;
                        if (bt == 10 || bt == 30 || bt == 50) chal_joy1 = 0x04;
                        if (bt == 20 || bt == 40 || bt == 60) chal_joy1 = 0x10;
                        if (bt == 25) chal_joy0 = 0x10;
                        if (bt == 45) { chal_shot = true; chal_name = "chl_pick"; }
                    } else {
                        if (game_at < 0) game_at = frames;
                        const int q = frames - game_at;
                        if (q == 10 || q == 20) chal_joy1 = 0x04;
                        if (q == 25) { chal_shot = true; chal_name = "chl_kind"; }
                        if (q == 30) chal_joy1 = 0x10;
                    }
                }
                if (m == 5 && ch_games == 2) {
                    // sfida: tutti e due inseguono la palla, poi lo sfidante a destra la vince
                    chal_joy0 = follow0;
                    chal_joy1 = follow1;
                    if (t == 60) { chal_shot = true; chal_name = "chl_duel"; }
                    if (t == 120) {
                        set_score(r, 0, 3);
                        set_score(r, 1, 5);
                    }
                }
                if (m == 6 && ch_games == 2 && t == 30) { chal_shot = true; chal_name = "chl_duel_over"; }
                if (m == 6 && t == 35) r->pong_top__DOT__mframe = 175;         // GAME OVER breve
                if (m == 11) {
                    // iniziali del campione: il joystick 2 non conta, il joystick 1 conferma tre lettere
                    if (t == 25) chal_joy1 = 0x10;
                    if (t == 28) std::printf("iniziali: lettera %d dopo A sul joystick 2 (attesa 0)\n",
                                             int(r->pong_top__DOT__ch_pos));
                    if (t == 30 || t == 50 || t == 60) chal_joy0 = 0x10;
                    if (t == 40) chal_joy0 = 0x04;
                    if (t == 45) { chal_shot = true; chal_name = "chl_initials"; }
                }
                if (m == 8 && r->pong_top__DOT__duel) {
                    // schermo VS della sfida tra i due (P1 e P2, CHALLENGE), poi A lo salta
                    if (t == 120) { chal_shot = true; chal_name = "chl_vs"; }
                    if (t == 125) chal_joy0 = 0x10;
                }
                if (m == 8 && ch_games >= 2) {
                    if (t == 65) { chal_shot = true; chal_name = "chl_intro2"; }
                    if (t == 70) chal_joy1 = 0x10;
                }
                if (m == 5 && ch_games == 3) {
                    // la scalata riprende: lo sfidante a destra, la CPU a sinistra
                    chal_joy1 = follow1;
                    if (t % 40 == 0) std::printf("frame %d: CPU a sinistra y %d, giocatore a destra y %d, palla y %d, punti %d\n",
                                                 frames, py0, py1, by, int(r->pong_top__DOT__ch_score));
                    if (t == 60 || t == 200 || t == 400) { chal_shot = true; chal_name = "chl_right" + std::to_string(t); }
                    if (t == 420) set_score(r, 1, 5);
                }
                if (m == 6 && ch_games == 3 && t == 20) { chal_shot = true; chal_name = "chl_right_over"; }
                if (m == 9 && t == 65) { chal_shot = true; chal_name = "chl_clear"; }
                if (m == 9 && t == 66) break;
            }
            // "ending": livello 1 vinto, poi l'ultimo livello vinto e il finale
            bool end_shot = false;
            std::string end_name;
            int end_joy = 0;
            if (end_test) {
                const int m = r->pong_top__DOT__mode;
                if (m != ch_mode) {
                    ch_mode = m;
                    ch_at = frames;
                    if (m == 5) ch_games++;
                    std::printf("frame %d: modo %d, livello %d, punti %d\n", frames, m, int(r->pong_top__DOT__ch_level) + 1,
                                int(r->pong_top__DOT__ch_score));
                }
                const int t = frames - ch_at;
                if (paddle_at < 0 && r->pong_top__DOT__pick_paddle) paddle_at = frames;
                // A salta la schermata (la scheda, poi lo schermo VS), non l'allarme di OMEGA: le sue righe
                // arrivano dal frame 135
                const bool warn = r->pong_top__DOT__omega_warn;
                if ((m == 8 || m == 9) && t == 70 && !warn) end_joy = 0x10;
                if (m == 8 && t == 140 && !warn) end_joy = 0x10;
                if (m == 8 && ch_games == 1 && t == 2) {
                    // la seconda presentazione diventa quella dell'ultimo livello
                    r->pong_top__DOT__ch_level = 6;
                    r->pong_top__DOT__ch_score = 123456;
                }
                if (m == 5 && t == 1) r->pong_top__DOT__mframe = 179;          // niente conto alla rovescia
                const bool vs_omega = omega_test && r->pong_top__DOT__ch_level == 7;
                if (m == 5 && t == 70 && !vs_omega) set_score(r, 0, 7);         // vinto, senza punti della CPU
                if (m == 6 && t == 5) r->pong_top__DOT__mframe = 175;          // GAME OVER breve
                if (m == 6 && t == 4) { end_shot = true; end_name = end_pre + "gameover" + std::to_string(ch_games); }
                if (omega_test && frames == 32) {
                    r->pong_top__DOT__ch_level = 6;
                    // solo la parola visibile: una modifica per il firmware arriverebbe al primo tick
                    // della partita contro OMEGA
                    word(r, W_SCORES) = 5;
                    r->pong_top__DOT__mode = 6;      // M_GAME_OVER
                    r->pong_top__DOT__mframe = 170;
                }
                if (omega_test && m == 8 && om_intro_at >= 0 && frames - om_intro_at == 290) end_joy = 0x10;
                if (omega_test && m == 8) {
                    // allarme (lampeggia 30 frame acceso e 15 spento), poi la presentazione
                    if (r->pong_top__DOT__omega_warn && (t == 10 || t == 35 || t == 60 || t == 160 || t == 250 || t == 325)) {
                        end_shot = true;
                        end_name = "om_warn_" + std::to_string(t);
                    }
                    if (r->pong_top__DOT__ch_level == 7 && !r->pong_top__DOT__omega_warn && om_intro_at < 0) {
                        om_intro_at = frames;
                        std::printf("frame %d: presentazione di OMEGA (scala senza continue %d)\n", frames,
                                    int(r->pong_top__DOT__ch_clean));
                    }
                    const int ia = om_intro_at < 0 ? -1 : frames - om_intro_at;
                    if (ia == 20 || ia == 60 || ia == 150 || ia == 190 || ia == 240 || ia == 280) {
                        end_shot = true;
                        end_name = "om_intro_" + std::to_string(ia);
                    }
                }
                if (vs_omega && m == 5) {
                    // il giocatore (a sinistra) segna: la palla oltre la racchetta di OMEGA, a destra
                    // un punto ogni 90 frame; dopo il secondo si aspetta il TELEPORT di OMEGA (al più 600 frame)
                    if (om_next < 0) om_next = frames + 60;
                    const int warp_now = r->pong_top__DOT__warp_on;
                    // (al posto del bonus che OMEGA ha armato, se ne ha uno)
                    if (om_points == 2 && om_warp == 0 && armed(r, 1) != 0 && int32_t(r->pong_top__DOT__ball_vx) > 0 &&
                        int32_t(r->pong_top__DOT__ball_x) < (W / 2) * 65536) {
                        set_armed(r, 1, 0);            // TELEPORT armato a OMEGA, a destra
                        om_warp = 1;
                        om_next = frames + 600;
                    }
                    if (om_warp == 1 && warp_now && !om_prev_warp) {
                        om_warp = 2;
                        om_warp_f = 0;
                        std::printf("frame %d: TELEPORT di OMEGA (forma %d)\n", frames, int(r->pong_top__DOT__omega_kind_q));
                    }
                    if (om_warp == 2) {
                        if (om_warp_f % 2 == 0 && om_warp_f <= 24) {
                            end_shot = true;
                            end_name = "om_warp_" + std::to_string(om_warp_f);
                        }
                        if (++om_warp_f > 30) {
                            om_warp = 3;
                            om_next = frames + 30;
                            if (std::getenv("PONG_OMEGA_WARP")) break;   // solo fino al TELEPORT
                        }
                    }
                    om_prev_warp = warp_now;
                    if (om_points == 2 && ((om_warp == 0 && frames > om_next + 600) || (om_warp == 1 && frames > om_next)))
                        om_warp = 3;                   // il TELEPORT non è arrivato: si va avanti
                    // i punti veri del giocatore (la palla portata oltre può cadere in una pausa del
                    // gioco, per esempio alla battuta: allora si riprova)
                    om_points = int(word(r, W_SCORES) & 0xFFFF);
                    if (frames >= om_next && om_points < 7 && (om_points != 2 || om_warp == 3)) {
                        patch(r, PATCH_BALL_X, 0, uint32_t((W + 20) << 16));
                        om_next = frames + 90;
                    }
                    const int age = r->pong_top__DOT__morph_age;
                    const int form = int(r->pong_top__DOT__omega_kind_q);
                    if (age <= 3 || age == 8 || age == 30 || age == 54) {
                        end_shot = true;
                        end_name = "om_morph" + std::to_string(om_points) + "_" + std::to_string(age);
                        if (age == 1)
                            std::printf("frame %d: OMEGA diventa la forma %d dopo %d punti, canzone %d\n", frames, form,
                                        om_points, int(r->pong_top__DOT__sid__DOT__song_q));
                    }
                }
                if (omega_test && m == 9 && t == 30) { end_shot = true; end_name = "om_clear"; }
                if (omega_test && m == 15) {
                    const int sf = r->pong_top__DOT__shat_f;
                    if (sf == 1 || sf == 30 || sf == 60 || sf == 120 || sf == 220 || sf == 320 || sf == 400) {
                        end_shot = true;
                        end_name = "om_unplug_" + std::to_string(sf);
                    }
                }
                if (m == 15 && (!omega_test || !r->pong_top__DOT__omega_won || r->pong_top__DOT__shat_f == 420)) {
                    auto& e = *r;
                    const int part = e.pong_top__DOT__ending_draw__DOT__part, pf = e.pong_top__DOT__ending_draw__DOT__pf;
                    if (part != end_part) {
                        end_part = part;
                        end_at = frames;
                        std::printf("frame %d: parte %d del finale; punti %d + premio %d\n", frames, part,
                                    int(e.pong_top__DOT__end_score), int(e.pong_top__DOT__end_bonus));
                    }
                    // fotografie: (parte, frame della parte)
                    static const int shots[][2] = {{0, 20}, {0, 75}, {1, 35}, {1, 215}, {1, 430}, {2, 90}, {2, 200},
                                                   {2, 300}, {3, 30}, {3, 100}, {3, 170}, {3, 240}, {3, 330},
                                                   {4, 30}, {4, 42}, {4, 52}, {4, 62}, {5, 20}, {5, 45}};
                    for (const auto& sh : shots)
                        if (sh[0] == part && sh[1] == pf) {
                            end_shot = true;
                            end_name = end_pre + "p" + std::to_string(part) + "_" + std::to_string(pf);
                        }
                    // parti accorciate: il contatore a due frame dalla fine (i fuochi si disegnano
                    // nell'ultimo frame del punteggio); i titoli a scorrimento fissato
                    static const int cut[6] = {80, 432, 302, 332, 64, -1};
                    static const int len[6] = {210, 540, 540, 420, 1526, 180};
                    static const int cut_omega[6] = {22, 40, 40, 40, 64, -1};
                    const int c = omega_test ? cut_omega[part] : cut[part];
                    if (c >= 0 && pf == c) e.pong_top__DOT__ending_draw__DOT__pf = len[part] - 2;
                    if (part == 4 && (pf == 40 || pf == 50 || pf == 60))
                        e.pong_top__DOT__ending_draw__DOT__scroll = pf == 40 ? 250 : pf == 50 ? 500 : 820;
                    if (part == 5 && pf == 60) end_joy = 0x100;                    // Start salta alle iniziali
                }
                if (m == 11 && t == 20) { end_shot = true; end_name = end_pre + "initials"; }
                if (m == 11 && t == 21) break;
            }
            if (es_test || up_test) {
                auto& e = *r;
                if (frames == 30) {
                    // dritti al finale (M_ENDING) della scala, con il personaggio scelto; "unplug" dopo
                    // OMEGA battuto (la sua fine speciale, poi il finale normale)
                    e.pong_top__DOT__ch_kind = es_kind;
                    e.pong_top__DOT__ch_active = 1;
                    e.pong_top__DOT__ch_level = up_test ? 7 : 6;
                    e.pong_top__DOT__omega_won = up_test;
                    e.pong_top__DOT__mode = 15;
                    e.pong_top__DOT__mframe = 0;
                }
                const int part = e.pong_top__DOT__ending_draw__DOT__part, pf = e.pong_top__DOT__ending_draw__DOT__pf;
                // il finale del personaggio comincia dopo i fuochi del campione (parte 3, END_STORY_AT)
                const int story_at = 420;
                if (es_test && frames == 33) {
                    e.pong_top__DOT__ending_draw__DOT__part = 3;
                    e.pong_top__DOT__ending_draw__DOT__pf = story_at - 10;
                }
                if (es_test && frames > 33) {
                    const int sf = pf - story_at;
                    if (part == 3 && (sf == 2 || sf == 15 || sf == 40 || sf == 120 || sf == 250 || sf == 372 || sf == 386)) {
                        end_shot = true;
                        end_name = "es" + std::to_string(es_kind) + "_" + std::to_string(sf);
                    }
                    if (part == 4) break;
                }
                if (up_test && frames > 30) {
                    const int sf = e.pong_top__DOT__shat_f;
                    static const int shots[] = {1, 15, 30, 60, 120, 135, 180, 205, 212, 225, 260, 300, 350, 420, 470, 495, 508};
                    for (int s : shots)
                        if (sf == s && up_end < 0) {
                            end_shot = true;
                            end_name = "up_" + std::to_string(sf);
                        }
                    if (sf == 510 && up_end < 0) {
                        up_end = frames;
                        std::printf("frame %d: fine di OMEGA finita, parte %d del finale\n", frames, part);
                    }
                    if (up_end >= 0 && frames == up_end + 20) {
                        end_shot = true;
                        end_name = "up_after";
                    }
                    if (up_end >= 0 && frames > up_end + 20) break;
                }
            }
            if (card_test) {
                auto& e = *r;
                if (frames == 30) {
                    // dritti alla scheda dell'avversario prima dello schermo VS della scalata
                    e.pong_top__DOT__ch_active = 1;
                    e.pong_top__DOT__ch_level = card_level;
                    e.pong_top__DOT__ch_kind = card_level == 0 ? 1 : 0;
                    e.pong_top__DOT__ch_card = 1;
                    e.pong_top__DOT__mode = 8;     // M_INTRO
                    e.pong_top__DOT__mframe = 0;
                }
                if (frames > 30) {
                    const int mf = e.pong_top__DOT__mframe;
                    if (e.pong_top__DOT__ch_card && (mf == 5 || mf == 20 || mf == 60 || mf == 150 || mf == 262)) {
                        end_shot = true;
                        end_name = "card" + std::to_string(card_level) + "_" + std::to_string(mf);
                    }
                    if (!e.pong_top__DOT__ch_card && card_end < 0) card_end = frames;
                    if (card_end >= 0 && frames == card_end + 30) {
                        end_shot = true;
                        end_name = "card" + std::to_string(card_level) + "_vs";
                    }
                    if (card_end >= 0 && frames > card_end + 30) break;
                }
            }
            if (dn_test) {
                if (frames == 30) {
                    // dalla classifica dell'attract alla demo: il passaggio vero (demo_kind, bonus, racchette)
                    r->pong_top__DOT__mode = 12;   // M_SCORES
                    r->pong_top__DOT__mframe = 2000;
                    r->pong_top__DOT__ch_scores_attract = 1;
                }
                if (dn_at < 0 && r->pong_top__DOT__mode == 4) {
                    dn_at = frames;
                    std::printf("frame %d: demo (tipo %d)\n", frames, dn_type);
                }
                const int d = dn_at < 0 ? -1 : frames - dn_at;
                if (d == 5 || d == 30 || (d > 0 && d % 100 == 0)) {
                    end_shot = true;
                    end_name = "dn" + std::to_string(dn_type) + "_" + std::to_string(d);
                }
                if (dn_at >= 0 && r->pong_top__DOT__mode != 4) break;
            }
            if (sheen_test) {
                auto& e = *r;
                if (frames == 30) {
                    // dritti dalla fine dello schermo VS alla partita (match_reset vero, sfondo e tribune)
                    e.pong_top__DOT__ch_active = 1;
                    e.pong_top__DOT__duel = 0;
                    e.pong_top__DOT__ch_level = card_level;
                    e.pong_top__DOT__ch_kind = 4;   // BLASTER
                    e.pong_top__DOT__ch_card = 0;
                    e.pong_top__DOT__omega_warn = 0;
                    e.pong_top__DOT__mode = 8;      // M_INTRO
                    e.pong_top__DOT__mframe = 240;
                }
                if (!sheen_jumped && frames >= 36 && e.pong_top__DOT__mode == 5) {
                    sheen_jumped = 1;
                    e.pong_top__DOT__mframe = 136;
                }
                if (sheen_jumped && e.pong_top__DOT__mode == 5) {
                    const int mf = e.pong_top__DOT__mframe;
                    if (mf == 137 || mf == 148 || mf == 159 || mf == 169 || mf == 181) {
                        end_shot = true;
                        end_name = "sheen_" + std::to_string(mf);
                        std::printf("sheen: frame %d mframe %d glass_on=%d song=%d\n", frames, mf,
                                    int(e.pong_top__DOT__glass_on), int(e.pong_top__DOT__sid__DOT__song_q));
                    }
                    if (mf >= 182) break;
                }
            }
            if (nf_test) {
                auto& e = *r;
                if (frames == 30) {
                    // fine di HOW TO PLAY fuori dalla scalata: pick_done -> match_reset vero di NEXT a due
                    e.pong_top__DOT__ch_active = 0;
                    e.pong_top__DOT__duel = 0;
                    e.pong_top__DOT__match_cpu = 0;
                    e.pong_top__DOT__pick_mask[0] = 7;
                    e.pong_top__DOT__pick_mask[1] = 7;
                    e.pong_top__DOT__kind_cur[0] = 4;   // BLASTER
                    e.pong_top__DOT__kind_cur[1] = 6;   // GUARDIAN
                    e.pong_top__DOT__mode = 13;         // M_HOWTO
                    e.pong_top__DOT__mframe = 480;
                }
                if (!sheen_jumped && frames >= 36 && e.pong_top__DOT__mode == 5) {
                    sheen_jumped = 1;
                    e.pong_top__DOT__mframe = 136;
                }
                if (sheen_jumped && e.pong_top__DOT__mode == 5) {
                    const int mf = e.pong_top__DOT__mframe;
                    if (mf == 159 || mf == 185) {
                        end_shot = true;
                        end_name = mf == 159 ? "nf_sheen" : "nf_game";
                        const int th = (e.pong_top__DOT__uis[46] >> 29) & 7;
                        std::printf("nextfree: frame %d mframe %d theme=%d song=%d glass_on=%d stands_px=%lld\n",
                                    frames, mf, th, int(e.pong_top__DOT__sid__DOT__song_q),
                                    int(e.pong_top__DOT__glass_on), nf_stands_px);
                    }
                    if (mf >= 186) break;
                }
            }
            if (ef_test) {
                auto& e = *r;
                if (frames == 30) {
                    // dritti alla partita della scalata (livello 6 GUARDIAN)
                    e.pong_top__DOT__ch_active = 1;
                    e.pong_top__DOT__duel = 0;
                    e.pong_top__DOT__ch_level = card_level;
                    e.pong_top__DOT__ch_kind = 4;   // BLASTER
                    e.pong_top__DOT__ch_card = 0;
                    e.pong_top__DOT__omega_warn = 0;
                    e.pong_top__DOT__mode = 8;      // M_INTRO
                    e.pong_top__DOT__mframe = 240;
                }
                if (frames >= 36 && e.pong_top__DOT__mode == 5) {
                    const int mf = e.pong_top__DOT__mframe;
                    // 1) entrata sfalsata tribune (frame 42, 60, 96) + salto a fine conto alla rovescia
                    if (mf == 42 || mf == 60 || mf == 96) {
                        end_shot = true;
                        end_name = "ef_st_in_" + std::to_string(mf);
                    }
                    if (!sheen_jumped && mf == 98) {
                        sheen_jumped = 1;
                        e.pong_top__DOT__mframe = 179;
                    }
                    // 2) materializzazione a righe della palla alla battuta
                    if (sheen_jumped && (mf == 184 || mf == 189 || mf == 194 || mf == 202)) {
                        end_shot = true;
                        end_name = "ef_serve_" + std::to_string(mf - 180);
                    }
                    // 3) colpo MAX: screen shake 8 frame + crepa sul vetro + 16 scintille
                    if (sheen_jumped && mf == 210) {
                        e.pong_top__DOT__shk_rem = 8;
                        // la prima delle tre crepe (pong_top, crack_slot)
                        e.pong_top__DOT__crack_on = 1;
                        e.pong_top__DOT__crack_x0 = 46;
                        e.pong_top__DOT__crack_y0 = 120;
                        e.pong_top__DOT__crack_flip = 0;
                        e.pong_top__DOT__imp_seq = (e.pong_top__DOT__imp_seq + 1) & 15;
                        e.pong_top__DOT__imp_x = 46;
                        e.pong_top__DOT__imp_y = 120;
                        e.pong_top__DOT__imp_dir = 1;
                        e.pong_top__DOT__imp_tier = 2;
                    }
                    if (sheen_jumped && (mf == 211 || mf == 212 || mf == 216 || mf == 230)) {
                        end_shot = true;
                        end_name = "ef_max_" + std::to_string(mf - 210);
                    }
                    // 4) flash fotografici: match point (6-5) e punto decisivo (7-5)
                    if (sheen_jumped && mf == 240) {
                        set_score(r, 0, 6);
                        set_score(r, 1, 5);
                    }
                    if (sheen_jumped && (mf == 243 || mf == 246)) {
                        end_shot = true;
                        end_name = "ef_mp_" + std::to_string(mf - 240);
                    }
                    if (sheen_jumped && mf == 248) {
                        set_score(r, 0, 7);
                        set_score(r, 1, 5);
                    }
                    if (sheen_jumped && (mf == 254 || mf == 258)) {
                        end_shot = true;
                        end_name = "ef_fin_" + std::to_string(mf - 248);
                    }
                    if (sheen_jumped && mf >= 260) break;
                }
            }
            if (vince_test) {
                auto& e = *r;
                if (frames == 30) {
                    // dritti alla fine della presentazione del livello scelto -> partita reale della scalata
                    e.pong_top__DOT__ch_active = 1;
                    e.pong_top__DOT__duel = 0;
                    e.pong_top__DOT__train = 0;
                    e.pong_top__DOT__ch_level = card_level;
                    e.pong_top__DOT__ch_kind = 0;   // ARCADE per il giocatore
                    e.pong_top__DOT__ch_card = 0;
                    e.pong_top__DOT__omega_warn = 0;
                    e.pong_top__DOT__mode = 8;      // M_INTRO
                    e.pong_top__DOT__mframe = 310;
                }
                if (frames >= 32 && e.pong_top__DOT__mode == 5) {
                    if (sheen_jumped == 0) {
                        sheen_jumped = 1;
                        e.pong_top__DOT__mframe = 179;
                    } else if (sheen_jumped == 1 && e.pong_top__DOT__mframe >= 184) {
                        sheen_jumped = 2;
                        set_score(r, 0, 2);
                        set_score(r, 1, 7);
                    }
                }
                if (sheen_jumped >= 2 && e.pong_top__DOT__mode == 6) {
                    const int mf = e.pong_top__DOT__mframe;
                    if (sheen_jumped == 2 && mf >= 2) {
                        sheen_jumped = 3;
                        e.pong_top__DOT__mframe = 13;
                    } else if (mf == 16) {
                        end_shot = true;
                        end_name = "vince_" + std::to_string(card_level) + "_flash";
                        std::printf("vince: lvl=%d frame=%d mf=%d (flash)\n", card_level, frames, mf);
                        e.pong_top__DOT__mframe = 29;
                    } else if (mf == 32) {
                        end_shot = true;
                        end_name = "vince_" + std::to_string(card_level) + "_typing";
                        std::printf("vince: lvl=%d frame=%d mf=%d (typing)\n", card_level, frames, mf);
                        e.pong_top__DOT__mframe = 47;
                    } else if (mf == 50) {
                        end_shot = true;
                        end_name = "vince_" + std::to_string(card_level) + "_wins";
                        std::printf("vince: lvl=%d frame=%d mf=%d (wins)\n", card_level, frames, mf);
                    } else if (mf >= 51) {
                        break;
                    }
                }
            }
            if (sch_test) {
                auto& e = *r;
                // 1) HIGH SCORES senza riga nuova (attract, INSERT COIN)
                if (frames == 25) {
                    e.pong_top__DOT__mode = 12;
                    e.pong_top__DOT__mframe = 260;
                    e.pong_top__DOT__credits = 0;
                }
                if (frames == 28) {
                    end_shot = true;
                    end_name = "sch_scores_attract";
                    // 2) inserisce un record al 3° posto (16500) via M_INITIALS scaduto -> M_SCORES evidenziato
                    e.pong_top__DOT__ch_active = 0;
                    e.pong_top__DOT__duel = 0;
                    e.pong_top__DOT__ch_best_r = 16500;
                    e.pong_top__DOT__ch_pos = 0;
                    e.pong_top__DOT__ch_letter = 0;
                    e.pong_top__DOT__mode = 11;
                    e.pong_top__DOT__mframe = 1800;
                }
                if (frames == 31 && e.pong_top__DOT__mode == 12) {
                    e.pong_top__DOT__mframe = 260;
                    e.pong_top__DOT__credits = 1;
                }
                if (frames == 34) {
                    end_shot = true;
                    end_name = "sch_scores_hl";
                    // 3) LEVEL 4 CLEAR (TITAN) con PERFECT: M_INTRO -> M_GAME 5-0 -> M_GAME_OVER -> M_CLEAR
                    e.pong_top__DOT__ch_active = 1;
                    e.pong_top__DOT__duel = 0;
                    e.pong_top__DOT__train = 0;
                    e.pong_top__DOT__ch_side = 0;
                    e.pong_top__DOT__ch_level = 3;
                    e.pong_top__DOT__ch_kind = 0;
                    e.pong_top__DOT__ch_card = 0;
                    e.pong_top__DOT__omega_warn = 0;
                    e.pong_top__DOT__ch_score = 8750;
                    e.pong_top__DOT__mode = 8;
                    e.pong_top__DOT__mframe = 310;
                    sheen_jumped = 0;
                }
                if (frames >= 36 && frames < 60 && e.pong_top__DOT__mode == 5) {
                    if (sheen_jumped == 0) {
                        sheen_jumped = 1;
                        e.pong_top__DOT__mframe = 179;
                    } else if (sheen_jumped == 1 && e.pong_top__DOT__mframe >= 183) {
                        sheen_jumped = 2;
                        set_score(r, 0, 5);
                        set_score(r, 1, 0);
                    }
                }
                if (frames >= 36 && frames < 60 && sheen_jumped == 2 && e.pong_top__DOT__mode == 6) {
                    sheen_jumped = 3;
                    e.pong_top__DOT__mframe = 179;
                }
                if (frames >= 36 && frames < 60 && sheen_jumped == 3 && e.pong_top__DOT__mode == 9 && e.pong_top__DOT__mframe >= 3) {
                    end_shot = true;
                    end_name = "sch_clear_titan";
                    sheen_jumped = 4;
                    // 4) OMEGA CLEAR! con PERFECT
                    e.pong_top__DOT__ch_active = 1;
                    e.pong_top__DOT__duel = 0;
                    e.pong_top__DOT__train = 0;
                    e.pong_top__DOT__ch_side = 0;
                    e.pong_top__DOT__ch_level = 7;
                    e.pong_top__DOT__ch_card = 0;
                    e.pong_top__DOT__omega_warn = 0;
                    e.pong_top__DOT__ch_score = 486210;
                    e.pong_top__DOT__mode = 8;
                    e.pong_top__DOT__mframe = 310;
                }
                if (sheen_jumped >= 4 && sheen_jumped < 8 && e.pong_top__DOT__mode == 5) {
                    if (sheen_jumped == 4) {
                        sheen_jumped = 5;
                        e.pong_top__DOT__mframe = 179;
                    } else if (sheen_jumped == 5 && e.pong_top__DOT__mframe >= 183) {
                        sheen_jumped = 6;
                        set_score(r, 0, 7);
                        set_score(r, 1, 0);
                    }
                }
                if (sheen_jumped == 6 && e.pong_top__DOT__mode == 6) {
                    sheen_jumped = 7;
                    e.pong_top__DOT__mframe = 179;
                }
                if (sheen_jumped == 7 && e.pong_top__DOT__mode == 9 && e.pong_top__DOT__mframe >= 3) {
                    end_shot = true;
                    end_name = "sch_clear_omega";
                    sheen_jumped = 8;
                    // 5) FINAL SCORE: entra in M_ENDING, poi al frame dopo salta a part=2, pf=300
                    e.pong_top__DOT__omega_won = 0;
                    e.pong_top__DOT__end_score = 1234560;
                    e.pong_top__DOT__end_bonus = 7000;
                    e.pong_top__DOT__mode = 15;
                    e.pong_top__DOT__mframe = 10;
                } else if (sheen_jumped == 8 && e.pong_top__DOT__mode == 15) {
                    sheen_jumped = 9;
                    e.pong_top__DOT__ending_draw__DOT__part = 2;
                    e.pong_top__DOT__ending_draw__DOT__pf = 300;
                } else if (sheen_jumped >= 9 && sheen_jumped < 13) {
                    sheen_jumped++;
                } else if (sheen_jumped == 13) {
                    end_shot = true;
                    end_name = "sch_final_score";
                    sheen_jumped = 14;
                } else if (sheen_jumped >= 14) {
                    break;
                }
            }
            if (vs_orient_test) {
                auto& e = *r;
                if (frames == 25) {
                    // 1) VS: HAMMER (2) a sinistra contro RUSH (livello 5) a destra
                    e.pong_top__DOT__ch_active = 1;
                    e.pong_top__DOT__duel = 0;
                    e.pong_top__DOT__train = 0;
                    e.pong_top__DOT__ch_side = 0;
                    e.pong_top__DOT__ch_kind = 2;
                    e.pong_top__DOT__ch_level = 5;
                    e.pong_top__DOT__ch_card = 0;
                    e.pong_top__DOT__omega_warn = 0;
                    e.pong_top__DOT__mode = 8;
                    e.pong_top__DOT__mframe = 140;
                } else if (frames == 29) {
                    end_shot = true;
                    end_name = "vs_hammer_left";
                    // 2) VS: BLASTER (4) a sinistra contro HAMMER (livello 2) a destra
                    e.pong_top__DOT__ch_kind = 4;
                    e.pong_top__DOT__ch_level = 2;
                    e.pong_top__DOT__mframe = 140;
                } else if (frames == 33) {
                    end_shot = true;
                    end_name = "vs_hammer_right";
                    // 3) VS: TWIST (3) a sinistra contro BLASTER (livello 4) a destra
                    e.pong_top__DOT__ch_kind = 3;
                    e.pong_top__DOT__ch_level = 4;
                    e.pong_top__DOT__mframe = 140;
                } else if (frames == 37) {
                    end_shot = true;
                    end_name = "vs_twist_blaster";
                } else if (frames >= 38) {
                    break;
                }
            }
            if (mosse_test) {
                auto& e = *r;
                if (frames == 25) {
                    // 1) VS: BLASTER (4) a sinistra contro RUSH (livello 5) a destra — prima raffica laser
                    e.pong_top__DOT__ch_active = 1;
                    e.pong_top__DOT__duel = 0;
                    e.pong_top__DOT__train = 0;
                    e.pong_top__DOT__ch_side = 0;
                    e.pong_top__DOT__ch_kind = 4;
                    e.pong_top__DOT__ch_level = 5;
                    e.pong_top__DOT__ch_card = 0;
                    e.pong_top__DOT__omega_warn = 0;
                    e.pong_top__DOT__mode = 8;
                    e.pong_top__DOT__mframe = 61;
                } else if (frames == 29) {
                    end_shot = true;
                    end_name = "ms_vs_blaster";
                    // 2) stesso VS al picco: seconda raffica BLASTER + scatto lungo RUSH con 3 sagome
                    e.pong_top__DOT__mframe = 83;
                } else if (frames == 33) {
                    end_shot = true;
                    end_name = "ms_vs_blaster_rush";
                    // 3) VS: HAMMER (2) a sinistra (onda rossa) contro GUARDIAN (livello 6, muro blu)
                    e.pong_top__DOT__ch_kind = 2;
                    e.pong_top__DOT__ch_level = 6;
                    e.pong_top__DOT__mframe = 81;
                } else if (frames == 37) {
                    end_shot = true;
                    end_name = "ms_vs_hammer_guardian";
                    // 4) Scelta (PICK): P1 BLASTER (4), P2 RUSH (5)
                    e.pong_top__DOT__mode = 7;
                    e.pong_top__DOT__pick_paddle = 1;
                    e.pong_top__DOT__pick_cpu = 0;
                    e.pong_top__DOT__pick_lock = 0;
                    e.pong_top__DOT__kind_cur[0] = 4;
                    e.pong_top__DOT__kind_cur[1] = 5;
                    e.pong_top__DOT__mframe = 0;
                } else if (frames == 40) {
                    // PickFx attivo: salta avanti di 42 frame -> BLASTER spara la prima raffica (mf = 12)
                    e.pong_top__DOT__mframe = 42;
                } else if (frames == 44) {
                    end_shot = true;
                    end_name = "ms_pick_blaster";
                    // Salta avanti di ~22 frame -> RUSH scatta in avanti con le 3 sagome (mf ~ 19) + BLASTER 2a raffica
                    e.pong_top__DOT__mframe = 65;
                } else if (frames == 48) {
                    end_shot = true;
                    end_name = "ms_pick_rush";
                } else if (frames >= 49) {
                    break;
                }
            }
            if (bonus_test) {
                auto& e = *r;
                if (frames == 25) {
                    // 1) PICK 3 BONUSES a metà scelta (come bonus_A): P1 2/3 (TELEPORT, SMASH) su SLOW;
                    //    P2 1/3 (CURVE) su GHOST
                    e.pong_top__DOT__mode = 7;
                    e.pong_top__DOT__pick_paddle = 0;
                    e.pong_top__DOT__pick_cpu = 0;
                    e.pong_top__DOT__pick_lock = 0;
                    e.pong_top__DOT__pick_ready = 0;
                    e.pong_top__DOT__pick_cur[0] = 2;
                    e.pong_top__DOT__pick_cur[1] = 4;
                    e.pong_top__DOT__pick_mask[0] = 0b000011;
                    e.pong_top__DOT__pick_mask[1] = 0b001000;
                    e.pong_top__DOT__mframe = 10;
                } else if (frames == 29) {
                    end_shot = true;
                    end_name = "bn_mid";
                    // 2) 1P vs CPU: P1 1/3 (TELEPORT) su SMASH; CPU fissa 3/3 (SMASH, SLOW, CURVE)
                    e.pong_top__DOT__pick_cpu = 1;
                    e.pong_top__DOT__pick_lock = 2;
                    e.pong_top__DOT__pick_cur[0] = 1;
                    e.pong_top__DOT__pick_cur[1] = 0;
                    e.pong_top__DOT__pick_mask[0] = 0b000001;
                    e.pong_top__DOT__pick_mask[1] = 0b001110;
                    e.pong_top__DOT__mframe = 20;
                } else if (frames == 33) {
                    end_shot = true;
                    end_name = "bn_cpu";
                    // 3) READY! (entrambi 3/3, nastro dorato con scintille)
                    e.pong_top__DOT__pick_cpu = 0;
                    e.pong_top__DOT__pick_lock = 0;
                    e.pong_top__DOT__pick_ready = 1;
                    e.pong_top__DOT__pick_mask[0] = 0b000111;
                    e.pong_top__DOT__pick_mask[1] = 0b111000;
                    e.pong_top__DOT__mframe = 5;
                } else if (frames == 37) {
                    end_shot = true;
                    end_name = "bn_ready";
                } else if (frames >= 38) {
                    break;
                }
            }
            if (cella_test) {
                auto& e = *r;
                if (frames == 25) {
                    // 1) Cursori su celle diverse: HAMMER (2) e RUSH (5)
                    e.pong_top__DOT__mode = 7;
                    e.pong_top__DOT__pick_paddle = 1;
                    e.pong_top__DOT__pick_cpu = 0;
                    e.pong_top__DOT__pick_lock = 0;
                    e.pong_top__DOT__pick_ready = 0;
                    e.pong_top__DOT__kind_chosen = 0;
                    e.pong_top__DOT__kind_cur[0] = 2;
                    e.pong_top__DOT__kind_cur[1] = 5;
                    e.pong_top__DOT__mframe = 0;
                } else if (frames == 29) {
                    end_shot = true;
                    end_name = "cl_diff";
                    // 2) Stessa cella 2P: HAMMER (2) / HAMMER (2), contorno diviso P1/P2
                    e.pong_top__DOT__kind_cur[0] = 2;
                    e.pong_top__DOT__kind_cur[1] = 2;
                } else if (frames == 36) {
                    end_shot = true;
                    end_name = "cl_same";
                    // 3) Stessa cella 1P vs CPU: HAMMER (2) / HAMMER (2)
                    e.pong_top__DOT__pick_cpu = 1;
                    e.pong_top__DOT__pick_lock = 2;
                    e.pong_top__DOT__kind_chosen = 2;
                } else if (frames == 40) {
                    end_shot = true;
                    end_name = "cl_same_cpu";
                    // 4) TWIST (3) + RUSH (5) nella riga bassa: porta TWIST al picco verso l'alto (dy = -10)
                    e.pong_top__DOT__pick_cpu = 0;
                    e.pong_top__DOT__pick_lock = 0;
                    e.pong_top__DOT__kind_chosen = 0;
                    e.pong_top__DOT__kind_cur[0] = 3;
                    e.pong_top__DOT__kind_cur[1] = 5;
                    e.pong_top__DOT__mframe = 10;
                } else if (frames == 46) {
                    e.pong_top__DOT__mframe = 64;
                } else if (frames == 48) {
                    end_shot = true;
                    end_name = "cl_bottom_twist_rush";
                    // 5) BLASTER (4) nella riga bassa + TITAN (1, alto 48 px)
                    e.pong_top__DOT__kind_cur[0] = 4;
                    e.pong_top__DOT__kind_cur[1] = 1;
                    e.pong_top__DOT__mframe = 0;
                } else if (frames == 55) {
                    end_shot = true;
                    end_name = "cl_bottom_blaster_titan";
                    // 6) TITAN (1) e RUSH (5) nella stessa colonna (1P sul bordo alto)
                    e.pong_top__DOT__kind_cur[0] = 1;
                    e.pong_top__DOT__kind_cur[1] = 5;
                } else if (frames == 62) {
                    end_shot = true;
                    end_name = "cl_adjacent";
                    // 7) Transizione: ARCADE (0) -> HAMMER (2) con GUARDIAN (6) confermato
                    e.pong_top__DOT__kind_cur[0] = 0;
                    e.pong_top__DOT__kind_cur[1] = 6;
                    e.pong_top__DOT__kind_chosen = 2;
                } else if (frames == 69) {
                    e.pong_top__DOT__kind_cur[0] = 2;
                } else if (frames == 72) {
                    end_shot = true;
                    end_name = "cl_grow2";
                } else if (frames >= 73) {
                    break;
                }
            }
            // "jukebox": sblocco forzato, poi i brani con giù e lo stop con A
            bool jb_shot = false;
            std::string jb_name;
            int jb_joy = 0;
            if (jb_test) {
                if (frames == 2) r->pong_top__DOT__juke_unlock_r = 1;
                const int f = frames - 60;
                // un brano ogni 60 frame (giù), fino a OMEGA (8), poi A: fermo
                if (f >= 0 && f % 60 == 0 && f / 60 < 8) jb_joy |= 0x04;
                if (f == 8 * 60 + 200) jb_joy |= 0x10;
                if (f >= 0 && f % 60 == 40 && f / 60 <= 8) {
                    jb_shot = true;
                    jb_name = "jb_" + std::to_string(int(r->pong_top__DOT__jb_track));
                    std::printf("frame %d: brano %d, canzone del SID %d\n", frames, int(r->pong_top__DOT__jb_track),
                                int(r->pong_top__DOT__sid__DOT__song_q));
                }
                if (f == 8 * 60 + 150) { jb_shot = true; jb_name = "jb_omega_late"; }
                if (f == 8 * 60 + 230) { jb_shot = true; jb_name = "jb_stop"; }
            }
            // "egg": iniziali "RED" (accende), giro dell'attract e una CHALLENGE, di nuovo "RED" (spegne)
            bool egg_shot = false;
            std::string egg_name;
            int egg_joy = 0;
            if (egg_test) {
                const int m = r->pong_top__DOT__mode;
                if (m != ch_mode) {
                    ch_mode = m;
                    ch_at = frames;
                }
                const int t = frames - ch_at;
                // iniziali di un record forzato (50000 punti, primo posto), dalla A
                if ((egg_round == 0 && frames == 25) || (egg_round == 1 && m == 5 && t == 110)) {
                    r->pong_top__DOT__ch_best_r = 50000;
                    r->pong_top__DOT__ch_active = 0;
                    r->pong_top__DOT__mode = 11;   // M_INITIALS
                    r->pong_top__DOT__mframe = 0;
                    r->pong_top__DOT__ch_pos = 0;
                    r->pong_top__DOT__ch_letter = 0;
                    egg_round++;
                }
                // "RED" con il joystick: lettere 0-25 A-Z, 26-35 cifre, 36 spazio, 37 "!". Dalla A 21 volte
                // su (passando dal "!") fino alla R, A; 13 su fino alla E, A; 1 su fino alla D, A (un
                // frame premuto e uno lasciato)
                if (m == 11) {
                    static const int ups[3] = {21, 13, 1};
                    int at = 10;
                    for (int k = 0; k < 3; k++) {
                        if (t >= at && t < at + 2 * ups[k] && (t - at) % 2 == 0) egg_joy |= 0x08;
                        at += 2 * ups[k] + 2;
                        if (t == at) egg_joy |= 0x10;
                        if (k == 2 && t == at - 1 && egg_round == 1) { egg_shot = true; egg_name = "egg_initials"; }
                        at += 4;
                    }
                }
                const int egg_on = r->pong_top__DOT__egg;
                if (egg_round == 0 && frames == 20) { egg_shot = true; egg_name = "egg_title_off"; }
                if (m == 12 && t == 30) {
                    egg_shot = true;
                    egg_name = egg_round == 1 ? "egg_scores_on" : "egg_scores_off";
                    const int want = egg_round == 1;
                    std::printf("frame %d: easter egg %d dopo il giro %d delle iniziali (atteso %d)\n", frames, egg_on,
                                egg_round, want);
                    egg_errors += egg_on != want;
                }
                if (m == 12 && t == 31) {
                    if (egg_round == 2) break;
                    r->pong_top__DOT__mframe = 478;   // classifica breve, poi le strisce
                }
                if (m == 1 && t == 100) { egg_shot = true; egg_name = "egg_stripes"; }
                if (m == 2 && t == 100) { egg_shot = true; egg_name = "egg_logo"; }
                if (m == 3 && egg_round == 1 && t == 60) { egg_shot = true; egg_name = "egg_title_on"; }
                if (m == 3 && egg_round == 1 && t == 70) egg_joy |= 0x200;   // gettone
                if (m == 3 && egg_round == 1 && t == 80) egg_joy |= 0x100;   // Start: CHALLENGE
                // scelta dei bonus come in "challenge", poi la racchetta TITAN (estremità gialle)
                if (m == 7) {
                    if (egg_paddle < 0 && r->pong_top__DOT__pick_paddle) egg_paddle = frames;
                    if (egg_paddle < 0 && (t == 10 || t == 30 || t == 50)) egg_joy |= 0x10;
                    if (egg_paddle < 0 && (t == 20 || t == 40)) egg_joy |= 0x04;
                    if (egg_paddle < 0 && t == 45) { egg_shot = true; egg_name = "egg_pick"; }
                    if (egg_paddle >= 0 && frames == egg_paddle + 5) r->pong_top__DOT__kind_cur[0] = 1;
                    if (egg_paddle >= 0 && frames == egg_paddle + 20) { egg_shot = true; egg_name = "egg_paddle"; }
                    if (egg_paddle >= 0 && frames == egg_paddle + 30) egg_joy |= 0x10;
                    // dopo la racchetta i bonus: A e giù alternati ogni 10 frame
                    if (egg_paddle >= 0 && frames > egg_paddle + 40)
                        egg_joy |= (frames % 20 == 0) ? 0x10 : (frames % 20 == 10) ? 0x04 : 0;
                }
                // presentazione: l'avversario del livello 6, RUSH (immagini gialle dello scatto)
                if (m == 8 && t == 2) r->pong_top__DOT__ch_level = 5;
                if (m == 8 && t == 65) { egg_shot = true; egg_name = "egg_intro"; }
                if (m == 8 && t == 70) egg_joy |= 0x10;
                // partita: niente conto alla rovescia, una capsula BULLET (accento) verso la CPU
                if (m == 5 && t == 1) r->pong_top__DOT__mframe = 179;
                if (m == 5 && t == 40) {
                    const uint32_t cap[4] = {uint32_t(W / 2) << 16, 70u << 16, 18432u, 2212u};
                    patch(r, PATCH_CAPSULE, 3, 7);
                    for (int k = 0; k < 4; k++) {
                        patch(r, PATCH_CAPSULE_X + k, 3, cap[k]);
                        word(r, W_CAPS + 15 + k) = cap[k];
                    }
                    word(r, W_CAPS + 19) = 8 | 7;
                }
                if (m == 5 && (t == 60 || t == 100)) { egg_shot = true; egg_name = "egg_game" + std::to_string(t); }
                if (egg_shot) {
                    // pixel gialli e rossi del frame appena disegnato: con l'easter egg niente giallo
                    int yel = 0, red = 0;
                    // (sulla scelta della racchetta la griglia dei ritratti non conta: il casco del BLASTER
                    // ha una striscia gialla disegnata, non un colore della tavolozza)
                    const bool grid = egg_name == "egg_paddle" || egg_name == "egg_pick";
                    for (int k = 0; k < W * H; k++) {
                        if (grid && k % W >= 96 && k % W < 224 && k / W >= 60 && k / W < 124) continue;
                        const uint32_t c = uint32_t(frame[3 * k]) << 16 | uint32_t(frame[3 * k + 1]) << 8 | frame[3 * k + 2];
                        yel += c == 0xFFD225;
                        red += c == 0xE62828;
                    }
                    std::printf("frame %d: %s, easter egg %d, pixel gialli %d, rossi %d, canzone %d\n", frames,
                                egg_name.c_str(), egg_on, yel, red, int(r->pong_top__DOT__sid__DOT__song_q));
                    if (egg_on && yel != 0) egg_errors++;
                }
            }
            // scelta automatica per i nuovi scenari: A e giù alternati ogni 10 frame (la racchetta si
            // conferma al primo A, poi tre bonus diversi)
            const int pick_tap = (frames % 20 == 0) ? 0x10 : (frames % 20 == 10) ? 0x04 : 0;
            // "train": allenamento, due giri (vinto, poi perso)
            bool tr_shot = false;
            std::string tr_name;
            int tr_joy0 = 0, tr_joy1 = 0;
            if (train_test) {
                const int m = r->pong_top__DOT__mode;
                if (frames == 2) r->pong_top__DOT__train_unlock_r = 1;
                // PONG_TRAIN_OMEGA=1: anche OMEGA sbloccato (Opponent 8, Secret: senza lo sblocco resta
                // l'ultimo avversario valido, all'inizio la scalata)
                if (frames == 2 && std::getenv("PONG_TRAIN_OMEGA")) r->pong_top__DOT__omega_unlock_r = 1;
                if (m != ch_mode) {
                    ch_mode = m;
                    ch_at = frames;
                    if (m == 5) ch_games++;
                    std::printf("frame %d: modo %d, allenamento %d, scalata %d, livello %d, crediti %d\n", frames, m,
                                int(r->pong_top__DOT__train), int(r->pong_top__DOT__ch_active),
                                int(r->pong_top__DOT__ch_level) + 1, int(r->pong_top__DOT__credits));
                }
                const int t = frames - ch_at;
                const int song = r->pong_top__DOT__sid__DOT__song_q;
                const std::string rs = std::to_string(tr_round);
                if (m == 7) {
                    tr_joy0 = pick_tap;
                    if (tr_round == 1 && t == 15) { tr_shot = true; tr_name = "tr_pick"; }
                }
                if (m == 8 && t == 65) { tr_shot = true; tr_name = "tr_intro" + rs; }
                if (m == 8 && t == 90) tr_joy0 = 0x10;
                if (m == 5 && t == 1) r->pong_top__DOT__mframe = 179;
                if (m == 5 && t == 60) {
                    tr_shot = true;
                    tr_name = "tr_game" + rs;
                    static const int kinds[7] = {0, 3, 2, 1, 4, 5, 6};
                    const int want = 7 + kinds[(train_level + 6) % 7];
                    std::printf("frame %d: partita dell'allenamento, canzone %d (attesa %d)\n", frames, song, want);
                    w_errors += song != want;
                }
                if (m == 5 && t == 62) tr_joy1 = 0x200;   // gettone e Start del secondo giocatore
                if (m == 5 && t == 66) tr_joy1 = 0x100;
                if (m == 5 && t == 80) {
                    const int d = r->pong_top__DOT__duel;
                    std::printf("frame %d: dopo lo Start del joystick 2 modo %d, sfida %d (attesi 5 e 0)\n", frames, m, d);
                    w_errors += d != 0;
                }
                if (m == 5 && t == 100) set_score(r, tr_round == 1 ? 0 : 1, 5);
                if (m == 6 && t == (tr_round == 1 ? 40 : 130)) {
                    tr_shot = true;
                    tr_name = "tr_over" + rs;
                    std::printf("frame %d: fine dell'allenamento, canzone %d (attesa 5)\n", frames, song);
                    w_errors += song != 5;
                }
                if (m == 6 && t == (tr_round == 1 ? 50 : 140)) r->pong_top__DOT__mframe = tr_round == 1 ? 178 : 295;
                if (m == 1 && t == 2) {
                    const int ca = r->pong_top__DOT__ch_active, tr = r->pong_top__DOT__train;
                    std::printf("frame %d: attract dopo l'allenamento, scalata %d, allenamento %d (attesi 0 e 0)\n", frames, ca, tr);
                    w_errors += ca != 0 || tr != 0;
                    if (++tr_round > 2) break;
                }
                if (m == 1 && t == 10) tr_joy0 = 0x200;
                if (m == 1 && t == 20) tr_joy0 = 0x100;
            }
            // "wins": tre sfidanti, i primi due battuti dal campione, il terzo vince
            bool w_shot = false;
            std::string w_name;
            int w_joy0 = 0, w_joy1 = 0;
            if (wins_test) {
                const int m = r->pong_top__DOT__mode;
                const int wins = r->pong_top__DOT__ch_wins;
                if (m != ch_mode) {
                    if (m == 8 && !r->pong_top__DOT__duel) {
                        // presentazione dopo il duello d: contatore atteso
                        static const int want[4] = {0x00, 0x01, 0x02, 0x01};
                        const int side = r->pong_top__DOT__ch_side, want_side = w_duels == 3;
                        const bool ok = wins == want[w_duels] && side == want_side;
                        std::printf("frame %d: presentazione dopo %d duelli, WINS %x (atteso %x), campione a %s%s\n", frames,
                                    w_duels, wins, want[w_duels], side ? "destra" : "sinistra", ok ? "" : " ERRORE");
                        w_errors += !ok;
                    }
                    ch_mode = m;
                    ch_at = frames;
                    if (m == 5) ch_games++;
                    if (m == 14) w_duels++;
                    std::printf("frame %d: modo %d, sfidanti %d, sfida %d, WINS %x, campione a %s\n", frames, m, w_duels,
                                int(r->pong_top__DOT__duel), wins, r->pong_top__DOT__ch_side ? "destra" : "sinistra");
                }
                const int t = frames - ch_at;
                const std::string ds = std::to_string(w_duels);
                if (m == 7) {
                    if (r->pong_top__DOT__duel) w_joy1 = pick_tap; else w_joy0 = pick_tap;
                }
                // schermo VS prima della sfida: A lo salta
                const bool w_vs = m == 8 && r->pong_top__DOT__duel;
                if (w_vs && t == 65) w_joy0 = 0x10;
                if (m == 8 && !w_vs && t == 65) { w_shot = true; w_name = "w_intro" + ds; }
                if (m == 8 && !w_vs && w_duels == 3 && t == 66) r->pong_top__DOT__ch_wins = 0x12;
                if (m == 8 && !w_vs && w_duels == 3 && t == 68) { w_shot = true; w_name = "w_intro3_12"; }
                if (m == 8 && !w_vs && w_duels == 3 && t == 69) break;
                if (m == 8 && !w_vs && t == 70) w_joy1 = 0x200;
                if (m == 8 && !w_vs && t == 75) w_joy1 = 0x100;
                if (m == 14 && t == 2) r->pong_top__DOT__mframe = 178;
                if (m == 5 && t == 1) r->pong_top__DOT__mframe = 179;
                if (m == 5 && r->pong_top__DOT__duel && t == 60) {
                    set_score(r, 0, w_duels == 3 ? 2 : 5);
                    set_score(r, 1, w_duels == 3 ? 5 : 1);
                }
                if (m == 6 && r->pong_top__DOT__duel) {
                    if (t == 100) { w_shot = true; w_name = "w_over" + ds; }
                    if (t == 30) { w_shot = true; w_name = "w_over" + ds + "_30"; }   // prima di "n WINS"
                    if (w_duels == 2 && t == 101) r->pong_top__DOT__ch_wins = 0x12;
                    if (w_duels == 2 && t == 103) { w_shot = true; w_name = "w_over2_12"; }
                    if (w_duels == 2 && t == 104) r->pong_top__DOT__ch_wins = 0x02;
                    if (t == 110) r->pong_top__DOT__mframe = 295;
                }
                // iniziali del campione battuto, se entra in classifica
                if (m == 11 && (t == 10 || t == 20 || t == 30)) w_joy0 = 0x10;
            }
            // "duelstart": due gettoni e Start del joystick 2 dal titolo, la sfida subito
            bool ds_shot = false;
            std::string ds_name;
            int ds_joy0 = 0, ds_joy1 = 0;
            if (ds_test) {
                const int m = r->pong_top__DOT__mode;
                if (m != ch_mode) {
                    ch_mode = m;
                    ch_at = frames;
                    if (m == 5) ch_games++;
                    const int duel = r->pong_top__DOT__duel, side = r->pong_top__DOT__ch_side;
                    const int cred = r->pong_top__DOT__credits, mcpu = r->pong_top__DOT__match_cpu;
                    const int pcpu = r->pong_top__DOT__pick_cpu, lock = r->pong_top__DOT__pick_lock;
                    const int seen = r->pong_top__DOT__howto_seen, wins = r->pong_top__DOT__ch_wins;
                    const int pts = r->pong_top__DOT__ch_score;
                    bool ok = true;
                    if (m == 7 && ch_games == 0)
                        ok = pj_test ? r->pong_top__DOT__ch_active && !duel && cred == 1 && pcpu
                                     : r->pong_top__DOT__ch_active && duel && cred == 0 && !pcpu && lock == 0;
                    if (m == 13) ok = duel != 0;
                    if (m == 5 && ch_games == 1) ok = duel && !mcpu && seen == 3;
                    // prima lo schermo VS della sfida, poi la presentazione del livello 1 con il vincitore
                    if (m == 8 && ch_games == 0) ok = duel && side == 0 && !mcpu && seen == 3;
                    if (m == 8 && ch_games > 0) ok = !duel && side == 1 && wins == 1 && pts > 0;
                    std::printf("frame %d: modo %d, sfida %d, campione a %s, crediti %d, CPU %d, scelta: CPU %d fermi %d, "
                                "HOW TO PLAY vista %d, WINS %x, punti %d%s\n", frames, m, duel, side ? "destra" : "sinistra",
                                cred, mcpu, pcpu, lock, seen, wins, pts, ok ? "" : " ERRORE");
                    w_errors += !ok;
                }
                const int t = frames - ch_at;
                if (frames == 15) ds_joy1 = 0x200;   // secondo gettone, dal joystick 2
                if (frames == 30) {
                    std::printf("frame %d: crediti %d (attesi 2), Start del giocatore %d\n", frames,
                                int(r->pong_top__DOT__credits), pj_test ? 1 : 2);
                    w_errors += r->pong_top__DOT__credits != 2;
                    if (pj_test) ds_joy0 = 0x100; else ds_joy1 = 0x100;
                }
                // "pickjoin": P1 sceglie da solo, poi P2 preme Start e entra
                static bool pj_joined = false;
                if (pj_test && m == 7 && !pj_joined) {
                    ds_joy0 = pick_tap;
                    if (t == 40) {
                        std::printf("frame %d: Start del giocatore 2 nella scelta (%s)\n", frames,
                                    r->pong_top__DOT__pick_paddle ? "racchette" : "bonus");
                        ds_joy1 = 0x100;
                    }
                    if (t == 45) {
                        const int chosen = r->pong_top__DOT__kind_chosen;
                        const bool ok = r->pong_top__DOT__duel && r->pong_top__DOT__credits == 0 &&
                                        !r->pong_top__DOT__pick_cpu && r->pong_top__DOT__pick_lock == 0 &&
                                        r->pong_top__DOT__pick_paddle && !r->pong_top__DOT__match_cpu && chosen == 1;
                        std::printf("frame %d: P2 entrato: sfida %d, crediti %d, CPU %d, fermi %d, racchette scelte %d%s\n",
                                    frames, int(r->pong_top__DOT__duel), int(r->pong_top__DOT__credits),
                                    int(r->pong_top__DOT__pick_cpu), int(r->pong_top__DOT__pick_lock), chosen,
                                    ok ? "" : " ERRORE");
                        w_errors += !ok;
                        ds_shot = true;
                        ds_name = "pj_join";
                        pj_joined = true;
                    }
                } else if (m == 7) {
                    // scelgono tutti e due
                    ds_joy0 = ds_joy1 = pick_tap;
                    if (!r->pong_top__DOT__pick_paddle && frames % 20 == 15) {   // l'ultima resta
                        ds_shot = true;
                        ds_name = "ds_pick";
                    }
                    if (r->pong_top__DOT__pick_paddle && t == 5) { ds_shot = true; ds_name = "ds_paddle"; }
                }
                if (m == 13) ds_joy0 = pick_tap;   // A salta HOW TO PLAY
                if (m == 5 && t == 1) r->pong_top__DOT__mframe = 179;   // niente conto alla rovescia
                if (m == 5 && ch_games == 1) {
                    if (t == 60) { ds_shot = true; ds_name = "ds_duel"; }
                    if (t == 61) {
                        set_score(r, 0, 2);
                        set_score(r, 1, 5);
                    }
                }
                if (m == 6 && t == 100) { ds_shot = true; ds_name = "ds_over"; }
                if (m == 6 && t == 110) r->pong_top__DOT__mframe = 295;
                if (m == 8 && ch_games == 0 && t == 120) { ds_shot = true; ds_name = "ds_vs"; }
                if (m == 8 && ch_games == 0 && t == 125) ds_joy1 = 0x100;   // lo Start del giocatore 2 salta il VS
                if (m == 8 && ch_games > 0 && t == 65) { ds_shot = true; ds_name = "ds_intro"; }
                if (m == 8 && ch_games > 0 && t == 66) break;
            }
            // canzone del SID: a ogni cambio; in partita (dopo un secondo) il tema dell'avversario del
            // livello, SID_SONG_THEME0 + rung_kind, contro la CPU; nella sfida uno dei sette temi
            if (ch_test || chal_test || end_test || egg_test) {
                const int song = r->pong_top__DOT__sid__DOT__song_q, m = r->pong_top__DOT__mode;
                if (song != sid_song) {
                    std::printf("frame %d: modo %d, canzone del SID %d\n", frames, m, song);
                    sid_song = song;
                }
                if (m == 5 && frames - ch_at == 60) {
                    static const int kinds[7] = {0, 3, 2, 1, 4, 5, 6};   // rung_kind dei livelli
                    const int lvl = r->pong_top__DOT__ch_level;
                    const bool vs_cpu = r->pong_top__DOT__ch_active && !r->pong_top__DOT__duel;
                    // contro OMEGA (livello 8) la prima sezione della sua canzone, SID_SONG_OMEGA0
                    const int want = vs_cpu ? (lvl == 7 ? 15 : 7 + kinds[lvl % 7]) : -1;
                    const bool ok = vs_cpu ? song == want : song >= 7 && song <= 13;
                    std::printf("frame %d: partita del livello %d %s, canzone %d (attesa %s)%s\n", frames, lvl + 1,
                                vs_cpu ? "contro la CPU" : "tra due giocatori", song,
                                vs_cpu ? std::to_string(want).c_str() : "un tema, 7-13", ok ? "" : " ERRORE");
                    if (!ok) song_errors++;
                }
            }
            if (wanted.count(frames) || chal_shot || end_shot || warp_shot || steer_shot || ghost_shot || pick_shot || kpick_shot || kgame_shot || ch_shot ||
                sup_shot || bul_shot || ht_shot || egg_shot || tr_shot || w_shot || jb_shot || ds_shot || arm_shot) {
                char name[64];
                if (arm_shot)
                    std::snprintf(name, sizeof name, "%s.ppm", arm_name.c_str());
                else if (ds_shot)
                    std::snprintf(name, sizeof name, "%s.ppm", ds_name.c_str());
                else if (jb_shot)
                    std::snprintf(name, sizeof name, "%s.ppm", jb_name.c_str());
                else if (tr_shot || w_shot)
                    std::snprintf(name, sizeof name, "%s.ppm", (tr_shot ? tr_name : w_name).c_str());
                else if (egg_shot)
                    std::snprintf(name, sizeof name, "%s.ppm", egg_name.c_str());
                else if (ht_shot)
                    std::snprintf(name, sizeof name, "%s.ppm", ht_name.c_str());
                else if (end_shot)
                    std::snprintf(name, sizeof name, "%s.ppm", end_name.c_str());
                else if (bul_shot)
                    std::snprintf(name, sizeof name, "%s.ppm", bul_name.c_str());
                else if (chal_shot)
                    std::snprintf(name, sizeof name, "%s.ppm", chal_name.c_str());
                else if (sup_shot)
                    std::snprintf(name, sizeof name, "%s.ppm", sup_name.c_str());
                else if (ch_shot)
                    std::snprintf(name, sizeof name, "%s.ppm", ch_name.c_str());
                else if (kpick_shot)
                    std::snprintf(name, sizeof name, "kpick_%d%d_%d.ppm", kind_l, kind_r, frames - paddle_at);
                else if (kgame_shot)
                    std::snprintf(name, sizeof name, "k_%d%d_%04d.ppm", kind_l, kind_r, frames - game_at);
                else if (warp_shot)
                    std::snprintf(name, sizeof name, "w%d_%02d.ppm", warps, warp_f);
                else if (steer_shot)
                    std::snprintf(name, sizeof name, "s%d_%03d.ppm", steers, steer_frames - 1);
                else if (ghost_shot && ghost)
                    std::snprintf(name, sizeof name, "gh%d_%03d.ppm", ghosts, ghost_frames - 1);
                else if (ghost_shot)
                    std::snprintf(name, sizeof name, "ghpost_%03d.ppm", post_frames - 1);
                else if (pick_shot)
                    std::snprintf(name, sizeof name, "pick_%d.ppm", frames - start_at);
                else
                    std::snprintf(name, sizeof name, "f%04d_mode%d.ppm", frames, int(r->pong_top__DOT__mode));
                FILE* f = std::fopen(name, "wb");
                std::fprintf(f, "P6\n%d %d\n255\n", W, H);
                std::fwrite(frame.data(), 1, frame.size(), f);
                std::fclose(f);
                if (r->pong_top__DOT__glass_on) {
                    const std::string st = std::string("st_") + name;
                    FILE* g = std::fopen(st.c_str(), "wb");
                    std::fprintf(g, "P6\n%d %d\n255\n", W, H);
                    std::fwrite(stands.data(), 1, stands.size(), g);
                    std::fclose(g);
                    std::printf("%s: tribune frame %d colore %06X luce %d punto %d df %d da sinistra %d intro %d mp %d fin %d\n", st.c_str(),
                                int(r->pong_top__DOT__stands__DOT__f16), unsigned(r->pong_top__DOT__st_acc),
                                int(r->pong_top__DOT__st_fade), int(r->pong_top__DOT__stands__DOT__had_point),
                                int(r->pong_top__DOT__stands__DOT__df), int(r->pong_top__DOT__stands__DOT__from_left),
                                int(r->pong_top__DOT__st_intro_f), int(r->pong_top__DOT__st_match_point),
                                int(r->pong_top__DOT__stands__DOT__final_pt));
                }
            }
            if (warp_test && (warp || warp_end)) warp_f++;
            // moneta e start come pressioni di un frame sul joystick 1 (bit 9 e 8)
            top.joy0 = (frames == coin_at) ? 0x200 : (frames == start_at) ? 0x100 : 0;
            top.joy0 |= sup_joy | chal_joy0 | bul_joy | ghost_joy | end_joy | egg_joy | tr_joy0 | w_joy0 | jb_joy | ds_joy0;
            top.joy1 = chal_joy1 | tr_joy1 | w_joy1 | ds_joy1;
            if (demo_test) {
                // la demo segue l'OSD: a ogni giro dell'attract (2436 frame, demo dal frame 1524)
                // un'altra modalità, NEXT libera (2), la scalata di NEXT (3), CLASSIC, EVO
                const int k = frames / 2436 % 4;
                top.game_type = k == 0 ? 2 : k == 1 ? 3 : k == 2 ? 0 : 1;
                top.players_mode = 0;
            }
            if (next_test) {
                // prima la racchetta (A la conferma dopo 30 frame), poi la scelta dei bonus: A prende
                // quello sotto il cursore, giù lo sposta; i tempi contano dall'inizio dei bonus
                if (paddle_at < 0 && r->pong_top__DOT__pick_paddle) paddle_at = frames;
                if (paddle_at >= 0 && bonus_at < 0 && r->pong_top__DOT__mode == 7 && !r->pong_top__DOT__pick_paddle)
                    bonus_at = frames;
                const int t = bonus_at >= 0 ? frames - bonus_at : -1;
                // le scelte si confermano con A
                if (steer_test) {
                    // su dalla prima riga porta all'ultima, STEER; poi giù verso TELEPORT e SMASH
                    if (t == 10) top.joy0 |= 0x08;
                    if (t == 20 || t == 40 || t == 60) top.joy0 |= 0x10;
                    if (t == 30 || t == 50) top.joy0 |= 0x04;
                } else {
                    if (t == 10 || t == 30 || t == 50) top.joy0 |= 0x10;
                    if (t == 20 || t == 40) top.joy0 |= 0x04;
                }
                if (paddle_at >= 0 && frames == paddle_at + 30) top.joy0 |= 0x10;
                // "challenge": A salta presentazione e livello superato (nella presentazione due volte:
                // la scheda dell'avversario, poi lo schermo VS); iniziali: giù, giù, A, su, A, A
                if ((ch_test && !anim_test) || (chal_test && ch_games == 0)) {
                    const int m = r->pong_top__DOT__mode, t = frames - ch_at;
                    const int first = (ch_test && m == 8 && ch_games == 0) ? 90 : 70;
                    if ((m == 8 || m == 9) && t == first) top.joy0 |= 0x10;
                    if (m == 8 && t == first + 70) top.joy0 |= 0x10;
                    if (m == 11 && (t == 30 || t == 40)) top.joy0 |= 0x04;
                    if (m == 11 && t == 55) top.joy0 |= 0x08;
                    if (m == 11 && (t == 50 || t == 65 || t == 80)) top.joy0 |= 0x10;
                }
                // "kinds": una raffica di A (il BLASTER spara quattro colpi e ricarica)
                if (kinds_test && game_at >= 0 && frames > game_at + 300 && frames < game_at + 340 && frames % 6 == 0)
                    top.joy0 |= 0x10;
                // in partita: si usa ogni tanto il bonus (Y) e si scatta in avanti (A)
                if (!ch_test && !sup_test && !chal_test && !bul_test && !end_test && frames > 1400 && frames % 97 == 0) top.joy0 |= 0x80;
                if (!ch_test && !sup_test && !chal_test && !bul_test && !end_test && frames > 1400 && frames % 151 == 0) top.joy0 |= 0x10;
            }
            // "paddle" e "spin", dopo il conto alla rovescia: pixel tra il bordo alto e la racchetta
            if (paddle_test || spin_test) {
                const int t = frames - start_at - 200;
                const int pos = int(((240 - 20) * 65536 - int32_t(r->pong_top__DOT__pad0_y)) >> 16);
                if (paddle_test && t >= 0) {
                    if (t % 12 == 0)
                        std::printf("paddle %3d: attesi %3d pixel, racchetta a %3d\n", enc_prev, (enc_prev * 25) >> 5, pos);
                    const int k = (t * 3) % 510;
                    enc_prev = k < 255 ? k : 510 - k;   // avanti e indietro tra 0 e 255
                    top.paddle0 = enc_prev;
                }
                if (spin_test && t >= 0 && t < 150) {
                    const int d = t < 50 ? 3 : t < 100 ? -3 : 0;
                    if (t % 10 == 0) {
                        std::printf("spinner %+d per frame: racchetta a %3d (%+d in 10 frame)\n", enc_prev, pos, pos - pos_prev);
                        pos_prev = pos;
                    }
                    enc_prev = d;
                    if (d) top.spinner0 = ((top.spinner0 ^ 0x100) & 0x100) | (d & 0xFF);
                    if (t >= 100) top.joy0 |= 0x08;   // spinner fermo, joystick su
                }
            }
            // doppio tocco su nella demo (la racchetta non conta, conta il flag)
            if (!chal_test && !end_test && !egg_test && !train_test && !wins_test && !ds_test &&
                (frames == 1000 || (frames >= 1010 && frames < 1014))) top.joy0 |= 0x08;
            if (frames == 1012)
                std::printf("doppio tocco: rapido %d (atteso 1)\n", int(r->pong_top__DOT__tap_fast & 1));
            if (frames == 1020)
                std::printf("lasciato: rapido %d (atteso 0)\n", int(r->pong_top__DOT__tap_fast & 1));
            // M_GAME: la partita è cominciata, il checkpoint si salva all'inizio del prossimo ciclo
            if (key && !ckpt_done && r->pong_top__DOT__mode == 5) ckpt_done = ckpt_due = true;
        }
        const int mode = r->pong_top__DOT__mode;
        if (mode != prev_mode) {
            std::printf("frame %4d: modo %d, crediti %d\n", frames, mode, int(r->pong_top__DOT__credits));
            prev_mode = mode;
        }
        for (int k = CPU_RATIO + 1; k <= 2 * CPU_RATIO; k++) {
            top.clk_cpu = (k % 2 == 0);
            if (k == 2 * CPU_RATIO) top.clk = 1;
            if (top.clk_cpu) ddr_sample();
            top.eval();
            if (top.clk_cpu) ddr_edge();
        }
    }
    if (ch_test || chal_test || end_test || egg_test)
        std::printf("canzoni del SID in partita: %d errori (attesi 0)\n", song_errors);
    if (egg_test)
        std::printf("easter egg: %d errori (attesi 0)\n", egg_errors);
    if (omega_test)
        std::printf("OMEGA battuto: OMEGA nell'allenamento %d, jukebox %d (attesi 1 e 1)\n",
                    int(r->pong_top__DOT__omega_unlock_r), int(r->pong_top__DOT__juke_unlock_r));
    if (end_test) {
        std::printf("voci YOU WIN!: %d (attesa 1, il finale: il livello 1 vinto 7-0 dice PERFECT)\n", you_wins);
        std::printf("allenamento sbloccato dal finale: %d, richiesta di salvataggio: %d (attesi 1 e 1)\n",
                    int(r->pong_top__DOT__train_unlock_r), int(top.ioctl_upload_req));
    }
    if (train_test || wins_test || ds_test)
        std::printf("%s: %d errori (attesi 0)\n", arg.c_str(), w_errors);
    if (ch_test)
        std::printf("richiesta di salvataggio della classifica dopo le iniziali: %d (attesa 1)\n",
                    int(top.ioctl_upload_req));
    if (mute_test)
        std::printf("muto: %lld cicli con il SID attivo nell'attract (atteso 0), %lld nel gettone (atteso > 0)\n",
                    loud_muted, loud_coin);
    if (music_test)
        std::printf("musica spenta: %lld cicli con una canzone (atteso 0), %lld con un effetto (atteso > 0)\n",
                    music_cycles, fx_cycles);
    std::printf("firmware: 4 tick finiti al peggio %lld cicli dopo l'inizio del vblank (frame %d, limite 26712), "
                "%d frame con i tick in ritardo; schermate finite al peggio %lld cicli dopo la foto (frame %d), %d "
                "foto saltate, %d scambi persi dopo la riga 261, su %d frame; righe lette dalla DDR3: %lld\n",
                tm.ticks_worst, tm.ticks_worst_at, tm.late, tm.ui_worst, tm.ui_worst_at, tm.dropped, tm.missed,
                tm.frames, rom_misses);
    for (int m = 0; m < 16; m++)
        if (tm.snaps_m[m])
            std::printf("  modo %2d: %d foto, %d saltate, schermate al peggio %lld cicli dalla foto\n", m, tm.snaps_m[m],
                        tm.dropped_m[m], tm.worst_m[m]);
    std::printf("fine: punteggio %d, record %d, crediti %d\n", int(r->pong_top__DOT__score0),
                int(r->pong_top__DOT__best), int(r->pong_top__DOT__credits));
    return 0;
}
