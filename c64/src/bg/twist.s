; Sfondo TWIST (tipo 3) (scena a 3 celle): galassia a spirale viola in alto a destra
; che gira piano, stelle ferme attorno, come draw_twist di rust/game/src/backdrop.rs. Codice del
; tema per il motore (src/bgeng.s), nella ROM del banco BG_BANK0 + 3; i dati vengono dal json
; attraverso tools/gen_c64_bgtheme.py (twist2: costanti BGW_* e la macro bgw_tabs, per TV).
;
; Le stelle sono ferme: X, Y e puntatori li scrivono i gestori delle fasce con i loro operandi, il
; tema non le tocca (th_init mette tutte le celle con bg_tinit, per il percorso delle celle
; cedute). La galassia è una fascia (BGW_GK) di pezzi con X e Y ferme che fanno mezzo giro in
; BGW_NPOSE pose, una ogni BGW_PER frame: th_tick conta i frame (A = frame passati, 0-8: un frame
; saltato si recupera, e BGW_PER > 8 vuol dire al più un cambio di posa per chiamata) e al cambio
; riscrive i puntatori della fascia. Li scrive insieme, fra sei e cli (16 cicli a interrupt
; spenti): il gestore della fascia legge sempre una posa intera.

.segment BG_SEG_ROM

TV_CNT  = BG_TV                 ; frame passati nella posa (0 .. BGW_PER - 1)
TV_POSE = BG_TV + 1             ; posa corrente (0 .. BGW_NPOSE - 1)

.assert BGW_PER > 8 .and BGW_PER + 8 < 256, error, "TWIST: periodo della posa da 9 a 247 frame"
.assert BGW_G0 | BGW_G1 | BGW_G2, error, "TWIST: nessun pezzo della galassia"

; Accensione in un passo: tutte le celle dal json (la galassia nella prima posa), il tempo a 0
; (circa 900 cicli: BG_ROOM_INIT righe libere prima del frame).
BG_ROOM_INIT = 24
th_init:
    jsr bg_tinit
    lda #0
    sta TV_CNT
    sta TV_POSE
    rts

; Una volta per frame, A = frame passati (0-8).
th_tick:
    clc
    adc TV_CNT
    cmp #BGW_PER
    bcs @pose
    sta TV_CNT
    rts
@pose:
    sbc #BGW_PER                ; (C = 1)
    sta TV_CNT
    ldx TV_POSE
    inx
    cpx #BGW_NPOSE
    bcc :+
    ldx #0
:   stx TV_POSE
.if BGW_G1
    ldy bgw_g1,x
.endif
.if BGW_G2
    lda bgw_g2,x
    sta BG_T2
.endif
.if BGW_G0
    lda bgw_g0,x
.endif
.if BGW_G2
    ldx BG_T2
.endif
    sei                         ; i puntatori della posa insieme
.if BGW_G0
    sta T_P + BGW_GK
.endif
.if BGW_G1
    sty T_P + BG_MAXB + BGW_GK
.endif
.if BGW_G2
    stx T_P + 2 * BG_MAXB + BGW_GK
.endif
    cli
    rts

; tabelle (generate): per sprite j i puntatori delle pose della galassia
    bgw_tabs
.assert * <= ::BG_ROM_END, error, "TWIST: codice oltre la ROMH"
.delmacro bgw_tabs
