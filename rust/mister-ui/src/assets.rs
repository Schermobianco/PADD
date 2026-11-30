//! Generato da tools/gen_mister_ui.py: non modificare a mano.
//! Codici del font 8x8 e immagini della ROM grafica dello schermo a oggetti.

use crate::Img;

/// Codice del font di ogni carattere ASCII (quelli che mancano diventano spazi; 0x7F è "©").
pub const FONT_MAP: [u8; 128] = [
    36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36,
    36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36,
    36, 40, 41, 42, 43, 44, 45, 46, 47, 48, 49, 37, 50, 51, 38, 52,
    0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 53, 54, 55, 56, 57, 58,
    59, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24,
    25, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 60, 61, 62, 63, 64,
    65, 66, 67, 68, 69, 70, 71, 72, 73, 74, 75, 76, 77, 78, 79, 80,
    81, 82, 83, 84, 85, 86, 87, 88, 39, 89, 90, 91, 92, 93, 94, 95,
];
/// Codice di "©".
pub const CODE_COPY: u8 = 95;
/// Colonne con l'inchiostro di ogni codice del font (bit 7 = colonna 0): le lettere delle
/// scritte animate sono gruppi di colonne accese, come `verilog_letters` di gen_attract_assets.py.
pub const FONT_COLS: [u8; 256] = [
    254, 126, 254, 254, 254, 254, 254, 254, 254, 254, 254, 254, 254, 254, 254, 254,
    254, 254, 126, 254, 254, 126, 254, 254, 254, 254, 254, 254, 254, 126, 254, 254,
    254, 254, 126, 254, 0, 126, 48, 254, 56, 108, 254, 254, 254, 254, 48, 60,
    120, 254, 112, 126, 254, 48, 112, 124, 254, 124, 254, 254, 60, 254, 120, 124,
    254, 24, 254, 254, 254, 254, 254, 126, 254, 254, 126, 124, 254, 126, 254, 254,
    254, 254, 254, 126, 254, 126, 254, 126, 254, 254, 254, 60, 24, 120, 254, 255,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
];

pub const IMG_LOGO: Img = Img { base: 0, w: 152, h: 51, bpp_sh: 0, stride_sh: 3 };
pub const IMG_WS: Img = Img { base: 408, w: 22, h: 8, bpp_sh: 0, stride_sh: 0 };
pub const IMG_NEXT: Img = Img { base: 416, w: 62, h: 10, bpp_sh: 0, stride_sh: 1 };
pub const IMG_SCORE_0: Img = Img { base: 436, w: 22, h: 22, bpp_sh: 0, stride_sh: 0 };
pub const IMG_SCORE_1: Img = Img { base: 458, w: 22, h: 22, bpp_sh: 0, stride_sh: 0 };
pub const IMG_SCORE_2: Img = Img { base: 480, w: 22, h: 22, bpp_sh: 0, stride_sh: 0 };
pub const IMG_SCORE_3: Img = Img { base: 502, w: 22, h: 22, bpp_sh: 0, stride_sh: 0 };
pub const IMG_SCORE_4: Img = Img { base: 524, w: 22, h: 22, bpp_sh: 0, stride_sh: 0 };
pub const IMG_SCORE_5: Img = Img { base: 546, w: 22, h: 22, bpp_sh: 0, stride_sh: 0 };
pub const IMG_SCORE_6: Img = Img { base: 568, w: 22, h: 22, bpp_sh: 0, stride_sh: 0 };
pub const IMG_SCORE_7: Img = Img { base: 590, w: 22, h: 22, bpp_sh: 0, stride_sh: 0 };
pub const IMG_SCORE_8: Img = Img { base: 612, w: 22, h: 22, bpp_sh: 0, stride_sh: 0 };
pub const IMG_SCORE_9: Img = Img { base: 634, w: 22, h: 22, bpp_sh: 0, stride_sh: 0 };
pub const IMG_ICON_0: Img = Img { base: 656, w: 9, h: 9, bpp_sh: 0, stride_sh: 0 };
pub const IMG_ICON_1: Img = Img { base: 665, w: 9, h: 9, bpp_sh: 0, stride_sh: 0 };
pub const IMG_ICON_2: Img = Img { base: 674, w: 9, h: 9, bpp_sh: 0, stride_sh: 0 };
pub const IMG_ICON_3: Img = Img { base: 683, w: 9, h: 9, bpp_sh: 0, stride_sh: 0 };
pub const IMG_ICON_4: Img = Img { base: 692, w: 9, h: 9, bpp_sh: 0, stride_sh: 0 };
pub const IMG_ICON_5: Img = Img { base: 701, w: 9, h: 9, bpp_sh: 0, stride_sh: 0 };
pub const IMG_ICON_6: Img = Img { base: 710, w: 9, h: 9, bpp_sh: 0, stride_sh: 0 };
pub const IMG_ICON_7: Img = Img { base: 719, w: 9, h: 9, bpp_sh: 0, stride_sh: 0 };
pub const IMG_CHALLENGER: Img = Img { base: 728, w: 192, h: 38, bpp_sh: 2, stride_sh: 5 };
pub const IMG_PERFECT: Img = Img { base: 1944, w: 114, h: 25, bpp_sh: 2, stride_sh: 4 };
pub const IMG_NAME_ARCADE: Img = Img { base: 2344, w: 58, h: 15, bpp_sh: 2, stride_sh: 3 };
pub const IMG_NAME_TITAN: Img = Img { base: 2464, w: 44, h: 26, bpp_sh: 2, stride_sh: 3 };
pub const IMG_NAME_HAMMER: Img = Img { base: 2672, w: 80, h: 16, bpp_sh: 2, stride_sh: 4 };
pub const IMG_NAME_TWIST: Img = Img { base: 2928, w: 46, h: 20, bpp_sh: 2, stride_sh: 3 };
pub const IMG_NAME_BLASTER: Img = Img { base: 3088, w: 86, h: 14, bpp_sh: 2, stride_sh: 4 };
pub const IMG_NAME_RUSH: Img = Img { base: 3312, w: 50, h: 14, bpp_sh: 2, stride_sh: 3 };
pub const IMG_NAME_GUARDIAN: Img = Img { base: 3424, w: 77, h: 14, bpp_sh: 2, stride_sh: 4 };
pub const IMG_WARNING: Img = Img { base: 3648, w: 192, h: 38, bpp_sh: 2, stride_sh: 5 };
pub const IMG_NAME_OMEGA: Img = Img { base: 4864, w: 80, h: 33, bpp_sh: 2, stride_sh: 4 };
pub const IMG_PAD_PREVIEW_0: Img = Img { base: 5392, w: 15, h: 33, bpp_sh: 3, stride_sh: 2 };
pub const IMG_PAD_PREVIEW_1: Img = Img { base: 5524, w: 22, h: 49, bpp_sh: 3, stride_sh: 3 };
pub const IMG_PAD_PREVIEW_2: Img = Img { base: 5916, w: 19, h: 41, bpp_sh: 3, stride_sh: 3 };
pub const IMG_PAD_PREVIEW_3: Img = Img { base: 6244, w: 22, h: 41, bpp_sh: 3, stride_sh: 3 };
pub const IMG_PAD_PREVIEW_4: Img = Img { base: 6572, w: 27, h: 45, bpp_sh: 3, stride_sh: 3 };
pub const IMG_PAD_PREVIEW_5: Img = Img { base: 6932, w: 34, h: 35, bpp_sh: 3, stride_sh: 4 };
pub const IMG_PAD_PREVIEW_6: Img = Img { base: 7492, w: 17, h: 33, bpp_sh: 3, stride_sh: 3 };
pub const IMG_PAD_PLAIN_3: Img = Img { base: 7756, w: 15, h: 41, bpp_sh: 3, stride_sh: 2 };
pub const IMG_PAD_PLAIN_5: Img = Img { base: 7920, w: 17, h: 35, bpp_sh: 3, stride_sh: 3 };
pub const IMG_PICK_NET: Img = Img { base: 8200, w: 2, h: 160, bpp_sh: 0, stride_sh: 0 };
pub const IMG_CAP_FRAME: Img = Img { base: 8360, w: 12, h: 12, bpp_sh: 0, stride_sh: 0 };
pub const IMG_VS1: Img = Img { base: 8372, w: 32, h: 23, bpp_sh: 2, stride_sh: 2 };
pub const IMG_VS2: Img = Img { base: 8464, w: 64, h: 46, bpp_sh: 2, stride_sh: 3 };
pub const IMG_VS3: Img = Img { base: 8832, w: 96, h: 69, bpp_sh: 2, stride_sh: 4 };
pub const IMG_STREAK_32: Img = Img { base: 9936, w: 63, h: 41, bpp_sh: 2, stride_sh: 3 };
pub const IMG_STREAK_18: Img = Img { base: 10264, w: 71, h: 26, bpp_sh: 2, stride_sh: 4 };
pub const IMG_STREAK_28: Img = Img { base: 10680, w: 66, h: 37, bpp_sh: 2, stride_sh: 4 };
pub const IMG_HT_SPRITE_0: Img = Img { base: 13132, w: 32, h: 32, bpp_sh: 2, stride_sh: 2 };
pub const IMG_HT_SPRITE_1: Img = Img { base: 13260, w: 32, h: 32, bpp_sh: 2, stride_sh: 2 };
pub const IMG_HT_SPRITE_2: Img = Img { base: 13388, w: 32, h: 32, bpp_sh: 2, stride_sh: 2 };
pub const IMG_HT_SPRITE_3: Img = Img { base: 13516, w: 32, h: 32, bpp_sh: 2, stride_sh: 2 };
pub const IMG_HT_SPRITE_4: Img = Img { base: 13644, w: 32, h: 32, bpp_sh: 2, stride_sh: 2 };
pub const IMG_HT_SPRITE_5: Img = Img { base: 13772, w: 32, h: 32, bpp_sh: 2, stride_sh: 2 };
pub const IMG_HT_SPRITE_6: Img = Img { base: 13900, w: 32, h: 32, bpp_sh: 2, stride_sh: 2 };
pub const IMG_HT_SPRITE_7: Img = Img { base: 14028, w: 32, h: 32, bpp_sh: 2, stride_sh: 2 };
pub const IMG_HT_SPRITE_8: Img = Img { base: 14156, w: 32, h: 32, bpp_sh: 2, stride_sh: 2 };
pub const IMG_HT_SPRITE_9: Img = Img { base: 14284, w: 32, h: 32, bpp_sh: 2, stride_sh: 2 };
pub const IMG_HT_ARROW: Img = Img { base: 14412, w: 5, h: 7, bpp_sh: 0, stride_sh: 0 };
pub const IMG_PT_SMALL_ARCADE: Img = Img { base: 17409, w: 32, h: 32, bpp_sh: 2, stride_sh: 2 };
pub const IMG_PT_SMALL_TITAN: Img = Img { base: 17537, w: 32, h: 32, bpp_sh: 2, stride_sh: 2 };
pub const IMG_PT_SMALL_HAMMER: Img = Img { base: 17665, w: 32, h: 32, bpp_sh: 2, stride_sh: 2 };
pub const IMG_PT_SMALL_TWIST: Img = Img { base: 17793, w: 32, h: 32, bpp_sh: 2, stride_sh: 2 };
pub const IMG_PT_SMALL_BLASTER: Img = Img { base: 17921, w: 32, h: 32, bpp_sh: 2, stride_sh: 2 };
pub const IMG_PT_SMALL_RUSH: Img = Img { base: 18049, w: 32, h: 32, bpp_sh: 2, stride_sh: 2 };
pub const IMG_PT_SMALL_GUARDIAN: Img = Img { base: 18177, w: 32, h: 32, bpp_sh: 2, stride_sh: 2 };
pub const IMG_PT_SMALL_OMEGA: Img = Img { base: 18305, w: 32, h: 32, bpp_sh: 2, stride_sh: 2 };
// immagini nella DDR3: `base` è la parola nel file paddws_gfx.rom; si disegnano dopo averle
// copiate nella finestra (`Win`)
pub const IMG_PT_BIG_ARCADE: Img = Img { base: 0, w: 88, h: 104, bpp_sh: 2, stride_sh: 0 };
pub const IMG_PT_BIG_TITAN: Img = Img { base: 1144, w: 88, h: 104, bpp_sh: 2, stride_sh: 0 };
pub const IMG_PT_BIG_HAMMER: Img = Img { base: 2288, w: 88, h: 104, bpp_sh: 2, stride_sh: 0 };
pub const IMG_PT_BIG_TWIST: Img = Img { base: 3432, w: 88, h: 104, bpp_sh: 2, stride_sh: 0 };
pub const IMG_PT_BIG_BLASTER: Img = Img { base: 4576, w: 88, h: 104, bpp_sh: 2, stride_sh: 0 };
pub const IMG_PT_BIG_RUSH: Img = Img { base: 5720, w: 88, h: 104, bpp_sh: 2, stride_sh: 0 };
pub const IMG_PT_BIG_GUARDIAN: Img = Img { base: 6864, w: 88, h: 104, bpp_sh: 2, stride_sh: 0 };
pub const IMG_PT_BIG_OMEGA: Img = Img { base: 8008, w: 88, h: 104, bpp_sh: 2, stride_sh: 0 };
pub const IMG_PT_MID_ARCADE: Img = Img { base: 9152, w: 64, h: 72, bpp_sh: 2, stride_sh: 3 };
pub const IMG_PT_MID_ARCADE_DEFEATED: Img = Img { base: 9728, w: 64, h: 72, bpp_sh: 2, stride_sh: 3 };
pub const IMG_PT_MID_TITAN: Img = Img { base: 10304, w: 64, h: 72, bpp_sh: 2, stride_sh: 3 };
pub const IMG_PT_MID_TITAN_DEFEATED: Img = Img { base: 10880, w: 64, h: 72, bpp_sh: 2, stride_sh: 3 };
pub const IMG_PT_MID_HAMMER: Img = Img { base: 11456, w: 64, h: 72, bpp_sh: 2, stride_sh: 3 };
pub const IMG_PT_MID_HAMMER_DEFEATED: Img = Img { base: 12032, w: 64, h: 72, bpp_sh: 2, stride_sh: 3 };
pub const IMG_PT_MID_TWIST: Img = Img { base: 12608, w: 64, h: 72, bpp_sh: 2, stride_sh: 3 };
pub const IMG_PT_MID_TWIST_DEFEATED: Img = Img { base: 13184, w: 64, h: 72, bpp_sh: 2, stride_sh: 3 };
pub const IMG_PT_MID_BLASTER: Img = Img { base: 13760, w: 64, h: 72, bpp_sh: 2, stride_sh: 3 };
pub const IMG_PT_MID_BLASTER_DEFEATED: Img = Img { base: 14336, w: 64, h: 72, bpp_sh: 2, stride_sh: 3 };
pub const IMG_PT_MID_RUSH: Img = Img { base: 14912, w: 64, h: 72, bpp_sh: 2, stride_sh: 3 };
pub const IMG_PT_MID_RUSH_DEFEATED: Img = Img { base: 15488, w: 64, h: 72, bpp_sh: 2, stride_sh: 3 };
pub const IMG_PT_MID_GUARDIAN: Img = Img { base: 16064, w: 64, h: 72, bpp_sh: 2, stride_sh: 3 };
pub const IMG_PT_MID_GUARDIAN_DEFEATED: Img = Img { base: 16640, w: 64, h: 72, bpp_sh: 2, stride_sh: 3 };
pub const IMG_PT_MID_OMEGA: Img = Img { base: 17216, w: 64, h: 72, bpp_sh: 2, stride_sh: 3 };
pub const IMG_PT_MID_OMEGA_DEFEATED: Img = Img { base: 17792, w: 64, h: 72, bpp_sh: 2, stride_sh: 3 };
pub const IMG_PT_MID_OMEGA_LOCKED: Img = Img { base: 18368, w: 64, h: 72, bpp_sh: 2, stride_sh: 3 };
pub const IMG_SHIP_ARCADE: Img = Img { base: 18944, w: 160, h: 90, bpp_sh: 2, stride_sh: 0 };
pub const IMG_SHIP_TITAN: Img = Img { base: 20744, w: 160, h: 90, bpp_sh: 2, stride_sh: 0 };
pub const IMG_SHIP_HAMMER: Img = Img { base: 22544, w: 160, h: 90, bpp_sh: 2, stride_sh: 0 };
pub const IMG_SHIP_TWIST: Img = Img { base: 24344, w: 160, h: 90, bpp_sh: 2, stride_sh: 0 };
pub const IMG_SHIP_BLASTER: Img = Img { base: 26144, w: 160, h: 90, bpp_sh: 2, stride_sh: 0 };
pub const IMG_SHIP_RUSH: Img = Img { base: 27944, w: 160, h: 90, bpp_sh: 2, stride_sh: 0 };
pub const IMG_SHIP_GUARDIAN: Img = Img { base: 29744, w: 160, h: 90, bpp_sh: 2, stride_sh: 0 };
/// Finestra della DDR3 nello spazio delle immagini: base e parole (ui_render.v).
pub const WIN_BASE: u16 = 32768;
pub const WIN_WORDS: u16 = 5184;
/// Parole del file paddws_gfx.rom.
pub const DDR_WORDS: u32 = 31544;

/// Attract (assets/attract/attract.json, come pong_attract.vh).
pub mod at {
    pub const BOOT_X: i32 = 40;
    pub const BOOT_Y: i32 = 60;
    pub const BOOT_STEP: i32 = 14;
    pub const BOOT_GRID_FROM: i32 = 228;
    pub const BOOT_LINE_RECIP: i32 = 2185;
    pub const STRIPE_START_STEP: i32 = 12;
    pub const SLIDE_LAST: i32 = 42;
    pub const STRIPE_H: i32 = 12;
    pub const LOGO_X: i32 = 82;
    pub const LOGO_Y: i32 = 94;
    pub const WIPE_FRAMES: i32 = 84;
    pub const FLASH_FRAMES: i32 = 3;
    pub const WS_X: i32 = 241;
    pub const WS_Y: i32 = 136;
    pub const LABEL_Y: i32 = 172;
    pub const CREDIT_Y: i32 = 204;
    pub const COPYRIGHT_Y: i32 = 222;
    pub const LABEL_FROM: i32 = 54;
    pub const BLINK_ON: i32 = 37;
    pub const DEMO_LABEL_Y: i32 = 112;
    pub const GAME_OVER_Y: i32 = 112;
    pub const WINNER_Y: i32 = 132;
    pub const STRIPE_ROWS: [i32; 3] = [96, 115, 134];
    pub const NEXT_X: i32 = 127;
    pub const NEXT_Y: i32 = 166;
    pub const NEXT_PITCH: i32 = 18;
    pub const NEXT_START: i32 = 15;
    pub const NEXT_STEP: i32 = 8;
    pub const NEXT_LETTER_FRAMES: i32 = 24;
    pub const NEXT_LINE_X: i32 = 158;
    pub const NEXT_LINE_Y: i32 = 181;
    pub const NEXT_LINE_H: i32 = 2;
    pub const NEXT_LINE_START: i32 = 54;
    pub const NEXT_LINE_FRAMES: i32 = 22;
    pub const NEXT_AMP: [u8; 12] = [9, 5, 3, 2, 1, 0, 0, 0, 0, 0, 0, 0];
    pub const NEXT_PRESENT: [u16; 12] = [30, 50, 70, 89, 109, 128, 148, 168, 187, 207, 227, 246];
    pub const NEXT_NOISE: [u8; 256] = [165, 77, 202, 24, 37, 48, 187, 29, 109, 19, 44, 222, 214, 35, 123, 46, 217, 30, 63, 114, 31, 203, 25, 113, 23, 68, 148, 214, 73, 60, 157, 92, 52, 96, 190, 49, 32, 30, 105, 254, 218, 160, 238, 232, 185, 153, 127, 92, 124, 41, 153, 253, 175, 229, 147, 37, 60, 214, 84, 175, 77, 250, 215, 20, 39, 160, 174, 179, 254, 233, 35, 47, 138, 242, 33, 31, 158, 228, 145, 197, 177, 11, 236, 181, 86, 59, 252, 30, 111, 147, 66, 126, 203, 200, 254, 41, 85, 229, 205, 142, 70, 220, 142, 212, 183, 194, 118, 77, 42, 90, 77, 118, 119, 6, 248, 93, 134, 144, 2, 74, 214, 189, 163, 64, 27, 233, 200, 203, 204, 201, 53, 246, 205, 31, 97, 34, 106, 225, 83, 56, 174, 26, 52, 0, 77, 51, 186, 13, 36, 106, 192, 76, 129, 177, 186, 242, 62, 59, 249, 238, 245, 247, 159, 43, 73, 52, 175, 135, 245, 82, 11, 105, 185, 75, 13, 152, 46, 133, 187, 85, 182, 114, 168, 114, 99, 122, 205, 116, 102, 252, 182, 14, 14, 143, 241, 132, 99, 176, 228, 178, 186, 41, 112, 52, 116, 240, 100, 172, 104, 247, 0, 245, 176, 43, 61, 198, 102, 244, 91, 222, 170, 44, 202, 237, 205, 43, 81, 87, 65, 14, 77, 238, 74, 242, 179, 79, 67, 10, 7, 52, 71, 222, 99, 108, 14, 128, 108, 149, 123, 166, 132, 214, 67, 31, 181, 234];
    pub const NEXT_LINE_HALF: [u8; 22] = [10, 19, 27, 34, 41, 47, 52, 56, 60, 64, 66, 69, 71, 72, 74, 74, 75, 76, 76, 76, 76, 76];
    pub const BOOT_LINES: [&[u8]; 6] = [b"PADD WS  V4.8", b"", b"RAM ........ OK", b"ROM ........ OK", b"VIDEO 240P .. OK", b"AUDIO ...... OK"];
    pub const STRIPE_LEFT_END: [i32; 43] = [0, 8, 15, 22, 29, 35, 40, 45, 50, 55, 58, 62, 65, 68, 71, 73, 75, 76, 78, 78, 78, 78, 78, 78, 78, 78, 78, 78, 78, 78, 78, 78, 78, 78, 78, 77, 77, 76, 76, 76, 75, 75, 75];
    pub const STRIPE_RIGHT_START: [i32; 43] = [320, 312, 304, 296, 290, 283, 277, 272, 267, 263, 258, 255, 251, 248, 246, 243, 241, 239, 238, 238, 238, 238, 238, 238, 238, 238, 238, 238, 238, 238, 238, 238, 238, 238, 238, 238, 239, 240, 240, 240, 241, 241, 241];
}

/// Sfondo spaziale (tools/gen_mister_ui.py, `space_consts`).
pub mod space {
    pub const STARS: usize = 36;
    pub const PHASE: [u8; 36] = [145, 82, 79, 141, 254, 236, 177, 87, 224, 250, 156, 79, 209, 209, 18, 152, 42, 207, 226, 69, 54, 2, 128, 47, 180, 43, 67, 38, 199, 29, 254, 132, 65, 134, 252, 33];
    pub const COS: [i8; 36] = [127, -94, 11, 77, -125, 107, -33, -59, 119, -117, 54, 38, -110, 124, -73, -16, 97, -127, 90, -6, -81, 126, -104, 28, 63, -121, 115, -49, -43, 112, -123, 69, 22, -100, 127, -86];
    pub const SIN: [i8; 36] = [0, -86, 127, -101, 22, 68, -123, 113, -44, -48, 115, -121, 64, 27, -104, 126, -82, -5, 90, -127, 98, -17, -73, 124, -110, 39, 53, -117, 120, -59, -32, 107, -125, 78, 10, -93];
    pub const POW15: [u16; 256] = [0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 3, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7, 8, 8, 9, 9, 10, 10, 11, 11, 12, 13, 13, 14, 15, 15, 16, 16, 17, 18, 19, 19, 20, 21, 21, 22, 23, 24, 24, 25, 26, 27, 27, 28, 29, 30, 31, 32, 32, 33, 34, 35, 36, 37, 38, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 49, 49, 50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 63, 64, 65, 66, 67, 68, 69, 70, 71, 72, 73, 74, 75, 77, 78, 79, 80, 81, 82, 83, 84, 86, 87, 88, 89, 90, 92, 93, 94, 95, 96, 97, 99, 100, 101, 102, 104, 105, 106, 107, 109, 110, 111, 112, 114, 115, 116, 117, 119, 120, 121, 123, 124, 125, 127, 128, 129, 131, 132, 133, 135, 136, 137, 139, 140, 141, 143, 144, 145, 147, 148, 150, 151, 152, 154, 155, 157, 158, 159, 161, 162, 164, 165, 167, 168, 170, 171, 172, 174, 175, 177, 178, 180, 181, 183, 184, 186, 187, 189, 190, 192, 193, 195, 196, 198, 199, 201, 203, 204, 206, 207, 209, 210, 212, 213, 215, 217, 218, 220, 221, 223, 224, 226, 228, 229, 231, 233, 234, 236, 237, 239, 241, 242, 244, 246, 247, 249, 250, 252, 254, 255, 257, 259, 260, 262, 264, 266, 267, 269, 271, 272, 274, 276, 277, 279, 281, 283, 284, 286, 288, 290, 291, 293, 295, 296, 298];
    pub const ROLL: [i8; 64] = [0, 3, 6, 9, 12, 15, 17, 20, 22, 24, 26, 27, 29, 30, 30, 31, 31, 31, 30, 30, 29, 27, 26, 24, 22, 20, 17, 15, 12, 9, 6, 3, 0, -3, -6, -9, -12, -15, -17, -20, -22, -24, -26, -27, -29, -30, -30, -31, -31, -31, -30, -30, -29, -27, -26, -24, -22, -20, -17, -15, -12, -9, -6, -3];
    pub const SHOOT_FRAMES: i32 = 46;
    /// Una stella cadente: frame di partenza nel ciclo, partenza dal centro, coseno e seno x 256 della
    /// direzione, lunghezza del percorso, scia (indice di IMG_STREAK) e specchio della scia in x e in y.
    pub struct Shot {
        pub start: i32,
        pub x0: i32,
        pub y0: i32,
        pub dx: i32,
        pub dy: i32,
        pub length: i32,
        pub streak: usize,
        pub flip_x: bool,
        pub flip_y: bool,
    }
    pub const SHOOTING: [Shot; 5] = [
        Shot { start: 41, x0: -63, y0: -116, dx: 217, dy: 136, length: 210, streak: 0, flip_x: false, flip_y: false },
        Shot { start: 246, x0: 77, y0: -116, dx: -217, dy: 136, length: 210, streak: 0, flip_x: true, flip_y: false },
        Shot { start: 440, x0: -193, y0: -78, dx: 243, dy: 79, length: 240, streak: 1, flip_x: false, flip_y: false },
        Shot { start: 635, x0: 192, y0: -106, dx: -243, dy: 79, length: 240, streak: 1, flip_x: true, flip_y: false },
        Shot { start: 840, x0: -43, y0: 85, dx: 226, dy: -120, length: 210, streak: 2, flip_x: false, flip_y: true },
    ];
}
/// Cifre dei punteggi (22x22), dalla 0 alla 9.
pub const IMG_SCORE: [Img; 10] = [IMG_SCORE_0, IMG_SCORE_1, IMG_SCORE_2, IMG_SCORE_3, IMG_SCORE_4, IMG_SCORE_5, IMG_SCORE_6, IMG_SCORE_7, IMG_SCORE_8, IMG_SCORE_9];

/// Misure del gioco (mister/rtl/gen/pong_params.vh) e scritte di NEXT (tools/gen_next_assets.py).
pub mod game {
    /// altezza in pixel delle racchette di ogni tipo (PaddleKind)
    pub const KIND_H: [i32; 7] = [32, 48, 40, 40, 44, 34, 32];
    pub const PW: i32 = 4;
    pub const BLASTER_SHOTS: i32 = 6;
    /// lato delle capsule in partita (e nella scelta dei bonus)
    pub const CAP: i32 = 12;
    pub const BONUS_NAMES: [&[u8]; 8] = [b"TELEPORT", b"SMASH", b"SLOW", b"CURVE", b"GHOST", b"SUPER", b"STEER", b"BULLET"];
    pub const KIND_NAMES: [&[u8]; 7] = [b"ARCADE", b"TITAN", b"HAMMER", b"TWIST", b"BLASTER", b"RUSH", b"GUARDIAN"];
    pub const KIND_TAGS: [&[u8]; 7] = [b"MORE BONUSES", b"TALL BUT SLOW", b"POWER SHOTS", b"TILTS WITH SPEED", b"SHOOTS CAPSULES", b"LONG DASH", b"FIVE-PIECE WALL"];
    pub const MOVE_NAMES: [&[u8]; 2] = [b"STRAIGHT SHOT", b"RISING STRIKE"];
    /// GUARDIAN: prima colonna di ogni lettera del nome disegnato
    pub const GUARDIAN_X: [i32; 8] = [0, 10, 20, 30, 40, 51, 60, 70];
    /// BLASTER (in corsivo): lettera j dalla colonna BLASTER_X0 + BLASTER_STEP j, riga v spostata di
    /// BLASTER_SLANT[v]
    pub const BLASTER_X0: i32 = 22;
    pub const BLASTER_STEP: i32 = 9;
    pub const BLASTER_LETTERS: i32 = 7;
    pub const BLASTER_SLANT: [i32; 14] = [4, 4, 3, 3, 3, 2, 2, 2, 1, 1, 1, 0, 0, 0];
    pub const BLASTER_CX0: i32 = 27;
    /// seno in Q8 (sin_q8 di pong_next.vh)
    pub const SIN_Q8: [i32; 64] = [0, 25, 50, 74, 98, 121, 142, 162, 181, 198, 213, 226, 237, 245, 251, 255, 256, 255, 251, 245, 237, 226, 213, 198, 181, 162, 142, 121, 98, 74, 50, 25, 0, -25, -50, -74, -98, -121, -142, -162, -181, -198, -213, -226, -237, -245, -251, -255, -256, -255, -251, -245, -237, -226, -213, -198, -181, -162, -142, -121, -98, -74, -50, -25];
}

/// HOW TO PLAY (mister/rtl/gen/pong_howto.vh e i suoi file).
pub mod howto {
    pub const TEXT_ROWS: i32 = 92;
    pub const SPRITES: i32 = 10;
    pub const SKIP_Y0: i32 = 228;
    pub const SKIP_Y1: i32 = 235;
    pub const BOX0_Y: i32 = 42;
    pub const BOX1_Y: i32 = 112;
    pub const CY0: i32 = 86;
    pub const CY1: i32 = 156;
    pub const AX: i32 = 11;
    pub const AY: i32 = 16;
    pub const SLOT_W: i32 = 26;
    pub const JOY_S0: i32 = 30;
    pub const JOY_S1: i32 = 64;
    pub const JOY_S2: i32 = 98;
    pub const JOY_A: i32 = 146;
    pub const KNOB_S0: i32 = 30;
    pub const KNOB_S1: i32 = 64;
    pub const KNOB_A: i32 = 112;
    pub const ARROW_DX: i32 = 15;
    pub const LEG_CY: i32 = 205;
    pub const LEG_X0: i32 = 22;
    pub const LEG_X1: i32 = 88;
    pub const LEG_X2: i32 = 170;
    /// prima parola delle righe delle scritte (20 parole per riga; la riga 92 è vuota)
    pub const TEXT_BASE: u32 = 11272;
    /// riga delle scritte di ogni riga dello schermo, per controllo (joystick, paddle, spinner)
    pub const ROWS: [[u8; 240]; 3] = [
        [92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 0, 1, 2, 3, 4, 5, 6, 92, 92, 92, 92, 92, 92, 92, 7, 8, 9, 10, 11, 12, 13, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 14, 15, 16, 17, 18, 19, 20, 92, 92, 92, 92, 92, 92, 92, 21, 22, 23, 24, 25, 26, 27, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 28, 29, 30, 31, 32, 33, 34, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 35, 36, 37, 38, 39, 40, 41, 92, 92, 92, 92, 92, 92, 92, 42, 43, 44, 45, 46, 47, 48, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 28, 29, 30, 31, 32, 33, 34, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 49, 50, 51, 52, 53, 54, 55, 56, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 57, 58, 59, 60, 61, 62, 63, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 64, 65, 66, 67, 68, 69, 70, 92, 92, 92, 92, 92],
        [92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 0, 1, 2, 3, 4, 5, 6, 92, 92, 92, 92, 92, 92, 92, 71, 72, 73, 74, 75, 76, 77, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 14, 15, 16, 17, 18, 19, 20, 92, 92, 92, 92, 92, 92, 92, 21, 22, 23, 24, 25, 26, 27, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 78, 79, 80, 81, 82, 83, 84, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 35, 36, 37, 38, 39, 40, 41, 92, 92, 92, 92, 92, 92, 92, 42, 43, 44, 45, 46, 47, 48, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 78, 79, 80, 81, 82, 83, 84, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 49, 50, 51, 52, 53, 54, 55, 56, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 57, 58, 59, 60, 61, 62, 63, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 64, 65, 66, 67, 68, 69, 70, 92, 92, 92, 92, 92],
        [92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 0, 1, 2, 3, 4, 5, 6, 92, 92, 92, 92, 92, 92, 92, 85, 86, 87, 88, 89, 90, 91, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 14, 15, 16, 17, 18, 19, 20, 92, 92, 92, 92, 92, 92, 92, 21, 22, 23, 24, 25, 26, 27, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 78, 79, 80, 81, 82, 83, 84, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 35, 36, 37, 38, 39, 40, 41, 92, 92, 92, 92, 92, 92, 92, 42, 43, 44, 45, 46, 47, 48, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 78, 79, 80, 81, 82, 83, 84, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 49, 50, 51, 52, 53, 54, 55, 56, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 57, 58, 59, 60, 61, 62, 63, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 64, 65, 66, 67, 68, 69, 70, 92, 92, 92, 92, 92],
    ];
}

/// Racchette fuori dalla partita: immagine, prima colonna t (0 = retro del corpo) e prima riga r.
pub mod pads {
    use crate::Img;
    pub const PREVIEW: [(Img, i32, i32); 7] = [
        (Img { base: 5392, w: 15, h: 33, bpp_sh: 3, stride_sh: 2 }, -11, 0),
        (Img { base: 5524, w: 22, h: 49, bpp_sh: 3, stride_sh: 3 }, -18, 0),
        (Img { base: 5916, w: 19, h: 41, bpp_sh: 3, stride_sh: 3 }, -15, 0),
        (Img { base: 6244, w: 22, h: 41, bpp_sh: 3, stride_sh: 3 }, -12, 0),
        (Img { base: 6572, w: 27, h: 45, bpp_sh: 3, stride_sh: 3 }, -21, 0),
        (Img { base: 6932, w: 34, h: 35, bpp_sh: 3, stride_sh: 4 }, -30, 0),
        (Img { base: 7492, w: 17, h: 33, bpp_sh: 3, stride_sh: 3 }, -13, 0),
    ];
    pub const PLAIN: [(Img, i32, i32); 7] = [
        (Img { base: 5392, w: 15, h: 33, bpp_sh: 3, stride_sh: 2 }, -11, 0),
        (Img { base: 5524, w: 22, h: 49, bpp_sh: 3, stride_sh: 3 }, -18, 0),
        (Img { base: 5916, w: 19, h: 41, bpp_sh: 3, stride_sh: 3 }, -15, 0),
        (Img { base: 7756, w: 15, h: 41, bpp_sh: 3, stride_sh: 2 }, -11, 0),
        (Img { base: 6572, w: 27, h: 45, bpp_sh: 3, stride_sh: 3 }, -21, 0),
        (Img { base: 7920, w: 17, h: 35, bpp_sh: 3, stride_sh: 3 }, -13, 0),
        (Img { base: 7492, w: 17, h: 33, bpp_sh: 3, stride_sh: 3 }, -13, 0),
    ];
    /// Colori dei valori 1..=33 dei pixel (a partire da pal::PADS + 1).
    pub const PAL: [u32; 33] = [
        0xFFFFFF, 0xD4D6E0, 0xB4B4B4, 0xE2E2E6, 0x5C5C62, 0x34343C, 0x000000, 0xFFD225,
        0x30303A, 0x0B2428, 0x16484F, 0x206C77, 0xFFD21E, 0x997E12, 0xFFE683, 0xE67828,
        0x8A4818, 0xF1B589, 0xE62828, 0x8A1818, 0xF18989, 0x9646C8, 0x5A2A78, 0xC599E1,
        0x46BE46, 0x2A722A, 0x99DB99, 0x3CC8DC, 0x247884, 0x94E1EC, 0x5A96FF, 0x365A99,
        0xA4C5FF,
    ];
    /// I tre toni dei segni di OMEGA, nel suo viola; in PADS_OMEGA stanno a ogni terzo posto da MARKS_AT.
    pub const OMEGA_MARKS: [u32; 3] = [0xE040FF, 0x862699, 0xEE96FF];
    /// Primo dei colori dei segni dei tipi in PAL (indice da 0: il valore del pixel meno uno).
    pub const MARKS_AT: usize = 12;
}

/// Finale della scalata (mister/rtl/gen/pong_ending.vh e i suoi file).
pub mod ending {
    pub const LEN0: i32 = 210;
    pub const LEN1: i32 = 540;
    pub const LEN2: i32 = 540;
    pub const LEN3: i32 = 420;
    pub const LEN4: i32 = 1526;
    pub const LEN5: i32 = 270;
    pub const TOTAL: i32 = 3506;
    pub const YOU_WIN_AT: i32 = 60;
    pub const SKIP_AFTER: i32 = 30;
    pub const BEAT: i32 = 30;
    pub const SCORE_COUNT: i32 = 180;
    pub const BONUS_END: i32 = 240;
    pub const TOTAL_AT: i32 = 270;
    pub const FLASH0: i32 = 30;
    pub const FLASH5: i32 = 40;
    pub const TEXT_ROWS: i32 = 299;
    pub const TEXT_BYTES: i32 = 11960;
    pub const MAP_SIZE: i32 = 833;
    pub const FW_SIZE: i32 = 11812;
    pub const GLYPH_H: i32 = 8;
    pub const CELL: i32 = 8;
    pub const STRIP_ROW0: i32 = 0;
    pub const STAMP_ROW0: i32 = 8;
    pub const STAMP_W: i32 = 76;
    pub const STAMP_H: i32 = 26;
    pub const DIG_X0: i32 = 199;
    pub const PARADE_X0: i32 = 8;
    pub const PARADE_DX: i32 = 80;
    pub const PARADE_W: i32 = 64;
    pub const PARADE_H: i32 = 72;
    pub const PARADE_ROW0: i32 = 44;
    pub const PARADE_ROW1: i32 = 132;
    pub const PARADE_NAME0: i32 = 120;
    pub const PARADE_NAME1: i32 = 208;
    pub const PARADE_STAMP_UP: i32 = 14;
    pub const WIN0_TOP: i32 = 106;
    pub const WIN0_H: i32 = 36;
    pub const WIN0_BASE: i32 = 0;
    pub const WIN1_TOP: i32 = 28;
    pub const WIN1_H: i32 = 7;
    pub const WIN1_BASE: i32 = 36;
    pub const WIN2_TOP: i32 = 46;
    pub const WIN2_H: i32 = 98;
    pub const WIN2_BASE: i32 = 43;
    pub const WIN3_TOP: i32 = 180;
    pub const WIN3_H: i32 = 23;
    pub const WIN3_BASE: i32 = 141;
    pub const WIN5_TOP: i32 = 174;
    pub const WIN5_H: i32 = 7;
    pub const WIN5_BASE: i32 = 164;
    pub const CRED_C0: i32 = 281;
    pub const CRED_LEN: i32 = 662;
    pub const CRED_BASE: i32 = 171;
    pub const CRED_SMAX: i32 = 820;
    pub const FWS: i32 = 15;
    pub const FW_STRIDE: i32 = 80;
    /// prima parola delle righe di bitmap (10 parole per riga)
    pub const TEXT_BASE: u32 = 14419;
    /// mappa delle righe: [8:0] riga, [12:9] riga del glifo, [21:13] x, [23:22] scala, [25:24] colore,
    /// [27:26] gruppo, [29:28] riga del punteggio
    pub const MAP: [u32; 833] = [
        0x034C0022, 0x034C0223, 0x034C0424, 0x034C0625, 0x034C0826, 0x034C0A27, 0x034C0C28, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x048C2029, 0x048C2029,
        0x048C222A, 0x048C222A, 0x048C242B, 0x048C242B, 0x048C262C, 0x048C262C, 0x048C282D, 0x048C282D,
        0x048C2A2E, 0x048C2A2E, 0x048C2C2F, 0x048C2C2F, 0x014D0030, 0x014D0231, 0x014D0432, 0x014D0633,
        0x014D0834, 0x014D0A35, 0x014D0C36, 0x014E8037, 0x014E8238, 0x014E8439, 0x014E863A, 0x014E883B,
        0x014E8A3C, 0x014E8C3D, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x1049403E, 0x1049423F, 0x10494440, 0x10494641, 0x10494842,
        0x10494A43, 0x10494C44, 0x10494E45, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x2544C046,
        0x2544C247, 0x2544C448, 0x2544C649, 0x2544C84A, 0x2544CA4B, 0x2544CC4C, 0x2544CE45, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x3849404D, 0x3849424E, 0x3849444F,
        0x3849464F, 0x38494850, 0x38494A4F, 0x38494C51, 0x38494E45, 0x004E8052, 0x004E8253, 0x004E8454,
        0x004E8655, 0x004E8856, 0x004E8A57, 0x004E8C58, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x014C0059, 0x014C025A, 0x014C045B,
        0x014C065C, 0x014C085D, 0x014C0A5E, 0x014C0C5F, 0x03508060, 0x03508261, 0x03508462, 0x03508663,
        0x03508864, 0x03508A65, 0x03508C66, 0x01508067, 0x01508268, 0x01508469, 0x0150866A, 0x0150886B,
        0x01508A6C, 0x01508C6D, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x0146806E, 0x0146826F,
        0x01468470, 0x01468671, 0x01468872, 0x01468A73, 0x01468C74, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x004D8075, 0x004D8276, 0x004D8477, 0x004D8678, 0x004D8879, 0x004D8A7A, 0x004D8C7B,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x014F807C, 0x014F827D, 0x014F847E, 0x014F867F,
        0x014F8880, 0x014F8A81, 0x014F8C82, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00498083,
        0x00498284, 0x00498485, 0x00498686, 0x00498887, 0x00498A88, 0x00498C89, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x004E808A, 0x004E828B, 0x004E848C, 0x004E868D, 0x004E888E, 0x004E8A8F,
        0x004E8C90, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x004E0091, 0x004E0292, 0x004E0493,
        0x004E0694, 0x004E0895, 0x004E0A96, 0x004E0C97, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x014C8098, 0x014C8299, 0x014C849A, 0x014C869B, 0x014C889C, 0x014C8A9D, 0x014C8C9E, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x004B009F, 0x004B02A0, 0x004B04A1, 0x004B06A2, 0x004B08A3,
        0x004B0AA4, 0x004B0CA5, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x004B80A6, 0x004B82A7,
        0x004B84A8, 0x004B86A9, 0x004B88AA, 0x004B8AAB, 0x004B8CAC, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x004C00AD, 0x004C02AE, 0x004C04AF, 0x004C06B0, 0x004C08B1, 0x004C0AB2, 0x004C0CB3,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x014C80B4, 0x014C82B5, 0x014C84B6, 0x014C86B7,
        0x014C88B8, 0x014C8AB9, 0x014C8CBA, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x004880BB,
        0x004882BC, 0x004884BD, 0x004886BE, 0x004888BF, 0x00488AC0, 0x00488CC1, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x004900C2, 0x004902C3, 0x004904C4, 0x004906C5, 0x004908C6, 0x00490AC7,
        0x00490CC8, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x004E00C9, 0x004E02CA, 0x004E04CB,
        0x004E06CC, 0x004E08CD, 0x004E0ACE, 0x004E0CCF, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x014B80D0, 0x014B82D1, 0x014B84D2, 0x014B86D3, 0x014B88D4, 0x014B8AD5, 0x014B8CD6, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x004500D7, 0x004502D8, 0x004504D9, 0x004506DA, 0x004508DB,
        0x00450ADC, 0x00450CDD, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x004700DE, 0x004702DF,
        0x004704E0, 0x004706E1, 0x004708E2, 0x00470AE3, 0x00470CE4, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x004700E5, 0x004702E6, 0x004704E7, 0x004706E8, 0x004708E9, 0x00470AEA, 0x00470CEB,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x004280EC, 0x004282ED, 0x004284EE, 0x004286EF,
        0x004288F0, 0x00428AF1, 0x00428CF2, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x004A80F3,
        0x004A82F4, 0x004A84F5, 0x004A86F6, 0x004A88F7, 0x004A8AF8, 0x004A8CF9, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x004780FA, 0x004782FB, 0x004784FC, 0x004786FD, 0x004788FE, 0x00478AFF,
        0x00478D00, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00468101, 0x00468302, 0x00468503,
        0x00468704, 0x00468905, 0x00468B06, 0x00468D07, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00498108, 0x00498309, 0x0049850A, 0x0049870B, 0x0049890C, 0x00498B0D, 0x00498D0E, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x014D010F, 0x014D0310, 0x014D0511, 0x014D0712, 0x014D0913,
        0x014D0B14, 0x014D0D15, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00478116, 0x00478317,
        0x00478518, 0x00478719, 0x0047891A, 0x00478B1B, 0x00478D1C, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x0049011D, 0x0049031E, 0x0049051F, 0x00490720, 0x00490921, 0x00490B22, 0x00490D23,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x01498124, 0x01498325, 0x01498526, 0x01498727, 0x01498928, 0x01498B29,
        0x01498D2A,
    ];
}

/// Ritratti dei personaggi (assets/characters/portraits, tools/gen_portraits.py): 4 bit per pixel,
/// il ruolo del colore + 1; i tipi nell'ordine di PaddleKind, poi OMEGA.
pub mod portraits {
    use crate::Img;
    use crate::assets::*;
    /// grandi (nella DDR3): righe di BIG_ROW_WORDS parole una dopo l'altra (tabella delle righe);
    /// OMEGA svelato
    pub const BIG: [Img; 8] = [IMG_PT_BIG_ARCADE, IMG_PT_BIG_TITAN, IMG_PT_BIG_HAMMER, IMG_PT_BIG_TWIST, IMG_PT_BIG_BLASTER, IMG_PT_BIG_RUSH, IMG_PT_BIG_GUARDIAN, IMG_PT_BIG_OMEGA];
    pub const BIG_ROW_WORDS: i32 = 11;
    /// caselle della griglia; OMEGA in sagoma
    pub const SMALL: [Img; 8] = [IMG_PT_SMALL_ARCADE, IMG_PT_SMALL_TITAN, IMG_PT_SMALL_HAMMER, IMG_PT_SMALL_TWIST, IMG_PT_SMALL_BLASTER, IMG_PT_SMALL_RUSH, IMG_PT_SMALL_GUARDIAN, IMG_PT_SMALL_OMEGA];
    /// sfilata del finale (nella DDR3): normale e sconfitto
    pub const MID: [[Img; 2]; 8] = [[IMG_PT_MID_ARCADE, IMG_PT_MID_ARCADE_DEFEATED], [IMG_PT_MID_TITAN, IMG_PT_MID_TITAN_DEFEATED], [IMG_PT_MID_HAMMER, IMG_PT_MID_HAMMER_DEFEATED], [IMG_PT_MID_TWIST, IMG_PT_MID_TWIST_DEFEATED], [IMG_PT_MID_BLASTER, IMG_PT_MID_BLASTER_DEFEATED], [IMG_PT_MID_RUSH, IMG_PT_MID_RUSH_DEFEATED], [IMG_PT_MID_GUARDIAN, IMG_PT_MID_GUARDIAN_DEFEATED], [IMG_PT_MID_OMEGA, IMG_PT_MID_OMEGA_DEFEATED]];
    pub const MID_LOCKED: Img = IMG_PT_MID_OMEGA_LOCKED;
    /// riga dopo l'ultima con il disegno in ogni ritratto grande (art_bottom di portraits.json):
    /// i nomi dello schermo VS e della scelta ci centrano sotto
    pub const ART_BOTTOM: [i32; 8] = [95, 76, 84, 86, 85, 85, 80, 85];
    /// la più bassa: i ritratti scendono di ART_BASE - ART_BOTTOM e finiscono tutti sulla stessa riga
    pub const ART_BASE: i32 = 95;
    /// colori RGB dei ruoli 1-7 di ogni personaggio
    pub const PAL: [[u32; 7]; 8] = [[0x000000, 0xFFFFFF, 0xC3C3C3, 0x828282, 0x464646, 0xFFD21E, 0x8C7411], [0x000000, 0xFFFFFF, 0xC3C3C3, 0x828282, 0x464646, 0xE67828, 0x7F4216], [0x000000, 0xFFFFFF, 0xC3C3C3, 0x828282, 0x464646, 0xE62828, 0x7F1616], [0x000000, 0xFFFFFF, 0xC3C3C3, 0x828282, 0x464646, 0x9646C8, 0x53276E], [0x000000, 0xFFFFFF, 0xC3C3C3, 0x828282, 0x464646, 0x46BE46, 0x276927], [0x000000, 0xFFFFFF, 0xC3C3C3, 0x828282, 0x464646, 0x3CC8DC, 0x216E79], [0x000000, 0xFFFFFF, 0xC3C3C3, 0x828282, 0x464646, 0x5A96FF, 0x32538C], [0x000000, 0xFFFFFF, 0xC3C3C3, 0x828282, 0x464646, 0xE040FF, 0x7B238C]];
}

/// Illustrazioni isometriche delle astronavi (assets/ships/*.png, 160x90 a 4 bpp) per THE END,
/// nella DDR3.
pub mod ships {
    use crate::Img;
    use crate::assets::*;
    pub const ART: [Img; 7] = [IMG_SHIP_ARCADE, IMG_SHIP_TITAN, IMG_SHIP_HAMMER, IMG_SHIP_TWIST, IMG_SHIP_BLASTER, IMG_SHIP_RUSH, IMG_SHIP_GUARDIAN];
    pub const ROW_WORDS: i32 = 20;
    /// Tavolozza 1..=15 di ciascuna astronave (caricata in pal::SHIP durante THE END).
    pub const PAL: [[u32; 15]; 7] = [
        [0xEAECF0, 0x7E828E, 0xA8ACB6, 0x585C68, 0xCED2DA, 0x363A44, 0xFFFFFF, 0x523610, 0x825614, 0xFFD22A, 0xB68016, 0xFFEA76, 0xE2AA1C, 0xFFF8C4, 0x1C1E26],
        [0xEAECF0, 0xCED2DA, 0xA8ACB6, 0x7E828E, 0x585C68, 0xFFFFFF, 0xE67A28, 0x363A44, 0xBC5A1A, 0xFCA448, 0x883E12, 0x54260E, 0xFFD07C, 0xFFEEBA, 0x1C1E26],
        [0xEAECF0, 0xCED2DA, 0xA8ACB6, 0x585C68, 0xE6302C, 0x7E828E, 0x363A44, 0xFFFFFF, 0xBA2222, 0xFC6C4C, 0x84181A, 0xFFB27A, 0x4E1012, 0xFFE8BA, 0x1C1E26],
        [0xFFFFFF, 0xEAECF0, 0xCED2DA, 0xA8ACB6, 0x9C4ED4, 0x7E828E, 0x585C68, 0x7A36AC, 0x54247C, 0xC07EEE, 0xE0B4FC, 0x30144A, 0x363A44, 0x1C1E26, 0x000000],
        [0xFFFFFF, 0xCED2DA, 0xA8ACB6, 0x7E828E, 0xEAECF0, 0x585C68, 0x38A234, 0x52D244, 0x363A44, 0x226E24, 0x90F680, 0xCEFFC4, 0x123E18, 0x1C1E26, 0xEAFFE4],
        [0xEAECF0, 0xCED2DA, 0x3CC8DE, 0xFFFFFF, 0xBAF8FE, 0xA8ACB6, 0x76E8F4, 0x7E828E, 0x186A7E, 0x269AB2, 0x585C68, 0x0E3E4C, 0x363A44, 0x1C1E26, 0x000000],
        [0xEAECF0, 0xA8ACB6, 0xCED2DA, 0xFFFFFF, 0x585C68, 0x3A70D0, 0x8CBCFF, 0x363A44, 0x7E828E, 0x5A96FF, 0x244A96, 0x142A5C, 0xC0DEFF, 0x1C1E26, 0x000000],
    ];
}
/// Icone 9x9 dei bonus (codici dei bonus).
pub const IMG_ICON: [Img; 8] = [IMG_ICON_0, IMG_ICON_1, IMG_ICON_2, IMG_ICON_3, IMG_ICON_4, IMG_ICON_5, IMG_ICON_6, IMG_ICON_7];
/// Nomi disegnati degli avversari (PaddleKind).
pub const IMG_NAME: [Img; 7] = [IMG_NAME_ARCADE, IMG_NAME_TITAN, IMG_NAME_HAMMER, IMG_NAME_TWIST, IMG_NAME_BLASTER, IMG_NAME_RUSH, IMG_NAME_GUARDIAN];
pub const IMG_STREAK: [Img; 3] = [IMG_STREAK_32, IMG_STREAK_18, IMG_STREAK_28];
