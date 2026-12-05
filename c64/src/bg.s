; Sfondi animati nelle partite NEXT della scalata (e nell'allenamento), campo orizzontale. Qui le
; parti nel programma: le immagini prima di READY, l'avvio del motore dopo GO, GO e il titolo
; dell'attract rimessi, la chiamata alla ROM; il motore è in bgeng.s, i temi in bg/<tema>.s, uno per tipo, assemblati in
; bggen/bgthemes.s (tools/gen_c64_bgtheme.py). Specifica e contratto: .claude/notes/c64-sfondi.md;
; indirizzi in bg.inc.

.include "bg.inc"

BG_LOAD_X   = (TV_BUDGET - 1500) / TV_LCYC  ; un pezzo del blocco dalla ROM (64 byte, circa 1.150
BG_LOAD_LATE = BG_LOAD_X - (BG_LOAD_X > 255) * (BG_LOAD_X - 255)   ; cicli; al più 255)
BG_LOAD_LINES = 1500 / TV_LCYC + 2  ; le righe di quella copia, più l'ingresso
; righe oltre le quali il piano non parte, perché finisca prima dell'interrupt del frame
; (RASTER_LINE): vedi BG_FILL_LINE in bgeng.s (con la regola dello sfondo, main.s, contate da
; BG_GATE90 righe prima)
BG_PLAN_LINE = RASTER_LINE - 32 - BG_GATE90

; ------------------------------------------------------------------------------------ programma

.segment "CODE"

; Lo sfondo in questa partita? C = 0 sì (il banco del tema in BG_CALL_BANK): acceso dal menu,
; scala o allenamento, un tema per il tipo dell'avversario (OMEGA: 7). C = 1 no.
.proc bg_kind
    lda opt_bg
    beq none
    lda cg_active               ; scala (1) o allenamento (3)
    lsr a
    bcc none
    ldx ch_level
    lda #7
    cpx #CH_OMEGA
    bcs :+
    lda rung_kind,x
:
.ifdef BG_FORCE
    lda #BG_FORCE               ; (solo di prova: il tema di un tipo in tutte le partite)
.endif
    tay
    clc
    adc #BG_BANK0
    sta BG_CALL_BANK
    lda #BG_THEMES
:   lsr a
    dey
    bpl :-
    bcs yes                     ; (il bit del tipo)
none:
    sec
    rts
yes:
    clc
    rts
.endproc

; A fine frame in partita (scene_done, dopo om_tick; begin_match la toglie se la partita non ha lo
; sfondo): finita la voce di GO, con lo sfondo e le immagini già sotto l'I/O, il blocco del motore
; dalla cartuccia (al posto di GO), 64 byte per frame se c'è tempo, poi l'accensione (la ROM del
; tema). Non a cavallo di un cambio a metà
; racchetta: servito dalla ROM passerebbe dal KERNAL e scriverebbe il puntatore della metà bassa
; una riga tardi: bg_pcall aspetta che sia passato se è a ridosso dell'ingresso nella ROM, poi
; la ROM (bg_load) guarda di nuovo il tempo e le righe per la copia, e se il cambio arriva prima
; riprova al frame dopo.
.proc bg_load
    lda bg_on
    bne done                    ; già acceso
    bit $fffb
    bmi done                    ; GO non ancora finito
    lda BG_IMGP
    cmp #8
    bcc done                    ; (niente immagini prima di READY: niente sfondo)
    jsr bg_kind
    bcs done
    lda #BG_LOAD_LATE           ; (prima di aspettare in bg_pcall)
    jsr frame_after
    bcs done
    lda bg_flags
    ora #BGF_GO
    sta bg_flags
    ldy #BG_FN_LOAD
    jmp bg_pcall
done:
    rts
.endproc

; Prima di READY (next_hud, finite le immagini delle racchette, senza voce, a fine frame se c'è il
; tempo di una pagina): GO dove l'ha coperto il blocco del motore in una partita di prima (lo
; sfidante che entra non passa dal VS, che lo ricarica), poi le immagini del tema sotto l'I/O.
; Una pagina per frame; C = 1 se ha da fare (copiato o rimandato), allora niente altro qui.
GO_FROM = $8000 + VOICE_GO_SRC - VOICE_BASE + BG_RAM - VOICE_GO   ; nel file voce del primo livello:
                                ; quello che go_copy (voice.s) mette a BG_RAM
.proc bg_prep
    lda state                   ; (in partita GO è il blocco del motore)
    cmp #ST_COUNT
    bne none
    bit bg_flags
    bvs go
    lda BG_IMGP
    cmp #8
    bcs none
    jsr bg_kind
    bcs none
    lda #PP_LATE
    jsr frame_after
    bcs done
    lda BG_IMGP                 ; la pagina p: dalla ROMH del banco del tema a SPR_BLOCKS
    ora #>BG_IMG
    sta ef_src+2
    lda BG_IMGP
    adc #>SPR_BLOCKS            ; (C = 0)
    tay
    lda bg_flags                ; (il titolo dell'attract è lì)
    ora #BGF_TITLE
    sta bg_flags
    lda BG_CALL_BANK
    jsr pad_under
    inc BG_IMGP
    sec
done:
    rts
none:
    clc
    rts
go:
    lda #PP_LATE
    jsr frame_after
    bcs done
    lda bg_flags                ; la pagina p di GO (bit 0-1 di bg_flags)
    and #3
    pha
    adc #>GO_FROM               ; (C = 0)
    sta ef_src+2
    pla
    adc #>BG_RAM
    tay
    lda #<GO_FROM               ; (dal byte basso della sorgente)
    sta ef_src+1
    sta src2+1
    lda rung_kind
    clc
    adc #VOICE_BANK0
    ldx #1
    jsr ef_copy
    lda #0
    sta ef_src+1
    sta src2+1
    inc bg_flags
    lda bg_flags
    and #3
    cmp #BG_RAM_PAGES
    bcc :+
    lda bg_flags                ; GO intero
    and #BGF_TITLE | BGF_TPAGE * 7
    sta bg_flags
:   sec
    rts
.endproc
.assert VOICE_GO < BG_RAM, error, "sfondi: GO_FROM"

; Il conto alla rovescia di NEXT (count_scene, con le immagini delle racchette pronte): C = 1 se
; può partire, cioè con GO al suo posto e, se la partita ha lo sfondo, le sue immagini.
.proc bg_ready
    clc
    bit bg_flags
    bvs done                    ; GO da rimettere
    lda BG_IMGP
    cmp #8
    bcs done
    jmp bg_kind                 ; (C = 1 senza sfondo)
done:
    rts
.endproc

; Prima del titolo (go_title): se le immagini dello sfondo hanno coperto il titolo dell'attract
; sotto l'I/O, la sua copia dal banco BG_TBANK (senza voci: la ROM accesa), una pagina alla volta
; finché c'è il tempo nel frame (la pagina p nei bit 2-4 di bg_flags). C = 0 fatto; C = 1 non
; ancora: go_title come scena (ST_GOTITLE) al frame dopo, intanto resta la schermata di prima.
; Il giro delle pagine è nella ROM (bg_tcopy); qui la voce, che la ROM non vede ($FFFB sotto il
; KERNAL), zittita prima.
.proc bg_title
    ldx bg_flags                ; (X alla ROM: bg_flags è sotto il KERNAL, che lì è acceso)
    bpl done
    bit $fffb
    bpl :+
    jsr VOICE_HUSH
:   lda #BG_TBANK
    sta BG_CALL_BANK
    jsr BG_CALL                 ; (C dalla ROM: BG_CALL non lo tocca)
    bcc done
    lda #ST_GOTITLE
    sta state
    rts
done:
    clc
    rts
.endproc

; A fine frame in partita, da bg_run (bgeng.s): il piano nella ROM, se non è tardi (oltre
; BG_PLAN_LINE, o dopo l'interrupt del frame: allora bg_skip). Le Y degli sprite del gioco, X e
; espansione delle racchette (registri ombra, sotto la ROM; bg_rkr nella ROM ne fa BG_RKY), poi la
; chiamata, solo se il prossimo cambio a metà racchetta non arriva prima che la ROM se ne accorga
; (servito dalla ROM passerebbe dal KERNAL: tardi): se no qui, nella RAM, si aspetta che sia
; passato. La ROM si ferma da sola prima di un passo che arriverebbe al cambio (BG_SUB, la tappa in
; BG_T): si aspetta e si richiama per il resto.
BG_ROOM_ENTRY = 6               ; righe fino al primo controllo nella ROM e ritorno da bg_wait
BG_ROOM_EBAND = 15              ; (con una fascia nel mezzo)
; Con il timer B fermo (catena non armata: il carico del blocco, l'avvio, GUARDIAN a riposo)
; nessuna fascia arriva, e il suo conteggio non dice niente (lo ha lasciato chi l'ha usato prima):
; un margine fisso. 15 righe: con il cambio più vicino si aspetta che passi, così il bg_load della
; ROM (BG_LOAD_LINES) copia un pezzo in ogni frame invece di saltarne molti.
BG_ROOM_STOP = 15
.assert BG_CY + 5 = BG_RKY .and BG_RKY + 2 = BG_PY, error, "sfondi: BG_CY, BG_RKY, BG_PY di seguito"
;
bg_plchk:                       ; (la coda di bg_run: per il banco di prova il piano parte dopo)
    lda frame_flag
    bne bg_skip
    lda $d012                   ; (dopo la riga 255 c'è già frame_flag)
    cmp #BG_PLAN_LINE
    bcs bg_skip
bg_plancall:
    ldx #2                      ; BG_CY: le Y degli sprite 5, 6, 7
:   lda sh_y + 5,x
    sta BG_CY,x
    dex
    bpl :-
    ldx #1
:   lda sh_x + SPN_PAD,x        ; (per bg_rkr: X delle racchette, poi la loro Y se fuori casa)
    sta BG_RKY,x
    lda sh_y + SPN_PAD,x        ; (e le Y: bg_rkr, il contatto di TITAN, bg_ctpl)
    sta BG_PY,x
    dex
    bpl :-
    lda sh_xexp                 ; (per bg_rkr; poi bg_ctpl ci mette BG_CTF)
    sta BG_CTF
    ldy #BG_FN_PLAN
bg_pcall:
    ldx irq_stage + 1           ; la tappa del prossimo cambio, se c'è
    cpx #<irq_frame
    beq @go
    lda $dc0f                   ; (timer B fermo: BG_ROOM_STOP)
    lsr a
    lda #BG_ROOM_STOP
    bcc :+
    lda #BG_ROOM_ENTRY          ; le righe che servono (di più con una fascia vicina)
    cmp $dc06
    bcc :+
    lda #BG_ROOM_EBAND
:   sta BG_T
    lda ar_line                 ; la riga del cambio, meno quelle righe: l'ultima da cui partire
    cpx ft_stage
    bne :+
    lda ft_line
:   sec
    sbc BG_T
    bcc bg_spin
    cmp $d012                   ; la riga per ultima: una fascia servita durante il controllo
    bcc bg_spin                 ; si vede qui
    beq bg_spin
@go:
    jsr BG_CALL
    bit BG_SUB
    bpl bg_spin_end
    ldx BG_T                    ; (Y = BG_FN_MORE, da bg_wait)
bg_spin:                        ; X = la tappa: aspetta che cambi, poi di nuovo
irqw_plan:                      ; (il banco di prova la riconosce: senza interrupt veri fa lui il cambio)
    cpx irq_stage + 1
    beq bg_spin
    bne bg_pcall                ; (sempre)
bg_spin_end:
    rts

; Il piano non parte (tardi): le fasce restano come sono, ferme per un frame.
bg_skip:
; Le celle restano, il tema recupera al piano dopo; ma una capsula del gioco su 5-7 che il piano
; non ha visto (accesa o spostata: BG_PEN e BG_SY sono dell'ultimo piano) prende il suo sprite in
; tutte le fasce (T_W), finché un piano non rifà il conto.
bg_skipc:
    lda sh_enable
    and #$e0
    beq @r                      ; (nessuna: le celle cedute prima restano, fino al piano dopo)
    cmp BG_PEN
    bne @h
    ldx #2
:   lda sh_y + 5,x
    cmp BG_SY,x
    bne @h
    dex
    bpl :-
@r: rts
@h:
    ldx #2                      ; quelle del frame dopo, per il piano che viene
:   lda sh_y + 5,x
    sta BG_SY,x
    dex
    bpl :-
    lda sh_enable
    and #$e0
    sta BG_PEN
    sta BG_WZ
    ldx #BG_MAXB - 1            ; (in più di quelle cedute: anche quelle del frame a schermo restano)
:   ora BG_TW,x
    sta BG_TW,x
    lda BG_PEN
    dex
    bpl :-
    rts

; ------------------------------------------------------------------------------------ avvio

.segment "INIT"
; Da title_unpack: la chiamata alla ROM a BG_CALL (A, X e Y passano; Y = funzione) e le variabili
; dello sfondo a 0.
.proc bg_boot
    ldx #BG_CALL_LEN - 1
:   lda bg_call,x
    sta BG_CALL,x
    dex
    bpl :-
    lda #0
    sta bg_flags
    ldx #15
:   sta BG_V2,x
    dex
    bpl :-
    rts
.endproc
bg_call:
    lda #BG_BANK0               ; (operando: il banco)
    sta EF_BANK
    lda #EF_16K
    sta EF_MODE
    inc $01                     ; $36: ROMH a $A000, I/O, KERNAL
    jsr BG_ROM
    dec $01
    lda #EF_OFF
    sta EF_MODE
    rts
BG_CALL_LEN = * - bg_call
.assert BG_CALL_LEN = 23, error, "sfondi: BG_CALL"

; ------------------------------------------------------------------------------------ banco del titolo

; Nella ROMH del banco BG_TBANK, a BG_ROM (da bg_title): le pagine del titolo (le 8 le mette
; tools/make_crt.py a BG_IMG, dalla copia in gen/pick_bank.bin) di nuovo sotto l'I/O, dalla p
; (bit 2-4 di bg_flags), una alla volta finché c'è il tempo nel frame; a interrupt spenti ($01 =
; $33: la ROM dei caratteri a $D000, le scritture nella RAM). C = 0 tutte e 8, C = 1 non ancora.
; X = bg_flags (da bg_title: qui non si legge, a $FFEE c'è il KERNAL; si scrive, va nella RAM).
.segment "BGT"
.proc bg_tcopy
page:
    lda #PP_LATE
    jsr frame_after             ; (X resta)
    bcs done
    lda #0
    sta $02
    sta $04
    txa
    lsr a
    lsr a
    and #7
    tay
    clc
    adc #>BG_IMG
    sta $03
    tya
    adc #>SPR_BLOCKS            ; (C = 0)
    sta $05
    sei
    lda #$33
    sta $01
    ldy #0
:   lda ($02),y
    sta ($04),y
    iny
    bne :-
    lda #$36
    sta $01
    cli
    txa
    clc
    adc #BGF_TPAGE
    sta bg_flags
    tax
    and #BGF_TPAGE * 8
    beq page
    txa                         ; tutte e 8
    and #<~(BGF_TITLE | BGF_TPAGE * 15)
    sta bg_flags
    clc
done:
    rts
.endproc
.assert SPR_BLOCKS = TITLE_BUF, error, "sfondi: le immagini non stanno dove sta il titolo"

; ------------------------------------------------------------------------------------ temi

.include "bgthemes.s"
; la pagina zero dello sfondo (bg.inc): temporanee della logica
.assert BG_K = t0 .and BG_TZ + 3 <= t_rel + 3, error, "sfondi: temporanee fuori da t0-t_rel"
.segment "CODE"
