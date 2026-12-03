; Modalità CHALLENGE (rust/core/src/challenge.rs, schermate come rust/game/src/challenge_ui.rs e il
; MiSTer): da soli contro i 7 avversari della scala, con bonus e racchetta scelti una volta.
; Presentazione dell'avversario, partita NEXT, livello superato o continue (un gettone, stesso
; livello, punti da zero); alla fine iniziali e classifica dei 10 migliori, salvata nella flash
; della cartuccia.
;
; Punti arcade come `Score::on_tick`: colpi, scatti riusciti e SUPER di chi gioca, punti segnati,
; con il moltiplicatore che sale di uno ogni CH_RALLY_STEP colpi dello scambio.
;
; Allenamento (voce OPPONENT del menu, sbloccata dal finale: hi_open): una sola partita contro
; l'avversario di un livello (cg_active = CG_TRAIN), con le sue racchetta, bonus, CPU, velocità e
; punti, dopo la scelta e la presentazione; niente punti arcade, classifica, continue né sfidanti.
; Poi il GAME OVER (con la sua musica) e l'attract.
;
; Duelli vinti di fila dal campione (ch_wins, come Run::wins del PC): "n WINS" dal lato del
; vincitore nel GAME OVER della sfida e dal lato del campione nelle presentazioni dopo.
;
; Nuovo sfidante (challenge_ui.rs): nella presentazione, nella partita
; contro la CPU e nel livello superato (non l'ultimo) entra il giocatore del lato libero con il
; fuoco del suo joystick (porta 2 a sinistra, porta 1 a destra; con i paddle il pulsante del suo
; paddle), se c'è un credito o in Free Play. HERE COMES A NEW CHALLENGER!, poi lo sfidante sceglie
; bonus e racchetta e i due giocano NEXT ai punti e alla velocità del livello. Il vincitore riprende
; il livello dal suo lato (ch_side), con i punti di Score::after_duel; prima il perdente, se era il
; campione e il suo miglior punteggio entra in classifica, mette le iniziali.
;
; OMEGA (omega.s, rust/core/src/challenge.rs): battuto il GUARDIAN con la scala fatta tutta dal
; livello 1 senza continue (ch_clean: lo perdono il continue e lo sfidante che prende il posto) a
; HARD o EXPERT, al posto del finale l'allarme WARNING! (enter_warning), poi la presentazione e la
; partita contro OMEGA, livello CH_OMEGA (le tabelle dei livelli hanno un ottavo posto per lui);
; niente sfidanti né continue. Persa: il finale normale; vinta: i premi di Score::omega_bonus, ALL+
; in classifica (CH_LEVEL_OMEGA), OMEGA nell'allenamento e il JUKEBOX sbloccati (hi_omega, hi_juke,
; salvati nella flash con la classifica) e il finale speciale (ch_omega, ending.s). Le iniziali BAS
; sbloccano il JUKEBOX.

CH_INTRO_FRAMES  = 200          ; 4 s
CH_CLEAR_FRAMES  = 200
CH_CONT_FRAMES   = 500          ; 10 s
CH_INIT_FRAMES   = 1500         ; 30 s
CH_SCORES_FRAMES = 400          ; 8 s
CH_SKIP_FRAMES   = 60           ; prima non si salta (niente salti per sbaglio)
CONT_SKIP_FRAMES = 13           ; continue: Start vale dopo un quarto di secondo (CONTINUE_SKIP_AFTER)
CH_CHAL_FRAMES   = 150          ; HERE COMES A NEW CHALLENGER!: 3 s
CG_LADDER        = 1            ; cg_active: la scala contro la CPU
CG_DUEL          = 2            ; sfida tra il campione e un nuovo sfidante (da quando entra)
CG_TRAIN         = 3            ; allenamento contro un avversario (voce OPPONENT del menu)
JOIN_ROW         = 0            ; invito per lo sfidante
CH_ENTRY         = 8            ; riga della classifica: iniziali (3), punti (4), livello
OPT_CHALLENGE    = 4            ; opt_players

.segment "RODATA"
rung_kind:    .byte T_RUNG_KIND
rung_cpu:     .byte T_RUNG_CPU
rung_speed:   .byte T_RUNG_SPEED
rung_points:  .byte T_RUNG_POINTS
rung_loadout: .byte T_RUNG_LOADOUT
pow10:        .dword 1000000, 100000, 10000, 1000, 100, 10, 1
; lettere delle iniziali, come rust/game/src/challenge_ui.rs: il "!" dopo lo spazio
letters:      .byte "ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789 !"
LETTERS = * - letters

.segment "BSS"
cg_active: .res 1               ; 0 fuori da CHALLENGE, CG_LADDER, CG_DUEL
ch_side:   .res 1               ; lato di chi gioca contro la CPU * 4 (dopo una sfida anche 4)
ch_load:   .res 6               ; bonus di ciascun lato (come pk_chosen): il campione tiene i suoi
ch_kinds:  .res 2               ; racchetta di ciascun lato
ch_loser:  .res 1               ; iniziali del perdente di una sfida, poi riprende il vincitore
ch_wins:   .res 1               ; duelli vinti di fila dal campione (0: nessuno ancora), fino a 99
in_vs:     .res 1               ; presentazione: 1 nello schermo VS (kvs.s, intro_scene), $80 da caricare
.segment "ZEROPAGE"
ch_level:  .res 1
.segment "BSS"
ch_score:  .res 4
ch_best:   .res 4
ch_best_lv: .res 1
ch_rally:  .res 2
ch_before: .res 2               ; punti di chi gioca prima del tick
ch_shown:  .res 4               ; punti e moltiplicatore a schermo in partita
ch_mshown: .res 1
ch_bonus:  .res 4               ; premi del livello (vittoria, partita perfetta)
ch_rank:   .res 1
ch_pos:    .res 1
ch_letter: .res 1
ch_name:   .res 3
ch_hl:     .res 1               ; riga della classifica in evidenza ($ff nessuna)
ch_timer:  .res 2
ch_phase:  .res 1               ; 1-2: schermo da pulire (caratteri, colori), 3: da disegnare
ch_elapsed: .res 1              ; frame dall'inizio della schermata (fino a 255)
ch_more:   .res 1               ; il disegno continua al prossimo frame
ch_digit:  .res 1
ch_go:     .res 1               ; presentazione finita: la partita al prossimo frame (poi le pagine
                                ; delle mosse speciali); $ff: continue scaduto, dopo il GAME OVER
                                ; iniziali o classifica (ch_after)
.segment "ZEROPAGE"
ch_tmp:    .res 4
.segment "BSS"
ch_txt:    .res 8
.segment "LOWBSS"               ; (si vede anche nel modo Ultimax: src/ef.s la scrive da qui)
ch_table:  .res CH_TABLE * CH_ENTRY
hi_tail:   .res 3               ; HI_MAGIC e il controllo, per il salvataggio
hi_open:   .res 1               ; allenamento sbloccato: $00 sì, altro no (HI_OPEN, src/ef.s)
hi_omega:  .res 1               ; OMEGA nell'allenamento: $00 sì (HI_OMEGA)
hi_juke:   .res 1               ; JUKEBOX nel menu: $00 sì (HI_JUKE)
.segment "CPUBSS"               ; (non si azzera all'avvio, come LOWBSS: lo scrive hi_load prima)
hi_next:   .res 1               ; posto della flash del prossimo salvataggio ($80: niente)
.segment "BSS"
win_points: .res 1              ; punti per vincere la partita
bm_cpu:    .res 1               ; livello della CPU e difficoltà della prossima partita
bm_diff:   .res 1

.segment "CODE"

; ------------------------------------------------------------------------------------ scala

; Dalle scelte di NEXT (pick.s, PH_MATCH): la scala dal livello ch_level (il primo: start_game),
; chi gioca a sinistra. L'allenamento (opt_opp) prima carica il file voce del primo livello, che
; lascia player, READY e GO come all'inizio di una scala (il nome dell'avversario, il conto
; alla rovescia): in tre frame, perché la copia e GO non stanno in uno (pk_phase di nuovo
; PH_MATCH; cg_active da 0 a CG_TRAIN, poi i frame del file, VOICE_FRAMES); poi la presentazione.
OMEGA_DIFF = 2                  ; OMEGA da HARD in su (OMEGA_DIFFICULTY del PC)

.proc ch_start
    ldx #CG_LADDER
    lda opt_opp
    beq start
    lda cg_active
    beq load
    lda VOICE_FRAMES
    cmp #2
    beq go_page
    ldx #CG_TRAIN
start:
    stx cg_active
    txa                         ; la scala dal livello 1 (non l'allenamento): può arrivare OMEGA
    and #2
    eor #2
    sta ch_clean
    jsr ch_keep
    lda #0
    sta ch_side
    sta ch_loser
    sta ch_wins
    sta ch_omega
    jsr zero_score
    ldx #3
:   sta ch_best,x
    dex
    bpl :-
    lda #1
    sta ch_best_lv
    jmp enter_intro
load:
    lda #CG_TRAIN
    sta cg_active
    lda rung_kind               ; il file del primo livello (la copia è un caricamento)
    jsr ef_voice
    jsr VOICE_TICK              ; il tema (circa 4.500 cicli)
go_page:
    jsr VOICE_TICK              ; (al secondo frame: GO e gli NMI del player, circa 14.000)
    lda #PH_MATCH
    sta pk_phase
    rts
.endproc

.proc zero_score
    lda #0
    ldx #3
:   sta ch_score,x
    dex
    bpl :-
    rts
.endproc

; La partita del livello: bonus e racchetta di chi gioca dal suo lato (Rung::sides), avversario
; del livello dall'altro, velocità della palla dalla difficoltà del menu (Rung::speed_at), primo ai
; punti del livello (rung_points).
.proc ch_begin
    lda #1
    sta cfg_next
    ; chi gioca: i suoi bonus (ch_load dal lato * 3)
    ldx ch_side
    ldy #0
    txa
    beq :+
    ldy #3
:   lda #3
    sta ch_tmp
:   lda ch_load,y
    sta cfg_loadout,x
    inx
    iny
    dec ch_tmp
    bne :-
    ; la CPU dall'altro lato: quelli del livello
    lda ch_side
    eor #4
    tax
    lda ch_level
    asl a
    adc ch_level                ; livello * 3
    tay
    lda #3
    sta ch_tmp
:   lda rung_loadout,y
    sta cfg_loadout,x
    inx
    iny
    dec ch_tmp
    bne :-
    ; racchette
    lda ch_side
    lsr a
    lsr a
    tay
    ldx ch_side
    lda ch_kinds,y
    sta cfg_kinds,x
    txa
    eor #4
    tax
    ldy ch_level
    lda rung_kind,y
    sta cfg_kinds,x
    jsr ch_rung
    lda #0
    sta ch_rally
    sta ch_rally+1
    lda #1
    sta screen_clear
    jmp begin_match
.endproc

; Partita al livello in corso: CPU, punti per vincere e velocità della palla (speed_at: velocità
; del livello + difficoltà - 1, tra 0 e 3). Anche per la sfida tra due giocatori. La CPU è quella
; del livello spostata dalla difficoltà (Rung::cpu_at): + difficoltà - 1, tra il primo livello di
; CHALLENGE (4) e l'ultimo, oltre il GUARDIAN (P_CPU_LEVELS - 1).
.proc ch_rung
    ldx ch_level
    lda rung_cpu,x
    clc
    adc opt_level
    sec
    sbc #1
    cmp #4
    bcs :+
    lda #4
:   cmp #P_CPU_LEVELS
    bcc :+
    lda #P_CPU_LEVELS - 1
:   sta bm_cpu
    lda rung_points,x
    sta win_points
    lda rung_speed,x
    clc
    adc opt_level
    sec
    sbc #1
    bpl :+
    lda #0
:   cmp #4
    bcc :+
    lda #3
:   sta bm_diff
    rts
.endproc

; Bonus e racchette scelti, di tutti e due i lati, da parte per la scala.
.proc ch_keep
    ldx #5
:   lda pk_chosen,x
    sta ch_load,x
    dex
    bpl :-
    lda cfg_kinds               ; (le racchette scelte: bonus_enter)
    sta ch_kinds
    lda cfg_kinds+4
    sta ch_kinds+1
    rts
.endproc

; La sfida, dopo le scelte dello sfidante (start_next prosegue con i bonus e le racchette scelti
; e begin_match senza CPU): i punti e la velocità del livello.
.proc ch_duel_prep
    jsr ch_keep
    jmp ch_rung
.endproc

; La musica della sfida (dalla scelta, PH_THEME, in un frame a schermo pulito): il tema di un
; avversario a caso (dal tempo, come il seme: non tocca il generatore della partita), dal suo file
; voce come nella presentazione. La copia (circa 60.000 cicli, tre frame fermi) è un caricamento; il
; file del livello torna con la presentazione dopo la sfida, e intanto il player resta lo stesso
; (voice.s). Con lo sfidante entrato nel VS del primo livello il file di quel livello non è ancora
; arrivato (kv_reload, dopo il VS), quindi nemmeno il player al conto e GO: allora si prende quel
; file e i suoi primi tre frame (il tema, poi la copia a VOICE_GO, voice.s: COPY_AT).
.proc ch_duel_theme
    lda VOICE_COUNT
    cmp #$4c                    ; JMP: il player c'è
    beq any
    lda rung_kind
    jsr ef_voice
    ldx #3
:   txa
    pha
    jsr VOICE_TICK
    pla
    tax
    dex
    bne :-
    beq stop                    ; (sempre)
any:
    lda $dc04
    eor frame_count
    and #$7f
:   cmp #KINDS
    bcc :+
    sbc #KINDS
    bcs :-
:   jsr ef_voice
    ; la pagina degli NMI del player e GO (a metà della scala c'è il conto con le voci): la
    ; scelta della racchetta, in bitmap, l'ha coperta
    lda #$80 + >(VOICE_GO - WIN_RUN)
    sta ef_src+2
    lda #WIN_BANK
    ldx #1
    ldy #>VOICE_GO
    jsr ef_copy
    jsr VOICE_TICK              ; primo frame del file: il tema a THEME_BASE
stop:
    jsr VOICE_STOP              ; A = SID_SONG_THEME
    sta match_song
    rts
.endproc

; Dopo il tick: punti arcade (Score::on_tick) di chi gioca, dal lato ch_side; non nella sfida.
; Solo nella scala (cg_active = CG_LADDER: lo guarda play_scene).
.proc ch_tick
    lda events
    and #EV_HIT | EV_BOOST | EV_SUPER
    beq points
    inc ch_rally
    bne :+
    inc ch_rally+1
    bne :+
    dec ch_rally                ; satura a $FFFF
    dec ch_rally+1
:   ; chi ha colpito: la palla ora si allontana da lui (vx > 0: il sinistro, se no il destro)
    ldy #4
    lda ball_vx+3
    bmi :+
    ora ball_vx+2
    ora ball_vx+1
    ora ball_vx
    beq :+
    ldy #0
:   cpy ch_side
    bne points
    jsr mult
    ldy #CH_HIT
    jsr add_mult
    lda events
    and #EV_BOOST
    beq :+
    lda #CH_BOOST
    jsr add_a
:   lda events
    and #EV_SUPER
    beq points
    lda #CH_SUPER
    jsr add_a
points:
    lda events
    and #EV_SCORE
    beq done
    ; solo se i punti di chi gioca sono saliti (score > prima, 16 bit)
    ldx ch_side
    lda ch_before
    cmp score,x
    lda ch_before+1
    sbc score+1,x
    bcs :+
    jsr mult
    ldy #CH_POINT
    jsr add_mult
:   lda #0
    sta ch_rally
    sta ch_rally+1
done:
    ldx ch_side
    lda score,x
    sta ch_before
    lda score+1,x
    sta ch_before+1
    rts
.endproc

; A = moltiplicatore dello scambio: 1 + colpi / CH_RALLY_STEP, al massimo CH_MAX_MULT.
.proc mult
    lda ch_rally+1
    bne max
    lda ch_rally
    lsr a
    lsr a
    clc
    adc #1
    cmp #CH_MAX_MULT
    bcc :+
max:
    lda #CH_MAX_MULT
:   rts
.endproc

; Punti += Y * A (A <= 8).
.proc add_mult
    tax
:   tya
    jsr add_a
    dex
    bne :-
    rts
.endproc

; Punti += A.
.proc add_a
    clc
    adc ch_score
    sta ch_score
    bcc :+
    inc ch_score+1
    bne :+
    inc ch_score+2
    bne :+
    inc ch_score+3
:   rts
.endproc

; Punti += ch_tmp (16 bit).
.proc add_tmp
    clc
    lda ch_score
    adc ch_tmp
    sta ch_score
    lda ch_score+1
    adc ch_tmp+1
    sta ch_score+1
    bcc :+
    inc ch_score+2
    bne :+
    inc ch_score+3
:   rts
.endproc

; Miglior punteggio della sessione (va in classifica) con il livello A raggiunto.
.proc remember
    tax
    lda ch_best+3
    cmp ch_score+3
    bne :+
    lda ch_best+2
    cmp ch_score+2
    bne :+
    lda ch_best+1
    cmp ch_score+1
    bne :+
    lda ch_best
    cmp ch_score
:   bcs done                    ; best >= score
    ldy #3
:   lda ch_score,y
    sta ch_best,y
    dey
    bpl :-
    stx ch_best_lv
done:
    rts
.endproc

; Fine di una partita CHALLENGE (dopo il GAME OVER): livello superato o continue; dopo la sfida
; riprende il vincitore.
.proc ch_after
    lda ch_go                   ; continue scaduto (cont_over): iniziali o classifica
    bmi ch_finish
    lda cg_active
    cmp #CG_DUEL
    bcc ladder
    bne train
    jmp duel_over
train:
    lda #0                      ; allenamento finito: l'attract
    sta cg_active
    jmp go_title
ladder:
    ldx ch_side
    txa
    eor #4
    tay
    lda score,x
    cmp score,y
    beq lost
    bcs won
lost:
    lda ch_level                ; contro OMEGA niente continue: il finale normale, ALL in classifica
    cmp #CH_OMEGA
    bcc :+
    lda #CH_LEVELS + 1
    jsr remember
    jmp end_enter
:   jmp enter_cont
won:
    jmp enter_clear
.endproc

; Fine della scala: le iniziali se il miglior punteggio entra in classifica.
.proc ch_finish
    lda #0
    sta cg_active
    jsr table_rank
    sta ch_rank
    cmp #CH_TABLE
    bcs :+
    jmp enter_initials
:   lda #$ff
    sta ch_hl
    jmp enter_scores
.endproc

; A = posizione di ch_best in classifica (CH_TABLE se non entra): la prima riga con meno punti.
.proc table_rank
    ldx #0
    ldy #0                      ; Y = X * 8: punti della riga da ch_table + 3,y (4 byte)
row:
    lda ch_best+3
    cmp ch_table+6,y
    bne :+
    lda ch_best+2
    cmp ch_table+5,y
    bne :+
    lda ch_best+1
    cmp ch_table+4,y
    bne :+
    lda ch_best
    cmp ch_table+3,y
    beq next
:   bcs found                   ; best > riga
next:
    tya
    clc
    adc #CH_ENTRY
    tay
    inx
    cpx #CH_TABLE
    bne row
found:
    txa
    rts
.endproc

; ------------------------------------------------------------------------------------ schermate

; Prepara una schermata della scala: scena A, durata in X:Y frame; lo schermo si pulisce e si
; disegna nei tre frame dopo (ch_phase).
.proc ch_screen
    sta state
    stx ch_timer
    sty ch_timer+1
    lda #$c8                    ; lo scroll e la priorità degli sprite di sempre (le scosse e il
    sta $d016                   ; TITAN della presentazione)
    lda #0
    sta $d01b
    sta sh_enable
    sta sh_bg
    lda #MODE_OFF               ; spento finché lo schermo di testo è pulito (ch_phases): lo schermo di
    sta sh_mode                 ; prima non si vede, nemmeno nel frame senza scena dell'NTSC
    lda #1
    sta ch_phase
    lda #0
    sta ch_elapsed
    rts
.endproc

; Fasi comuni: C = 1 se il frame è servito a pulire o disegnare (A = routine di disegno in ptr2).
.proc ch_phases
    lda ch_phase
    beq none
    cmp #3
    bcs draw
    ; lo schermo in due frame (insieme non ci stanno nel frame NTSC con la musica): prima i
    ; caratteri, che lo vuotano, poi i colori, che a schermo vuoto non si vedono
    inc ch_phase
    lsr a                       ; C = 1 alla fase 1
    bcc colors
    jmp clear_screen            ; (C resta 1)
colors:
    lda #COL_WHITE
    jsr clear_colors
    lda #MODE_TEXT              ; pulito: si accende
    sta sh_mode
    sec
    rts
draw:
    lda #0
    sta ch_more
    jsr jmp_ptr2
    lda ch_more                 ; da finire al prossimo frame
    bne :+
    sta ch_phase
:   sec
    rts
none:
    ; tempo
    lda ch_timer
    bne :+
    dec ch_timer+1
:   dec ch_timer
    inc ch_elapsed
    bne :+
    dec ch_elapsed
:   clc
    rts
.endproc

.proc jmp_ptr2
    jmp (ch_draw)
.endproc

; C = 1 se il tempo è finito.
; Niente continue: GAME OVER, la partita è finita davvero (con la sua musica e per il suo tempo,
; come quello sopra la partita), poi iniziali o classifica (cont_scene, ch_finish).
; Continue scaduto: il GAME OVER animato della fine partita (play.s) da solo, come in singolo (niente
; voce), su uno schermo vuoto e con il bordo nero; si scrive subito (ov_at), poi la chiusura da
; televisore e il nero; dopo, iniziali o classifica (ch_after, con ch_go = $ff). La musica è quella
; del GAME OVER.
.proc cont_over
    dec ch_go                   ; ($ff: enter_cont lo azzera)
    lda #1
    sta m_players
    jsr clear_screen
    jsr enter_over
    lda #OA_TYPE1
    sta ov_at
    lda #0
    sta sh_enable
    sta sh_brd
    lda #SID_SONG_GAME_OVER
    jmp sid_song
.endproc

.proc ch_timeout
    lda ch_timer
    ora ch_timer+1
    bne :+
    sec
    rts
:   clc
    rts
.endproc

; C = 1 se si può saltare la schermata (passato il primo secondo) e chi gioca preme Start.
.proc ch_skip
    lda ch_elapsed
    cmp #CH_SKIP_FRAMES
    bcc no
    jmp champ_start
no:
    clc
    rts
.endproc

; Numero ch_tmp (32 bit) in ch_txt: 7 cifre ASCII e lo 0 finale.
.proc num7
    ldx #0                      ; cifra
    ldy #0                      ; indice in pow10
digit:
    lda #'0'
    sta ch_txt,x
sub:
    lda ch_tmp
    sec
    sbc pow10,y
    sta m_lo
    lda ch_tmp+1
    sbc pow10+1,y
    sta m_t
    lda ch_tmp+2
    sbc pow10+2,y
    sta m_b
    lda ch_tmp+3
    sbc pow10+3,y
    bcc next
    sta ch_tmp+3
    lda m_b
    sta ch_tmp+2
    lda m_t
    sta ch_tmp+1
    lda m_lo
    sta ch_tmp
    inc ch_txt,x
    jmp sub
next:
    iny
    iny
    iny
    iny
    inx
    cpx #7
    bne digit
    lda #0
    sta ch_txt+7
    rts
.endproc

; Punti (ch_score) come 7 cifre alla colonna X, riga Y.
.proc print_score
    lda ch_score
    sta ch_tmp
    lda ch_score+1
    sta ch_tmp+1
    lda ch_score+2
    sta ch_tmp+2
    lda ch_score+3
    sta ch_tmp+3
.endproc
; ch_tmp come 7 cifre alla colonna X, riga Y (prosegue da print_score).
.proc print_tmp
    stx v_col
    sty v_row
    jsr num7
    lda #<ch_txt
    sta ptr2
    lda #>ch_txt
    sta ptr2+1
    ldx v_col
    ldy v_row
    jmp print_str
.endproc

; --- presentazione dell'avversario

; La presentazione (enter_intro, in story.s, passa prima dalla scheda dell'avversario). Dalla 4.8
; gli avversari della scala vanno subito allo schermo VS (kvs.s), che dice anche il nome; OMEGA ha
; prima la parte a celle con la sua voce (intro.s).
.proc intro_now
    ldx ch_level
    cpx #CH_OMEGA
    bcs omega
    lda #0
    sta sh_bg
    lda #SID_SONG_INTRO
    jsr sid_song
    jmp vs_duel                 ; (come la sfida)
omega:
    lda #OM_BANK - VOICE_BANK0  ; il file voce di OMEGA dalla cartuccia (src/ef.s), nel suo banco
    jsr ef_voice
    ; e il codice della presentazione (intro.s): la parte comune, poi l'entrata di OMEGA (come per
    ; un tipo 7, nel suo banco)
    lda #IN_SRC
    sta ef_src+2
    lda #IN_BANK
    ldx #4
    ldy #>IN_RUN
    jsr ef_copy
    lda #INV_SRC + 2 * OMEGA_KIND
    sta ef_src+2
    lda #OM_BANK
    ldx #2
    ldy #>INV_RUN
    jsr ef_copy
    lda #>om_s0                 ; la prima sezione della sua canzone, che VOICE_STOP dà (le altre le
    sta ef_src+2                ; copia la partita, om_tick)
    lda #OM_BANK
    ldx #(om_s1 - om_s0) / 256
    ldy #>THEME_BASE
    jsr ef_copy
    lda #1                      ; (sopra le tabelle dei quadrati: math_step non le rifà fino a
    sta math_ready              ; IN_DONE, intro.s)
    lda #0
    sta ch_go
    sta in_vs
    lda #<in_draw
    sta ch_draw
    lda #>in_draw
    sta ch_draw+1
    lda #SID_SONG_INTRO
    jsr sid_song
    lda #ST_INTRO
    ldx #<CH_INTRO_FRAMES
    ldy #>CH_INTRO_FRAMES
    jmp ch_screen
.endproc

.proc intro_scene
    lda ch_go
    beq intro
    ; la partita, dopo il codice delle mosse speciali dalla cartuccia, una pagina per frame (al
    ; suo posto ci sono stati la presentazione o il GAME OVER), e con le tabelle dei quadrati
    ; pronte (sotto c'era l'entrata dell'avversario, intro.s)
    cmp #SM_PAGES + 1
    bcs begin
    inc ch_go
    sbc #0                      ; (C = 0) pagina ch_go - 1
    jmp sm_page
begin:
    lda math_ready
    beq wait
    lda ch_go                   ; un frame dopo: l'ultimo pezzo di math_step (circa 12.000 cicli)
    cmp #SM_PAGES + 2           ; e begin_match non stanno nello stesso frame
    bcs :+
    inc ch_go
wait:
    rts
:   lda cg_active               ; dopo lo schermo VS della sfida, la sfida (pick.s)
    cmp #CG_DUEL
    bne :+
    jmp start_next
:   jmp ch_begin
intro:
    lda in_vs                   ; lo schermo VS (kvs.s): il file voce non c'è più
    beq :++
    bmi :+
    jmp KV_RUN + 3
:   jmp vs_load
:   jsr VOICE_TICK              ; la voce, 0,5 s dopo il primo frame
    jsr ch_phases
    bcs done
    lda ch_elapsed              ; né sfidante né salto nel frame in cui il file voce del primo
    cmp #2                      ; livello copia GO (circa 14.000 cicli): il disegno ora finisce
    bcc done                    ; prima di quel frame
    jsr ch_join                 ; nuovo sfidante
    bcc :+
    jsr VOICE_STOP
    jsr math_invalidate         ; (sotto le tabelle c'è l'entrata, intro.s)
    jmp enter_challenger
:   jsr in_tick                 ; l'entrata dell'avversario (intro.s)
    jsr join_hint
    jsr ch_skip
    bcs go
    jsr ch_timeout
    bcc done
go:
    ; la partita: schermo pulito qui, partita al prossimo frame (poi le immagini degli effetti
    ; prendono il posto del file voce, non della parte che resta); con il file voce la musica è il
    ; tema dell'avversario, che il file ha già copiato a THEME_BASE (senza file VOICE_STOP è un
    ; RTS: resta A = 0, silenzio)
    lda in_inval                ; saltata prima che le tabelle dei quadrati si rifacessero
    bne :+                      ; (intro.s, in_tick)
    jsr math_invalidate
:   lda #0
    sta sh_enable               ; (gli sprite della presentazione)
    sta $d01b
    jsr VOICE_STOP
    sta match_song
    inc ch_go
    lda #COL_WHITE
    jmp clear_text
done:
    rts
.endproc

intro_go = intro_scene::go

; Lo schermo VS della presentazione (kvs.s), finita la voce: da in_tick, il prossimo frame (vs_load).
.proc vs_enter
    lda #$80
    sta in_vs
    rts
.endproc

; Lo schermo VS (kvs.s) come una presentazione: la sfida, finite le scelte (alla fine carica il
; tema della sfida, poi la partita: intro_scene, start_next), e dalla 4.8 gli avversari della scala
; (intro_now).
.proc vs_duel
    lda #ST_INTRO
    sta state
    lda #0
    sta ch_go
    sta ch_phase
    sta ch_elapsed
    jmp vs_enter
.endproc

; Il codice del VS dalla cartuccia al posto di quello della presentazione (INCODE), in un frame suo
; (4 pagine, circa 15.000 cicli), poi il suo inizio.
.proc vs_load
    lda #$80
    sta ef_src+2
    lda #KV_BANK
    ldx #4
    ldy #>KV_RUN
    jsr ef_copy
    jmp KV_RUN
.endproc

; --- livello superato

.proc enter_clear
    ; premi: vittoria (1000 * livello) e partita perfetta (2000 * livello) se l'avversario è a 0
    ldx ch_level
    inx
    stx ch_tmp+2
    lda ch_side                 ; punti della CPU: 0 per la partita perfetta
    eor #4
    tax
    lda score,x
    sta ch_tmp+3
    lda #0
    sta ch_bonus
    sta ch_bonus+1
    sta ch_bonus+2
    sta ch_bonus+3
:   clc
    lda ch_bonus
    adc #<CH_WIN
    sta ch_bonus
    lda ch_bonus+1
    adc #>CH_WIN
    sta ch_bonus+1
    lda ch_tmp+3
    bne :+
    clc
    lda ch_bonus+2
    adc #<CH_PERFECT
    sta ch_bonus+2
    lda ch_bonus+3
    adc #>CH_PERFECT
    sta ch_bonus+3
:   dec ch_tmp+2
    bne :--
    lda ch_level                ; OMEGA (Score::omega_bonus): la vittoria vale CH_OMEGA_POINTS, la
    cmp #CH_OMEGA               ; partita perfetta come un ottavo livello (il conto qui sopra)
    bcc :+
    lda #<CH_OMEGA_POINTS
    sta ch_bonus
    lda #>CH_OMEGA_POINTS
    sta ch_bonus+1
:   lda ch_bonus
    sta ch_tmp
    lda ch_bonus+1
    sta ch_tmp+1
    jsr add_tmp
    lda ch_bonus+2
    sta ch_tmp
    lda ch_bonus+3
    sta ch_tmp+1
    jsr add_tmp
    ; livello raggiunto: il prossimo, 8 a scala finita (ALL), 9 con OMEGA battuto (ALL+)
    lda ch_level
    clc
    adc #2
    jsr remember
    ; l'ultimo avversario: il finale (ending.s), o l'allarme di OMEGA se la scala è stata fatta
    ; tutta, senza continue, a HARD o EXPERT (omega_open del PC)
    lda ch_level
    cmp #CH_LEVELS - 1
    bne :+
    lda ch_clean
    beq end_enter
    lda opt_level
    cmp #OMEGA_DIFF
    bcc end_enter
    jmp enter_warning
:
    jsr cl_draw
    lda #SID_SONG_CLEAR
    jsr sid_song
    lda #ST_CLEAR
    ldx #<CH_CLEAR_FRAMES
    ldy #>CH_CLEAR_FRAMES
    jmp ch_screen
.endproc

; Il finale di CHALLENGE (ending.s): la sua prima pagina dalla cartuccia, poi lei copia il resto.
; Arrivarci sblocca per sempre l'allenamento: la prima volta lo si salva subito nella flash, con la
; classifica (hi_save: circa 1 ms, o 1 s se il settore va cancellato, a schermo fermo).
.proc end_enter
    lda hi_open
    beq :+
    lda #0
    sta hi_open
    jsr hi_save
:    lda #$80
    sta ef_src+2
    lda #END_BANK
    ldx #1
    ldy #>END_RUN
    jsr ef_copy
    jmp end_init
.endproc

; --- livello superato e continue: disegno e scena nella cartuccia

; Disegno e scena delle schermate del livello superato e del continue (e di OMEGA battuto) stanno
; nella cartuccia, nel file del finale dopo i titoli (segmento CLCODE, area ENDI di paddws.cfg), e
; girano nel secondo schermo, libero dopo il GAME OVER (la presentazione dopo ci copia la sua parte
; comune, il GAME OVER il suo codice). La copia (CL_PAGES pagine, circa 3.800 cicli l'una) è il
; disegno del primo frame dopo quello che pulisce lo schermo (cl_load, ch_draw); il disegno vero
; al frame dopo, quando la scena (cl_scene) comincia a girare.
CL_RUN   = SCREEN2
CL_OFF   = TTL_OFF + $0200 + TTL_PAGES * 256
CL_BANK  = END_BANK + CL_OFF / $2000
CL_SRC   = $80 + (CL_OFF .mod $2000) / 256
CL_PAGES = 3
.import __CLCODE_RUN__, __CLCODE_SIZE__
.assert __CLCODE_RUN__ = CL_RUN .and __CLCODE_SIZE__ <= CL_PAGES * 256, lderror, "livello superato e continue: codice fuori posto o oltre CL_PAGES"
.assert (CL_OFF .mod $2000) + CL_PAGES * 256 <= $2000 .and CL_OFF / $2000 = TTL_OFF / $2000, error, "livello superato e continue oltre il banco"

; La schermata la disegna CLCODE (ch_draw: prima la copia).
.proc cl_draw
    lda #<cl_load
    sta ch_draw
    lda #>cl_load
    sta ch_draw+1
    rts
.endproc

.proc cl_load
    lda #CL_SRC
    sta ef_src+2
    lda #CL_BANK
    ldx #CL_PAGES
    ldy #>CL_RUN
    jsr ef_copy
    lda #<CL_RUN
    sta ch_draw
    lda #>CL_RUN
    sta ch_draw+1
    inc ch_more
    rts
.endproc

; Un frame delle schermate di CLCODE: le fasi, poi la scena (state dice quale).
.proc cl_scene
    jsr ch_phases
    bcs :+
    jmp CL_RUN + 3
:   rts
.endproc

; --- nuovo sfidante

; X = lato di chi gioca (0 sinistro, 1 destro).
.proc champ_joy
    lda ch_side
    lsr a
    lsr a
    tax
    rts
.endproc

; C = 1 se chi gioca (lato ch_side) preme Start: il suo fuoco, RETURN, SPAZIO o 1. Il fuoco del
; lato libero è dello sfidante.
.proc champ_start
    jsr champ_joy
    lda fire_edge,x
    beq :+
    sec
    rts
:   jmp start_keys
.endproc

; Gettone (tasto 5) e Start dello sfidante, il fuoco del lato libero (con i paddle il pulsante del
; suo paddle): C = 1 se entra, con un credito che si consuma o in Free Play.
.proc ch_join
    jsr no_join                 ; nell'allenamento e contro OMEGA non entra nessuno
    beq no
    lda #KEY_5
    jsr key_pressed
    bcc start
    lda opt_free
    bne start
    lda credits
    cmp #MAX_CREDITS
    bcs start
    inc credits
    lda state                   ; in partita l'effetto passa da fx_pend (con quelli del tick: frame_music)
    cmp #ST_PLAY
    bne :+
    lda fx_pend
    ora #EV_COIN
    sta fx_pend
    jmp start
:   lda #EV_COIN
    jsr sid_fx
start:
    jsr champ_joy
    txa
    eor #1
    tax
    lda fire_edge,x
    beq no
    lda opt_free
    bne yes
    lda credits
    beq no
    dec credits
yes:
    sec
    rts
no:
    clc
    rts
.endproc

; Z = 1 se non può entrare uno sfidante: nell'allenamento e contro OMEGA.
.proc no_join
    lda ch_level
    cmp #CH_OMEGA
    beq :+
    lda cg_active
    cmp #CG_TRAIN
:   rts
.endproc

; Nella partita contro la CPU (anche nel conto alla rovescia): C = 1 se è entrato uno sfidante. La
; partita si interrompe, i punti arcade fatti restano a chi gioca.
.proc ch_join_match
    lda cg_active
    cmp #CG_LADDER
    bne no
    jsr ch_join
    bcc no
    lda ch_level
    clc
    adc #1
    jsr remember
    jsr enter_challenger
    sec
    rts
no:
    clc
    rts
.endproc

; Invito per lo sfidante, a tratti, in alto sul lato libero: P2 PRESS START (o P1), INSERT COIN
; senza crediti (draw_join_hint del PC).
.proc join_hint
    jsr no_join                 ; (nell'allenamento e contro OMEGA niente)
    bne :+
    rts
:   ldx #25                     ; colonna: il lato libero è a destra
    lda ch_side
    beq :+
    ldx #1
:   stx ch_tmp+3
    ldy #0
    lda frame_count
    and #$20
    beq :+
    ldy #2
    lda opt_free
    ora credits
    bne :+
    ldy #4
:   sty ch_tmp+2
    lda join_texts,y
    sta ptr2
    lda join_texts+1,y
    sta ptr2+1
    ldy #JOIN_ROW
    jsr print_str
    lda ch_tmp+2
    beq color
    ldx ch_tmp+3                ; P1 o P2: il numero del lato libero
    inx
    lda #'2'
    ldy ch_side
    beq :+
    lda #'1'
:   ldy #JOIN_ROW
    sty v_row
    jsr put_ascii
color:
    lda #JOIN_LEN
    sta v_n
    ldy ch_tmp+3
    ldx #JOIN_ROW
    lda #COL_GRAY
    jmp color_span
.endproc

join_texts:   .word s_join_off, s_join_start, s_join_coin
s_join_off:   .byte "              ", 0
s_join_start: .byte "P  PRESS START", 0
s_join_coin:  .byte "P  INSERT COIN", 0
JOIN_LEN = 14

; HERE COMES A NEW CHALLENGER! (Challenger del PC): la scala si ferma, il jingle della presentazione
; riparte da capo; dopo 3 secondi lo sfidante sceglie bonus e racchetta.
.proc enter_challenger
    lda #CG_DUEL
    sta cg_active
    lda #<draw_challenger
    sta ch_draw
    lda #>draw_challenger
    sta ch_draw+1
    lda #0
    jsr sid_song
    lda #SID_SONG_INTRO
    jsr sid_song
    lda #EV_BOOST
    jsr sid_fx
    lda #ST_CHALLENGER
    ldx #<CH_CHAL_FRAMES
    ldy #>CH_CHAL_FRAMES
    jmp ch_screen
.endproc

CHAL_BAND0 = 5                  ; bande piene in alto e in basso
CHAL_BAND1 = 19
CHAL_ROW0  = 9                  ; la targa (TC_H righe)
CHAL_ROW2  = 16                 ; chi sfida e punti
CHAL_COL   = (40 - TC_W) / 2
.assert CHAL_ROW0 + TC_H < CHAL_ROW2, error, "targa sopra la riga di chi sfida"

; Titoli disegnati nel file del finale (paddws.cfg, ENDG e ENDH), dopo le iniziali: il codice della
; targa (CHCODE, due pagine, gira nel secondo schermo), poi gen/titles.bin (tools/gen_c64_assets.py:
; una pagina per nome, una per PERFECT, due per i caratteri della targa).
TTL_OFF  = INI_OFF + $0400
TTL_BANK = END_BANK + TTL_OFF / $2000
CHC_SRC  = $80 + (TTL_OFF .mod $2000) / 256
TTL_SRC  = CHC_SRC + 2
CHC_RUN  = SCREEN2
.import __CHCODE_RUN__, __CHCODE_SIZE__, __TITLES_LOAD__, __TITLES_SIZE__
.assert __CHCODE_RUN__ = CHC_RUN .and __CHCODE_SIZE__ <= $200, lderror, "targa: codice fuori posto"
.assert __TITLES_LOAD__ = $8000 + (TTL_OFF .mod $2000) + $200 .and __TITLES_SIZE__ = TTL_PAGES * 256, lderror, "titoli fuori posto"
.assert (TTL_OFF .mod $2000) + $200 + TTL_PAGES * 256 <= $2000 .and TTL_OFF / $2000 = (INI_OFF / $2000), error, "titoli oltre il banco"

; La pagina A di titles.bin (TTL_NAMES + tipo, TTL_PERFECT) nei caratteri da TN_FIRST: un nome
; o PERFECT, su uno schermo dove quei caratteri non ci sono (circa 3.800 cicli; mai durante una voce).
.proc title_copy
    clc
    adc #TTL_SRC
    sta ef_src+2
    lda #TTL_BANK
    ldx #1
    ldy #>(CHARSET + 8 * TN_FIRST)
    jmp ef_copy
.endproc

; Disegno in tre frame (ch_more; ch_elapsed, fermo finché si disegna, conta i passi): i caratteri
; della targa dalla cartuccia (sulle lettere 2x: le scelte dello sfidante, subito dopo, le rifanno),
; il suo codice nel secondo schermo (libero: dopo la targa le scelte e la partita ci ricopiano le
; mosse speciali), poi la targa, le bande e chi sfida.
.proc draw_challenger
    ldx ch_elapsed
    cpx #2
    beq draw
    inc ch_elapsed
    inc ch_more
    lda chal_src,x
    cpx #0                      ; l'allarme di OMEGA: i caratteri di WARNING!
    bne :+
    ldy ch_level
    cpy #CH_OMEGA
    bcc :+
    lda #TTL_SRC + TTL_WARN
:   sta ef_src+2
    ldy chal_dst,x
    lda #TTL_BANK
    ldx #2
    jmp ef_copy
draw:
    jsr CHC_RUN                 ; targa e sprite del rosso
    ldy #CHAL_BAND0
    jsr solid_row
    ldy #CHAL_BAND1
    jsr solid_row
    jsr print_at
    .byte 6, CHAL_ROW2, "P  VS CHAMPION   FIRST TO", 0
    lda #'2'                    ; lo sfidante: P2 se chi gioca è a sinistra
    ldy ch_side
    beq :+
    lda #'1'
:   ldx #7
    ldy #CHAL_ROW2
    sty v_row
    jsr put_ascii
    ldx ch_level
    lda rung_points,x
    ldx #32
    ldy #CHAL_ROW2
    jsr print_points
    jmp challenger_colors
.endproc
chal_src: .byte TTL_SRC + TTL_PLATE, CHC_SRC
chal_dst: .byte >(CHARSET + 8 * TC_FIRST), >CHC_RUN

; Lampeggio: le bande giallo e grigio.
.proc challenger_colors
    lda frame_count
    lsr a
    lsr a
    lsr a
    and #1
    sta ch_tmp+3
    tax
    lda chal_col_a,x
    ldy #CHAL_BAND0
    jsr color_row
    ldx ch_tmp+3
    lda chal_col_b,x
    ldy #CHAL_BAND1
    jmp color_row
.endproc

chal_col_a: .byte COL_YELLOW, COL_GRAY      ; banda alta
chal_col_b: .byte COL_GRAY, COL_YELLOW      ; banda bassa

; --- l'allarme di OMEGA (Warning del PC)

; Battuto il GUARDIAN con la scala fatta tutta (enter_clear): schermo nero e la targa WARNING!
; che lampeggia (CHCODE, come la targa del nuovo sfidante: draw_challenger la disegna, chc::warn
; la fa lampeggiare), con la canzone del continue come sirena; poi la presentazione di OMEGA, il
; livello CH_OMEGA. Il premio del GUARDIAN è già nel punteggio (sul PC aspetta il finale).
WARN_FRAMES = ST_WARNING_FRAMES ; 5,5 s (WARNING_SECONDS, story.json): con le righe della storia
.proc enter_warning
    lda #0                      ; le righe della storia sotto la targa (warn_lines, story.s)
    sta wl_pos
    sta wl_acc
    inc ch_level                ; (CH_OMEGA)
    lda #<draw_challenger
    sta ch_draw
    lda #>draw_challenger
    sta ch_draw+1
    lda #SID_SONG_CONTINUE
    jsr sid_song
    lda #ST_WARNING
    ldx #<WARN_FRAMES
    ldy #>WARN_FRAMES
    jmp ch_screen
.endproc

.proc warn_scene
    jsr ch_phases
    bcs :+
    jmp chc_warn
:   rts
.endproc

.proc challenger_scene
    jsr ch_phases
    bcs done
    jsr ch_timeout              ; (prima: nel frame dell'uscita i colori no, c'è la copia della
    bcs leave                   ; scelta, 4 pagine)
    jmp challenger_colors
leave:
    jsr CHC_RUN + 3             ; via gli sprite della targa
    jmp pick_challenger
done:
    rts
.endproc

; Riga Y piena (CH_SOLID), del colore che ha.
.proc solid_row
    lda row_lo,y
    sta ptr
    lda row_hi,y
    sta ptr+1
    ldy #39
    lda #CH_SOLID
:   sta (ptr),y
    dey
    bpl :-
    rts
.endproc

; Punti A (una o due cifre) alla colonna X, riga Y.
.proc print_points
    cmp #10
    bcc :+
    jmp print_num2
:   adc #'0'
    sty v_row
    jmp put_ascii
.endproc

; Fine della sfida (duel_over del PC, dopo il GAME OVER): vince chi ha più punti (a parità il
; destro). Il vincitore riprende il livello in corso con Score::after_duel punti: il campione i
; suoi più il premio, lo sfidante il premio. Se vince lo sfidante, prima il campione mette le
; iniziali se il suo miglior punteggio entra in classifica.
.proc duel_over
    lda #CG_LADDER
    sta cg_active
    ldx #4
    lda score+4
    cmp score
    bcs :+
    ldx #0
:   jsr wins_after              ; duelli vinti di fila
    sta ch_wins
    cpx ch_side
    bne challenger
    jsr add_duel_bonus
    jmp duel_resume
challenger:
    jsr table_rank
    sta ch_rank
    cmp #CH_TABLE
    bcs :+
    lda #1
    sta ch_loser
    jmp enter_initials
:   jsr duel_takeover
.endproc
; Il vincitore riprende il livello dalla presentazione (prosegue da duel_over).
.proc duel_resume
    lda ch_level
    clc
    adc #1
    jsr remember
    jmp enter_intro
.endproc

; Ha vinto lo sfidante: gioca lui, dal suo lato, da 0 punti più il premio (prosegue in
; add_duel_bonus); il suo miglior punteggio della sessione riparte da zero.
.proc duel_takeover
    lda ch_side
    eor #4
    sta ch_side
    jsr zero_score              ; A = 0
    sta ch_clean                ; (lo sfidante non ha fatto la scala dal livello 1: niente OMEGA)
    ldx #3
:   sta ch_best,x
    dex
    bpl :-
    lda #1
    sta ch_best_lv
.endproc
; Punti += premio della sfida, Score::duel_bonus: CH_WIN * (livello + 1).
.proc add_duel_bonus
    ldx ch_level
    inx
    lda #0
    sta ch_tmp
    sta ch_tmp+1
:   clc
    lda ch_tmp
    adc #<CH_WIN
    sta ch_tmp
    lda ch_tmp+1
    adc #>CH_WIN
    sta ch_tmp+1
    dex
    bne :-
    jmp add_tmp
.endproc

; A = duelli vinti di fila dopo una sfida vinta dal lato X * 4 (Run::wins_after del PC): il
; campione ne aggiunge uno (fino a 99), lo sfidante che vince comincia da 1. X resta.
.proc wins_after
    lda #1
    cpx ch_side
    bne done
    lda ch_wins
    cmp #99
    bcs done
    adc #1                      ; (C = 0)
done:
    rts
.endproc

; "n WINS" (n = A, da 1 a 99) alla riga Y, dal lato X * 4: a sinistra dalla colonna 1, a destra
; fino alla 38; nel colore di chi ha vinto in NEXT (giallo, scambiato dall'easter egg).
.proc print_wins
    sty v_row
    stx ch_tmp+3
    ldy #0
    cmp #10
    bcc one
:   iny                         ; decine
    sbc #10
    cmp #10
    bcs :-
    pha
    tya
    ora #'0'
    sta ch_txt
    pla
    ldy #1
one:
    ora #'0'
    sta ch_txt,y
    ldx #0
:   iny
    lda s_wins,x
    sta ch_txt,y
    inx
    cmp #0
    bne :-
    sty ch_tmp+1                ; lunghezza (Y sullo 0 finale)
    lda #1
    ldx ch_tmp+3
    beq :+
    lda #39
    sec
    sbc ch_tmp+1
:   sta ch_tmp+2                ; colonna
    lda #<ch_txt
    sta ptr2
    lda #>ch_txt
    sta ptr2+1
    ldx ch_tmp+2
    ldy v_row
    jsr print_str               ; (usa v_n)
    lda ch_tmp+1
    sta v_n
    ldy ch_tmp+2
    ldx v_row
    lda #COL_YELLOW
    jmp color_span
.endproc
s_wins: .byte " WINS", 0

; Presentazione (in_draw, intro.s): punteggio e record in basso, i duelli vinti di fila dal
; campione in alto dal suo lato (dall'altro c'è l'invito per lo sfidante; niente prima del primo
; duello); nell'allenamento niente. A = IM_TRAIN nell'allenamento, IM_FINAL all'ultimo livello
; della scala, se no IM_LEVEL.
IM_LEVEL = 0
IM_FINAL = 1
IM_TRAIN = 2
.proc intro_hud
    lda cg_active
    cmp #CG_TRAIN
    beq train
    jsr print_at
    .byte 7, IN_SCORE, "SCORE           HI", 0
    ldx #13
    ldy #IN_SCORE
    jsr print_score
    ldx #0
:   lda ch_table+3,x
    sta ch_tmp,x
    inx
    cpx #4
    bne :-
    ldx #26
    ldy #IN_SCORE
    jsr print_tmp
    lda ch_wins
    beq :+
    ldx ch_side
    ldy #JOIN_ROW
    jsr print_wins
:   lda #IM_LEVEL
    ldx ch_level
    cpx #CH_LEVELS - 1
    bcc :+
    lda #IM_FINAL               ; (anche OMEGA: la sua entrata scrive SECRET LEVEL)
:   rts
train:
    lda #IM_TRAIN
    rts
.endproc

; --- continue

.proc enter_cont
    lda ch_level
    clc
    adc #1
    jsr remember
    lda #$ff
    sta ch_digit
    lda #0
    sta ch_go
    jsr cl_draw
    lda #SID_SONG_CONTINUE
    jsr sid_song
    lda #ST_CONT
    ldx #<CH_CONT_FRAMES
    ldy #>CH_CONT_FRAMES
    jmp ch_screen
.endproc

; --- iniziali

; Il disegno e la scena delle iniziali (e l'inserimento in classifica) stanno nella cartuccia, nel
; file del finale dopo le sue aree (segmento INICODE, area ENDF di paddws.cfg: dall'offset $2700 dei
; banchi da END_BANK), e girano nel secondo schermo, libero a partita finita (la presentazione e la
; scelta di NEXT ci ricopiano le mosse speciali). enter_initials ne copia le pagine (circa 3.800
; cicli l'una), poi la classifica le copre a $E000 (HSCODE).
INI_RUN   = SCREEN2
INI_OFF   = $2700               ; nel file del finale: ENDA, ENDB, ENDC, ENDCH, ENDD, ENDE prima
INI_BANK  = END_BANK + INI_OFF / $2000
INI_SRC   = $80 + (INI_OFF .mod $2000) / 256
INI_PAGES = >(__INICODE_SIZE__ + 255)
.import __INICODE_RUN__, __INICODE_SIZE__
.assert __INICODE_RUN__ = INI_RUN .and __INICODE_SIZE__ <= $400, lderror, "iniziali fuori posto"
.assert (INI_OFF .mod $2000) + $0400 <= $2000, error, "iniziali su due banchi"
.proc enter_initials
    lda #INI_SRC
    sta ef_src+2
    lda #INI_BANK
    ldx #INI_PAGES
    ldy #>INI_RUN
    jsr ef_copy
    lda #0
    sta ch_pos
    sta ch_letter
    lda #<draw_initials
    sta ch_draw
    lda #>draw_initials
    sta ch_draw+1
    lda #SID_SONG_CHAMPION
    jsr sid_song
    lda #ST_INITIALS
    ldx #<CH_INIT_FRAMES
    ldy #>CH_INIT_FRAMES
    jmp ch_screen
.endproc

; Nuova riga in classifica alla posizione ch_rank (le altre scendono), salvata nella flash; poi la
; classifica con la riga in evidenza.
.segment "INICODE"
.proc draw_initials
    jsr print_at
    .byte 14, 4, "NEW RECORD!", 0
    lda #COL_YELLOW
    ldy #4
    jsr color_row
    jsr print_at
    .byte 13, 7, "SCORE", 0
    ldx #0
:   lda ch_best,x
    sta ch_tmp,x
    inx
    cpx #4
    bne :-
    ldx #19
    ldy #7
    jsr print_tmp
    lda ch_loser
    beq :+
    jsr print_at
    .byte 9, 10, "P  ENTER YOUR INITIALS", 0
    jsr champ_joy               ; P1 o P2: il lato del perdente
    txa
    clc
    adc #'1'
    ldx #10
    ldy #10
    sty v_row
    jsr put_ascii
    jmp :++
:   jsr print_at
    .byte 10, 10, "ENTER YOUR INITIALS", 0
:   jsr print_at
    .byte 13, 20, "UP DOWN + FIRE", 0
    lda #COL_GRAY
    ldy #10
    jsr color_row
    lda #COL_GRAY
    ldy #20
    jmp color_row
.endproc

.proc initials_scene
    jsr ch_phases
    jcs done
    ; lettera con su e giù (joystick o cursori); dopo una sfida solo il joystick del perdente
    lda ch_loser
    beq :+
    jsr champ_joy
    lda joy_edge,x
    jmp :++
:   lda joy_edge
    ora joy_edge+1
:   sta m_t
    lda #KEY_CRSR_UD
    jsr key_pressed
    bcc :+
    lda m_t
    ora #JOY_DOWN
    sta m_t
:   lda m_t
    and #JOY_UP
    beq :+
    dec ch_letter
    bpl :+
    lda #LETTERS - 1
    sta ch_letter
:   lda m_t
    and #JOY_DOWN
    beq :+
    inc ch_letter
    lda ch_letter
    cmp #LETTERS
    bcc :+
    lda #0
    sta ch_letter
:   ; conferma con fuoco, Invio o spazio; a tempo scaduto valgono le lettere sotto il cursore
    jsr ch_timeout
    bcs confirm
    lda ch_loser
    beq :+
    jsr champ_start             ; il perdente gioca ancora dal lato ch_side
    bcc draw
    bcs confirm
:   jsr start_pressed
    bcc draw
confirm:
    ldx ch_pos
    ldy ch_letter
    lda letters,y
    sta ch_name,x
    lda #EV_HIT
    jsr sid_fx
    inc ch_pos
    lda ch_pos
    cmp #3
    bcc draw
    ; BAS (easter egg delle iniziali): sblocca il JUKEBOX, salvato con la classifica
    ldx #2
:   lda ch_name,x
    cmp bas_name,x
    bne :+
    dex
    bpl :-
    lda #0
    sta hi_juke
:   jmp table_insert
bas_name: .byte "BAS"
draw:
    ; le tre lettere: quelle scelte bianche, quella in corso gialla e a tratti, le altre punti
    ldx #0
:   stx m_lo
    lda #'.'
    cpx ch_pos
    bcc chosen
    bne put
    ; a tratti: spenta 8 frame ogni 32 (0,16 s su 0,64), accesa il resto, come il cursore del PC
    ; e del MiSTer (prima il bit 7 del contatore: 2,5 s accesa e 2,5 s spenta)
    ldy ch_letter
    lda frame_count
    and #$18
    cmp #$18                    ; C = 1 negli 8 frame spenti
    lda letters,y               ; (C resta)
    bcc put
    lda #' '
    jmp put
chosen:
    lda ch_name,x
put:
    pha
    txa
    asl a
    adc #17
    tax
    ldy #14
    sty v_row
    pla
    jsr put_ascii
    ldx m_lo
    inx
    cpx #3
    bne :-
    lda #COL_WHITE
    ldy #14
    jsr color_row
    lda ch_pos
    cmp #3
    bcs done
    asl a
    adc #17
    tay
    lda #1
    sta v_n
    ldx #14
    lda #COL_YELLOW
    jsr color_span
done:
    rts
.endproc

; Easter egg, come egg_after di rust/game/src/challenge_ui.rs: le iniziali "RED" lo accendono e la
; volta dopo lo spengono, fino allo spegnimento (il record si salva come gli altri). Giallo e rosso
; si scambiano ovunque: color_span per le scritte, egg_yel ed egg_red dove i colori si scrivono
; direttamente, $D026 per i segni delle racchette; al posto della canzone del titolo quella del
; finale, letta dalla cartuccia (egg_song, SID_SONG_EGG). Si vede subito nella classifica.
.proc table_insert
    ; da ch_rank in giù di una riga: dall'ultimo byte della penultima riga
    lda ch_rank
    asl a
    asl a
    asl a
    sta m_lo                    ; primo byte della riga
    ldx #(CH_TABLE - 1) * CH_ENTRY - 1
:   cpx m_lo
    bcc :+
    lda ch_table,x
    sta ch_table + CH_ENTRY,x
    dex
    cpx #$ff
    bne :-
:   ldx m_lo
    lda ch_name
    sta ch_table,x
    lda ch_name+1
    sta ch_table+1,x
    lda ch_name+2
    sta ch_table+2,x
    lda ch_best
    sta ch_table+3,x
    lda ch_best+1
    sta ch_table+4,x
    lda ch_best+2
    sta ch_table+5,x
    lda ch_best+3
    sta ch_table+6,x
    lda ch_best_lv
    sta ch_table+7,x
    jsr hi_save
    lda ch_loser                ; dopo una sfida riprende il vincitore
    beq :+
    lda #0
    sta ch_loser
    jsr duel_takeover
    jmp duel_resume
:   lda ch_rank
    sta ch_hl
    jmp enter_scores
.endproc

.segment "CODE"

; --- classifica

; Il codice della classifica (disegno della tabella, scena) sta nella
; cartuccia (segmento HSCODE, nel .prg da HS_IMG, dopo le mosse speciali) e girano a HS_RUN, nella
; bitmap dell'attract: nella classifica lo schermo è a caratteri, e dopo la classifica la bitmap si
; rifà sempre da capo (titolo). Lo copia hs_load nel primo frame di disegno, quando a schermo c'è
; già il testo pulito: la copia non si vede. Nel programma restano enter_scores, hs_load e l'inizio
; di scores_scene (le fasi comuni, prima della copia).
HS_RUN   = $E000                ; dove gira (paddws.cfg, HSRAM)
HS_IMG   = $D900                ; dove sta nel .prg (HSIMG), poi nella flash
HS_BANK  = PRG_BANK + (HS_IMG - $0800) / $4000
HS_SRC   = $80 + ((HS_IMG - $0800) .mod $4000) / 256
HS_PAGES = >(__HSCODE_SIZE__ + 255)
.import __HSCODE_LOAD__, __HSCODE_RUN__, __HSCODE_SIZE__
.assert __HSCODE_LOAD__ = HS_IMG .and __HSCODE_RUN__ = HS_RUN, lderror, "classifica fuori posto"
.assert ((HS_IMG - $0800) .mod $4000) + $0600 <= $2000, error, "classifica oltre la ROML del banco"
HS_FIRST = 3                   ; pagine copiate nel primo frame (hs_load), le altre nel secondo

; Classifica (ch_hl in evidenza), dall'attract e dopo una partita; poi il titolo.
.proc enter_scores
.ifdef ROTATED
    jsr today_glyphs            ; (campo girato: le racchette della classifica con CH_WALL di oggi)
.endif
    lda #0
    sta pk_i                    ; prima riga da disegnare
    lda #<hs_load
    sta ch_draw
    lda #>hs_load
    sta ch_draw+1
    lda #ST_SCORES
    ldx #<CH_SCORES_FRAMES
    ldy #>CH_SCORES_FRAMES
    jmp ch_screen
.endproc

; Primo frame di disegno: il codice della classifica dalla cartuccia (circa 3.800 cicli a pagina),
; poi hs_init prepara il resto.
.proc hs_load
    lda #HS_SRC
    sta ef_src+2
    lda #HS_BANK
    ldx #HS_FIRST
    ldy #>HS_RUN
    jsr ef_copy
    lda #<hs_load2
    sta ch_draw
    lda #>hs_load2
    sta ch_draw+1
    inc ch_more
    rts
.endproc

; Le fasi comuni (pulizia, disegno); il resto nella cartuccia, copiato nella fase di disegno.
.proc scores_scene
    jsr ch_phases
    bcs :+
    jmp hs_scene
:   rts
.endproc

.segment "HSCODE"

; Classifica animata, come Scores::draw di rust/game/src/challenge_ui.rs, a 50 Hz dal disegno: una
; palla con la scia (sprite 0-3) scende rimbalzando fra i bordi e accende le righe che tocca (prima
; grigio scuro con i punti a zero, poi grigie mentre le cifre girano e si fermano una ogni 5 frame,
; poi bianche, il posto nuovo giallo); da HS_MARK due racchette gialle arrivano dai bordi ai lati
; del posto nuovo, e da HS_GLINT un riflesso lo attraversa ogni HS_GLINT_P frame. PRESS START
; quando la palla ha passato l'ultima riga.
HS_T0      = 18                 ; la riga i si accende al frame HS_T0 + HS_STEP * i
HS_STEP    = 11
HS_COUNT   = 35                 ; frame in cui i punti contano (SCORES_COUNT)
HS_MARK    = 160                ; racchette (SCORES_MARK), arrivate in 30 frame (hs_mark_at)
HS_GLINT   = 190                ; riflesso: HS_GLINT_W frame ogni HS_GLINT_P (SCORES_GLINT...)
HS_GLINT_W = 25
HS_GLINT_P = 80
HS_BALL_END = 145 - 2 * 11      ; palla oltre l'ultima riga (HS_ROWS righe, una ogni HS_STEP frame)
HS_ROWS    = 8                  ; righe mostrate (dei CH_TABLE posti), come nelle altre versioni:
                                ; il posto nuovo più giù prende l'ultima (hs_entry)
HS_X0      = 51                 ; la palla rimbalza tra queste x (16% e 84% dello schermo)
HS_X1      = 269
.assert HS_STEP = 11, error, "hs_anim: HS_STEP * i si fa come 8i + 2i + i"

; Il secondo frame della copia (dalle prime pagine, già copiate: assert sotto), poi hs_init.
.proc hs_load2
    lda #HS_SRC + HS_FIRST
    sta ef_src+2
    lda #HS_BANK
    ldx #HS_PAGES - HS_FIRST
    ldy #>HS_RUN + HS_FIRST
    jsr ef_copy
.endproc
.assert * <= HS_RUN + HS_FIRST * $100, lderror, "classifica: la seconda copia oltre le prime pagine"
; (prosegue)
; Dopo la copia: il disegno della tabella dal prossimo frame, la palla pronta.
.proc hs_init
    lda #<draw_scores_table
    sta ch_draw
    lda #>draw_scores_table
    sta ch_draw+1
    inc ch_more
    ldx #3
:   lda #SP_BALL4
    sta sh_ptr,x
    lda hs_cols,x
    sta sh_col,x
    dex
    bpl :-
    lda #$f0
    and sh_mc
    sta sh_mc
    lda #$f0
    and sh_xexp
    sta sh_xexp
    lda #$f0
    and sh_yexp
    sta sh_yexp
    rts
.endproc
hs_cols: .byte COL_WHITE, COL_GRAY, COL_MGRAY, COL_DGRAY

; Un frame della classifica animata (da hs_scene).
.proc hs_anim
    inc hs_t
    bne :+
    inc hs_t+1
:   jsr hs_ball
    ldx #0
row:
    stx hs_i
    ; d = t - (HS_T0 + HS_STEP * i): prima niente, a 0 grigia, fino a HS_COUNT le cifre girano,
    ; a HS_COUNT i punti veri, bianca o gialla
    txa
    asl a
    sta hs_d
    asl a
    asl a
    adc hs_d
    adc hs_i
    adc #HS_T0
    sta hs_d
    lda hs_t+1
    jne next
    lda hs_t
    sec
    sbc hs_d
    jcc next
    sta hs_d
    cmp #HS_COUNT + 1
    bcs next
    lda hs_i                    ; i punti della riga in cifre (ch_txt)
    jsr hs_entry
    asl a
    asl a
    asl a
    tax
    ldy #0
copy:
    lda ch_table+3,x
    sta ch_tmp,y
    inx
    iny
    cpy #4
    bne copy
    jsr num7
    ldx #0
digit:
    ; la cifra k si ferma a d = 5k; prima gira: (d + 3k) mod 10
    stx hs_k
    txa
    asl a
    asl a
    adc hs_k
    cmp hs_d
    bcc fixed
    beq fixed
    lda hs_k
    asl a
    adc hs_k
    adc hs_d
mod:
    cmp #10
    bcc :+
    sbc #10
    bcs mod
:   adc #'0'
    sta ch_txt,x
fixed:
    inx
    cpx #7
    bne digit
    jsr row_y
    lda #<ch_txt
    sta ptr2
    lda #>ch_txt
    sta ptr2+1
    ldx #19
    jsr print_str
    lda hs_d
    beq gray
    cmp #HS_COUNT
    bne next
    lda hs_i
    jsr hs_entry
    cmp ch_hl
    beq new
    lda #COL_WHITE
    bne color
new:
    lda #COL_YELLOW
    bne color
gray:
    lda #COL_GRAY
color:
    pha
    jsr row_y
    pla
    jsr color_row
next:
    ldx hs_i
    inx
    cpx #HS_ROWS
    jne row
    ; il posto nuovo (oltre l'ottavo, nell'ultima riga)
    ldx ch_hl
    cpx #CH_TABLE
    jcs done
    cpx #HS_ROWS
    bcc :+
    ldx #HS_ROWS - 1
:   stx hs_i
    lda hs_t
    sec
    sbc #<HS_MARK
    sta hs_d
    lda hs_t+1
    sbc #>HS_MARK
    jcc done
    bne glint
    lda hs_d
    cmp #31
    bcs glint
    ; le racchette: la colonna dal bordo (0-6) secondo hs_mark_at
    ldx #0
find:
    inx
    cpx #7
    beq found
    lda hs_mark_at,x
    cmp hs_d
    bcc find
    beq find
found:
    dex
    cpx hs_c
    jeq done
    stx hs_c
    jsr row_y
    lda #1
    sta v_n
    lda #7
    ldx #0
    jsr blank_box
    lda #1
    sta v_n
    jsr row_y
    lda #7
    ldx #33
    jsr blank_box
    jsr row_y
    ldx hs_c
    lda #CH_WALL
    jsr put_char
    jsr row_y
    lda #39
    sec
    sbc hs_c
    tax
    lda #CH_WALL
    jsr put_char
    jsr row_y
    lda #COL_YELLOW
    jmp color_row
glint:
    ; il riflesso: (t - HS_GLINT) mod HS_GLINT_P, i primi HS_GLINT_W frame: tre celle bianche
    ; attorno alla colonna 7 + k della riga gialla
    lda hs_t
    sec
    sbc #<HS_GLINT
    tax
    lda hs_t+1
    sbc #>HS_GLINT
    bcc done
    txa
period:
    cmp #HS_GLINT_P
    bcc :+
    sbc #HS_GLINT_P
    bcs period
:   cmp #HS_GLINT_W + 1
    bcs done
    sta hs_k
    jsr row_y
    lda #COL_YELLOW
    jsr color_row
    lda hs_k
    cmp #HS_GLINT_W
    beq done
    lda #3
    sta v_n
    jsr row_y
    tya
    tax
    lda hs_k
    clc
    adc #6
    tay
    lda #COL_WHITE
    jmp color_span
done:
    rts
; Y = v_row = riga della classifica hs_i (X resta)
row_y:
    lda hs_i
    asl a
    adc #4
    tay
    sty v_row
    rts
.endproc
hs_mark_at: .byte 0, 2, 4, 6, 9, 14, 30    ; frame da HS_MARK della colonna 0-6 (1 - (1 - k)^3)

; La palla con la scia: scende di 16/11 di pixel a frame (una riga della classifica ogni HS_STEP),
; rimbalza tra HS_X0 e HS_X1 a 6 pixel a frame; la scia sono le sue posizioni nei 3 frame prima.
; Via oltre l'ultima riga.
.proc hs_ball
    lda hs_t+1
    bne off
    lda hs_t
    cmp #HS_BALL_END
    bcc on
off:
    lda #$f0
    and sh_enable
    sta sh_enable
    rts
on:
    ldx #2                      ; la scia: le posizioni di prima scorrono
shift:
    lda hs_hx,x
    sta hs_hx+1,x
    lda hs_hm,x
    sta hs_hm+1,x
    lda hs_hy,x
    sta hs_hy+1,x
    dex
    bpl shift
    lda hs_x
    sta hs_hx
    lda hs_x+1
    sta hs_hm
    lda hs_y+1
    sta hs_hy
    lda hs_dir                  ; avanti
    bmi left
    lda hs_x
    clc
    adc #6
    sta hs_x
    bcc :+
    inc hs_x+1
:   lda hs_x+1
    beq down
    lda hs_x
    cmp #<HS_X1
    bcc down
    lda #$ff
    sta hs_dir
    bne down
left:
    lda hs_x
    sec
    sbc #6
    sta hs_x
    bcs :+
    dec hs_x+1
:   lda hs_x+1
    bne down
    lda hs_x
    cmp #HS_X0
    bcs down
    lda #1
    sta hs_dir
down:
    lda hs_y
    clc
    adc #<(16 * 256 / 11)
    sta hs_y
    lda hs_y+1
    adc #>(16 * 256 / 11)
    sta hs_y+1
    ldx #3                      ; gli sprite: 1-3 la scia, 0 la palla
trail:
    lda hs_hy - 1,x
    clc
    adc #SPR_Y0 - 2
    sta sh_y,x
    lda hs_hx - 1,x
    clc
    adc #SPR_X0 - 2
    sta sh_x,x
    lda hs_hm - 1,x
    adc #0
    lsr a
    lda bit_of,x
    eor #$ff
    and sh_msb
    bcc :+
    ora bit_of,x
:   sta sh_msb
    dex
    bne trail
    lda hs_y+1
    clc
    adc #SPR_Y0 - 2
    sta sh_y
    lda hs_x
    clc
    adc #SPR_X0 - 2
    sta sh_x
    lda hs_x+1
    adc #0
    lsr a
    lda sh_msb
    and #$fe
    adc #0
    sta sh_msb
    lda #$0f
    ora sh_enable
    sta sh_enable
    rts
.endproc
; stato (si ricopia con il codice a ogni classifica)
hs_t:   .word 0                 ; frame dal disegno
hs_i:   .byte 0
hs_d:   .byte 0
hs_k:   .byte 0
hs_c:   .byte $ff               ; colonna delle racchette a schermo
hs_x:   .word HS_X0
hs_dir: .byte 1
hs_y:   .word 10 * 256          ; (pixel * 256)
hs_hx:  .byte HS_X0, HS_X0, HS_X0, HS_X0  ; le ultime posizioni (la quarta solo di passaggio)
hs_hm:  .byte 0, 0, 0, 0
hs_hy:  .byte 10, 10, 10, 10

; A = posto della classifica nella riga A: le righe sono i primi HS_ROWS posti, ma nell'ultima c'è
; il posto nuovo (ch_hl) se è più giù, come nel gioco su PC.
.proc hs_entry
    cmp #HS_ROWS - 1
    bne done
    lda ch_hl
    cmp #HS_ROWS - 1
    bcc row
    cmp #CH_TABLE
    bcc done
row:
    lda #HS_ROWS - 1
done:
    rts
.endproc

; Quattro righe per frame (tutta la tabella non sta nel budget).
.proc draw_scores_table
    lda pk_i
    bne :+
    jsr print_at
    .byte 14, 1, "HIGH SCORES", 0
    lda #COL_YELLOW
    ldy #1
    jsr color_row
:   lda pk_i
    clc
    adc #4
    sta pk_ok                   ; fine di questo frame
row:
    ; riga Y = 4 + 2 * i: posto, iniziali, punti, livello, centrati (colonne 8-31)
    lda pk_i
    asl a
    adc #4
    sta pk_p                    ; riga
    ldy pk_p
    sty v_row
    lda pk_i
    jsr hs_entry                ; il posto (nell'ultima riga, il nuovo se è più giù)
    pha
    clc
    adc #'1'
    cmp #'9' + 1
    bne :+
    lda #'1'                    ; 10: "10"
    ldx #8
    jsr put_ascii
    lda #'0'
:   ldx #9
    jsr put_ascii
    pla
    asl a
    asl a
    asl a
    tax
    stx pk_dirty                ; inizio della riga
    lda ch_table,x
    ldx #13
    jsr put_ascii
    ldx pk_dirty
    lda ch_table+1,x
    ldx #14
    jsr put_ascii
    ldx pk_dirty
    lda ch_table+2,x
    ldx #15
    jsr put_ascii
    lda #0                      ; i punti da zero (contano quando la palla tocca la riga)
    ldy #3
:   sta ch_tmp,y
    dey
    bpl :-
    ldx #19
    ldy pk_p
    jsr print_tmp
    ; livello: LV1-LV7, ALL a scala finita, ALL+ con OMEGA battuto
    ldx pk_dirty
    lda ch_table+7,x
    cmp #CH_LEVELS + 1
    bcc :+
    jsr print_all
    jmp color
:   pha
    lda #'L'
    ldx #29
    ldy pk_p
    sty v_row
    jsr put_ascii
    lda #'V'
    ldx #30
    jsr put_ascii
    pla
    clc
    adc #'0'
    ldx #31
    jsr put_ascii
color:
    lda #COL_DGRAY              ; spenta finché la palla non la tocca (hs_anim)
    ldy pk_p
    jsr color_row
    inc pk_i
    lda pk_i
    cmp #HS_ROWS
    beq last
    cmp pk_ok
    jne row
    inc ch_more
    rts
last:
    lda #COL_GRAY
    ldy #24
    jmp color_row
.endproc

.proc print_all
    cmp #CH_LEVEL_OMEGA         ; OMEGA battuto: ALL+
    bcc :+
    lda #'+'
    ldx #32
    ldy pk_p
    sty v_row
    jsr put_ascii
:   lda #'A'
    ldx #29
    ldy pk_p
    sty v_row
    jsr put_ascii
    lda #'L'
    ldx #30
    jsr put_ascii
    lda #'L'
    ldx #31
    jmp put_ascii
.endproc

; La classifica con la tabella già disegnata (da scores_scene).
.proc hs_scene
    ; come nell'attract: gettone e Start; PRESS START dopo la palla
    jsr hs_anim
    jsr coin_and_start
    bcs done
    lda hs_t+1
    bne :+
    lda hs_t
    cmp #HS_BALL_END
    bcc time
:   lda frame_count
    and #$20
    beq off
    lda opt_free
    ora credits
    beq coin
    jsr print_at
    .byte 14, 24, "PRESS START", 0
    jmp time
coin:
    jsr print_at
    .byte 14, 24, "INSERT COIN", 0
    jmp time
off:
    jsr print_at
    .byte 14, 24, "           ", 0
time:
    jsr ch_timeout
    bcc done
    jmp go_title              ; dall'attract e dopo una partita, il titolo
done:
    rts
.endproc


.segment "CODE"

; ------------------------------------------------------------------------------------ in partita

; Punti arcade in basso dalla parte dell'avversario (a destra, a sinistra se chi gioca è a destra,
; come sul PC e sul MiSTer) e moltiplicatore (x2-x8) a fianco, verso il bordo, a un carattere dalle
; cifre come sul PC (scenes.rs), quando cambiano; nella sfida niente. Solo nella scala
; (cg_active = CG_LADDER: lo guarda play_scene).
.proc ch_hud
    ; moltiplicatore (poco lavoro), poi i punti (le cifre costano: solo con il frame indietro)
    jsr mult
    cmp ch_mshown
    beq digits
    pha
    jsr frame_late              ; frame già avanti: al prossimo
    pla
    bcs digits
    sta ch_mshown
    pha
    jsr shots_erase
    pla
.ifdef ROTATED
    ldy #ROT_LINE_ROW + 1       ; (campo girato: nella fascia, sotto i punti)
.else
    ldy #24
.endif
    sty v_row
    cmp #2
    bcs :+
    lda #' '
    jsr put_ascii38
    lda #' '
    jmp put_ascii39
:   adc #'0' - 1                ; C = 1
    pha
    lda #'X'
    jsr put_ascii38
    pla
    jsr put_ascii39
digits:
    ldx #3
:   lda ch_score,x
    cmp ch_shown,x
    bne draw
    dex
    bpl :-
    rts
draw:
    jsr frame_late
    bcc :+
    rts
:   jsr shots_erase
    ldx #3
:   lda ch_score,x
    sta ch_shown,x
    dex
    bpl :-
.ifdef ROTATED
    ldx #ROT_HUD_COL            ; (campo girato: nella fascia, nella riga della mezzeria)
    ldy #ROT_LINE_ROW
    jmp print_score
put_ascii38:
    ldx #38
    jmp put_ascii
put_ascii39:
    ldx #39
    jmp put_ascii
.else
    ldx #30                     ; (cifre 30-36, moltiplicatore 38-39; a sinistra 0-1 e 3-9)
    lda ch_side
    beq :+
    ldx #3
:   ldy #24
    jmp print_score
put_ascii38:
    ldx #38
    ldy ch_side
    beq :+
    ldx #0
:   jmp put_ascii
put_ascii39:
    ldx #39
    ldy ch_side
    beq :+
    ldx #1
:   jmp put_ascii
.endif
.endproc

; Punti da ridisegnare (schermo della partita nuovo).
.proc ch_hud_reset
    lda #$ff
    sta ch_shown
    sta ch_mshown
    ldx ch_side
    lda score,x
    sta ch_before
    lda score+1,x
    sta ch_before+1
    rts
.endproc

; ------------------------------------------------------------------------------------ classifica nella flash

; All'avvio, prima di clear_vars (nel segmento INIT: classifica e posto sono nella pagina $0200,
; che clear_vars non tocca): la classifica iniziale, poi l'ultima salvata nella cartuccia (src/ef.s).
; I posti del banco HI_BANK si leggono a HI_SCAN; quelli scritti si susseguono dal primo, il primo
; libero (primo byte $FF: le iniziali non lo sono mai) è dove andrà il prossimo salvataggio. Vale
; l'ultimo posto completo (HI_MAGIC e l'EOR giusto): uno scritto a metà, per uno spegnimento, no.
; Con la classifica vengono gli sblocchi dell'allenamento (hi_open, HI_OPEN), di OMEGA
; nell'allenamento (hi_omega) e del JUKEBOX (hi_juke): senza posti, bloccati.
.segment "INIT"
.proc hi_load
    ldx #CH_TABLE * CH_ENTRY - 1    ; la classifica iniziale
:   lda table_init,x
    sta ch_table,x
    dex
    bpl :-
.ifdef UNLOCKTEST
    lda #0                      ; (prova per VICE: allenamento già sbloccato, se nessun posto)
.else
    lda #$ff
.endif
    sta hi_open
.ifdef OMEGATEST
    lda #0                      ; (prova per VICE: OMEGA nell'allenamento e JUKEBOX sbloccati)
.else
    lda #$ff
.endif
    sta hi_omega
    sta hi_juke
    lda #HI_BANK - VOICE_BANK0
    jsr ef_voice
    lda #<HI_SCAN
    sta ptr
    lda #>HI_SCAN
    sta ptr+1
    ldx #0
slot:
    ldy #0
    lda (ptr),y
    cmp #$ff
    beq done
    ldy #HI_TAIL
    lda (ptr),y
    cmp #<HI_MAGIC
    bne next
    iny
    lda (ptr),y
    cmp #>HI_MAGIC
    bne next
    ldy #HI_CHECK
    lda #0
:   eor (ptr),y
    dey
    bpl :-
    cmp #HI_SEED
    bne next
    ldy #HI_JUKE                ; la classifica e gli sblocchi (che nei posti di prima sono $FF)
:   lda (ptr),y
    sta ch_table,y
    dey
    bpl :-
next:
    lda ptr
    eor #HI_SLOT                ; posti da 128 byte: due per pagina
    sta ptr
    bne :+
    inc ptr+1
:   inx
    cpx #HI_SLOTS
    bne slot
done:
    stx hi_next
    rts
.endproc
table_init: .byte T_TABLE
.segment "CODE"

; Salva la classifica nel posto hi_next della flash; con i posti finiti, o un posto non cancellato
; (la flash della EasyFlash vera può avere i dati di prima), cancella il settore e scrive nel primo.
; Se non si scrive nemmeno lì la cartuccia non si lascia scrivere: niente più salvataggi (hi_next
; con il bit 7). Musica muta durante la scrittura (interrupt spenti: circa 1 ms, 1 s cancellando).
.proc hi_save
    lda hi_next
    bmi off
    ; dopo la classifica HI_MAGIC e il byte che porta l'EOR di tutto il posto a HI_SEED
    lda #<HI_MAGIC
    sta hi_tail
    lda #>HI_MAGIC
    sta hi_tail+1
    ldx #HI_CHECK - 1
    lda #HI_SEED
:   eor ch_table,x
    dex
    bpl :-
    sta hi_tail+2
    lda #0
    sta SID + $18
    lda hi_next
    cmp #HI_SLOTS
    bcs erase
    jsr write
    bcc done
erase:
    jsr ef_hi_erase
    lda #0
    sta hi_next
    bcs fail
    jsr write
    bcc done
fail:
    lda #$80
    sta hi_next
done:
    jsr sid_set_vol             ; il volume del menu, con il modo del filtro
off:
    rts
; posto hi_next: $8000 + hi_next * 128
write:
    lda hi_next
    lsr a
    tay                         ; (C: posto dispari)
    lda #0
    ror a
    tax
    tya
    ora #$80
    tay
    jsr ef_hi_write
    bcs :+
    inc hi_next
:   rts
.endproc
.assert hi_tail = ch_table + HI_TAIL .and hi_open = ch_table + HI_OPEN .and hi_omega = ch_table + HI_OMEGA .and hi_juke = ch_table + HI_JUKE, error, "il posto della classifica non è di seguito"

.segment "ZEROPAGE"
ch_draw: .res 2                 ; routine di disegno della schermata
.segment "CODE"

; --- la targa di HERE COMES A NEW CHALLENGER! (CHCODE, nel secondo schermo: draw_challenger)


; ------------------------------------------------------------------------------------ CLCODE

.segment "CLCODE"
.scope cl
    jmp draw                    ; CL_RUN: il disegno
    ; CL_RUN + 3: un frame della scena
    lda state
    cmp #ST_CONT
    bne :+
    jmp cont_scene
:   jmp clear_scene
draw:
    lda state
    cmp #ST_CONT
    bne :+
    jmp draw_cont
:   jmp draw_clear

.proc draw_clear
    lda ch_level
    cmp #CH_OMEGA
    bcc level
    ; OMEGA battuto (Clear del PC): il finale speciale (ch_omega); gli sblocchi li salva la scena
    lda #1
    sta ch_omega
    jsr print_at
    .byte 14, 5, "OMEGA CLEAR!", 0
    jsr print_at
    .byte 11, 7, "YOU BEAT THEM ALL", 0
    jmp title
level:
    jsr print_at
    .byte 13, 5, "LEVEL   CLEAR", 0
    lda ch_level
    clc
    adc #'1'
    ldx #19
    ldy #5
    sty v_row
    jsr put_ascii
title:
    lda #COL_YELLOW
    ldy #5
    jsr color_row
    jsr print_at
    .byte 12, 11, "WIN BONUS  +", 0
    lda ch_bonus
    ldx ch_bonus+1
    ldy #11
    jsr print_bonus
    lda ch_bonus+2
    ora ch_bonus+3
    beq :+
    jsr print_at
    .byte 12, 13, "PERFECT    +", 0
    lda ch_bonus+2
    ldx ch_bonus+3
    ldy #13
    jsr print_bonus
    lda #COL_YELLOW
    ldy #13
    jsr color_row
:   jsr print_at
    .byte 13, 17, "SCORE", 0
    ldx #19
    ldy #17
    jsr print_score
    jsr print_at
    .byte 14, 21, "PRESS START", 0
    lda #COL_GRAY
    ldy #21
    jmp color_row
.endproc

; Premio A:X (16 bit) senza zeri davanti dalla colonna 24, riga Y (righe centrate con 4 cifre).
.proc print_bonus
    sta ch_tmp
    stx ch_tmp+1
    lda #0
    sta ch_tmp+2
    sta ch_tmp+3
    sty v_row
    jsr num7
    ldx #0
:   lda ch_txt,x
    cmp #'0'
    bne :+
    inx
    cpx #6
    bne :-
:   txa
    clc
    adc #<ch_txt
    sta ptr2
    lda #>ch_txt
    adc #0
    sta ptr2+1
    ldx #24
    ldy v_row
    jmp print_str
.endproc

.proc clear_scene
    ; OMEGA battuto: al primo frame sblocca OMEGA nell'allenamento e il jukebox, salvati subito
    ; nella flash (circa 1 ms, 1 s se il settore va cancellato; un frame da solo)
    lda ch_elapsed
    cmp #1
    bne :+
    lda ch_level
    cmp #CH_OMEGA
    bcc :+
    lda hi_omega
    ora hi_juke
    beq :+
    lda #0
    sta hi_omega
    sta hi_juke
    jmp hi_save
:   ; nuovo sfidante (dopo l'ultimo livello c'è il finale): la sfida è al livello dopo, quello che
    ; il vincitore affronterà
    jsr ch_join
    bcc :+
    inc ch_level
    jmp enter_challenger
:   jsr join_hint
    jsr ch_skip
    bcs go
    jsr ch_timeout
    bcc done
go:
    lda ch_level                ; OMEGA battuto: il finale (speciale)
    cmp #CH_OMEGA
    bcc :+
    jmp end_enter
:   inc ch_level
    jmp enter_intro
done:
    rts
.endproc

.proc draw_cont
    jsr print_at
    .byte 15, 5, "CONTINUE?", 0
    lda #COL_YELLOW
    ldy #5
    jsr color_row
    jsr print_at
    .byte 7, 18, "LEVEL     SCORE RESETS TO 0", 0
    lda ch_level
    clc
    adc #'1'
    ldx #13
    ldy #18
    sty v_row
    jsr put_ascii
    lda #COL_GRAY
    ldy #18
    jsr color_row
    ; la pallina accanto alla cifra (sprite 0, la palla con il boost) e sotto il suo trattino grigio
    lda #CH_GRID_T
    sta SCREEN + CONT_FLOOR_ROW * 40 + CONT_COL
    lda #COL_GRAY
    sta $d800 + CONT_FLOOR_ROW * 40 + CONT_COL
    lda #SP_BALL6
    sta sh_ptr
    lda #CONT_X
    sta sh_x
    lda #0
    sta sh_msb
    sta sh_mc
    sta sh_xexp
    sta sh_yexp
    lda #1
    sta sh_enable
    rts
.endproc
CONT_COL       = 24             ; pallina: la colonna, e la riga del trattino
CONT_FLOOR_ROW = 13
CONT_X         = SPR_X0 + CONT_COL * 8 + 1  ; la palla di 6 pixel al centro della cella
CONT_FLOOR     = SPR_Y0 + CONT_FLOOR_ROW * 8 - 6
; altezza della pallina a m frame dal tocco più vicino: 29 pixel * 4 s (1 - s), s = m / 50
cont_hop: .byte 0, 2, 5, 7, 9, 10, 12, 14, 16, 17, 19, 20, 21, 22, 23, 24, 25, 26, 27, 27, 28, 28, 29, 29, 29, 29

.proc cont_scene
    ; gettone
    lda #KEY_5
    jsr key_pressed
    bcc :+
    lda opt_free
    bne :+
    lda credits
    cmp #MAX_CREDITS
    bcs :+
    inc credits
    lda #EV_COIN
    jsr sid_fx
:   ; continue: Start con un credito (o Free Play), già con il 9 (dopo un quarto di secondo)
    lda ch_elapsed
    cmp #CONT_SKIP_FRAMES
    bcc wait
    jsr champ_start
    bcc wait
    lda opt_free
    bne go
    lda credits
    beq wait
    dec credits
go:
    jsr zero_score              ; A = 0
    sta ch_clean                ; (un continue: niente OMEGA)
    jmp enter_intro
wait:
    jsr ch_timeout
    bcc :+
    jmp cont_over
:   ; secondi rimasti (cifra grande al centro), con un colpo a ogni secondo
    lda ch_timer
    sta ch_tmp
    lda ch_timer+1
    sta ch_tmp+1
    ldx #0
:   lda ch_tmp
    ora ch_tmp+1
    beq got
    inx
    lda ch_tmp
    sec
    sbc #50
    sta ch_tmp
    lda ch_tmp+1
    sbc #0
    sta ch_tmp+1
    bcs :-
got:
    ; la pallina tocca terra a ogni secondo (quando la cifra cambia); gialla negli ultimi tre
    lda ch_tmp
    clc
    adc #50                     ; frame al prossimo secondo (50: appena toccata terra)
    cmp #26
    bcc :+
    eor #$ff
    adc #50                     ; (C = 1) 50 - A
:   tay
    lda #CONT_FLOOR
    sec
    sbc cont_hop,y
    sta sh_y
    lda #COL_WHITE
    cpx #4
    bcs :+
    lda #COL_YELLOW
:   sta sh_col
    cpx #10
    bcc :+
    ldx #9
:   cpx ch_digit
    beq prompt
    stx ch_digit
    txa
    ldx #18
    ldy #9
    jsr draw_digit
    ldx #SID_FX_BOUNCE          ; la pallina tocca terra: il rimbalzo (non più nella canzone)
    jsr ::sid_fx_start
prompt:
    ; crediti rimasti, come nel titolo (non in Free Play): un gettone può arrivare ora
    lda opt_free
    bne :+
    jsr print_at
    .byte 16, 21, "CREDIT ", 0
    lda credits
    clc
    adc #'0'
    ldx #23
    ldy #21
    sty v_row
    jsr put_ascii
:   ; PRESS START o INSERT COIN, a tratti
    lda frame_count
    and #$20
    beq off
    lda opt_free
    ora credits
    beq coin
    jsr print_at
    .byte 14, 15, "PRESS START", 0
    rts
coin:
    jsr print_at
    .byte 14, 15, "INSERT COIN", 0
    rts
off:
    jsr print_at
    .byte 14, 15, "           ", 0
done:
    rts
.endproc

.endscope
; traccia dell'effetto 9 del player (sid.s, fx_start): il rimbalzo della pallina del continue
sid_track_bounce: .byte SID_TRACK_BOUNCE

.segment "CHCODE"
.scope chc
    jmp plate
    ; (CHC_RUN + 3) via gli sprite della targa, prima delle scelte dello sfidante
sprites_off:
    lda #0
    sta $d01b
    sta sh_enable
    sta sh_xexp
    sta sh_yexp
    rts
; La targa (tools/gen_c64_assets.py, title_plate): TC_H righe di TC_W celle dalla riga CHAL_ROW0,
; colonna CHAL_COL, bianche e da TC_YEL0 gialle; il rosso dentro il bordo: quattro sprite hires
; espansi, dietro i caratteri (l'immagine nel set, TC_SPRITE). Per l'allarme di OMEGA (livello
; CH_OMEGA) WARNING! (title_warning), con gli stessi sprite, e draw_challenger finisce qui.
plate:
    lda ch_level
    cmp #CH_OMEGA
    bcc draw
    pla
    pla
    lda #<wmap
    sta cell + 1
    lda #>wmap
    sta cell + 2
    lda #TW_YEL0
    sta yel + 1
draw:
    lda #CHAL_ROW0
    sta row
    ldx #0
line:
    ldy row
    lda row_lo,y
    clc
    adc #CHAL_COL
    sta ptr
    sta ptr2
    lda row_hi,y
    adc #0
    sta ptr+1
    adc #>($d800 - SCREEN)
    sta ptr2+1
    ldy #0
cell:
    lda map,x
    sta (ptr),y
yel:
    cmp #TC_YEL0
    lda #COL_WHITE
    bcc :+
    lda #COL_YELLOW
:   sta (ptr2),y
    inx
    iny
    cpy #TC_W
    bne cell
    inc row
    cpx #TC_W * TC_H
    bne line
    ldx #3
:   lda spr_x,x
    sta sh_x,x
    lda #SPR_Y0 + CHAL_ROW0 * 8 + TC_SPR_Y
    sta sh_y,x
    lda #(CHARSET + 8 * TC_SPRITE - $C000) / 64
    sta sh_ptr,x
    lda #COL_RED
    sta sh_col,x
    dex
    bpl :-
    lda #$f0
    and sh_msb
    sta sh_msb
    lda #$f0
    and sh_mc
    sta sh_mc
    lda #$0f
    sta sh_xexp
    sta sh_yexp
    sta sh_enable
    sta $d01b                   ; dietro i caratteri: il bordo e le scritte sopra il rosso
    rts

; Un frame dell'allarme (warn_scene): la targa accesa WARN_ON frame e spenta WARN_P - WARN_ON,
; tre volte con un colpo a ogni accensione, poi accesa (warning_lit del PC); Start dopo il primo
; secondo, o il tempo: la presentazione di OMEGA.
WARN_P  = 38                    ; 0,75 s
WARN_ON = 25                    ; 0,5 s
warn:
    lda ch_elapsed
    sec
    sbc #1
    cmp #3 * WARN_P
    bcs on
:   cmp #WARN_P
    bcc :+
    sbc #WARN_P
    bcs :-
:   tay
    bne :+
    lda #EV_SCORE
    jsr sid_fx
:   cpy #WARN_ON
    bcc on
    lda shown                   ; spenta: celle nere, niente sprite
    beq skip
    lda #0
    sta shown
    sta sh_enable
    lda #CHAL_ROW0
    sta row
:   lda #COL_BLACK
    ldy row
    jsr color_row
    inc row
    lda row
    cmp #CHAL_ROW0 + TC_H
    bne :-
    beq skip
on:
    lda shown
    bne skip
    inc shown
    jsr draw
skip:
    jsr warn_lines              ; le righe della storia (story.s)
    jsr ch_skip
    bcs go
    jsr ch_timeout
    bcc done
go:
    jsr sprites_off
    ldy #0                      ; le lettere 2x sotto la targa (il frame del caricamento)
    ldx #BIG2_N
    jsr big2_build
    jmp enter_intro
done:
    rts
shown: .byte 1
row:   .byte 0
spr_x: .byte SPR_X0 + CHAL_COL * 8 + TC_SPR_X0, SPR_X0 + CHAL_COL * 8 + TC_SPR_X1
       .byte SPR_X0 + CHAL_COL * 8 + TC_SPR_X2, SPR_X0 + CHAL_COL * 8 + TC_SPR_X3
map:   .byte TC_MAP
wmap:  .byte TW_MAP
.endscope
chc_warn = chc::warn
.assert SPR_X0 + CHAL_COL * 8 + TC_SPR_X3 < 256, error, "targa: sprite oltre la x 255"
.assert TC_SPRITE * 8 .mod 64 = 0, error, "targa: immagine dello sprite non allineata"

; i titoli disegnati (gen/titles.bin), dopo il codice della targa nel file del finale
.segment "TITLES"
    .incbin "titles.bin"
.segment "CODE"
