; Sfondo TWIST del C64: generato da tools/gen_c64_backdrops.py, non modificare.
; Formato e regole nel docstring dello strumento; gli stessi dati in twist.json.
BG_TWIST_KIND = 3
BG_TWIST_COLOR = 4
BG_TWIST_IMAGES = 32
BG_TWIST_BANDS = 7
BG_TWIST_OBJS = 21

bg_twist_band_y:
    .byte 0, 37, 67, 95, 123, 151, 179
bg_twist_band_h:
    .byte 21, 21, 21, 21, 21, 21, 21
bg_twist_obj_band:
    .byte 0, 0, 0, 1, 1, 1, 2, 2, 2, 3, 3, 3, 4, 4, 4, 5
    .byte 5, 5, 6, 6, 6
; bit 0 facoltativo, bit 1 xexp, bit 2 yexp, bit 7 acceso
bg_twist_obj_flags:
    .byte 128, 128, 128, 128, 128, 128, 128, 128, 128, 128, 128, 128, 128, 128, 128, 128
    .byte 128, 128, 128, 128, 128
; sprite hardware della cella (5, 6, 7)
bg_twist_obj_hw:
    .byte 7, 6, 5, 6, 7, 5, 7, 6, 5, 7, 6, 5, 7, 6, 5, 7
    .byte 6, 5, 7, 6, 5
bg_twist_obj_imp:
    .byte 30, 20, 10, 20, 30, 10, 30, 20, 10, 30, 20, 10, 30, 20, 10, 30
    .byte 20, 10, 30, 20, 10
; x iniziale come registro del VIC (x + 24), 9 bit
bg_twist_obj_xreg_lo:
    .byte 33, 165, 35, 228, 252, 20, 61, 130, 57, 127, 51, 36, 99, 249, 60, 29
    .byte 138, 220, 3, 86, 171
bg_twist_obj_xreg_hi:
    .byte 0, 0, 1, 0, 0, 1, 1, 0, 0, 0, 1, 0, 0, 0, 1, 1
    .byte 0, 0, 1, 0, 0
bg_twist_obj_vx_lo:
    .byte 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0
    .byte 0, 0, 0, 0, 0
bg_twist_obj_vx_hi:
    .byte 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0
    .byte 0, 0, 0, 0, 0
bg_twist_obj_img:
    .byte 18, 19, 20, 0, 1, 2, 22, 21, 29, 27, 25, 31, 25, 31, 30, 30
    .byte 26, 23, 31, 29, 24
bg_twist_obj_col:
    .byte 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4
    .byte 4, 4, 4, 4, 4
bg_twist_obj_wait:
    .byte 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0
    .byte 0, 0, 0, 0, 0
BG_TWIST_GAP = 5
; righe usabili per fascia (span, default h)
bg_twist_band_span:
    .byte 21, 21, 21, 21, 21, 21, 21
; dy iniziale (righe) e vdy (1/256 di riga per frame, 8.8 con segno)
bg_twist_obj_dy:
    .byte 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0
    .byte 0, 0, 0, 0, 0
bg_twist_obj_vdy_lo:
    .byte 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0
    .byte 0, 0, 0, 0, 0
bg_twist_obj_vdy_hi:
    .byte 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0
    .byte 0, 0, 0, 0, 0
; comportamenti per oggetto (liste del json): vedi il json
