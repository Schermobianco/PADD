; Sfondo HAMMER del C64: generato da tools/gen_c64_backdrops.py, non modificare.
; Formato e regole nel docstring dello strumento; gli stessi dati in hammer.json.
BG_HAMMER_KIND = 2
BG_HAMMER_COLOR = 2
BG_HAMMER_IMAGES = 32
BG_HAMMER_BANDS = 7
BG_HAMMER_OBJS = 21

bg_hammer_band_y:
    .byte 0, 33, 59, 85, 113, 144, 175
bg_hammer_band_h:
    .byte 21, 21, 21, 21, 21, 21, 21
bg_hammer_obj_band:
    .byte 0, 0, 0, 1, 1, 1, 2, 2, 2, 3, 3, 3, 4, 4, 4, 5
    .byte 5, 5, 6, 6, 6
; bit 0 facoltativo, bit 1 xexp, bit 2 yexp, bit 7 acceso
bg_hammer_obj_flags:
    .byte 128, 128, 128, 128, 128, 128, 128, 128, 128, 128, 128, 128, 128, 128, 128, 128
    .byte 128, 128, 128, 128, 128
; sprite hardware della cella (5, 6, 7)
bg_hammer_obj_hw:
    .byte 7, 6, 5, 7, 6, 5, 7, 6, 5, 7, 6, 5, 7, 6, 5, 7
    .byte 6, 5, 7, 6, 5
bg_hammer_obj_imp:
    .byte 30, 20, 10, 30, 20, 10, 30, 20, 10, 30, 20, 10, 30, 25, 10, 30
    .byte 20, 10, 30, 25, 10
; x iniziale come registro del VIC (x + 24), 9 bit
bg_hammer_obj_xreg_lo:
    .byte 26, 178, 20, 84, 8, 104, 174, 58, 239, 84, 254, 254, 144, 168, 48, 234
    .byte 64, 154, 18, 42, 44
bg_hammer_obj_xreg_hi:
    .byte 0, 0, 1, 0, 1, 0, 0, 1, 0, 0, 0, 0, 0, 0, 1, 0
    .byte 0, 0, 1, 1, 0
bg_hammer_obj_vx_lo:
    .byte 0, 0, 0, 201, 225, 0, 227, 209, 0, 227, 208, 0, 239, 0, 206, 229
    .byte 225, 208, 242, 0, 226
bg_hammer_obj_vx_hi:
    .byte 0, 0, 0, 255, 255, 0, 255, 255, 0, 255, 255, 0, 255, 0, 255, 255
    .byte 255, 255, 255, 0, 255
bg_hammer_obj_img:
    .byte 25, 26, 27, 24, 18, 28, 18, 19, 30, 18, 19, 31, 8, 9, 19, 10
    .byte 18, 19, 0, 1, 18
bg_hammer_obj_col:
    .byte 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2
    .byte 2, 2, 2, 2, 2
bg_hammer_obj_wait:
    .byte 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0
    .byte 0, 0, 0, 0, 0
BG_HAMMER_GAP = 5
; righe usabili per fascia (span, default h)
bg_hammer_band_span:
    .byte 21, 21, 21, 21, 24, 24, 25
; dy iniziale (righe) e vdy (1/256 di riga per frame, 8.8 con segno)
bg_hammer_obj_dy:
    .byte 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 3
    .byte 2, 3, 1, 1, 0
bg_hammer_obj_vdy_lo:
    .byte 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 1, 1
    .byte 1, 1, 1, 0, 1
bg_hammer_obj_vdy_hi:
    .byte 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0
    .byte 0, 0, 0, 0, 0
; comportamenti per oggetto (liste del json): vedi il json
