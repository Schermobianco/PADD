; La storia di PADD WS (docs/it/storia.md, rust/game/src/story.rs): le schermate in bitmap della
; storia, uguali in tutte e quattro le cartucce (anche nelle verticali sono orizzontali, come la
; scelta della racchetta e lo schermo VS).
;
; Schermo: bitmap a $E000, colori a $C400 (MODE_BITMAP). Le illustrazioni (tools/gen_c64_story.py,
; assets/story/c64) sono multicolor nelle righe di celle 0-21 (160x176), sotto tre righe di testo in
; alta risoluzione con le lettere del set di caratteri (quelle della ROM), scese di un pixel: lo
; split del raster (story_irq) passa all'alta risoluzione nella prima riga di pixel della riga 22,
; vuota in tutti e due i modi, e torna al multicolor alla riga 250. Le immagini sono ferme: entrano
; ed escono a celle, 40 per frame in un ordine fisso a caso (un LFSR a 10 bit), cambiando solo i
; colori dello schermo e della RAM del colore (scelta dell'utente del 2026-12-01: sul C64 non si
; sfuma la tavolozza come sul PC). La bitmap si copia prima, a colori spenti (schermo nero).
; Le scritte escono tre lettere ogni cinque frame (30 al secondo, come sul PC). Tempi a 50 Hz,
; anche sull'NTSC (fuori dalla partita la scena va a 50 Hz).
;
; Dove sta: in MAIN solo la scena (story_scene, stato ST_STORY), l'interrupt dello split e le
; entrate; il resto è nella cartuccia, un blocco da 1 KB per scena (segmenti STCODE, STCODE2...:
; le uscite %O.story, %O.story2... di ld65, che tools/make_crt.py mette all'inizio del banco
; ST_BANK + ST_CODE_REL, uno ogni 4 pagine), che gira a $C000, nello schermo di testo del
; programma, che qui non si vede. Le routine comuni (ST_COMMON) sono in ogni blocco. Le
; illustrazioni, i testi e i ritratti della scheda sono nei banchi da ST_BANK (c64/gen/story.bin). I
; testi si leggono dalla cartuccia un byte alla volta (st_rd), le celle si copiano dalla cartuccia
; (cl_step): finestre brevi con gli interrupt spenti, nel vblank, da codice sotto $8000 (IRQLOW).
;
; Scene: l'introduzione nell'attract (ST_OV_INTRO, dopo il titolo un giro sì e uno no) e la scheda
; dell'avversario prima di ogni presentazione di CHALLENGE (ST_OV_CARD, da enter_intro).

.include "story.inc"

ST_RUN        = $C000           ; dove gira il codice della cartuccia (4 pagine, fino a $C3F7: da
                                ; $C3F8 i puntatori degli sprite dello schermo di testo)
ST_CODE_BANK  = ST_BANK + ST_CODE_REL
ST_OV_INTRO   = 0               ; blocchi di codice nella cartuccia
ST_OV_CARD    = 1
ST_TEXT_ROW   = 22              ; prima riga di testo sotto le illustrazioni
ST_SPLIT      = 51 + 8 * ST_TEXT_ROW ; prima riga di pixel del testo (vuota)
ST_MC_LINE    = 51 + 8 * 25     ; multicolor e frame: la prima riga del bordo (alla 250, l'ultima
                                ; della riga 24, il cambio cadeva a metà riga)
ST_LOAD_PAGES = 2               ; pagine della bitmap per frame (ef_copy: circa 3.200 cicli l'una;
                                ; con la musica e la bitmap accesa 4 non ci stanno, nemmeno sul PAL)
ST_BM_PAGES   = 28              ; righe di celle 0-21: 7.040 byte
ST_CELLS      = 880             ; celle dell'illustrazione (22 righe di 40)
ST_STEP       = 40              ; celle per frame: 22 frame per entrare o uscire
ST_OUT        = ST_CELLS / ST_STEP
ST_SCR_PAGE   = $9C             ; nel banco di un'illustrazione: colori dello schermo
ST_CRAM_PAGE  = $A0             ; e della RAM del colore
.assert ST_OUT * ST_STEP = ST_CELLS, error, "celle: un numero intero di frame"

.segment "BSS"
st_turn:   .res 1               ; l'attract mostra la storia un giro sì e uno no (title_scene)

.segment "CODE"

; ------------------------------------------------------------------------------------ in MAIN

; Dopo il titolo, un giro sì e uno no (come sul PC e sul MiSTer: il primo giro sì), l'introduzione;
; se no la classifica. Da title_scene.
.proc story_or_scores
.ifndef NOSTORY                 ; (prova: -Define NOSTORY, l'attract senza la storia, per il golden
    lda st_turn                 ; test contro un riferimento di prima)
    eor #1
    sta st_turn
    beq scores
.else
    jmp scores
.endif
    lda #1
    sta st_attract
    lda #ST_OV_INTRO
    jmp story_enter
scores:
    lda #$ff
    sta ch_hl
    jmp enter_scores
.endproc

; Una scena della storia: A = il suo blocco di codice nella cartuccia (ST_OV_*). Schermo spento;
; nei frame dopo il codice dalla cartuccia, l'avvio della scena, poi i suoi frame (story_scene).
.proc story_enter
    asl a
    asl a
    ora #$80
    sta st_src
    lda #MODE_OFF
    sta sh_mode
    lda #0
    sta sh_enable
    sta st_phase
    lda #ST_STORY
    sta state
    rts
.endproc

; Scena ST_STORY. Nell'attract gettone e Start (uscendo l'interrupt torna quello di sempre: il codice
; a ST_RUN non c'è più, il menu ridisegna lo schermo di testo); poi il primo frame copia il codice
; della scena dalla cartuccia (4 pagine, circa 13.000 cicli), il secondo la avvia (ST_RUN), gli
; altri vanno al suo frame (ST_RUN + 3, che la scena cambia).
.proc story_scene
    lda st_attract
    beq :+
    jsr coin_and_start
    bcs story_off
:   lda st_phase
    bne :+
    inc st_phase
    lda st_src
    sta ef_src+2
    lda #ST_CODE_BANK
    ldx #4
    ldy #>ST_RUN
    jmp ef_copy
:   cmp #1
    bne :+
    inc st_phase
    jmp ST_RUN
:   jmp ST_RUN + 3
.endproc
st_phase: .byte 0               ; 0 da copiare, 1 da avviare, poi la scena
st_src:   .byte 0               ; pagina del blocco di codice nel banco del codice

; Split del raster acceso: story_irq al posto di irq_handler, prima riga A.
.proc story_on
    sta st_line
    sei
    lda #<story_irq
    sta $fffe
    lda #>story_irq
    sta $ffff
    cli
    rts
.endproc

; Split spento: di nuovo irq_handler alla riga 250, alta risoluzione (uscendo dalla storia).
.proc story_off
    lda #0
    sta st_attract
    sei
    lda #<irq_handler
    sta $fffe
    lda #>irq_handler
    sta $ffff
    lda #RASTER_LINE
    sta $d012
    lda #$c8
    sta $d016
    cli
    rts
.endproc

; Interrupt della storia: alla riga st_line - 1 aspetta st_line (vuota) e passa all'alta
; risoluzione; alla riga ST_MC_LINE il multicolor e il frame (come irq_handler, che nel campo girato è un
; altro: qui tutto da sé).
.proc story_irq
    pha
    lda $01                     ; (con qualsiasi $01: nel finale le scritte e le copie sotto l'I/O
    pha                         ; lo spengono)
    lda #$35
    sta $01
    lda $d012
    cmp #RASTER_LINE            ; (anche la 250 di irq_handler, al primo dopo story_on)
    bcs frame
    lda st_line
:   cmp $d012
    bne :-
    lda #$c8
    sta $d016
    lda #ST_MC_LINE
    bne ack                     ; (sempre)
frame:
    lda #$d8
    sta $d016
    inc frame_flag
    inc frame_count
    bne :+
    inc frame_count+1
:   lda st_line
    sec
    sbc #1
ack:
    sta $d012
    lda #$ff
    sta $d019
    pla
    sta $01
    pla
    rti
.endproc
st_line:    .byte 0             ; prima riga di pixel in alta risoluzione
st_attract: .byte 0             ; 1 nell'attract (gettone e Start)

; Un byte della cartuccia da (ptr2),y, nel banco già scritto in EF_BANK, per il blocco della storia nel
; finale: lì (a $F400) con la cartuccia accesa ($01 = $37) c'è la ROM del KERNAL, quindi la lettura
; si fa da qui, sotto $8000. Interrupt spenti da chi chiama; X cambia.
.segment "IRQLOW"
.proc st_peek
    lda #$37
    sta $01
    lda #EF_16K
    sta EF_MODE
    lda (ptr2),y
    ldx #EF_OFF
    stx EF_MODE
    ldx #$35
    stx $01
    rts
.endproc
.assert * <= $8000, error, "storia: le letture dalla cartuccia oltre $8000"
.segment "CODE"

; Le due righe della storia sotto la targa WARNING! (story.json, "warning"; challenge_ui.rs,
; Warning::draw): finiti i tre lampeggi, lettera per lettera, tre ogni cinque frame, la prima
; bianca, la seconda nel viola di OMEGA, nelle righe WL_ROW e WL_ROW + 1. A ogni frame da chc::warn;
; enter_warning azzera wl_pos e wl_acc.
WL_ROW   = 16                   ; sotto la targa (righe 9-13)
WL_A_COL = (40 - ST_WARN_A_LEN) / 2
WL_B_COL = (40 - ST_WARN_B_LEN) / 2
WL_AT    = 3 * 38               ; dopo i tre lampeggi (3 * chc::WARN_P)
.proc warn_lines
    lda ch_elapsed
    cmp #WL_AT
    bcc done
    lda wl_acc
    adc #ST_CHAR_NUM - 1        ; (C = 1)
    cmp #ST_CHAR_DEN
    bcc keep
    sbc #ST_CHAR_DEN
    sta wl_acc
    ldx wl_pos
    cpx #ST_WARN_A_LEN + ST_WARN_B_LEN
    bcs done
    inc wl_pos
    ldy wl_text,x
    lda font_map - 32,y
    cpx #ST_WARN_A_LEN
    bcs b
    sta SCREEN + WL_ROW * 40 + WL_A_COL,x
    lda #COL_WHITE
    sta $d800 + WL_ROW * 40 + WL_A_COL,x
    rts
b:  sta SCREEN + (WL_ROW + 1) * 40 + WL_B_COL - ST_WARN_A_LEN,x
    lda #COL_PURPLE
    sta $d800 + (WL_ROW + 1) * 40 + WL_B_COL - ST_WARN_A_LEN,x
done:
    rts
keep:
    sta wl_acc
    rts
.endproc
wl_text: .byte ST_WARN_A, ST_WARN_B
wl_acc:  .byte 0
wl_pos:  .byte 0

; ------------------------------------------------------------------------------------ cartuccia

; Le routine comuni, a gruppi: ogni blocco di codice prende quelle che gli servono (dopo il suo jmp
; all'avvio e st_frame).

; Schermo della storia e righe di testo.
.macro ST_SCREEN
st_next:   .word 0
; Schermo della storia, in due frame: ora i colori dello schermo e le righe di testo, al frame dopo
; la RAM del colore e la bitmap accesa, con sfondo e bordo neri e lo split alla riga Y; poi i frame
; della scena A/X.
.proc st_screen
    sta st_next
    stx st_next+1
    sty st_line
    lda #0
    tax
:   sta SCREEN2,x
    sta SCREEN2 + $100,x
    sta SCREEN2 + $200,x
    sta SCREEN2 + $300,x
    inx
    bne :-
    jsr st_text_clear
    lda #<screen2
    sta st_frame+1
    lda #>screen2
    sta st_frame+2
    rts
screen2:
    lda #0
    tax
:   sta $d800,x
    sta $d900,x
    sta $da00,x
    sta $db00,x
    inx
    bne :-
    lda #COL_BLACK
    sta sh_bg
    sta sh_brd
    lda #MODE_BITMAP
    sta sh_mode
    lda st_next
    sta st_frame+1
    lda st_next+1
    sta st_frame+2
    lda st_line
    jmp story_on
.endproc

; La bitmap delle righe di testo (22-24) a zero (circa 6.000 cicli).
.proc st_text_clear
    lda #0
    ldx #192 - 1
:   .repeat 5, i
    sta ::BITMAP + ::ST_TEXT_ROW * 320 + i * 192,x
    .endrepeat
    dex
    cpx #$ff
    bne :-
    rts
.endproc
.endmacro

; Pagine dalla cartuccia: st_pages pagine dal banco st_cbank, dalla pagina st_src0, alla pagina
; st_dst0, ST_LOAD_PAGES per frame.
.macro ST_LOAD
st_ld:     .byte 0              ; pagine copiate
st_pages:  .byte 0
st_cbank:  .byte 0
st_src0:   .byte 0
st_dst0:   .byte 0
; Una parte, finché ce n'è: C = 1 a copia finita (anche quando non c'era niente da copiare).
.proc st_load
    lda st_ld
    cmp st_pages
    bcs done
    pha
    clc
    adc st_src0
    sta ef_src+2
    pla
    pha
    clc
    adc st_dst0
    tay
    lda st_cbank
    ldx #ST_LOAD_PAGES
    jsr ef_copy
    pla
    clc
    adc #ST_LOAD_PAGES
    sta st_ld
    cmp st_pages
done:
    rts
.endproc
.endmacro

; Un byte del testo dalla cartuccia (st_tp, poi avanti). Z dal byte. peek: con st_peek (il blocco del
; finale), se no la cartuccia accesa da qui (i blocchi a $C000).
.macro ST_RD peek
st_tp:     .word 0              ; testo: prossimo byte nella cartuccia (banco del codice)
.proc st_rd
    lda st_tp
    sta ptr2
    lda st_tp+1
    sta ptr2+1
    ldy #0
    sei
    lda #ST_CODE_BANK
    sta EF_BANK
.if peek
    jsr st_peek
.else
    lda #$37
    sta $01
    lda #EF_16K
    sta EF_MODE
    lda (ptr2),y
    ldx #EF_OFF
    stx EF_MODE
    ldx #$35
    stx $01
.endif
    cli
    inc st_tp
    bne :+
    inc st_tp+1
:   tax
    rts
.endproc
.endmacro

; Celle a caso (le illustrazioni). peek come in ST_RD.
.macro ST_CL peek
cl_m:    .byte 0                ; celle: 0 ferme, 1 entrano, $80 escono
cl_f:    .byte 0                ; frame delle celle
cl_s:    .word 0                ; LFSR delle celle
cl_bank: .byte 0                ; banco e pagine dei colori delle celle
cl_scr:  .byte 0
cl_cram: .byte 0
cl_dst:  .byte 0                ; pagina dei colori dello schermo
; Le celle escono (verso il nero).
.proc cl_out
    lda #$80
.endproc                        ; (prosegue)
; Le celle partono: A = 1 entrano (dai colori nel banco cl_bank, pagine cl_scr e cl_cram), $80
; escono.
.proc cl_start
    sta cl_m
    lda #0
    sta cl_f
    sta cl_s+1
    lda #1
    sta cl_s
    rts
.endproc

; Un passo delle celle: ST_STEP celle nell'ordine dell'LFSR (a 10 bit, taps $240: tocca 1-1023
; una volta; la cella è il valore - 1, quelle oltre 879 si saltano). Colori dalla cartuccia, con gli
; interrupt spenti (circa 4.000 cicli, nel vblank; con st_peek circa 7.000).
.proc cl_step
    lda cl_m
    bne :+
    rts
:   lda #ST_STEP
    sta v_n
    sei
    lda cl_bank
    sta EF_BANK
.if !peek
    lda #$37
    sta $01
    lda #EF_16K
    sta EF_MODE
.endif
next:
    lsr cl_s+1
    ror cl_s
    bcc :+
    lda cl_s+1
    eor #>$240
    sta cl_s+1
    lda cl_s
    eor #<$240
    sta cl_s
:   lda cl_s
    sec
    sbc #1
    tax
    lda cl_s+1
    sbc #0
    cmp #>ST_CELLS
    bcc ok
    bne next
    cpx #<ST_CELLS
    bcs next
ok:
    stx d1+1
    stx d2+1
    tay
    clc
    adc cl_dst
    sta d1+2
    tya
    adc #>$d800
    sta d2+2
.if peek
    stx ptr2
    tya
    adc cl_scr                  ; (C = 0)
    sta ptr2+1
    lda #0
    bit cl_m
    bmi :+
    tay
    jsr st_peek
:
d1: sta $ffff
    lda ptr2+1
    sec
    sbc cl_scr
    clc
    adc cl_cram
    sta ptr2+1
    lda #0
    bit cl_m
    bmi :+
    tay
    jsr st_peek
:
d2: sta $ffff
.else
    stx s1+1
    stx s2+1
    tya
    adc cl_scr                  ; (C = 0)
    sta s1+2
    tya
    adc cl_cram
    sta s2+2
    lda #0
    bit cl_m
    bmi :+
s1: lda $ffff
:
d1: sta $ffff
    lda #0
    bit cl_m
    bmi :+
s2: lda $ffff
:
d2: sta $ffff
.endif
    dec v_n
    bne next
.if !peek
    lda #EF_OFF
    sta EF_MODE
    lda #$35
    sta $01
.endif
    cli
    inc cl_f
    lda cl_f
    cmp #ST_OUT
    bcc :+
    lda #0
    sta cl_m
:   rts
.endproc
.endmacro

; Testi: lettere dalla cartuccia, scritte nella bitmap (con ST_RD).
.macro ST_TEXTS
t_left:    .byte 0              ; lettere che restano nella riga (0: intestazione)
t_end:     .byte 0              ; testo finito
t_acc:     .byte 0              ; lettere: tre ogni cinque frame
t_color:   .byte 0              ; colore della riga (nibble alto)
t_bm:      .word 0              ; cella della prossima lettera: bitmap
t_sc:      .word 0              ; e colori
st_accent: .byte 7              ; colore delle righe con il colore 0 (il personaggio della scheda)

; Il testo da A/Y (byte basso, alto) nel banco del codice: righe [riga, colonna, colore, lunghezza,
; lettere ASCII], finite da uno 0.
.proc st_text
    sta st_tp
    sty st_tp+1
    lda #0
    sta t_left
    sta t_end
    sta t_acc
    rts
.endproc

; Le lettere del frame: tre ogni cinque frame.
.proc st_type
    lda t_acc
    clc
    adc #ST_CHAR_NUM
    cmp #ST_CHAR_DEN
    bcs :+
    sta t_acc
    rts
:   sbc #ST_CHAR_DEN
    sta t_acc
.endproc                        ; (prosegue: una lettera)
; Una lettera (con l'intestazione della riga, se comincia). C = 1 a testo finito.
.proc st_letter
    lda t_end
    bne finished
    lda t_left
    bne letter
    jsr st_head
    bne letter
    inc t_end
finished:
    sec
    rts
letter:
    jsr st_rd
    tax
    lda font_map - 32,x         ; carattere: glifo a CHARSET + carattere * 8
    jsr st_glyph
    lda t_bm
    sta ptr
    lda t_bm+1
    sta ptr+1
    ldy #0
    tya
    sta (ptr),y                 ; la prima riga vuota (lo split)
    tax
:   iny
    lda (ptr2),y                ; righe 0-6 del glifo nelle righe 1-7
    sta (ptr),y
    cpy #7
    bne :-
    lda t_sc
    sta ptr
    lda t_sc+1
    sta ptr+1
    ldy #0
    lda t_color
    sta (ptr),y
    lda t_bm                    ; avanti di una cella
    clc
    adc #8
    sta t_bm
    bcc :+
    inc t_bm+1
:   inc t_sc
    bne :+
    inc t_sc+1
:   dec t_left
    clc
    rts
.endproc

; ptr2 = il glifo del carattere A, meno 1 (CHARSET + A * 8 - 1: con Y da 1 a 8 le sue righe).
.proc st_glyph
    ldx #0
    stx m_lo
    asl a
    rol m_lo
    asl a
    rol m_lo
    asl a
    rol m_lo
    sec
    sbc #1
    sta ptr2
    lda m_lo
    adc #>CHARSET - 1           ; (C: il prestito)
    sta ptr2+1
    rts
.endproc

; Intestazione della prossima riga del testo: riga (Z = 1 se è lo 0 della fine), colonna, colore
; (0: st_accent), lettere; prepara t_bm, t_sc, t_color, t_left.
.proc st_head
    jsr st_rd                   ; riga
    bne :+
    rts
:   tax
    lda cell_row_lo,x
    sta t_bm
    lda cell_row_hi,x
    sta t_bm+1
    lda row_lo,x
    sta t_sc
    lda row_hi,x
    clc
    adc #>(SCREEN2 - SCREEN)
    sta t_sc+1
    jsr st_rd                   ; colonna
    ldx #0
    stx m_lo
    pha
    clc
    adc t_sc
    sta t_sc
    bcc :+
    inc t_sc+1
:   pla
    asl a                       ; * 8 (fino alla colonna 39: 312)
    rol m_lo
    asl a
    rol m_lo
    asl a
    rol m_lo
    clc
    adc t_bm
    sta t_bm
    lda m_lo
    adc t_bm+1
    sta t_bm+1
    jsr st_rd                   ; colore
    bne :+
    lda st_accent               ; (0: quello della scena)
:   asl a
    asl a
    asl a
    asl a
    sta t_color
    jsr st_rd                   ; lettere
    sta t_left
    lda #1                      ; (Z = 0)
    rts
.endproc
.endmacro

; ------------------------------------------------------------------------------------ introduzione

.segment "STCODE"
.scope st_intro_ov
    jmp intro_init              ; ST_RUN: l'avvio
st_frame:
    jmp intro_frame             ; ST_RUN + 3: un frame (l'operando cambia con la scena)
.assert st_frame = ST_RUN + 3, error, "storia: st_frame fuori posto"
    ST_SCREEN
    ST_LOAD
    ST_RD 0
    ST_CL 0
    ST_TEXTS

st_f:      .byte 0              ; frame della pagina
st_page:   .byte 0
st_img:    .byte 0              ; illustrazione a schermo ($ff nessuna)

; Introduzione: pagine di story.json, poi la classifica.
.proc intro_init
    lda #0
    sta st_page
    sta st_f
    sta cl_m
    lda #$ff
    sta st_img
    lda #ST_BM_PAGES
    sta st_pages
    sta st_ld                   ; (niente da copiare)
    lda #$80
    sta st_src0
    lda #>BITMAP
    sta st_dst0
    lda #ST_SCR_PAGE
    sta cl_scr
    lda #ST_CRAM_PAGE
    sta cl_cram
    lda #>SCREEN2
    sta cl_dst
    jsr math_invalidate         ; (la bitmap copre le tabelle dei quadrati)
    lda #<intro_frame
    ldx #>intro_frame
    ldy #ST_SPLIT
    jmp st_screen
.endproc

.proc intro_frame
    ldx st_page
    lda st_f
    bne run
    ; inizio della pagina: le sue righe; un'illustrazione nuova si copia dal frame dopo (il testo
    ; di prima l'ha già tolto l'uscita), se no via il testo di prima
    lda intro_text_lo,x
    ldy intro_text_hi,x
    jsr st_text
    ldx st_page
    lda intro_img,x
    cmp st_img
    beq :+
    sta st_img
    clc
    adc #ST_BANK
    sta st_cbank
    sta cl_bank
    lda #0
    sta st_ld
    beq next                    ; (sempre)
:   jsr st_text_clear
    jmp next
run:
    jsr cl_step
    lda st_ld                   ; la bitmap: finita la copia, entrano le celle (dal frame dopo)
    cmp st_pages
    bcs :+
    jsr st_load
    bcc :+
    lda #1
    jsr cl_start
:   lda st_f
    cmp #ST_TYPE_AT
    bcc :+
    jsr st_type
:   ; alla fine della pagina l'illustrazione esce, se la prossima è un'altra (o non c'è)
    lda st_f
    cmp #ST_PAGE_FRAMES - ST_OUT
    bne next
    ldx st_page
    lda intro_img+1,x
    cmp st_img
    beq next
    jsr st_text_clear
    jsr cl_out
next:
    inc st_f
    lda st_f
    cmp #ST_PAGE_FRAMES
    bcc done
    lda #0
    sta st_f
    inc st_page
    lda st_page
    cmp #ST_INTRO_PAGES
    bcc done
    ; finita: la classifica (salto: il codice qui sotto sparisce con lo schermo di testo)
    jsr story_off
    lda #$ff
    sta ch_hl
    jmp enter_scores
done:
    rts
.endproc
intro_img: .byte ST_INTRO_IMG, $ff
intro_text_lo: .byte <ST_INTRO0, <ST_INTRO1, <ST_INTRO2, <ST_INTRO3
intro_text_hi: .byte >ST_INTRO0, >ST_INTRO1, >ST_INTRO2, >ST_INTRO3
.assert ST_INTRO_PAGES = 4, error, "introduzione: quattro pagine"
.assert * <= ST_RUN + $3F8, error, "storia: il blocco dell'introduzione oltre $C3F7"
.endscope

; ------------------------------------------------------------------------------------ scheda

; Scheda dell'avversario prima della presentazione (enter_intro), come sul PC (story.rs, CardScene)
; ma su fondo nero: il ritratto multicolor (righe 1-13, colonne 14-24: la bitmap delle righe 0-13,
; poi i colori dello schermo e della RAM del colore, a pagine dalla cartuccia), sotto in alta
; risoluzione (split alla riga 14, vuota) il nome a lettere grandi (righe 15-16), mestiere e casa
; (18, 19) e la frase, lettera per lettera, nelle righe 23-24 (contro il proprio personaggio quella
; della copia di OMEGA). Dura ST_CARD_FRAMES; Start la salta dopo ST_CARD_SKIP. La musica è quella
; della presentazione, che lì continua (sid_song non la fa ripartire).
ST_CARD_SPLIT = 51 + 8 * (ST_CARD_ROW0 + ST_CARD_H)
ST_CARD_BANK  = ST_BANK + ST_CARD_REL
CARD_NAME_ROW = ST_CARD_ROW0 + ST_CARD_H + 1

.segment "STCODE2"
.scope st_card_ov
    jmp card_init
st_frame:
    jmp card_frame
.assert st_frame = ST_RUN + 3, error, "storia: st_frame fuori posto"
    ST_SCREEN
    ST_LOAD
    ST_RD 0
    ST_TEXTS

cd_f:      .byte 0              ; frame della scheda
cd_kind:   .byte 0              ; avversario (OMEGA_KIND per OMEGA)
cd_quote:  .byte 0              ; 0 la sua frase, 1 quella della copia
cd_stage:  .byte 0              ; pezzi copiati (CARD_PIECES), poi 0 nome, 1 mestiere e casa, 2 frase
                                ; ($FF: uscita, a schermo spento)

.proc card_init
    ldy ch_level                ; l'avversario: il tipo del livello, poi OMEGA
    lda #OMEGA_KIND
    cpy #CH_OMEGA
    bcs :+
    lda rung_kind,y
:   sta cd_kind
    tax
    lda kind_col,x
    sta st_accent
    lda ch_side                 ; contro il proprio personaggio la frase della copia di OMEGA
    lsr a
    lsr a
    tay
    lda ch_kinds,y
    ldy #0
    cmp cd_kind
    bne :+
    iny
:   sty cd_quote
    ; il ritratto: banco ST_CARD_BANK + tipo / 2
    lda cd_kind
    lsr a
    clc
    adc #ST_CARD_BANK
    sta st_cbank
    lda #0
    sta cd_f
    sta cd_stage
    jsr card_piece
    lda #SID_SONG_INTRO
    jsr sid_song
    jsr math_invalidate         ; (la bitmap copre le tabelle dei quadrati)
    lda #<card_frame
    ldx #>card_frame
    ldy #ST_CARD_SPLIT
    jmp st_screen
.endproc

; Il prossimo pezzo da copiare (cd_stage): bitmap, colori dello schermo, RAM del colore.
.proc card_piece
    ldx cd_stage
    lda cd_kind
    lsr a
    lda #$80                    ; (pari: il primo del banco)
    bcc :+
    lda #$80 + ST_CARD_PAGES
:   clc
    adc piece_src,x
    sta st_src0
    lda piece_dst,x
    sta st_dst0
    lda piece_n,x
    sta st_pages
    lda #0
    sta st_ld
    rts
.endproc
piece_src: .byte 0, ST_CARD_BM_PAGES, ST_CARD_BM_PAGES + 4
piece_dst: .byte >BITMAP, >SCREEN2, >$d800
piece_n:   .byte ST_CARD_BM_PAGES, 4, 4
CARD_PIECES = 3

.proc card_frame
    lda cd_stage
    bpl :+
    jmp intro_now               ; uscita, a schermo spento da questo frame: la presentazione (salto:
:   cmp #CARD_PIECES            ; il codice qui sparisce)
    bcs show
    jsr st_load
    bcc next
    inc cd_stage
    lda cd_stage
    cmp #CARD_PIECES
    bcs next
    jsr card_piece
    jmp next
show:
    sbc #CARD_PIECES            ; (C = 1)
    bne :+
    jsr card_name               ; il nome, poi mestiere e casa
    ldx cd_kind
    lda fixed_lo,x
    ldy fixed_hi,x
    jsr st_text
    inc cd_stage
    bne next                    ; (sempre)
:   cmp #1
    bne type
    ldx #24                     ; mestiere e casa: al più 24 lettere per frame
:   txa
    pha
    jsr st_letter
    pla
    tax
    bcs quote
    dex
    bne :-
    beq next
quote:
    ldx cd_kind
    lda quote_lo,x
    ldy quote_hi,x
    ldx cd_quote
    beq :+
    lda #<ST_CARD_MIRROR
    ldy #>ST_CARD_MIRROR
:   jsr st_text
    inc cd_stage
    bne next                    ; (sempre)
type:
    lda cd_f
    cmp #ST_CARD_TYPE_AT
    bcc next
    jsr st_type
next:
    inc cd_f
    lda cd_f
    cmp #ST_CARD_FRAMES
    bcs leave
    cmp #ST_CARD_SKIP
    bcc done
    jsr start_pressed
    bcs leave
done:
    rts
leave:
    ; prima un frame a schermo spento: la presentazione copia il suo codice (il VS a KV_RUN, OMEGA
    ; a IN_RUN) a $C400, i colori della scheda ancora a schermo; MODE_OFF vale dall'interrupt della
    ; riga 250 (irq_handler, di nuovo lui), cioè dal frame delle copie
    jsr story_off
    lda #MODE_OFF
    sta sh_mode
    lda #$ff
    sta cd_stage
    rts
.endproc
fixed_lo: .byte <ST_CARD_FIXED0, <ST_CARD_FIXED1, <ST_CARD_FIXED2, <ST_CARD_FIXED3
          .byte <ST_CARD_FIXED4, <ST_CARD_FIXED5, <ST_CARD_FIXED6, <ST_CARD_FIXED7
fixed_hi: .byte >ST_CARD_FIXED0, >ST_CARD_FIXED1, >ST_CARD_FIXED2, >ST_CARD_FIXED3
          .byte >ST_CARD_FIXED4, >ST_CARD_FIXED5, >ST_CARD_FIXED6, >ST_CARD_FIXED7
quote_lo: .byte <ST_CARD_QUOTE0, <ST_CARD_QUOTE1, <ST_CARD_QUOTE2, <ST_CARD_QUOTE3
          .byte <ST_CARD_QUOTE4, <ST_CARD_QUOTE5, <ST_CARD_QUOTE6, <ST_CARD_QUOTE7
quote_hi: .byte >ST_CARD_QUOTE0, >ST_CARD_QUOTE1, >ST_CARD_QUOTE2, >ST_CARD_QUOTE3
          .byte >ST_CARD_QUOTE4, >ST_CARD_QUOTE5, >ST_CARD_QUOTE6, >ST_CARD_QUOTE7
.assert OMEGA_KIND = 7, error, "scheda: OMEGA ottavo"

; Il nome a lettere grandi (righe 15-16, centrato): dal testo ST_CARD_NAMEn (colore, lettere, ASCII:
; giallo, OMEGA viola). Ogni riga del glifo due volte, ogni pixel due volte (exp2 per mezzo byte).
; La lettera si fa in cd_buf (le 4 celle: in alto a sinistra, a destra, in basso a sinistra, a
; destra), poi due copie da 16 byte.
.proc card_name
    ldx cd_kind
    lda name_lo,x
    ldy name_hi,x
    jsr st_text
    jsr st_rd
    sta cd_col
    jsr st_rd
    sta v_n
    asl a
    eor #$ff
    sec
    adc #40
    lsr a                       ; colonna: (40 - 2 * lettere) / 2
    tay
    asl a
    asl a
    asl a
    clc
    adc #<(BITMAP + CARD_NAME_ROW * 320)
    sta ptr
    lda #>(BITMAP + CARD_NAME_ROW * 320)
    adc #0
    sta ptr+1
    ; colori delle due righe
    lda cd_col
    ldx v_n
:   sta SCREEN2 + CARD_NAME_ROW * 40,y
    sta SCREEN2 + CARD_NAME_ROW * 40 + 1,y
    sta SCREEN2 + (CARD_NAME_ROW + 1) * 40,y
    sta SCREEN2 + (CARD_NAME_ROW + 1) * 40 + 1,y
    iny
    iny
    dex
    bne :-
letter:
    jsr st_rd
    tax
    lda font_map - 32,x
    jsr st_glyph                ; (ptr2: il glifo - 1)
    ldy #1
row:
    lda (ptr2),y
    pha
    lsr a
    lsr a
    lsr a
    lsr a
    tax
    lda exp2,x
    ldx idx2 - 1,y              ; le due righe della lettera nel buffer
    sta cd_buf,x
    sta cd_buf + 1,x
    pla
    and #$0f
    tax
    lda exp2,x
    ldx idx2 - 1,y
    sta cd_buf + 8,x
    sta cd_buf + 9,x
    iny
    cpy #9
    bne row
    ldy #15                     ; le celle di sopra, poi quelle di sotto
:   lda cd_buf,y
    sta (ptr),y
    dey
    bpl :-
    lda ptr
    pha
    clc
    adc #<320
    sta ptr
    lda ptr+1
    pha
    adc #>320
    sta ptr+1
    ldy #15
:   lda cd_buf + 16,y
    sta (ptr),y
    dey
    bpl :-
    pla
    sta ptr+1
    pla
    clc
    adc #16                     ; avanti di due celle
    sta ptr
    bcc :+
    inc ptr+1
:   dec v_n
    bne letter
    rts
.endproc
cd_col: .byte 0
cd_buf = BITMAP                 ; (riga di celle 0: nella scheda nera; la presentazione ricarica lì
                                ; il file voce. La riga 21 no: c'è la pagina degli NMI del player)
idx2:   .byte 0, 2, 4, 6, 16, 18, 20, 22    ; riga y del glifo: le righe 2y e 2y + 1 nel buffer
exp2:
    .repeat 16, i
    .byte ((i & 8) * 24) | ((i & 4) * 12) | ((i & 2) * 6) | ((i & 1) * 3)
    .endrepeat
name_lo: .byte <ST_CARD_NAME0, <ST_CARD_NAME1, <ST_CARD_NAME2, <ST_CARD_NAME3
         .byte <ST_CARD_NAME4, <ST_CARD_NAME5, <ST_CARD_NAME6, <ST_CARD_NAME7
name_hi: .byte >ST_CARD_NAME0, >ST_CARD_NAME1, >ST_CARD_NAME2, >ST_CARD_NAME3
         .byte >ST_CARD_NAME4, >ST_CARD_NAME5, >ST_CARD_NAME6, >ST_CARD_NAME7
.assert * <= ST_RUN + $3F8, error, "storia: il blocco della scheda oltre $C3F7"
.endscope

; Prima di ogni presentazione la scheda dell'avversario (sopra), che poi va a intro_now. Da tutti
; quelli che entravano nella presentazione (la sfida tra due no: vs_duel).
.segment "CODE"
.proc enter_intro
    lda #ST_OV_CARD
    jmp story_enter
.endproc

; ------------------------------------------------------------------------------------ nel finale

; Il finale del personaggio (dopo YOU ARE THE PADD WS CHAMPION) e la fine di OMEGA (la spina, poi
; il rack che si spegne: prima delle congratulazioni, solo con OMEGA battuto), parti EP_STORY ed
; EP_UNPLUG di ending.s (story_pf). Il finale ha quasi tutta la RAM da $E000 (codice, la canzone a
; $EC00 e $FB00), quindi come la sfilata (parade.s): la bitmap a $C000-$DF3F (sopra gli schermi, il
; set di caratteri del finale e, sotto l'I/O, gli sprite e il titolo dell'attract), i colori a
; $F000, questo codice a $F400 (5 pagine), l'appoggio a $F900 (dove ci sono i titoli di coda, ENDE,
; o i campioni di YOU WIN e la pagina degli NMI: story_pf li ricopia dopo; la canzone, da $FB00,
; resta). La bitmap delle righe sotto l'I/O passa
; dall'appoggio; le lettere vengono dalla ROM dei caratteri ($01 = $31: le scritture a $D000-$DFFF
; vanno nella RAM; story_irq rimette l'I/O per i suoi registri). Alla fine, a schermo spento: il set
; di caratteri del finale, i suoi glifi (e_glyphs), e dopo il campione gli sprite del programma e il
; titolo dell'attract (qui: e_restore di ending.s a quel punto non c'è più, ci sono le scintille dei
; fuochi). Start nel finale del personaggio: rimesso tutto, il finale si chiude (story_pf).
ST3_RUN   = $F400
ST3_SRC   = $80 + 8             ; terzo blocco del banco del codice
E3_COLORS = $F000
E3_BITMAP = $C000
E3_STAGE  = $F900
ST3_PAGES = 5
E3_D018   = ((E3_COLORS - $C000) / $400) << 4
E3_DIRECT = (>$D000 - >E3_BITMAP) ; pagine della bitmap sopra l'I/O, copiate dirette (16)

.segment "STCODE3"
.scope st_end_ov
    jmp e3_frame                ; ST3_RUN: un frame (story_pf); C = 1 finito, A = 1 se Start
    ST_RD 1
    ST_CL 1

e3_f:     .word 0               ; frame della parte
e3_on:    .byte 0               ; 0 da avviare, 1 la scena, 2 la rimessa a posto
e3_close: .byte 0               ; Start: il finale si chiude dopo la rimessa a posto
e3_r:     .byte 0               ; passi della rimessa a posto
e3_ev:    .byte 0               ; prossimo evento (indice in e3_events)
e3_wait:  .byte 0               ; frame prima delle lettere
e3_ld:    .byte 0               ; pagine della bitmap copiate (28 a copia finita)
e3_st:    .byte 0               ; appoggio pieno
e3_bank:  .byte 0               ; banco dell'illustrazione
t_left:   .byte 0
t_end:    .byte 0
t_acc:    .byte 0
t_color:  .byte 0
t_bm:     .word 0
t_sc:     .word 0
e3_acc:   .byte 0               ; colore delle righe con il colore 0

; Eventi della parte: frame (16 bit), azione, illustrazione, testo (16 bit), frame prima delle
; lettere. Azioni: E3_IMG un'illustrazione con le sue righe (illustrazione $ff: quella del
; personaggio del vincitore, e_win), E3_OUT via righe e celle, E3_DARK il rack spento (celle verso i
; colori spenti, stessa bitmap), E3_END fine.
E3_IMG  = 0
E3_OUT  = 1
E3_DARK = 2
E3_END  = 3
.macro ev frm, act, pic, txt, wt
    .word frm
    .byte act, pic
    .word txt
    .byte wt
.endmacro
e3_events:
    ; la fine di OMEGA
    ev 0, E3_IMG, ST_IMG_OMEGA_PLUG, ST_PLUG, ST_PLUG_TYPE_AT
    ev ST_RACK_AT - ST_OUT, E3_OUT, 0, 0, 0
    ev ST_RACK_AT, E3_IMG, ST_IMG_OMEGA_RACK, ST_RACK, ST_RACK_TYPE_AT
    ev ST_RACK_AT + ST_RACK_OFF_AT, E3_DARK, 0, 0, 0
    ev ST_UNPLUG_FRAMES - ST_OUT, E3_OUT, 0, 0, 0
    ev ST_UNPLUG_FRAMES, E3_END, 0, 0, 0
e3_ending:
    ; il finale del personaggio
    ev 0, E3_IMG, $ff, 0, ST_TYPE_AT
    ev ST_ENDING_FRAMES - ST_OUT, E3_OUT, 0, 0, 0
    ev ST_ENDING_FRAMES, E3_END, 0, 0, 0
E3_EV = 7
.assert e3_ending - e3_events < 256 - 3 * E3_EV, error, "finale: eventi in un byte"

.proc e3_frame
    lda e3_on
    jeq init
    cmp #3
    jeq init2
    cmp #1
    jne e3_restore
    lda #$3b                    ; bitmap a $C000, colori a $F000 (dopo apply_shadows)
    sta $d011
    lda #E3_D018
    sta $d018
    jsr cl_step
    jsr e3_load
    jsr e3_script
    jsr e3_type
    lda e_part                  ; Start nel finale del personaggio (dopo E_SKIP frame): rimesso
    cmp #EP_STORY               ; tutto, il finale si chiude
    bne :+
    lda e3_f+1
    bne start
    lda e3_f
    cmp #E_SKIP
    bcc :+
start:
    jsr champ_start
    bcc :+
    inc e3_close
    jmp e3_end
:   inc e3_f
    bne :+
    inc e3_f+1
:   clc
    rts
init:
    ; la parte: gli eventi dall'inizio (EP_STORY dal finale del personaggio), lo schermo nero
    inc e3_on
    ldx #0
    lda e_part
    cmp #EP_STORY
    bne :+
    ldx #e3_ending - e3_events
:   stx e3_ev
    lda #28
    sta e3_ld
    lda #3                      ; (al frame dopo la seconda metà dell'avvio: init2)
    sta e3_on
    lda #0
    tax
:   sta E3_COLORS,x
    sta E3_COLORS + $100,x
    sta E3_COLORS + $200,x
    sta E3_COLORS + $300,x
    inx
    bne :-
    clc
    rts
init2:
    lda #1
    sta e3_on
    lda #0
    tax
:   sta $d800,x
    sta $d900,x
    sta $da00,x
    sta $db00,x
    inx
    bne :-
    jsr e3_text_clear
    lda #>E3_COLORS
    sta cl_dst
    lda #0
    sta cl_m
    lda #COL_BLACK
    sta sh_bg
    sta sh_brd
    lda #0
    sta sh_enable
    lda #MODE_BITMAP            ; (MODE_BITMAP: apply_shadows non scrive i puntatori degli sprite)
    sta sh_mode
    lda #ST_SPLIT
    jsr story_on
    clc
    rts
.endproc

; Gli eventi del frame e3_f.
.proc e3_script
    ldx e3_ev
    lda e3_events,x
    cmp e3_f
    jne done
    lda e3_events+1,x
    cmp e3_f+1
    jne done
    txa
    clc
    adc #E3_EV
    sta e3_ev
    lda e3_events+2,x
    beq img
    cmp #E3_DARK
    beq dark
    bcs e3_end
    ; via righe e celle
    jsr e3_text_clear
    jmp cl_out
dark:
    lda #ST_SCR_PAGE + 8        ; (i colori del rack spento, dopo quelli accesi: $A4 e $A8)
    sta cl_scr
    lda #ST_CRAM_PAGE + 8
    sta cl_cram
    lda #1
    jmp cl_start
img:
    lda e3_events+3,x           ; illustrazione
    ldy e3_events+4,x           ; testo (byte basso)
    sty st_tp
    ldy e3_events+5,x
    sty st_tp+1
    ldy e3_events+6,x
    sty e3_wait
    cmp #$ff
    bne :+
    ldy e_win                   ; il personaggio del vincitore: la sua illustrazione e le sue righe
    lda end_text_lo,y
    sta st_tp
    lda end_text_hi,y
    sta st_tp+1
    lda kind_col,y
    sta e3_acc
    tya
    clc
    adc #ST_IMG_ENDING_ARCADE
:   clc
    adc #ST_BANK
    sta e3_bank
    sta cl_bank
    lda #ST_SCR_PAGE
    sta cl_scr
    lda #ST_CRAM_PAGE
    sta cl_cram
    lda #0
    sta e3_ld
    sta e3_st
    sta t_left
    sta t_end
    sta t_acc
done:
    rts
.endproc
end_text_lo: .byte <ST_ENDING0, <ST_ENDING1, <ST_ENDING2, <ST_ENDING3, <ST_ENDING4, <ST_ENDING5, <ST_ENDING6
end_text_hi: .byte >ST_ENDING0, >ST_ENDING1, >ST_ENDING2, >ST_ENDING3, >ST_ENDING4, >ST_ENDING5, >ST_ENDING6

; Fine della parte (o Start): la rimessa a posto dal frame dopo, a schermo spento.
.proc e3_end
    lda #2
    sta e3_on
    lda #0
    sta e3_r
    jsr irq_normal              ; (ending.s: lo split spento)
    lda #MODE_OFF
    sta sh_mode
    clc
    rts
.endproc

; La bitmap: le pagine $C0-$CF dirette, quelle sotto l'I/O dall'appoggio (2 pagine dalla cartuccia,
; al frame dopo sotto l'I/O). Finita, le celle entrano.
.proc e3_load
    lda e3_ld
    cmp #ST_BM_PAGES
    bcs done
    ora #$80
    sta ef_src+2
    ldy #>E3_STAGE
    lda e3_ld
    cmp #E3_DIRECT
    bcs stage
    adc #>E3_BITMAP             ; (C = 0)
    tay
copy:
    lda e3_bank
    ldx #2
    jsr ef_copy
    jmp next
stage:
    lda e3_st
    beq :+
    ; l'appoggio sotto l'I/O
    lda #<E3_STAGE
    sta ptr2
    sta ptr
    lda #>E3_STAGE
    sta ptr2+1
    lda e3_ld
    adc #>E3_BITMAP - 1         ; (C = 1)
    sta ptr+1
    jsr e3_put2
    dec e3_st
next:
    lda e3_st                   ; (con l'appoggio pieno la stessa pagina al frame dopo)
    bne done
    inc e3_ld
    inc e3_ld
    lda e3_ld
    cmp #ST_BM_PAGES
    bcc done
    lda #1                      ; (le celle partono al frame dopo)
    jmp cl_start
:   inc e3_st
    bne copy                    ; (sempre: Y = l'appoggio)
done:
    rts
.endproc

; Due pagine da (ptr2) a (ptr) sotto l'I/O.
.proc e3_put2
    lda $01
    pha
    lda #$34
    sta $01
    ldx #2
    ldy #0
:   lda (ptr2),y
    sta (ptr),y
    iny
    bne :-
    inc ptr2+1
    inc ptr+1
    dex
    bne :-
    pla
    sta $01
    rts
.endproc

; Le righe di testo (22-24) a zero, sotto l'I/O.
.proc e3_text_clear
    lda $01
    pha
    lda #$34
    sta $01
    lda #0
    ldx #192 - 1
:   .repeat 5, i
    sta ::E3_BITMAP + ::ST_TEXT_ROW * 320 + i * 192,x
    .endrepeat
    dex
    cpx #$ff
    bne :-
    pla
    sta $01
    rts
.endproc

; Le lettere del frame: dopo e3_wait frame, tre ogni cinque.
.proc e3_type
    lda e3_wait
    beq :+
    dec e3_wait
    rts
:   lda t_end
    bne done
    lda t_acc
    clc
    adc #ST_CHAR_NUM
    cmp #ST_CHAR_DEN
    bcs :+
    sta t_acc
done:
    rts
:   sbc #ST_CHAR_DEN
    sta t_acc
    lda t_left
    bne letter
    ; intestazione della riga: riga (0: fine), colonna, colore (0: e3_acc), lettere
    jsr st_rd
    bne :+
    inc t_end
    rts
:   tax
    lda cell_row_lo,x
    sta t_bm
    lda cell_row_hi,x
    sec
    sbc #>(BITMAP - E3_BITMAP)
    sta t_bm+1
    lda row_lo,x
    sta t_sc
    lda row_hi,x
    clc
    adc #>(E3_COLORS - SCREEN)
    sta t_sc+1
    jsr st_rd                   ; colonna
    pha
    clc
    adc t_sc
    sta t_sc
    bcc :+
    inc t_sc+1
:   pla
    ldx #0
    stx m_lo
    asl a
    rol m_lo
    asl a
    rol m_lo
    asl a
    rol m_lo
    clc
    adc t_bm
    sta t_bm
    lda m_lo
    adc t_bm+1
    sta t_bm+1
    jsr st_rd                   ; colore
    bne :+
    lda e3_acc
:   asl a
    asl a
    asl a
    asl a
    sta t_color
    jsr st_rd                   ; lettere
    sta t_left
letter:
    jsr st_rd                   ; ASCII -> codice dello schermo: il glifo nella ROM dei caratteri
    cmp #64
    bcc :+
    sbc #64
:   ldx #0
    stx m_lo
    asl a
    rol m_lo
    asl a
    rol m_lo
    asl a
    rol m_lo
    sec
    sbc #1
    sta ptr2
    lda m_lo
    adc #>$D000 - 1
    sta ptr2+1                  ; il glifo - 1
    lda t_bm
    sta ptr
    lda t_bm+1
    sta ptr+1
    lda $01
    pha
    sei
    lda #$31                    ; ROM dei caratteri; le scritture sotto l'I/O nella RAM
    sta $01
    ldy #0
    tya
    sta (ptr),y                 ; la prima riga vuota (lo split)
:   iny
    lda (ptr2),y
    sta (ptr),y
    cpy #7
    bne :-
    pla
    sta $01
    cli
    lda t_sc
    sta ptr
    lda t_sc+1
    sta ptr+1
    ldy #0
    lda t_color
    sta (ptr),y
    lda t_bm
    clc
    adc #8
    sta t_bm
    bcc :+
    inc t_bm+1
:   inc t_sc
    bne :+
    inc t_sc+1
:   dec t_left
    rts
.endproc

; Rimessa a posto, a schermo spento, un passo per frame: il set di caratteri del finale (ENDCH, 4
; volte 2 pagine), i suoi glifi (e_glyphs), poi dopo il campione gli sprite del programma e il
; titolo dell'attract sotto l'I/O (8 volte 2 pagine, ognuna dall'appoggio). C = 1 finito, A = 1 se
; il finale si chiude (Start).
.proc e3_restore
    lda e3_r
    cmp #4
    bcs glyphs
    asl a
    pha
    adc #$80 + EPG_CH .mod EPG_BANK     ; (C = 0)
    sta ef_src+2
    pla
    adc #>CHARSET
    tay
    lda #END_BANK + EPG_CH / EPG_BANK
    ldx #2
    jsr ef_copy
    inc e3_r
    lda e3_r
    cmp #4
    bne no
    lda #1                      ; i glifi: prima il font, poi le lettere 2x da capo
    sta e_fix
    lda #0
    sta e_bk
    lda #<(CHARSET + 8 * END_BIG_BASE)
    sta e_bp
    lda #>(CHARSET + 8 * END_BIG_BASE)
    sta e_bp+1
no:
    clc
    rts
glyphs:
    bne under
    jsr e_glyphs
    bcc no
    inc e3_r
    lda e_part                  ; la fine di OMEGA: sprite e titolo li rimette la sfilata (e_io)
    cmp #EP_STORY
    beq no
finished:
    lda e3_close
    sec
    rts
under:
    ; dopo il campione: sprite e titolo, 2 pagine nell'appoggio, poi sotto l'I/O (passi 5-20)
    sbc #5                      ; (C = 1)
    lsr a
    tax
    bcs put
    lda e3_src_page,x
    sta ef_src+2
    lda e3_src_bank,x
    ldx #2
    ldy #>E3_STAGE
    jsr ef_copy
    inc e3_r
    clc
    rts
put:
    lda e3_dst_page,x
    sta ptr+1
    lda #>E3_STAGE
    sta ptr2+1
    lda #0
    sta ptr
    sta ptr2
    jsr e3_put2
    inc e3_r
    lda e3_r
    cmp #5 + 16
    bcc :+
    ; e di nuovo la posa dell'astronave del vincitore per THE END (i fuochi l'avevano messa tra gli
    ; sprite sotto l'I/O; campo girato: la rifà ship_spread)
.ifdef ROTATED
    lda #0
    sta ship_part
.else
    lda e_win
    ldy #0
    jsr pose_now
.endif
    jmp finished
:   clc
    rts
.endproc
e3_src_bank: .byte E_SPR_BANK, E_SPR_BANK, E_SPR_BANK, E_SPR_BANK, PICK_BANK, PICK_BANK, PICK_BANK, PICK_BANK
e3_src_page: .byte E_SPR_PAGE, E_SPR_PAGE + 2, E_SPR_PAGE + 4, E_SPR_PAGE + 6
             .byte TITLE_SRC, TITLE_SRC + 2, TITLE_SRC + 4, TITLE_SRC + 6
e3_dst_page: .byte >SPRITES, >SPRITES + 2, >SPRITES + 4, >SPRITES + 6
             .byte >TITLE_BUF, >TITLE_BUF + 2, >TITLE_BUF + 4, >TITLE_BUF + 6
.assert * <= ST3_RUN + ST3_PAGES * 256 .and E3_STAGE >= ST3_RUN + ST3_PAGES * 256, error, "storia: il blocco del finale sopra l'appoggio"
.endscope
