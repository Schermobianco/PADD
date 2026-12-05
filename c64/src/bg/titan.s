; Sfondo TITAN (tipo 1) (scena a 3 celle "titan 2c"): stelle ferme sullo sprite 5,
; stelle che scorrono piano verso sinistra sul 6 e sul 7, la luna in orbita, il pianeta fermo sulle
; due fasce a contatto. Codice del tema per il motore (src/bgeng.s), nella ROM del banco
; BG_BANK0 + 1; i dati vengono dal json attraverso tools/gen_c64_bgtheme.py (titan2: costanti BGT_*
; e le macro bgt_data e bgt_mtab, per TV).
;
; Le celle ferme (stelle sul 5, pianeta) le scrivono i gestori con i loro operandi: il tema non le
; tocca. th_init mette tutte le celle con bg_tinit (i valori del json), poi lo stato.
; th_tick, in funzione del tempo (A = frame passati, 0-8):
; - stelle: due classi di velocità (BGT_NC), ognuna con un accumulatore di 1/256 di pixel; quando
;   passa il pixel tutte le stelle della classe vanno un pixel a sinistra. Uscita a sinistra
;   (registro X 0) rientrano a destra a 344 con un'immagine nuova (bgt_img, a passi di 7), e la
;   stella con la Y a caso (BGT_DYS) prende una Y da bgt_dyt;
; - la luna: la fase u (frame dall'inizio del tratto visibile, modulo BGT_MP); per u < BGT_MON la
;   cella da bgt_mx/bgt_my all'indice u / 2, con il bit alto per gli indici sotto BGT_MHN; se no
;   X = 0, dietro al bordo.
; Bit alti: per fascia T_010 = bgt_sh (celle ferme) | TV_H (stelle e luna). Il tema non legge mai
; la RAM sotto la ROM: X e bit alti delle stelle li tiene in BG_TV e BG_TV2.

.segment BG_SEG_ROM

TV_MUL  = BG_TV                 ; fase della luna u (0 .. BGT_MP - 1), byte basso
TV_MUH  = BG_TV + 1             ; e alto
TV_ACC  = BG_TV + 2             ; (2) accumulatori delle classi di velocità
TV_IMG  = BG_TV + 4             ; indice dell'immagine del prossimo rientro (0 .. BGT_NI - 1)
TV_ST   = BG_TV + 5             ; classi che fanno un passo in questo frame (bit c)
TV_X    = BG_TV + 6             ; (BGT_NS) X delle stelle, byte basso del registro
TV_H    = BG_TV2                ; (BG_NB) per fascia i bit alti di stelle e luna

.assert BGT_NS <= 10, error, "TITAN: al più 10 stelle che scorrono"
.assert BG_NB <= 8, error, "TITAN: fasce"
.assert BGT_NC <= 2, error, "TITAN: al più due velocità"
.assert BGT_MON < BGT_MP .and BGT_MP < 65536 - 8, error, "TITAN: periodo della luna"
.assert BGT_MON <= 512, error, "TITAN: tratto visibile della luna oltre le 256 celle"

BGT_MXI = T_X + BG_MAXB * BGT_MJ + BGT_MK   ; la cella della luna
BGT_MYI = T_Y + BG_MAXB * BGT_MJ + BGT_MK

; Accensione in un passo: tutte le celle dal json, lo stato delle stelle, il tempo a 0 (la luna
; all'inizio del suo giro come nel json), poi la luna al suo posto (al più circa 1.250 cicli, come
; ARCADE: BG_ROOM_INIT righe libere prima del frame).
BG_ROOM_INIT = 28
th_init:
    jsr bg_tinit
    ldx #BG_NB - 1
:   lda bgt_dh,x
    sta TV_H,x
    dex
    bpl :-
.if BGT_NS
    ldx #BGT_NS - 1
:   lda bgt_sx0,x
    sta TV_X,x
    dex
    bpl :-
.endif
    lda #0
    sta TV_ACC
    sta TV_ACC + 1
    sta TV_IMG
    lda #<BGT_MU0
    sta TV_MUL
    lda #>BGT_MU0
    sta TV_MUH
    jmp bgt_moon

; Una volta per frame, A = frame passati (0-8).
th_tick:
    sta BG_T2
.if BGT_NS
    lda #0                      ; le classi che fanno un passo (A * v <= 248: al più un pixel)
    sta TV_ST
    ldy #BGT_NC - 1
@c: tya
    beq :+
    lda #9
:   clc
    adc BG_T2
    tax
    lda bgt_mul,x
    clc
    adc TV_ACC,y
    sta TV_ACC,y
    rol TV_ST
    dey
    bpl @c
    lda TV_ST
    beq @moon
    ldx #BGT_NS - 1
@s: lda bgt_sc,x                ; (0 o 9: la classe)
    beq :+
    lda #1
:   tay
    lda TV_ST
    and bgt_cbit,y
    beq @n
    jsr bgt_step
@n: dex
    bpl @s
@moon:
.endif
    lda BG_T2                   ; la fase della luna, modulo BGT_MP
    clc
    adc TV_MUL
    sta TV_MUL
    bcc :+
    inc TV_MUH
:   sec
    sbc #<BGT_MP
    tax
    lda TV_MUH
    sbc #>BGT_MP
    bcc bgt_moon
    sta TV_MUH
    stx TV_MUL
; La cella della luna dalla fase: nel tratto visibile Y, poi X e bit alto insieme (fra sei e cli);
; fuori X = 0 (dietro al bordo).
bgt_moon:
    lda TV_MUL
    cmp #<BGT_MON
    lda TV_MUH
    sbc #>BGT_MON
    bcs @hide
    lda TV_MUH                  ; indice u / 2 (u < BGT_MON <= 512)
    lsr a
    lda TV_MUL
    ror a
    tax
    lda bgt_my,x
    sta BGT_MYI
    ldy bgt_mx,x
    lda TV_H + BGT_MK
    and #<~BGT_MBIT
    cpx #BGT_MHN
    bcs @w
    ora #BGT_MBIT
@w: sta TV_H + BGT_MK
    ora bgt_sh + BGT_MK
    sei
    sta T_010 + BGT_MK
    sty BGT_MXI
    cli
    rts
@hide:
    ldy #0
    lda TV_H + BGT_MK
    and #<~BGT_MBIT
    jmp @w

.if BGT_NS
; Un pixel a sinistra per la stella X (X resta): da 0 rientra a 344 (byte basso 88, bit alto) con
; un'immagine nuova.
bgt_step:
    ldy bgt_sk,x                ; la fascia
    lda TV_X,x
    bne @dec
    lda TV_H,y                  ; X = 0 con il bit alto: 255 senza
    and bgt_sb,x
    beq @wrap
    lda TV_H,y
    eor bgt_sb,x
    sta TV_H,y
    lda #255
    bne @set                    ; (sempre)
@dec:
    dec TV_X,x
    lda TV_X,x
    ldy bgt_si,x
    sta T_X,y                   ; (il bit alto non cambia: niente sei)
    rts
@wrap:
    lda TV_H,y
    ora bgt_sb,x
    sta TV_H,y
    lda TV_IMG                  ; immagine nuova
    clc
    adc #7
:   cmp #BGT_NI
    bcc :+
    sbc #BGT_NI
    bcs :-                      ; (sempre)
:   sta TV_IMG
    tay
    lda bgt_img,y
    ldy bgt_si,x
    sta T_P,y
.if BGT_DYS < 255
    cpx #BGT_DYS
    bne :+
    lda TV_IMG
    and #31
    tay
    lda bgt_dyt,y
    ldy bgt_si,x
    sta T_Y,y
:
.endif
    lda #344 - 256
@set:
    sta TV_X,x
    ldy bgt_sk,x
    lda TV_H,y
    ora bgt_sh,y
    pha
    lda TV_X,x
    ldy bgt_si,x
    sei                         ; X e bit alto insieme
    sta T_X,y
    ldy bgt_sk,x
    pla
    sta T_010,y
    cli
    rts
bgt_cbit:   .byte $01, $02      ; il bit della classe in TV_ST (rol dall'ultima: la classe c nel bit c)
.endif

; tabelle (generate): stelle, bit alti per fascia, moltiplicazioni, immagini, Y a caso, la luna
    bgt_data
    bgt_mtab
.assert * <= ::BG_ROM_END, error, "TITAN: codice oltre la ROMH"
.delmacro bgt_data
.delmacro bgt_mtab
