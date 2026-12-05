; Sfondo GUARDIAN del C64: generato da tools/gen_c64_backdrops.py, non modificare.
; Formato e regole nel docstring dello strumento; gli stessi dati in guardian.json.
BG_GUARDIAN_KIND = 6
BG_GUARDIAN_COLOR = 14
BG_GUARDIAN_IMAGES = 5
BG_GUARDIAN_BANDS = 4
BG_GUARDIAN_OBJS = 12

bg_guardian_band_y:
    .byte 34, 73, 112, 151
bg_guardian_band_h:
    .byte 21, 21, 21, 21
bg_guardian_obj_band:
    .byte 0, 0, 0, 1, 1, 1, 2, 2, 2, 3, 3, 3
; bit 0 facoltativo, bit 1 xexp, bit 2 yexp, bit 7 acceso
bg_guardian_obj_flags:
    .byte 128, 128, 128, 128, 128, 128, 128, 128, 128, 128, 128, 128
; sprite hardware della cella (5, 6, 7)
bg_guardian_obj_hw:
    .byte 7, 6, 5, 7, 6, 5, 7, 6, 5, 7, 6, 5
bg_guardian_obj_imp:
    .byte 30, 20, 10, 30, 20, 10, 30, 20, 10, 30, 20, 10
; x iniziale come registro del VIC (x + 24), 9 bit
bg_guardian_obj_xreg_lo:
    .byte 24, 24, 24, 24, 24, 24, 24, 24, 24, 24, 24, 24
bg_guardian_obj_xreg_hi:
    .byte 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0
bg_guardian_obj_vx_lo:
    .byte 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0
bg_guardian_obj_vx_hi:
    .byte 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0
bg_guardian_obj_img:
    .byte 4, 3, 4, 4, 3, 4, 4, 3, 4, 4, 3, 4
bg_guardian_obj_col:
    .byte 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14
bg_guardian_obj_wait:
    .byte 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0
BG_GUARDIAN_GAP = 5
; righe usabili per fascia (span, default h)
bg_guardian_band_span:
    .byte 34, 34, 34, 34
; dy iniziale (righe) e vdy (1/256 di riga per frame, 8.8 con segno)
bg_guardian_obj_dy:
    .byte 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0
bg_guardian_obj_vdy_lo:
    .byte 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0
bg_guardian_obj_vdy_hi:
    .byte 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0
; comportamenti per oggetto (liste del json): vedi il json
