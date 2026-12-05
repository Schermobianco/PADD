; Sfondo TITAN del C64: generato da tools/gen_c64_backdrops.py, non modificare.
; Formato e regole nel docstring dello strumento; gli stessi dati in titan.json.
BG_TITAN_KIND = 1
BG_TITAN_COLOR = 8
BG_TITAN_IMAGES = 32
BG_TITAN_BANDS = 7
BG_TITAN_OBJS = 21

bg_titan_band_y:
    .byte 0, 26, 54, 80, 106, 158, 179
bg_titan_band_h:
    .byte 21, 21, 21, 21, 21, 21, 21
bg_titan_obj_band:
    .byte 0, 0, 0, 1, 1, 1, 2, 2, 2, 3, 3, 3, 4, 4, 4, 5
    .byte 5, 5, 6, 6, 6
; bit 0 facoltativo, bit 1 xexp, bit 2 yexp, bit 7 acceso
bg_titan_obj_flags:
    .byte 128, 128, 128, 128, 128, 128, 128, 128, 128, 128, 128, 128, 128, 128, 128, 128
    .byte 128, 128, 128, 128, 128
; sprite hardware della cella (5, 6, 7)
bg_titan_obj_hw:
    .byte 7, 6, 5, 7, 6, 5, 7, 6, 5, 7, 6, 5, 7, 6, 5, 6
    .byte 7, 5, 6, 7, 5
bg_titan_obj_imp:
    .byte 30, 20, 10, 30, 20, 10, 30, 20, 10, 30, 20, 10, 30, 20, 10, 20
    .byte 30, 10, 20, 30, 10
; x iniziale come registro del VIC (x + 24), 9 bit
bg_titan_obj_xreg_lo:
    .byte 104, 59, 204, 55, 113, 213, 102, 229, 33, 204, 62, 61, 68, 143, 52, 122
    .byte 146, 170, 122, 146, 170
bg_titan_obj_xreg_hi:
    .byte 0, 1, 0, 1, 0, 0, 0, 0, 1, 0, 0, 1, 1, 0, 1, 0
    .byte 0, 0, 0, 0, 0
bg_titan_obj_vx_lo:
    .byte 246, 251, 0, 246, 251, 0, 246, 251, 0, 246, 251, 0, 0, 251, 0, 0
    .byte 0, 0, 0, 0, 0
bg_titan_obj_vx_hi:
    .byte 255, 255, 0, 255, 255, 0, 255, 255, 0, 255, 255, 0, 0, 255, 0, 0
    .byte 0, 0, 0, 0, 0
bg_titan_obj_img:
    .byte 12, 20, 15, 15, 23, 9, 24, 25, 26, 12, 16, 13, 6, 31, 14, 0
    .byte 1, 2, 3, 4, 5
bg_titan_obj_col:
    .byte 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9
    .byte 9, 9, 9, 9, 9
bg_titan_obj_wait:
    .byte 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0
    .byte 0, 0, 0, 0, 0
BG_TITAN_GAP = 5
; righe usabili per fascia (span, default h)
bg_titan_band_span:
    .byte 21, 21, 21, 21, 45, 21, 21
; dy iniziale (righe) e vdy (1/256 di riga per frame, 8.8 con segno)
bg_titan_obj_dy:
    .byte 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 3, 8, 18, 0
    .byte 0, 0, 0, 0, 0
bg_titan_obj_vdy_lo:
    .byte 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0
    .byte 0, 0, 0, 0, 0
bg_titan_obj_vdy_hi:
    .byte 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0
    .byte 0, 0, 0, 0, 0
; 1 se la fascia è a contatto con quella sopra; per oggetto il pair ($FF: nessuno)
bg_titan_band_contact:
    .byte 0, 0, 0, 0, 0, 0, 1
bg_titan_obj_pair:
    .byte 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255
    .byte 255, 255, 15, 16, 17
; comportamenti per oggetto (liste del json): vedi il json
