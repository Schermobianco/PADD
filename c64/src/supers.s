; Mosse speciali di NEXT: traduzione di `Next::super_moves` (rust/core/src/next.rs: barra, STRAIGHT
; SHOT e RISING STRIKE) e di `Cpu::special` (cpu.rs), più i gesti dei comandi, la grafica e i
; suoni. Sempre accese (cfg_super, da play_main), valgono per le partite NEXT e CHALLENGE; spente
; (solo nei banchi di prova) la partita è quella di prima (nessuna routine di qui cambia lo stato).
;
; Il programma è quasi pieno: gran parte del codice sta nella cartuccia (segmento SMCODE, nel
; .prg da SM_IMG, dopo le routine dell'avvio) e gira a SM_RUN, nella RAM del secondo schermo, che
; serve solo ai colori della bitmap dell'attract. Lo copia la scelta di NEXT, una pagina per frame
; nei primi frame di READY (sm_page): ogni partita NEXT passa di lì e l'attract, che ricopre quella
; RAM, viene sempre dopo. Nel programma (segmento CODE) ci sono le chiamate (next.s, game.s, cpu.s,
; input.s, pick.s, video.s), il menu, sm_page e le routine della partita che non ci stanno; poche
; altre (segmento LOWCODE) stanno nella pagina 2, dove title_unpack le copia all'avvio.
;
; Stato (per giocatore, passo 4 come il resto: X = lato * 4):
; - sm_meter: la barra, 0-P_SUPER_METER_MAX; ogni colpo P_SUPER_GAIN_HIT, lo scatto che intercetta
;   la palla P_SUPER_GAIN_DASH, il punto subito P_SUPER_GAIN_CONCEDED (sm_gain);
; - sm_arm: la mossa armata per il prossimo colpo, 0 nessuna, 1-2 STRAIGHT SHOT di livello 1-2,
;   3-4 RISING STRIKE di livello 1-2. Si arma con il livello dei settori pieni della barra
;   (P_SUPER_COST ciascuno, al massimo 2) e la barra si paga quando il tiro parte (sm_hit); se
;   viene annullata da un punto (sm_point) la barra resta;
; - sm_fl: il tiro in volo (Next::special_flight e special_level, per il disegno), 0 nessuno,
;   1 STRAIGHT SHOT, 2 RISING STRIKE, + 4 al livello 2;
; - sm_rise: RISING STRIKE da impennare (Next::rise_break), 0 nessuno, 1-2 dal giocatore sinistro
;   di livello 1-2, 3-4 dal destro: la soglia è in rise_lo/rise_hi.
;
; Comandi: in_flags IN_STRAIGHT o IN_RISE (PlayerInput::special), dalla CPU (sm_cpu) o dal gesto
; del joystick (sm_joy), come sul MiSTer, con avanti = verso l'avversario: giù, giù-avanti, avanti +
; fuoco = STRAIGHT SHOT; avanti, giù, giù-avanti + fuoco = RISING STRIKE. Il fuoco che completa il
; gesto diventa la mossa solo se la mossa può partire; altrimenti attiva il bonus selezionato, come
; sempre. Con i paddle un gesto più semplice (pad_knob in input.s): una manopola che gira veloce
; in giù poi in su + click = STRAIGHT SHOT, in su poi in giù + click = RISING STRIKE; pad_knob dà a
; sm_joy le direzioni (giù e giù-avanti, avanti) e il resto è lo stesso. Il riconoscitore del MiSTer
; (circa 400 byte) non ci sta.
;
; A schermo (sm_hud): la barra di ciascun giocatore accanto alle riserve (riga BAR_ROW, caratteri
; suoi, vuoti fuori da NEXT: gialla per settore pieno, cioè quando la mossa è pronta; con la mossa
; armata lampeggia, bianca STRAIGHT SHOT e gialla RISING STRIKE contro il grigio scuro),
; la racchetta gialla con la mossa di livello 2, la scritta della mossa nella metà di chi la fa
; (sm_labels: trattini da armata, la scritta al colpo), la palla gialla con la coda nel tiro della mossa e a lampi quando RISING STRIKE
; s'impenna. Suoni: gli effetti MOVE (attivazione) e SPECIAL (colpo) della ROM della musica, con
; le priorità del player Verilog.

SM_RUN   = $C400                ; dove gira (paddws.cfg, SMRAM)
SM_IMG   = $D500                ; dove sta nel .prg (SMIMG), poi nella flash
SM_BANK  = PRG_BANK + (SM_IMG - $0800) / $4000
SM_SRC   = $80 + ((SM_IMG - $0800) .mod $4000) / 256
SM_PAGES = >(__SMCODE_SIZE__ + 255)
.import __SMCODE_LOAD__, __SMCODE_RUN__, __SMCODE_SIZE__
.assert __SMCODE_LOAD__ = SM_IMG .and __SMCODE_RUN__ = SM_RUN, lderror, "mosse speciali fuori posto"
.ifdef BACKDROPS
.assert SM_RUN + __SMCODE_SIZE__ <= BG_KIRQ, lderror, "mosse speciali sopra BG_KIRQ (coda di SMCODE dello sfondo)"
.endif
.assert ((SM_IMG - $0800) .mod $4000) + $0400 <= $2000, error, "mosse speciali oltre la ROML del banco"
.assert SM_RUN = SCREEN2, error, "le mosse speciali stanno nel secondo schermo"

MAX_LEVEL  = 2                  ; MAX_SPECIAL_LEVEL
SM_CELL    = P_SUPER_METER_MAX / 4  ; barra: quattro celle, due per settore
.ifdef ROTATED
; campo girato: nella fascia, colonna ROT_HUD_COL, riga 14 chi gioca in basso (sinistro), 10 chi
; gioca in alto (destro): gli indirizzi dalla riga 10
BAR_ROW    = 10
BAR_COL_L  = 4 * 40 + ROT_HUD_COL
BAR_COL_R  = ROT_HUD_COL
.else
BAR_ROW    = 1                  ; barra: riga e prima colonna di ciascun lato, accanto alle riserve
BAR_COL_L  = 6
BAR_COL_R  = 30
.endif
SM_FLASH   = (12 * TV_HZ + 25) / 50 ; frame del lampo dell'impennata
SFX_MOVE    = SID_EFFECTS + 1   ; sm_fxp: effetti 6 e 7 del player (sid.s, fx_start)
SFX_SPECIAL = SID_EFFECTS + 2
.assert P_SUPER_METER_MAX = MAX_LEVEL * P_SUPER_COST, error, "barra: due settori"
.assert MAX_LEVEL = 2, error, "sm_tick: due livelli"
.assert SM_CELL = 4 * (BAR_CHARS - 1), error, "barra: un carattere ogni 4 unità della cella"
.assert P_SUPER_METER_MAX + P_SUPER_GAIN_CONCEDED < 256, error, "barra in un byte"
.assert IN_RISE = $40, error, "IN_RISE nel bit 6 (bit, bvc)"

; RISING STRIKE: s'impenna passati i 5/8 del campo (7/8 al livello 2) contati da chi colpisce
RISE_1 = (P_WIDTH >> 1) + (P_WIDTH >> 3)
RISE_2 = P_WIDTH - (P_WIDTH >> 3)
.assert ((RISE_1 | RISE_2) & $FFFF) = 0, error, "soglie di RISING STRIKE: pixel interi"

; gesto del joystick: tempi a 50 Hz di move_gesture (mister/rtl/pong_top.v)
STEP_F    = (15 * TV_HZ + 25) / 50 ; 0,3 s tra due direzioni
BTN_F     = (13 * TV_HZ + 25) / 50 ; 0,25 s dall'ultima al fuoco
; colpo di una mossa sulla racchetta di chi l'ha fatto (KICK_SECONDS di next_ui.rs): rinculo e
; lampo per 0,3 s; con la MAX il doppio (31 frame: rinculo più ampio, due lampi)
KICK_FRAMES = 15

.segment "BSS"
cfg_super: .res 1               ; mosse speciali accese: 1 dall'accensione (play_main), 0 solo nei banchi di prova
sm_on:     .res 1               ; mosse speciali nella partita in corso (next_init, solo NEXT)

.segment "LOWBSS"
sm_dash:   .res 1               ; bit 7: il colpo in corso è lo scatto (next_on_hit)
sm_vars:                        ; a zero a ogni partita NEXT (next_init)
sm_meter:  .res 8
sm_arm:    .res 8
sm_fl:     .res 1
sm_rise:   .res 1
cpu_wrise: .res 8               ; CPU: al tick prima un RISING STRIKE doveva ancora impennarsi
sm_age:    .res 8               ; joystick: frame da giù, giù-avanti, avanti tenuti (passo 4)
sm_shown:  .res 8               ; barra a schermo + 1 (0 = da disegnare); in sm_shown + 1 il suo
                                ; colore con la mossa armata (0 nessuno: quello dei settori)
sm_fxp:    .res 1               ; effetto da suonare (SFX_*)
sm_flash:  .res 1
SM_VARS = * - sm_vars
.assert SM_VARS <= 128, error, "stato delle mosse speciali: next_init lo azzera con un byte"

.segment "NEXTBSS"
sm_kick:   .res 5               ; colpo di una mossa: frame dell'animazione della racchetta, per n_side (0, 4)

; ------------------------------------------------------------------------------------ programma

.segment "CODE"

; Velocità orizzontale minima al colpo della mossa Y (1-2 STRAIGHT SHOT, 3-4 RISING STRIKE) di
; n_side (raise_vx di next.rs): sotto, |vx| diventa il minimo della difficoltà, nel verso di chi ha
; colpito. Nella MAIN perché SMCODE è pieno; conserva Y, X torna n_side. Circa 160 cicli al più. I
; cicli vanno da X = $FC a 0 (inx non tocca il riporto) su ball_vx + 4, che in pagina zero torna a
; ball_vx.
.proc sm_floor
    sty m_t
    lda cfg_diff
    asl a
    asl a
    cpy #3
    bcc :+
    adc #16 - 1                 ; RISING STRIKE: la seconda tabella (C = 1)
:   tay
    ldx #$fc
    lda n_side
    bne right
    sec                         ; da sinistra vx > 0: vx - minimo, con il prestito vx < minimo
:   lda ball_vx + 4,x
    sbc min_tab,y
    iny
    inx
    bne :-
    bcs done
    jsr back
:   lda min_tab,y               ; vx = minimo
    sta ball_vx + 4,x
    iny
    inx
    bne :-
    beq done
right:
    clc                         ; da destra vx < 0: vx + minimo, con il riporto |vx| <= minimo
:   lda ball_vx + 4,x           ; (a |vx| = minimo la copia non cambia nulla)
    adc min_tab,y
    iny
    inx
    bne :-
    bcc done
    jsr back
    sec
:   lda #0                      ; vx = -minimo
    sbc min_tab,y
    sta ball_vx + 4,x
    iny
    inx
    bne :-
done:
    ldy m_t
    ldx n_side
    ; animazione del colpo sulla racchetta (pad_sprite): KICK_FRAMES frame, il doppio con la MAX
    ; (codice pari), che rincula di più e lampeggia due volte
    tya
    lsr a
    lda #KICK_FRAMES
    bcs :+
    lda #KICK_FRAMES * 2 + 1
:   sta sm_kick,x
    rts
back:                           ; di nuovo al primo byte del minimo
    dey
    dey
    dey
    dey
    ldx #$fc
    rts
; per difficoltà: STRAIGHT SHOT, poi RISING STRIKE (Params::super_min_vx_*)
min_tab: .dword T_SM_MIN_STRAIGHT, T_SM_MIN_RISE
.endproc
.assert ball_vx < $100 - 4, error, "sm_floor: ball_vx deve stare in pagina zero"

; Pagina A del codice delle mosse speciali dalla cartuccia a SM_RUN (circa 3.800 cicli).
.proc sm_page
    tax
    clc
    adc #SM_SRC
    sta ef_src+2
    txa
    adc #>SM_RUN
    tay
    lda #SM_BANK
    ldx #1
    jmp ef_copy
.endproc

; Inizio della partita NEXT con le mosse accese (next_init, stato già a zero): gesti dimenticati,
; i caratteri della barra (restano: fuori da NEXT non si vedono). Le icone si preparano nei primi
; frame (sm_hud). Con gli sfondi sta in SMCODE (dove restano 62 byte prima di BG_KIRQ) per
; lasciare spazio in MAIN sull'NTSC.
.ifdef BACKDROPS
.segment "SMCODE"
.endif
.proc sm_init
    lda #$ff
    ldx #7
:   sta sm_age,x
    dex
    bpl :-
    ldx #8 * BAR_CHARS - 1
:   lda bar_glyphs,x
    sta CHARSET + 8 * BAR_C0,x
    dex
    bpl :-
    rts
.endproc
.ifdef BACKDROPS
bar_glyphs: .byte BAR_GLYPHS
.segment "CODE"
.endif

; Scritte delle mosse speciali. Sul C64 sono semplificate (scelta dell'utente del 2026-12-01, per
; fare posto alla storia e al boato del pubblico): al colpo con la mossa il suo nome, giallo, nella
; metà del campo di chi l'ha tirata, per un secondo; poi via. Sul PC e sul MiSTer (next_ui.rs,
; draw_labels) ci sono anche i trattini della mossa armata e le fasi del colpo. Che una mossa è
; armata lo dicono l'icona accanto alle riserve e la racchetta gialla. Riga MV_ROW, tra il muro del
; GUARDIAN e la mezzeria; la scritta si disegna solo se il frame ha tempo (se no al frame dopo).
.ifdef ROTATED
; campo girato: nella metà di chi fa la mossa, riga 5 in alto (P2) e 18 in basso (P1), centrata
; nelle 30 colonne
MV_COL    = (ROT_FIELD_COLS - 17) / 2
.else
MV_ROW    = 4                   ; sotto i punteggi (righe 1-3)
MV_COL    = 2                   ; prima colonna a sinistra, a destra MV_COL + 19: 17 celle
.endif
MV_W      = 17                  ; "MAX STRAIGHT SHOT"
MV_END    = (50 * TV_HZ + 25) / 50 ; un secondo (SPECIAL_HIT_SECONDS)
.ifdef ROTATED
.assert MV_COL + MV_W <= ROT_FIELD_COLS, error, "scritte delle mosse sul muro"
.else
.assert MV_COL + 19 + MV_W <= 38 .and MV_COL + MV_W <= 19, error, "scritte delle mosse sul muro o sulla mezzeria"
.endif

; (next_fx_scene la chiama solo con sm_on e con qualcosa da fare: un colpo con la mossa o una
; scritta a schermo.)
.proc sm_labels
    ldx #1
side:
    jsr one
    dex
    bpl side
    rts
one:
    ; il colpo con la mossa (EV_SPECIAL) di chi la palla lascia: la scritta è da disegnare
    lda events+1
    and #EV_SPECIAL_HI
    beq poll
    lda ball_vx+3
    eor mv_sign,x
    bmi poll
    lda sm_fl                   ; bit 1 RISING STRIKE, bit 2 livello 2 (MAX)
    beq poll
    sta mv_kind,x
    lda #1
    sta mv_st,x
poll:
    lda mv_st,x
    beq out
    cmp #2
    beq shown
    jsr frame_late              ; frame già avanti: al prossimo (X resta)
    bcs out
    lda #2
    sta mv_st,x
    lda #0
    sta mv_t,x
    lda #$ff                    ; si disegna
    bne put
shown:
    inc mv_t,x
    lda mv_t,x
    cmp #MV_END
    bcc out
    lda #0
    sta mv_st,x                 ; (A = 0: si cancella)
put:
    jmp mv_put
out:
    rts
.endproc
mv_sign: .byte $00, $80         ; con eor sul bit 7 di ball_vx: 1 se la palla va verso il lato, 0 se
                                ; se ne allontana

; La scritta del lato X: disegnata (A = $ff) o cancellata (A = 0). X resta.
.proc mv_put
    sta mv_tmp
    stx mv_side
    jsr shots_erase             ; (i colpi del BLASTER rimetterebbero quello che c'era)
    ldx mv_side
    lda mv_kind,x               ; 0 STRAIGHT SHOT, 1 RISING STRIKE, 2 e 3 le MAX
    lsr a
    and #3
    tay
    lda mv_scr_lo,x             ; la cella della prima lettera
    clc
    adc mv_skip,y
    sta ptr
    lda mv_scr_hi,x
    adc #0
    sta ptr+1
    lda mv_from,y               ; il titolo
    clc
    adc #<mv_titles
    sta ptr2
    lda #>mv_titles
    adc #0
    sta ptr2+1
    lda mv_lens,y
    sta mv_len
    tay
    dey
chars:
    lda #CH_BLANK
    bit mv_tmp
    bpl :+
    lda (ptr2),y
    cmp #' '
    beq :+
    tax
    lda font_map - 32,x
    .byte $2c                   ; (salta il CH_BLANK dello spazio)
:   lda #CH_BLANK
    sta (ptr),y
    dey
    bpl chars
    bit mv_tmp                  ; cancellata: i colori non contano
    bpl done
    lda ptr+1
    clc
    adc #>($d800 - SCREEN)
    sta ptr+1
    ldy mv_len
    dey
    lda #COL_YELLOW
:   sta (ptr),y
    dey
    bpl :-
done:
    ldx mv_side
    rts
.endproc
; per mv_kind / 2: STRAIGHT SHOT, RISING STRIKE, MAX STRAIGHT SHOT, MAX RISING STRIKE
mv_from: .byte 4, MV_W + 4, 0, MV_W     ; da dove nel titolo (senza "MAX ")
mv_lens: .byte MV_W - 4, MV_W - 4, MV_W, MV_W
mv_skip: .byte 2, 2, 0, 0               ; colonne in più per centrarla nelle 17 del lato
mv_titles: .byte "MAX STRAIGHT SHOT", "MAX RISING STRIKE"
.ifdef ROTATED
mv_scr_lo: .byte <(SCREEN + 18 * 40 + MV_COL), <(SCREEN + 5 * 40 + MV_COL)
mv_scr_hi: .byte >(SCREEN + 18 * 40 + MV_COL), >(SCREEN + 5 * 40 + MV_COL)
.else
mv_scr_lo: .byte <(SCREEN + MV_ROW * 40 + MV_COL), <(SCREEN + MV_ROW * 40 + MV_COL + 19)
mv_scr_hi: .byte >(SCREEN + MV_ROW * 40 + MV_COL), >(SCREEN + MV_ROW * 40 + MV_COL + 19)
.endif

; stato delle scritte, per lato (mv_st azzerato da hud_reset), poi le temporanee
mv_st:    .byte 0, 0            ; 0 nessuna, 1 da disegnare, 2 a schermo
mv_kind:  .byte 0, 0            ; la mossa: sm_fl del colpo
mv_t:     .byte 0, 0            ; frame dal disegno
mv_len:   .byte 0
mv_tmp:   .byte 0
mv_side:  .byte 0

; Boato del pubblico, solo sul C64 (sul PC e sul MiSTer viene dalle tribune), in tutte le partite
; NEXT (next_fx_scene, dopo il tick). A ogni punto, alla fine della pausa prima della battuta
; (serve_timer a 1, mezzo secondo: quanto l'effetto del punto; non alla prima battuta, sullo 0-0), la
; voce 3 fa il rumore di una folla: l'inviluppo del SID sale in 100 ms e si spegne in 2,4 s, il
; muro di voci respira (la frequenza del rumore sale e scende ogni 16 frame) e a caso un frame di
; rumore chiaro fa gli applausi. Il caso viene dall'oscillatore della voce 3 ($D41B), non dal
; generatore della partita. Se un effetto si prende la voce, il boato finisce; se la partita finisce,
; si spegne da solo (sostegno 0).
RR_LEN     = (100 * TV_HZ + 25) / 50 ; frame con il rumore che cambia (2 s)
RR_AD      = $8B                ; attacco 100 ms, decadimento 2,4 s
RR_SR      = $00                ; sostegno 0
RR_WALL    = $16                ; byte alto della frequenza del muro: da $16 a $1E
RR_CLAP    = $5A                ; applauso se il caso (0-255) è sotto: circa un frame su tre
.proc roar
    lda serve_timer
    cmp #1
    bne run
    lda score
    ora score+4
    beq run
    lda ch_active+3
    bne run
    lda #RR_AD
    sta SID + $13
    lda #RR_SR
    sta SID + $14
    lda #$81                    ; rumore, gate
    sta SID + $12
    lda #RR_LEN
    sta rr_n
run:
    ldy rr_n
    beq done
    lda ch_active+3             ; un effetto ha la voce: il boato finisce
    bne stop
    dey
    sty rr_n
    lda SID + $1B               ; caso
    cmp #RR_CLAP
    bcs wall
    ora #$60                    ; applauso: rumore chiaro, da $60 a $7F
    bne set
wall:
    tya                         ; il muro: un triangolo di 16 frame
    and #15
    cmp #8
    bcc :+
    eor #15
:   adc #RR_WALL
set:
    sta SID + $0F
done:
    rts
stop:
    lda #0
    sta rr_n
    rts
.endproc
rr_n: .byte 0                   ; frame del boato che restano (0 = niente; azzerato da hud_reset)

.ifndef BACKDROPS
bar_glyphs: .byte BAR_GLYPHS
.endif
; tracce degli effetti 6 e 7 del player (sid.s, fx_start), dalla ROM della musica
sid_track_move:    .byte SID_TRACK_MOVE
sid_track_special: .byte SID_TRACK_SPECIAL

; ------------------------------------------------------------------------------------ pagina 2

.segment "LOWCODE"

; C = 1 se il giocatore X può eseguire una mossa (NextPlayer::special_ready): barra sufficiente,
; nessuna mossa né bonus armato. X resta.
.proc sm_ready
    lda sm_arm,x
    bne no
    lda nx_armed,x
    cmp #B_NONE
    bne no
    lda sm_meter,x
    cmp #P_SUPER_COST
    rts
no: clc
    rts
.endproc

; C = 1 se il giocatore X può eseguire una mossa adesso: pronta (sm_ready) e la palla in gioco.
.proc sm_allow
    lda serve_timer
    ora serve_timer+1
    ora serve_timer+2
    ora serve_timer+3
    beq sm_ready
    clc
    rts
.endproc

; La barra del giocatore X cresce di A, fino al massimo. X resta.
.proc sm_gain
    clc
    adc sm_meter,x
    cmp #P_SUPER_METER_MAX + 1
    bcc :+
    lda #P_SUPER_METER_MAX
:   sta sm_meter,x
    rts
.endproc

; Match::next_on_point: le mosse armate si annullano senza spendere la barra e chi ha subito il
; punto carica la barra.
.proc sm_point
    lda sm_on
    beq done
    lda #0
    sta sm_arm
    sta sm_arm+4
    lda scorer
    eor #4
    tax
    lda #P_SUPER_GAIN_CONCEDED
    jmp sm_gain
done:
    rts
.endproc

; ------------------------------------------------------------------------------------ cartuccia

.segment "SMCODE"

; Match::next_special, alla fine del tick NEXT (next_tick), fuori dall'attesa della battuta: la
; mossa comandata (IN_STRAIGHT o IN_RISE) si arma, se può partire, con il livello dei settori pieni
; della barra (la barra si paga quando il tiro parte, sm_hit).
.proc sm_tick
    lda sm_on
    beq done
    or32 serve_timer
    bne done
    ldx #0
    jsr one
    ldx #4
one:
    lda in_flags,x
    and #IN_STRAIGHT | IN_RISE
    beq done
    sta m_t
    jsr sm_ready
    bcc done
    lda sm_meter,x              ; livello (1 o 2: sm_ready garantisce >= P_SUPER_COST)
    cmp #MAX_LEVEL * P_SUPER_COST
    lda #1
    adc #0
    ldy #EV_STRAIGHT_HI
    bit m_t
    bvc :+                      ; RISING STRIKE: 3-4
    clc
    adc #2
    ldy #EV_RISE_HI
:   sta sm_arm,x
    tya
    ora events+1
    sta events+1
    lda #SFX_MOVE
    sta sm_fxp
done:
    rts
.endproc

; Fine di Match::next_on_hit (colpo di n_side, scatto nel bit 7 di sm_dash): se una mossa è armata
; paga la barra (livello * P_SUPER_COST) prima del guadagno del colpo, poi parte il tiro della
; mossa, almeno alla velocità minima della mossa. STRAIGHT SHOT: orizzontale e più veloce
; (boost += boost >> (shift + 2 - livello)); RISING STRIKE: orizzontale, poi s'impenna alla soglia
; (sm_motion).
.proc sm_hit
    lda sm_on
    beq done
    ldx n_side
    ldy sm_arm,x
    beq gain
    lda sm_meter,x              ; paga la mossa (1-2 STRAIGHT, 3-4 RISE) prima del guadagno
    sec
    sbc cost_of-1,y
    bcs :+
    lda #0
:   sta sm_meter,x
gain:
    lda #P_SUPER_GAIN_HIT
    bit sm_dash
    bpl :+
    lda #P_SUPER_GAIN_DASH
:   jsr sm_gain                 ; (conserva X e Y)
    tya
    beq done
    lda #0
    sta sm_arm,x
    sta ball_vy
    sta ball_vy+1
    sta ball_vy+2
    sta ball_vy+3
    lda flight_of-1,y
    sta sm_fl
    event_hi EV_SPECIAL_HI
    lda #SFX_SPECIAL
    sta sm_fxp
    jsr sm_floor
    cpy #3
    bcc boost
    tya                         ; RISING STRIKE: 3-4; a sinistra 1-2 (cpx: C = 1)
    cpx #0
    bne :+
    sbc #2
:   sta sm_rise
boost:
    ldx #3
:   lda ball_boost,x
    sta n_t,x
    dex
    bpl :-
    ldx boost_shift-1,y
    beq add
:   lsr n_t+3                   ; il boost è positivo (STRAIGHT: x1,5 / x2; RISE: x1,25 / x1,5)
    ror n_t+2
    ror n_t+1
    ror n_t
    dex
    bne :-
add:
    ldx #$fc
    clc
:   lda ball_boost + 4,x
    adc n_t + 4,x
    sta ball_boost + 4,x
    inx
    bne :-
done:
    rts
cost_of:     .byte P_SUPER_COST, 2 * P_SUPER_COST, P_SUPER_COST, 2 * P_SUPER_COST
boost_shift: .byte P_SUPER_STRAIGHT_SHIFT + 1, P_SUPER_STRAIGHT_SHIFT, 2, 1
flight_of:   .byte 1, 1 + 4, 2, 2 + 4
.endproc
.assert ball_boost < $100 - 4 .and n_t < $100 - 4, error, "sm_hit: ball_boost e n_t devono stare in pagina zero"

; Next::ball_motion, RISING STRIKE (sm_rise non zero, n_u = |vx|): passata la soglia la palla
; s'impenna a 45 gradi verso il bordo lontano dalla racchetta verso cui va. La previsione delle
; CPU (cached_arrival) tiene vx e boost, non vy: va rifatta.
.proc sm_motion
    ldy sm_rise
    lda ball_vx+3
    bmi left
    lda ball_x+2                ; verso destra: x >= soglia (intera)
    cmp rise_lo-1,y
    lda ball_x+3
    sbc rise_hi-1,y
    bcc no
    lda #0                      ; away_from guarda la racchetta di n_side xor 4
    beq go
left:
    sec                         ; verso sinistra: soglia - x >= 0
    lda #0
    sbc ball_x
    lda #0
    sbc ball_x+1
    lda rise_lo-1,y
    sbc ball_x+2
    lda rise_hi-1,y
    sbc ball_x+3
    bcc no
    lda #4
go:
    sta n_side
    lda #0
    sta sm_rise
    sta cpu_ok
    sta cpu_ok+4
    mov32 n_t, n_u
    jsr away_from
    lda #SM_FLASH
    sta sm_flash
no:
    rts
.endproc

rise_lo: .byte <(RISE_1 >> 16), <(RISE_2 >> 16), <((P_WIDTH - RISE_1) >> 16), <((P_WIDTH - RISE_2) >> 16)
rise_hi: .byte >(RISE_1 >> 16), >(RISE_2 >> 16), >((P_WIDTH - RISE_1) >> 16), >((P_WIDTH - RISE_2) >> 16)

; Cpu::input per la CPU X (c_side) con un RISING STRIKE in arrivo: quando s'impenna il tempo di
; reazione riparte da capo (cpu_since), come per una palla nuova.
.proc sm_cpu_rise
    lda sm_rise
    beq none
    lda #1
    sta cpu_wrise,x
    rts
none:
    lda cpu_wrise,x
    beq done
    lda #0
    sta cpu_wrise,x
    lda c_coming
    beq done
    lda #0
    sta cpu_since,x
done:
    rts
.endproc

; Cpu::special per la CPU X (c_side), con il suo generatore in rng, se non attiva un bonus: con la
; palla in arrivo già vista (cb_aim, punto d'arrivo previsto in cb_y), la mossa pronta, la
; racchetta sul punto d'arrivo e nessun errore di mira voluto (entro mezza racchetta tutti e due),
; un'estrazione below(odds * 2): 0 STRAIGHT SHOT, 1 RISING STRIKE (odds = bonus_odds, il doppio con
; un solo settore pieno). X resta.
.proc sm_cpu
    lda c_flags
    and #IN_ACTIVATE
    bne no
    lda cb_aim
    beq no
    jsr sm_ready
    bcc no
    sub32 c_d, cb_y, {pad_y,x}
    jsr half_out
    bcs no
    mov32 c_d, {cpu_error,x}
    jsr half_out
    bcs no
    lda cpu_bonus,x
    ldy sm_meter,x
    cpy #MAX_LEVEL * P_SUPER_COST
    bcs :+
    asl a
:   ldy #0
    asl a
    bcc :+
    iny
:   sta m_b
    sty m_b+1
    jsr rng_below               ; A basso, X alto
    ldy #IN_STRAIGHT
    cpx #0
    bne none
    cmp #1
    bcc got
    bne none
    ldy #IN_RISE
got:
    tya
    ora c_flags
    sta c_flags
none:
    ldx c_side
no:
    rts
; C = 1 se |c_d| è oltre mezza racchetta della CPU X
half_out:
    jsr abs_cd
    cmp32 {pad_half,x}, c_d
    asl a                       ; il segno di mezza racchetta - |c_d|
    rts
.endproc

; Joystick del giocatore Y (X = Y * 4), a ogni frame prima del fuoco (next_keys, solo con sm_on):
; età delle tre direzioni, poi il fuoco che completa un gesto, se la mossa può partire, diventa la
; mossa (e non attiva il bonus). X e Y restano.
; Con i paddle pad_knob (input.s) calcola le direzioni tenute (A, m_lo) e salta a `have`.
.proc sm_joy
.ifdef ROTATED
    lda joy_raw,y               ; (campo girato: per tutti e due i gesti del giocatore sinistro di
    sta m_lo                    ; oggi, sul joystick com'è: avanti è destra, giù è giù)
    and #JOY_RIGHT
.else
    lda joy,y                   ; tenute: bit 0 giù, 1 giù-avanti, 2 avanti, e il bit 3 che
    sta m_lo                    ; ferma il conto delle età
    and toward,y
.endif
    beq not_fw
    lda m_lo
    and #JOY_DOWN | JOY_UP
    beq fw
    cmp #JOY_DOWN
    bne none
    lda #2 | 8
    bne have
fw: lda #4 | 8
    bne have
not_fw:
    lda m_lo
    and #JOY_DOWN
    lsr a
    ora #8
    .byte $2c                   ; (bit: salta il lda)
none:
    lda #8
have:
    sta m_lo
    cmp #8                      ; nessuna tenuta e le tre età già al massimo (quasi sempre
    bne age                     ; il joystick della CPU): restano
    lda sm_age,x
    and sm_age+1,x
    and sm_age+2,x
    cmp #$ff
    beq fire
age:
    lsr m_lo
    beq aged
    lda #0
    bcs :+
    lda sm_age,x
    cmp #$ff
    beq :++
    adc #1
:   sta sm_age,x
:   inx
    bne age                     ; (sempre)
aged:
    dex
    dex
    dex
fire:
    lda fire_edge,y
    beq done
    jsr sm_allow
    bcc done
    jsr gesture
    beq done
    ora in_flags,x
    sta in_flags,x
    lda #0
    sta fire_edge,y
    lda #$ff
    sta sm_age,x
    sta sm_age+1,x
    sta sm_age+2,x
done:
    rts
.endproc
sm_joy_have = sm_joy::have     ; l'ingresso di pad_knob (input.s)

; Gesto del joystick dalle età del giocatore X (move_gesture): A = IN_RISE, IN_STRAIGHT o 0 (Z = 1).
; Le direzioni nell'ordine, a non più di STEP_F frame l'una dall'altra, l'ultima entro BTN_F.
.proc gesture
    lda sm_age,x                ; giù prima di giù-avanti
    sec
    sbc sm_age+1,x
    bcc no
    cmp #STEP_F + 1
    bcs no
    lda sm_age+1,x              ; RISING STRIKE: avanti, giù, giù-avanti
    cmp #BTN_F + 1
    bcs qcf
    lda sm_age+2,x
    sec
    sbc sm_age,x
    bcc qcf
    cmp #STEP_F + 1
    bcs qcf
    lda #IN_RISE
    rts
qcf:
    lda sm_age+2,x              ; STRAIGHT SHOT: giù, giù-avanti, avanti
    cmp #BTN_F + 1
    bcs no
    lda sm_age+1,x
    sec
    sbc sm_age+2,x
    bcc no
    cmp #STEP_F + 1
    bcs no
    lda #IN_STRAIGHT
    rts
no: lda #0
    rts
.endproc

; A ogni frame di partita NEXT con sm_on (next_hud, dopo gli sprite): palla e racchette gialle,
; scritta e suono della mossa attivata o del suo colpo, barre, icone ancora da preparare.
.proc sm_hud
.ifdef SMFULL
    lda #P_SUPER_METER_MAX      ; prova per VICE (-Define SMFULL): barre sempre piene, mosse MAX
    sta sm_meter
    sta sm_meter+4
.endif
    lda sm_fl                   ; tiro della mossa: palla gialla, bianca a lampi all'impennata
    beq pads
    ldx #COL_YELLOW
    lda sm_flash
    beq :+
    dec sm_flash
    and #2
    beq :+
    ldx #COL_WHITE
:   stx sh_col
pads:
    lda sm_arm                  ; mossa di livello 2 armata (sm_arm pari): racchetta gialla
    beq :+
    lsr a
    bcs :+
    lda #COL_YELLOW
.ifdef ROTATED
    sta shb_col + SPN_MC        ; (campo girato: il multicolore della metà in basso)
    sta shb_col + SPN_MC + 1
.else
    sta sh_col + SPN_PAD
.endif
:   lda sm_arm+4
    beq :+
    lsr a
    bcs :+
    lda #COL_YELLOW
.ifdef ROTATED
    sta sh_col + SPN_MC         ; (e della metà in alto)
    sta sh_col + SPN_MC + 1
.else
    sta sh_col + SPN_PAD + 1
.endif
:
    ; suono e barre guardano il tempo solo se hanno da fare (un frame avanti lo resta fino alla
    ; fine); il suono rimandato non ferma le barre, che hanno la loro soglia
sound:
    lda sm_fxp                  ; MOVE dopo BOOST e punto, SPECIAL solo dopo il punto (pong_sid.v)
    beq bars
    jsr frame_late_small        ; frame già avanti: il suono al prossimo
    bcs bars
    lda sm_fxp
    cmp #SFX_MOVE
    bne :+
    lda events
    and #EV_BOOST | EV_SCORE
    bne drop
:   bit $fffb                   ; la voce di CHALLENGE ha il SID
    bmi drop
    ldx sm_fxp
    jsr sid_fx_start
    lda #0
    sta fx_pend                 ; l'effetto rimandato del tick (colpo o muro) non lo copre
drop:
    lda #0
    sta sm_fxp
bars:
    ldx #0
    jsr bar
    ldx #4
    jmp bar
.endproc

; Da next_hud (pick.s), con un bonus armato: riserve, selezioni e bonus armati come all'ultimo giro
; dei posti (le copie HC_*, che si rifanno qui) e la stessa fase del lampeggio: C = 1, niente da
; ridisegnare (circa 150 cicli); C = 0 il giro dei posti. Con lo sfondo nella MAIN: la coda di
; SMCODE da BG_KIRQ è dello sfondo.
.ifdef BACKDROPS
.segment "CODE"
.endif
.proc hud_same
    lda tick
    and #HUD_BLINK
    cmp hud_ph
    sta hud_ph
    bne diff
    ldx #4
look:
    lda nx_res,x
    cmp HC_RES,x
    bne diff
    lda nx_res+1,x
    cmp HC_RES+1,x
    bne diff
    lda nx_res+2,x
    cmp HC_RES+2,x
    bne diff
    lda nx_sel,x
    cmp HC_SEL,x
    bne diff
    lda nx_armed,x
    cmp HC_ARM,x
    bne diff
    dex
    dex
    dex
    dex
    bpl look
    rts                         ; (C = 1 da cmp)
diff:
    ldx #4
copy:
    lda nx_res,x
    sta HC_RES,x
    lda nx_res+1,x
    sta HC_RES+1,x
    lda nx_res+2,x
    sta HC_RES+2,x
    lda nx_sel,x
    sta HC_SEL,x
    lda nx_armed,x
    sta HC_ARM,x
    dex
    dex
    dex
    dex
    bpl copy
    clc
    rts
.endproc
.ifdef BACKDROPS
.segment "SMCODE"
.endif

; Barra del giocatore X, se è cambiata (il livello solo se il frame ha tempo, il colore sempre):
; quattro celle dalla colonna del suo lato, ognuna di SM_CELL unità (un carattere ogni 4), gialle
; quando il loro settore è pieno. Con la mossa armata tutte di un colore che lampeggia con la fase
; dei posti armati delle riserve (HUD_BLINK di tick, pick.s): bianche STRAIGHT SHOT, gialle RISING
; STRIKE, grigio scuro spente.
.proc bar
    lda sm_arm,x
    beq key                     ; (A = 0: i colori dei settori)
    lda tick
    and #HUD_BLINK
    beq lit
    lda #COL_DGRAY
    bne key                     ; (sempre)
lit:
    lda sm_arm,x                ; (3-4 RISING STRIKE)
    cmp #3
    lda #COL_WHITE
    bcc key
    lda #COL_YELLOW
key:
    sta m_lo
    cmp sm_shown+1,x
    bne draw                    ; colore cambiato (lampeggio, mossa armata o sparata): subito, a
    lda sm_meter,x              ; ogni frame (circa 200 cicli); la barra che cresce o cala ha la
    clc                         ; soglia dei posti delle riserve
    adc #1
    cmp sm_shown,x
    beq done
    jsr frame_late_hud
    bcs done
draw:
    lda m_lo
    sta sm_shown+1,x
    lda sm_meter,x
    clc
    adc #1
    sta sm_shown,x
    txa                         ; (un fascio sopra la barra la rimetterebbe com'era: solo quelli
    jsr shots_off_side          ; del lato; X resta)
    lda sm_meter,x
    sta m_t                     ; da distribuire
    sta v_n
    ldy #BAR_COL_L
    cpx #0
    beq :+
    ldy #BAR_COL_R
:   ldx #0
cell:
    lda m_t
    cmp #SM_CELL
    bcc :+
    lda #SM_CELL
:   pha
    eor #$ff
    sec
    adc m_t
    sta m_t
    pla
    lsr a
    lsr a
    clc
    adc #BAR_C0
    sta SCREEN + 40 * BAR_ROW,y
    lda m_lo                    ; (il colore della mossa armata)
    bne :++
    lda v_n
    cmp sector,x
    lda #COL_GRAY
    bcc :+
    lda #COL_YELLOW
:
:   sta $d800 + 40 * BAR_ROW,y
    iny
    inx
    cpx #4
    bne cell
done:
    rts
sector: .byte P_SUPER_COST, P_SUPER_COST, 2 * P_SUPER_COST, 2 * P_SUPER_COST
.endproc

.segment "CODE"
