; Sfondo HAMMER (tipo 2) (scena a 3 celle): asteroidi a pixel fini che vanno alla deriva
; verso sinistra ruotando su se stessi e scendendo piano nelle fasce più basse, illuminati di rosso da
; destra; stelle ferme. Codice del tema per il motore (src/bgeng.s), nella ROM del banco BG_BANK0 + 2;
; i dati vengono dal json attraverso tools/gen_c64_bgtheme.py (hammer2: costanti HM_*, le macro
; hm_data e hm_hcode, per TV).
;
; Le celle ferme (le stelle) le scrivono i gestori con i loro operandi: il tema non le tocca. Ogni
; asteroide è un "mobile" m: piccolo o medio su una cella (m < HM_NS, stato in TV_QL e TV_F), grande
; su due (il pezzo destro 24 pixel dopo; stato in TV_GQL e TV_GF all'indice m - HM_NS). Lo stato è la
; posizione q a 9 bit (il registro X della cella di destra: byte basso in QL, bit 8 nel bit 7 di F) e
; lo scarto (bit 0-1 di F, 0-3: righe in più nelle fasce che scendono e fase della rotazione). Da
; HM_QT in su l'asteroide è fuori dallo schermo a destra (la pausa prima di rientrare, in pixel: lì
; non si scrive niente); sotto 0 riparte da HM_QT più una pausa a caso, con uno scarto nuovo.
;
; th_tick, in funzione del tempo (A = frame passati, 0-8): i frame si fanno al più due per volta (gli
; altri restano in TV_PEND, al più HM_PMAX). Per frame le tabelle hm_ea e hm_eb (giro di 128 frame)
; dicono i mobili che fanno un passo, al più due: q - 1, poi la X (e il bit alto in T_010 dove
; cambia, fra sei e cli). Ogni 4 pixel il mobile chiede la posa (coda TV_Q di due posti); alla fine
; di th_tick se ne fa una, la prima chiesta (a coda piena subito): la posa e la Y dalla tabella
; hm_e<m> (indice q / 4 + scarto: immagine nei bit 3-7, righe scese nei bit 0-2). I due pezzi di un
; grande si scrivono insieme, fra sei e cli. Il tema non legge mai la RAM sotto la ROM: T_010 di una
; fascia si rifà dallo stato (hm_hcode).

.segment BG_SEG_ROM

TV_QL   = BG_TV2                ; (HM_NS) piccoli e medi: q, byte basso
TV_F    = BG_TV2 + 11           ; (HM_NS) bit 7: bit 8 di q; bit 0-1: scarto
TV_Q    = BG_TV2 + 22           ; (2) pose chieste: mobile + 1 (0: nessuna), la prima in TV_Q
TV_RND  = BG_TX1                ; LFSR del tema (mai 0)
TV_GQL  = BG_HIT                ; (2) grandi: q, byte basso (indice m - HM_NS)
TV_GF   = BG_HIT + 2            ; (2) come TV_F
TV_T    = BG_TX0                ; frame del giro dei passi (si usano i bit 0-6)
TV_PEND = BG_TH1                ; frame ancora da fare
TZ_T    = BG_TZ                 ; frame del giro, nel frame
TZ_P    = BG_TZ + 2             ; (2) puntatore alla tabella della posa; prima, temporanea
HM_PMAX = 12

.assert HM_NS <= 11 .and HM_NM - HM_NS <= 2, error, "HAMMER: al più 11 mobili piccoli e 2 grandi"
.assert TV_Q + 1 <= BG_TV + 15, error, "HAMMER: variabili oltre BG_TV"
.assert BG_CT = 0, error, "HAMMER: BG_TX1 è del tema (niente fascia a contatto)"
.ifdef BG_LATCH_HIT
.error "HAMMER: BG_HIT è del tema"
.endif

; Accensione in due passi (il motore ne fa uno per frame, ognuno con BG_ROOM_INIT righe libere):
; th_init tutte le celle dal json (bg_tinit, circa 900 cicli) e le variabili, th_init2 lo stato dei
; mobili dal json (circa 400 cicli, C = 1: finito).
BG_ROOM_INIT = 25
th_init:
    jsr bg_tinit
    lda #0
    sta TV_T
    sta TV_PEND
    sta TV_Q
    sta TV_Q + 1
    lda #$5a
    sta TV_RND
    rts
th_init2:
    ldx #HM_NM - 1
@m: lda hm_q0,x
    ldy hm_f0,x
    cpx #HM_NS
    bcs @g
    sta TV_QL,x
    tya
    sta TV_F,x
    bcc @n                      ; (sempre)
@g: sta TV_GQL - HM_NS,x
    tya
    sta TV_GF - HM_NS,x
@n: dex
    bpl @m
    sec
    rts

; Una volta per frame, A = frame passati (0-8).
th_tick:
    clc
    adc TV_PEND
    beq hm_rts
    cmp #3
    bcs hm_many
    ldx #0
    stx TV_PEND
hm_go:
    sta BG_T2                   ; frame da fare adesso (1 o 2)
hm_fr:
    lda TV_T
    inc TV_T
    and #127
    sta TZ_T
    tay
    ldx hm_ea,y                 ; il primo passo ($ff: nessuno)
    bmi hm_fe
    jsr hm_step
    ldy TZ_T
    ldx hm_eb,y                 ; il secondo
    bmi hm_fe
    jsr hm_step
hm_fe:
    dec BG_T2
    bne hm_fr
; Una posa chiesta, la prima della coda.
    ldx TV_Q
    beq hm_rts
    lda TV_Q + 1
    sta TV_Q
    lda #0
    sta TV_Q + 1
    dex
; Posa e Y del mobile X, se è sullo schermo (può essere rientrato a destra dopo la richiesta).
hm_pose:
    cpx #HM_NS
    jcs hm_gpose
    lda TV_F,x
    bpl hm_spose
    lda TV_QL,x
    cmp hm_qv,x
    bcc hm_spose
hm_rts:
    rts
hm_many:                        ; più di due frame: due adesso, gli altri dopo (al più HM_PMAX)
    cmp #HM_PMAX + 1
    bcc :+
    lda #HM_PMAX
:   sec
    sbc #2
    sta TV_PEND
    lda #2
    bne hm_go                   ; (sempre)

; Posa e Y del piccolo o medio X (sullo schermo): e = hm_e<m>[q / 4 + scarto].
hm_spose:
    lda TV_QL,x
    lsr a
    lsr a
    ldy TV_F,x
    bpl :+
    ora #64
:   sta TZ_P
    tya
    and #3
    clc
    adc TZ_P
    tay
    lda hm_el,x
    sta TZ_P
    lda hm_eh,x
    sta TZ_P + 1
    lda (TZ_P),y
    sta TZ_P                    ; e
    lsr a
    lsr a
    lsr a
    ora #$60                    ; blocco 96 + immagine
    ldy hm_tx,x
    sta T_P,y
    lda hm_dym,x                ; fascia che scende: Y = BY + min(righe + scarto, righe in più)
    beq @r
    sta TZ_P + 1
    lda TZ_P
    and #7
    sta TZ_P
    lda TV_F,x
    and #3
    clc
    adc TZ_P
    cmp TZ_P + 1
    bcc :+
    lda TZ_P + 1
:   clc
    adc hm_by,x
    sta T_Y,y
@r: rts

; Un passo del mobile X (dalle tabelle del giro); X resta fino alla posa chiesta.
hm_step:
    cpx #HM_NS
    jcs hm_gstep
    lda TV_QL,x                 ; piccolo o medio: q - 1
    beq hm_sz
    sec
    sbc #1
    sta TV_QL,x
    ldy TV_F,x
    bpl :+
    cmp hm_qv,x                 ; q >= 256: sullo schermo se q < QT
    bcs hm_r
:   ldy hm_tx,x                 ; X (il bit alto non cambia)
    sta T_X,y
    and #3                      ; ogni 4 pixel la posa
    cmp #3
    bne hm_r
; Il mobile X chiede la posa: in coda, o subito se la coda è piena.
hm_ask:
    inx
    lda TV_Q
    bne :+
    stx TV_Q
    rts
:   lda TV_Q + 1
    bne :+
    stx TV_Q + 1
hm_r:
    rts
:   dex
    jmp hm_pose

; Piccolo o medio con QL = 0: da 256 a 255 (il bit alto della cella va a 0), o da 0 un giro nuovo.
hm_sz:
    ldy TV_F,x
    bpl hm_swrap
    tya
    and #$7f
    sta TV_F,x
    lda #255
    sta TV_QL,x
    jsr hm_hi
    ldy hm_k,x
    sei
    sta T_010,y
    ldy hm_tx,x
    lda #255
    sta T_X,y
    cli
    jmp hm_ask                  ; (255: posa nuova)
; Giro nuovo: q = QT + una pausa a caso (pixel), scarto a caso; la cella dietro al bordo destro (344).
hm_swrap:
    jsr hm_rand
    pha
    and #3
    ora #$80                    ; (q >= QT >= 256)
    sta TV_F,x
    pla
    lsr a
    lsr a
    lsr a
    lsr a
    ora hm_d16,x
    tay
    lda hm_dl,y
    clc
    adc hm_qv,x                 ; (QT + pausa <= 511: niente riporto)
    sta TV_QL,x
    jsr hm_hi
    ldy hm_k,x
    sei
    sta T_010,y
    ldy hm_tx,x
    lda #344 - 256
    sta T_X,y
    cli
    rts

; Grande X: q - 1; il pezzo sinistro a q - 24 (0 se q < 24), con il bit alto da 280 in su.
hm_gstep:
    lda TV_GQL - HM_NS,x
    beq hm_gz
    sec
    sbc #1
    sta TV_GQL - HM_NS,x
    ldy TV_GF - HM_NS,x
    bpl hm_gl
    cmp hm_qv,x                 ; q >= 256: sullo schermo se q < QT
    bcs hm_gr
    cmp #23
    beq hm_glhi                 ; q = 279: il bit alto del pezzo sinistro va a 0
    sec
hm_gl:
    sbc #24                     ; (C = 1) pezzo sinistro, byte basso
    bcs hm_gw
    ldy TV_GF - HM_NS,x         ; q < 24: dietro al bordo sinistro (con q >= 256 il byte basso)
    bmi hm_gw
    lda #0
hm_gw:
    ldy hm_lx,x
    sei
    sta T_X,y
    lda TV_GQL - HM_NS,x
    ldy hm_tx,x
    sta T_X,y
    cli
    and #3
    cmp #3
    bne hm_gr
    jmp hm_ask
hm_gr:
    rts
hm_glhi:
    jsr hm_hi
    ldy hm_k,x
    sei
    sta T_010,y
    ldy hm_lx,x
    lda #255
    sta T_X,y
    ldy hm_tx,x
    lda #23
    sta T_X,y
    cli
    jmp hm_ask                  ; (23: posa nuova)
; Grande con QL = 0: da 256 a 255 (il bit alto del pezzo destro va a 0), o da 0 un giro nuovo.
hm_gz:
    ldy TV_GF - HM_NS,x
    bpl hm_gwrap
    tya
    and #$7f
    sta TV_GF - HM_NS,x
    lda #255
    sta TV_GQL - HM_NS,x
    jsr hm_hi
    ldy hm_k,x
    sei
    sta T_010,y
    ldy hm_lx,x
    lda #255 - 24
    sta T_X,y
    ldy hm_tx,x
    lda #255
    sta T_X,y
    cli
    jmp hm_ask
hm_gwrap:
    jsr hm_rand
    pha
    and #3
    ora #$80
    sta TV_GF - HM_NS,x
    pla
    lsr a
    lsr a
    lsr a
    lsr a
    ora hm_d16,x
    tay
    lda hm_dl,y
    clc
    adc hm_qv,x
    sta TV_GQL - HM_NS,x
    jsr hm_hi
    ldy hm_k,x
    sei
    sta T_010,y
    lda #344 - 256              ; tutti e due i pezzi dietro al bordo destro
    ldy hm_lx,x
    sta T_X,y
    ldy hm_tx,x
    sta T_X,y
    cli
    rts

; Posa e Y del grande X: i due pezzi insieme (il destro ha l'immagine dopo quella del sinistro).
hm_gpose:
    lda TV_GF - HM_NS,x         ; fuori dallo schermo a destra: niente
    bpl :+
    lda TV_GQL - HM_NS,x
    cmp hm_qv,x
    bcc :+
    rts
:   lda TV_GQL - HM_NS,x
    lsr a
    lsr a
    ldy TV_GF - HM_NS,x
    bpl :+
    ora #64
:   sta TZ_P
    tya
    and #3
    clc
    adc TZ_P
    tay
    lda hm_el,x
    sta TZ_P
    lda hm_eh,x
    sta TZ_P + 1
    lda (TZ_P),y
    sta TZ_P                    ; e
    lda hm_dym,x
    beq @p
    lda TZ_P                    ; Y = BY + min(righe + scarto, righe in più)
    and #7
    sta TZ_P + 1
    lda TV_GF - HM_NS,x
    and #3
    clc
    adc TZ_P + 1
    cmp hm_dym,x
    bcc :+
    lda hm_dym,x
:   clc
    adc hm_by,x
    sta TZ_P + 1
    lda TZ_P
    lsr a
    lsr a
    lsr a
    ora #$60
    ldy hm_lx,x
    sei
    sta T_P,y
    pha
    lda TZ_P + 1
    sta T_Y,y
    ldy hm_tx,x
    sta T_Y,y
    pla
    clc
    adc #1
    sta T_P,y
    cli
    rts
@p: lda TZ_P
    lsr a
    lsr a
    lsr a
    ora #$60
    ldy hm_lx,x
    sei
    sta T_P,y
    ldy hm_tx,x
    clc
    adc #1
    sta T_P,y
    cli
    rts

; A = T_010 della fascia del mobile X (hm_hcode, dallo stato); X resta.
hm_hi:
    ldy hm_k,x
    lda hm_hhi,y
    pha
    lda hm_hlo,y
    pha
    rts

; Un byte a caso (LFSR a 8 bit del tema, mai 0), mescolato con il giro dei passi; X resta.
hm_rand:
    lda TV_RND
    lsr a
    bcc :+
    eor #$b8
:   sta TV_RND
    eor TV_T
    rts

    hm_hcode
    hm_data
.assert * <= ::BG_ROM_END, error, "HAMMER: codice oltre la ROMH"
.delmacro hm_data
.delmacro hm_hcode
