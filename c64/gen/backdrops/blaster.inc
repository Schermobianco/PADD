; Sfondo BLASTER del C64: generato da tools/gen_c64_backdrops.py, non modificare.
; Formato e regole nel docstring dello strumento; gli stessi dati in blaster.json.
BG_BLASTER_KIND = 4
BG_BLASTER_COLOR = 5
BG_BLASTER_IMAGES = 32
BG_BLASTER_BANDS = 6
BG_BLASTER_OBJS = 18

bg_blaster_band_y:
    .byte 0, 34, 68, 102, 136, 170
bg_blaster_band_h:
    .byte 21, 21, 21, 21, 21, 21
bg_blaster_obj_band:
    .byte 0, 0, 0, 1, 1, 1, 2, 2, 2, 3, 3, 3, 4, 4, 4, 5
    .byte 5, 5
; bit 0 facoltativo, bit 1 xexp, bit 2 yexp, bit 7 acceso
bg_blaster_obj_flags:
    .byte 128, 128, 128, 128, 128, 128, 128, 128, 128, 128, 128, 128, 128, 128, 128, 128
    .byte 128, 128
; sprite hardware della cella (5, 6, 7)
bg_blaster_obj_hw:
    .byte 7, 6, 5, 5, 6, 7, 6, 7, 5, 6, 7, 5, 7, 6, 5, 7
    .byte 6, 5
bg_blaster_obj_imp:
    .byte 30, 20, 10, 10, 20, 30, 20, 30, 10, 20, 30, 10, 30, 20, 10, 30
    .byte 20, 10
; x iniziale come registro del VIC (x + 24), 9 bit
bg_blaster_obj_xreg_lo:
    .byte 118, 40, 214, 114, 138, 162, 229, 253, 229, 68, 92, 68, 197, 78, 51, 120
    .byte 236, 51
bg_blaster_obj_xreg_hi:
    .byte 0, 1, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 0, 0, 1, 0
    .byte 0, 0
bg_blaster_obj_vx_lo:
    .byte 0, 0, 0, 226, 0, 0, 241, 0, 0, 244, 0, 0, 0, 0, 0, 0
    .byte 0, 0
bg_blaster_obj_vx_hi:
    .byte 0, 0, 0, 255, 0, 0, 255, 0, 0, 255, 0, 0, 0, 0, 0, 0
    .byte 0, 0
bg_blaster_obj_img:
    .byte 16, 31, 23, 0, 1, 2, 6, 7, 11, 6, 7, 11, 25, 31, 19, 13
    .byte 19, 20
bg_blaster_obj_col:
    .byte 12, 12, 12, 11, 11, 5, 11, 11, 10, 11, 11, 10, 12, 12, 12, 12
    .byte 12, 12
bg_blaster_obj_wait:
    .byte 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0
    .byte 0, 0
BG_BLASTER_GAP = 5
; righe usabili per fascia (span, default h)
bg_blaster_band_span:
    .byte 29, 29, 29, 29, 29, 29
; dy iniziale (righe) e vdy (1/256 di riga per frame, 8.8 con segno)
bg_blaster_obj_dy:
    .byte 7, 3, 4, 8, 8, 8, 4, 4, 4, 7, 7, 7, 4, 7, 6, 7
    .byte 4, 2
bg_blaster_obj_vdy_lo:
    .byte 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0
    .byte 0, 0
bg_blaster_obj_vdy_hi:
    .byte 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0
    .byte 0, 0
; comportamenti per oggetto (liste del json): vedi il json
