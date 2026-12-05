; Sfondo BLASTER (tipo 4) (scena a 3 celle): una flotta di navi con scafo grigio scuro e ponte
; grigio chiaro viste di tre quarti dall'alto che va piano a sinistra, una per fascia (la vicina di
; 3 pezzi con poppa/motore verde, le lontane di 2 con la luce rosso chiaro sulla punta che
; lampeggia), con il motore sempre acceso che pulsa piano; stelle ferme.
; Codice del tema per il motore (src/bgeng.s), nella ROM del banco BG_BANK0 + 4; i dati vengono dal
; json attraverso tools/gen_c64_bgtheme.py (blaster2: costanti BGB_*, la macro bgb_data, per TV).
;
; Le celle ferme (le stelle) le scrivono i gestori con i loro operandi: il tema non le tocca. Nave s
; (0 .. BGB_NS - 1) nella fascia BGB_K<s>, pezzi p = 0 (prua) .. BGB_N<s> - 1 (poppa, con la scia
; che pulsa); la luce (se c'è) segue la prua. Stato: q a 9 bit, il registro X della poppa (byte basso
; in TV_QL, bit 8 in TV_QH); il pezzo p sta a q - 24 * (N - 1 - p), 0 (dietro al bordo sinistro) se
; è negativo. Da BGB_QT<s> in su la nave è fuori dallo schermo a destra (la pausa prima di rientrare,
; in pixel: lì non si scrive niente); a 0 riparte da QT più una pausa a caso, con una Y a caso.
;
; th_tick, in funzione del tempo (A = frame passati, 0-8): i frame si fanno al più due per volta (gli
; altri restano in TV_PEND, al più BGB_PMAX). Per frame il contatore C1 (giro di BGB_L frame) dà la
; lista degli eventi (bgb_aix, bgb_aev): l'immagine nuova della poppa (una scrittura in T_P), il
; passo di una nave (q - 1 e le X di tutti i suoi pezzi), il bordo del lampeggio della luce (con
; BGB_C2 dal suo contatore C2, bgb_bedge). Le X e i bit alti in T_010 di una nave si scrivono insieme,
; fra sei e cli (bgb_rc<s>): i pezzi non si vedono mai sfasati. Il tema non legge mai la RAM sotto
; la ROM: T_010 si rifà dallo stato.

.segment BG_SEG_ROM

TV_QL   = BG_TV2                ; (3) q, byte basso
TV_QH   = BG_TV2 + 3            ; (3) q, bit 8 (0 o 1)
TV_C1   = BG_TV2 + 6            ; frame del giro degli eventi (0 .. BGB_L - 1)
TV_C2   = BG_TV2 + 7            ; frame del giro del lampeggio (con BGB_C2)
TV_LON  = BG_TV2 + 8            ; bit s: la luce della nave s accesa
TV_RND  = BG_TV2 + 9            ; LFSR del tema (mai 0)
TV_PEND = BG_TH1                ; frame ancora da fare
TZ_B    = BG_TZ                 ; nel ricalcolo: bit alti per T_010
TZ_X    = BG_TZ + 1             ; (3) nel ricalcolo: X bassa dei pezzi
BGB_PMAX = 12

.assert BGB_NS >= 1 .and BGB_NS <= 3, error, "BLASTER: da 1 a 3 navi"
.assert TV_RND <= BG_TV + 15, error, "BLASTER: variabili oltre BG_TV"

; Accensione in due passi (il motore ne fa uno per frame, ognuno con BG_ROOM_INIT righe libere):
; th_init tutte le celle dal json (bg_tinit) e lo stato delle navi (circa 1.000 cicli), th_init2 le
; X delle navi (la luce secondo il lampeggio; circa 300 cicli, C = 1: finito).
BG_ROOM_INIT = 26
th_init:
    jsr bg_tinit
.repeat BGB_NS, s
    lda #<.ident(.sprintf("BGB_Q0%d", s))
    sta TV_QL + s
    lda #>.ident(.sprintf("BGB_Q0%d", s))
    sta TV_QH + s
    lda #.ident(.sprintf("BGB_SP%d", s))
    sta T_P + .ident(.sprintf("BGB_SX%d", s))
.endrepeat
    lda #0
.repeat BGB_NS, s
    ora #.ident(.sprintf("BGB_LON%d", s)) << s
.endrepeat
    sta TV_LON
    lda #0
    sta TV_C1
    sta TV_C2
    sta TV_PEND
    lda #$5a
    sta TV_RND
    rts
th_init2:
.repeat BGB_NS, s
    jsr .ident(.sprintf("bgb_rc%d", s))
.endrepeat
    sec
    rts

; Una volta per frame, A = frame passati (0-8).
th_tick:
    clc
    adc TV_PEND
    beq bgb_rts
    cmp #3
    bcs bgb_many
    ldx #0
    stx TV_PEND
bgb_go:
    sta BG_T2                   ; frame da fare adesso (1 o 2)
bgb_fr:
    ldx TV_C1
    inx
    cpx #BGB_L
    bcc :+
    ldx #0
:   stx TV_C1
    ldy bgb_aix,x
bgb_ev:
    lda bgb_aev,y
    bmi bgb_sp
    tax                         ; immagine della poppa: indice in T_P, poi il blocco
    lda bgb_aev + 1,y
    sta T_P,x
    iny
    iny
    bne bgb_ev                  ; (sempre)
bgb_sp:
    cmp #$ff
    beq bgb_fe
    tax
    tya                         ; (l'indice sulla pila: il ricalcolo usa tutto BG_TZ)
    pha
    txa
    cmp #$c0
    and #$3f
    tax
    bcs :+
    jsr bgb_step                ; $80 | s: un passo della nave s
    jmp bgb_nx
:   jsr bgb_blink               ; $c0 | s: bordo del lampeggio della luce della nave s
bgb_nx:
    pla
    tay
    iny
    bne bgb_ev                  ; (sempre)
bgb_fe:
.if BGB_C2
    ldx TV_C2
    inx
    cpx #BGB_P2
    bcc :+
    ldx #0
:   stx TV_C2
    lda bgb_bedge,x             ; nave + 1 (0: nessun bordo)
    beq :+
    tax
    dex
    jsr bgb_blink
:
.endif
    dec BG_T2
    bne bgb_fr
bgb_rts:
    rts
bgb_many:                       ; più di due frame: due adesso, gli altri dopo (al più BGB_PMAX)
    cmp #BGB_PMAX + 1
    bcc :+
    lda #BGB_PMAX
:   sec
    sbc #2
    sta TV_PEND
    lda #2
    bne bgb_go                  ; (sempre)

; Bordo del lampeggio della nave X: la luce cambia, le X della nave se è sullo schermo.
bgb_blink:
    lda TV_LON
    eor bgb_bit,x
    sta TV_LON
    jmp bgb_vis

; Passo della nave X: q - 1; a 0 un giro nuovo.
bgb_step:
    lda TV_QL,x
    bne :+
    lda TV_QH,x
    beq bgb_wrap
    lda #0
    sta TV_QH,x
:   dec TV_QL,x
; Le X della nave X, se è sullo schermo (q < QT).
bgb_vis:
    lda TV_QH,x
    beq :+
    lda TV_QL,x
    cmp bgb_qt,x
    bcs bgb_rts
:   lda bgb_rch,x
    pha
    lda bgb_rcl,x
    pha
    rts
; Giro nuovo: q = QT + una pausa a caso (pixel), una Y a caso; i pezzi dietro al bordo destro.
bgb_wrap:
    lda TV_RND
    lsr a
    bcc :+
    eor #$b8
:   sta TV_RND
    eor TV_C1
    pha
    and #15
    ora bgb_x16,x
    tay
    lda bgb_dl,y
    clc
    adc bgb_qt,x                ; (QT + pausa <= 511: niente riporto)
    sta TV_QL,x
    lda #1
    sta TV_QH,x
    pla
    lsr a
    lsr a
    lsr a
    lsr a
    ora bgb_x16,x
    tay
    lda bgb_dyt,y               ; la Y nuova
    pha
    lda bgb_wh,x
    pha
    lda bgb_wl,x
    pha
    rts                         ; (bgb_w<s>, con la Y sulla pila)

; Per nave s: bgb_rc<s> (le X di tutti i pezzi e della luce da q, fra sei e cli) e bgb_w<s> (il
; rientro: Y nuova, i pezzi a 344, la luce a 0).
.macro bgb_ship s
.local loff
N   .set .ident(.sprintf("BGB_N%d", s))
K   .set .ident(.sprintf("BGB_K%d", s))
LX  .set .ident(.sprintf("BGB_LX%d", s))
.ident(.sprintf("bgb_rc%d", s)):
    lda #.ident(.sprintf("BGB_FIX%d", s))
    sta TZ_B
.repeat N, p
    lda TV_QL + s
.if p < N - 1
    sec
    sbc #24 * (N - 1 - p)
.endif
    sta TZ_X + p
    lda TV_QH + s
.if p < N - 1
    sbc #0
    bpl :+
    lda #0                      ; dietro al bordo sinistro
    sta TZ_X + p
    beq :++                     ; (sempre)
:
.endif
    beq :+
    lda TZ_B
    ora #.ident(.sprintf("BGB_PB%d_%d", s, p))
    sta TZ_B
:
.endrepeat
.if LX >= 0
    ldy #0                      ; la luce: sulla prua se è accesa
    lda TV_LON
    and #1 << s
    beq loff
    ldy TZ_X
    lda TZ_B
    and #.ident(.sprintf("BGB_PB%d_0", s))
    beq loff
    lda TZ_B
    ora #.ident(.sprintf("BGB_LB%d", s))
    sta TZ_B
loff:
.endif
    sei
.repeat N, p
    lda TZ_X + p
    sta T_X + .ident(.sprintf("BGB_PX%d_%d", s, p))
.endrepeat
.if LX >= 0
    sty T_X + LX
.endif
    lda TZ_B
    sta T_010 + K
    cli
    rts
.ident(.sprintf("bgb_w%d", s)):
    pla                         ; la Y nuova per tutte le celle della nave
.repeat .ident(.sprintf("BGB_NY%d", s)), i
    sta T_Y + .ident(.sprintf("BGB_YI%d_%d", s, i))
.endrepeat
    lda #344 - 256
    sei
.repeat N, p
    sta T_X + .ident(.sprintf("BGB_PX%d_%d", s, p))
.endrepeat
.if LX >= 0
    lda #0
    sta T_X + LX
.endif
    lda #.ident(.sprintf("BGB_FIX%d", s))
.repeat N, p
    ora #.ident(.sprintf("BGB_PB%d_%d", s, p))
.endrepeat
    sta T_010 + K
    cli
    rts
.endmacro

.repeat BGB_NS, s
    bgb_ship s
.endrepeat

bgb_bit:
    .byte 1, 2, 4
bgb_x16:
    .byte 0, 16, 32
bgb_qt:
.repeat BGB_NS, s
    .byte <.ident(.sprintf("BGB_QT%d", s))
.endrepeat
bgb_rcl:
.repeat BGB_NS, s
    .byte <(.ident(.sprintf("bgb_rc%d", s)) - 1)
.endrepeat
bgb_rch:
.repeat BGB_NS, s
    .byte >(.ident(.sprintf("bgb_rc%d", s)) - 1)
.endrepeat
bgb_wl:
.repeat BGB_NS, s
    .byte <(.ident(.sprintf("bgb_w%d", s)) - 1)
.endrepeat
bgb_wh:
.repeat BGB_NS, s
    .byte >(.ident(.sprintf("bgb_w%d", s)) - 1)
.endrepeat
    bgb_data
.assert * <= ::BG_ROM_END, error, "BLASTER: codice oltre la ROMH"
.delmacro bgb_data
.delmacro bgb_ship
