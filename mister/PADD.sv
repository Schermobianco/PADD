//============================================================================
//
//  PADD per MiSTer - collegamento tra il core (rtl/pong_top.v) e il framework (sys/).
//  Derivato da Template_MiSTer.
//
//  This program is free software; you can redistribute it and/or modify it
//  under the terms of the GNU General Public License as published by the Free
//  Software Foundation; either version 2 of the License, or (at your option)
//  any later version.
//
//  This program is distributed in the hope that it will be useful, but WITHOUT
//  ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or
//  FITNESS FOR A PARTICULAR PURPOSE.  See the GNU General Public License for
//  more details.
//
//  You should have received a copy of the GNU General Public License along
//  with this program; if not, write to the Free Software Foundation, Inc.,
//  51 Franklin Street, Fifth Floor, Boston, MA 02110-1301 USA.
//
//============================================================================

module emu
(
	`include "sys/emu_ports.vh"
);

///////// Porte non usate da questo core /////////

assign ADC_BUS  = 'Z;
assign USER_OUT = '1;
assign {UART_RTS, UART_TXD, UART_DTR} = 0;
assign {SD_SCK, SD_MOSI, SD_CS} = 'Z;
assign {SDRAM_DQ, SDRAM_A, SDRAM_BA, SDRAM_CLK, SDRAM_CKE, SDRAM_DQML, SDRAM_DQMH, SDRAM_nWE, SDRAM_nCAS, SDRAM_nRAS, SDRAM_nCS} = 'Z;

assign VGA_F1 = 0;
assign VGA_SCALER  = 0;
assign VGA_DISABLE = 0;
assign HDMI_FREEZE = 0;
assign HDMI_BLACKOUT = 0;
assign HDMI_BOB_DEINT = 0;

assign LED_DISK = 0;
assign LED_POWER = 0;
assign LED_USER = 0;
assign BUTTONS = 0;

//////////////////////////////////////////////////////////////////

wire [1:0] ar = status[122:121];

assign VIDEO_ARX = (!ar) ? 12'd4 : (ar - 1'd1);
assign VIDEO_ARY = (!ar) ? 12'd3 : 12'd0;

`include "build_id.v"
localparam CONF_STR = {
`ifdef PADD77
	"PADD77;;",
`else
	"PADD;;",
`endif
	"-;",
	"O[37:36],Game type,NEXT,EVO,Classic;",
	"H1O[41:38],Opponent,Ladder,Arcade,Twist,Hammer,Titan,Blaster,Rush,Guardian,Secret;",
	"H2O[42],Jukebox,Off,On;",
	"H0O[15:14],Players,Two,One,Vs CPU;",
	"O[7],Free play,Off,On;",
	"O[9:8],Difficulty,Normal,Hard,Expert,Easy;",
	"O[27],Autosave scores,On,Off;",
	"-;",
	// le altre opzioni in pagine: grafica, audio, comandi, video
	"P1,Graphics;",
	"P1O[17:16],White level,100%,87%,75%,62%;",
	"P1O[10],Scores,Upright,Facing players;",
	"P1O[45:43],Background,75%,100%,50%,25%,Off;",
	"P1O[46],Laser field,On,Off;",
	"P1O[49],Glass,On,Off;",
	"P1O[51:50],Glass reflex,100%,150%,200%,50%;",
	"P1O[47],Stands,On,Off;",
	"P1O[48],Screen shake,On,Off;",
	"P2,Audio;",
	"P2O[31:28],Music volume,100%,90%,80%,70%,60%,50%,40%,30%,20%,10%,0%;",
	"P2O[35:32],Effects volume,100%,90%,80%,70%,60%,50%,40%,30%,20%,10%,0%;",
	"P2O[11],Attract sound,On,Off;",
	"P2O[23],Sound,SID 8580,SID 6581;",
	"P3,Controls;",
	"P3O[19:18],Paddle control,Joystick,Paddle,Spinner;",
	"P3O[21:20],Spinner speed,Normal,Fast,Faster,Slow;",
	"P4,Video;",
	"P4O[122:121],Aspect ratio,Original,Full Screen,[ARC1],[ARC2];",
	"P4O[6:4],Scandoubler Fx,None,HQ2x,CRT 25%,CRT 50%,CRT 75%;",
	"-;",
	"T[0],Reset;",
	"R[0],Reset and close OSD;",
	"J1,Forward,Fast,Select bonus,Use bonus,Start,Coin;",
	"jn,A,B,X,Y,Start,Select;",
	"v,0;",
	"V,v",`BUILD_DATE
};

wire        forced_scandoubler;
wire  [1:0] buttons;
wire [127:0] status;
wire [31:0] joy0, joy1;
wire [7:0]  paddle0, paddle1;
wire [8:0]  spinner0, spinner1;
wire [10:0] ps2_key;
wire [21:0] gamma_bus;
// file della NVRAM (classifica di NEXT e sblocco dell'allenamento, indice 4 nel PADD.mra)
wire        ioctl_download, ioctl_upload, ioctl_wr, ioctl_upload_req, ioctl_wait;
wire [15:0] ioctl_index;
wire [26:0] ioctl_addr;
wire [7:0]  ioctl_dout, ioctl_din;
wire [15:0] menumask;                      // voci nascoste dell'OSD (assegnato sotto)

hps_io #(.CONF_STR(CONF_STR)) hps_io
(
	.clk_sys(clk_sys),
	.HPS_BUS(HPS_BUS),
	.EXT_BUS(),
	.gamma_bus(gamma_bus),

	.forced_scandoubler(forced_scandoubler),

	.buttons(buttons),
	.status(status),
	.status_menumask(menumask),

	.joystick_0(joy0),
	.joystick_1(joy1),
	.paddle_0(paddle0),
	.paddle_1(paddle1),
	.spinner_0(spinner0),
	.spinner_1(spinner1),
	.ps2_key(ps2_key),

	.ioctl_download(ioctl_download),
	.ioctl_upload(ioctl_upload),
	.ioctl_index(ioctl_index),
	.ioctl_wr(ioctl_wr),
	.ioctl_addr(ioctl_addr),
	.ioctl_dout(ioctl_dout),
	.ioctl_din(ioctl_din),
	.ioctl_upload_req(ioctl_upload_req),
	.ioctl_upload_index(8'd4),
	.ioctl_wait(ioctl_wait)
);

///////////////////////   CLOCK   ////////////////////////////////

// PLL del template: 20 MHz, pixel clock = 20 MHz / 3; seconda uscita a 60 MHz (stesso VCO, fronti
// allineati) per il processore RISC-V della logica di gioco (rtl/pong_logic_rv.v)
wire clk_sys, clk_cpu;
assign DDRAM_CLK = clk_cpu;   // la DDR3 (grafica) nel dominio del firmware e della finestra
pll pll
(
	.refclk(CLK_50M),
	.rst(0),
	.outclk_0(clk_sys),
	.outclk_1(clk_cpu)
);

///////////////////////   PARTITA   //////////////////////////////

// Game type è sui bit 37:36, nuovi dalla 4.2.0: 0 NEXT (la scalata arcade, prima CHALLENGE), 1 EVO,
// 2 Classic. Un CFG vecchio li ha a zero e parte in NEXT. I bit 13:12 (Game type fino alla 4.1.x:
// Challenge, NEXT, EVO, Classic) restano liberi, ma nei CFG vecchi possono valere 1: non vanno riusati.
// Per pong_top: 0 Classic, 1 EVO, 3 NEXT (il 2, NEXT libera contro la CPU, è solo del simulatore)
wire [1:0] osd_type = status[37:36];
wire [1:0] game_type = (osd_type == 2'd1) ? 2'd1 : (osd_type == 2'd2) ? 2'd0 : 2'd3;
// Players vale solo in Classic ed EVO (in NEXT l'OSD lo nasconde): 0 due, 1 uno, 2 contro la CPU (3
// da un CFG vecchio: pong_top)
wire [1:0] players_mode = status[15:14];
// Opponent (bit 41:38; il bit 41 dalla 4.4.0, prima sempre a zero), solo in NEXT e solo dopo lo
// sblocco dell'allenamento (finale della scalata, salvato nella NVRAM): 0 la scalata, 1-7
// allenamento contro l'avversario di quel livello, 8 (Secret) contro OMEGA: solo dopo averlo battuto;
// prima l'OSD lo mostra comunque (non sa nascondere un valore) e pong_top tiene l'ultimo valido
wire [3:0] train_level = status[41:38];
wire train_unlocked, omega_unlocked, juke_unlocked;
// voci nascoste dell'OSD (H0, H1, H2 in CONF_STR): 0 Players in NEXT, 1 Opponent fuori da NEXT o prima
// dello sblocco, 2 Jukebox prima del suo sblocco (OMEGA battuto o le iniziali BAS)
wire is_next = game_type == 2'd3;
assign menumask = {13'd0, !juke_unlocked, !(is_next && train_unlocked), is_next};
// Jukebox (bit 42): al posto dell'attract i temi del gioco con gli oscilloscopi delle tre voci del SID
wire jukebox = status[42];
wire free_play = status[7];
wire [1:0] difficulty = status[9:8] + 2'd1;   // l'OSD parte da Normal (0): 0 facile .. 3 esperto
wire upright = !status[10];       // di default dritti: non si presume un tavolo
wire attract_mute = status[11];
// sfondi degli avversari nella scalata di NEXT (bit 45:43): intensità 0 75% (default), 1 100%, 2 50%,
// 3 25%, 4 nessuno sfondo; campo al laser (bit 46): 0 acceso (default), 1 spento
wire [2:0] bg_sel = status[45:43];
wire [2:0] bg_level = (bg_sel == 3'd0) ? 3'd3 : (bg_sel == 3'd1) ? 3'd4 : (bg_sel == 3'd2) ? 3'd2 :
                      (bg_sel == 3'd3) ? 3'd1 : 3'd0;   // quarti: 4 = 100% .. 0 = nessuno sfondo
wire laser_field = !status[46];
// tribune (bit 47, fino alla 4.9 Stands & glass, tribune e vetro insieme) e vetro (bit 49) nelle
// partite con lo sfondo, indipendenti: 0 accesi (default), 1 spenti
wire stands_on = !status[47];
wire glass_en = !status[49];
// intensità del riflesso nel vetro (bit 51:50): 0 100% (default), 1 150%, 2 200%, 3 50%
wire [1:0] glass_reflex = status[51:50];
// scossa del campo sui colpi forti e sui punti (bit 48): 0 accesa (default), 1 spenta
wire screen_shake = !status[48];
// volumi della musica e degli effetti (voci comprese): il passo, 0 = 100% .. 10 = 0% (pong_sid). Il
// bit 26 (Music: On/Off fino alla 4.0.0-beta.19) resta libero, ma nei CFG vecchi può valere 1
wire [3:0] music_vol = status[31:28];
wire [3:0] fx_vol = status[35:32];
// Sound è il bit 23: un CFG di prima con Samples (bit 24:23 = 2) suona con il SID 8580. Il bit 24
// resta libero ma nei CFG vecchi può valere 1: non va riusato
wire sid_6581 = status[23];
// mosse speciali sempre accese in NEXT e CHALLENGE: il bit 25 (l'opzione Super moves fino alla
// 4.0.0-beta.19) resta libero, ma nei CFG vecchi può valere 1
wire super_moves = 1'b1;

// cambiare modalità, avversario o numero di giocatori riporta all'attract
reg [8:0] mode_q = 9'd0;
reg       mode_changed = 1'b0;
always @(posedge clk_sys) begin
	mode_q <= {status[42:36], status[15:14]};
	mode_changed <= mode_q != {status[42:36], status[15:14]};
end

wire reset = RESET | status[0] | buttons[1] | mode_changed;

wire        ce_pix;
wire [23:0] rgb;
wire       hblank, vblank, hsync, vsync;
wire signed [15:0] audio;

pong_top pong
(
	.clk(clk_sys),
	.clk_cpu(clk_cpu),
	.reset(reset),
	.egg_clear(RESET | status[0] | buttons[1]),   // il cambio di Game type non spegne l'easter egg
	.game_type(game_type),
	.players_mode(players_mode),
	.train_level(train_level),
	.train_unlocked(train_unlocked),
	.omega_unlocked(omega_unlocked),
	.juke_unlocked(juke_unlocked),
	.jukebox(jukebox),
	.free_play(free_play),
	.difficulty(difficulty),
	.super_moves(super_moves),
	.upright(upright),
	.attract_mute(attract_mute),
	.bg_level(bg_level),
	.laser_field(laser_field),
	.stands_on(stands_on),
	.glass_en(glass_en),
	.glass_reflex(glass_reflex),
	.screen_shake(screen_shake),
	.music_vol(music_vol),
	.fx_vol(fx_vol),
	.sid_6581(sid_6581),
	.joy0(joy0),
	.joy1(joy1),
	.ps2_key(ps2_key),
	.control(status[19:18]),
	.spin_speed(status[21:20]),
	.paddle0(paddle0),
	.paddle1(paddle1),
	.spinner0(spinner0),
	.spinner1(spinner1),
	.ioctl_download(ioctl_download),
	.ioctl_upload(ioctl_upload),
	.ioctl_index(ioctl_index),
	.ioctl_wr(ioctl_wr),
	.ioctl_addr(ioctl_addr),
	.ioctl_dout(ioctl_dout),
	.ioctl_din(ioctl_din),
	.ioctl_upload_req(ioctl_upload_req),
	.nv_autosave(!status[27]),
	// grafica nella DDR3 (rtl/gfx_ddr.v): file padd_gfx.rom dal .mra, copie nella finestra
	.ioctl_wait(ioctl_wait),
	.DDRAM_BUSY(DDRAM_BUSY), .DDRAM_BURSTCNT(DDRAM_BURSTCNT), .DDRAM_ADDR(DDRAM_ADDR),
	.DDRAM_DOUT(DDRAM_DOUT), .DDRAM_DOUT_READY(DDRAM_DOUT_READY), .DDRAM_RD(DDRAM_RD),
	.DDRAM_DIN(DDRAM_DIN), .DDRAM_BE(DDRAM_BE), .DDRAM_WE(DDRAM_WE),
	.ce_pix(ce_pix),
	.rgb(rgb),
	.hblank(hblank),
	.vblank(vblank),
	.hsync(hsync),
	.vsync(vsync),
	.audio(audio)
);

///////////////////////   VIDEO   ////////////////////////////////

// Luminosità del bianco dall'OSD: tutta l'immagine scala in proporzione, così il grigio resta
// distinguibile dal bianco; solo shift e somme, nessun DSP
wire [1:0] white_level = status[17:16];   // 0 100%, 1 87%, 2 75%, 3 62%
function [7:0] dim(input [7:0] c, input [1:0] lvl);
	case (lvl)
		2'd1: dim = c - (c >> 3);
		2'd2: dim = c - (c >> 2);
		2'd3: dim = (c >> 1) + (c >> 3);
		default: dim = c;
	endcase
endfunction
wire [23:0] rgb_out = {dim(rgb[23:16], white_level), dim(rgb[15:8], white_level), dim(rgb[7:0], white_level)};

// Gamma dell'OSD con gamma_fast: le tre curve si leggono insieme, in un colpo per pixel. Il
// gamma_corr di arcade_video legge R, G e B uno dopo l'altro e vuole almeno 4 colpi di
// CLK_VIDEO per pixel; qui sono 3 (20 MHz / 3), e con il gamma acceso B prendeva la curva di G
// (il giallo diventava quasi bianco) e G quella del pixel prima. Tutto in ritardo di un pixel,
// sincronismi compresi.
wire [23:0] rgb_g;
wire        hblank_g, vblank_g, hsync_g, vsync_g;
gamma_fast gamma
(
	.clk_vid(clk_sys),
	.ce_pix(ce_pix),
	.gamma_bus(gamma_bus),
	.HSync(hsync),
	.VSync(vsync),
	.HBlank(hblank),
	.VBlank(vblank),
	.DE(1'b0),
	.RGB_in(rgb_out),
	.HSync_out(hsync_g),
	.VSync_out(vsync_g),
	.HBlank_out(hblank_g),
	.VBlank_out(vblank_g),
	.DE_out(),
	.RGB_out(rgb_g)
);

arcade_video #(.WIDTH(320), .DW(24), .GAMMA(0)) arcade_video
(
	.clk_video(clk_sys),
	.ce_pix(ce_pix),

	.RGB_in(rgb_g),
	.HBlank(hblank_g),
	.VBlank(vblank_g),
	.HSync(hsync_g),
	.VSync(vsync_g),

	.CLK_VIDEO(CLK_VIDEO),
	.CE_PIXEL(CE_PIXEL),
	.VGA_R(VGA_R),
	.VGA_G(VGA_G),
	.VGA_B(VGA_B),
	.VGA_HS(VGA_HS),
	.VGA_VS(VGA_VS),
	.VGA_DE(VGA_DE),
	.VGA_SL(VGA_SL),

	.fx(status[6:4]),
	.forced_scandoubler(forced_scandoubler),
	.gamma_bus()   // il gamma lo fa gamma_fast qui sopra
);

///////////////////////   AUDIO   ////////////////////////////////

assign AUDIO_S = 1;          // campioni con segno
assign AUDIO_L = audio;
assign AUDIO_R = audio;
assign AUDIO_MIX = 0;

endmodule
