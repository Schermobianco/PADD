; Sfondo ARCADE del C64: generato da tools/gen_c64_backdrops.py, non modificare.
; Formato e regole nel docstring dello strumento; gli stessi dati in arcade.json.
BG_ARCADE_KIND = 0
BG_ARCADE_COLOR = 7
BG_ARCADE_IMAGES = 32
BG_ARCADE_BANDS = 5
BG_ARCADE_OBJS = 15

bg_arcade_band_y:
    .byte 33, 69, 106, 143, 179
bg_arcade_band_h:
    .byte 21, 21, 21, 21, 21
bg_arcade_obj_band:
    .byte 0, 0, 0, 1, 1, 1, 2, 2, 2, 3, 3, 3, 4, 4, 4
; bit 0 facoltativo, bit 1 xexp, bit 2 yexp, bit 7 acceso
bg_arcade_obj_flags:
    .byte 128, 128, 128, 128, 128, 128, 128, 128, 128, 128, 128, 128, 128, 128, 128
; sprite hardware della cella (5, 6, 7)
bg_arcade_obj_hw:
    .byte 7, 6, 5, 7, 6, 5, 7, 6, 5, 7, 6, 5, 7, 6, 5
bg_arcade_obj_imp:
    .byte 30, 20, 10, 30, 20, 10, 30, 20, 10, 30, 20, 10, 30, 20, 10
; x iniziale come registro del VIC (x + 24), 9 bit
bg_arcade_obj_xreg_lo:
    .byte 61, 120, 119, 85, 137, 82, 78, 76, 32, 209, 44, 118, 231, 163, 12
bg_arcade_obj_xreg_hi:
    .byte 0, 0, 0, 1, 0, 1, 0, 1, 1, 0, 0, 0, 0, 0, 1
bg_arcade_obj_vx_lo:
    .byte 159, 216, 241, 170, 213, 241, 167, 215, 241, 160, 214, 241, 172, 217, 241
bg_arcade_obj_vx_hi:
    .byte 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255
bg_arcade_obj_img:
    .byte 22, 12, 2, 28, 16, 8, 31, 13, 1, 31, 21, 1, 22, 20, 9
bg_arcade_obj_col:
    .byte 7, 12, 11, 7, 12, 11, 7, 12, 11, 7, 12, 11, 7, 12, 11
bg_arcade_obj_wait:
    .byte 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0
BG_ARCADE_GAP = 5
; righe usabili per fascia (span, default h)
bg_arcade_band_span:
    .byte 21, 21, 21, 21, 21
; dy iniziale (righe) e vdy (1/256 di riga per frame, 8.8 con segno)
bg_arcade_obj_dy:
    .byte 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0
bg_arcade_obj_vdy_lo:
    .byte 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0
bg_arcade_obj_vdy_hi:
    .byte 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0
; comportamenti per oggetto (liste del json): vedi il json
