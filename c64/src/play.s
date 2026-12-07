; Ciclo dei frame e scene: attract (auto-test all'accensione, titolo, classifica), menu,
; conto alla rovescia, partita, GAME OVER; gettoni e crediti.
;
; Un interrupt di raster alla riga 250 segna l'inizio del vblank: lì si copiano i registri ombra
; nel VIC, poi si leggono i comandi ed esegue un tick (uno per frame, a 50 Hz). Il tempo delle
; scene è contato in frame.

RASTER_LINE = 250
; COUNT_FRAMES (3 secondi di conto alla rovescia prima della prima battuta) è in voice.inc
FLASH_FRAMES = (3 * TV_HZ + 25) / 50 ; lampo bianco del punto (0,05 s sul PC)
POINTS_TO_WIN = 11
LIVES = 3
MAX_CREDITS = 9

; scene (indice nella tabella `scenes`); le prime quattro sono l'attract (poi la classifica,
; ST_SCORES); il 4 (la demo) resta libero, così gli altri numeri non cambiano
ST_BOOT    = 0
ST_PREP    = 1                  ; preparazione del titolo (a schermo spento)
ST_STORY   = 2                  ; la storia: introduzione nell'attract, scheda, finali (story.s)
ST_TITLE   = 3
ST_GOTITLE = 4                  ; (con gli sfondi: go_title che aspetta il titolo, bg.s)
ST_MENU    = 5
ST_COUNT   = 6
ST_PLAY    = 7
ST_OVER    = 8
ST_PICK    = 9                  ; NEXT: scelta dei bonus e della racchetta (pick.s)
ST_INTRO   = 10                 ; CHALLENGE (challenge.s): presentazione dell'avversario
ST_CLEAR   = 11                 ; livello superato
ST_CONT    = 12                 ; continue
ST_INITIALS = 13                ; iniziali
ST_SCORES  = 14                 ; classifica
ST_CHALLENGER = 15              ; nuovo sfidante: HERE COMES A NEW CHALLENGER!
ST_ENDING  = 16                 ; finale di CHALLENGE (ending.s)
ST_WARNING = 17                 ; allarme prima di OMEGA (challenge.s)
ST_JUKEBOX = 18                 ; JUKEBOX (jukebox.s)
ST_MENUGO  = 19                 ; verso il menu dopo un frame a schermo spento (menu_later)
.assert (MODE_BITMAP & MODE_HOWTO & 1) = 1 .and (MODE_TEXT | MODE_OFF) & 1 = 0, error, "menu_later: le bitmap dispari"

EV_COIN = $10                   ; effetto del gettone nel player del SID

.segment "ZEROPAGE"
frame_flag:  .res 1
frame_count: .res 2
state:       .res 1

.segment "BSS"
.segment "ZEROPAGE"
opt_mode:    .res 1             ; 0 CLASSIC, 1 EVO, 2 NEXT
.segment "BSS"
.segment "ZEROPAGE"
opt_players: .res 1             ; 1 singolo, 2 in due, 3 contro la CPU, OPT_CHALLENGE (NEXT)
.segment "BSS"
opt_opp:     .res 1             ; NEXT, voce OPPONENT: 0 la scala (LADDER), n allenamento al livello n
opt_level:   .res 1
.segment "ZEROPAGE"
opt_free:    .res 1             ; Free Play
.segment "BSS"
opt_asound:  .res 1             ; suoni dell'attract (gettone e Start si sentono sempre)
opt_border:  .res 1             ; bordo in partita: 0 BLACK, 1 GRAY (border_game)
.segment "ZEROPAGE"
credits:     .res 1
.segment "BSS"
timer:       .res 1             ; frame rimasti della scena (conto alla rovescia, GAME OVER)
cd_digit:    .res 1             ; cifra del conto alla rovescia a schermo
lives:       .res 1             ; palle del singolo
flash:       .res 1
paused:      .res 1
menu_sel:    .res 1             ; voce selezionata del menu
menu_i:      .res 1             ; voce in disegno (print_str usa v_n)
menu_n:      .res 1             ; voci del menu (MENU_ITEMS, una in più con il JUKEBOX)
screen_clear: .res 1            ; begin_match: schermo di testo già pulito nel frame prima
over_next: .res 1               ; partita finita: GAME OVER al prossimo frame
fx_pend:   .res 1               ; effetti sonori del tick: partono all'inizio del frame dopo (frame_music)
match_song: .res 1              ; musica della prossima partita: il tema di CHALLENGE, o 0
cpu_side:  .res 1               ; lato della CPU in partita * 4 ($ff nessuna)
win_pg:    .res 1               ; YOU WIN o PERFECT nel GAME OVER: 0 no, 1-16 prossima pagina + 1,
                                ; poi da dire, detta, finita (WIN_SAID)

.segment "CODE"

; ------------------------------------------------------------------------------------ interrupt

.segment "BOOTCODE"           ; solo all'avvio (unpack.s)
.proc irq_init
    lda #$7f
    sta $dc0d                   ; niente interrupt dai CIA
    sta $dd0d
    lda $dc0d
    lda $dd0d
    lda #<irq_handler
    sta $fffe
    lda #>irq_handler
    sta $ffff
    lda #<nmi_handler
    sta $fffa
    lda #>nmi_handler
    sta $fffb
.ifndef ROTATED
    lda #<irq_kernal            ; con la ROM del KERNAL accesa (ef_copy in partita) l'interrupt
    sta $0314                   ; arriva da qui
    lda #>irq_kernal
    sta $0315
.endif
    lda #RASTER_LINE
    sta $d012
    lda $d011
    and #$7f
    sta $d011
    lda #1
    sta $d01a
    lda #$ff
    sta $d019
    rts
.endproc
.segment "CODE"

.ifndef ROTATED                 ; (campo girato: rot_video.s)
; Interrupt del raster: alla riga RASTER_LINE il frame; in partita NEXT anche il cambio di sprite
; a metà racchetta (racchette in due metà: pad_sprite e pad_mux di video.s).
;
; Una racchetta in due metà è uno sprite multicolore NON espanso usato due volte nello stesso
; frame: la metà alta (righe 0-20 dell'immagine), poi la metà bassa (righe 21-41), ognuna con il
; suo blocco. Il VIC-II finisce uno sprite dopo 21 righe e lo fa ripartire nella stessa riga se il
; suo registro Y vale quella riga: basta scrivere Y = Y + 21 mentre si vede la metà alta. Il
; puntatore invece si legge a ogni riga: va cambiato dentro la riga s = Y + 21. L'interrupt parte
; una riga prima (due con una voce: un suo NMI dura quasi una riga), mai da una badline (mux_line),
; scrive Y e aspetta la riga s guardando $D012; s non è mai una badline (pad_sprite sposta la
; racchetta di una riga). Per quel tratto il timer A del CIA2 (gli NMI delle voci) resta fermo:
; un NMI tra l'attesa e il puntatore lo farebbe arrivare tardi.
;
; Il vettore è sempre irq_handler; la tappa (frame, cambio della sinistra, cambio della destra) è
; l'operando di irq_stage. Ogni racchetta ha il suo gestore, con la riga del cambio e il blocco
; della metà bassa negli operandi, che apply_shadows scrive nel vblank insieme alle metà alte;
; pad_mux decide solo chi cambia per prima, le righe da cui partono gli interrupt e dove salta il
; primo gestore: all'interrupt dell'altra se è lontana, dentro il suo gestore se è vicina (scrive
; la sua Y e aspetta la sua riga), alla fine se non c'è. Con la ROM del KERNAL accesa (le copie
; dalla cartuccia, ef_copy: in partita a interrupt accesi) l'interrupt arriva da $0314
; (irq_kernal): per questo il codice sta sotto $8000, dove la cartuccia non copre: sotto lo stack
; con i puntatori dei laser (STKCODE, in MAIN non c'è posto) e, quello che lì non entra,
; all'inizio del programma (IRQLOW); nelle build di prova con FRAMETEST, che sotto lo stack hanno
; la prova dei frame, tutto in IRQLOW.
.segment "IRQLOW"
irq_kernal:                     ; il KERNAL ha messo da parte A, X e Y: come dopo il pha di irq_handler
    pla
    tay
    pla
    tax
    jmp irq_stage
irq_plain:                      ; il frame, come sempre
    inc frame_flag
    inc frame_count
    bne :+
    inc frame_count+1
:   jmp irq_ack
irq_pack = * - 2                ; (operando: con lo sfondo su PAL bg_fr, bgeng.s, che guarda la catena delle fasce)
.ifndef FRAMETEST
.segment "STKCODE"
.endif
irq_handler:
    pha
irq_stage:
    jmp irq_frame               ; (operando: irq_frame, irq_tl o irq_tr)
irq_frame:
ft_gate:
    jmp irq_plain               ; (pad_mux: bit con un cambio da fare, jmp senza)
    ; le metà alte per il frame dopo, anche se il programma è in ritardo
    lda #0
ft_y0 = * - 1
    sta $d001 + 2 * SPN_PAD
    lda #0
ft_p0 = * - 1
    sta SPR_PTR + SPN_PAD
    lda #0
ft_y1 = * - 1
    sta $d003 + 2 * SPN_PAD
    lda #0
ft_p1 = * - 1
    sta SPR_PTR + SPN_PAD + 1
    lda #0
ft_line = * - 1
    sta $d012
    lda #<irq_tl
ft_stage = * - 1
    sta irq_stage + 1
    jmp irq_plain
irq_tb:                         ; tutte e due alla stessa riga: la Y della destra subito, poi
    lda hr_yb                   ; la sinistra e, dopo il suo puntatore, quello della destra (irq_rp)
    sta $d003 + 2 * SPN_PAD
irq_tl:                         ; la racchetta sinistra, da interrupt: timer delle voci fermo fino
    lda $dd0e                   ; alla fine (un NMI tra l'attesa e il puntatore lo farebbe tardare)
    sta s_cra
    and #$fe
    sta $dd0e
irq_l:
    lda #0
hl_yb = * - 1
    sta $d001 + 2 * SPN_PAD
:   lda $d012                   ; aspetta la riga del cambio (o esce se il raster è oltre la 255)
    cmp hl_yb
    bcs :+
    bit $d011
    bpl :-
:   lda #0
hl_pb = * - 1
    sta SPR_PTR + SPN_PAD
    jmp irq_finish              ; (operando: irq_arm_r lontana, irq_r vicina, irq_rp alla stessa
l_next = * - 2                  ; riga, se no irq_finish)
irq_tr:                         ; la racchetta destra
    lda $dd0e
    sta s_cra
    and #$fe
    sta $dd0e
irq_r:
    lda #0
hr_yb = * - 1
    sta $d003 + 2 * SPN_PAD
:   lda $d012
    cmp hr_yb
    bcs :+
    bit $d011
    bpl :-
:
irq_rp:
    lda #0
hr_pb = * - 1
    sta SPR_PTR + SPN_PAD + 1
    jmp irq_finish              ; (operando: irq_arm_l, irq_l o irq_finish)
r_next = * - 2
irq_arm_r:                      ; poi l'interrupt della destra
    lda #0
ar_line = * - 1
    sta $d012
    lda #<irq_tr
    bne irq_staged              ; (sempre)
irq_arm_l:
    lda #0
al_line = * - 1
    sta $d012
    lda #<irq_tl
    bne irq_staged              ; (sempre)
irq_finish:
    lda #RASTER_LINE
    sta $d012
    lda #<irq_frame
irq_staged:
    sta irq_stage + 1
    lda #0                      ; il timer delle voci come era
s_cra = * - 1
    sta $dd0e
irq_ack:
    lda #$ff
    sta $d019
    pla
    rti
.assert >irq_frame = >irq_tr .and >irq_frame = >irq_tb, error, "interrupt: le tappe in una pagina sola"
.assert >irq_arm_r = >irq_finish .and >irq_arm_l = >irq_finish .and >irq_l = >irq_finish .and >irq_rp = >irq_finish, error, "interrupt: i salti dei gestori in una pagina sola"
.assert <irq_tr <> 0 .and <irq_tl <> 0 .and <irq_frame <> 0, error, "interrupt: una tappa con il byte basso a zero"
.assert * <= $8000, error, "interrupt: sotto la cartuccia"
.segment "CODE"

.endif
; RESTORE: ignorato. Sotto $8000: con il vettore dell'NMI nel file voce (bit 7 del byte alto)
; la musica tace (sid_tick, sid_fx).
.proc nmi_handler
    rti
.endproc
.assert nmi_handler < $8000 && VOICE_BASE >= $8000, error, "vettore dell'NMI: il bit 7 non distingue la voce"

; ------------------------------------------------------------------------------------ ciclo

.if .defined(ENDTEST)
; Build per le schermate del finale di CHALLENGE (-Define ENDTEST): l'ultimo livello appena vinto
; 5 a 0, con il player delle voci del file del primo livello in memoria come dopo una scala (la
; copia e i primi tre frame della presentazione). Le variabili tra le routine dell'avvio, che
; play_main trova ancora al loro posto; il file voce da endtest_voice, nel programma: il primo
; frame del file copia il tema a THEME_BASE ($F800), cioè proprio sulle routine dell'avvio (prima
; endtest_setup stava tutta lì e al ritorno da VOICE_TICK eseguiva il tema).
.proc endtest_voice
    jsr endtest_setup
    lda rung_kind
    jsr ef_voice
    jsr VOICE_TICK
    jsr VOICE_TICK
    jsr VOICE_TICK
    jsr VOICE_STOP
    jmp ch_after
.endproc
.segment "BOOTCODE"
.proc endtest_setup
    lda #CG_LADDER
    sta cg_active
.ifdef ENDOMEGA
    lda #1                      ; (con ENDOMEGA: il finale dopo OMEGA battuto)
    sta ch_omega
.endif
    lda #CH_LEVELS - 1
    sta ch_level
    lda #5
    sta score
    lda #0
    sta ch_side
    sta score+1
    sta score+4
    sta score+5
    lda #<123456
    sta ch_score
    lda #>123456
    sta ch_score+1
    lda #^123456
    sta ch_score+2
    rts
.endproc
.segment "CODE"
.elseif .defined(OVERTEST)
; Build per le schermate del GAME OVER (-Define OVERTEST=n): una partita EVO che finisce subito,
; al primo frame. n = 1 contro la CPU vinta 11 a 0 (PERFECT), 2 in due 0 a 11 (PERFECT e P2 WINS),
; 3 contro la CPU vinta 11 a 3 (YOU WIN), 4 contro la CPU persa 0 a 11, 5 sfida di CHALLENGE al
; livello 3 vinta 11 a 3 dal campione (a sinistra) con 2 duelli già vinti: 3 WINS nel GAME OVER e
; nella presentazione dopo; senza FREE PLAY, così il titolo dopo mostra INSERT COIN. Tra le
; routine dell'avvio.
.segment "BOOTCODE"
.proc overtest_setup
    lda #3
    .if ::OVERTEST = 2 .or ::OVERTEST = 5
    lda #2
    .endif
    sta opt_players
    lda #1
    sta opt_mode
    lda #0                      ; nel titolo dopo, INSERT COIN
    sta opt_free
    jsr start_game
    .if ::OVERTEST = 1
    lda #11
    sta score
    .elseif ::OVERTEST = 2
    lda #11
    sta score+4
    .elseif ::OVERTEST = 3 .or ::OVERTEST = 5
    lda #11
    sta score
    lda #3
    sta score+4
    .if ::OVERTEST = 5
    lda #CG_DUEL
    sta cg_active
    lda #2
    sta ch_wins
    sta ch_level
    lda #0
    sta ch_side
    .endif
    .else
    lda #11
    sta score+4
    .endif
    jsr draw_scores
    lda #ST_PLAY
    sta state
    lda #1
    sta over_next
    rts
.endproc
.segment "CODE"
.elseif .defined(CONTTEST)
; Build per le schermate del continue (-Define CONTTEST): CHALLENGE, livello 3 perso, subito il
; conto alla rovescia (poi, se scade, il GAME OVER). Tra le routine dell'avvio.
.segment "BOOTCODE"
.proc conttest_setup
    lda #OPT_CHALLENGE
    sta opt_players
    lda #2
    sta opt_mode
    lda #0
    sta opt_free
    sta ch_side
    lda #CG_LADDER
    sta cg_active
    lda #2
    sta ch_level
    jmp enter_cont
.endproc
.segment "CODE"
.elseif .defined(MENUTEST)
; Build per le schermate del menu (-Define MENUTEST=n): subito il menu, con OPPONENT a n (con
; UNLOCKTEST si vede). Tra le routine dell'avvio.
.segment "BOOTCODE"
.proc menutest_setup
    lda #::MENUTEST
    sta opt_opp
    jmp enter_menu
.endproc
.segment "CODE"
.elseif .defined(AUTOSTART)
; Build per le schermate (-Define AUTOSTART): subito una partita EVO contro la CPU; con AUTONEXT in
; NEXT, dalle scelte (con SMTEST due CPU, SMFULL: barre piene); con AUTOCHALLENGE in CHALLENGE,
; dalle scelte, e con anche TRAINTEST=n l'allenamento contro l'avversario del livello n. Tra le
; routine dell'avvio.
.segment "BOOTCODE"
.proc autostart_setup
    lda #3
    sta opt_players
    lda #1
.ifdef AUTONEXT
    lda #2
.endif
    sta opt_mode
.ifdef AUTOCHALLENGE
    lda #2
    sta opt_mode
    lda #OPT_CHALLENGE
    sta opt_players
.ifdef TRAINTEST
    lda #::TRAINTEST
    sta opt_opp
.endif
.endif
    jmp start_game
.endproc
.segment "CODE"
.elseif .defined(WARNTEST)
; Build per le schermate di OMEGA (-Define WARNTEST): CHALLENGE, subito l'allarme dopo il GUARDIAN
; (poi la presentazione di OMEGA e la partita; con SMTEST a sinistra la CPU). Tra le routine
; dell'avvio.
.segment "BOOTCODE"
.proc warntest_setup
    lda #OPT_CHALLENGE
    sta opt_players
    lda #2
    sta opt_mode
    sta opt_level               ; HARD
    lda #0
    sta ch_side
    lda #CG_LADDER
    sta cg_active
    sta ch_clean
    lda #CH_LEVELS - 1
    sta ch_level
    jmp enter_warning
.endproc
.segment "CODE"
.elseif .defined(OMCLEARTEST)
; Build per le schermate di OMEGA battuto (-Define OMCLEARTEST): CHALLENGE, OMEGA appena battuto 7
; a 0 (i premi, poi il finale speciale). Tra le routine dell'avvio.
.segment "BOOTCODE"
.proc omcleartest_setup
    lda #OPT_CHALLENGE
    sta opt_players
    lda #2
    sta opt_mode
    lda #0
    sta ch_side
    sta score+4
    sta score+1
    sta score+5
    lda #CG_LADDER
    sta cg_active
    lda #CH_OMEGA
    sta ch_level
    lda #7
    sta score
    jmp enter_clear
.endproc
.segment "CODE"
.elseif .defined(JUKETEST)
; Build per le schermate del jukebox (-Define JUKETEST): subito il jukebox. Tra le routine
; dell'avvio.
.segment "BOOTCODE"
.proc juketest_setup
    jmp enter_jukebox
.endproc
.segment "CODE"
.elseif .defined(INTROTEST)
; Build per le schermate delle presentazioni (-Define INTROTEST=n): CHALLENGE, subito la
; presentazione del livello n (1-7, 8 OMEGA); con anche CHALTEST la schermata del nuovo sfidante (solo per
; vederla: quello che segue non è il flusso vero, che parte da una presentazione). Tra le routine
; dell'avvio.
.segment "BOOTCODE"
.proc introtest_setup
    lda #OPT_CHALLENGE
    sta opt_players
    lda #2
    sta opt_mode
    lda #0
    sta ch_side
    lda #CG_LADDER
    sta cg_active
    lda #::INTROTEST - 1
    sta ch_level
.ifdef VOLTEST
    lda #::VOLTEST              ; (con VOLTEST=n: il VOLUME del menu al passo n, 0-10)
    sta opt_volume
    jsr sid_volume
.endif
.ifdef CHALTEST
    jmp enter_challenger        ; (con CHALTEST: subito HERE COMES A NEW CHALLENGER!)
.else
    jmp enter_intro
.endif
.endproc
.segment "CODE"
.endif

.segment "BOOTCODE"           ; solo all'avvio (unpack.s), libera spazio in MAIN
.proc play_init
    lda #1
    sta opt_level
    sta opt_free
    sta opt_asound
    sta opt_border
    sta opt_laser               ; campo al laser acceso, come su PC e MiSTer
.ifdef BACKDROPS
    sta opt_bg                  ; sfondi animati accesi (bg.s)
.endif
    sta cfg_super               ; mosse speciali sempre accese (NEXT e CHALLENGE)
    lda #2                      ; all'accensione NEXT in CHALLENGE, come su PC e MiSTer
    sta opt_mode
    lda #OPT_CHALLENGE
    sta opt_players
    lda #0
    sta ctl_paddle
    sta credits
    sta screen_clear
    rts
.endproc
.proc play_boot
    jsr play_init
.if .defined(ENDTEST)
    jsr endtest_voice           ; build per le schermate del finale (sopra)
.elseif .defined(OVERTEST)
    jsr overtest_setup          ; build per le schermate del GAME OVER (sopra)
.elseif .defined(CONTTEST)
    jsr conttest_setup          ; build per le schermate del continue (sopra)
.elseif .defined(MENUTEST)
    jsr menutest_setup          ; build per le schermate del menu (sopra)
.elseif .defined(WARNTEST)
    jsr warntest_setup          ; build per le schermate di OMEGA (sopra)
.elseif .defined(OMCLEARTEST)
    jsr omcleartest_setup       ; build per le schermate di OMEGA battuto (sopra)
.elseif .defined(JUKETEST)
    jsr juketest_setup          ; build per le schermate del jukebox (sopra)
.elseif .defined(INTROTEST)
    jsr introtest_setup         ; build per le schermate delle presentazioni (sopra)
.elseif .defined(AUTOSTART)
    jsr autostart_setup         ; build per le schermate: subito una partita (sopra)
.else
    jsr boot_enter
    lda #ST_BOOT
    sta state
    jsr attract_song
.endif
    rts
.endproc
.segment "CODE"

.proc play_main
loop:
    lda frame_flag
    beq loop
    lda #0
    sta frame_flag
bg_p_frame:                     ; (con lo sfondo jsr bg_run, bgeng.s)
    jsr frame
.ifdef FRAMETEST
    jsr ft_check
.endif
    jmp loop
.endproc

.ifdef FRAMETEST
; Prova per VICE (-Define FRAMETEST), dopo ogni frame: un frame finito dopo l'interrupt del frame
; dopo è oltre il suo tempo; quanti (una cifra, al più 9) nella cella in basso a destra, rossa;
; ft_over e lo stato del primo (ft_state) li legge il monitor di VICE (mon.py). Nella
; pagina dello stack (FTCODE, dopo STKCODE: nel .prg in INIT, copiato da title_unpack), perché nel
; programma non c'è più posto (sull'NTSC).
.segment "FTCODE"
.proc ft_check
    lda ft_n                    ; (i primi giri no: con AUTOSTART il primo frame parte tardi,
    cmp #5                      ; dopo start_game)
    bcs :+
    inc ft_n
    jcc ft_show
:   lda frame_flag
    jeq ft_show
.ifdef NTSC
    ; NTSC: in partita un frame finito al più FT_SPILL righe dopo l'interrupt è lo sforamento
    ; ammesso dopo un tick pesantissimo (ripreso dal frame dopo); due interrupt, un frame perso
    cmp #2
    bcs ft_count
    lda state
    cmp #ST_PLAY
    bne ft_count
    lda $d011
    jmi ft_show                 ; righe 256-262
    lda $d012
    cmp #RASTER_LINE
    jcs ft_show                 ; righe 250-255
    adc #TV_LINES - RASTER_LINE ; (C = 0) righe dall'interrupt
    cmp #FT_SPILL + 1
    jcc ft_show
ft_count:
.endif
    lda state                   ; (l'entrata nella presentazione carica il file voce, a schermo
    cmp #ST_PICK                ; fermo: è un caricamento, non conta, né i due giri dopo, che
    bne ft_intro                ; partono a metà frame; il file del primo livello prima
    lda cg_active               ; dell'allenamento, ch_start, viene due frame prima di quella
    cmp #CG_TRAIN               ; copia: i quattro giri dopo)
    bne ft_intro
    lda #1
    bne ft_skip
ft_intro:
    lda state
    cmp #ST_ENDING              ; (l'entrata nel finale copia il suo codice dalla cartuccia)
    beq ft_entry
    cmp #ST_INTRO
    bne ft_real
    lda in_vs                   ; (anche le ricariche dei file voce alla fine dello schermo VS, a
    cmp #1                      ; schermo spento, kv_reload: caricamenti)
    bne ft_entry
    lda kv_step
    cmp #KV_RELOAD + 1
    bcs ft_load
ft_entry:
    lda state
    cmp ft_prev
    beq ft_real
ft_load:
    lda #3
ft_skip:
    sta ft_n
    bne :+
ft_real:
    lda ft_over
    bne ft_inc
ft_first:
    lda state                   ; (lo stato del primo, per il monitor)
    sta ft_state
ft_inc:
    lda ft_over
    cmp #9
    bcs :+
    inc ft_over
ft_show:
:   ldx ft_over
    lda font_map + '0' - 32,x
    sta SCREEN + 999
    lda #COL_RED
    sta $d800 + 999
    lda state
    sta ft_prev
.ifdef FRAMESTOP
    lda ft_over                 ; (fermo al primo: la schermata mostra quel frame)
    beq :+
    sei
    lda #COL_RED                ; (bordo rosso: fermo)
    sta $d020
    jmp *
:
.endif
    rts
.ifdef NTSC
; righe dopo l'interrupt ammesse in partita: nessuna, o FT_LINES=n
.ifndef FT_LINES
FT_SPILL = 0
.else
FT_SPILL = FT_LINES
.endif
.endif
ft_over: .byte 0
ft_n:    .byte 0
ft_prev: .byte 0
ft_state: .byte 0
.endproc
.segment "CODE"
.endif

; Esegue la scena corrente (ognuna torna con rts).
.proc run_scene
    lda state
    asl a
    tax
    lda scenes+1,x
    pha
    lda scenes,x
    pha
    rts                         ; salta alla scena (indirizzo - 1 nella tabella)
.endproc

scenes:
    .word boot_scene - 1, prep_scene - 1, story_scene - 1, title_scene - 1, go_title - 1
    .word menu_scene - 1, count_scene - 1, play_scene - 1, ov_scene - 1, pick_scene - 1
    .word intro_scene - 1, cl_scene - 1, cl_scene - 1, initials_scene - 1, scores_scene - 1
    .word challenger_scene - 1, end_scene - 1, warn_scene - 1, jb_scene - 1, enter_menu - 1

; Un frame: registri ombra nel VIC (vblank), comandi, musica, scena, poi sprite e riserve. Il banco
; di prova (paddws-c64 frames) lo chiama per misurare i cicli di un frame intero. Prosegue in
; scene_done.
.ifdef NTSC
; righe dall'interrupt oltre le quali il frame è partito in ritardo (tv_lateness, all'inizio del
; frame: senza ritardo parte alla riga dell'interrupt)
EARLY_LATE = 300 / TV_LCYC
.endif
.proc frame
.ifdef NTSC
    jsr tv_beat
    ; fuori dalla partita la scena va a 50 Hz, con i tempi del PAL (animazioni, durate, voci): nel
    ; frame su sei senza il passo della musica (tv_skip) niente, nemmeno i comandi (un tasto premuto
    ; ora resta per il frame dopo) e i registri ombra (le scene che scrivono il VIC dopo
    ; apply_shadows, come la sfilata in bitmap, restano come sono). In partita la logica è a 60 tick
    ; al secondo; anche il conto alla rovescia va a 60 frame al secondo (COUNT_FRAMES), così GO
    ; resta al via (voice.s)
    bit tv_skip
    bpl :+
    lda state
    cmp #ST_PLAY
    beq :+
    cmp #ST_COUNT
    beq :+
    rts
:   jsr tv_lateness
.endif
    jsr apply_shadows
    jsr read_input
    ; la musica a un'ora fissa del raster, subito dopo i registri, in ogni scena: un passo per
    ; frame, mai rimandato né perso (a fine frame, nei frame pesanti, slittava)
    jsr frame_music
.ifdef BACKDROPS
bg_p_copy:                      ; (con lo sfondo jsr bg_rcopy, bgeng.s: i registri ombra appena
    bit bg_p_copy               ; scritti nel VIC, che le fasce rimettono agli sprite del gioco)
.endif
.ifdef NTSC
    ; i lavori rimasti dal frame prima, solo se questo frame parte in orario: dopo uno sforamento
    ; (il frame prima finito dopo l'interrupt) un altro tick pesante più il lavoro rimasto
    ; allungherebbe il ritardo; aspettano il frame dopo
    bit tv_late
    bmi :+
    jsr warp_early              ; NEXT: il salto del TELEPORT rimasto da disegnare
    jsr om_early                ; contro OMEGA: il nome della forma nuova
:
.else
    jsr warp_early              ; NEXT: il salto del TELEPORT rimasto da disegnare
.endif
    ; tabelle dei quadrati da rifare, fuori dalle scene in bitmap
    lda math_ready
    bne skip
    lda ch_phase                ; non mentre una schermata si prepara
    bne skip
    lda state
    beq step
    cmp #ST_INTRO               ; nella presentazione solo dopo il via (prima l'entrata, e lo
    bne :+                      ; sfidante che arriva costa già quasi tutto il frame)
    lda ch_go
    bne step
    beq skip
:   cmp #ST_TITLE + 1
    bcc skip
step:
    jsr math_step
skip:
.ifdef NTSC
    bit tv_late                 ; partito in ritardo: i colpi restano dove sono per un frame
    bmi :+
    ; su NTSC in partita, dopo un passo pesante della musica o warp_early, i colpi aspettano un
    ; frame (tv_late = $80 così anche LaserCheck sa che next_shots è stato rimandato); fuori dalla
    ; partita next_shots gira sempre per rimettere i glifi 2x prima del GAME OVER
    lda state
    cmp #ST_PLAY
    bne @shots_go
    lda #(TV_BUDGET - (13600)) / TV_LCYC
    jsr frame_after
    bcc @shots_go
    ror tv_late                 ; (C = 1 -> bit 7 = 1)
    bmi :+
@shots_go:
.endif
    jsr next_shots              ; NEXT: colpi del BLASTER (caratteri), anche loro nel vblank
.ifdef NTSC
:
.endif
    jsr run_scene
.endproc                        ; (prosegue in scene_done)

; Dopo ogni scena: sprite e riserve di NEXT dallo stato della partita. Segue frame senza salto.
; Si rifanno sempre, anche dopo un tick pesantissimo: se il frame finisce dopo l'interrupt, quello
; dopo parte subito e copia i registri nel VIC ancora nel bordo in alto (la prima riga visibile è
; a circa 7.000 cicli dall'interrupt), poi recupera. Restano quelli del frame prima solo se
; l'interrupt è già passato da più di KEEP_OVER righe (frame_flag: il tick da solo ha superato il
; frame di oltre 1.600 cicli), o due volte.
KEEP_SPRITES_COUNT = (TV_FRAME - 4300) / TV_LINE   ; conto alla rovescia: sprite e riserve (circa 4.000 cicli) entro il frame
KEEP_OVER = 1600 / TV_LINE      ; righe dopo l'interrupt entro cui sprite e riserve si rifanno ancora
.ifdef NTSC
.assert KEEP_OVER > TV_LINES - RASTER_LINE, error, "KEEP_OVER: sull'NTSC oltre la riga 262"
.else
.assert KEEP_OVER > 6 .and KEEP_OVER < TV_LINES - RASTER_LINE, error, "KEEP_OVER: sul PAL tra le righe 256 e 311"
.endif
.proc scene_done
    lda state
    cmp #ST_COUNT
    bcc other
    cmp #ST_OVER + 1
    bcs other
    cmp #ST_OVER                ; GAME OVER: sprite e riserve li tiene il suo codice (ov_scene),
    beq tail                    ; che sta dove ci sono le mosse speciali (sm_hud)
    lda frame_flag
    beq on_time
    cmp #2                      ; l'interrupt è già passato: da poco?
    bcs hud
    lda $d011
    bmi high
    lda $d012
    cmp #RASTER_LINE
    bcs sprites                 ; righe 250-255
.ifdef NTSC
    cmp #KEEP_OVER - (TV_LINES - RASTER_LINE)   ; righe 0-249: 13 e più dall'interrupt
    bcc sprites
    bcs hud                     ; (sempre)
.else
    bcc hud                     ; righe 0-249: 62 e più dall'interrupt (sempre)
.endif
high:
.ifdef NTSC
    bmi sprites                 ; righe 256-262: al più 12 dall'interrupt (sempre)
.else
    lda $d012                   ; righe 256-311: 6 e più dall'interrupt
    cmp #KEEP_OVER - 6
    bcc sprites
    bcs hud                     ; (sempre)
.endif
on_time:
    ; il primo frame del conto alla rovescia prepara la partita e ridisegna il campo: se è già
    ; avanti, sprite e riserve dal frame dopo (sull'NTSC non ci starebbero)
    lda state
    cmp #ST_COUNT
    bne :+
    lda #KEEP_SPRITES_COUNT
    jsr frame_after
    bcs tail
:
sprites:
    jsr compute_sprites
hud:
    jsr next_hud
    lda state                   ; OMEGA: lampo, musica e rete (omega.s), dopo gli sprite
    cmp #ST_PLAY
    bne tail
    jsr om_tick
.ifdef BACKDROPS
bg_lcall:
    jsr bg_load                 ; sfondi (bg.s): l'avvio dopo GO (bit senza lo sfondo, begin_match)
.endif
tail:
    jmp trail_end               ; NEXT: la coda della palla, se il frame ha ancora tempo
other:
    lda #0                      ; fuori dalla partita il bordo dello sfondo
    sta sh_brd
    lda state
    cmp #ST_PICK                ; scelta della racchetta: anteprime
    bne :+
    jmp pick_preview
:
.ifndef ROTATED
    cmp #ST_COUNT               ; titolo e menu: gli sprite che la partita NEXT ha coperto con le
    bcs :+                      ; immagini delle racchette, una pagina per frame (video.s)
    jmp under_restore
:
.endif
    rts
.endproc

; La musica del frame, chiamata da frame subito dopo i registri del VIC e i comandi: prima gli
; effetti sonori del tick prima (fx_pend; subito dopo sid_tick fa il loro secondo passo), poi nel conto
; alla rovescia, in partita e nel GAME OVER il tempo della canzone (sullo stato del tick prima),
; un passo, il bordo e il passo in più del match point; nelle altre scene il tempo di sempre e un
; passo. sid_tick più pesante: circa 2.100 cicli con i temi, 2.600 con le sezioni di OMEGA, 2.930
; al primo frame del titolo, 3.660 con la canzone dell'easter egg letta dalla cartuccia.
.proc frame_music
    lda fx_pend                 ; effetti del tick prima, insieme all'immagine che li mostra
    beq :+
    ldx #0
    stx fx_pend
    jsr sid_fx
:   lda state
    cmp #ST_COUNT
    bcc other
    cmp #ST_OVER + 1
    bcs other
    jsr match_tempo
    jsr sid_tick
    jsr border_game
    jmp sid_more
other:
    lda #0
    jsr sid_tempo
    jmp sid_tick
.endproc

.ifdef NTSC
; NTSC: un frame su sei senza il passo del player del SID (tv_skip con il bit 7), così canzoni ed
; effetti restano a 50 passi al secondo come sul PAL.
.segment "BSS"
tv_six:  .res 1
tv_skip: .res 1
tv_late: .res 1                 ; bit 7: il frame è partito in ritardo (tv_lateness)
.segment "CODE"

; tv_late = $80 se il frame parte almeno EARLY_LATE righe dopo l'interrupt (riga RASTER_LINE),
; contando anche le righe RASTER_LINE-262, che frame_after prende tutte per "appena dopo
; l'interrupt": è il ritardo lasciato dallo sforamento del frame prima. Allora il lavoro che può
; aspettare (colpi del BLASTER, salto del TELEPORT, nome della forma di OMEGA) aspetta il frame
; dopo, che di solito parte in orario.
.proc tv_lateness
    lda frame_flag              ; di nuovo l'interrupt: tardi
    bne late
    lda $d011
    bmi high                    ; righe 256-262
    lda $d012
    cmp #RASTER_LINE
    bcc low
    sbc #RASTER_LINE            ; righe 250-255 (C = 1)
    jmp test
high:
    lda $d012
    clc
    adc #256 - RASTER_LINE
    jmp test
low:
    adc #TV_LINES - RASTER_LINE ; righe 0-249 (C = 0)
    bcs late
test:
    cmp #EARLY_LATE
    bcs late
    lda #0
    sta tv_late
    rts
late:
    lda #$80
    sta tv_late
    rts
.endproc
.proc tv_beat
    lda #0
    dec tv_six
    bpl :+
    ldx #5
    stx tv_six
    lda #$80
:   sta tv_skip
    rts
.endproc
.endif

; Tempo della musica in partita, come Game::tempo del gioco Rust: match point (bit 0) in due, con
; uno dei giocatori a un punto dalla vittoria, fino alla fine della partita; bullet time (bit 7)
; con il BULLET scattato (anche nella rampa).
.proc match_tempo
    lda m_players
    cmp #2
    bne slow
    ldx win_points
    dex
    stx m_t
    lda score
    cmp m_t
    bcs fast
    lda score+4
    cmp m_t
fast:
    lda #0
    rol a                       ; C: a un punto dalla vittoria
    .byte $2c                   ; (bit: salta il lda)
slow:
    lda #0
    ldx m_next
    beq :+
    ldx nx_btimer
    beq :+
    ora #$80
:   jmp sid_tempo
.endproc

; Bordo della partita (sh_brd; apply_shadows lo usa con lo sfondo nero, quindi il lampo del punto
; resta bianco): con BORDER GRAY grigio scuro, così si vedono i limiti del campo; in partita giallo
; con il SUPER o una mossa speciale MAX in volo, grigio pulsante nel bullet time, rosso lento al
; match point (gli ultimi due dal tempo della musica, match_tempo). Con BLACK il bordo di sempre.
.proc border_game
    lda #0
    ldx opt_border
    beq set
    lda state
    cmp #ST_OVER                ; GAME OVER: il bordo lo tiene il suo codice (ov_enter, chiusura)
    beq done
    cmp #ST_PLAY
    bne base
    lda m_next
    beq tempo
    lda nx_super                ; SUPER in volo
    bne yellow
    lda sm_fl                   ; mossa speciale di livello 2 in volo
    and #4
    bne yellow
tempo:
    lda frame_count
    bit sid_slow                ; bullet time
    bmi bullet
    ldx sid_fast                ; match point: rosso per 32 frame ogni 64
    beq base
    and #$20
    beq base
    lda #COL_RED                 ; (con l'easter egg giallo e rosso si scambiano)
    bne set
bullet:
    lsr a                       ; grigio scuro, medio, chiaro, medio: 8 frame ciascuno
    lsr a
    lsr a
    and #3
    tax
    lda bullet_grays,x
    bne set
yellow:
    lda #COL_YELLOW
    bne set
base:
    lda #COL_DGRAY
set:
    sta sh_brd
done:
    rts
.endproc

bullet_grays: .byte COL_DGRAY, COL_MGRAY, COL_GRAY, COL_MGRAY

; ------------------------------------------------------------------------------------ attract

; Musica del titolo nell'attract, se i suoni dell'attract sono accesi.
.proc attract_song
    lda #0
    ldx opt_asound
    beq :+
    lda #SID_SONG_TITLE
:   jmp sid_song
.endproc

; Gettone (tasto 5) e Start nell'attract: C = 1 se si va al menu.
.proc coin_and_start
    lda #KEY_5
    jsr key_pressed
    bcc start
    lda opt_free
    bne start
    lda credits
    cmp #MAX_CREDITS
    bcs start
    inc credits
    lda #EV_COIN
    jsr sid_fx
start:
    jsr start_pressed
    bcc no
    lda opt_free
    bne go
    lda credits
    beq no
    dec credits
go:
    lda #EV_HIT
    jsr sid_fx
    jsr menu_later
    sec
    rts
no:
    clc
    rts
.endproc

; C = 1 se è stato premuto Start: fuoco (o pulsante del paddle), RETURN, SPAZIO o 1.
.proc start_pressed
    jsr any_fire
    bcc start_keys
    rts
.endproc

; C = 1 se è stato premuto RETURN, SPAZIO o 1.
.proc start_keys
    lda #KEY_RETURN
    jsr key_pressed
    bcs yes
    lda #KEY_SPACE
    jsr key_pressed
    bcs yes
    lda #KEY_1
    jmp key_pressed
yes:
    rts
.endproc

.segment "BOOTCODE"           ; solo all'avvio, finché ST_BOOT non passa al titolo o al menu
.proc boot_scene
    jsr coin_and_start
    bcs done
    jsr boot_frame
    bcc done
    jsr go_title
done:
    rts
.endproc
.segment "CODE"

; Titolo: dall'auto-test, e anche dopo la classifica, il GAME OVER e il menu. Prima si prepara a
; schermo spento (strisce, logo), poi il titolo con la pallina (e NEXT, in NEXT).
.proc go_title
.ifdef BACKDROPS
    jsr bg_title                ; il titolo sotto l'I/O, se lo sfondo l'ha coperto (bg.s): può
    bcc :+                      ; volerci qualche frame (ST_GOTITLE)
    rts
:
.endif
    jsr title_prep_enter
    lda #ST_PREP
    sta state
    jmp attract_song
.endproc

.proc prep_scene
    jsr coin_and_start
    bcs done
    jsr title_prep_frame
    bcc done
    jsr title_enter
    lda #ST_TITLE
    sta state
done:
    rts
.endproc

.proc title_scene
    jsr coin_and_start
    bcs done
    jsr title_frame
    bcc done
    ; dopo il titolo la storia (un giro sì e uno no) o la classifica di CHALLENGE (poi di nuovo il
    ; titolo), come sul MiSTer
    jmp story_or_scores
done:
    rts
.endproc

; ------------------------------------------------------------------------------------ menu

; Menu a pagine, come su PC e web: la pagina principale (modalità, giocatori o avversario,
; difficoltà, comando, Free Play, le pagine GRAPHICS e AUDIO, PLAY, JUKEBOX), poi GRAPHICS (bordo e
; campo al laser) e AUDIO (volume e suoni dell'attract), con BACK. menu_sel è la riga della pagina
; menu_page, row_item la sua voce (MI_*).
MI_GAME     = 0
MI_PLAYERS  = 1
MI_LEVEL    = 2
MI_CONTROL  = 3
MI_FREE     = 4
MI_GRAPHICS = 5                 ; apre la pagina GRAPHICS
MI_AUDIO    = 6                 ; apre la pagina AUDIO
MI_PLAY     = 7
MI_JUKE     = 8                 ; JUKEBOX (jukebox.s), dopo PLAY, solo se sbloccato (hi_juke)
MI_BORDER   = 9                 ; bordo in partita (opt_border, border_game)
MI_LASER    = 10                ; campo al laser (opt_laser)
MI_VOLUME   = 11                ; volume del SID (opt_volume, sid_volume)
MI_ASOUND   = 12
MI_BACK     = 13                ; di nuovo la pagina principale
.ifdef BACKDROPS
MI_BG       = 14                ; sfondi animati (opt_bg, bg.s), in GRAPHICS dopo il laser
MI_COUNT    = 15
.else
MI_COUNT    = 14
.endif
MENU_ITEMS  = 8                 ; voci della pagina principale (9 con il JUKEBOX sbloccato: menu_n)
SUB_ITEMS   = 3                 ; voci di GRAPHICS e AUDIO (campo orizzontale: GRAPHICS ne ha 4)
MENU_ROW0   = 4                 ; prima voce, una ogni 2 righe (fino alla 20)
MENU_COL    = 8
MENU_VCOL   = 25
.assert MI_AUDIO = MI_GRAPHICS + 1, error, "menu: GRAPHICS e AUDIO in fila (pagine 1 e 2)"

; Il menu sta nella cartuccia: il codice (segmento MENUCODE, nel .prg da MENU_IMG) gira a MENU_RUN,
; nel secondo schermo: nel menu (a caratteri) non serve, l'attract ci rifà i colori della bitmap, la
; scelta di NEXT e la presentazione di CHALLENGE ci ricopiano le mosse speciali. enter_menu lo copia
; tutto (4 pagine, circa 15.000 cicli: il frame che apre il menu è già lungo, con il disegno) e ci
; salta; una voce di CHALLENGE (READY?, GO!) prima si ferma, perché la copia accende le ROM. I testi
; e le tabelle (segmento MENUDATA, banco M2_BANK) li copia menu_enter all'inizio della bitmap ($E000,
; M2_RUN): nel menu non si vede, e chi la usa dopo (titolo, scelta di NEXT, partita) la rifà.
MENU_RUN  = SCREEN2
MENU_IMG  = $EA00
MENU_BANK = PRG_BANK + (MENU_IMG - $0800) / $4000
MENU_SRC  = $80 + ((MENU_IMG - $0800) .mod $4000) / 256
M2_RUN    = $E000
.import __MENUCODE_LOAD__, __MENUCODE_RUN__, __MENUCODE_SIZE__, __MENUDATA_RUN__, __MENUDATA_SIZE__
.assert __MENUCODE_LOAD__ = MENU_IMG .and __MENUCODE_RUN__ = MENU_RUN .and __MENUCODE_SIZE__ <= $400, lderror, "menu fuori posto o oltre il secondo schermo"
.assert __MENUDATA_RUN__ = M2_RUN .and __MENUDATA_SIZE__ <= $400, lderror, "testi del menu fuori posto o oltre 4 pagine"
.assert (MENU_IMG + $0400 - $0800 - 1) / $4000 = (MENU_IMG - $0800) / $4000, error, "menu su due banchi"
; Verso il menu da una scena (gettone e Start nell'attract, RUN/STOP nel JUKEBOX e nella scelta di
; NEXT). Dalla bitmap (MODE_BITMAP, MODE_HOWTO) prima un frame a schermo spento: le copie di
; enter_menu vanno sui colori ($C400) e sulla bitmap ($E000) ancora a schermo. Il frame dopo
; enter_menu (ST_MENUGO), con MODE_OFF già nel VIC (apply_shadows).
.proc menu_later
    lda sh_mode
    lsr a
    bcc enter_menu
    lda #MODE_OFF
    sta sh_mode
    lda #ST_MENUGO
    sta state
    rts
.endproc

.proc enter_menu
    bit $fffb                   ; il vettore dell'NMI nel player: una voce, da fermare
    bpl :+
    jsr VOICE_HUSH
:
.ifdef ROTATED
    lda #$7f                    ; (campo girato: un NMI del CIA2 ancora acceso arriverebbe in
    sta $dd0d                   ; ef_copy con il KERNAL acceso, cioè al suo gestore: il banco lo
    lda $dd0d                   ; vede nella prova ui NTSC, anche in HEAD)
.endif
    lda #MENU_SRC
    sta ef_src+2
    lda #MENU_BANK
    ldx #4
    ldy #>MENU_RUN
    jsr ef_copy
    jmp menu_enter
.endproc

.segment "MENUCODE"
.proc menu_enter
    lda #$80                    ; testi e tabelle dalla cartuccia
    sta ef_src+2
    lda #M2_BANK
    ldx #<((__MENUDATA_SIZE__ + 255) / 256)
    ldy #>M2_RUN
    jsr ef_copy
    lda #ST_MENU
    sta state
    lda #0
    sta sh_enable
    sta sh_bg
    sta menu_page
    lda #MODE_TEXT
    sta sh_mode
    jsr attract_song            ; anche nel menu la musica segue ATTRACT SOUND
    lda #MI_PLAY
    sta menu_sel
    lda #COL_WHITE
    jsr color_text
.endproc                        ; (prosegue in page_enter)

; La pagina menu_page da capo: titolo, comandi e voci.
.proc page_enter
    jsr clear_screen
    ldx menu_page
    lda title_lo,x
    sta ptr2
    lda title_hi,x
    sta ptr2+1
    lda title_col,x
    tax
    ldy #2
    jsr print_str
    jsr print_at
    .byte 7, 24, "RUN/STOP: BACK   FIRE: OK", 0
.endproc                        ; (prosegue in draw_menu)

; Voci della pagina con i valori; la selezionata in bianco, le altre in grigio. Con il JUKEBOX
; sbloccato una voce in più nella pagina principale (menu_n).
.proc draw_menu
.ifdef BACKDROPS
    ldy menu_page               ; voci della pagina
    ldx page_n,y
    tya
    bne :+
.else
    ldx #SUB_ITEMS
    lda menu_page
    bne :+
    ldx #MENU_ITEMS
.endif
    lda hi_juke
    bne :+
    inx
:   stx menu_n
    ldx #0
item:
    stx menu_i
    txa
    asl a
    adc #MENU_ROW0
    sta v_row
    ; colore della riga
    tay
    lda row_lo,y
    sta ptr
    lda row_hi,y
    clc
    adc #>($d800 - SCREEN)
    sta ptr+1
    lda #COL_GRAY
    ldx menu_i
    cpx menu_sel
    bne :+
    lda #COL_WHITE
:   ldy #39
:   sta (ptr),y
    dey
    bpl :-
    ; nome della voce
    lda menu_i
    jsr row_item
    pha
    jsr item_name               ; ptr2
    ldx #MENU_COL
    ldy v_row
    jsr print_str
    ; valore
    pla
    jsr item_value              ; ptr2
    lda ptr2+1
    beq :+
    ldx #MENU_VCOL
    ldy v_row
    jsr print_str
:   ldx menu_i
    inx
    cpx menu_n
    bne item
    rts
.endproc

; A = voce (MI_*) della riga A della pagina. Y cambia.
.proc row_item
    ldy menu_page
    beq done
    clc
    adc page_base - 1,y
    tay
    lda sub_items,y
done:
    rts
.endproc

; A = voce della riga selezionata.
.proc cur_item
    lda menu_sel
    jmp row_item
.endproc

; ptr2 = valore della voce A (0 = nessuno)
.proc item_value
    asl a
    tax
    lda value_fn+1,x
    pha
    lda value_fn,x
    pha
    rts
.endproc

.proc v_game
    lda opt_mode
    ldx #<game_names
    ldy #>game_names
    jmp pick_name
.endproc
.proc v_level
    lda opt_level
    ldx #<level_names
    ldy #>level_names
    jmp pick_name
.endproc
.proc v_control
    lda ctl_paddle
    ldx #<control_names
    ldy #>control_names
    jmp pick_name
.endproc
.proc v_free
    lda opt_free
    jmp on_off
.endproc
.proc v_asound
    lda opt_asound
    jmp on_off
.endproc
.ifdef BACKDROPS
.proc v_bg
    lda opt_bg
    jmp on_off
.endproc
.endif
.proc v_laser
    lda opt_laser
.endproc                        ; (prosegue in on_off)
.proc on_off
    ldx #<on_off_names
    ldy #>on_off_names
    jmp pick_name
.endproc
; il passo del volume in percento in vol_text ("0%", "10%"... "100%", con gli spazi fino a 4)
.proc v_volume
    ldy #0
    ldx opt_volume
    cpx #VOLUME_STEPS - 1
    bcc tens
    lda #'1'                    ; 100%
    sta vol_text
    lda #'0'
    sta vol_text+1
    ldy #2
    bne zero
tens:
    txa
    beq zero                    ; 0%
    ora #'0'
    sta vol_text
    iny
zero:
    lda #'0'
    sta vol_text,y
    lda #'%'
    sta vol_text+1,y
    iny
    iny
    lda #' '
pad:
    cpy #4
    bcs done
    sta vol_text,y
    iny
    bne pad
done:
    lda #<vol_text
    sta ptr2
    lda #>vol_text
    sta ptr2+1
    rts
.endproc
.proc v_border
    lda opt_border
    ldx #<border_names
    ldy #>border_names
    jmp pick_name
.endproc
.proc v_none
    lda #0
    sta ptr2+1
    rts
.endproc

; ptr2 = nome A della tabella di parole X:Y
.proc pick_name
    stx ptr
    sty ptr+1
    asl a
    tay
    lda (ptr),y
    sta ptr2
    iny
    lda (ptr),y
    sta ptr2+1
    rts
.endproc

; Menu: su e giù scelgono la voce, sinistra e destra (o fuoco) cambiano il valore; fuoco su PLAY
; inizia la partita, su GRAPHICS e AUDIO apre la pagina, su BACK torna alla principale; RUN/STOP
; torna alla principale dalle altre pagine, all'attract dalla principale. Joystick sulle due porte,
; cursori e RETURN.
.proc menu_scene
    lda #0                      ; JUKEBOX scelto un frame fa (juke, sotto): ora, a schermo spento
mn_juke = * - 1                 ; (la copia va a $C000, lo schermo del menu; MENUCODE si ricopia
    beq :+                      ; a ogni entrata nel menu, quindi riparte da 0)
    jmp enter_jukebox
:   lda #KEY_STOP
    jsr key_pressed
    bcc :+
    lda menu_page
    jne back
    jmp go_title
:   lda joy_edge
    ora joy_edge+1
    ora fire_edge               ; anche i pulsanti dei paddle
    ora fire_edge+1
    sta at_tmp
    lda #KEY_CRSR_UD
    jsr key_pressed
    bcc :+
    lda at_tmp
    ora #JOY_DOWN
    sta at_tmp
:   lda #KEY_CRSR_LR
    jsr key_pressed
    bcc :+
    lda at_tmp
    ora #JOY_RIGHT
    sta at_tmp
:   lda #KEY_RETURN
    jsr key_pressed
    bcc :+
    lda at_tmp
    ora #JOY_FIRE
    sta at_tmp
:   lda #KEY_SPACE
    jsr key_pressed
    bcc :+
    lda at_tmp
    ora #JOY_FIRE
    sta at_tmp
:   ; su e giù, in giro; la riga di PLAYERS vuota (NEXT senza allenamento) si salta
    ldy #$ff
    lda at_tmp
    and #JOY_UP
    bne move
    ldy #1
    lda at_tmp
    and #JOY_DOWN
    beq fire
move:
    tya
    clc
    adc menu_sel
    bpl :+
    lda menu_n
    sbc #0                      ; (C = 0) menu_n - 1
:   cmp menu_n
    bcc :+
    lda #0
:   sta menu_sel
    ldx menu_page
    bne redraw
    cmp #MI_PLAYERS
    bne redraw
    jsr pl_row                  ; (Y resta)
    cmp #PL_BLANK
    beq move
    bne redraw
fire:
    ; fuoco: PLAY parte, JUKEBOX, le pagine, BACK; le altre voci cambiano valore
    lda at_tmp
    and #JOY_FIRE
    beq :+
    jsr cur_item
    cmp #MI_PLAY
    beq play
    cmp #MI_JUKE
    beq juke
    cmp #MI_BACK
    beq back
    cmp #MI_GRAPHICS
    bcc next_value
    cmp #MI_AUDIO + 1
    bcs next_value
    ; GRAPHICS o AUDIO: la pagina 1 o 2, dalla prima voce
    sbc #MI_GRAPHICS - 2        ; (C = 0: meno MI_GRAPHICS - 1)
    sta menu_page
    lda #0
    beq page
play:
    jmp start_game
juke:
    lda #MODE_OFF               ; prima un frame a schermo spento (sopra)
    sta sh_mode
    sta mn_juke
    rts
back:
    ; la pagina principale, sulla voce della pagina da cui si torna
    lda menu_page
    clc
    adc #MI_GRAPHICS - 1
    ldx #0
    stx menu_page
page:
    sta menu_sel
    lda #EV_WALL
    jsr sid_fx
    jmp page_enter
:   lda at_tmp
    and #JOY_RIGHT
    bne next_value
    lda at_tmp
    and #JOY_LEFT
    beq done
    lda #$ff
    bne change
next_value:
    lda #1
change:
    jsr change_value
redraw:
    lda #EV_WALL
    jsr sid_fx
    jsr draw_menu
done:
    rts
.endproc

; Riga di PLAYERS del menu: PL_PLAYERS in CLASSIC ed EVO, in NEXT PL_OPPONENT con l'allenamento
; sbloccato (hi_open), se no PL_BLANK (riga vuota, il cursore la salta). Y resta.
PL_PLAYERS  = 0
PL_OPPONENT = 1
PL_BLANK    = 2
.proc pl_row
    lda #PL_PLAYERS
    ldx opt_mode
    cpx #2
    bne done
    lda #PL_OPPONENT
    ldx hi_open
    beq done
    lda #PL_BLANK
done:
    rts
.endproc

; ptr2 = nome della voce A del menu.
.proc item_name
    cmp #MI_PLAYERS
    bne :+
    jsr pl_row
    clc
    adc #MI_COUNT               ; (dopo le voci)
:   asl a
    tax
    lda item_names,x
    sta ptr2
    lda item_names+1,x
    sta ptr2+1
    rts
.endproc

; ptr2 = valore della riga di PLAYERS: i giocatori, l'avversario (LADDER o il nome della racchetta
; del livello), o niente.
.proc v_players
    jsr pl_row
    cmp #PL_PLAYERS             ; (pl_row non lascia Z da A)
    beq players
    lsr a
    bcc blank                   ; (PL_BLANK)
    lda opt_opp
    beq ladder
    tax
    lda rung_kind - 1,x
    cpx #CH_OMEGA + 1           ; OMEGA (rung_kind ha ARCADE, la sua racchetta)
    bcc :+
    lda #OMEGA_KIND
:   ldx #<kind_names
    ldy #>kind_names
    jmp pick_name
ladder:
    lda #<s_ladder
    ldx #>s_ladder
    bne set
blank:
    lda #<s_blank
    ldx #>s_blank
set:
    sta ptr2
    stx ptr2+1
    rts
players:
    lda opt_players
    sec
    sbc #1
    ldx #<player_names
    ldy #>player_names
    jmp pick_name
.endproc

; OPPONENT di A (+1 o -1): LADDER, poi gli avversari nell'ordine della scala, poi OMEGA se è
; sbloccato (hi_omega), in giro.
.proc opp_step
    ldx #CH_LEVELS              ; l'ultimo: GUARDIAN, o OMEGA
    lda hi_omega
    bne :+
    inx
:   stx m_t
    lda opt_opp
    clc
    adc at_tmp
    bpl :+
    txa
:   cmp m_t
    beq :+
    bcc :+
    lda #0
:   sta opt_opp
    rts
.endproc
.assert CH_OMEGA = CH_LEVELS, error, "OPPONENT: OMEGA dopo il GUARDIAN"

; Cambia il valore della voce selezionata di A (+1 o -1), in giro (le voci senza valore niente).
.proc change_value
    sta at_tmp
    jsr cur_item
    tax
    cpx #MI_GAME
    bne not_game
    ; CLASSIC, EVO, NEXT in giro; EVO è a due, NEXT solo la scala (o l'allenamento), come sul PC
    lda opt_mode
    clc
    adc at_tmp
    bpl mode_hi
    lda #2
mode_hi:
    cmp #3
    bcc mode_ok
    lda #0
mode_ok:
    sta opt_mode
    ; giocatori di prima che il gioco nuovo non ha: il primo valido nel verso del cambio
    jmp players_fix
not_game:
    cpx #MI_PLAYERS
    bne not_players
    lda opt_mode                ; NEXT: l'avversario (la riga c'è solo con l'allenamento sbloccato)
    cmp #2
    bne players_step
    jmp opp_step
players_step:
    lda opt_players
    clc
    adc at_tmp
    beq wrap_hi
    cmp #OPT_CHALLENGE + 1
    bcc store_p
    lda #1
    bne store_p
wrap_hi:
    lda #OPT_CHALLENGE
store_p:
    sta opt_players
players_fix:
    ; solo i giocatori del gioco scelto (players_ok, come sul PC): ONE in CLASSIC, VS CPU in
    ; CLASSIC ed EVO, in NEXT solo OPT_CHALLENGE (la riga non si vede); gli altri si saltano
    lda opt_mode
    asl a
    asl a
    adc opt_mode
    adc opt_players
    tax
    lda players_ok,x
    beq players_step
    rts
not_players:
    cpx #MI_LEVEL
    bne :+
    lda opt_level
    clc
    adc at_tmp
    and #3
    sta opt_level
    rts
:   cpx #MI_VOLUME
    bne not_volume
    ; un passo su o giù: sotto lo 0% resta 0%, dopo il 100% si torna a 0% (il fuoco fa il giro)
    lda opt_volume
    clc
    adc at_tmp
    bpl :+
    lda #0
:   cmp #VOLUME_STEPS
    bcc :+
    lda #0
:   sta opt_volume
    jmp sid_volume              ; subito, anche per la musica che suona
not_volume:
    ; le voci a due valori: si cambia il bit 0 della loro variabile
    ldy #TOGGLES - 1
:   txa
    cmp toggle_item,y
    beq toggle
    dey
    bpl :-
    rts
toggle:
    lda toggle_lo,y
    sta ptr
    lda toggle_hi,y
    sta ptr+1
    ldy #0
    lda (ptr),y
    eor #1
    sta (ptr),y
    cpx #MI_CONTROL             ; selezionando di nuovo PADDLE dal menu si riparte da zero la taratura
    bne :+
    lda ctl_paddle
    beq :++
    jmp pot_reset
:   cpx #MI_ASOUND
    bne :+
    jmp attract_song            ; la musica si ferma (o riparte) subito
:   rts
.endproc

.segment "MENUDATA"
; variabili del menu (la pagina e il testo del volume): si rifanno a ogni entrata
menu_page:  .byte 0             ; 0 principale, 1 GRAPHICS, 2 AUDIO
vol_text:   .byte "100%", 0     ; il valore di VOLUME, scritto da v_volume

; titolo della pagina (nella riga 2, centrato)
title_lo:   .byte <s_title, <s_graphics, <s_audio
title_hi:   .byte >s_title, >s_graphics, >s_audio
title_col:  .byte 18, 16, 17
s_title:    .byte "PADD", 0
; voci delle pagine GRAPHICS e AUDIO (per riga), e dove comincia ciascuna
.ifdef BACKDROPS
sub_items:  .byte MI_BORDER, MI_LASER, MI_BG, MI_BACK, MI_VOLUME, MI_ASOUND, MI_BACK
page_base:  .byte 0, SUB_ITEMS + 1
page_n:     .byte MENU_ITEMS, SUB_ITEMS + 1, SUB_ITEMS   ; voci per pagina
; voci a due valori (change_value): la voce e la sua variabile
TOGGLES = 6
toggle_item: .byte MI_CONTROL, MI_FREE, MI_ASOUND, MI_BORDER, MI_LASER, MI_BG
toggle_lo:  .byte <ctl_paddle, <opt_free, <opt_asound, <opt_border, <opt_laser, <opt_bg
toggle_hi:  .byte >ctl_paddle, >opt_free, >opt_asound, >opt_border, >opt_laser, >opt_bg
.else
sub_items:  .byte MI_BORDER, MI_LASER, MI_BACK, MI_VOLUME, MI_ASOUND, MI_BACK
page_base:  .byte 0, SUB_ITEMS
; voci a due valori (change_value): la voce e la sua variabile
TOGGLES = 5
toggle_item: .byte MI_CONTROL, MI_FREE, MI_ASOUND, MI_BORDER, MI_LASER
toggle_lo:  .byte <ctl_paddle, <opt_free, <opt_asound, <opt_border, <opt_laser
toggle_hi:  .byte >ctl_paddle, >opt_free, >opt_asound, >opt_border, >opt_laser
.endif

value_fn:   .word v_game - 1, v_players - 1, v_level - 1, v_control - 1, v_free - 1, v_none - 1
            .word v_none - 1, v_none - 1, v_none - 1, v_border - 1, v_laser - 1, v_volume - 1
            .word v_asound - 1, v_none - 1
.ifdef BACKDROPS
            .word v_bg - 1
.endif
.assert * - value_fn = 2 * MI_COUNT, error, "menu: un valore per voce"

; nomi delle voci (la riga di PLAYERS ha tre nomi: pl_row, dopo le voci)
item_names: .word s_game, 0, s_level, s_control, s_free, s_graphics, s_audio, s_play, s_jukebox
            .word s_border, s_laser, s_volume, s_asound, s_back
.ifdef BACKDROPS
            .word s_bg
.endif
            .word s_players, s_opponent, s_blank   ; riga di PLAYERS: PL_PLAYERS, PL_OPPONENT, PL_BLANK
.assert * - item_names = 2 * (MI_COUNT + 3), error, "menu: un nome per voce"
s_game:     .byte "GAME", 0
s_players:  .byte "PLAYERS ", 0
s_opponent: .byte "OPPONENT", 0
s_level:    .byte "DIFFICULTY", 0
s_control:  .byte "CONTROL", 0
s_graphics: .byte "GRAPHICS", 0
s_audio:    .byte "AUDIO", 0
s_asound:   .byte "ATTRACT SOUND", 0
s_volume:   .byte "VOLUME", 0
s_border:   .byte "BORDER", 0
s_laser:    .byte "LASER FIELD", 0
.ifdef BACKDROPS
s_bg:       .byte "BACKGROUND", 0
.endif
s_play:     .byte "PLAY", 0
s_jukebox:  .byte "JUKEBOX", 0
s_back:     .byte "BACK", 0

; valori: stessa lunghezza (8), così il valore nuovo copre il vecchio, anche dei nomi delle racchette
game_names:    .word s_classic, s_evo, s_next
control_names: .word s_joystick, s_paddle
on_off_names:  .word s_off, s_on
border_names:  .word s_black, s_gray
level_names:   .word s_easy, s_normal, s_hard, s_expert
player_names:  .word s_one, s_two, s_cpu
s_classic:  .byte "CLASSIC ", 0
s_evo:      .byte "EVO     ", 0
s_next:     .byte "NEXT    ", 0
s_joystick: .byte "JOYSTICK", 0
s_paddle:   .byte "PADDLE  ", 0
s_off:      .byte "OFF     ", 0
s_on:       .byte "ON      ", 0
s_black:    .byte "BLACK   ", 0
s_gray:     .byte "GRAY    ", 0
s_easy:     .byte "EASY    ", 0
s_normal:   .byte "NORMAL  ", 0
s_hard:     .byte "HARD    ", 0
s_expert:   .byte "EXPERT  ", 0
s_one:      .byte "ONE     ", 0
s_two:      .byte "TWO     ", 0
s_cpu:      .byte "VS CPU  ", 0
s_ladder:   .byte "LADDER  ", 0
s_blank:    .byte "        ", 0
; giocatori validi per gioco, indice opt_mode * 5 + opt_players (1 ONE, 2 TWO, 3 VS CPU, 4 CHALLENGE)
players_ok:
    .byte 0, 1, 1, 1, 0                 ; CLASSIC
    .byte 0, 0, 1, 1, 0                 ; EVO
    .byte 0, 0, 0, 0, 1                 ; NEXT: solo la scala (OPT_CHALLENGE) o l'allenamento

.segment "RODATA"
s_free:     .byte "FREE PLAY", 0   ; (anche nell'attract)
.segment "CODE"

; ------------------------------------------------------------------------------------ partita

; Seme della partita dai frame dall'accensione e dai timer dei CIA.
.proc seed_from_time
    lda frame_count
    sta cfg_seed
    lda frame_count+1
    sta cfg_seed+1
    lda $dc04
    sta cfg_seed+2
    lda $dd04
    sta cfg_seed+3
    rts
.endproc

; Schermo della partita: caratteri bianchi, campo, punteggi, racchette al loro posto (prosegue in
; game_screen_draw).
.proc game_screen
    lda #COL_WHITE
    jsr clear_text
.endproc

; Come game_screen, con lo schermo di testo già pulito e bianco.
.proc game_screen_draw
    lda #0
    sta flash
    sta paused
    sta sh_bg
    jsr draw_field
    jsr draw_scores
    jsr laser_hide              ; campo al laser: mezzeria e punteggi li accende il conto
    jsr hud_reset               ; NEXT: le riserve si disegnano al prossimo frame
    jmp slide_reset
.endproc

; PLAY dal menu: NEXT passa prima dalla scelta dei bonus e della racchetta (pick.s); le altre
; partite prendono un seme nuovo e proseguono in begin_match.
.proc start_game
    jsr math_ensure             ; tabelle dei quadrati pronte
    lda opt_level               ; CPU e velocità dalla difficoltà (CHALLENGE le cambia)
    sta bm_cpu
    sta bm_diff
    lda #POINTS_TO_WIN
    sta win_points
    lda #0
    sta cg_active
    lda #$60                    ; RTS: READY e GO solo dal file voce del primo livello di CHALLENGE
    sta VOICE_COUNT
    ldx opt_opp                 ; NEXT: il livello della scala (il primo) o dell'allenamento
    beq :+
    dex
:   stx ch_level
    lda opt_mode
    cmp #2
    bne :+
    jmp pick_enter
:   lda #0
    sta cfg_next
    jsr seed_from_time
.endproc

; La partita con le opzioni del menu e il seme in cfg_seed (cfg_next e, in NEXT, bonus e racchette
; già impostati).
.proc begin_match
    lda opt_players
    cmp #3                      ; contro la CPU si gioca in due
    bcc :+
    lda #2
:   sta cfg_players
    ldx #0
    lda opt_mode
    cmp #1
    bne :+
    inx
:   stx cfg_evo
    lda bm_diff
    sta cfg_diff
    jsr match_new
.ifdef OMFORM
    lda nx_morph                ; (prova per VICE, -Define OMFORM=n: OMEGA comincia con la forma n,
    bmi :+                      ; l'avversario a n punti)
    eor #4
    sta scorer
    tax
    lda #::OMFORM
    sta score,x
    jsr next_morph
:
.endif
    lda #SCROLL_FRAMES - 1      ; il primo cambio del bonus selezionato dopo un secondo
    sta scroll_t
    sta scroll_t+1
    ; contro la CPU: a destra, al livello scelto; in CHALLENGE dal lato opposto a chi gioca (che
    ; dopo una sfida può essere a destra), nella sfida tra due giocatori nessuna
    lda #$ff
    sta cpu_side
    lda opt_players
    cmp #3
    bcc :++
    ldx #4
    lda cg_active
    beq :+
    cmp #CG_DUEL
    beq :++
    lda ch_side
    eor #4
    tax
:   stx cpu_side
    lda bm_cpu
    jsr cpu_init
.ifdef SMTEST
    lda bm_cpu                  ; (prova per VICE: anche il giocatore sinistro è la CPU)
    ldx #0
    jsr cpu_init
.endif
:   lda match_song              ; in partita solo gli effetti, tranne il tema di CHALLENGE contro
    jsr sid_song                ; la CPU (intro_scene), che vale per questa partita sola
    lda #LIVES
    sta lives
    lda #0
    sta match_song
    sta om_on                   ; (OMEGA si prepara nei primi frame della partita)
    sta om_flash
    sta cd_digit
    sta over_next
    sta fx_pend
.ifdef BACKDROPS
    sta BG_IMGP                 ; le immagini dello sfondo di nuovo prima di READY (bg.s)
    sta BG_LDP                  ; e il blocco del motore tutto da copiare dopo GO
    jsr bg_kind                 ; senza lo sfondo in questa partita, a fine frame solo om_tick
    lda #$20                    ; (jsr)
    bcc :+
    lda #$2c                    ; (bit)
:   sta scene_done::bg_lcall
.endif
    lda #COUNT_FRAMES           ; (prima dello schermo: laser_hide)
    sta timer
    ; schermo della partita (già pulito se si arriva dalle scelte di NEXT)
    lda screen_clear
    beq :+
    lda #0
    sta screen_clear
    jsr game_screen_draw
    jmp :++
:   jsr game_screen
:   lda #ST_COUNT
    sta state
    rts
.endproc

.ifdef ROTATED
CD_COL = 14                     ; cifra del conto alla rovescia: al centro del campo girato
.else
CD_COL = 19
.endif
; Conto alla rovescia: 3, 2, 1 al centro; la logica è ferma. In CHALLENGE la voce dice "READY?"
; al primo frame e "GO!" al via, al posto del bip (voice.s: con il SID della voce sid_fx tace).
.proc count_scene
    jsr ch_join_match           ; CHALLENGE: può entrare un nuovo sfidante
    bcc :+
    rts
:
.ifndef ROTATED
    lda m_next                  ; NEXT: il conto parte quando le immagini delle racchette sono
    beq :+                      ; pronte (pad_prep le copia dalla cartuccia: con la voce di READY
    lda pp_side                 ; non si può, e senza immagini le racchette non si vedono)
    cmp #2
  .ifdef BACKDROPS
    bcc cd_wait
    jsr bg_ready                ; C = 1: pronti anche GO e le immagini dello sfondo (bg.s)
  .endif
    bcs :+
cd_wait:
    rts
:
.endif
    lda m_next                  ; NEXT: i glifi dei fasci del BLASTER a metà conto (un frame
    beq :+                      ; leggero; il primo prepara la partita)
    lda timer
    cmp #COUNT_FRAMES / 2
    bne :+
    jsr shot_glyphs
:
.ifdef ROTATED
    lda timer                   ; (campo girato: nomi e chi gioca nella fascia, nel secondo frame,
    cmp #COUNT_FRAMES - 1       ; leggero: il primo prepara la partita)
    bne :+
    jsr rot_names
:
.endif
    lda timer
    jsr VOICE_COUNT             ; RTS senza file e fuori da CHALLENGE (start_game)
    ldx #3
    lda timer
    cmp #2 * TV_HZ + 1
    bcs :+
    dex
    cmp #TV_HZ + 1
    bcs :+
    dex
:   cpx cd_digit
    beq :+
    ; un bip a ogni secondo (non al primo: come sul PC)
    lda cd_digit
    stx cd_digit
    beq first
    lda #EV_WALL
    jsr sid_fx
first:
    jsr cd_net                  ; la cifra nuova sopra la mezzeria intera, senza i suoi caratteri
    lda cd_digit                ; vuoti (la terza colonna e la prima dell'1): niente buco nero
    ora #$80                    ; accanto alla cifra
    ldx #CD_COL
    ldy #11
    jsr draw_digit
:   jsr laser_cd                ; campo al laser: il campo si compone
    dec timer
    bne done
    lda #EV_BOOST               ; il via
    jsr sid_fx
    jsr cd_net                  ; via: torna la mezzeria
    jsr laser_go
    lda #ST_PLAY
    sta state
done:
    rts
.endproc

; Mezzeria intera nelle righe 11-13 della cifra del conto: la cifra di prima sparisce.
.proc cd_net
    lda #11
    sta v_row
:
.ifdef ROTATED
    ldy v_row                   ; (campo girato: la cifra nelle colonne 14 e 15, poi la riga 12)
    ldx #CD_COL
    lda #CH_BLANK
    jsr put_char
    ldy v_row
    ldx #CD_COL + 1
    lda #CH_BLANK
    jsr put_char
.endif
    jsr center_line_row
    inc v_row
    lda v_row
    cmp #14
    bne :-
    rts
.endproc

; ------------------------------------------------------------------------------------ campo al laser

; Campo al laser (voce LASER FIELD del menu, come rust/game/src/laser.rs e il core MiSTer): nella
; scalata di NEXT contro la CPU e nell'allenamento (non nella sfida tra due) mezzeria e punteggi
; prendono il colore dell'avversario (kind_col; OMEGA viola). Nel conto alla rovescia il campo si
; compone: la mezzeria compare una cella ogni 2 frame (dall'alto; nel campo girato da sinistra),
; poi i due punteggi una colonna ogni 2 frame, poi tutto fa un lampo bianco. Senza penna né
; scintille: sono solo colori, che game_screen_draw spegne (nero) e count_scene riaccende. Le celle
; della cifra del conto restano bianche fino al via.
.ifdef ROTATED
LZ_NET_UNITS = ROT_FIELD_COLS   ; mezzeria: una cella per colonna della riga ROT_LINE_ROW
.else
LZ_NET_UNITS = 25               ; mezzeria: due celle (colonne 19 e 20) per riga
.endif
LZ_NET0 = 15 * TV_HZ / 60       ; frame del conto (da 0) in cui partono mezzeria, punteggi e lampo
LZ_SC0  = 87 * TV_HZ / 60
LZ_SC2  = 108 * TV_HZ / 60
LZ_FL0  = 129 * TV_HZ / 60
LZ_FL1  = 142 * TV_HZ / 60
.assert LZ_NET0 + 2 * LZ_NET_UNITS <= LZ_SC0 .and LZ_SC0 + 12 <= LZ_SC2 .and LZ_SC2 + 12 <= LZ_FL0 .and LZ_FL1 < COUNT_FRAMES, error, "campo al laser: tempi del conto"

; A = colore di mezzeria e punteggi: bianco, o col campo al laser quello dell'avversario. Contro
; ARCADE il campo resta bianco (sul campo il suo giallo è troppo) ma il laser c'è: COL_WHITE + $10,
; bianco nella memoria colore (che tiene i 4 bit bassi) e diverso da COL_WHITE, che per laser_hide,
; laser_cd e laser_go vuol dire "niente campo al laser". X cambia.
.proc field_col
    lda #COL_WHITE
    ldx opt_laser
    beq done
    ldx cg_active
    cpx #CG_LADDER
    beq on
    cpx #CG_TRAIN
    bne done
on: ldx ch_level
    lda #COL_PURPLE             ; OMEGA
    cpx #CH_OMEGA
    bcs done
    lda rung_kind,x
    tax
    beq arcade
    lda kind_col,x
done:
    rts
arcade:
    lda #COL_WHITE + $10
    rts
.endproc

; Colore del bullet time (bullet_look): X = 1 grigio, 0 quello del campo. X cambia.
.proc look_col
    txa
    beq field
    lda #COL_GRAY
    rts
field:
    jmp field_col
.endproc

; Cella X della mezzeria nel colore A; nel conto alla rovescia (timer) non quelle della cifra.
; X resta.
.proc lz_net
    ldy timer
    beq paint
.ifdef ROTATED
    cpx #CD_COL
    beq done
    cpx #CD_COL + 1
    beq done
paint:
    sta $d800 + ROT_LINE_ROW * 40,x
.else
    cpx #11                     ; cifra nelle righe 11-13
    bcc paint
    cpx #14
    bcc done
paint:
    pha
    lda row_lo,x
    sta ptr2
    lda row_hi,x
    clc
    adc #>($d800 - SCREEN)
    sta ptr2+1
    pla
    ldy #19
    sta (ptr2),y
    iny
    sta (ptr2),y
.endif
done:
    rts
.endproc

; Colonna X dei punteggi (0-5 il primo, 6-11 il secondo) nel colore A. X resta.
.proc lz_score
.ifdef ROTATED
    cpx #6
    bcs top
    sta $d800 + 19 * 40 + ROT_HUD_COL,x
    sta $d800 + 20 * 40 + ROT_HUD_COL,x
    sta $d800 + 21 * 40 + ROT_HUD_COL,x
    rts
top:
    sta $d800 + 3 * 40 + ROT_HUD_COL - 6,x
    sta $d800 + 4 * 40 + ROT_HUD_COL - 6,x
    sta $d800 + 5 * 40 + ROT_HUD_COL - 6,x
.else
    pha
    txa
    cmp #6                      ; colonne 11-16 e 23-28 (draw_scores)
    bcc :+
    adc #5                      ; (C = 1: + 6)
:   adc #11                     ; (C = 0)
    tay
    pla
    sta $d800 + 1 * 40,y
    sta $d800 + 2 * 40,y
    sta $d800 + 3 * 40,y
.endif
    rts
.endproc

; Mezzeria e punteggi tutti nel colore A.
.proc lz_all
    sta m_t
    ldx #LZ_NET_UNITS - 1
:   lda m_t
    jsr lz_net
    dex
    bpl :-
    ldx #11
:   lda m_t
    jsr lz_score
    dex
    bpl :-
    rts
.endproc

; Schermo nuovo della partita (game_screen_draw, con timer già al conto): col campo al laser
; mezzeria e punteggi spenti, li accende il conto.
.proc laser_hide
    jsr field_col
    cmp #COL_WHITE
    beq :+
    lda #COL_BLACK
    jmp lz_all
:   rts
.endproc

; Un frame del conto alla rovescia (count_scene, prima che timer scenda): la cella della mezzeria o
; la colonna dei punteggi che compare, o il lampo (bianco, poi il colore dell'avversario).
.proc laser_cd
    jsr field_col
    cmp #COL_WHITE
    beq done
    sta m_t
    lda #COUNT_FRAMES
    sec
    sbc timer
    tay                         ; Y = frame del conto (da 0)
    cpy #LZ_FL0
    beq white
    cpy #LZ_FL1
    beq accent
    sec
    sbc #LZ_NET0
    bcc done
    cmp #2 * LZ_NET_UNITS
    bcs scores
    lsr a
    bcs done
    tax
    lda m_t
    jmp lz_net
scores:
    tya
    sbc #LZ_SC0                 ; (C = 1)
    bcc done
    cmp #12
    bcc unit                    ; il primo: colonne 0-5
    tya
    sec
    sbc #LZ_SC2
    bcc done
    cmp #12
    bcs done
    adc #12                     ; (C = 0) il secondo: colonne 6-11
unit:
    lsr a
    bcs done
    tax
    lda m_t
    jmp lz_score
white:
    lda #COL_WHITE
    bne all
accent:
    lda m_t
all:
    jmp lz_all
done:
    rts
.endproc

; Al via: anche le celle della cifra nel colore dell'avversario.
.proc laser_go
    jsr field_col
    cmp #COL_WHITE
    bne lz_all
    rts
.endproc

; I due tasti della partita, nella stessa riga della tastiera: bit 7 e 6 (bit: N e V).
.assert KEY_STOP = 7 * 8 + 7 .and KEY_Q = 7 * 8 + 6, error, "play_scene: RUN/STOP e Q nei bit 7 e 6 della riga 7"

.proc play_scene
    lda over_next               ; ultimo punto nel frame prima (punteggio già disegnato)
    beq :+
    lda #0
    sta over_next
    jmp enter_over
:   bit keys_edge + 7           ; RUN/STOP appena premuto (key_pressed, senza chiamarla)
    bpl :+
    lda paused
    eor #1
    sta paused
:   bit keys_edge + 7           ; Q
    bvc :+
    jmp enter_menu
:   lda paused
    beq :+
    rts
:   lda cg_active               ; CHALLENGE: nella scala può entrare un nuovo sfidante
    cmp #CG_LADDER
    bne :+
    jsr ch_join_match
    bcc :+
    rts
:   lda #COL_BLACK              ; lampo bianco del punto: per qualche frame bordo e sfondo
    ldx flash                   ; bianchi, senza sprite
    beq :+
    dec flash
    lda #COL_WHITE
:   sta sh_bg
    jsr build_input
    ldx cpu_side
    bmi :+
    jsr cpu_input
.ifdef SMTEST
    ldx #0
    jsr cpu_input
.endif
.ifdef CURVETEST
    lda #B_CURVE                ; (prova per VICE, -Define CURVETEST: la CURVE sempre nel primo
    sta nx_res                  ; posto della riserva di tutti e due)
    sta nx_res+4
.endif
:   jsr dash_before
    jsr match_step
    jsr dash_after
    jsr next_fx_scene           ; NEXT: scritta del bonus attivato, segni di STEER
    lda cg_active               ; CHALLENGE, nella scala: punti arcade
    cmp #CG_LADDER
    bne :+
    jsr ch_tick
    jsr ch_hud
:
    ; effetto sonoro: si segna in fx_pend e parte all'inizio del frame dopo (frame_music), a un'ora
    ; fissa del raster e insieme all'immagine che mostra il colpo; avviarlo costa fino a circa
    ; 1.100 cicli, e questo frame è il più pesante (prima partiva qui, o con il frame già avanti
    ; a metà del frame dopo: quasi sempre sull'NTSC). NEXT e tipi di
    ; racchetta come nel MiSTer: capsula e barriera del GUARDIAN = muro, sparo del BLASTER =
    ; laser (bit 7), bonus attivato e TELEPORT = boost, SUPER = punto (senza questi eventi, la
    ; via corta)
    lda events
    and #EV_COLLECT | EV_ACTIVATE | EV_SUPER | EV_TELEPORT
    bne :+
    lda events+1
    and #EV_FIRE_HI | EV_BARRIER_HI
    beq @fx_base                ; A = 0
:   lda events
    asl a
    asl a
    sta m_t                     ; bit 7 bonus attivato, bit 6 capsula
    lda events+1
    lsr a                       ; C = sparo; bit 0 = barriera
    and #EV_WALL
    bcc :+
    ora #$80                    ; laser (sid_fx)
:   bit m_t
    bpl :+
    ora #EV_BOOST
:   bvc :+
    ora #EV_WALL
:   bit events                  ; N = TELEPORT, V = SUPER
    bpl :+
    ora #EV_BOOST
:   bvc @fx_base
    ora #EV_SCORE
@fx_base:
    sta m_t
    lda events
    and #EV_WALL | EV_HIT | EV_BOOST | EV_SCORE   ; il bit 4 del player è il gettone
    ora m_t
    ora fx_pend
    sta fx_pend                 ; (parte all'inizio del frame dopo: frame_music)
    lda events
    and #EV_SCORE
    beq check
    lda #FLASH_FRAMES
    sta flash
    lda m_players
    cmp #1
    bne :+
    dec lives
:   cmp #2
    bne all
    jsr shots_off_hud           ; (un fascio sopra il punteggio lo rimetterebbe com'era)
    lda scorer                  ; in due solo il punteggio di chi ha segnato (scorer è già il lato
    eor #4                      ; della battuta, chi ha subito il punto)
    tay
    jsr draw_side
    jmp check
all:
    jsr draw_scores
check:
    ; fine partita: in due il primo a 11, in singolo le palle finite
    lda m_players
    cmp #1
    bne two
    lda lives
    beq over
    rts
two:
    lda score+1                 ; arrivato ai punti per vincere, il sinistro o il destro
    bne over
    lda score
    cmp win_points
    bcs over
    lda score+5
    bne over
    lda score+4
    cmp win_points
    bcs over
    rts
over:
    inc over_next
    rts
.endproc

; GAME OVER, e sotto chi ha vinto (in due). Da sola, al posto di GAME OVER, la scritta di chi ha
; vinto quando la partita non è finita davvero o è vinta: YOU WIN contro la CPU, CPU WINS a un
; livello perso di CHALLENGE (poi il continue; il GAME OVER se scade, cont_over), come sul PC e
; sul MiSTer. Vinta da un giocatore (non dalla CPU) con l'avversario a 0 punti, PERFECT: al posto
; di YOU WIN, o di GAME OVER sopra chi ha vinto. Il riquadro: 4 righe con una scritta, 7 con due.
; Animazioni come rust/game/src/attract.rs (draw_game_over_anim, net_off, pads_left,
; draw_crt_close), a celle:
; - GAME OVER: la mezzeria si spegne dall'alto, palla e racchette se ne vanno (le racchette si
;   accorciano), GAME OVER e chi ha vinto si scrivono con il cursore, poi lo schermo si chiude
;   come un televisore e resta nero per AT_GAME_OVER_BLACK frame;
; - PERFECT: un timbro di blocchi pieni che si stringe in tre passi, la scritta con una scossa
;   (scroll fine), poi ogni secondo un riflesso in diagonale nei colori;
; - YOU WIN: la palla parte dalla racchetta di chi ha vinto, salta da una lettera all'altra e le
;   accende, poi se ne va; alla fine la scritta lampeggia;
; - CPU WINS da sola (livello perso di CHALLENGE): si scrive con il cursore, subito.
; In NEXT chi ha vinto è giallo, come sul PC.
OV_GAME_OVER = 0                ; scritte grandi del GAME OVER (over_lo e le altre tabelle)
OV_YOU_WIN   = 1
OV_P1_WINS   = 2                ; da qui con GAME OVER (o PERFECT) sopra
OV_P2_WINS   = 3
OV_CPU_WINS  = 4
OV_PERFECT   = 5                ; la mappa è nel codice del GAME OVER: solo da ov_enter
; Chi ha vinto, le scritte, la voce e le animazioni stanno nella cartuccia (segmento OVCODE, nel
; .prg da OV_IMG) e girano a OV_RUN, nel secondo schermo come le mosse speciali: fuori dalla
; partita NEXT è libero (l'attract ci rifà i colori della bitmap, la scala della CHALLENGE ci
; ricopia le mosse alla fine di ogni presentazione, intro_scene). enter_over ne copia la prima
; pagina (circa 3.800 cicli) e ci salta; le altre le copia la scena nei frame dopo, una per frame.
; Nel programma restano enter_over e over_big. Le scritte sono le lettere 2x del set (BIG_*).
OV_RUN   = SCREEN2              ; dove gira (paddws.cfg, OVRAM)
OV_IMG   = $E000                ; dove sta nel .prg (OVIMG), poi nella flash
OV_BANK  = PRG_BANK + (OV_IMG - $0800) / $4000
OV_SRC   = $80 + ((OV_IMG - $0800) .mod $4000) / 256
OV_PAGES = >(__OVCODE_SIZE__ + 255)
.import __OVCODE_LOAD__, __OVCODE_RUN__, __OVCODE_SIZE__
.assert __OVCODE_LOAD__ = OV_IMG .and __OVCODE_RUN__ = OV_RUN, lderror, "GAME OVER fuori posto"
.assert __OVCODE_SIZE__ <= $400, lderror, "GAME OVER oltre il secondo schermo"
.assert ((OV_IMG - $0800) .mod $4000) + $0400 <= $2000, error, "GAME OVER oltre la ROML del banco"
.proc enter_over
    jsr shots_erase             ; le scritte vanno sul campo pulito
.ifdef ROTATED
    jsr warp_end                ; (campo girato: via la maschera del salto del TELEPORT)
.endif
    lda #ST_OVER
    sta state
    lda #SID_SONG_GAME_OVER
    ldx cg_active               ; in CHALLENGE silenzio (poi la sua musica), non nell'allenamento
    beq :+
    cpx #CG_TRAIN
    beq :+
    lda #0
:   jsr sid_song
    lda #AT_GAME_OVER_FRAMES
    sta timer
    lda #OV_SRC
    sta ef_src+2
    lda #OV_BANK
    ldx #1
    ldy #>OV_RUN
    jsr ef_copy
    jmp ov_enter
.endproc
; Scritta grande X del GAME OVER (OV_*), centrata nella riga Y.
.proc over_big
    lda over_lo,x
    sta ptr2
    lda over_hi,x
    sta ptr2+1
    lda over_w,x
    pha
    lda over_col,x
    tax
    pla
    jmp draw_big
.endproc
; (PERFECT, OV_PERFECT, non è una scritta: è la grafica di ovc, tp_draw)
.ifdef ROTATED
OV_W = ROT_FIELD_COLS           ; scritte del GAME OVER centrate nel campo (girato: 30 colonne)
.else
OV_W = 40
.endif
over_lo:  .lobytes big_game_over, big_you_win, big_p1_wins, big_p2_wins, big_cpu_wins
over_hi:  .hibytes big_game_over, big_you_win, big_p1_wins, big_p2_wins, big_cpu_wins
over_w:   .byte BIG_GAME_OVER_W, BIG_YOU_WIN_W, BIG_P1_WINS_W, BIG_P2_WINS_W, BIG_CPU_WINS_W
; celle per lettera: 2 le scritte a 2x (GAME OVER, YOU WIN), 1 le altre (la riga sotto vuota)
over_k:   .byte BIG_GAME_OVER_K, BIG_YOU_WIN_K, BIG_P1_WINS_K, BIG_P2_WINS_K, BIG_CPU_WINS_K
over_col: .byte (OV_W - BIG_GAME_OVER_W) / 2, (OV_W - BIG_YOU_WIN_W) / 2, (OV_W - BIG_P1_WINS_W) / 2
          .byte (OV_W - BIG_P2_WINS_W) / 2, (OV_W - BIG_CPU_WINS_W) / 2

; Tempi delle animazioni (attract.rs, a 50 Hz), in frame da quando il codice è tutto copiato.
OA_NET     = 40                 ; mezzeria spenta dall'alto (NET_OFF)
OA_PADS    = 10                 ; poi le racchette si accorciano (PADS_OFF)
OA_TYPE    = 47                 ; GAME OVER si scrive da qui (TYPE_AT), una lettera (due celle)
OA_STEP    = 3                  ; ogni OA_STEP
OA_GAP     = 8                  ; chi ha vinto OA_GAP dopo (WIN_GAP), una lettera ogni OA_WSTEP
OA_WSTEP   = 2
OA_TYPE1   = 10                 ; CPU WINS da sola: subito
OA_BLINK   = 25                 ; cursore a scritte finite: acceso OA_BLINK / 2 frame su OA_BLINK
OA_CLOSE   = 19                 ; chiusura negli ultimi frame: 7 la fascia si stringe, 7 la riga,
OA_SQUASH  = 7                  ; 5 il puntino (CLOSE_SQUASH, CLOSE_LINE, CLOSE_DOT)
OA_LINE    = 7
OA_HOLD    = 3                  ; PERFECT: frame di ogni grandezza del timbro (STAMP_HOLD)
OA_SHAKE   = 8                  ; frame della scossa dopo il timbro (STAMP_SHAKE)
OA_WIN     = 23                 ; chi ha vinto sotto PERFECT (STAMP_WIN)
OA_GLINT   = 40                 ; riflesso da qui, ogni OA_GLINT_P frame (GLINT_AT, GLINT_PERIOD)
OA_GLINT_P = 50
OA_FIRST   = 16                 ; YOU WIN: la palla sulla prima lettera (HOP_FIRST), poi una
OA_HOP     = 3                  ; lettera ogni OA_HOP frame (HOP)
HOP_N      = BIG_YOU_WIN_W / 2  ; lettere (di due celle) di YOU WIN, lo spazio compreso
OA_LAST    = OA_FIRST + OA_HOP * (HOP_N - 1)  ; sull'ultima lettera
.assert AT_GAME_OVER_FRAMES + AT_GAME_OVER_BLACK < 256, error, "GAME OVER: il tempo sta in un byte"
.assert OA_NET + OA_PADS + 4 < AT_GAME_OVER_FRAMES - OA_CLOSE, error, "GAME OVER: la chiusura arriva prima della fine del campo"
OV_ROW   = 10                   ; righe delle scritte: in alto e sotto
OV_ROW2  = 13
OV_BOX_W  = BIG_GAME_OVER_W + 2 ; riquadro nero delle scritte, attorno alla più larga
OV_BOX_C0 = (OV_W - OV_BOX_W) / 2
.assert BIG_GAME_OVER_W >= BIG_CPU_WINS_W .and BIG_GAME_OVER_W >= BIG_YOU_WIN_W .and BIG_GAME_OVER_W + 2 >= TP_W, error, "GAME OVER: il riquadro attorno alla scritta più larga"
; PERFECT (gen/assets.inc, TP_*): le sue righe di celle dalla riga sopra quella delle scritte, le
; tre fasce e la riga sotto, fino a quella di chi ha vinto (OV_ROW2), dentro il riquadro
TP_ROW   = OV_ROW - 1
TP_COL   = (OV_W - TP_W) / 2
TP_COLOR = $d800 + TP_ROW * 40 + TP_COL
.assert TP_ROW + TP_H = OV_ROW2 .and TP_ROW = 9, error, "PERFECT: righe fra il riquadro e chi ha vinto"
HOP_COL  = (OV_W - BIG_YOU_WIN_W) / 2
HOP_X    = SPR_X0 + HOP_COL * 8 + 6         ; palla (4x4) sulla prima lettera di YOU WIN
HOP_Y    = SPR_Y0 + OV_ROW * 8 - 5
HOP_COLOR = $d800 + OV_ROW * 40 + HOP_COL
.assert HOP_X + 8 * BIG_YOU_WIN_W < 256, error, "YOU WIN: la palla sulle lettere senza il bit 8"
; Le pagine 1-3 (da OV_MODE) in tre versioni, una per animazione, nel .prg da OVA_IMG, OVB_IMG e
; OVC_IMG: la sceglie ov_enter (ov_mode), le copia ov_scene. Ognuna comincia con la sua scena e
; ha le sue copie delle routine comuni (ov_box_code, ov_win_tick).
OV_MODE  = OV_RUN + $100
OVA_IMG  = $E100
OVB_IMG  = $E400
OVC_IMG  = $E700
OVA_SRC  = $80 + ((OVA_IMG - $0800) .mod $4000) / 256
OVB_SRC  = $80 + ((OVB_IMG - $0800) .mod $4000) / 256
OVC_SRC  = $80 + ((OVC_IMG - $0800) .mod $4000) / 256
.assert (OVC_IMG + $0300 - $0800 - 1) / $4000 = (OV_IMG - $0800) / $4000, error, "GAME OVER: le versioni in un altro banco"
.import __OVA_LOAD__, __OVB_LOAD__, __OVC_LOAD__
.assert __OVA_LOAD__ = OVA_IMG .and __OVB_LOAD__ = OVB_IMG .and __OVC_LOAD__ = OVC_IMG, lderror, "GAME OVER: versioni fuori posto"

; Il tempo del GAME OVER, con la voce (YOU WIN e PERFECT): la sua copia, la voce, poi le tabelle dei
; quadrati.
.macro ov_win_tick
.proc win_tick
    ; Contro la CPU, se vince chi gioca, "YOU WIN!" (o "PERFECT!", anche in due: lo sceglie
    ; ov_enter): l'immagine del banco della vittoria (voice.inc) a WIN_RUN, due pagine per frame
    ; (circa 7.700 cicli), poi la voce. I campioni stanno dove ci sono le tabelle dei quadrati e il
    ; tema, che poi si rifanno (math_step, il file voce della presentazione dopo).
    ldx win_pg
    beq tick
    cpx #WIN_PAGES + 1
    bcc copy
    bne said
    inc win_pg
    ldx #<WIN_DESC
    ldy #>WIN_DESC
    jsr VOICE_SAY
    jmp tick
said:
    ; finita la voce (l'NMI di nuovo del programma), una volta: le tabelle dei quadrati, coperte
    ; dai campioni, si rifanno già nel GAME OVER (math_step), così sono pronte per quello che segue
    ; (dopo la sfida di CHALLENGE subito la presentazione, che non lascia tempo a math_step)
    cpx #WIN_SAID
    beq tick
    bit $fffb
    bmi tick
    inc win_pg
    jsr math_invalidate
    jmp tick
copy:
    lda #WIN_LATE               ; frame già avanti (il timbro di PERFECT): le pagine al prossimo
    jsr frame_after
    bcs tick
    dex
    txa
    ora ov_wsrc                 ; ($80 YOU WIN, WIN_PERFECT PERFECT: lo sceglie ov_enter)
    sta ef_src+2
    txa
    clc
    adc #>WIN_RUN
    tay
    inx
    inx
    inx
    stx win_pg
    lda #WIN_BANK
    ldx #2
    jsr ef_copy
tick:
    dec timer
    bne done
    ldx win_pg                  ; (se la voce non fosse finita)
    beq :+
    cpx #WIN_SAID
    beq :+
    jsr math_invalidate
:   lda cg_active               ; CHALLENGE: livello superato o continue
    beq :+
    jmp ch_after
:   jmp go_title              ; (salti: dopo questo codice può sparire)
done:
    rts
.endproc
.endmacro
WIN_SAID = WIN_PAGES + 3        ; win_pg: voce finita, tabelle dei quadrati da rifare
; due pagine dell'immagine della vittoria costano circa 7.300 cicli: la copia solo se ne restano
; 8.300 (sul PAL arriva al più a circa 9.350 cicli, sotto la soglia: copia sempre come prima)
WIN_LATE = (TV_BUDGET - (8300)) / TV_LCYC
.assert WIN_PAGES .mod 2 = 0, error, "YOU WIN: pagine a coppie"
.assert WIN_PERFECT .mod WIN_PAGES = 0 .and WIN_PAGES <= 16, error, "PERFECT: pagine dell'immagine con ora"

; Alla fine di una sfida di CHALLENGE (GAME OVER sopra P1 o P2 WINS, o PERFECT), al frame OA_TYPE,
; i duelli vinti di fila da chi ha vinto, in basso dal suo lato (wins_after: duel_over poi li
; conta allo stesso modo). In OVA e OVC.
.macro ov_duel_wins
    .local skip
    lda ov_f
    cmp #OA_TYPE
    bne skip
    lda cg_active
    cmp #CG_DUEL
    bne skip
    ldx ov_side
    jsr wins_after
    ldy #24
    jsr print_wins
skip:
.endmacro

; Il riquadro e i colori, in ogni versione.
.macro ov_box_code
; variabili delle versioni (con i valori di partenza: si ricopiano a ogni GAME OVER)
ov_hh:    .byte 13              ; chiusura: mezza altezza della fascia nel frame prima
ov_bx:    .word 0               ; YOU WIN: palla (x in pixel degli sprite, y), salita del volo
ov_by:    .byte 0
ov_vy:    .byte 0
ov_t:     .byte 0               ; temporanee
ov_n:     .byte 0
ov_row:   .byte 0
ov_cx:    .byte 0
ov_c0:    .byte 0
ov_cy:    .byte 0
ov_full:  .byte 0
; Il riquadro nero (4 righe con una scritta, 7 con due, colonne OV_BOX_C0 per OV_BOX_W) e i
; colori delle scritte.
.proc ov_box
    lda #4
    ldx bottom
    bmi :+
    lda #7
:   sta v_n
    lda #OV_BOX_W
    ldx #OV_BOX_C0
    ldy #9
    jsr blank_box
    lda ov_tcol
    ldx #OV_ROW
    jsr ov_colors
    ldx bottom
    bmi :+
    lda ov_wcol
    ldx #OV_ROW2
    jmp ov_colors
:   rts
.endproc

; Colore A per le righe X e X + 1, colonne del riquadro.
.proc ov_colors
    sta ov_n
    stx ov_row
    lda #OV_BOX_W
    sta v_n
    jsr one
    inc ov_row
one:
    lda ov_n
    ldy #OV_BOX_C0
    ldx ov_row
    jmp color_span_raw
.endproc

.endmacro

.segment "OVCODE"
.segment "OVCODE"
; Variabili, nella prima pagina (ov_enter le scrive prima che arrivino le altre, e le usano tutte
; le versioni), con i valori di partenza: il codice si ricopia dalla cartuccia a ogni GAME OVER.
ov_pg:    .byte 1               ; pagine già copiate (la prima la copia enter_over)
ov_f:     .byte 0               ; frame dell'animazione, da quando il codice è tutto copiato
top:      .byte OV_GAME_OVER    ; scritte: in alto (righe 10-11) e sotto (13-14, $ff nessuna)
bottom:   .byte $ff
lost:     .byte 0               ; punti di chi perde (byte basso | alto)
ov_mode:  .byte 0               ; versione delle pagine 1-3: 0 GAME OVER e CPU WINS, 1 YOU WIN, 2 PERFECT
ov_wsrc:  .byte $80             ; prima pagina dell'immagine della voce nel banco della vittoria
ov_at:    .byte OA_TYPE         ; GAME OVER si scrive da qui (subito nel continue: cont_over)
ov_side:  .byte 0               ; lato di chi ha vinto * 4 (YOU WIN: la palla parte da lì)
ov_tcol:  .byte COL_WHITE       ; colori della scritta in alto e di chi ha vinto, già scambiati
ov_wcol:  .byte COL_WHITE       ; per l'easter egg (si scrivono con color_span_raw)

; Il GAME OVER dopo enter_over (a OV_RUN): le scritte in top e bottom; la voce in win_pg (1 da
; dire, come in win_tick), quale nell'immagine da copiare (ov_wsrc): YOU WIN quando un giocatore
; batte la CPU, PERFECT al suo posto, anche in due, quando chi perde ha 0 punti; all'ultimo
; livello di CHALLENGE nessuna (la dice il finale), ma la scritta resta PERFECT, come sul PC.
.proc ov_enter
    lda #COL_BLACK
    sta sh_bg
    sta win_pg
    lda #$80                    ; YOU WIN, all'inizio della ROML del banco della vittoria
    sta ov_wsrc
    ; il bordo lo tiene il GAME OVER (border_game non lo cambia): quello della partita, senza i
    ; colori del match point e delle mosse
    lda #0
    ldx opt_border
    beq :+
    lda #COL_DGRAY
:   sta sh_brd
    ; in NEXT chi ha vinto è giallo
    lda m_next
    beq :+
    lda #COL_YELLOW
    sta ov_wcol
:   lda m_players               ; in singolo solo GAME OVER
    cmp #2
    jne draw
    ; vince chi ha più punti (a parità il destro): Y = lato del vincitore * 4
    ldy #0
    lda score+5
    cmp score+1
    bcc :+
    bne right
    lda score+4
    cmp score
    bcc :+
right:
    ldy #4
:   sty ov_side
    ; partita perfetta: chi perde (dal lato Y eor 4) è a 0 punti
    tya
    eor #4
    tax
    lda score,x
    ora score+1,x
    sta lost                    ; 0: perfetta, se ha vinto un giocatore
    ; contro la CPU YOU WIN o CPU WINS (chi gioca può essere a destra), in due P1 o P2 WINS
    lda cpu_side
    bmi humans
    sty m_t
    cmp m_t
    bne you_win
    ; ha vinto la CPU (niente PERFECT): GAME OVER e sotto CPU WINS, da sola a un livello perso
    ; di CHALLENGE (si può ancora continuare)
    lda #OV_CPU_WINS
    ldx cg_active
    cpx #CG_LADDER
    bne :+
    sta top
    beq draw                    ; (Z dal confronto: sta non lo cambia)
:   sta bottom
    bne draw
you_win:
    ; la voce, come sul PC (non all'ultimo livello della scala di CHALLENGE: la dice il finale)
    ldx cg_active
    dex                         ; (CG_LADDER)
    bne :+
    lda ch_level
    cmp #CH_LEVELS - 1
    beq :++
:   inc win_pg
:   lda #OV_YOU_WIN             ; YOU WIN da sola, o PERFECT al suo posto
    ldx lost
    beq perfect
    sta top
    sta ov_mode                 ; (OV_YOU_WIN = 1: la versione di YOU WIN)
    bne draw
humans:
    ldx #OV_P1_WINS
    tya
    beq :+
    inx
:   stx bottom
    lda lost
    bne draw
    inc win_pg                  ; in due la voce c'è solo per PERFECT, che va al posto di GAME OVER
perfect:
    lda #OV_PERFECT
    sta top
    lda #2                      ; la versione di PERFECT
    sta ov_mode
    lda #WIN_PERFECT            ; "PERFECT!" al posto di "YOU WIN!"
    sta ov_wsrc
draw:
    ; la scritta in alto è di chi ha vinto quando è da sola (salvo GAME OVER in singolo)
    lda bottom
    bpl :+
    lda top
    beq :+
    lda ov_wcol
    sta ov_tcol
:   ; con GAME OVER in alto, dopo la chiusura lo schermo resta nero
    lda top
    bne :+
    lda #AT_GAME_OVER_FRAMES + AT_GAME_OVER_BLACK
    sta timer
:   rts
.assert OV_YOU_WIN = 1, error, "ov_enter: OV_YOU_WIN è anche la versione"
.endproc
ov_msrc: .byte OVA_SRC - 1, OVB_SRC - 1, OVC_SRC - 1   ; per la pagina 1 di ogni versione


; La scena del GAME OVER: nei primi frame le pagine 1-3 della versione giusta dalla cartuccia (una
; per frame), poi la sua scena (OV_MODE).
.proc ov_scene
    ldx ov_pg
    cpx #4
    bcs run
    inc ov_pg
    txa
    ldy ov_mode
    clc
    adc ov_msrc,y
    sta ef_src+2
    txa
    adc #>OV_RUN
    tay
    lda #OV_BANK
    ldx #1
    jsr ef_copy
    dec timer                   ; (finisce dopo OA_CLOSE: assert sopra)
    rts
run:
    jmp OV_MODE
.endproc
.assert * <= OV_RUN + $100, lderror, "GAME OVER: la prima pagina è piena"

.segment "OVA"
.scope ova
; GAME OVER e CPU WINS (senza voce): l'animazione, poi il tempo.
.proc scene
    ov_duel_wins
    lda #OA_TYPE1
    ldx top
    bne type                    ; CPU WINS da sola: subito
    jsr ov_field                ; GAME OVER: il campo si spegne, poi la chiusura
    bcs tick
    lda ov_at
type:
    jsr ov_type
tick:
    inc ov_f
    bne :+
    dec ov_f
:
    dec timer
    bne done
    lda cg_active               ; CHALLENGE: la sfida, o il continue
    beq :+
    jmp ch_after
:   jmp go_title              ; (salti: dopo questo codice può sparire)
done:
    rts
.endproc
.assert scene = OV_MODE, lderror, "GAME OVER: la scena non all'inizio della versione"

; GAME OVER: la mezzeria si spegne dall'alto, via la palla, le racchette si accorciano (metà
; altezza, poi via: sono sprite); negli ultimi OA_CLOSE frame la chiusura (C = 1: niente scritte),
; poi nero.
.proc ov_field
    lda timer
    cmp #AT_GAME_OVER_BLACK + OA_CLOSE + 1
    bcs field
    jmp ov_close
field:
    lda ov_f
    cmp #OA_NET
    bcs pads
    ; la riga f * 5 / 8 (le 25 righe in OA_NET frame): via i trattini della mezzeria
    asl a
    asl a
    adc ov_f
    lsr a
    lsr a
    lsr a
.ifdef ROTATED
    ; (campo girato: nella riga della mezzeria le colonne k e k + 15, in 15 passi)
    cmp #15
    bcs :+
    tay
    lda #<(SCREEN + ROT_LINE_ROW * 40)
    sta ptr
    lda #>(SCREEN + ROT_LINE_ROW * 40)
    sta ptr+1
    jsr dash
    tya
    adc #15                     ; (C = 0)
    tay
    jsr dash
:   clc
    rts
.else
    tay
    lda row_lo,y
    sta ptr
    lda row_hi,y
    sta ptr+1
    ldy #19
    jsr dash
    iny
    jsr dash
    clc
    rts
.endif
dash:
    lda (ptr),y
    cmp #CH_LINE_L
    beq :+
    cmp #CH_LINE_R
    bne :++
:   lda #CH_BLANK
    sta (ptr),y
:   rts
pads:
    bne cut
    ; spenta la mezzeria, via la palla e il resto; le racchette a metà altezza (non espanse, al
    ; centro di dov'erano: le immagini cominciano dalla riga in alto)
.ifdef ROTATED
    ; (campo girato: le astronavi restano come sono, sprite 2-5 delle due metà)
    lda sh_enable
    and #%111100
    sta sh_enable
    lda shb_en
    and #%111100
    sta shb_en
.else
    jsr over_halves             ; (quelle in due metà: un blocco solo con una riga ogni due)
    lda sh_enable
    and #%11 << SPN_PAD
    sta sh_enable
    lda sh_yexp
    and #<~(%11 << SPN_PAD)
    sta sh_yexp
    ldx #1
half:
    lda pd_cur_n,x
    lsr a
    clc
    adc sh_y+SPN_PAD,x
    sta sh_y+SPN_PAD,x
    dex
    bpl half
.endif
    lda ov_f
cut:
    cmp #OA_NET + OA_PADS / 2   ; poi via anche loro
    bne done
    lda #0
    sta sh_enable
.ifdef ROTATED
    sta shb_en
.endif
done:
    clc
    rts
.endproc

; Chiusura da vecchio televisore, al frame c = AT_GAME_OVER_BLACK + OA_CLOSE - timer (0-18; dopo
; nero): la fascia si stringe verso il centro con i bordi bianchi, diventa una riga che si accorcia,
; poi un puntino. C = 1.
.proc ov_close
    eor #$ff
    sec
    adc #AT_GAME_OVER_BLACK + OA_CLOSE
    cmp #OA_SQUASH
    bcs line
    tax
    bne :+
    stx sh_brd                  ; (X = 0) bordo nero
:   lda ov_clhh,x
    sta ov_n                    ; mezza altezza della fascia
    ldy #24
row:
    tya
    sec
    sbc #12
    bcs :+
    eor #$ff
    adc #1                      ; |riga - 12|
:   cmp ov_n
    beq edge
    bcc skip
    cmp ov_hh                   ; fuori dalla fascia: nera, se non lo era già
    beq blank
    bcs skip
blank:
    lda #CH_BLANK
    .byte $2c                   ; (bit: salta il lda)
edge:
    lda #CH_GRID_T              ; bordo: una riga bianca
    jsr ov_fill
skip:
    dey
    bpl row
    lda ov_n
    sta ov_hh
    sec
    rts
line:
    sbc #OA_SQUASH              ; (C = 1)
    cmp #OA_LINE
    bcs dot
    tax
    lda #CH_BLANK               ; la fascia (righe 10-14) nera, poi la riga
    ldy #14
:   jsr ov_fill
    dey
    cpy #9
    bne :-
    lda ov_clw,x            ; la riga, larga 2 * ov_clw celle al centro
    sta ov_n
    asl a
    tax
    lda ov_n
    clc
    adc #19
    tay
    lda #CH_GRID_T
:   sta SCREEN + 12 * 40,y
    dey
    dex
    bne :-
    sec
    rts
dot:
    sbc #OA_LINE                ; (C = 1)
    cmp #OA_CLOSE - OA_SQUASH - OA_LINE
    bcs black
    tax
    bne :+                      ; il puntino solo al primo frame
    lda #CH_BLANK
    ldy #12
    jsr ov_fill
    jsr net_plain               ; (dopo la CHALLENGE i caratteri sono della rete dell'avversario)
.ifdef ROTATED
    lda #CH_LINE_L              ; (campo girato: un trattino della mezzeria al centro del campo)
    sta SCREEN + ROT_LINE_ROW * 40 + ROT_FIELD_COLS / 2
.else
    lda #CH_LINE_L              ; un trattino di 2 pixel al centro
    sta SCREEN + 12 * 40 + 19
    lda #CH_LINE_R
    sta SCREEN + 12 * 40 + 20
.endif
:   sec
    rts
black:
    bne :-                      ; dopo il primo frame di nero niente
    lda #CH_BLANK
    ldy #12
    jsr ov_fill
    sec
    rts
.endproc
ov_clhh:   .byte 12, 10, 9, 7, 5, 3, 2
ov_clw: .byte 20, 17, 14, 11, 8, 5, 2

; Riga Y piena del carattere A, bianca (Y resta).
.proc ov_fill
    sty ov_row
    pha
    lda row_lo,y
    sta ptr
    lda row_hi,y
    sta ptr+1
    pla
    ldy #39
:   sta (ptr),y
    dey
    bpl :-
    pha
    lda ptr+1
    clc
    adc #>($d800 - SCREEN)
    sta ptr+1
    lda #COL_WHITE
    ldy #39
:   sta (ptr),y
    dey
    bpl :-
    pla
    ldy ov_row
    rts
.endproc

; Scritte che si scrivono con il cursore dal frame A: top nella riga OV_ROW, una lettera ogni
; OA_STEP frame, poi (se c'è) bottom nella riga OV_ROW2, OA_GAP frame dopo, una lettera ogni
; OA_WSTEP; il cursore pieno mentre scrive, poi lampeggia.
ov_kc: .byte 0                  ; celle per lettera della scritta del cursore (ov_part)
.proc ov_type
    eor #$ff
    sec
    adc ov_f
    jcc done                    ; non ancora
    sta ov_t
    bne :+
    jsr ov_box                  ; il primo frame: il riquadro
:   lda ov_t
    ldx top
    ldy #OA_STEP
    jsr ov_cells
    ror ov_full                 ; bit 7: scritta finita
    ldx top
    ldy #OV_ROW
    jsr ov_part
    bit ov_full
    bpl solid
    ldx bottom
    bmi blink
    ; chi ha vinto, OA_GAP frame dopo l'ultima lettera in alto
    ldx top
    lda over_w,x
    ldy over_k,x
    dey
    beq :+
    lsr a                       ; lettere
:   sta ov_n
    asl a
    adc ov_n                    ; (OA_STEP = 3)
    adc #OA_GAP
    eor #$ff
    sec
    adc ov_t
    bcc solid                   ; non ancora: il cursore resta in alto
    ldx bottom
    ldy #OA_WSTEP
    jsr ov_cells
    ror ov_full
    ldx bottom
    ldy #OV_ROW2
    jsr ov_part
    bit ov_full
    bpl solid
blink:
    lda ov_f                    ; finita: acceso nella prima metà di ogni OA_BLINK frame
:   sec
    sbc #OA_BLINK
    bcs :-
    adc #OA_BLINK
    cmp #OA_BLINK / 2
    lda #CH_BLANK
    bcs cursor
solid:
    lda #CH_SOLID
cursor:
    ldx ov_cx
    ldy ov_cy
    sty ov_row
    pha
    jsr put_char
    pla
    ldy ov_kc
    dey
    beq done
    ldy ov_row
    iny
    jmp put_char
done:
    rts
.assert OA_STEP = 3, error, "ov_type: il passo in alto è 3"
.endproc

; Celle della scritta X da scrivere al frame A (da 0), una lettera (due celle a 2x) ogni Y
; frame: A = (A / Y + 1) * over_k, al più la larghezza; C = 1 se è tutta.
.proc ov_cells
    sty ov_n
    ldy #0
:   iny
    sec
    sbc ov_n
    bcs :-
    tya
    ldy over_k,x
    dey
    beq :+
    asl a
:   cmp over_w,x
    bcc :+
    lda over_w,x
:   rts
.endproc

; Le prime A celle della scritta grande X nella riga Y (due righe), poi una cella vuota (dove
; c'era il cursore); il cursore va dopo le celle scritte (ov_cx, ov_cy).
.proc ov_part
    sta ov_n
    sty ov_cy
    sty ov_row
    lda over_k,x                ; il cursore alto come le lettere
    sta ov_kc
    lda over_lo,x
    sta ptr2
    lda over_hi,x
    sta ptr2+1
    lda over_col,x
    sta ov_c0
    clc
    adc ov_n
    sta ov_cx
    lda over_w,x
    pha
    jsr row
    inc ov_row
    pla
    clc
    adc ptr2
    sta ptr2
    bcc row
    inc ptr2+1
row:
    ldy ov_row
    clc
    lda row_lo,y
    adc ov_c0
    sta ptr
    lda row_hi,y
    adc #0
    sta ptr+1
    ldy #0
:   cpy ov_n
    beq :+
    lda (ptr2),y
    sta (ptr),y
    iny
    bne :-
:   lda #CH_BLANK
    sta (ptr),y
    rts
.endproc

ov_box_code
.endscope


.segment "OVB"
.scope ovb
; YOU WIN: l'animazione, poi la voce e il tempo.
.proc scene
    jsr ov_hop
    inc ov_f
    bne :+
    dec ov_f
:
    jmp win_tick
.endproc
.assert scene = OV_MODE, lderror, "YOU WIN: la scena non all'inizio della versione"
ov_win_tick

; YOU WIN: la palla parte dalla racchetta di chi ha vinto e si avvicina alla prima cella (un
; quarto della distanza a frame, con l'arco di ov_arc), poi salta di cella in cella accendendole,
; nell'ordine da quel lato; dopo l'ultima vola via e la scritta lampeggia.
.proc ov_hop
    lda ov_f
    bne moving
    ; primo frame: il riquadro, le lettere spente, la palla sulla racchetta
    jsr ov_box
    ldx top
    ldy #OV_ROW
    jsr over_big
    lda #COL_DGRAY
    ldx #OV_ROW
    jsr ov_colors
    lda ov_side
.ifdef ROTATED
    ; (campo girato: dal centro dell'astronave, sprite 2 della sua metà: in alto sh_*, in basso
    ; shb_*)
    beq :+
    lda sh_y+SPN_HI
    ldx sh_x+SPN_HI
    ldy sh_msb
    jmp :++
:   lda shb_y+SPN_HI
    ldx shb_x+SPN_HI
    ldy shb_msb
:   clc
    adc #10
    sta ov_by
    tya
    lsr a                       ; (nono bit dello sprite 2)
    lsr a
    and #1
    sta ov_bx+1
    txa
    clc
    adc #24
    sta ov_bx
    bcc :+
    inc ov_bx+1
:
.else
    lsr a
    lsr a
    tax
    lda sh_y+SPN_PAD,x
    clc
    adc #18
    sta ov_by
    lda sh_msb
    lsr a
    lsr a
    lsr a
    cpx #0
    beq :+
    lsr a
:   and #1
    sta ov_bx+1
    lda sh_x+SPN_PAD,x
    clc
    adc #8
    sta ov_bx
    bcc :+
    inc ov_bx+1
:
.endif
    lda #SP_BALL4
    sta sh_ptr
    lda #COL_WHITE
    sta sh_col
    lda sh_mc
    and #$fe
    sta sh_mc
    lda sh_xexp
    and #$fe
    sta sh_xexp
    lda sh_yexp
    and #$fe
    sta sh_yexp
    lda sh_enable
    ora #1
    sta sh_enable
    lda ov_f
moving:
    cmp #OA_FIRST
    bcs hops
    ; avvicinamento alla prima cella
    pha
    lda #0
    jsr cell_x
    sec
    sbc ov_bx
    sta ov_t
    lda #0
    sbc ov_bx+1
    cmp #$80                    ; distanza / 4, con il segno
    ror a
    ror ov_t
    cmp #$80
    ror a
    ror ov_t
    tax
    clc
    lda ov_t
    adc ov_bx
    sta ov_bx
    txa
    adc ov_bx+1
    sta ov_bx+1
    lda #HOP_Y
    sec
    sbc ov_by
    cmp #$80
    ror a
    cmp #$80
    ror a
    clc
    adc ov_by
    sta ov_by
    pla
    tax
    lda ov_by
    sec
    sbc ov_arc,x
    jmp ball
hops:
    sbc #OA_FIRST               ; (C = 1) Y = salto, A = frame del salto
    ldy #$ff
:   iny
    sec
    sbc #OA_HOP
    bcs :-
    adc #OA_HOP
    sta ov_t
    cpy #HOP_N - 1
    bcs last
    ; sulla cella Y: accesa al primo frame; la palla verso la dopo
    tya
    pha
    ldx ov_t
    bne :+
    jsr light
:   pla
    jsr cell_x
    ldx ov_t
    ldy ov_side
    beq rightward
    sec
    sbc ov_hdx,x
    bcs placed                  ; (sempre)
rightward:
    adc ov_hdx,x                ; (C = 0 da cell_x)
placed:
    sta ov_bx
    lda #0
    sta ov_bx+1
    lda #HOP_Y
    sec
    sbc ov_hup,x
    jmp ball
last:
    bne fly
    ldx ov_t
    bne fly
    ; l'ultima lettera: accesa, poi la palla vola via
    tya
    jsr light
    lda #HOP_N - 1
    jsr cell_x
    sta ov_bx
    lda #0
    sta ov_bx+1
    lda #HOP_Y
    sta ov_by
    lda #<-7
    sta ov_vy
fly:
    lda ov_by
    cmp #250
    bcs gone
    clc
    adc ov_vy
    sta ov_by
    inc ov_vy
    inc ov_vy
    lda ov_side
    beq :+
    lda ov_bx                   ; verso il lato di chi ha vinto
    sec
    sbc #5
    sta ov_bx
    bcs blink
    dec ov_bx+1
    bpl blink
    bmi gone
:   lda ov_bx
    clc
    adc #5
    sta ov_bx
    bcc blink
    inc ov_bx+1
blink:
    lda ov_by
    jsr ball
    jmp flash
gone:
    lda sh_enable
    and #$fe
    sta sh_enable
flash:
    ; la scritta lampeggia da OA_LAST + 12 a OA_LAST + 52, 5 frame accesa e 5 di là
    lda ov_f
    sec
    sbc #OA_LAST + 12
    bcc done
    cmp #40
    bcc :+
    bne done
    lda ov_tcol                 ; finito: di nuovo accesa
    bne set
:   ldy #$ff
:   iny
    sec
    sbc #5
    bcs :-
    tya
    lsr a
    lda ov_tcol
    bcs set
    lda #COL_WHITE
    cmp ov_tcol
    bne set
    lda #COL_DGRAY
set:
    ldx #BIG_YOU_WIN_W - 1
:   sta HOP_COLOR,x
    sta HOP_COLOR + 40,x
    dex
    bpl :-
done:
    rts
; palla alla riga A, colonna ov_bx
ball:
    sta sh_y
    lda ov_bx
    sta sh_x
    lda sh_msb
    and #$fe
    ora ov_bx+1
    sta sh_msb
    rts
; lettera A nell'ordine del salto (da destra se ha vinto il destro): accesa (due celle)
light:
    jsr order
    asl a
    tax
    lda ov_tcol
    sta HOP_COLOR,x
    sta HOP_COLOR + 1,x
    sta HOP_COLOR + 40,x
    sta HOP_COLOR + 41,x
    rts
; A = x della palla sulla lettera A nell'ordine del salto (C = 0)
cell_x:
    jsr order
    asl a
    asl a
    asl a
    asl a
    adc #HOP_X
    rts
order:
    ldx ov_side
    beq :+
    eor #$ff
    clc
    adc #HOP_N
:   rts
.endproc
ov_arc: .byte 0, 5, 9, 12, 15, 17, 19, 20, 20, 20, 19, 17, 15, 12, 9, 5   ; 80 u (1 - u)
ov_hdx:  .byte 0, 5, 11         ; dentro un salto: verso la lettera dopo
ov_hup:  .byte 0, 16, 16        ; 72 u (1 - u)
.assert OA_FIRST = 16 .and OA_HOP = 3, error, "YOU WIN: tabelle dei salti"
ov_box_code
.endscope


.segment "OVC"
.scope ovc
; PERFECT: i caratteri della grafica dalla cartuccia (al primo frame, prima della voce), poi
; l'animazione, la voce e il tempo.
.proc scene
    lda copied
    bne :+
    inc copied
    lda #TTL_PERFECT
    jmp title_copy
:
    ov_duel_wins
    jsr ov_stamp
    inc ov_f
    bne :+
    dec ov_f
:
    jmp win_tick
.endproc
.assert scene = OV_MODE, lderror, "PERFECT: la scena non all'inizio della versione"
copied: .byte 0
ov_win_tick

; PERFECT: il timbro (blocchi pieni che si stringono, OA_HOLD frame per grandezza), poi la grafica
; con la scossa, chi ha vinto sotto da OA_WIN, il riflesso da OA_GLINT.
.proc ov_stamp
    lda ov_f
    cmp #3 * OA_HOLD
    bcs stamped
    ldx #$ff                    ; X = f / OA_HOLD, solo al primo frame di ogni grandezza
:   inx
    sec
    sbc #OA_HOLD
    bcs :-
    adc #OA_HOLD
    jne done
    txa
    beq :+
    dex                         ; la grandezza prima torna vuota
    lda #CH_BLANK
    jsr ov_rect
    inx
:   lda #CH_SOLID
    jmp ov_rect
stamped:
    bne shake
    ; la grafica: via l'ultimo timbro, di nuovo la mezzeria che copriva, il riquadro, PERFECT
    ldx #2
    lda #CH_BLANK
    jsr ov_rect
    lda #8
    sta v_row
:   jsr center_line_row
    inc v_row
    lda v_row
    cmp #14
    bne :-
    jsr ov_box
    jsr tp_draw
    lda ov_f
shake:
    sec
    sbc #3 * OA_HOLD
    cmp #OA_SHAKE
    bcs :+
    tax
    lda ov_shx,x               ; la scossa: scroll fine del testo
    ora #$c8
    sta $d016
    lda ov_shy,x
    ora #$18
    sta $d011
    rts
:   bne :+
    lda #$c8
    sta $d016
:   lda ov_f
    cmp #OA_WIN
    bne :+
    ldx bottom
    bmi :+
    ldy #OV_ROW2
    jsr over_big
:   lda ov_f
    sec
    sbc #OA_GLINT
    bcc done
:   cmp #OA_GLINT_P
    bcc :+
    sbc #OA_GLINT_P
    bcs :-
:   cmp #TP_W + TP_H + 2
    bcs done
    ; riflesso: le celle con colonna + riga nella diagonale k - 2 o k - 1, una al frame
    sbc #1                      ; (C = 0)
    jmp tp_colors
done:
    rts
.endproc
ov_shx: .byte 6, 0, 6, 1, 5, 2, 4, 3           ; STAMP_SHAKE + 3 (lo scroll non va sotto 0)
ov_shy: .byte 3, 5, 1, 4, 2, 3, 3, 3
; grandezze del timbro (6 e 4 righe, poi le fasce della grafica): colonna, larghezza, riga, altezza
ov_stcol: .byte 1, 6, TP_COL
ov_stw:   .byte 38, 28, TP_W
ov_strow: .byte 8, 9, TP_ROW
ov_sth:   .byte 6, 4, TP_H - 1

; La grafica di PERFECT (gen/assets.inc, TP_*) dalla riga TP_ROW, con i colori delle fasce.
.proc tp_draw
    lda #TP_ROW
    sta ov_row
    ldx #0
line:
    ldy ov_row
    lda row_lo,y
    clc
    adc #TP_COL
    sta ptr
    lda row_hi,y
    adc #0
    sta ptr+1
    ldy #0
:   lda tp_map,x
    sta (ptr),y
    inx
    iny
    cpy #TP_W
    bne :-
    inc ov_row
    cpx #TP_W * TP_H
    bne line
    lda #$80                    ; (nessuna cella nella diagonale)
.endproc
; (prosegue)
; I colori di PERFECT: quello della sua fascia, in riflesso (bianco, giallo sulla fascia bianca) le
; celle con colonna + riga uguale ad A o ad A + 1.
.proc tp_colors
    sta ov_n
    lda #<TP_COLOR
    sta ptr
    lda #>TP_COLOR
    sta ptr+1
    ldx #0
line:
    lda tp_rowc,x
    cmp #COL_YELLOW
    bne :+
    lda #COL_YELLOW
:   sta ov_cx                   ; la fascia
    eor #COL_WHITE
    beq :+
    lda #COL_WHITE
    bne :++
:   lda #COL_YELLOW
:   sta ov_c0                   ; il riflesso
    stx ov_t
    ldy #TP_W - 1
:   tya
    clc
    adc ov_t
    sec
    sbc ov_n
    cmp #2
    lda ov_cx
    bcs :+
    lda ov_c0
:   sta (ptr),y
    dey
    bpl :--
    lda ptr
    clc
    adc #40
    sta ptr
    bcc :+
    inc ptr+1
:   inx
    cpx #TP_H
    bne line
    rts
.endproc
tp_map:  .byte TP_MAP
tp_rowc: .byte TP_ROWC

; Rettangolo X del timbro pieno del carattere A, del colore della scritta.
.proc ov_rect
    pha
    lda ov_strow,x
    sta ov_row
    lda ov_sth,x
    sta ov_t
    pla
    sta ov_cx
row:
    ldy ov_row
    clc
    lda row_lo,y
    adc ov_stcol,x
    sta ptr
    lda row_hi,y
    adc #0
    sta ptr+1
    ldy ov_stw,x
    dey
    lda ov_cx
:   sta (ptr),y
    dey
    bpl :-
    lda ptr+1
    clc
    adc #>($d800 - SCREEN)
    sta ptr+1
    ldy ov_stw,x
    dey
    lda ov_tcol
:   sta (ptr),y
    dey
    bpl :-
    inc ov_row
    dec ov_t
    bne row
    rts
.endproc

ov_box_code
.endscope

.segment "CODE"
