; Sfondo RUSH del C64: generato da tools/gen_c64_backdrops.py, non modificare.
; Formato e regole nel docstring dello strumento; gli stessi dati in rush.json.
BG_RUSH_KIND = 5
BG_RUSH_COLOR = 3
BG_RUSH_IMAGES = 27
BG_RUSH_BANDS = 6
BG_RUSH_OBJS = 18

bg_rush_band_y:
    .byte 0, 34, 68, 102, 136, 170
bg_rush_band_h:
    .byte 21, 21, 21, 21, 21, 21
bg_rush_obj_band:
    .byte 0, 0, 0, 1, 1, 1, 2, 2, 2, 3, 3, 3, 4, 4, 4, 5
    .byte 5, 5
; bit 0 facoltativo, bit 1 xexp, bit 2 yexp, bit 7 acceso
bg_rush_obj_flags:
    .byte 128, 128, 128, 128, 128, 128, 128, 128, 128, 128, 128, 128, 128, 128, 128, 128
    .byte 128, 128
; sprite hardware della cella (5, 6, 7)
bg_rush_obj_hw:
    .byte 7, 6, 5, 7, 6, 5, 7, 6, 5, 7, 6, 5, 7, 6, 5, 7
    .byte 6, 5
bg_rush_obj_imp:
    .byte 30, 20, 10, 30, 20, 10, 30, 20, 10, 30, 20, 10, 30, 20, 10, 30
    .byte 20, 10
; x iniziale come registro del VIC (x + 24), 9 bit
bg_rush_obj_xreg_lo:
    .byte 66, 22, 222, 23, 24, 101, 88, 7, 242, 82, 212, 132, 34, 38, 0, 21
    .byte 73, 144
bg_rush_obj_xreg_hi:
    .byte 1, 0, 0, 0, 1, 0, 1, 0, 0, 0, 0, 0, 1, 0, 1, 0
    .byte 1, 0
bg_rush_obj_vx_lo:
    .byte 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0
    .byte 0, 0
bg_rush_obj_vx_hi:
    .byte 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0
    .byte 0, 0
bg_rush_obj_img:
    .byte 18, 18, 24, 12, 18, 18, 6, 6, 12, 3, 9, 9, 9, 9, 15, 15
    .byte 15, 21
bg_rush_obj_col:
    .byte 6, 6, 6, 3, 3, 6, 3, 3, 6, 3, 3, 6, 3, 3, 6, 3
    .byte 3, 6
bg_rush_obj_wait:
    .byte 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0
    .byte 0, 0
BG_RUSH_GAP = 5
; righe usabili per fascia (span, default h)
bg_rush_band_span:
    .byte 29, 29, 29, 29, 29, 29
; dy iniziale (righe) e vdy (1/256 di riga per frame, 8.8 con segno)
bg_rush_obj_dy:
    .byte 8, 5, 7, 7, 8, 3, 1, 5, 6, 0, 4, 2, 2, 6, 2, 3
    .byte 5, 1
bg_rush_obj_vdy_lo:
    .byte 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0
    .byte 0, 0
bg_rush_obj_vdy_hi:
    .byte 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0
    .byte 0, 0
; comportamenti per oggetto (liste del json): vedi il json
