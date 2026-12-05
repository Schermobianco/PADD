; Sfondo OMEGA del C64: generato da tools/gen_c64_backdrops.py, non modificare.
; Formato e regole nel docstring dello strumento; gli stessi dati in omega.json.
BG_OMEGA_KIND = 7
BG_OMEGA_COLOR = 4
BG_OMEGA_IMAGES = 22
BG_OMEGA_BANDS = 4
BG_OMEGA_OBJS = 12

bg_omega_band_y:
    .byte 33, 78, 117, 156
bg_omega_band_h:
    .byte 21, 21, 21, 21
bg_omega_obj_band:
    .byte 0, 0, 0, 1, 1, 1, 2, 2, 2, 3, 3, 3
; bit 0 facoltativo, bit 1 xexp, bit 2 yexp, bit 7 acceso
bg_omega_obj_flags:
    .byte 128, 128, 128, 128, 128, 128, 128, 128, 128, 128, 128, 128
; sprite hardware della cella (5, 6, 7)
bg_omega_obj_hw:
    .byte 7, 6, 5, 7, 6, 5, 7, 6, 5, 7, 6, 5
bg_omega_obj_imp:
    .byte 30, 20, 10, 30, 20, 10, 30, 20, 10, 30, 20, 10
; x iniziale come registro del VIC (x + 24), 9 bit
bg_omega_obj_xreg_lo:
    .byte 75, 217, 48, 124, 148, 224, 201, 27, 51, 124, 148, 224
bg_omega_obj_xreg_hi:
    .byte 0, 0, 1, 0, 0, 0, 0, 0, 1, 0, 0, 0
bg_omega_obj_vx_lo:
    .byte 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0
bg_omega_obj_vx_hi:
    .byte 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0
bg_omega_obj_img:
    .byte 16, 17, 18, 0, 1, 12, 19, 20, 21, 0, 1, 12
bg_omega_obj_col:
    .byte 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16
bg_omega_obj_wait:
    .byte 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0
BG_OMEGA_GAP = 5
; righe usabili per fascia (span, default h)
bg_omega_band_span:
    .byte 40, 34, 34, 44
; dy iniziale (righe) e vdy (1/256 di riga per frame, 8.8 con segno)
bg_omega_obj_dy:
    .byte 3, 6, 10, 0, 0, 0, 4, 9, 9, 0, 0, 0
bg_omega_obj_vdy_lo:
    .byte 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0
bg_omega_obj_vdy_hi:
    .byte 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0
; comportamenti per oggetto (liste del json): vedi il json
