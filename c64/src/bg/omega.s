; Sfondo OMEGA (tipo 7) (scena a 3 celle): stelle ferme nelle fasce fisse, disturbi
; nelle fasce a comparsa. Codice del tema per il motore (src/bgeng.s), nella ROM del banco
; BG_BANK0 + 7; i dati vengono dal json attraverso tools/gen_c64_bgtheme.py (omega2: costanti
; BGO_* e la macro bgo_tables, per TV).
;
; Le stelle le scrivono i gestori delle fasce fisse con i loro operandi: il tema non le tocca.
; Le fasce a comparsa (una o due, BGO_KA e BGO_KB) sono spente a riposo: nessun interrupt, nessun
; DMA. In ognuna lo sprite 7 è una fetta a caso, il 6 la sua metà destra (24 pixel più in là,
; stessa riga), il 5 i pixel sporchi del cambio di forma.
; - calmo: si conta l'attesa del prossimo disturbo (TV_WAIT, in frame);
; - disturbo (ogni 1,5-5,5 s, 4-16 frame): una delle fasce a comparsa accesa (BG_POPW), con una
;   fetta nuova ogni 2 frame; il 5 nascosto. Non parte nei frame con un colpo, un punto o le
;   immagini delle racchette da ricopiare (pp_side < 2, dopo un cambio di forma): aspetta il
;   frame dopo;
; - cambio di forma (nx_kind del lato nx_morph diverso da quello visto): il colore della forma
;   nuova negli operandi BG_COL5-7 (stelle comprese), tutte le fasce a comparsa accese per
;   BGO_MV frame, con fette nuove ogni 2 frame e pixel sporchi ogni 3, che sfarfallano
;   (bgo_on: spente con X = 0).
; I numeri a caso sono del tema (xorshift a 16 bit in BG_TV, mai quello del gioco): ogni fetta
; prende due indici (0-63) nelle tabelle del generatore. Tutto conta i frame passati (A di
; th_tick): un frame senza piano non sposta i tempi.
; Il tema non legge mai la RAM sotto la ROM: i bit alti delle fasce a comparsa li tiene in TV_HA
; e TV_HB.

.segment BG_SEG_ROM

.assert BGO_NP >= 1 .and BGO_NP <= 2, error, "OMEGA: una o due fasce a comparsa"
.assert ::nx_kind + 8 <= $8000 .and ::nx_morph < $8000 .and ::kind_col + 8 <= $8000, error, "OMEGA: forma e colori non leggibili dalla ROM"
.assert ::pp_side < $8000 .and ::events < $100 .and ::frame_count < $100, error, "OMEGA: variabili del gioco non leggibili dalla ROM"

; Accensione in un passo (th_init, al più circa 1.000 cicli con bg_tinit): BG_ROOM_INIT righe
; libere, con un po' di margine per gli interrupt del gioco. Le stelle ci sono dal frame dopo
; l'avvio del timer.
BG_ROOM_INIT = 22

TV_S     = BG_TV                ; (2) generatore xorshift a 16 bit
TV_KIND  = BG_TV + 2            ; forma di OMEGA vista ($FF: nessuna)
TV_MODE  = BG_TV + 3            ; 0 calmo, 1 disturbo, 2 cambio di forma
TV_LEFT  = BG_TV + 4            ; frame rimasti del disturbo
TV_WAIT  = BG_TV + 5            ; (2) frame al prossimo disturbo (contano solo da calmo)
TV_GB    = BG_TV + 7            ; fascia del disturbo (bit K)
TV_SN    = BG_TV + 8            ; frame alla prossima fetta (7 e 6)
TV_S5    = BG_TV + 9            ; frame ai prossimi pixel sporchi (5)
TV_MT    = BG_TV + 10           ; frame del cambio di forma (0 quello del cambio)
TV_ON    = BG_TV + 11           ; cambio di forma: 1 celle a schermo, 0 spente
TV_HA    = BG_TV + 12           ; T_010 della fascia BGO_KA (copia)
TV_HB    = BG_TV + 13           ; e della BGO_KB

; Fetta nuova nella fascia K (sprite 7 e 6): immagini e riga, poi X e bit alti insieme (fra sei e
; cli), il bit del 5 com'era.
.macro bgo_r76 K, HV, YT
    jsr bgo_rnd                 ; (X e Y: due indici)
    lda bgo_p7,y
    sta T_P + 2 * BG_MAXB + K
    lda bgo_p6,y
    sta T_P + BG_MAXB + K
    lda YT,y
    sta T_Y + 2 * BG_MAXB + K
    sta T_Y + BG_MAXB + K
    lda bgo_x6,x
    sta BG_TZ
    lda HV
    and #$20
    ora bgo_h76,x
    sta HV
    ldy bgo_x7,x
    sei
    sta T_010 + K
    sty T_X + 2 * BG_MAXB + K
    lda BG_TZ
    sta T_X + BG_MAXB + K
    cli
    rts
.endmacro
; Pixel sporchi nuovi nella fascia K (sprite 5).
.macro bgo_r5 K, HV, YT
    jsr bgo_rnd
    lda bgo_p5,y
    sta T_P + K
    lda YT,y
    sta T_Y + K
    lda HV
    and #$c0
    ora bgo_h5,x
    sta HV
    ldy bgo_x5,x
    sei
    sta T_010 + K
    sty T_X + K
    cli
    rts
.endmacro
; Le tre celle della fascia K nascoste (X = 0, bit alti a 0).
.macro bgo_rhide K, HV
    lda #0
    sta HV
    sei
    sta T_010 + K
    sta T_X + K
    sta T_X + BG_MAXB + K
    sta T_X + 2 * BG_MAXB + K
    cli
    rts
.endmacro

; Accensione (e riaccensione a metà partita): tutte le celle dal json (bg_tinit; le fasce a
; comparsa restano spente, BG_POPW = 0 da bg_start), il generatore dal contatore dei frame, il
; primo disturbo dopo l'attesa più breve, la forma di adesso con il suo colore (nessun cambio di
; forma all'accensione).
th_init:
    jsr bg_tinit
    lda ::frame_count
    eor #<BGO_SEED
    sta TV_S
    lda #>BGO_SEED              ; (mai 0)
    sta TV_S + 1
    lda #<BGO_W0
    sta TV_WAIT
    lda #>BGO_W0
    sta TV_WAIT + 1
    lda #0
    sta TV_MODE
    sta TV_HA
    sta TV_HB
    lda #$ff
    sta TV_KIND
    ldx ::nx_morph
    bmi :+
    lda ::nx_kind,x
    tax
    jmp bgo_col
:   rts

; Una volta per frame, A = frame passati (0-8).
th_tick:
    sta BG_T2
    ldx ::nx_morph              ; la forma di OMEGA è cambiata?
    bmi :+
    lda ::nx_kind,x
    cmp TV_KIND
    beq :+
    jmp bgo_morph
:   lda TV_MODE
    bne bgo_busy
    lda TV_WAIT                 ; calmo: il prossimo disturbo (sotto 0: adesso)
    sec
    sbc BG_T2
    sta TV_WAIT
    bcs @rts
    lda TV_WAIT + 1
    beq @go
    dec TV_WAIT + 1
@rts:
    rts
@go:
    lda ::pp_side               ; non nei frame già pesanti: aspetta il frame dopo (attesa a 0)
    cmp #2
    bcc @later
    lda ::events
    and #::EV_HIT | ::EV_BOOST | ::EV_SCORE
    beq bgo_start
@later:
    lda #0
    sta TV_WAIT
    rts

bgo_busy:
    cmp #2
    jeq bgo_mtick
    lda TV_LEFT                 ; disturbo: finito?
    sec
    sbc BG_T2
    bcc bgo_end
    beq bgo_end
    sta TV_LEFT
    lda TV_SN                   ; una fetta nuova ogni 2 frame
    sec
    sbc BG_T2
    sta TV_SN
    beq :+
    bcs @rts
:   lda #2
    sta TV_SN
.if BGO_NP = 2
    lda TV_GB
    cmp #BGO_MA
    beq :+
    jmp bgo_76b
:
.endif
    jmp bgo_76a
@rts:
    rts
bgo_end:
    lda #0
    sta TV_MODE
    sta BG_POPW
    rts

; Disturbo nuovo: durata, attesa del prossimo e fascia da un indice a caso; nella fascia il 5
; nascosto e una fetta, poi la fascia accesa.
bgo_start:
    jsr bgo_rnd
    lda bgo_len,y
    sta TV_LEFT
    lda bgo_wl,y
    sta TV_WAIT
    lda bgo_wh,y
    sta TV_WAIT + 1
    lda #1
    sta TV_MODE
    lda #2
    sta TV_SN
.if BGO_NP = 2
    lda bgo_gb,y
    beq @a
    lda #BGO_MB
    sta TV_GB
    jsr bgo_hidb
    jsr bgo_76b
    lda #BGO_MB
    sta BG_POPW
    rts
@a:
.endif
    lda #BGO_MA
    sta TV_GB
    jsr bgo_hida
    jsr bgo_76a
    lda #BGO_MA
    sta BG_POPW
    rts

; Cambio di forma (X la forma nuova, da th_tick: A): il colore, poi il frame 0 con tutte le celle,
; poi le fasce accese.
bgo_morph:
    tax
    jsr bgo_col
    lda #2
    sta TV_MODE
    lda #0
    sta TV_MT
    sta TV_ON
    sta BG_T2
    jsr bgo_mframe
    lda #BGO_MA | BGO_MB
    sta BG_POPW
    rts
bgo_mtick:
    lda TV_MT
    clc
    adc BG_T2
    cmp #BGO_MV
    bcs bgo_end
    sta TV_MT
; Un frame del cambio di forma (BG_T2 frame passati): spento (bgo_on 0) le celle nascoste; acceso
; dopo spento tutto nuovo, se no fette ogni 2 frame e pixel sporchi ogni 3.
bgo_mframe:
    ldx TV_MT
    lda bgo_on,x
    beq @off
    lda TV_ON
    bne @still
    inc TV_ON
    lda #2
    sta TV_SN
    lda #3
    sta TV_S5
    jsr bgo_76a
    jsr bgo_5a
.if BGO_NP = 2
    jsr bgo_76b
    jmp bgo_5b
.else
    rts
.endif
@still:
    lda TV_SN
    sec
    sbc BG_T2
    sta TV_SN
    beq :+
    bcs @n5
:   lda #2
    sta TV_SN
    jsr bgo_76a
.if BGO_NP = 2
    jsr bgo_76b
.endif
@n5:
    lda TV_S5
    sec
    sbc BG_T2
    sta TV_S5
    beq :+
    bcs @rts
:   lda #3
    sta TV_S5
.if BGO_NP = 2
    jsr bgo_5a
    jmp bgo_5b
.else
    jmp bgo_5a
.endif
@off:
    lda TV_ON
    beq @rts
    lda #0
    sta TV_ON
.if BGO_NP = 2
    jsr bgo_hida
    jmp bgo_hidb
.else
    jmp bgo_hida
.endif
@rts:
    rts

; La forma X vista, e il suo colore (kind_col) negli operandi degli sprite 5, 6, 7 (dal frame dopo).
bgo_col:
    stx TV_KIND
    lda ::kind_col,x
    sta BG_COL5
    sta BG_COL6
    sta BG_COL7
    rts

; Il generatore (s ^= s << 7, s ^= s >> 9, s ^= s << 8): X = byte basso, Y = byte alto, 0-63.
bgo_rnd:
    lda TV_S + 1
    lsr a
    lda TV_S
    ror a
    eor TV_S + 1
    sta TV_S + 1
    ror a
    eor TV_S
    sta TV_S
    eor TV_S + 1
    sta TV_S + 1
    and #63
    tay
    lda TV_S
    and #63
    tax
    rts

bgo_76a:    bgo_r76 BGO_KA, TV_HA, bgo_ya
bgo_5a:     bgo_r5 BGO_KA, TV_HA, bgo_y5a
bgo_hida:   bgo_rhide BGO_KA, TV_HA
.if BGO_NP = 2
bgo_76b:    bgo_r76 BGO_KB, TV_HB, bgo_yb
bgo_5b:     bgo_r5 BGO_KB, TV_HB, bgo_y5b
bgo_hidb:   bgo_rhide BGO_KB, TV_HB
.endif

; tabelle (generate): fette, pixel sporchi, righe per fascia, durate, attese, fasce, sfarfallio
    bgo_tables
.assert * <= ::BG_ROM_END, error, "OMEGA: codice oltre la ROMH"
.delmacro bgo_tables
.delmacro bgo_r76
.delmacro bgo_r5
.delmacro bgo_rhide
