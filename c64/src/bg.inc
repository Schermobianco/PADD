; Sfondi animati del C64 (campo orizzontale): indirizzi comuni al programma (src/bg.s), al motore
; (src/bgeng.s), ai temi (src/bg/<tema>.s), alla cartuccia (tools/make_crt.py) e al generatore
; della geometria (tools/gen_c64_bgtheme.py). Specifica e contratto: .claude/notes/c64-sfondi.md.
;
; Cartuccia: un banco per tema, BG_BANK0 + tipo (ROMH, modo a 16K): le 32 immagini, il blocco che
; dopo GO va in RAM, il codice del motore e del tema che gira dalla ROM. Il titolo dell'attract,
; che le immagini coprono sotto l'I/O, torna dal banco BG_TBANK.

BG_BANK0    = 17                ; banco del tema di tipo k: BG_BANK0 + k (ROMH)
BG_TBANK    = 25                ; la copia del titolo dell'attract e la routine che lo rimette
BG_IMG      = $A000             ; nella ROMH del banco del tema: le 32 immagini (blocchi 96-127)
BG_BLKSRC   = $A800             ; il blocco della RAM
BG_ROM      = $AB00             ; il codice in ROM: chiamate con Y = funzione (BG_FN_*)
BG_ROM_END  = $C000
BG_FN_LOAD  = 0                 ; dopo GO: una pagina del blocco, poi l'accensione
BG_FN_PLAN  = 1                 ; a fine frame, finito il programma: il piano
BG_FN_MORE  = 2                 ; il resto del piano, passato il cambio di racchetta (BG_SUB)
BG_FN_STOP  = 3                 ; lo spegnimento (bg_run fuori dalla partita, ef_copy: bg_ef)
BG_FN_EF    = 4                 ; ef_copy in partita: spegne solo se la copia scrive dove sta lo sfondo
BG_FN_POP   = 5                 ; a inizio frame (bg_rcopy): la catena delle fasce a comparsa chieste
BG_CHUNK    = $1800             ; nel file %O.bg: per tipo il blocco (BG_RAM_PAGES pagine) e la ROM

; RAM, dopo GO, al posto di GO (libera dopo GO in tutte le partite della scalata, OMEGA compresa):
; ingressi delle fasce, corpi, tabelle, l'aggancio al ciclo del programma e lo spegnimento
BG_RAM      = $FC00
BG_RAM_PAGES = 3                ; fino a $FEFF (sopra $FEA7 nulla che serva dopo GO: la riga 24
                                ; della bitmap dell'attract)
BG_MAXB     = 8                 ; fasce al più
; RAM, dopo GO, al posto del player delle voci (libera in partita: ogni partita della scalata lo
; ricarica, kv_reload; bg_start mette VOICE_COUNT a RTS perché chi lo vuole prima lo ricarichi):
; il codice che rimette gli sprite del gioco (lo copia bg_load dalla ROM) e i suoi dati
BG_X        = $EB20             ; (il codice fino a $EBFF, bgeng.s lo controlla)
SPR_BLOCKS  = $D800             ; immagini dello sfondo: blocchi 96-127 sotto l'I/O

; bg_on (IRQLOW, video.s): righe concesse alle fasce, che frame_yield toglie al lavoro solo
; cosmetico (0: sfondo spento)
; (tarati con il banco, tappa 4: oltre 45 il lavoro ceduto torna nei frame pesanti dopo)
.ifdef NTSC
BG_YIELD    = 30                ; bg_on a sfondo acceso: righe cedute dal lavoro cosmetico
.else
BG_YIELD    = 30
.endif

; RAM visibile anche con la ROM della cartuccia accesa ($01 = $36: RAM a $0000-$9FFF e
; $C000-$CFFF): la ROM legge solo da qui e dalla pagina zero
BG_CALL     = $031A             ; chiamata alla ROM, 23 byte (all'avvio, da title_unpack: vettori
                                ; del KERNAL che il programma non usa)
BG_CALL_BANK = BG_CALL + 1      ; il banco della chiamata (operando)
; gli sprite 5, 6, 7 del gioco nel frame dopo, visti dall'ultimo piano (le celle cedute, T_W; le
; scrive la ROM, bg_wplan, e il programma, bg_skipc; le leggono tutti e due)
BG_SY       = $0331             ; (3) le loro Y: vettori LOAD e SAVE del KERNAL, dopo BG_CALL (mai
                                ; usati: il programma non chiama il KERNAL)
BG_PEN      = $0312             ; sh_enable & $E0 (dopo LOWCODE: il vettore USR del BASIC, spento)
BG_TW       = BG_RAM            ; T_W, celle cedute per fascia (BG_MAXB byte): in testa al blocco
                                ; (bgeng.s), lo stesso indirizzo in tutti i temi
BG_KIRQ     = $C7C6             ; interrupt con il KERNAL acceso, 25 byte (coda di SMCODE, libera
                                ; dopo READY: lo mette l'accensione)
; variabili dello sfondo (coda di SMCODE dopo BG_KIRQ, e $C3E8-$C3F7 dopo lo schermo)
BG_V1       = $C7E0             ; 32 byte, dall'accensione
BG_V2       = $C3E8             ; 16 byte, a 0 all'avvio (title_unpack)
BG_IMGP     = BG_V2 + 1        ; pagine delle immagini copiate prima di READY (8: tutte; a 0 a
                                ; ogni inizio partita, begin_match)
BG_WZ       = BG_V2 + 2        ; non 0: qualche cella ceduta in T_W (bg_wplan, bg_skipc)
BG_STEP     = BG_V2 + 3         ; passi dell'avvio fatti (7: nessuno; 8: la prima metà delle
                                ; celle del tema; 9: tutte; 10: e gli ingressi)
BG_TH1      = BG_V2 + 4         ; un byte del tema che resta da un frame all'altro
BG_LDP      = BG_V2 + 12        ; pezzi del blocco e di BG_X già copiati (64 byte l'uno)
BG_STOPP    = BG_V2 + 13        ; non 0: partita finita, lo spegnimento a inizio del frame dopo (bg_rcopy)
BG_REFIX    = $40               ; in BG_STOPP: catena delle fasce fuori passo, timer fermo (bg_fr): a
                                ; inizio frame riparte (bg_rcopy, bg_frst)
BG_FC       = BG_V2 + 14        ; frame dell'ultimo piano (il tempo del tema)
BG_EFP      = BG_V2 + 5         ; la prima pagina di destinazione di ef_copy (bg_ef, per la ROM)
BG_SUB      = BG_V2 + 6         ; bit 7: piano fermo prima di un cambio di racchetta (la sua tappa
                                ; in BG_T), da riprendere dal passo nei bit 0-2
BG_RL       = BG_V2 + 7         ; riga del prossimo cambio a metà racchetta (o dell'interrupt del frame)
; per il tema, in più di BG_TV e BG_TH1 (da mettere a posto in th_init):
BG_TX0      = BG_V2             ; un byte
BG_TX1      = BG_V2 + 15        ; un byte (non nei temi con la fascia a contatto: lì è BG_CTS)
BG_CTS      = BG_TX1            ; la copia di T_SL[BG_CT - 2] per bg_ctpl (la ROM non legge il
                                ; blocco: con $01 = $36 lì c'è il KERNAL)
BG_HIT      = BG_V2 + 8         ; con BG_LATCH_HIT (nel .inc del tema): EV_HIT di un colpo non ancora
BG_HITX     = BG_V2 + 9         ; (2) visto dal tema (0: nessuno; lo azzera il tema), ball_x e
BG_HITY     = BG_V2 + 11        ; ball_y (parte intera) di quel colpo; senza, 4 byte del tema
; bg_flags (HIBSS, video.s; sotto il KERNAL, che le altre schermate non coprono: lo legge solo il
; programma): bit 7 il titolo dell'attract sotto l'I/O è coperto dalle immagini (bg_title lo
; rimette, una pagina alla volta: i bit 2-4 le pagine già rimesse), bit 6 GO è coperto dal blocco
; in RAM (bg_prep lo rimette prima del conto dopo, una pagina per frame: i bit 0-1 le pagine già
; rimesse)
BGF_TITLE   = $80
BGF_GO      = $40
BGF_TPAGE   = $04
.assert BG_RAM_PAGES <= 3, error, "sfondi: pagine di GO in due bit"
BG_LV       = BG_V1             ; (8) per fascia: le celle cedute del piano (bg_wplan, poi in T_W)
BG_TV       = BG_V1 + 16        ; (16) variabili del tema
BG_TV2      = BG_V1 + 8         ; del tema nei temi senza fasce a comparsa (fino a BG_TV compresa)
; con le fasce a comparsa: la richiesta del tema (bit K: accese le parti a comparsa della fascia K,
; da th_tick) e le parti accese nella catena in uso (dal motore, a inizio frame)
BG_POPW     = BG_V1 + 8
BG_POPU     = BG_V1 + 9

; pagina zero, solo durante il pianificatore (temporanee del programma, libere a frame finito: gli
; interrupt non le usano)
BG_CY       = $07               ; (3) Y degli sprite 5, 6, 7 del gioco (registri ombra sotto la
                                ; ROM: le copia bg_run; m_b...); $0A e $0B liberi
BG_RKY      = $0C               ; (2) Y delle racchette sinistra e destra se fuori casa, se no 0
                                ; (bg_rkcalc; m_p + 2, m_p + 3)
BG_PY       = $0E               ; (2) Y delle racchette (registri ombra, per il contatto; m_p + 4,
                                ; m_p + 5)
BG_CTF      = $10               ; contatto non piazzato a inizio piano: si riprova alle zone (m_p + 6)
BG_U0       = $B9               ; (4) del motore (bg_load: sorgente e destinazione della copia;
                                ; ptr, ptr2)
BG_U1       = $BA
BG_U2       = $BB
BG_U3       = $BC
BG_T        = $26               ; temporanee del motore (r_t...)
BG_T2       = $27               ; temporanea del tema
BG_K        = $2A               ; (t0, t1, t2, t_start, t_rel: temporanee della logica)
BG_T3       = $2B
BG_T4       = $2C
BG_TZ       = $30               ; (4) del tema, fino a $33
