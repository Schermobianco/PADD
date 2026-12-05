; Sfondo RUSH (tipo 5) (scena a 3 celle): scie dell'iperspazio che partono da un punto
; lontano al centro e corrono verso i bordi accelerando lungo il loro raggio, come draw_rush di
; rust/game/src/backdrop.rs. Codice del tema per il motore (src/bgeng.s), nella ROM del banco
; BG_BANK0 + 5; i dati vengono dal json attraverso tools/gen_c64_bgtheme.py (rush2: costanti BGR_*
; e la macro bgr_tables, per TV).
;
; Il tema è una funzione del tempo t (frame a 50 Hz, 8 bit in TV_T; sul NTSC avanza di 5/6 a
; frame). Ogni scia (una cella: fascia K, sprite j; X, Y e puntatore dal tema) tiene l'inizio del
; suo giro L in TV_L + i: t' = t - L è il frame della sua corsa, già calcolata dal json (T frame
; dalla rinascita all'uscita): la distanza dal centro in una tabella a metà risoluzione (bgr_d*,
; indice u = t' >> 1), X del VIC 172 + d a destra o 172 - d a sinistra, dy da un'altra tabella,
; l'immagine da due soglie su u (a destra le stesse più BGR_OR). Il lato è il bit 0 di L (a caso a
; ogni giro, come il "flip" del json). Finita la corsa (t' >= T) la scia si nasconde (X = 0, bit
; alto 0: dietro al bordo sinistro) e il giro dopo comincia T + s frame dopo il suo inizio, con
; l'attesa s a caso (bgr_jit, l'attesa del json); finché non comincia t' è "negativo" (da 224 in
; su) e la scia resta nascosta.
;
; Le scie sono troppe per tutte in un frame: se ne aggiornano BGR_PF a frame, a turno (dalla
; BG_TH1); ognuna mostra la sua posizione del momento, un frame saltato non lascia indietro nulla.
; Bit alti: per fascia TV_SH tiene T_010 (le tabelle del motore dalla ROM non si leggono); X, bit
; alto e puntatore insieme fra sei e cli, la Y dopo.

.segment BG_SEG_ROM

TV_L    = BG_TV2                ; (BGR_N <= 18) inizio del giro di ogni scia
TV_SH   = BG_TV2 + 18           ; (BG_NB <= 6) T_010 delle fasce
TV_T    = BG_HIT                ; t (senza BG_LATCH_HIT: 4 byte del tema)
TV_FR   = BG_HIT + 1            ; (NTSC) frazione di frame
TV_R    = BG_HIT + 2            ; indice delle attese (bgr_jit)
TZ_T    = BG_TZ                 ; t (copia in pagina zero)
TZ_U    = BG_TZ + 1             ; scie ancora da aggiornare in questo frame

.assert BGR_N <= 18 .and BG_NB <= 6, error, "RUSH: al più 18 scie in 6 fasce"

; Accensione a passi (il motore ne fa uno per frame, ognuno con BG_ROOM_INIT righe libere): in
; th_init tutte le celle dal json, gli inizi dei giri (ogni scia a metà di una corsa, dal lato del
; json), il tempo a 0; poi th_init2 una volta per frame, BGR_IPF scie alla volta dalla BG_TH1,
; finché non sono fatte tutte (C = 1).
BGR_IPF = 6
BG_ROOM_INIT = 26               ; righe di un passo: th_init al più circa 1.000 cicli, th_init2 700
th_init:
    jsr bg_tinit
.repeat BGR_N, i
    lda #.ident(.sprintf("BGR_L0%d", i))
    sta TV_L + i
.endrepeat
    lda #0
    ldx #BG_NB - 1
:   sta TV_SH,x
    dex
    bpl :-
    sta TV_T
    sta TV_FR
    sta TV_R
    sta BG_TH1
    rts
th_init2:
    lda TV_T                    ; (t = 0)
    sta TZ_T
    lda #BGR_N                  ; le scie che restano, al più BGR_IPF
    sec
    sbc BG_TH1
    cmp #BGR_IPF
    bcc :+
    lda #BGR_IPF
:   sta TZ_U
    jsr bgr_go
    clc
    lda BG_TH1                  ; finite quando il turno torna alla prima (C = 1)
    bne :+
    sec
:   rts

; Una volta per frame, A = frame passati (0-8): il tempo, poi BGR_PF scie dalla BG_TH1.
th_tick:
.ifdef NTSC
    tay
    lda TV_FR
    clc
    adc bgr_nfr,y
    sta TV_FR
    lda bgr_nin,y
    adc TV_T
.else
    clc
    adc TV_T
.endif
    sta TV_T
    sta TZ_T
    lda #BGR_PF
    sta TZ_U
bgr_go:                         ; le TZ_U scie dalla BG_TH1 (i blocchi finiscono a bgr_save)
    ldy BG_TH1
    lda bgr_bhi,y
    pha
    lda bgr_blo,y
    pha
    rts
; fine del turno: Y = la prossima scia
bgr_save:
    sty BG_TH1
    rts

.ifdef NTSC
bgr_nfr:                        ; 5/6 di frame per frame del NTSC: frazione e frame interi
.repeat 9, f
    .byte <(f * 1280 / 6)
.endrepeat
bgr_nin:
.repeat 9, f
    .byte >(f * 1280 / 6)
.endrepeat
.endif

; Immagine da u (Y) in A: a0 fino alla soglia ca, poi a1, dalla soglia cb a2 (255: nessuna).
.macro bgr_img ca, cb, a0, a1, a2
.local done
    lda #<(a0)
.if ca < 255
    cpy #ca
    bcc done
    lda #<(a1)
.if cb < 255
    cpy #cb
    bcc done
    lda #<(a2)
.endif
.endif
done:
.endmacro

; La scia i (blocco i della catena). In attesa del giro (t' "negativo") non scrive niente: la X
; è già 0 dalla fine della corsa (o la scia è a metà corsa dall'accensione).
.macro bgr_blk i
.local vis, hid, lft, wr, nxt, K, J, T, BIT, O, TAB, DYT, CA, CB, I0, I1, I2, OR
K   = .ident(.sprintf("BGR_K%d", i))
J   = .ident(.sprintf("BGR_J%d", i))
T   = .ident(.sprintf("BGR_T%d", i))
BIT = $20 << J
O   = BG_MAXB * J + K
TAB = .ident(.sprintf("bgr_d%d", .ident(.sprintf("BGR_TAB%d", i))))
DYT = .ident(.sprintf("bgr_y%d", .ident(.sprintf("BGR_DYT%d", i))))
CA  = .ident(.sprintf("BGR_CA%d", i))
CB  = .ident(.sprintf("BGR_CB%d", i))
I0  = .ident(.sprintf("BGR_I0%d", i))
I1  = .ident(.sprintf("BGR_I1%d", i))
I2  = .ident(.sprintf("BGR_I2%d", i))
OR  = .ident(.sprintf("BGR_OR%d", i))
.ident(.sprintf("bgr_b%d", i)):
    lda TZ_T                    ; t' = t - L
    sec
    sbc TV_L + i
    cmp #T
    bcc vis
    cmp #256 - 32               ; prima dell'inizio del giro (t' "negativo"): già nascosta
    bcs nxt
    inc TV_R                    ; corsa finita: il giro dopo, T + s frame dopo questo
    lda TV_R
    and #63
    tay
    lda bgr_jit,y
    clc
    adc #T
    adc TV_L + i
    sta TV_L + i
hid:                            ; nascosta: X = 0, bit alto 0 (dietro al bordo sinistro)
    lda TV_SH + K
    and #<~BIT
    sta TV_SH + K
    ldx #0
    sei
    sta T_010 + K
    stx T_X + O
    cli
    jmp nxt
vis:                            ; u = t' >> 1 per le tabelle
    lsr a
    tay
    lda TV_L + i                ; il lato: bit 0 di L
    lsr a
    bcc lft
    lda TAB,y                   ; a destra (C = 1): X = 172 + d, il bit alto dal riporto
    adc #171
    tax
    lda TV_SH + K
    and #<~BIT
    bcc :+
    ora #BIT
:   sta TV_SH + K
    bgr_img CA, CB, I0 + OR, I1 + OR, I2 + OR
    jmp wr
lft:
    lda #173                    ; a sinistra (C = 0): X = 172 - d, bit alto 0
    sbc TAB,y
    tax
    lda TV_SH + K
    and #<~BIT
    sta TV_SH + K
    bgr_img CA, CB, I0, I1, I2
wr: sei                         ; puntatore, X e bit alto insieme
    sta T_P + O
    stx T_X + O
    lda TV_SH + K
    sta T_010 + K
    cli
    lda DYT,y                   ; la Y dopo: la riga della fascia + dy
    clc
    adc #.ident(.sprintf("BGR_Y0%d", i))
    sta T_Y + O
nxt:
    dec TZ_U
    bne :+
    ldy #(i + 1) .mod BGR_N
    jmp bgr_save
:
.endmacro

.repeat BGR_N, i
    bgr_blk i
.endrepeat
    jmp bgr_b0                  ; dopo l'ultima la prima

; indirizzi dei blocchi (meno 1, per rts)
bgr_blo:
.repeat BGR_N, i
    .byte <(.ident(.sprintf("bgr_b%d", i)) - 1)
.endrepeat
bgr_bhi:
.repeat BGR_N, i
    .byte >(.ident(.sprintf("bgr_b%d", i)) - 1)
.endrepeat

; tabelle (generate): distanze dal centro delle corse (a metà risoluzione), attese fra le corse
    bgr_tables
.assert * <= ::BG_ROM_END, error, "RUSH: codice oltre la ROMH"
.delmacro bgr_img
.delmacro bgr_blk
.delmacro bgr_tables
