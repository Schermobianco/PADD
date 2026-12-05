; Sfondo ARCADE (tipo 0) (scena a 3 celle): stelle su tre piani che scorrono a
; sinistra, le vicine gialle, come draw_arcade di rust/game/src/backdrop.rs. Codice del tema per il
; motore (src/bgeng.s), nella ROM del banco BG_BANK0 + 0; i dati vengono dal json attraverso
; tools/gen_c64_bgtheme.py (arcade2: costanti BGA_* e la macro bga_data, per TV).
;
; Ogni sprite 5, 6, 7 è una classe di velocità c (0-2): in tutte le fasce le sue stelle vanno a
; sinistra alla stessa velocità (BGA_Vc, 1/256 di pixel a frame), un pixel per passo. Le Y sono
; ferme (operandi dei gestori); X e puntatori li scrive il tema. Il tema è una funzione del tempo
; (A = frame passati, 0-8): le frazioni si accumulano, i passi interi restano in TV_PEND, e in ogni
; frame al più una classe (a turno fra quelle che ne hanno) fa tutti i suoi passi in tutte le sue
; celle: un frame saltato non lascia indietro nulla.
;
; Le tabelle del motore (T_X, T_010...) stanno sotto il KERNAL: dalla ROM si scrivono soltanto.
; Per questo ogni cella n tiene il byte basso della sua X in TV_XL + n, e per classe AR_HI ha i
; bit alti (bit K la fascia K). Un passo: X bassa meno i passi; senza prestito si scrive e basta
; (18 cicli a cella). Con il prestito (bga_sp, di rado): se il bit alto era 1 la X scende sotto
; 256 (il bit va a 0), se no la stella è uscita a sinistra (X del VIC sotto 0, dietro al bordo) e
; rientra a destra oltre 344, dove non si vede, con l'attesa del json fatta pixel (bga_rx) e
; un'immagine a caso della classe (bga_img); X, bit alto e puntatore insieme fra sei e cli.

.segment BG_SEG_ROM

TV_XL   = BG_TV2                ; (BGA_N <= 20) X delle celle, byte basso
AR_HI   = BG_TV2 + 20           ; (3) per classe i bit alti delle X, bit K la fascia K
TV_IMG  = BG_TV2 + 23           ; indice delle tabelle del rientro (0-15)
TV_PEND = BG_HIT                ; (3) passi da fare per classe (senza BG_LATCH_HIT: 4 byte del tema)
AR_ACC0 = BG_HIT + 3            ; frazioni di pixel delle classi 0-2
AR_ACC1 = BG_TX0
AR_ACC2 = BG_TX1
TV_RR   = BG_TH1                ; classe dell'ultimo spostamento
TH_X    = BG_TZ                 ; (bga_sp) la X bassa dopo i passi
TH_P    = BG_TZ + 1             ; il puntatore nuovo (0: nessuno)
TH_B    = BG_TZ + 2             ; il bit della fascia
TH_H    = BG_TZ + 3             ; T_010 della fascia

.assert BGA_N <= 20, error, "ARCADE: al più 20 stelle"
.assert BG_NB <= 8, error, "ARCADE: fasce"

; Accensione in un passo: tutte le celle dal json (bg_tinit), le X basse e i bit alti nel tema, il
; resto a 0 (al più circa 1.250 cicli: BG_ROOM_INIT righe libere prima del frame).
BG_ROOM_INIT = 28
th_init:
    jsr bg_tinit
    ldx #BGA_N - 1
:   lda bga_x0,x
    sta TV_XL,x
    dex
    bpl :-
    lda #BGA_HI0
    sta AR_HI
    lda #BGA_HI1
    sta AR_HI + 1
    lda #BGA_HI2
    sta AR_HI + 2
    lda #0
    sta TV_PEND
    sta TV_PEND + 1
    sta TV_PEND + 2
    sta AR_ACC0
    sta AR_ACC1
    sta AR_ACC2
    sta TV_IMG
    sta TV_RR
    rts

; Una volta per frame, A = frame passati (0-8): le velocità nelle frazioni (dopo frame saltati
; tutti insieme, dalla tabella), poi i passi di una classe, in tutte le sue celle.
th_tick:
    cmp #2
    bcs @many
    tax
    beq @sched
.repeat 3, c
    lda .ident(.sprintf("AR_ACC%d", c))
    clc
    adc #.ident(.sprintf("BGA_V%d", c))
    sta .ident(.sprintf("AR_ACC%d", c))
    bcc :+
    inc TV_PEND + c
:
.endrepeat
    jmp @sched
@many:
    tay
.repeat 3, c
    lda .ident(.sprintf("AR_ACC%d", c))
    clc
    adc .ident(.sprintf("bga_vl%d", c)),y
    sta .ident(.sprintf("AR_ACC%d", c))
    lda TV_PEND + c
    adc .ident(.sprintf("bga_vh%d", c)),y
    sta TV_PEND + c
.endrepeat
@sched:
    lda TV_PEND                 ; (di norma nessun passo: si esce subito)
    ora TV_PEND + 1
    ora TV_PEND + 2
    bne :+
    rts
:   ldx TV_RR                   ; a turno fra le classi con passi da fare
    ldy #3
@r: inx
    cpx #3
    bcc :+
    ldx #0
:   lda TV_PEND,x
    bne @mv
    dey
    bne @r
@mv:
    stx TV_RR
    sta BG_T2                   ; passi
    lda #0
    sta TV_PEND,x
    cpx #1
    bcs :+
    jmp bga_mv0
:   bne :+
    jmp bga_mv1
:   jmp bga_mv2

; Passi della classe c (BG_T2) in tutte le sue celle, dalla prima (BGA_Fc) all'ultima: per cella n
; la X bassa meno i passi; con il prestito bga_sp.
.macro bga_cell n
.local ok, nx
    lda TV_XL + (n)
    sbc BG_T2
    bcs ok
    ldx #(n)
    jsr bga_sp                  ; (torna con C = 1)
    bcs nx                      ; (sempre)
ok: sta TV_XL + (n)
    sta T_X + .ident(.sprintf("BGA_O%d", n))
nx:
.endmacro
.macro bga_mv c
.ident(.sprintf("bga_mv%d", c)):
    sec
.repeat .ident(.sprintf("BGA_E%d", c)) - .ident(.sprintf("BGA_F%d", c)), i
bga_n .set .ident(.sprintf("BGA_F%d", c)) + i
    bga_cell bga_n
.endrepeat
    rts
.endmacro
.repeat 3, c
    bga_mv c
.endrepeat

; La cella X (n) con il prestito, A = la sua X bassa meno i passi: sotto 256 (bit alto a 0), o
; uscita a sinistra e rientro a destra oltre 344 con un'immagine nuova. Poi T_010 della fascia,
; la X e il puntatore insieme. Torna con C = 1.
bga_sp:
    sta TH_X
    ldy bga_cc,x                ; la classe
    lda AR_HI,y
    and bga_kb,x
    beq @wrap
    lda AR_HI,y                 ; da 256 e oltre a sotto 256
    eor bga_kb,x
    sta AR_HI,y
    lda TH_X
    sta TV_XL,x
    lda #0                      ; (stessa immagine)
    beq @w                      ; (sempre)
@wrap:
    lda AR_HI,y                 ; fuori a sinistra: rientra a destra, dietro al bordo (X >= 344)
    ora bga_kb,x
    sta AR_HI,y
    lda bga_c16,y
    sta TH_P
    lda TV_IMG
    clc
    adc #7
    and #15
    sta TV_IMG
    ora TH_P
    tay
    lda bga_rx,y
    sta TV_XL,x
    lda bga_img,y
@w: sta TH_P
    lda bga_kb,x                ; T_010 della fascia: bit 5, 6, 7 = classi 0, 1, 2
    sta TH_B
.repeat 3, c
    lda AR_HI + c
    and TH_B
    cmp #1
    ror TH_H
.endrepeat
    ldy bga_ck,x
    lda TH_H
    sei
    sta T_010,y
    ldy bga_co,x
    lda TV_XL,x
    sta T_X,y
    lda TH_P
    beq :+
    sta T_P,y
:   cli
    sec
    rts

bga_c16:    .byte 0, 16, 32     ; inizio delle tabelle del rientro per classe
.repeat 3, c                    ; velocità per 0-8 frame (frazione, pixel)
.ident(.sprintf("bga_vl%d", c)):
.repeat 9, f
    .byte <(.ident(.sprintf("BGA_V%d", c)) * f)
.endrepeat
.ident(.sprintf("bga_vh%d", c)):
.repeat 9, f
    .byte >(.ident(.sprintf("BGA_V%d", c)) * f)
.endrepeat
.endrepeat

; tabelle (generate): per cella X bassa iniziale, classe, fascia, bit della fascia, indice nelle
; tabelle del motore; per classe 16 X basse del rientro e 16 puntatori
    bga_data
.assert * <= ::BG_ROM_END, error, "ARCADE: codice oltre la ROMH"
.delmacro bga_mv
.delmacro bga_cell
.delmacro bga_data
