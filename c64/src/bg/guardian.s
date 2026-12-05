; Sfondo GUARDIAN (tipo 6) (scena a 3 celle): a riposo il campo vuoto (tutte le fasce
; a comparsa spente: nessun interrupt, nessun DMA); da ogni colpo di racchetta un'onda di esagoni,
; un cerchio che si allarga dal punto del colpo. Codice del tema per il motore (src/bgeng.s), nella
; ROM del banco BG_BANK0 + 6; i dati vengono dal json attraverso tools/gen_c64_bgtheme.py
; (guardian2: costanti BGG_*, le macro bgg_ttab, per TV, e bgg_tables, nel segmento delle
; immagini).
;
; Il colpo arriva da BG_HIT (BG_LATCH_HIT: bg_run lo tiene da parte con x e y della palla). Nel
; frame del colpo il tema fa il minimo: il punto, il verso, t = 1, e accende la fascia che l'onda
; raggiunge per prima (bgg_first, entro i primi 2 frame dell'onda) con le celle nascoste, perché il
; motore abbia due frame per la catena nuova. Un colpo nuovo prende il posto dell'onda di prima.
; Poi, frame per frame (t = frame dal colpo + 1, raggio bgg_r[t]), in ogni fascia raggiunta dal
; cerchio (TV_DM: la distanza della fila più vicina) tre esagoni, come l'arte:
; - per ognuna delle due file della fascia il punto del cerchio alla sua altezza (dx = radice di
;   R^2 - d^2, da tabelle);
; - per ogni lato la fila con la cella più vicina al punto (bgg_e sui 4 bit bassi di w, la x del
;   punto più 56 meno lo sfasamento della fila), poi la cella (w / 8, bgg_xl e bgg_xh per slot);
; - sul 7 il fronte (dalla parte del verso), sul 6 l'esagono dietro, sul 5 l'altro punto del
;   cerchio; immagini per età (bgg_ip, bgg_it).
; Una fascia raggiunta per la prima volta si scrive e poi si accende (BG_POPW); le altre a turno.
; Al più BGG_MAXU fasce per frame, ognuna solo se bg_room dice che c'è tempo (BGG_ROOM righe, con
; una fascia in mezzo se arriva prima). Finita l'onda (BGG_TEND) tutto spento.
; Il tema non legge mai la RAM sotto la ROM: le celle si riscrivono intere (X e bit alti fra sei e
; cli).

.segment BG_SEG_ROM

.assert BG_NB <= 4, error, "GUARDIAN: al più 4 fasce"
.assert BG_POPMASK = (1 << BG_NB) - 1, error, "GUARDIAN: tutte le fasce a comparsa"

; Accensione in un passo (th_init, circa 300 cicli): BG_ROOM_INIT righe libere.
BG_ROOM_INIT = 10
BGG_ROOM = 13                   ; righe per una fascia (al più circa 750 cicli con il resto) e il margine
BGG_MAXU = 2                    ; fasce al più per frame

TV_T     = BG_TV                ; t (frame dal colpo + 1), 0: nessuna onda
TV_HY    = BG_TV + 1            ; riga del colpo nel campo (dall'alto)
TV_DIR   = BG_TV + 2            ; verso del fronte: $00 a destra, $80 a sinistra
TV_V     = BG_TV + 3            ; (6) per slot s: x del colpo + 52 - 8 s (16 bit)
TV_WM    = BG_TV + 9            ; fasce scritte (bit K); bit 7: distanze da fare
TV_RR    = BG_TV + 10           ; turno delle fasce
TV_DM    = BG_TV + 11           ; (4) per fascia la distanza dal colpo della fila più vicina
; temporanee del tick
TV_E0M   = BG_TV + 15           ; distanza dalla cella, fila 0, a sinistra
TV_PXL   = BG_V1 + 10           ; il punto a destra: X (byte basso), bit alti ($E0), indice, Y
TV_PXH   = BG_V1 + 11
TV_PI    = BG_V1 + 12
TV_PY    = BG_V1 + 13
TV_MXL   = BG_V1 + 14           ; e quello a sinistra
TV_MXH   = BG_V1 + 15
TV_MI    = BG_TH1
TV_MY    = BG_TX0
TV_DONE  = BG_TX1               ; fasce già fatte in questo tick
TV_NU    = BG_HITX              ; quante (BG_HITX..: liberi dopo il colpo)
TV_HI    = BG_HITX + 1          ; bit alti della fascia
TV_X6    = BG_HITY              ; X della cella dietro
TH_R     = BG_TZ                ; raggio
TH_DX0   = BG_TZ + 1            ; dx delle due file ($FF: non raggiunta)
TH_DX1   = BG_TZ + 2
TH_E     = BG_TZ + 3            ; distanza dalla cella della fila 0

; Accensione: celle nascoste (X = 0, bit alti 0, Y della fascia), nessuna onda.
th_init:
    ldx #BG_NB - 1
:   lda #0
    sta T_X,x
    sta T_X + BG_MAXB,x
    sta T_X + 2 * BG_MAXB,x
    sta T_010,x
    lda bgg_yr,x
    sta T_Y,x
    sta T_Y + BG_MAXB,x
    sta T_Y + 2 * BG_MAXB,x
    lda #96
    sta T_P,x
    sta T_P + BG_MAXB,x
    sta T_P + 2 * BG_MAXB,x
    dex
    bpl :-
    lda #0
    sta TV_T
    sta TV_WM
    sta TV_RR
    rts

; Una volta per frame, A = frame passati (0-8).
th_tick:
    sta BG_T2
    lda BG_HIT
    beq :+
    jmp bgg_hit
:   lda TV_T
    bne :+
    rts                         ; (a riposo)
:   clc
    adc BG_T2
    cmp #BGG_TEND
    bcc :+
    lda #0                      ; onda finita: tutto spento
    sta TV_T
    sta TV_WM
    sta BG_POPW
    rts
:   sta TV_T
    tax
    lda bgg_r,x
    sta TH_R
    bit TV_WM
    bpl :+
    jsr bgg_dist
    ldx TV_T
:   cpx #BGG_VIS
    bcs :+
    rts                         ; (l'onda non si vede ancora)
:   lda #0
    sta TV_DONE
    sta TV_NU
    lda TV_WM
    cmp #BG_POPMASK
    beq @p2s                    ; (tutte già scritte)
    ldx #BG_NB - 1              ; prima le fasce raggiunte da scrivere
@p1:
    lda TV_WM
    and bgg_kbit,x
    bne @p1n
    lda TH_R
    cmp TV_DM,x
    bcc @p1n
    jsr bgg_upd
    bcs @rts
@p1n:
    dex
    bpl @p1
@p2s:
    ldx TV_RR                   ; poi le altre a turno
    lda #BG_NB
@p2:
    pha
    dex
    bpl :+
    ldx #BG_NB - 1
:   lda TV_WM
    and bgg_kbit,x
    beq @p2n
    lda TV_DONE
    and bgg_kbit,x
    bne @p2n
    jsr bgg_upd
    bcs @out
    stx TV_RR
@p2n:
    pla
    sec
    sbc #1
    bne @p2
@rts:
    rts
@out:
    pla
    rts

; Il colpo (BG_HIT): punto, verso, slot, t = 1; la prima fascia accesa con le celle nascoste.
bgg_hit:
    lda #0
    sta BG_HIT
    lda #200                    ; riga dall'alto (la y del core va verso l'alto)
    sec
    sbc BG_HITY
    bcs :+
    lda #0
:   sta TV_HY
.repeat 3, s
    lda BG_HITX
    clc
    adc #52 - 8 * s
    sta TV_V + 2 * s
    lda BG_HITX + 1
    adc #0
    sta TV_V + 2 * s + 1
.endrepeat
    ldx #$80
    lda BG_HITX + 1             ; a sinistra della metà del campo: il fronte va a destra
    bne :+
    lda BG_HITX
    cmp #160
    bcs :+
    ldx #$00
:   stx TV_DIR
    lda #1
    sta TV_T
    lda #$80                    ; (le distanze al tick dopo)
    sta TV_WM
    lda TV_HY
    lsr a
    tax
    lda bgg_first,x
    bmi @none
    tax
    lda #0
    sei
    sta T_010,x
    sta T_X,x
    sta T_X + BG_MAXB,x
    sta T_X + 2 * BG_MAXB,x
    cli
    lda bgg_kbit,x
    sta BG_POPW
    rts
@none:
    lda #0
    sta BG_POPW
    rts

; Per fascia la distanza della fila più vicina dal colpo (TV_DM), una volta per onda.
bgg_dist:
    ldx #BG_NB - 1
@k: lda TV_HY
    sec
    sbc bgg_yc,x
    bcs :+
    eor #$ff
    adc #1
:   sta BG_T2
    lda TV_HY
    sec
    sbc bgg_yc + 4,x
    bcs :+
    eor #$ff
    adc #1
:   cmp BG_T2
    bcc :+
    lda BG_T2
:   sta TV_DM,x
    dex
    bpl @k
    lda TV_WM
    and #$7f
    sta TV_WM
    rts

; Una fascia (X), se c'è il tempo (C = 1 se no): le sue celle, poi scritta e accesa. X resta.
bgg_upd:
    lda TV_NU
    cmp #BGG_MAXU
    bcs @rts
    lda #BGG_ROOM
    jsr bg_room
    bcs @rts
    inc TV_NU
    txa
    pha
    jsr @go
    pla
    tax
    lda bgg_kbit,x
    ora TV_DONE
    sta TV_DONE
    lda bgg_kbit,x
    ora TV_WM
    sta TV_WM
    lda bgg_kbit,x
    ora BG_POPW
    sta BG_POPW
    clc
@rts:
    rts
@go:
    lda bgg_bh,x                ; (rts nel codice della fascia)
    pha
    lda bgg_bl,x
    pha
    rts

; Le tre celle della fascia K al raggio TH_R: le due file, per ogni lato la fila e la cella, poi
; bgg_put.
.macro bgg_band K
.scope
YC0 = .ident(.sprintf("BGG_YC%d0", K))
YC1 = .ident(.sprintf("BGG_YC%d1", K))
S0  = .ident(.sprintf("BGG_S%d0", K))
S1  = .ident(.sprintf("BGG_S%d1", K))
Y0  = .ident(.sprintf("BGG_Y%d0", K))
Y1  = .ident(.sprintf("BGG_Y%d1", K))
VL0 = TV_V + 2 * S0
VL1 = TV_V + 2 * S1
    lda TV_HY                   ; fila 0: dx, o $FF se il cerchio non ci arriva
    sec
    sbc #YC0
    bcs :+
    eor #$ff
    adc #1
:   cmp TH_R
    bcc :+
    beq :+
    lda #$ff
    bne :++
:   jsr bgg_sqrt
:   sta TH_DX0
    lda TV_HY                   ; fila 1
    sec
    sbc #YC1
    bcs :+
    eor #$ff
    adc #1
:   cmp TH_R
    bcc :+
    beq :+
    lda #$ff
    bne :++
:   jsr bgg_sqrt
:   sta TH_DX1
    lda #$ff                    ; fila 0: distanze dalla cella a destra e a sinistra
    sta TH_E
    sta TV_E0M
    lda TH_DX0
    cmp #$ff
    beq r1
    clc
    adc VL0
    and #15
    tax
    lda bgg_e,x
    sta TH_E
    lda VL0
    sec
    sbc TH_DX0
    and #15
    tax
    lda bgg_e,x
    sta TV_E0M
r1: lda TH_DX1                  ; fila 1: a pari distanza la fila 0
    cmp #$ff
    beq p0
    clc
    adc VL1
    and #15
    tax
    lda bgg_e,x
    cmp TH_E
    bcs p0
    lda #Y1                     ; a destra la fila 1
    sta TV_PY
    lda TH_DX1
    ldy #2 * S1
    jsr bgg_op
    jmp m
p0: lda #Y0                     ; a destra la fila 0
    sta TV_PY
    lda TH_DX0
    ldy #2 * S0
    jsr bgg_op
m:  lda TH_DX1
    cmp #$ff
    beq m0
    lda VL1
    sec
    sbc TH_DX1
    and #15
    tax
    lda bgg_e,x
    cmp TV_E0M
    bcs m0
    lda #Y1                     ; a sinistra la fila 1
    sta TV_MY
    lda TH_DX1
    ldy #2 * S1
    jsr bgg_om
    ldx #K
    jmp bgg_put
m0: lda #Y0                     ; a sinistra la fila 0
    sta TV_MY
    lda TH_DX0
    ldy #2 * S0
    jsr bgg_om
    ldx #K
    jmp bgg_put
.endscope
.endmacro

.repeat BG_NB, k
.ident(.sprintf("bgg_b%d", k)):
    bgg_band k
.endrepeat
bgg_bl:
.repeat BG_NB, k
    .byte <(.ident(.sprintf("bgg_b%d", k)) - 1)
.endrepeat
bgg_bh:
.repeat BG_NB, k
    .byte >(.ident(.sprintf("bgg_b%d", k)) - 1)
.endrepeat

; Il punto a destra (A = dx, Y = 2 s): w = V + dx, la cella in TV_PXL, TV_PXH, TV_PI.
bgg_op:
    clc
    adc TV_V,y
    sta BG_T2
    lda TV_V + 1,y
    adc #0
    jsr bgg_o
    sta TV_PXL
    stx TV_PXH
    sty TV_PI
    rts
; Il punto a sinistra: w = V - dx, in TV_MXL, TV_MXH, TV_MI.
bgg_om:
    eor #$ff                    ; V + (~dx) + 1
    sec
    adc TV_V,y
    sta BG_T2
    lda TV_V + 1,y
    adc #$ff
    jsr bgg_o
    sta TV_MXL
    stx TV_MXH
    sty TV_MI
    rts
; La cella di w (A byte alto, BG_T2 basso; Y = 2 s): A la X (byte basso), X i bit alti ($E0 o 0),
; Y l'indice nelle X (64 s + w / 8); fuori da 0-511 A = X = 0 e Y = $FF.
bgg_o:
    cmp #2
    bcs @hid
    lsr a
    lda BG_T2
    ror a
    lsr a
    lsr a
    ora bgg_sb2,y
    tay
    ldx bgg_xh,y
    lda bgg_xl,y
    rts
@hid:
    lda #0
    tax
    ldy #$ff
    rts

; Le celle della fascia X dai due punti: il fronte dalla parte del verso (7), l'esagono dietro (6,
; due passi da 8 pixel verso il centro, nello stesso slot), l'altro punto (5); poi X e bit alti
; insieme.
bgg_put:
    ldy TV_T
    lda bgg_ip,y
    sta T_P + 2 * BG_MAXB,x
    sta T_P,x
    bit TV_DIR
    bmi @l
    lda TV_PY                   ; fronte a destra
    sta T_Y + 2 * BG_MAXB,x
    sta T_Y + BG_MAXB,x
    lda TV_MY
    sta T_Y,x
    lda TV_PXH
    and #$80
    sta TV_HI
    lda TV_MXH
    and #$20
    ora TV_HI
    sta TV_HI
    lda #0
    sta TV_X6
    lda bgg_it,y
    beq @w
    ldy TV_PI
    cpy #$ff
    beq @w                      ; (fuori)
    sta T_P + BG_MAXB,x
    tya
    and #$c0
    sta BG_T2
    tya
    sec
    sbc #2
    and #63
    ora BG_T2
    tay
    jsr @t
    lda TV_PXL
    ldy TV_MXL
    jmp @x
@l: lda TV_MY                   ; fronte a sinistra
    sta T_Y + 2 * BG_MAXB,x
    sta T_Y + BG_MAXB,x
    lda TV_PY
    sta T_Y,x
    lda TV_MXH
    and #$80
    sta TV_HI
    lda TV_PXH
    and #$20
    ora TV_HI
    sta TV_HI
    lda #0
    sta TV_X6
    lda bgg_it,y
    beq @wl
    ldy TV_MI
    cpy #$ff
    beq @wl
    sta T_P + BG_MAXB,x
    tya
    and #$c0
    sta BG_T2
    tya
    clc
    adc #2
    and #63
    ora BG_T2
    tay
    jsr @t
@wl:
    lda TV_MXL
    ldy TV_PXL
    jmp @x
@w: lda TV_PXL
    ldy TV_MXL
@x: sei                         ; (A la X del 7, Y quella del 5)
    sta T_X + 2 * BG_MAXB,x
    tya
    sta T_X,x
    lda TV_X6
    sta T_X + BG_MAXB,x
    lda TV_HI
    sta T_010,x
    cli
    rts
@t: lda bgg_xh,y                ; la cella dietro (Y l'indice)
    and #$40
    ora TV_HI
    sta TV_HI
    lda bgg_xl,y
    sta TV_X6
    rts

; La radice di R^2 - d^2 (A = d <= R): da bgg_s0 (esatta sotto 256), bgg_s1, bgg_s2, bgg_s3 (a
; gruppi di 4, 64, 256).
bgg_sqrt:
    tax
    ldy TV_T
    lda bgg_r2l,y
    sec
    sbc bgg_sql,x
    sta BG_T2
    lda bgg_r2h,y
    sbc bgg_sqh,x
    bne @b1
    ldx BG_T2
    lda bgg_s0,x
    rts
@b1:
    cmp #4
    bcs @b2
    lsr a
    ror BG_T2
    lsr a
    ror BG_T2
    ldx BG_T2
    lda bgg_s1 - 64,x
    rts
@b2:
    cmp #64
    bcs @b3
    asl BG_T2
    rol a
    asl BG_T2
    rol a
    tax
    lda bgg_s2 - 16,x
    rts
@b3:
    tax
    lda bgg_s3 - 64,x
    rts

; tabelle per TV (generate): raggi, immagini, prima fascia, file
    bgg_ttab
.assert * <= ::BG_ROM_END, error, "GUARDIAN: codice oltre la ROMH"

; tabelle fisse (generate) dopo le immagini: quadrati, radici, X delle celle
.segment BG_SEG_IMG
    .res BG_IMGUSED * 64
    bgg_tables
.assert * <= ::BG_BLKSRC, error, "GUARDIAN: tabelle oltre le immagini"
.segment BG_SEG_ROM
.delmacro bgg_ttab
.delmacro bgg_tables
.delmacro bgg_band
