; Motore degli sfondi animati per un tema (campo orizzontale). Lo include bggen/bgthemes.s
; (tools/gen_c64_bgtheme.py) dentro lo .scope del tipo, con già definiti BG_KIND, BG_SEG_RAM,
; BG_SEG_ROM e la geometria del tema (bggen/<tema>.inc); dopo viene il codice del tema
; (src/bg/<tema>.s). Indirizzi comuni in bg.inc, contratto in .claude/notes/c64-sfondi.md.
;
; Due parti:
; - il blocco che dopo GO va in RAM a $FC00 (BG_SEG_RAM): ingressi e gestori delle fasce, tabelle,
;   l'aggancio al ciclo del programma (bg_run) e all'inizio del frame (bg_rcopy);
; - il codice che gira dalla ROMH del banco del tema a $AB00 (BG_SEG_ROM), chiamato da BG_CALL con
;   $01 = $36: copia del blocco e accensione, pianificatore (il tema), spegnimento (bg_stop).
;
; Il timer B del CIA1 conta gli underflow del timer A, lungo una riga: un interrupt per fascia,
; alla riga BG_BTk, in modo continuo (ogni ingresso riscrive il latch: l'intervallo dopo la fascia
; che segue). Sfondo fermo: le celle sempre sugli sprite 5, 6, 7, che il gioco in partita con lo
; sfondo non usa (capsule su 1 e 2); nessuna fascia si spegne. Il pianificatore a fine programma
; fa solo il tick del tema (valori assoluti nelle tabelle, un byte alla volta, X e bit alto insieme
; fra sei e cli); se non parte (tardi, una voce) le celle restano ferme un frame.

; righe oltre le quali una parte del pianificatore non parte, perché finisca prima dell'interrupt
; del frame (RASTER_LINE): il tempo misurato, interrupt del gioco e dello sfondo compresi, più 2
; righe. Il tema (BG_TH_LINE) e il riarmo del timer (BG_REARM_LINE, 2 righe dopo il controllo).
; (regola dello sfondo, main.s: le righe contate da BG_GATE90 righe prima dell'interrupt, il 90%
; del frame, così il piano finisce entro il 90%; con BG_GATE90 = 0 come prima)
; (BG_PLAN_LINE è in bg.s: il controllo è in bg_plancall, nel programma)
BG_TH_LINE  = RASTER_LINE - 21 - ::BG_GATE90
BG_REARM_LINE = RASTER_LINE - 4 - ::BG_GATE90
BG_INIT_X   = (TV_BUDGET - TV_LCYC * BG_ROOM_INIT) / TV_LCYC   ; le celle del tema all'avvio (al
BG_INIT_LATE = BG_INIT_X - (BG_INIT_X > 255) * (BG_INIT_X - 255)  ; più 255)
.ifdef NTSC
BG_TA_KERNAL = $4295            ; latch del timer A del CIA1 dopo CINT (crt.s), NTSC
.else
BG_TA_KERNAL = $4025            ; e PAL
.endif

.assert BG_NB >= 2 .and BG_NB <= ::BG_MAXB, error, "sfondi: da 2 a 8 fasce"
; La catena delle fasce è in passo? Con il timer B in corsa vuole nel vettore l'ingresso della prima
; fascia (accesa) e il conteggio del timer più la riga fra BT + TV_LINES - 2 e BT + TV_LINES + 1 (BT
; la riga di quella fascia): uno in più se la lettura viene prima dell'underflow del timer A della
; riga, e la catena di bg_rearm sta una riga prima o no secondo dove cade quell'underflow nella riga
; (lo mette bg_tasync, una volta per partita) rispetto alla lettura di $D012; una riga di margine in
; più. Una fascia persa vale da 25 righe in su. Se no (una fascia persa: il suo interrupt fuso con
; quello dopo, o arrivato dopo l'interrupt del frame) il timer si ferma e la catena riparte a
; inizio frame (BG_STOPP = BG_REFIX: bg_rcopy, poi bg_frst nella ROM). Solo A.
; PAL: nell'interrupt del frame (il jmp irq_ack di irq_plain, play.s, deviato da bg_start). NTSC:
; da bg_rcopy, dopo tv_lateness (play.s), che così misura il frame come senza lo sfondo; lì può
; essere già dopo la riga 0, con TV_LINES - 256 righe in meno nella somma ($D012 riparte da 0), e
; con il frame partito tardi (tv_late) niente conto: la prima fascia può essere già passata (lo
; rifà il frame dopo).
.macro bg_frcode
bg_fr:
.ifdef NTSC
    bit ::tv_late
    bmi bg_frx
.endif
    lda $dc0f
    lsr a
    bcc bg_frx                  ; (fermo: nessuna catena)
    lda $fffe
.if BG_ANYPOP
    cmp BG_FS
.else
    cmp #<bg_slots
.endif
    bne bg_ffix
    lda $dc06                   ; (prima il timer, poi la riga)
    clc
    adc $d012
    sec
.if BG_ANYPOP
    sbc BG_FK                   ; (BT + TV_LINES - 2: da - 1 a 2 diventa da 0 a 3)
.else
    sbc #<(BG_BT0 + TV_LINES - 2)
.endif
    cmp #4
    bcc bg_frx
.ifdef NTSC
    adc #<(TV_LINES - 256) - 1  ; (C = 1) dopo la riga 0
    cmp #4
    bcc bg_frx
.endif
bg_ffix:
    lda #0
    sta $dc0f
    lda $dc0d                   ; (un interrupt del timer B in attesa non arriva più)
    lda #BG_REFIX
    sta ::BG_STOPP
bg_frx:
.ifdef NTSC
    rts
.else
    jmp ::irq_ack
.endif
.endmacro
; la fascia a contatto (BG_CONTACTk), se c'è: BG_CT (0: nessuna)
BG_CT .set 0
.repeat BG_NB, k
.if .ident(.sprintf("BG_CONTACT%d", k))
.assert BG_CT = 0 .and k >= 2, error, "sfondi: una fascia a contatto sola, non fra le prime due"
BG_CT .set k
.endif
.endrepeat

; ------------------------------------------------------------------------------------ blocco in RAM

.segment BG_SEG_RAM

; Celle cedute al gioco, per fascia (in testa al blocco: BG_TW, lo stesso indirizzo in tutti i
; temi, perché anche il programma le scrive, bg_skipc): bit 5-7 gli sprite 5-7 che la fascia non
; scrive (li usa il gioco: capsule oltre le due che stanno su 1 e 2), bit 0 la fascia rimette i
; registri comuni delle sue celle (la prima dopo quelle cedute). Le scrive bg_wplan nella ROM.
T_W:    .res ::BG_MAXB
.assert T_W = ::BG_TW, error, "sfondi: T_W non in testa al blocco"

; Gestori delle fasce (scene a 3 celle): li genera tools/gen_c64_bgtheme.py per la scena e la TV (macro bg_hcode del .inc): ingressi da 9 byte nella pagina dei vettori
; (bg_slots, pha / lda $d019 / bmi bg_r / jmp bg_h<k>), poi per fascia bg_h<k> (bg_ct<k> quella
; a contatto): T_W (se non 0, con celle cedute: niente Y, e dopo il latch bg_spec), le Y per prime,
; $DC0D, cli, latch (operando bg_sl<k>) e ingresso dopo, poi il resto delle celle della fascia, i
; valori fermi come operandi o niente se lo sprite li ha già; pla e rti (bg_hr<k>). Le fasce piene
; possono passare da bg_com (a tabelle) se lo spazio non basta. Gli sprite fra 5-7 che una fascia
; non ha restano con la Y di una fascia passata: niente DMA.
    bg_hcode
.assert >bg_slots = >bg_r, error, "sfondi: gli ingressi delle fasce in una pagina sola"

.if BG_TABS
; Fascia piena a tabelle (X = fascia + 1, dall'ingresso bg_h<k>): come i gestori generati, con i
; campi dalle tabelle; latch e ingresso dopo da T_SL e T_N.
bg_com:
    lda T_W - 1,x               ; (celle cedute: C = 1, niente Y e dopo il latch bg_spec)
    cmp #1
    bcs :+
.repeat 3, j                    ; (le Y per prime, prima di $DC0D e cli, come nei gestori generati)
    lda T_Y + BG_MAXB * j - 1,x
    sta $d00b + 2 * j
.endrepeat
:   lda $dc0d
    cli
    lda T_SL - 1,x
    sta $dc06
.if BG_ANYPOP
    lda T_SH - 1,x
    sta $dc07
.endif
    lda T_N - 1,x
    sta $fffe
    bcc :+
    jmp bg_spec                 ; (a BG_X)
:
    lda T_010 - 1,x
    eor $d010
    and #$e0
    eor $d010
    sta $d010
.repeat 3, j
    lda T_P + BG_MAXB * j - 1,x
    sta ::SPR_PTR + 5 + j
    lda T_X + BG_MAXB * j - 1,x
    sta $d00a + 2 * j
.endrepeat
.if BG_TCOL                     ; (i colori per fascia, se il generatore ci manda fasce che li cambiano)
.repeat 3, j
    lda T_C + BG_MAXB * j - 1,x
    sta $d02c + j
.endrepeat
.endif
.endif
bg_epx:
    ldx #0                      ; (operando: X dell'interrotto)
    pla
    rti

; bg_spec sta a BG_X (codice nella ROM, copiato da bg_load: più spazio per i gestori)

; Registri comuni degli sprite 5-7 in A (quelli dello sfondo): accesi, multicolore, dietro ai
; caratteri, i colori (operandi BG_COLn: li cambia il tema). Le espansioni no: in partita il gioco
; non espande mai gli sprite 5-7 (le capsule; il salto del TELEPORT espande l'icona, 1 o 2), così
; apply_shadows ci scrive già 0, e le celle non le cambiano.
bg_cregs:
    sta BG_WM
    ora $d015
    sta $d015
    lda #BG_HWMASK & $e0         ; (tutte le celle multicolore)
    eor $d01c
    and BG_WM
    eor $d01c
    sta $d01c
    lda BG_WM
    ora $d01b
    sta $d01b
    lda BG_WM
    and #$20
    beq :+
    lda #BG_HWCOL0
BG_COL5 = * - 1
    sta $d02c
:   lda BG_WM
    and #$40
    beq :+
    lda #BG_HWCOL1
BG_COL6 = * - 1
    sta $d02d
:   lda BG_WM
    and #$80
    beq :+
    lda #BG_HWCOL2
BG_COL7 = * - 1
    sta $d02e
:   rts

; Tabelle per fascia (BG_MAXB byte l'una, per cella j a j * BG_MAXB): le scrive la ROM (il tema),
; le leggono i gestori (i campi del tema) e bg_spec (tutti).
T_P:    .res 3 * ::BG_MAXB
T_X:    .res 3 * ::BG_MAXB
T_Y:    .res 3 * ::BG_MAXB
T_010:  .res ::BG_MAXB            ; bit alti degli X dello sfondo (il tema; contano i bit 5-7)
.macro bg_tab name
.repeat BG_NB, k
    .byte .ident(.sprintf("%s%d", name, k))
.endrepeat
.endmacro
T_CM:   bg_tab "BG_CM"          ; celle della fascia (bit 5-7)
.if BG_PERCOL
    bg_coldata                  ; T_C: colori delle celle senza hwcol, per bg_spec
.endif
.if BG_TABS | BG_ANYPOP
T_SL:                           ; latch del timer (fasce a tabelle e temi con fasce a comparsa, dove
.repeat BG_NB, k
    .byte <.ident(.sprintf("BG_SL%d", k))
.endrepeat
T_N:                            ; li scrive bg_pchain): l'intervallo dopo la fascia che segue, meno
.repeat BG_NB, k                ; 1; ingresso della fascia dopo
    .byte <(bg_slots + 9 * ((k + 1) .mod BG_NB))
.endrepeat
.endif
.if BG_ANYPOP
T_SH:   .res BG_NB              ; il byte alto del latch (la catena può essere corta: oltre 256 righe)
BG_RK:  .res 3                  ; per sprite j l'indice in T_Y della sua prima fascia accesa
BG_RM:  .res 1                  ; gli sprite 5-7 che hanno una fascia accesa (bit 5-7)
.endif

; Il frame (al posto di jsr frame nel ciclo di play_main): il programma, poi il pianificatore. Fuori
; dalla partita si spegne. Con una voce (la ROM non si accende: un suo NMI passerebbe dal KERNAL)
; o tardi (oltre BG_PLAN_LINE, o dopo l'interrupt del frame) niente piano: lo sfondo resta com'è
; (bg_skipc cede le celle a una capsula su 5-7 che il piano non ha visto).
bg_run:
    jsr ::frame
    lda ::state
    cmp #ST_PLAY
    bne bg_end
    lda ::bg_on                 ; spento durante il frame (ef_copy, OMEGA): niente piano, che
    beq bg_ret                  ; riarmerebbe il timer
.ifdef BG_LATCH_HIT
    lda ::events                ; (il tema lo chiede: un colpo del frame, con o senza boost,
    and #::EV_HIT | ::EV_BOOST  ; tenuto da parte per th_tick anche se il piano non gira; un
    beq :+                      ; match_step per frame)
    sta BG_HIT
    lda ::ball_x + 2            ; (parte intera, Q16.16)
    sta BG_HITX
    lda ::ball_x + 3
    sta BG_HITX + 1
    lda ::ball_y + 2
    sta BG_HITY
:
.endif
    bit $fffb
    bmi bg_hdrop
    jmp ::bg_plchk              ; (bg.s: tardi, bg_skip)
bg_hdrop:
    jmp ::bg_skipc
bg_ret:
    rts
; Fuori dalla partita: lo spegnimento all'inizio del frame dopo (bg_rcopy), quando le fasce di
; questo sono passate tutte (l'ultimo frame della partita resta intero); subito se il timer è
; fermo o se bg_rcopy non è passato.
bg_end:
    lda $dc0f
    lsr a
    bcc bg_off
    lda ::BG_STOPP
    bne bg_off
    dec ::BG_STOPP
    rts
; Spento: niente più fasce (bg_stop: timer fermo, capsule di nuovo su 5-7 dal frame dopo). Gli
; sprite 5-7 tornano al gioco con apply_shadows. X resta. Con BG_STOPP = BG_REFIX (catena fuori
; passo, da bg_rcopy) il timer riparte (bg_frst nella ROM): lo sfondo resta acceso e bg_rcopy si
; rifà da capo.
bg_off:
    ldy #BG_FN_STOP
    jsr BG_CALL
    lda ::bg_on
    bne bg_rcopy
    rts
; ef_copy deviata (la sua prima istruzione, sta EF_BANK): in partita, se la copia non scrive dove
; sta lo sfondo, le fasce continuano (la copia a interrupt accesi: le fasce passano da BG_KIRQ);
; se no si spegne (la ROM, bg_efchk). Y la pagina di destinazione, X le pagine: A, X e Y restano.
bg_ef:
    pha
    sty ::BG_EFP                ; (Y torna da BG_EFP, che la ROM non cambia: un byte di pila in meno)
    ldy #BG_FN_EF
    jsr BG_CALL
    ldy ::BG_EFP
    pla
    sta EF_BANK
    rts
.if .defined(NTSC) .and (.not BG_ANYPOP)
    bg_frcode                   ; (NTSC: qui senza fasce a comparsa, che hanno il blocco pieno)
.endif
; Inizio del frame (da frame, play.s, dopo apply_shadows e la musica): i registri degli sprite 5-7
; dello sfondo (quelli che la prima fascia non cede al gioco), che apply_shadows ha scritto con i
; valori del gioco, tornano dello sfondo, con le Y della prima fascia (le X e i puntatori vecchi
; non si vedono: la prima fascia li riscrive prima della sua riga). Gli sprite del gioco davanti
; ai caratteri. Restano del gioco anche gli sprite 5-7 che il gioco accende
; (sh_enable): una capsula tutta sopra la prima fascia non è tenuta da nessuna fascia (T_W), e la
; prima fascia, o la prima accesa, la riscrive dopo (bit 0, bg_wplan).
bg_rcopy:
.ifdef NTSC
    jsr bg_fr                   ; (la catena in passo?)
.endif
    lda ::BG_STOPP              ; partita finita al frame prima (o catena fuori passo): spento
    bne bg_off
.if BG_ANYPOP
    lda ::BG_POPW               ; il tema chiede altre fasce a comparsa: la catena nuova (la ROM,
    and #BG_POPMASK             ; bg_papply), ora che le fasce del frame prima sono passate
    cmp ::BG_POPU
    beq :+
    ldy #BG_FN_POP
    jsr BG_CALL
:
.endif
    lda #0
    sta $d01b
    lda ::sh_enable             ; (bit 0-4 li toglie BG_RM o BG_HWMASK)
    ora T_W
    eor #$ff
.if BG_ANYPOP
    and BG_RM                   ; (gli sprite con una fascia accesa, la Y della prima: bg_pchain)
    jsr bg_cregs
.repeat 3, j
    lda BG_WM
    and #$20 << j
    beq :+
    ldx BG_RK + j
    lda T_Y,x
    sta $d00b + 2 * j
:
.endrepeat
.else
    and #BG_HWMASK              ; (le Y: di ogni sprite dalla sua prima fascia, bg_ycopy)
    jsr bg_cregs
    bg_ycopy
.endif
    rts

.assert * <= ::BG_RAM + ::BG_RAM_PAGES * 256, error, "sfondi: blocco in RAM oltre $FEFF"

; ------------------------------------------------------------------------------------ ROM

.segment BG_SEG_ROM

; Chiamata da BG_CALL: Y = 0 copia e accensione, 1 piano, 2 il resto del piano, 3 spegnimento.
bg_rom:
    cpy #BG_FN_STOP
    bne :+
    lda ::BG_STOPP              ; (catena fuori passo: si riparte, in partita)
    cmp #BG_REFIX
    bne bg_stop
    jmp bg_frst
:
    cpy #BG_FN_EF
    beq bg_efchk
.if BG_ANYPOP
    cpy #BG_FN_POP
    bne :+
    jmp bg_papply
:
.endif
    dey
    bmi :+
    jne bg_more
    jmp bg_plan
:   jmp bg_load

; ef_copy in partita (BG_FN_EF, da bg_ef: BG_EFP la prima pagina di destinazione, X le pagine):
; se nessuna pagina è dello sfondo (blocco e vettori $FC-$FF, BG_X $EB, immagini $D8-$DF, BG_V1 e
; BG_KIRQ $C7, BG_V2 $C3, BG_CALL $03) le fasce continuano, con la copia a interrupt accesi; se no,
; o fuori dalla partita, spento. X resta.
bg_efchk:
    lda ::state
    cmp #ST_PLAY
    bne bg_stop
    ldy BG_EFP                  ; (X non va sulla pila: alla fine X = Y - BG_EFP)
@p: cpy #$03
    beq @no
    cpy #$c3
    beq @no
    cpy #$c7
    beq @no
    cpy #$eb
    beq @no
    cpy #$fc
    bcs @no
    cpy #$d8
    bcc :+
    cpy #$e0
    bcc @no
:   iny
    dex
    bne @p
    tya
    sec
    sbc BG_EFP
    tax
    lda #$ea                    ; nop al posto del sei (pad_mux lo rimette)
    sta ::ef_sei
    rts
@no:
    iny                         ; le pagine rimaste, per rifare X
    dex
    bne @no
    tya
    sec
    sbc BG_EFP
    tax
; Spento (BG_FN_STOP, dal blocco: bg_run fuori dalla partita, bg_ef): niente interrupt del timer
; B, vettori e istruzioni del programma come prima, sprite davanti ai caratteri (gli altri registri
; li rimette apply_shadows). A, X e Y restano.
bg_stop:
    php
    pha
    sei
    lda #$02
    sta $dc0d
    jsr bg_tstop                ; (A = 0)
    sta $d01b
    sta ::bg_on
    sta ::BG_STOPP
    sta BG_LDP                  ; (il blocco, se riparte, di nuovo dalla ROM)
    sta ::cap_sprite + 3        ; le capsule di nuovo su 5, 6, 7 (la quarta su 1 o 2)
    lda #::SPN_CAP
    sta ::cap_sprite
    lda #::SPN_CAP + 1
    sta ::cap_sprite + 1
    lda #::SPN_CAP + 2
    sta ::cap_sprite + 2
    lda #<BG_TA_KERNAL          ; timer A come lo lascia il KERNAL (CINT): il seme lo legge
    sta $dc04
    lda #>BG_TA_KERNAL
    sta $dc05
    lda #$11
    sta $dc0e
    lda #<::irq_handler
    sta $fffe
    lda #>::irq_handler
    sta $ffff
    lda #<::irq_kernal
    sta $0314
    lda #>::irq_kernal
    sta $0315
.ifndef NTSC
    lda #<::irq_ack             ; l'interrupt del frame senza bg_fr
    sta ::irq_pack
    lda #>::irq_ack
    sta ::irq_pack + 1
.endif
.ifndef ROTATED
    lda #$78                    ; sei: pad_under come prima
    sta ::pad_under::sei_op
.endif
    lda #<::frame
    sta ::play_main::bg_p_frame + 1
    lda #>::frame
    sta ::play_main::bg_p_frame + 2
    lda #$2c                    ; bit bg_p_copy
    sta ::frame::bg_p_copy
    lda #<::frame::bg_p_copy
    sta ::frame::bg_p_copy + 1
    lda #>::frame::bg_p_copy
    sta ::frame::bg_p_copy + 2
    lda #$fb
    sta ::mux_line::voice + 1
    lda #$ff
    sta ::mux_line::voice + 2
    lda #$8d                    ; sta EF_BANK
    sta ::ef_copy
    lda #<EF_BANK
    sta ::ef_copy + 1
    lda #>EF_BANK
    sta ::ef_copy + 2
    pla
    plp
    rts

; Il piano a passi, ognuno con le sue righe (BG_ROOM_*): prima di un passo, se il prossimo cambio a
; metà racchetta arriverebbe mentre gira, il piano si ferma (BG_SUB) e bg_run aspetta, nella RAM,
; che sia passato; poi da qui il passo, se c'è ancora tempo (se no come un piano non fatto in
; tempo). Righe di un passo (al più, misurate) più una fascia (BG_ROOM_BAND, se il timer B arriva
; prima) e una di margine.
BG_ROOM_ZON = 4 + 2 * (BG_CT > 0) ; le zone (e bg_ctpl, se non ha scritto a inizio piano)
BG_ROOM_REARM = 15 + 2 * (BG_CT > 0) ; le zone e il riarmo del timer (con l'attesa del carico)
BG_ROOM_TH = 16                 ; il tema
; BG_ROOM_INIT: all'avvio, ognuno dei passi delle celle del tema (th_init, poi th_init2 finché non
; dà C = 1): dal tema, se no 46 (bggen/bgthemes.s, che mette anche th_init2 = bg_sec)
BG_ROOM_BAND = 12               ; un gestore di fascia nel mezzo
bg_more:
    jsr bg_rl
    lda BG_SUB
    and #$7f
    tax
    lda #0
    sta BG_SUB
    cpx #3
    bcc @zon                    ; (0-2: le zone, cioè timer e tema)
    beq @th
    jmp bg_plan                 ; (4: un passo dell'avvio)
@zon:
    lda ::frame_flag
    bne @rts
    jmp bg_zon0
@th:
    lda ::frame_flag
    bne @rts
    jmp bg_th0
@rts:
    rts
; La riga del prossimo cambio a metà racchetta in BG_RL (RASTER_LINE - 3: il prossimo interrupt
; del raster è quello del frame, e nessun passo deve arrivarci, con tre righe per il ritorno da
; BG_CALL e la coda di bg_run; oltre BG_PLAN_LINE bg_wait non aspetta), la sua tappa in BG_T
; (bg_run aspetta che cambi). Con la regola dello sfondo (BG_GATE90, main.s) al più la riga del
; 90% del frame: nessun passo va oltre.
BG_RL90 = ::RASTER_LINE - 3 - ::BG_GATE90
bg_rl:
    ldx ::irq_stage + 1
    stx BG_T
    lda #BG_RL90
    cpx #<::irq_frame
    beq :++
    lda ::ar_line               ; la seconda racchetta, o la prima
    cpx ::ft_stage
    bne :+
    lda ::ft_line
:   cmp #BG_RL90
    bcc :+
    lda #BG_RL90
:   sta BG_RL
    rts
; Prima di un passo di A righe: se il cambio arriva prima della fine, piano fermo (passo sub).
.macro bg_rma sub
    cmp $dc06                   ; una fascia nel frattempo (righe al prossimo interrupt del timer B)
    bcc :+
    adc #BG_ROOM_BAND - 1       ; (C = 1)
:   adc $d012                   ; (C = 0) la riga di fine
    bcc :+
    lda #254                    ; (oltre la 255)
:   cmp BG_RL
    bcc :+
    lda #sub
    jmp bg_wait
:
.endmacro
.macro bg_rm need, sub
    lda #need
    bg_rma sub
.endmacro
; Righe per un passo, A: C = 1 se non finisce prima di BG_RL (come bg_rma, senza fermarsi). Solo
; nei temi che la chiamano (BG_USE_ROOM, dal generatore).
.if BG_USE_ROOM
bg_room:
    cmp $dc06
    bcc :+
    adc #BG_ROOM_BAND - 1       ; (C = 1)
:   adc $d012                   ; (C = 0)
    bcs :+
    cmp BG_RL
:   rts
.endif
; Piano fermo prima del passo A: bg_plancall (bg.s) aspetta il cambio di racchetta. Un cambio dopo la
; riga limite del piano non si aspetta (il frame dopo comincerebbe tardi): il passo è già tardi, come
; in bg_more.
bg_wait:
    ldx BG_RL
    cpx #BG_PLAN_LINE
    bcs @late
    ora #$80
    sta BG_SUB
    ldy #BG_FN_MORE
@late:
    rts

; Celle cedute al gioco (T_W, per fascia): gli sprite 5-7 accesi dal gioco nel frame a schermo
; (BG_PEN, BG_SY: dal piano prima, o da bg_skipc) e in quello dopo (sh_enable, BG_CY: i registri
; ombra) tengono le fasce dalla prima fino a quelle con l'interrupt non oltre 23 righe dopo la loro
; Y (le righe dello sprite, una per la scrittura); la fascia dopo rimette i registri comuni (bit 0).
; T_W si scrive solo se c'è o c'era qualcosa (BG_WZ). Il frame a schermo e quello dopo insieme: le
; fasce di questo frame che devono ancora arrivare e quelle del prossimo vanno bene tutte e due.
bg_wplan:
    lda ::sh_enable
    and #$e0
    sta BG_T3
    ora BG_PEN
    ora BG_WZ
    beq @save
    ldx #BG_NB - 1
    lda #0
:   sta BG_LV,x                 ; (le maschere nuove, in BG_LV: la ROM non legge T_W)
    dex
    bpl :-
    ldy #2
@j: lda bg_wbit,y
    and BG_T3
    beq :+
    lda BG_CY,y
    jsr @mark
:   lda bg_wbit,y
    and BG_PEN
    beq :+
    lda BG_SY,y
    jsr @mark
:   dey
    bpl @j
    lda #0
    sta BG_WZ
    ldx #BG_NB - 1
:   lda BG_LV,x
    sta T_W,x
    ora BG_WZ
    sta BG_WZ
    dex
    bpl :-
@save:
    lda BG_T3
    sta BG_PEN
    ldx #2
:   lda BG_CY,x
    sta BG_SY,x
    dex
    bpl :-
    rts
@mark:                          ; A = Y; le fasce con BT <= Y + 23 tengono lo sprite di bg_wbit,y
    clc
    adc #23
    bcc :+
    lda #255
:   sta BG_T4
    ldx #0
@m: lda BG_T4
    cmp bg_bt,x
    bcc @n                      ; (BT > Y + 23: questa fascia scrive di nuovo la cella)
    lda BG_LV,x
    ora bg_wbit,y
    sta BG_LV,x
    inx
    cpx #BG_NB
    bne @m
    rts
.if BG_ANYPOP
@n: lda bg_wbit,y               ; le fasce dopo quelle tenute che hanno la cella dello sprite, fino
    and bg_cm,x                 ; alla prima fissa (una a comparsa può essere spenta, ora o al
    beq :+                      ; frame dopo): le scrive tutte bg_spec
    lda BG_LV,x
    ora #1
    sta BG_LV,x
    lda bg_kbit,x
    and #BG_POPMASK
    beq @r
:   inx
    cpx #BG_NB
    bne @n
@r: rts
.else
@n: lda bg_wbit,y               ; la prima fascia dopo quelle tenute che ha la cella dello sprite
    and bg_cm,x                 ; (la scrive tutta, bg_spec: le fasce dopo saltano i valori fermi)
    bne :+
    inx
    cpx #BG_NB
    bne @n
    rts
:   lda BG_LV,x
    ora #1
    sta BG_LV,x
    rts
.endif
bg_wbit:    .byte $20, $40, $80

; Righe dall'interrupt del frame passate almeno A? (C = 1: tardi). Come frame_after.
bg_after:
    sta BG_T4
    lda ::frame_flag
    bne @late
    bit $d011
    bmi @early
    lda $d012
    cmp #RASTER_LINE
    bcs @early
    adc #TV_LINES - RASTER_LINE ; (C = 0)
    bcs @late
    cmp BG_T4
    rts
@early:
    clc
    rts
@late:
bg_sec:                         ; (th_init2 di un tema che non lo ha: finito)
    sec
    rts


; Pianificatore: all'inizio, un passo per frame, le celle del tema (th_init, th_init2), poi
; l'avvio del timer; poi a ogni frame il contatto (TITAN), il timer se è fermo, il tema.
bg_plan:
    jsr bg_rl
    lda BG_STEP
    cmp #9
    bcs @run
    lda #BG_INIT_LATE           ; le celle del tema, a passi (7: th_init, 8: th_init2 finché non
    jsr bg_after                ; dà C = 1)
    bcs @out
    bg_rm BG_ROOM_INIT, 4
    lda BG_STEP
    cmp #8
    bcs :+
    inc BG_STEP
    jmp th_init
:   jsr th_init2
    bcc @out
    inc BG_STEP                 ; (9: finite, dal frame dopo il timer)
@out:
    rts
@run:
    jsr bg_wplan                ; (sempre per primo: se no le celle cedute le mette bg_skipc)
.if BG_CT
    jsr bg_ctpl                 ; (la riga dell'interrupt a contatto)
.endif
bg_zon0:
    lda $dc0f                   ; le righe: con il timer da avviare, anche il riarmo
    lsr a
    lda #BG_ROOM_ZON
    bcs :+
    lda #BG_ROOM_REARM
:   bg_rma 2
.if BG_CT
    lda BG_CTF                  ; (il contatto, se a inizio piano era nella finestra delle letture)
    beq :+
    jsr bg_ctpl
:
.endif
    lda $dc0f
    lsr a
    bcs bg_th0
    jsr bg_rearm                ; (all'avvio; poi non si ferma più)
    lda $dc0f                   ; (se non è partito si riprova al piano dopo)
    lsr a
.if BG_ANYPOP
    bcs @cp                     ; (con le fasce a comparsa tutte spente il timer resta fermo, ma
    lda ::BG_POPU               ; bg_rcopy serve: è lì che si accendono; e il tema gira lo stesso,
    ora #BG_NPMASK              ; se no non le accende mai: GUARDIAN a riposo)
    bne @rts
    jsr @cp
    jmp bg_th0
@cp:
.else
    bcc @rts
.endif
    lda #$20                    ; acceso: dal frame dopo, a inizio frame, jsr bg_rcopy (dopo
    sta ::frame::bg_p_copy      ; apply_shadows e la musica), insieme alla prima fascia
    lda #<bg_rcopy
    sta ::frame::bg_p_copy + 1
    lda #>bg_rcopy
    sta ::frame::bg_p_copy + 2
@rts:
    rts
bg_th0:
    lda $d012
    cmp #BG_TH_LINE
    bcc :+
    rts
:
    bg_rm BG_ROOM_TH, 3
    lda ::frame_count
    sec
    sbc BG_FC
    cmp #9
    bcc :+
    lda #8
:   ldx ::frame_count
    stx BG_FC
    jmp th_tick
.if BG_CT
; Fascia a contatto: la riga del suo interrupt, frame per frame. Il cambio a metà racchetta (play.s)
; parte 3-4 righe prima della riga del cambio s (Y + 21) e la aspetta a interrupt spenti: se cade
; mentre l'ingresso a contatto scrive (di norma dalla riga BG_CTL0 a circa 3 righe dopo), Y e
; puntatori arrivano tardi. Con una s in BG_CTL0 ... BG_CTL0 + 6 l'interrupt va alla riga s - 7: le
; Y prima del cambio, poi l'ingresso aspetta la finestra dei puntatori a interrupt accesi (il cambio
; passa nel mezzo). Le s: del frame a schermo (operandi di play.s) se la fascia BG_CT - 2 non ha
; ancora letto il suo latch, e del frame dopo (registri ombra, BG_PY da bg_plancall). La riga si
; sposta con la coppia di latch T_SL[BG_CT - 2] (fino alla fascia a contatto) e T_SL[BG_CT - 1] (da
; lì alla fascia dopo), che non cambia la somma: scritta insieme, fra sei e cli, solo prima che la
; fascia BG_CT - 2 legga la sua o dopo l'interrupt a contatto di questo frame (la fascia sopra ha
; già letto l'altra). Se no BG_CTF resta acceso e si riprova alle zone. Righe in BG_T4.
BG_CTL0 = .ident(.sprintf("BG_BT%d", BG_CT))       ; la riga di norma (la finestra dei puntatori
BG_CTUP = .ident(.sprintf("BG_BT%d", BG_CT - 1))   ; comincia alla riga dopo)
BG_CTRD = .ident(.sprintf("BG_BT%d", BG_CT - 2))
BG_CTSL = .ident(.sprintf("BG_SL%d", BG_CT - 1))   ; T_SL[BG_CT - 1] di norma
BG_CTLMIN = BG_CTUP + 14        ; non prima della fine dell'ingresso della fascia sopra
.assert BG_CTLMIN <= BG_CTL0, error, "sfondi: fascia sopra troppo vicina al contatto"
bg_ctpl:
    lda #$ff
    sta BG_CTF
    sta BG_T4                   ; (la s più piccola fra quelle che cadono sul contatto)
    lda $d012
    cmp #BG_CTRD
    bcc @cur
    sbc #BG_CTUP + 2            ; (C = 1) nella finestra delle letture: niente, per ora
    bcc @rts
    cmp BG_CTS                  ; (la copia di T_SL[BG_CT - 2]: T_SL è sotto il KERNAL)
    bcs @nx
@rts:
    rts
@cur:
    lda $d015                   ; il frame a schermo: le racchette accese
    and #$08
    beq :+
    lda ::hl_yb
    jsr @s
:   lda $d015
    and #$10
    beq @nx
    lda ::hr_yb
    jsr @s
@nx:
    lda ::sh_enable             ; il frame dopo
    and #$08
    beq :+
    lda BG_PY
    jsr @sy
:   lda ::sh_enable
    and #$10
    beq :+
    lda BG_PY + 1
    jsr @sy
:   lda BG_T4                   ; la riga: s - 7 (con 255, nessuna: BG_CTL0), almeno BG_CTLMIN
    sec
    sbc #7
    cmp #BG_CTL0
    bcc :+
    lda #BG_CTL0
:   cmp #BG_CTLMIN
    bcs :+
    lda #BG_CTLMIN
:   sta BG_T4
    sec
    sbc #BG_CTUP + 1
    tay                         ; T_SL[BG_CT - 2]: dalla fascia sopra alla riga, meno 1
    lda #<(BG_CTSL + BG_CTL0)
    sec
    sbc BG_T4
    tax                         ; T_SL[BG_CT - 1]: quello di norma più lo spostamento
    sei
    lda $d012
    cmp #BG_CTRD
    bcc @w                      ; la fascia BG_CT - 2 non è ancora arrivata (e fino a cli non arriva)
    sbc #BG_CTUP + 2            ; (C = 1) oppure oltre l'interrupt a contatto di questo frame, alla
    bcc @n                      ; riga BG_CTUP + 1 + T_SL[BG_CT - 2]
    cmp BG_CTS
    bcc @n
@w: sty .ident(.sprintf("bg_sl%d", BG_CT - 2))
    sty BG_CTS
    stx .ident(.sprintf("bg_sl%d", BG_CT - 1))
    lda #0
    sta BG_CTF
@n: cli
    rts
@sy:
    clc                         ; (dalla Y la riga del cambio)
    adc #::PAD_ROWS
@s: cmp #BG_CTL0                ; una s che cade sul contatto: la più piccola
    bcc :+
    cmp #BG_CTL0 + 7
    bcs :+
    cmp BG_T4
    bcs :+
    sta BG_T4
:   rts
.endif

; La riga Y dell'underflow del timer A che viene (bg_rearm, bg_parm), letta poco prima di lui:
; attesa a interrupt accesi di un conteggio fra 16 e 32, poi a interrupt spenti il flag del timer
; A azzerato, v1 = il conteggio, Y = $D012, e di nuovo il conteggio. v1 al più 24 (la lettura al
; più 24 cicli prima dell'underflow, che bg_tasync mette dal ciclo 29 della riga: nella sua riga)
; e il secondo conteggio non sopra v1 (nessun underflow fra le due letture: il flag azzerato è
; prima di lui). Se no si riprova da W. Poi il carico dopo il flag è proprio questo underflow.
; Prima Y si leggeva subito dopo un underflow e il carico andava a quello dopo: con l'underflow
; tardi nella riga la lettura cadeva alla riga dopo o no, e la catena stava una riga prima o dopo
; per tutta la partita. Ora sta sempre una riga prima (l'interrupt alla riga BT - 1, dal ciclo 29
; circa), il caso migliore di prima. Restano A, X cambiati.
.macro bg_ysync W               ; (etichette senza nome: quelle con @ del chiamante restano sue)
:   lda $dc04
    cmp #33
    bcs :-
    cmp #16
    bcc :-
    sei
    ldx $dc0d                   ; (flag del timer A azzerato)
    lda $dc04
    ldy $d012
    cmp $dc04
    bcc :+                      ; (un underflow in mezzo)
    cmp #25
    bcc :++
:   cli
    jmp W
:
.endmacro

; Timer B fermo: riparte per la riga BG_BT0 del frame dopo, contando le righe da questa (il timer B
; conta un underflow in più: il conteggio è le righe meno 2), dall'underflow del timer A della riga
; letta (bg_ysync). Solo con il frame ancora in corso e lontano dall'interrupt: se no resta fermo
; (ci riprova il piano dopo). L'attesa della riga a interrupt accesi (i cambi a metà racchetta non
; aspettano); spenti dalla lettura all'avvio del timer.
bg_rearm:
.if BG_ANYPOP
    lda ::BG_POPU               ; la prima fascia accesa (BG_TZ...): nessuna, niente timer
    ora #BG_NPMASK
    jsr bg_pfirst
    bcs @rts
.endif
@w: lda ::frame_flag
    bne @rts
    bg_ysync @w
    bit $d011
    bmi @h
    cpy #RASTER_LINE
    bcs @e
    cpy #BG_REARM_LINE
    bcs @out
; (oltre RASTER_LINE la prima fascia del frame che viene, non di quello dopo: è dove
; bg_fr la aspetta, e da bg_rcopy, bg_frst, il frame dopo l'interrupt è intero)
@e:
.if BG_ANYPOP
    lda #<(TV_LINES - 2)
    ldx #>(TV_LINES - 2)
    bne @add                    ; (sempre)
@h: lda #<(TV_LINES - 258)
    ldx #>(TV_LINES - 258)
@add:
    clc
    adc BG_TZ
    bcc @set
    inx
.else
    lda #<(BG_BT0 + TV_LINES - 2)
    ldx #>(BG_BT0 + TV_LINES - 2)
    bne @set                    ; (sempre)
@h: lda #<(BG_BT0 + TV_LINES - 258)
    ldx #>(BG_BT0 + TV_LINES - 258)
.endif
@set:
    sty BG_T4
    sec
    sbc BG_T4
    sta $dc06
    txa
    sbc #0
    sta $dc07
:   lda $dc0d                   ; (dopo l'underflow della riga Y, sempre prima di quello dopo)
    lsr a
    bcc :-
    lda #$51                    ; parte, continuo, carica, conta gli underflow del timer A
    sta $dc0f
    cli
.if BG_ANYPOP
    lda BG_TZ + 1               ; poi l'intervallo dopo la prima fascia accesa
    sta $dc06
    lda BG_TZ + 2
    sta $dc07
    lda BG_TZ + 3
    sta $fffe
.else
    lda #BG_D0 - 1              ; poi l'intervallo dopo la prima fascia
    sta $dc06
    lda #0
    sta $dc07
    lda #<bg_slots
    sta $fffe
.endif
@rts:
    rts
@out:
    cli
    rts

; Catena fuori passo (BG_STOPP = BG_REFIX: l'interrupt del frame, bg_fr, ha fermato il timer), da
; bg_rcopy a inizio frame: di nuovo il timer sulla
; prima fascia, dal frame che viene se è ancora presto (bg_rearm). Fuori dalla partita spento.
bg_frst:
    lda ::state
    cmp #ST_PLAY
    jne bg_stop
    lda #0
    sta ::BG_STOPP
    lda $dc0f
    lsr a
    bcs :+                      ; (già ripartito: il piano, bg_zon0)
    jsr bg_tstop                ; (bg_ffix lo ha fermato dove era: a $FFFF, finché non riparte)
    jmp bg_rearm
:   rts

.if BG_ANYPOP
; Fasce a comparsa (BG_ANYPOP: fasce intere, BG_POPMASK). La catena delle fasce accese la scrive
; bg_pchain nel blocco (latch, byte alto, ingresso dopo; BG_RK, BG_RM per bg_rcopy) e la mette
; bg_papply all'inizio del frame (da bg_rcopy, se BG_POPW è cambiata): ferma il timer, la catena,
; poi il timer sulla prima fascia accesa (bg_parm), o fermo se non ce n'è nessuna.

; Da bg_rcopy (BG_FN_POP), a inizio frame: solo prima della prima fascia, della catena in uso e
; della nuova, con margine; se no al frame dopo.
bg_papply:
    lda ::BG_POPW
    and #BG_POPMASK
    ora #BG_NPMASK
    jsr bg_pfirst
    lda BG_TZ
    bcc :+
    lda #255
:   sta BG_T                    ; (la riga della prima fascia della nuova)
    lda ::BG_POPU               ; (poi quella in uso: bg_pfirst scrive anche BG_FS e BG_FK, che
    ora #BG_NPMASK              ; restano della catena in uso se la nuova non si mette)
    jsr bg_pfirst
    bcc :+
    lda #255
    sta BG_TZ
:   bit $d011
    bmi @ok
    lda $d012
    cmp #RASTER_LINE
    bcs @ok
    adc #BG_POP_ROOM            ; (C = 0) dentro l'immagine: prima delle due righe, con il tempo
    bcs @rts                    ; di fare la catena
    cmp BG_T
    bcs @rts
    cmp BG_TZ
    bcs @rts
@ok:
    jsr bg_tstop                ; la catena vecchia non parte più
    lda ::BG_POPW
    and #BG_POPMASK
    ora #BG_NPMASK
    jsr bg_pchain
    bcc bg_parm
@rts:
    rts
BG_POP_ROOM = 24                ; righe: la catena (al più circa 1.100 cicli) e l'attesa della riga

; Il timer sulla prima fascia accesa (BG_TZ...) dell'immagine che viene, da inizio frame (riga oltre
; RASTER_LINE, o dentro l'immagine prima della fascia): come bg_rearm, dall'underflow del timer A
; della riga letta (bg_ysync); il conteggio è le righe meno 2.
bg_parm:
    bg_ysync bg_parm
    bit $d011
    bmi @h
    cpy #RASTER_LINE
    bcs @v
    tya                         ; dentro l'immagine: BT - 2 - Y
    clc
    adc #3
    cmp BG_TZ
    bcs @late
    lda BG_TZ
    sbc #1                      ; (C = 0: - 2)
    ldx #0
    beq @set                    ; (sempre)
@h: lda #<(TV_LINES - 258)
    ldx #>(TV_LINES - 258)
    jmp @add
@v: lda #<(TV_LINES - 2)
    ldx #>(TV_LINES - 2)
@add:
    clc
    adc BG_TZ
    bcc @set
    inx
@set:
    sty BG_T4
    sec
    sbc BG_T4
    sta $dc06
    txa
    sbc #0
    sta $dc07
:   lda $dc0d
    lsr a
    bcc :-
    lda #$51                    ; parte, continuo, carica, conta gli underflow del timer A
    sta $dc0f
    cli
    lda BG_TZ + 1               ; poi l'intervallo dopo la prima fascia accesa
    sta $dc06
    lda BG_TZ + 2
    sta $dc07
    lda BG_TZ + 3
    sta $fffe
    rts
@late:
    cli                         ; (resta fermo: lo riarma il piano, bg_zon0)
    rts

; La catena per le fasce accese in A (bit k; con le fasce fisse): per ogni fascia accesa k, con n la
; accesa dopo e nn quella dopo ancora, T_N[k] l'ingresso di n, T_SL/T_SH[k] le righe da n a nn
; meno 1 (0 per le spente); BG_RK/BG_RM la prima fascia accesa di ogni sprite; BG_POPU; la prima
; fascia (bg_pfirst). Tutto dalle tabelle per maschera di bg_poptab (gen_c64_bgtheme.py): circa
; 200 cicli (il conto, prima, circa 1.100). C = 1 se nessuna fascia è accesa.
bg_pchain:
    sta BG_K
    and #BG_POPMASK
    sta ::BG_POPU
    ldx BG_K
    lda bgp_rm,x                ; (BG_RM nel blocco: la ROM non lo legge)
    sta BG_RM
.repeat 3, j
    lda .ident(.sprintf("bgp_rk%d", j)),x
    sta BG_RK + j
.endrepeat
    txa
    bne :+
    sec
    rts
:
.repeat BG_NB, k
    lda .ident(.sprintf("bgp_n%d", k)),x
    sta T_N + k
    lda .ident(.sprintf("bgp_sl%d", k)),x
    sta T_SL + k
    lda .ident(.sprintf("bgp_sh%d", k)),x
    sta T_SH + k
.endrepeat
    txa
; La prima fascia accesa (A: le accese) in BG_TZ (la riga), BG_TZ + 1 e + 2 (righe fino alla
; seconda, meno 1), BG_TZ + 3 (l'ingresso); l'ingresso e la riga più TV_LINES - 2 anche in BG_FS e
; BG_FK (a BG_X, per bg_fr). C = 1 se nessuna.
bg_pfirst:
    sta BG_K
    cmp #1
    bcc @rts                    ; (nessuna)
    tax
    lda bgp_tz0,x
    sta BG_TZ
    lda bgp_tz1,x
    sta BG_TZ + 1
    lda bgp_tz2,x
    sta BG_TZ + 2
    lda bgp_tz3,x
    sta BG_TZ + 3
    sta BG_FS
    lda bgp_fk,x
    sta BG_FK
    clc
    rts
@rts:
    sec
    rts
    bg_poptab
bg_kbit:    .byte $01, $02, $04, $08, $10, $20, $40, $80
bg_slo:
.repeat BG_NB, k
    .byte <(bg_slots + 9 * k)
.endrepeat
.endif

; Copia del blocco in RAM, 64 byte per chiamata (dopo GO, da bg_load in MAIN, a frame finito), poi
; l'accensione. BG_LDP: i pezzi già copiati, a 0 a ogni inizio partita (begin_match) e a ogni
; spegnimento (bg_stop: ef_copy in partita può scrivere sul blocco).
BG_LDX = BG_RAM_PAGES * 4       ; i pezzi del blocco
; Prima, il tempo nel frame (BG_LOAD_LATE, bg.s) e le righe fino al prossimo cambio a metà
; racchetta (BG_LOAD_LINES): se arriva prima, niente in questo frame (si riprova al frame dopo;
; aspettarlo qui allungherebbe il frame).
bg_load:
    lda #::BG_LOAD_LATE
    jsr ::frame_after
    bcs @rts
    jsr bg_rl
    cpx #<::irq_frame           ; (nessun cambio prima del frame: basta il tempo)
    beq @go
    lda #::BG_LOAD_LINES
    clc
    adc $d012
    bcs @rts
    cmp BG_RL
    bcc @go
@rts:
    rts
@go:
    ldx BG_LDP
    cpx #BG_LDX + BG_XN
    bcc :+
    jmp bg_start
:   inc BG_LDP
    cpx #BG_LDX
    bcc @blk
    lda bg_xpsl - BG_LDX,x      ; un pezzo di BG_X
    sta BG_U0
    lda bg_xpsh - BG_LDX,x
    sta BG_U1
    lda bg_xpdl - BG_LDX,x
    sta BG_U2
    lda #>::BG_X
    sta BG_U3
    ldy bg_xpn - BG_LDX,x
    jmp @cp
@blk:
    txa                         ; pagina, poi il quarto (BG_U0-BG_U3: sorgente e destinazione)
    lsr a
    lsr a
    clc
    adc #>::BG_BLKSRC
    sta BG_U1
    adc #>::BG_RAM - >::BG_BLKSRC  ; (C = 0)
    sta BG_U3
    txa
    asl a
    asl a
    asl a
    asl a
    asl a
    asl a
    sta BG_U0
    sta BG_U2
    ldy #63
@cp:
:   lda (BG_U0),y
    sta (BG_U2),y
    dey
    bpl :-
    rts
; Accensione: l'interrupt con il KERNAL acceso, lo stato, le deviazioni, le capsule sugli sprite 1
; e 2 (cap_sprite a 0: il primo dei due libero; dal frame dopo, prima che una capsula si veda: il
; gioco le calcola nel programma), il timer A su una riga, l'interrupt del timer B (il timer lo
; avvia il pianificatore, finite le celle del tema; le immagini le ha copiate bg_prep di bg.s
; prima di READY). Fino ad allora le fasce non arrivano e gli sprite 5-7 restano spenti.
bg_start:
    ldx #BG_KIRQ_LEN - 1
:   lda bg_kirq,x
    sta BG_KIRQ,x
    dex
    bpl :-
    lda #$60                    ; (rts: il player delle voci non c'è più, chi vuole il conto lo
    sta ::VOICE_COUNT           ; ricarica: ch_duel_theme)
    lda #0
    sta BG_TH1
.ifdef BG_LATCH_HIT
    sta BG_HIT
.endif
    sta BG_LDP
    sta ::BG_STOPP
.if BG_ANYPOP
    sta ::BG_POPW               ; (fasce a comparsa spente: la catena delle sole fasce fisse)
    lda #BG_NPMASK
    jsr bg_pchain
    lda #0
.endif
    ldx #BG_NB - 1
:   sta T_W,x                   ; (nessuna cella ceduta)
    dex
    bpl :-
    sta BG_PEN                  ; (nessuno sprite 5-7 del gioco visto)
    sta BG_WZ
    lda #$80                    ; capsule prima su 1 e 2, poi su 5, 6, 7 (video.s)
    ldx #3
:   sta ::cap_sprite,x
    dex
    bpl :-
    lda #0
    ldx #15
:   sta BG_LV,x                 ; (e i primi 8 byte di BG_TV2, per i temi)
    dex
    bpl :-
.if BG_CT
    lda #.ident(.sprintf("BG_SL%d", BG_CT - 2))    ; il contatto com'è nel blocco, e la sua copia
    sta .ident(.sprintf("bg_sl%d", BG_CT - 2))
    sta BG_CTS
.endif
    lda #7                      ; (le immagini sono già sotto l'I/O: bg_prep di bg.s; poi le
    sta BG_STEP                 ; celle del tema)
    lda ::frame_count
    sta BG_FC
    lda #<bg_run
    sta ::play_main::bg_p_frame + 1
    lda #>bg_run
    sta ::play_main::bg_p_frame + 2
    lda #<(bg_slots + 1)        ; mux_line: un byte >= $80 al posto di $FFFB (sempre come con
    sta ::mux_line::voice + 1   ; una voce: l'interrupt del cambio parte una riga prima)
    lda #>(bg_slots + 1)
    sta ::mux_line::voice + 2
    lda #$20                    ; jsr bg_ef
    sta ::ef_copy
    lda #<bg_ef
    sta ::ef_copy + 1
    lda #>bg_ef
    sta ::ef_copy + 2
    jsr bg_tasync
    sei
    jsr bg_tstop
    lda #<BG_KIRQ
    sta $0314
    lda #>BG_KIRQ
    sta $0315
.ifndef NTSC
    lda #<bg_fr                 ; PAL: l'interrupt del frame guarda la catena delle fasce (BG_X)
    sta ::irq_pack
    lda #>bg_fr
    sta ::irq_pack + 1
.endif
.ifndef ROTATED
    lda #$ea                    ; pad_under (video.s) a interrupt accesi: con $01 = $33 passano
    sta ::pad_under::sei_op     ; dal KERNAL a BG_KIRQ, che accende l'I/O (con il sei una pagina,
.endif                          ; circa 45 righe, faceva perdere una fascia: catena fuori passo)
    lda #<bg_slots
    sta $fffe
    lda #>bg_slots
    sta $ffff
    lda #$82                    ; interrupt del timer B
    sta $dc0d
    lda $dc0d
    lda #BG_YIELD
    sta ::bg_on
    cli
    rts
; Interrupt mentre gira la ROM ($01 = $36 o $33: il KERNAL lo manda a $0314): l'I/O e la RAM
; sotto il KERNAL accesi per il gestore vero ($FFFE), poi $01 come prima e i registri che il
; KERNAL ha messo da parte. A BG_KIRQ.
bg_kirq:
    lda $01
    pha
    lda #$35
    sta $01
    lda #>(BG_KIRQ + bg_kret - bg_kirq)
    pha
    lda #<(BG_KIRQ + bg_kret - bg_kirq)
    pha
    php
    jmp ($fffe)
bg_kret:
    pla
    sta $01
    pla
    tay
    pla
    tax
    pla
    rti
BG_KIRQ_LEN = * - bg_kirq
.assert BG_KIRQ_LEN <= ::BG_V1 - ::BG_KIRQ, error, "sfondi: BG_KIRQ oltre il suo posto"

; Timer B del CIA1 fermo, con il conteggio a $FFFF: così finché la catena non è armata chi legge
; $DC06 (bg_rma, bg_room) non vede una fascia che non può arrivare, e il valore non dipende da chi
; ha usato il timer prima (il reset, una partita di prima). Il latch lo riscrivono bg_rearm e
; bg_parm prima di farlo partire. A = 0.
bg_tstop:
    lda #0
    sta $dc0f
    lda #$ff
    sta $dc06
    sta $dc07
    lda #$10                    ; carica il latch, fermo
    sta $dc0f
    lda #0
    rts

; Timer A del CIA1: una riga, sempre, dall'inizio di una riga che non sia una badline (lì il VIC
; ferma la CPU fino a metà riga: l'underflow arriverebbe a fine riga), più un ritardo fisso: la
; fase della catena è la stessa in ogni partita. L'underflow cade fra i cicli 29 e 52 circa della
; riga (inizio della riga visto fra 0 e 19 cicli dopo, col DMA degli sprite, più 21 di attesa e
; l'avvio), dove bg_rearm e bg_parm leggono $D012 prima di lui sempre nella sua riga. Prima la
; prova della badline veniva prima dell'attesa della riga: una riga passata in mezzo dava una
; badline e l'underflow a fine riga, così la catena stava una riga dopo per tutta la partita.
bg_tasync:
    sei
    lda #TV_LINE - 1
    sta $dc04
    lda #0
    sta $dc05
@w: lda $d012                   ; inizio di una riga
:   cmp $d012
    beq :-
    lda $d011                   ; la riga dopo è una badline? ((YSCROLL - riga) & 7 = 1)
    sec
    sbc $d012
    and #7
    cmp #1
    beq @w
    lda $d012                   ; (al più circa 35 cicli nella riga: è ancora questa)
:   cmp $d012
    beq :-
    ldx #4                      ; 21 cicli
:   dex
    bne :-
    lda #$11                    ; parte, continuo, carica
    sta $dc0e
    cli
    rts

; Per i temi (th_init): tutte le celle con i valori iniziali del json (generatore, bg_initdata).
; Solo nei temi che la chiamano (BG_USE_TINIT, dal generatore).
.if BG_USE_TINIT
bg_tinit:
    ldx #3 * BG_MAXB - 1
:   lda bgi_x,x
    sta T_X,x
    lda bgi_y,x
    sta T_Y,x
    lda bgi_p,x
    sta T_P,x
    dex
    bpl :-
    ldx #BG_MAXB - 1
:   lda bgi_hi,x
    sta T_010,x
    dex
    bpl :-
    rts
    bg_initdata
.endif

; Codice che bg_load copia a BG_X ($EB20-$EBFF, il player delle voci: in partita libero, ogni
; partita della scalata lo ricarica), dopo il blocco: la fascia con celle cedute e i registri comuni.
bg_xsrc:
.org ::BG_X
; (in testa a BG_X)
.if (.not .defined(NTSC)) .or BG_ANYPOP
    bg_frcode                   ; (PAL; NTSC con le fasce a comparsa, senza è nel blocco)
.endif
; Fascia con celle cedute o la prima dopo (X = fascia + 1; latch e ingresso dopo già scritti): le
; celle della fascia (T_CM) meno quelle cedute (T_W), tutti i campi dalle tabelle (le fasce dopo
; possono saltare i valori fermi); le Y per prime, poi con il bit 0 i registri comuni di quelle
; celle, poi il resto.
bg_spec:
    lda T_W - 1,x
    sta BG_WT
    eor #$ff
    and T_CM - 1,x
    sta BG_WK
.repeat 3, j
.scope
    lda BG_WK
    and #$20 << j
    beq no
    lda T_Y + BG_MAXB * j - 1,x
    sta $d00b + 2 * j
no:
.endscope
.endrepeat
    lsr BG_WT
    bcc :+
    lda BG_WK
    jsr bg_cregs
:   lda T_010 - 1,x
    eor $d010
    and BG_WK
    eor $d010
    sta $d010
.repeat 3, j                    ; (etichette senza nome: in uno .scope il .if non vede BG_PERCOL)
    lda BG_WK
    and #$20 << j
    beq :+
    lda T_P + BG_MAXB * j - 1,x
    sta ::SPR_PTR + 5 + j
    lda T_X + BG_MAXB * j - 1,x
    sta $d00a + 2 * j
.if BG_PERCOL
    lda T_C + BG_MAXB * j - 1,x
    sta $d02c + j
.endif
:
.endrepeat
    jmp bg_epx


BG_WK:  .res 1
BG_WM:  .res 1
BG_WT:  .res 1
.if BG_ANYPOP
BG_FS:  .res 1                  ; l'ingresso della prima fascia accesa della catena in uso (bg_pfirst)
BG_FK:  .res 1                  ; e la sua riga più TV_LINES - 2, byte basso
.endif
bg_xend:
.reloc
BG_XSIZE = bg_xend - ::BG_X
.assert BG_XSIZE <= $EC00 - ::BG_X, error, "sfondi: codice di BG_X oltre $EBFF"
BG_XN = (BG_XSIZE + 63) / 64    ; pezzi da 64 byte (l'ultimo più corto)
.assert >(::BG_X + 64 * (BG_XN - 1)) = >::BG_X, error, "sfondi: pezzi di BG_X in una pagina"
bg_xpsl:
.repeat BG_XN, i
    .byte <(bg_xsrc + 64 * i)
.endrepeat
bg_xpsh:
.repeat BG_XN, i
    .byte >(bg_xsrc + 64 * i)
.endrepeat
bg_xpdl:
.repeat BG_XN, i
    .byte <(::BG_X + 64 * i)
.endrepeat
bg_xpn:                         ; (l'ultimo byte del pezzo)
.repeat BG_XN, i
    .byte (BG_XSIZE - 64 * i > 64) * 63 + (BG_XSIZE - 64 * i <= 64) * (BG_XSIZE - 64 * i - 1)
.endrepeat

; dati
bg_bt:    bg_tab "BG_BT"        ; righe degli interrupt delle fasce
    bg_geotab                   ; bg_cm: le celle di ogni fascia (bit 5-7)

.delmacro bg_tab
.delmacro bg_poptab
.delmacro bg_frcode
.delmacro bg_ysync
.delmacro bg_rma
.delmacro bg_rm
.delmacro bg_geotab
.delmacro bg_hcode
.delmacro bg_ycopy
.delmacro bg_initdata
.delmacro bg_coldata
