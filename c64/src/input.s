; Comandi: joystick (porta 2 = giocatore sinistro, porta 1 = destro), paddle (una coppia sulla
; porta 1: POTX il sinistro, POTY il destro) e tastiera.
;
; Si leggono una volta per frame, subito dopo il vblank. I paddle si misurano di continuo sulla
; porta scelta con i bit 6-7 di $DC00: la lettura della tastiera la cambia per un attimo, e il
; valore torna buono ben prima del frame successivo.

CIA1_PRA = $dc00
CIA1_PRB = $dc01
SID_POTX = $d419
SID_POTY = $d41a

JOY_UP    = $01
JOY_DOWN  = $02
JOY_LEFT  = $04
JOY_RIGHT = $08
JOY_FIRE  = $10

PADDLE_SELECT = $7f             ; bit 6-7 = %01: paddle della porta 1
POT_SPAN_MIN   = 48             ; span minimo della taratura (evita guadagno eccessivo all'avvio)
POT_HYST_FULL  = 8              ; isteresi a fascia mobile (span >= 128: ferma rumore ±8)
POT_HYST_SHORT = 10             ; isteresi più larga con span corto (< 128)
TAP_FRAMES = (10 * TV_HZ + 25) / 50 ; doppio tocco entro 200 ms = rapido, come sul MiSTer
SCROLL_FRAMES = (50 * TV_HZ + 25) / 50 ; NEXT con joystick o paddle: il bonus selezionato cambia da solo ogni secondo
; Doppio click del pulsante dei paddle in NEXT (build_input):
; - Primo click: scatto (o primo colpo BLASTER) subito, senza ritardo, e apre la finestra
;   DCLICK_WIN (15 frame: 0,30 s PAL, 0,25 s NTSC).
; - Primo click breve: se il pulsante resta premuto oltre DCLICK_HOLD (8 frame: 0,16 s PAL,
;   0,13 s NTSC; sotto P_BLASTER_GAP = 11 PAL / 13 NTSC), la finestra si chiude subito, così le
;   raffiche tenute del BLASTER non attivano mai il bonus per sbaglio al click successivo.
; - Secondo click entro DCLICK_WIN con almeno un bonus in riserva (nx_res,x != B_NONE): attiva il
;   bonus selezionato (IN_ACTIVATE) senza scatto né sparo (niente doppio scatto); lo stato $80 in
;   pbtn_t,x aspetta il rilascio del secondo click sopprimendo IN_FIRE del BLASTER finché il
;   pulsante resta giù. Con la riserva vuota il secondo click resta uno scatto/colpo normale.
; - Menu, gettone, Start, pausa e schermate di scelta leggono fire_edge direttamente (non
;   build_input): lì il pulsante resta un click semplice. Stato indipendente per i due giocatori.
DCLICK_WIN  = 15                ; finestra doppio click in frame (0,30 s PAL, 0,25 s NTSC)
DCLICK_HOLD = 8                 ; pressione massima del primo click breve (0,16 s PAL, 0,13 s NTSC)
DCLICK_MIN  = DCLICK_WIN - DCLICK_HOLD ; soglia sotto cui un pulsante ancora tenuto chiude la finestra
KNOB_V      = 6                 ; mosse speciali con i paddle: spostamento al frame (0..255) di un tratto veloce

; tasti: riga (bit azzerato in $DC00) e colonna (bit letto in $DC01)
; (riga * 8 + colonna)
KEY_RETURN = 0 * 8 + 1
KEY_CRSR_LR = 0 * 8 + 2
KEY_CRSR_UD = 0 * 8 + 7
KEY_5      = 2 * 8 + 0
KEY_F7     = 0 * 8 + 3
KEY_F1     = 0 * 8 + 4
KEY_F3     = 0 * 8 + 5
KEY_F5     = 0 * 8 + 6
KEY_1      = 7 * 8 + 0
KEY_SPACE  = 7 * 8 + 4
KEY_Q      = 7 * 8 + 6
KEY_STOP   = 7 * 8 + 7
KEY_C      = 2 * 8 + 4
KEY_F      = 2 * 8 + 5
KEY_MINUS  = 5 * 8 + 3
KEY_PERIOD = 5 * 8 + 4

.segment "BSS"
ctl_paddle: .res 1              ; 0 joystick, 1 paddle
joy:        .res 2              ; per giocatore: JOY_*, bit a 1 = premuto
joy_prev:   .res 2
.ifdef ROTATED
joy_raw:    .res 2              ; (campo girato) il joystick com'è, prima di rot_joy: i gesti delle
                                ; mosse speciali si fanno come oggi dal giocatore sinistro (sm_joy)
.endif
fire_edge:  .res 2              ; fuoco (o pulsante del paddle) appena premuto
joy_edge:   .res 2              ; direzioni e fuoco appena premuti
dir_prev:   .res 2
fast:       .res 2
tap_age:    .res 4              ; frame dall'ultima pressione: giocatore * 2 + (0 su, 1 giù)
pot_raw:    .res 2
pot:        .res 2              ; filtrato e tarato (0..255)
btn_prev:   .res 1              ; pulsanti dei paddle al frame prima
scroll_t:   .res 2              ; frame al prossimo cambio del bonus selezionato
keys:       .res 8              ; righe della tastiera, bit a 1 = premuto
keys_prev:  .res 8
keys_edge:  .res 8              ; appena premuti
keys_any:   .res 1              ; qualche tasto premuto all'ultima scansione

; Stato del filtro (mediana di 3 + isteresi a fascia mobile) e della taratura automatica dei
; paddle: 10 byte nella RAM bassa libera (NEXTBSS) e 9 in DATA (BSS è pieno sull'NTSC girato).
.segment "NEXTBSS"
pot_p1:     .res 2              ; ultimi due campioni grezzi (finestra della mediana di 3)
pot_p2:     .res 2
pot_filt:   .res 2              ; valore filtrato dopo l'isteresi a fascia mobile
pot_min:    .res 2              ; minimo e massimo delle mediane lette (si allargano soltanto)
pot_max:    .res 2
.segment "LOWBSS"
pot_warm:   .res 1              ; 3 frame di riempimento finestra dopo l'avvio o cambio dal menu
.segment "DATA"
pot_elo:    .byte 0, 0          ; origine effettiva del tratto mappato su 0..255
pot_slo:    .byte $55, $55      ; fattore Q8.8 = floor(65535 / span_eff), byte basso e alto
pot_shi:    .byte 5, 5
pot_hyst:   .byte POT_HYST_SHORT, POT_HYST_SHORT

.segment "CODE"

.segment "BOOTCODE"           ; solo all'avvio (unpack.s)
.proc input_init
    lda #$ff
    sta CIA1_PRA
    sta $dc02                   ; porta A in uscita (righe della tastiera)
    lda #0
    sta $dc03                   ; porta B in ingresso
    ldx #7
:   sta keys,x
    sta keys_prev,x
    sta keys_edge,x
    dex
    bpl :-
    sta joy
    sta joy+1
    sta joy_prev
    sta joy_prev+1
    sta dir_prev
    sta dir_prev+1
    sta fast
    sta fast+1
    sta btn_prev
    lda #$ff
    sta tap_age
    sta tap_age+1
    sta tap_age+2
    sta tap_age+3
    lda #128
    sta pot
    sta pot+1
    jmp pot_reset
.endproc
.segment "CODE"

; Azzera filtro e taratura dei paddle (all'avvio e quando nel menu si seleziona PADDLE):
; i primi 3 frame riempiono la mediana di 3 (scartano anche il transitorio di porta dopo il cambio).
; Sta in LOWCODE (6 byte) per risparmiare spazio in MAIN sull'NTSC con sfondi.
.segment "LOWCODE"
.proc pot_reset
    lda #3
    sta pot_warm
    rts
.endproc
.segment "CODE"

; A = (m_lo * m_t) >> 8, m_t = byte basso (prodotto 8x8 senza tabelle dei quadrati: funziona anche
; nelle schermate in bitmap come kpick.s e la scelta dei bonus, dove $F000-$F7FF è la bitmap).
; Preserva Y e m_lo.
.proc mul8_hi
    lda #0
    ldx #8
    lsr m_t
:   bcc :+
    clc
    adc m_lo
:   ror a
    ror m_t
    dex
    bne :--
    rts
.endproc

; Aggiorna filtro (mediana di 3 + isteresi a fascia mobile adattiva) e taratura automatica per
; entrambi i paddle (Y = 0 POTX sinistro, Y = 1 POTY destro). Chiamata da read_input solo con
; ctl_paddle != 0. Scrive il valore normalizzato 0..255 in pot,y.
.proc pot_update
    ldy #0
loop:
    ; sposta la finestra di 3 campioni: pot_p2 <- pot_p1 <- pot_raw
    lda pot_p1,y
    tax
    lda pot_p2,y
    sta v_col                   ; c = campione di 2 frame fa
    txa
    sta pot_p2,y                ; b = campione di 1 frame fa
    lda pot_raw,y
    sta pot_p1,y                ; A = a (campione attuale)
    ldx pot_warm
    cpx #2
    jcs next                    ; primi 2 frame: riempie solo la finestra
    ; mediana di (a = A, b = pot_p2,y, c = v_col)
    ldx pot_p2,y
    stx m_t
    cmp m_t
    bcc :+
    sta m_t                     ; a >= b: m_t = a, m_lo = b
    txa
:   sta m_lo                    ; m_lo = min(a, b), m_t = max(a, b)
    lda v_col
    cmp m_lo
    bcs :+
    lda m_lo
    bcc med_ok                  ; (sempre)
:   cmp m_t
    bcc med_ok
    lda m_t
med_ok:
    sta v_row                   ; v_row = mediana (picchi isolati eliminati prima di min/max)
    ldx pot_warm
    beq normal
    ; terzo frame (pot_warm == 1): inizializza min, max e stato filtrato dalla prima mediana
    sta pot_min,y
    sta pot_max,y
    sta pot_filt,y
    jsr pot_recalc
    bpl scale                   ; (sempre: pot_shi è 1..5, N = 0 all'uscita da pot_recalc)
normal:
    ; taratura automatica sulla mediana (si allargano soltanto; ricalcolo solo se cambiano)
    ldx #0
    cmp pot_min,y
    bcs :+
    sta pot_min,y
    inx
:   cmp pot_max,y
    bcc :+
    beq :+
    sta pot_max,y
    inx
:   txa
    beq :+
    jsr pot_recalc
:   ; isteresi a fascia mobile (follow-band) di semilarghezza pot_hyst,y:
    ; |med - pot_filt| <= H -> fermo; oltre -> insegue med -/+ H in modo continuo senza salti
    lda v_row
    sec
    sbc pot_filt,y
    bcc down
    cmp pot_hyst,y
    bcc scale
    beq scale
    lda v_row
    sec
    sbc pot_hyst,y
    sta pot_filt,y
    bcs scale                   ; (sempre: med > pot_filt + H >= H)
down:
    eor #$ff
    adc #1                      ; (C = 0 -> pot_filt - med)
    cmp pot_hyst,y
    bcc scale
    beq scale
    lda v_row
    clc
    adc pot_hyst,y
    sta pot_filt,y
scale:
    ; normalizza pot_filt,y in 0..255: clamp((pot_filt - eff_lo) * pot_scale >> 8, 0, 255)
    lda pot_filt,y
    sec
    sbc pot_elo,y
    bcs :+
    lda #0
    beq store                   ; (sempre)
:   sta m_lo                    ; d = pot_filt - eff_lo
    lda pot_slo,y
    sta m_t
    jsr mul8_hi                 ; A = (d * scale_lo) >> 8 (preserva Y e m_lo)
    ldx pot_shi,y               ; parte intera (1..5): aggiunge d * scale_hi con saturazione
    clc
:   adc m_lo
    bcs sat
    dex
    bne :-
    bcc store                   ; (sempre)
sat:
    lda #$ff
store:
    sta pot,y
next:
    iny
    cpy #2
    jne loop
    lda pot_warm
    beq :+
    dec pot_warm
:   rts
.endproc

; Ricalcola isteresi adattiva, origine effettiva (pot_elo) e fattore Q8.8 = floor(65535 / span_eff)
; per il paddle Y. Chiamata solo quando pot_min o pot_max cambiano. Preserva Y e v_row.
.proc pot_recalc
    lda pot_max,y
    sec
    sbc pot_min,y               ; A = raw_span (0..255)
    sta m_lo
    cmp #128
    lda #POT_HYST_FULL
    bcs :+
    lda #POT_HYST_SHORT
:   sta pot_hyst,y              ; H = 8 (span >= 128) o 10 (span < 128)
    asl a                       ; 2 * H
    sta m_t
    lda m_lo
    sec
    sbc m_t                     ; inner_span = raw_span - 2 * H (corsa raggiungibile da pot_filt)
    bcc narrow
    cmp #POT_SPAN_MIN
    bcc narrow
    sta v_col                   ; divisore = inner_span (48..239)
    lda pot_min,y
    clc
    adc pot_hyst,y              ; eff_lo = pot_min + H (dove arriva pot_filt al fine corsa basso)
    sta pot_elo,y
    bcc div                     ; (sempre: pot_min + H < pot_max <= 255)
narrow:
    ; all'avvio (span corto): finestra POT_SPAN_MIN centrata su (min + max) / 2
    lda #POT_SPAN_MIN
    sta v_col
    lda pot_min,y
    clc
    adc pot_max,y
    ror a                       ; (min + max) / 2 con riporto nel bit 7
    sec
    sbc #POT_SPAN_MIN / 2
    bcs :+
    lda #0
:   cmp #256 - POT_SPAN_MIN
    bcc :+
    lda #255 - POT_SPAN_MIN
:   sta pot_elo,y
div:
    ; Q8.8 = floor(65535 / eff_span) in m_lo:m_t (divisore in v_col, 48..239)
    lda #$ff
    sta m_lo
    sta m_t
    lda #0                      ; resto
    ldx #16
dloop:
    asl m_t
    rol m_lo
    rol a                       ; C = 9° bit di (resto * 2 + 1)
    bcs dsub
    cmp v_col
    bcc dnext
dsub:
    sbc v_col                   ; (C = 1 da bcs o da cmp >=)
    inc m_t
dnext:
    dex
    bne dloop
    lda m_t
    sta pot_slo,y
    lda m_lo
    sta pot_shi,y
    rts
.endproc

; Lettura di tutti i comandi del frame.
.proc read_input
    ; paddle: misurati durante il frame precedente
    lda SID_POTX
    sta pot_raw
    lda SID_POTY
    sta pot_raw+1
    ; joystick, senza righe della tastiera; appena premuti: (ora xor prima) and ora
    lda #$ff
    sta CIA1_PRA
    lda joy
    sta joy_prev
    lda CIA1_PRA
    eor #$ff
    and #$1f
.ifdef ROTATED
    sta joy_raw
    jsr rot_joy
.endif
    sta joy
    eor joy_prev
    and joy
    sta joy_edge
    and #JOY_FIRE
    sta fire_edge
    lda joy+1
    sta joy_prev+1
    lda CIA1_PRB
    eor #$ff
    and #$1f
.ifdef ROTATED
    sta joy_raw+1
    jsr rot_joy
.endif
    sta joy+1
    eor joy_prev+1
    and joy+1
    sta joy_edge+1
    and #JOY_FIRE
    sta fire_edge+1
    ; pulsanti dei paddle (porta 1, bit 2 e 3): valgono come fuoco; prima aggiorna filtro e taratura
    lda ctl_paddle
    beq keyboard
    jsr pot_update
    lda joy+1
    and #JOY_LEFT | JOY_RIGHT
    tax
    eor btn_prev
    stx btn_prev
    and btn_prev
    tax
    and #JOY_LEFT
    beq :+
    lda #JOY_FIRE
    sta fire_edge
:   txa
    and #JOY_RIGHT
    beq keyboard
    lda #JOY_FIRE
    sta fire_edge+1
keyboard:
    ; con un joystick mosso la tastiera darebbe tasti fantasma: niente lettura, e righe a zero
    ; (lo sono già se all'ultima scansione non c'era nessun tasto: keys_any)
    lda joy
    ora joy+1
    beq scan
    lda keys_any
    beq done
    lda #0
    sta keys_any
    ldx #7
:   sta keys_edge,x
    sta keys,x
    sta keys_prev,x
    dex
    bpl :-
    bmi done                    ; (sempre)
scan:
    ; tutte le righe insieme: nessun tasto ora né all'ultima scansione, tutto resta a zero
    lda #0
    sta CIA1_PRA
    lda CIA1_PRB
    cmp #$ff
    bne full
    lda keys_any
    beq done
full:
    lda #0
    sta keys_any
    ldx #7
:   lda row_mask,x
    sta CIA1_PRA
    lda CIA1_PRB
    eor #$ff
    sta keys,x
    eor keys_prev,x
    and keys,x
    sta keys_edge,x
    lda keys,x
    sta keys_prev,x
    ora keys_any
    sta keys_any
    dex
    bpl :-
done:
    lda #$ff
    ldx ctl_paddle
    beq :+
    lda #PADDLE_SELECT
:   sta CIA1_PRA
    ; frame dall'ultima pressione su e giù (fino a 255)
    ldx #3
:   lda tap_age,x
    cmp #$ff
    beq :+
    inc tap_age,x
:   dex
    bpl :--
    rts
.endproc

row_mask: .byte $fe, $fd, $fb, $f7, $ef, $df, $bf, $7f

.ifdef ROTATED
; Campo girato: nel conto alla rovescia e in partita (joystick, non paddle) i bit del joystick A
; diventano quelli del campo di oggi, così comandi, scatti e gesti delle mosse restano uguali: su
; (y che sale) dalla destra, giù dalla sinistra; verso l'avversario dal su del giocatore in basso
; (destra di oggi) e dal giù di quello in alto (sinistra di oggi). Cambia Y.
.proc rot_joy
    ldy ctl_paddle
    bne done
    ldy state
    cpy #ST_COUNT
    bcc done
    cpy #ST_PLAY + 1
    bcs done
    pha
    and #$0f
    tay
    pla
    and #JOY_FIRE
    ora rot_jmap,y
done:
    rts
.endproc
rot_jmap:
    .repeat 16, n
    .byte ((n & JOY_RIGHT) >> 3) | ((n & JOY_LEFT) >> 1) | ((n & JOY_UP) << 3) | ((n & JOY_DOWN) << 1)
    .endrepeat
.endif

; C = 1 se il tasto A (KEY riga, colonna) è stato appena premuto.
.proc key_pressed
    pha
    lsr a
    lsr a
    lsr a
    tax
    pla
    and #7
    tay
    lda keys_edge,x
    and col_bit,y
    cmp #1
    rts
.endproc

col_bit: .byte $01, $02, $04, $08, $10, $20, $40, $80

; C = 1 se uno dei giocatori ha appena premuto il fuoco (o il pulsante del paddle).
.proc any_fire
    lda fire_edge
    ora fire_edge+1
    cmp #1
    rts
.endproc

; Comandi del tick per la logica (in_dir, in_flags, in_offset) dai comandi del frame.
.proc build_input
    ldy #0                      ; giocatore
    lda ctl_paddle
    jeq joystick
player:
    tya
    asl a
    asl a
    tax                         ; X = giocatore * 4
    ; paddle: posizione assoluta dal valore filtrato e tarato (pot, 0..255):
    ; (pot * (corsa + 1)) / 256 copre esattamente 0..corsa con corsa = altezza del campo - racchetta
    lda #<(P_HEIGHT >> 16) + 1
    sec
    sbc pad_h+2,x
    sty v_n
    tay                         ; Y = corsa + 1
    ldx v_n
    lda pot,x                   ; A = posizione filtrata e tarata del paddle (0..255)
    jsr umul8                   ; m_t = (pot * (corsa + 1)) / 256 (0..corsa)
    ldy v_n
    tya
    asl a
    asl a
    tax
    lda m_t
    sta in_offset,x
    lda #0
    sta in_dir,x
    lda #IN_OFFSET
    sta in_flags,x
    lda m_next
    beq pad_evo
    ; NEXT con paddle: doppio click del pulsante (pbtn_t,x: 0 fermo, 1..DCLICK_WIN finestra,
    ; $80 attesa rilascio dopo doppio click). X = lato * 4, Y = lato.
    lda btn_prev
    and away,y                  ; P1: JOY_LEFT, P2: JOY_RIGHT (0 = rilasciato, != 0 = premuto)
    sta m_lo
    lda fire_edge,y
    beq pad_no_edge
    lda pbtn_t,x
    beq pad_click1              ; fermo -> primo click
    bmi pad_click1              ; (difensivo)
    lda nx_res,x
    cmp #B_NONE
    beq pad_click1              ; riserva vuota -> scatto/colpo normale
    ; doppio click valido: usa il bonus senza scatto né sparo, aspetta il rilascio
    lda #IN_OFFSET | IN_ACTIVATE
    sta in_flags,x
    lda #$80
    sta pbtn_t,x
    bne pad_done                ; (sempre)
pad_click1:
    lda #DCLICK_WIN
    sta pbtn_t,x
    lda #IN_OFFSET | IN_FORWARD
    sta in_flags,x
    bne pad_blaster             ; (sempre)
pad_no_edge:
    lda pbtn_t,x
    beq pad_blaster             ; fermo -> solo controllo BLASTER se tenuto
    bpl pad_win                 ; 1..DCLICK_WIN -> finestra aperta
    lda m_lo                    ; $80: attesa rilascio dopo il doppio click (niente BLASTER)
    bne pad_done
    sta pbtn_t,x                ; rilasciato -> fermo (A = 0)
    beq pad_done                ; (sempre)
pad_win:
    dec pbtn_t,x
    lda m_lo
    beq pad_done                ; rilasciato: finestra aperta fino a 0 (niente BLASTER)
    lda pbtn_t,x
    cmp #DCLICK_MIN + 1
    bcs pad_blaster             ; ancora <= DCLICK_HOLD frame di pressione
    lda #0                      ; tenuto > DCLICK_HOLD frame: non è un click breve, chiude finestra
    sta pbtn_t,x
pad_blaster:
    ; BLASTER: tenendo premuto il pulsante del paddle continua a sparare
    lda nx_kind,x
    cmp #K_BLASTER
    bne pad_done
    lda m_lo
    beq pad_done
    lda in_flags,x
    ora #IN_FIRE
    sta in_flags,x
    bne pad_done                ; (sempre)
pad_evo:
    lda fire_edge,y
    beq pad_done
    lda #IN_OFFSET | IN_FORWARD
    sta in_flags,x
pad_done:
    iny
    cpy #2
    jne player
    jmp next_keys
joystick:
    ldx #0                      ; X = giocatore * 4
stick:
    ; direzione: su +1, giù -1 (su vince)
    .assert JOY_UP = 1 .and JOY_DOWN = 2, error, "build_input: su e giù nei bit 0 e 1"
    lda joy,y
    lsr a
    bcs up
    lsr a
    lda #0
    bcc dir
    lda #$ff
    .byte $2c                   ; (bit: salta il lda)
up: lda #1
dir:
    sta in_dir,x
    cmp dir_prev,y
    beq keep
    sta dir_prev,y
    ; direzione nuova: rapido se è il secondo tocco ravvicinato nella stessa direzione
    cmp #0
    bne :+
    sta fast,y
    jmp keep
:   sty v_n
    tya
    asl a
    sta v_col
    lda in_dir,x
    bmi :+
    lda #0
    beq :++
:   lda #1
:   ora v_col
    tay                         ; Y = indice di tap_age
    lda #0
    ldx tap_age,y
    cpx #TAP_FRAMES + 1
    bcs :+
    lda #1
:   sta m_t
    lda #0
    sta tap_age,y
    ldy v_n
    lda m_t
    sta fast,y
    tya
    asl a
    asl a
    tax
keep:
    lda fast,y
    beq :+
    lda #IN_FAST
:   sta m_t
    ; scatto in avanti (sparo del BLASTER): joystick verso l'avversario con la racchetta a casa;
    ; per rientrare il joystick dalla parte opposta. Lo scatto della logica va e torna con lo
    ; stesso comando: qui la direzione sceglie quando mandarlo. Fuori da NEXT, dove il fuoco non ha
    ; bonus da attivare, anche il fuoco (va e torna)
    lda joy_edge,y
    beq fire                    ; niente di appena premuto (quasi sempre)
    and toward,y
    beq back
    beq32 {pad_x,x}, {pad_home,x}, forward
    jmp flags                   ; già avanti: verso l'avversario non fa niente
back:
    lda joy_edge,y
    and away,y
    beq fire
    beq32 {pad_x,x}, {pad_home,x}, flags   ; a casa: indietro non fa niente
    jmp forward
fire:
    lda m_next
    bne flags
    lda fire_edge,y
    beq flags
forward:
    lda m_t
    ora #IN_FORWARD
    sta m_t
flags:
    ; BLASTER: tenendo il joystick verso l'avversario continua a sparare
    lda m_next
    beq :+
    lda nx_kind,x
    cmp #K_BLASTER
    bne :+
    lda joy,y
    and toward,y
    beq :+
    lda m_t
    ora #IN_FIRE
    sta m_t
:   lda m_t
    sta in_flags,x
    iny
    cpy #2
    beq :+
    ldx #4
    jmp stick
:   jmp next_keys
.endproc

; direzione del joystick verso l'avversario: destra per il giocatore sinistro, sinistra per il destro;
; e quella opposta, per rientrare
toward: .byte JOY_RIGHT, JOY_LEFT
away:   .byte JOY_LEFT, JOY_RIGHT

; NEXT: con il joystick e con i paddle il bonus selezionato cambia da solo ogni secondo. Con il
; joystick il fuoco lo usa (lo scatto è verso l'avversario) e il fuoco che completa il gesto diventa
; la mossa speciale (sm_joy in supers.s). Con i paddle il bonus si attiva con il doppio click del
; pulsante (build_input), le mosse speciali con la manopola (pad_knob) e il click che le completa;
; continuano a funzionare anche i tasti da tastiera (F e C per il giocatore sinistro, punto e meno
; per il destro).
.proc next_keys
    lda m_next
    beq done
    ldy #0
player:
    tya
    asl a
    asl a
    tax
    lda ctl_paddle
    bne padg
    lda sm_on
    beq :+
    jsr sm_joy
:   lda fire_edge,y
    beq scroll
    lda in_flags,x
    ora #IN_ACTIVATE
    sta in_flags,x
    bne scroll                  ; (sempre)
padg:
    jsr pad_knob                ; paddle: gesto della manopola; il bonus si attiva con il doppio click
                                ; in build_input (senza mosse speciali la barra è vuota: niente mossa)
scroll:
    lda scroll_t,y
    sec
    sbc #1
    bcs :+
    lda in_flags,x
    ora #IN_SELECT
    sta in_flags,x
    lda #SCROLL_FRAMES - 1
:   sta scroll_t,y
    iny
    cpy #2
    bne player
    lda ctl_paddle
    beq done
paddles:
    ldx #0
:   stx v_n
    lda key_table,x
    jsr key_pressed
    ldx v_n
    bcc :+
    ldy flag_side,x
    lda in_flags,y
    ora flag_bit,x
    sta in_flags,y
:   inx
    cpx #4
    bne :--
done:
    rts
key_table: .byte KEY_F, KEY_C, KEY_PERIOD, KEY_MINUS
flag_side: .byte 0, 0, 4, 4
flag_bit:  .byte IN_SELECT, IN_ACTIVATE, IN_SELECT, IN_ACTIVATE
.endproc

; Mosse speciali con i paddle (come joystick, un solo gesto al posto delle tre direzioni): il giocatore
; Y (X = Y * 4) a ogni frame. Una manopola che gira veloce (almeno KNOB_V al frame, su 0..255) in giù
; vale giù e giù-avanti del joystick, in su vale avanti: giù poi su + click = STRAIGHT SHOT, su poi
; giù + click = RISING STRIKE, con i tempi di sm_joy (STEP_F tra i due tratti, BTN_F al click). Il
; valore del frame prima sta in sm_age + 3 (il quarto byte di ogni giocatore); oltre 127 in un frame non
; si distingue la direzione. Il resto, le età e
; il click, lo fa sm_joy dal punto sm_joy_have.
.proc pad_knob
    lda sm_age + 3,x
    sta m_lo
    lda pot,y
    sta sm_age + 3,x
    sec
    sbc m_lo                    ; spostamento rispetto al frame prima (positivo = giù)
    bmi up
    cmp #KNOB_V
    lda #1 | 2 | 8              ; in giù: giù e giù-avanti
    bcs go
none:
    lda #8
go: jmp sm_joy_have
up: cmp #256 - KNOB_V           ; in su (negativo): avanti
    lda #4 | 8
    bcc go
    bcs none                    ; (sempre)
.endproc
