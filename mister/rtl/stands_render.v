// Tribune del core MiSTer (STANDS & GLASS, come rust/game/src/stands.rs): nelle partite con lo sfondo
// dell'avversario, lungo il bordo in basso, due navi tribuna uguali (22 righe, 3 file di pubblico)
// sotto il vetro del campo. Paraurti a strisce, ponte di comando, luci di bordo, movimento sfasato
// su tutti gli assi (su/giù ±2, destra/sinistra ±1, avvicinamento 3D larghezza ±4 e profondità ±1),
// razzi correttivi vivi (angoli, frontali, retrorazzi dorsali, motori posteriori), entrata dal basso
// con frenata frontale a inizio partita, ola e flash dei fotografi da 1 frame (sparsi, più fitti al
// match point, raffica al punto decisivo). In stile Neo Geo: colori pieni, nessuna trasparenza.
//
// Lo stesso conto di `Now::pixel` in stands.rs, a numeri interi e per pixel, sul campo di 320 pixel:
// nessuna memoria e nessun DSP. Lo stato del frame si aggiorna su `tick` (riga 261, fuori dallo
// schermo); `hc` e `vc` possono essere già spostati dalla scossa del campo.

`timescale 1ns / 1ps

// con la macro PADD77 il modulo stands_render è quello di stands77_render.v (le balconate dell'arena)
`ifndef PADD77
module stands_render (
    input  wire        clk,            // 20 MHz
    input  wire        tick,           // impulso a inizio riga 261 (`snapshot` di pong_top)
    input  wire [8:0]  hc,
    input  wire [8:0]  vc,
    input  wire        on,             // tribune accese (opzione, sfondo acceso, partita o fine partita)
    input  wire [23:0] acc,            // colore dell'avversario
    input  wire [4:0]  fade,           // luminosità in sedicesimi (16 piena)
    input  wire [6:0]  intro_f,        // frame dall'inizio 0-0 (0..127; 127 = già in posizione)
    input  wire        match_point,    // uno dei due a un punto dalla vittoria (flash più fitti)
    input  wire        point,          // un punto (impulso), segnato da sinistra se point_left
    input  wire        point_left,
    input  wire        point_final,    // il punto appena segnato è quello decisivo (raffica)
    output reg         px_on = 1'b0,
    output reg  [23:0] px_rgb = 24'd0
);

// ------------------------------------------------------------------ costanti (campo di 320 pixel)
localparam [7:0] WAVE_FRAMES = 8'd150, BURST_FRAMES = 8'd78;
// navi uguali: estremità sinistra, larghezza di base (133), profondità di base (22), 3 file di pubblico,
// razzi frontali al 22% e 78% di 133 (29 e 104)
localparam signed [10:0] X0 = 11'sd10, X1 = 11'sd177, W_BASE = 11'sd133, H_BASE = 11'sd22;
localparam signed [10:0] P_A = 11'sd29, P_B = 11'sd104, BW = 11'sd14;
localparam [2:0] ROWS = 3'd3;

function [15:0] mix16(input [15:0] x);
    reg [15:0] h;
    begin
        h = x ^ 16'hA5C3;
        h = h ^ {h[8:0], 7'd0};
        h = h ^ {9'd0, h[15:9]};
        h = h ^ {h[7:0], 8'd0};
        h = h ^ {3'd0, h[15:3]};
        mix16 = h;
    end
endfunction

// c * k / 16, fino a 255 (k fino a 31)
function [7:0] sc8(input [7:0] c, input [4:0] k);
    reg [12:0] p;
    begin
        p = c * k;
        sc8 = (p[12:4] > 9'd255) ? 8'd255 : p[11:4];
    end
endfunction
function [23:0] sc(input [23:0] c, input [4:0] k);
    sc = {sc8(c[23:16], k), sc8(c[15:8], k), sc8(c[7:0], k)};
endfunction
// colore schiarito del cuore della fiamma: c * 37 / 64 + 80
function [7:0] core8(input [7:0] c);
    reg [13:0] p;
    begin
        p = c * 14'd37;
        core8 = p[13:6] + 8'd80;
    end
endfunction

// fasi a 64 passi: onda ±2 (bob e profondità 3D), onda ±1 (sway) e finestre dei razzi correttivi
function signed [2:0] wave2(input [5:0] p);
    wave2 = (p >= 6'd8 && p <= 6'd24) ? 3'sd2 :
            ((p >= 6'd3 && p <= 6'd7) || (p >= 6'd25 && p <= 6'd29)) ? 3'sd1 :
            (p >= 6'd40 && p <= 6'd56) ? -3'sd2 :
            ((p >= 6'd35 && p <= 6'd39) || (p >= 6'd57 && p <= 6'd61)) ? -3'sd1 : 3'sd0;
endfunction
function signed [1:0] sway1(input [5:0] p);
    sway1 = (p >= 6'd4 && p <= 6'd28) ? 2'sd1 : (p >= 6'd36 && p <= 6'd60) ? -2'sd1 : 2'sd0;
endfunction
function push_from_pos(input [5:0] p);
    push_from_pos = p >= 6'd12 && p <= 6'd28;
endfunction
function push_from_neg(input [5:0] p);
    push_from_neg = p >= 6'd44 && p <= 6'd60;
endfunction
function [4:0] glow16(input [5:0] p);
    glow16 = (p <= 6'd3 || p >= 6'd61) ? 5'd16 : (p == 6'd4 || p == 6'd60) ? 5'd12 :
             (p == 6'd5 || p == 6'd6 || p == 6'd58 || p == 6'd59) ? 5'd10 : 5'd8;
endfunction

// entrata a inizio partita (`ENTER_DY` in stands.rs): scostamento verticale da t = intro_f - start
function signed [6:0] enter_dy_of(input signed [7:0] t);
    begin
        if (t < 8'sd0)
            enter_dy_of = 7'sd40;
        else if (t >= 8'sd60)
            enter_dy_of = 7'sd0;
        else case (t[5:0])
            6'd0:  enter_dy_of = 7'sd38;  6'd1:  enter_dy_of = 7'sd36;
            6'd2:  enter_dy_of = 7'sd34;  6'd3:  enter_dy_of = 7'sd32;
            6'd4:  enter_dy_of = 7'sd30;  6'd5:  enter_dy_of = 7'sd28;
            6'd6:  enter_dy_of = 7'sd26;  6'd7:  enter_dy_of = 7'sd24;
            6'd8:  enter_dy_of = 7'sd22;  6'd9:  enter_dy_of = 7'sd20;
            6'd10: enter_dy_of = 7'sd18;  6'd11: enter_dy_of = 7'sd16;
            6'd12: enter_dy_of = 7'sd15;  6'd13: enter_dy_of = 7'sd13;
            6'd14: enter_dy_of = 7'sd12;  6'd15: enter_dy_of = 7'sd10;
            6'd16: enter_dy_of = 7'sd9;   6'd17: enter_dy_of = 7'sd8;
            6'd18: enter_dy_of = 7'sd7;   6'd19: enter_dy_of = 7'sd6;
            6'd20: enter_dy_of = 7'sd5;   6'd21: enter_dy_of = 7'sd4;
            6'd22: enter_dy_of = 7'sd3;   6'd23: enter_dy_of = 7'sd2;
            6'd24: enter_dy_of = 7'sd1;   6'd25: enter_dy_of = 7'sd1;
            6'd26: enter_dy_of = 7'sd0;   6'd27: enter_dy_of = 7'sd0;
            6'd28: enter_dy_of = -7'sd1;  6'd29: enter_dy_of = -7'sd1;
            6'd30: enter_dy_of = -7'sd1;  6'd31: enter_dy_of = -7'sd2;
            6'd32: enter_dy_of = -7'sd2;  6'd33: enter_dy_of = -7'sd2;
            6'd34: enter_dy_of = -7'sd2;  6'd35: enter_dy_of = -7'sd2;
            6'd36: enter_dy_of = -7'sd2;  6'd37: enter_dy_of = -7'sd1;
            6'd38: enter_dy_of = -7'sd1;  6'd39: enter_dy_of = -7'sd1;
            6'd40: enter_dy_of = -7'sd1;  6'd41: enter_dy_of = -7'sd1;
            6'd42: enter_dy_of = 7'sd0;   6'd43: enter_dy_of = 7'sd0;
            6'd44: enter_dy_of = 7'sd0;   6'd45: enter_dy_of = 7'sd0;
            6'd46: enter_dy_of = 7'sd1;   6'd47: enter_dy_of = 7'sd1;
            6'd48: enter_dy_of = 7'sd1;   6'd49: enter_dy_of = 7'sd1;
            default: enter_dy_of = 7'sd0;
        endcase
    end
endfunction

// colori (gli stessi di stands.rs)
localparam [23:0] HULL = 24'h1E2335, HULL_HI = 24'h22283D, DECK = 24'h161A29, RAIL = 24'h404A69,
                  RAIL_DIM = 24'h2B3146, EDGE = 24'h68769F, EDGE_DIM = 24'h4E5877, EDGE_MID = 24'h637097,
                  STRIPE_Y = 24'hBFA42A, STRIPE_K = 24'h171820, BUMP_HI = 24'h454F71, BUMP_LO = 24'h353D57,
                  POD = 24'h535D7F, POD_LO = 24'h434A66, NOZZLE = 24'h1E2231, WINDOW = 24'hFFDC8C,
                  WINDOW_OFF = 24'h8C794D, RED = 24'hFF3A3A, GREEN = 24'h3AFF6A, WHITE = 24'hFFFFFF,
                  FLASH_GRAY = 24'h9698A4, SKIN = 24'hE6BE96, FAN_WHITE = 24'hE1E8FF;
function [23:0] shirt_rgb(input [2:0] i);
    case (i)
        3'd0: shirt_rgb = 24'hC83C3C;
        3'd1: shirt_rgb = 24'hDCBE3C;
        3'd2: shirt_rgb = 24'h50AA50;
        3'd3: shirt_rgb = 24'h8C50BE;
        3'd4: shirt_rgb = 24'hD27832;
        3'd5: shirt_rgb = 24'h5A8CE6;
        3'd6: shirt_rgb = 24'hC8CDDC;
        default: shirt_rgb = 24'hDC6EA0;
    endcase
endfunction
function [23:0] head_rgb(input [2:0] i);
    case (i)
        3'd0: head_rgb = 24'h6ED26E;
        3'd1: head_rgb = 24'hAA78E6;
        3'd2: head_rgb = 24'h78B4F0;
        3'd3: head_rgb = 24'hC8CDDC;
        3'd4: head_rgb = 24'hF09646;
        3'd5, 3'd6: head_rgb = 24'hEBF0FA;
        default: head_rgb = 24'h5A3C28;
    endcase
endfunction

// ------------------------------------------------------------------ contatori dei frame
// f conta i frame dall'accensione: qui solo i pezzi che servono (Now::new in stands.rs)
reg  [15:0] f16 = 16'd0;
reg  [5:0]  c36 = 6'd0; reg [4:0] c31 = 5'd0;    // f % 36, (f / 36) % 31
reg  [5:0]  c54 = 6'd0; reg [1:0] c4 = 2'd0;     // f % 54, (f / 54) % 4
reg  [6:0]  nav0 = 7'd0, nav1 = 7'd31;           // (f + nav_off) % 96
reg  [6:0]  bea0 = 7'd72, bea1 = 7'd23;          // (f + beacon_off) % 81
// sali e scendi e destra e sinistra con frequenze diverse fra le due navi: mai in fase né a specchio
reg  [15:0] ab0 = 16'd41722, ab1 = 16'd13559;    // f * 131 / 107 + bob_off
reg  [15:0] as0 = 16'd5393,  as1 = 16'd23052;    // f * 79 / 67 + sway_off
// avanti e indietro uguale per le due navi (stessa misura in ogni frame): az1 segue az0
reg  [15:0] az0 = 16'd9103,  az1 = 16'd9103;     // f * 59 + depth_off
reg  [15:0] a317 = 16'd0, a733 = 16'd0, a87 = 16'd0;
reg         had_point = 1'b0, from_left = 1'b0, final_pt = 1'b0;
reg  [7:0]  df = 8'd0;                           // frame dall'ultimo punto (fermo a 255)
always @(posedge clk) begin
    if (tick) begin
        f16 <= f16 + 16'd1;
        c36 <= (c36 == 6'd35) ? 6'd0 : c36 + 6'd1;
        if (c36 == 6'd35) c31 <= (c31 == 5'd30) ? 5'd0 : c31 + 5'd1;
        c54 <= (c54 == 6'd53) ? 6'd0 : c54 + 6'd1;
        if (c54 == 6'd53) c4 <= c4 + 2'd1;
        nav0 <= (nav0 == 7'd95) ? 7'd0 : nav0 + 7'd1;
        nav1 <= (nav1 == 7'd95) ? 7'd0 : nav1 + 7'd1;
        bea0 <= (bea0 == 7'd80) ? 7'd0 : bea0 + 7'd1;
        bea1 <= (bea1 == 7'd80) ? 7'd0 : bea1 + 7'd1;
        ab0 <= ab0 + 16'd131;  ab1 <= ab1 + 16'd107;
        as0 <= as0 + 16'd79;   as1 <= as1 + 16'd67;
        az0 <= az0 + 16'd59;   az1 <= az1 + 16'd59;
        a317 <= a317 + 16'd317;
        a733 <= a733 + 16'd733;
        a87 <= a87 + 16'd87;
        if (df != 8'd255) df <= df + 8'd1;
    end
    if (point) begin
        had_point <= 1'b1;
        from_left <= point_left;
        final_pt <= point_final;
        df <= 8'd0;
    end
end

// ------------------------------------------------------------------ stato del frame
// (un ciclo dopo `tick`, dai contatori nuovi)
reg tick_q = 1'b0;
always @(posedge clk) tick_q <= tick;

reg         wave = 1'b0;
reg  [7:0]  wdf = 8'd0;
reg         wleft = 1'b0;
reg  [15:0] flash_thr = 16'd180;
reg  signed [10:0] x0_0 = X0, x0_1 = X1;
reg  signed [10:0] w_0 = W_BASE, w_1 = W_BASE;
reg  signed [10:0] h_0 = H_BASE, h_1 = H_BASE;
reg  signed [2:0]  z_0 = 3'sd0, z_1 = 3'sd0;
reg  signed [7:0]  dy_0 = 8'sd0, dy_1 = 8'sd0;
reg  [4:0]  kship_0 = 5'd16, kship_1 = 5'd16;
reg  [5:0]  fire0 = 6'd0, fire1 = 6'd0;
reg  [5:0]  hot0 = 6'd0, hot1 = 6'd0;
reg  [23:0] plen0 = 24'd0, plen1 = 24'd0;        // 4 bit per razzo (lunghezza 2..9)
reg         braking0 = 1'b0, braking1 = 1'b0;
reg         aft0 = 1'b0, aft1 = 1'b0, aft_hot0 = 1'b0, aft_hot1 = 1'b0;
reg         ret0 = 1'b0, ret1 = 1'b0, ret_hot0 = 1'b0, ret_hot1 = 1'b0;
reg         strobe0 = 1'b0, strobe1 = 1'b0, beacon0 = 1'b0, beacon1 = 1'b0;
reg  [4:0]  alive = 5'd0;
reg  [1:0]  lit = 2'd0;
reg  [15:0] flash_mix = 16'd0, glow_base = 16'd0;
reg  [23:0] acc6 = 24'd0, acc7 = 24'd0, acc8 = 24'd0, acc10 = 24'd0, acc11 = 24'd0,
            acc13 = 24'd0, acc14 = 24'd0, acc_core = 24'd0, acc_half = 24'd0;

// stato dei 6 razzi di una nave (`{hot, fire, len[3:0]}` = 6 bit)
function [5:0] pod_state(input s, input [2:0] pod, input [5:0] pb, input [5:0] ps, input [5:0] pz,
                         input brk, input btail, input bst, input [15:0] f, input [15:0] a3, input [15:0] a7);
    reg [3:0]  pid;
    reg [15:0] hf, sv, mv;
    reg        drift, settle, micro, shake, fbrk, ftail, on, ht;
    reg [3:0]  ln;
    begin
        pid = {s, 3'd0} - {s, 1'b0} + {1'b0, pod};   // s * 6 + pod
        hf = mix16(f ^ {1'b0, pid, 11'd0} ^ {s, 15'd0});
        drift = (pod <= 3'd1) ? (push_from_neg(ps) || push_from_neg(pz)) :
                (pod <= 3'd3) ? (push_from_pos(ps) || push_from_neg(pz)) :
                                (push_from_neg(pb) || push_from_pos(pz));
        sv = a3 + pid * 16'd10923;
        settle = sv < 16'd4600;
        mv = a7 + pid * 16'd13681;
        micro = mv < 16'd1600;
        shake = bst && mix16(f ^ {1'b0, pid, 11'd0}) < 16'd22000;
        fbrk = (pod >= 3'd4) && brk;
        ftail = (pod >= 3'd4) && btail;
        on = fbrk || ((ftail || drift || settle || micro || shake) && (hf[1:0] != 2'd0));
        ln = fbrk ? (4'd6 + {2'd0, hf[1:0]}) :
             ftail ? (4'd4 + {3'd0, hf[2]}) :
             (drift || shake) ? (4'd2 + {2'd0, hf[3:2]}) :
                                (4'd2 + {3'd0, hf[2]});
        ht = fbrk || hf[4];
        pod_state = {ht, on, ln};
    end
endfunction

wire        wave_n = had_point && df < WAVE_FRAMES;
wire        burst_n = had_point && df < BURST_FRAMES;
wire        final_n = final_pt && wave_n;
wire        bst_any = burst_n || final_n;
wire signed [7:0] et0 = $signed({1'b0, intro_f}) - 8'sd18;
wire signed [7:0] et1 = $signed({1'b0, intro_f}) - 8'sd34;
wire        ris0 = et0 >= 8'sd0 && et0 < 8'sd20,  ris1 = et1 >= 8'sd0 && et1 < 8'sd20;
wire        brk0 = et0 >= 8'sd20 && et0 < 8'sd44, brk1 = et1 >= 8'sd20 && et1 < 8'sd44;
wire        btl0 = et0 >= 8'sd44 && et0 < 8'sd52, btl1 = et1 >= 8'sd44 && et1 < 8'sd52;
wire signed [2:0] zn0 = wave2(az0[15:10]), zn1 = wave2(az1[15:10]);
wire signed [2:0] bn0 = wave2(ab0[15:10]), bn1 = wave2(ab1[15:10]);
wire signed [1:0] sn0 = sway1(as0[15:10]), sn1 = sway1(as1[15:10]);
wire signed [6:0] edy0 = enter_dy_of(et0), edy1 = enter_dy_of(et1);
wire [4:0]  kz0 = 5'd16 + {{2{zn0[2]}}, zn0};
wire [4:0]  kz1 = 5'd16 + {{2{zn1[2]}}, zn1};
wire [9:0]  km0 = {5'd0, fade} * {5'd0, kz0};
wire [9:0]  km1 = {5'd0, fade} * {5'd0, kz1};
wire [15:0] haft0 = mix16(f16 ^ 16'h3C5A), haft1 = mix16(f16 ^ 16'h7C5A);
wire [15:0] hret0 = mix16(f16 ^ 16'h6B91), hret1 = mix16(f16 ^ 16'h4B91);
wire        am0 = a733 < 16'd1500, am1 = (a733 + 16'd29113) < 16'd1500;
wire        rm0 = (a733 + 16'd7777) < 16'd1100, rm1 = (a733 + 16'd27084) < 16'd1100;
wire        aw0 = ris0 || push_from_pos(ab0[15:10]) || push_from_neg(az0[15:10]) || (bst_any && haft0[0]) || am0;
wire        aw1 = ris1 || push_from_pos(ab1[15:10]) || push_from_neg(az1[15:10]) || (bst_any && haft1[0]) || am1;
wire        rw0 = push_from_pos(az0[15:10]) || (bst_any && hret0[1:0] == 2'd0) || rm0;
wire        rw1 = push_from_pos(az1[15:10]) || (bst_any && hret1[1:0] == 2'd0) || rm1;

reg [5:0] ps0_v, ps1_v;
integer pi;
always @(posedge clk) if (tick_q) begin
    wave <= wave_n;
    wdf <= df;
    wleft <= from_left;
    flash_thr <= final_n ? 16'd6400 : burst_n ? 16'd2600 : match_point ? 16'd1100 : 16'd180;
    z_0 <= zn0;
    z_1 <= zn1;
    x0_0 <= X0 + {{9{sn0[1]}}, sn0} - {{8{zn0[2]}}, zn0};
    x0_1 <= X1 + {{9{sn1[1]}}, sn1} - {{8{zn1[2]}}, zn1};
    w_0 <= W_BASE + ({{8{zn0[2]}}, zn0} <<< 1);
    w_1 <= W_BASE + ({{8{zn1[2]}}, zn1} <<< 1);
    h_0 <= H_BASE + ((zn0 >= 3'sd2) ? 11'sd1 : (zn0 <= -3'sd2) ? -11'sd1 : 11'sd0);
    h_1 <= H_BASE + ((zn1 >= 3'sd2) ? 11'sd1 : (zn1 <= -3'sd2) ? -11'sd1 : 11'sd0);
    dy_0 <= {{5{bn0[2]}}, bn0} + {edy0[6], edy0};
    dy_1 <= {{5{bn1[2]}}, bn1} + {edy1[6], edy1};
    kship_0 <= km0[8:4];
    kship_1 <= km1[8:4];
    braking0 <= brk0;
    braking1 <= brk1;
    for (pi = 0; pi < 6; pi = pi + 1) begin
        ps0_v = pod_state(1'b0, pi[2:0], ab0[15:10], as0[15:10], az0[15:10], brk0, btl0, bst_any, f16, a317, a733);
        ps1_v = pod_state(1'b1, pi[2:0], ab1[15:10], as1[15:10], az1[15:10], brk1, btl1, bst_any, f16, a317, a733);
        hot0[pi] <= ps0_v[5];
        fire0[pi] <= ps0_v[4];
        plen0[4 * pi +: 4] <= ps0_v[3:0];
        hot1[pi] <= ps1_v[5];
        fire1[pi] <= ps1_v[4];
        plen1[4 * pi +: 4] <= ps1_v[3:0];
    end
    aft0 <= ris0 || (aw0 && haft0[1:0] != 2'd0);
    aft1 <= ris1 || (aw1 && haft1[1:0] != 2'd0);
    aft_hot0 <= ris0 || haft0[4];
    aft_hot1 <= ris1 || haft1[4];
    ret0 <= rw0 && hret0[1:0] != 2'd0;
    ret1 <= rw1 && hret1[1:0] != 2'd0;
    ret_hot0 <= hret0[4];
    ret_hot1 <= hret1[4];
    strobe0 <= nav0 < 7'd4 || (nav0 >= 7'd11 && nav0 < 7'd15);
    strobe1 <= nav1 < 7'd4 || (nav1 >= 7'd11 && nav1 < 7'd15);
    beacon0 <= bea0 < 7'd27;
    beacon1 <= bea1 < 7'd27;
    alive <= c31;
    lit <= c4;
    flash_mix <= mix16(f16);
    glow_base <= a87;
    acc6 <= sc(acc, 5'd6);
    acc7 <= sc(acc, 5'd7);
    acc8 <= sc(acc, 5'd8);
    acc10 <= sc(acc, 5'd10);
    acc11 <= sc(acc, 5'd11);
    acc13 <= sc(acc, 5'd13);
    acc14 <= sc(acc, 5'd14);
    acc_half <= {1'b0, acc[23:17], 1'b0, acc[15:9], 1'b0, acc[7:1]};
    acc_core <= {core8(acc[23:16]), core8(acc[15:8]), core8(acc[7:0])};
end

// ------------------------------------------------------------------ il pixel (Now::layers)
wire        s1 = hc >= 9'd160;                                  // nave di destra
wire signed [10:0] x = {2'd0, hc};
wire signed [10:0] y = {2'd0, vc};
wire signed [10:0] x0 = s1 ? x0_1 : x0_0;
wire signed [10:0] W = s1 ? w_1 : w_0;
wire signed [10:0] H = s1 ? h_1 : h_0;
wire signed [10:0] Z = s1 ? {{8{z_1[2]}}, z_1} : {{8{z_0[2]}}, z_0};
wire signed [10:0] DY = s1 ? {{3{dy_1[7]}}, dy_1} : {{3{dy_0[7]}}, dy_0};
wire [4:0]  k_ship = s1 ? kship_1 : kship_0;
wire signed [10:0] MID = (W + 11'sd1) >>> 1;
wire signed [10:0] PODA = P_A;
wire signed [10:0] PODB = P_B + (Z <<< 1);
wire signed [10:0] v = 11'sd239 - y + DY;
wire signed [10:0] rel = x - x0;
wire        near = k_ship != 5'd0 && v >= -11'sd2 && v <= H + 11'sd13 && rel >= -11'sd10 && rel <= W + 11'sd9;
wire [5:0]  fire = s1 ? fire1 : fire0;
wire [5:0]  hot = s1 ? hot1 : hot0;
wire [23:0] plen_bus = s1 ? plen1 : plen0;
wire        braking = s1 ? braking1 : braking0;
wire        aft_fire = s1 ? aft1 : aft0;
wire        aft_hot = s1 ? aft_hot1 : aft_hot0;
wire        ret_fire = s1 ? ret1 : ret0;
wire        ret_hot = s1 ? ret_hot1 : ret_hot0;
wire        strobe = s1 ? strobe1 : strobe0;
wire        beacon = s1 ? beacon1 : beacon0;
wire        even = !(hc[0] ^ vc[0]);

function signed [10:0] chamf(input signed [10:0] vv, input signed [10:0] hh);
    chamf = (vv > hh - 11'sd3) ? (vv - (hh - 11'sd3)) <<< 1 : 11'sd0;
endfunction
wire signed [10:0] ch_v = chamf(v, H);
wire        in_row = v >= -11'sd2 && v <= H && rel >= ch_v && rel <= W - 11'sd1 - ch_v;

// --- pubblico e flash da 1 frame (crowd): 3 file ancorate a rel_b = rel - Z (n costante per fila)
reg         c_hit;
reg  [23:0] c_rgb;
reg  [4:0]  c_kk;
reg  signed [10:0] vb, dv, inset, rel_b, q, sx, o;
reg  signed [19:0] q171;
reg  [1:0]  jrow;
reg         jok;
reg  [7:0]  n;
integer     jj;
function [16:0] person(input s, input [1:0] r, input signed [10:0] k, input [7:0] nn,
                       input signed [10:0] ins);
    reg [15:0] id, h1;
    reg signed [10:0] st;
    begin
        id = {5'd0, s, r, k[7:0]};
        h1 = mix16(mix16(id));
        st = ((ins + k * 11'sd3) <<< 1) - W_BASE;
        person = {k >= 0 && k < $signed({3'd0, nn}) && (st >= 11'sd6 || st <= -11'sd6) && h1 >= 16'd13107, h1};
    end
endfunction
reg  [16:0] pa, pb;
reg  [15:0] ida, idb, fha, fhb;
reg  signed [10:0] dxa, dxb, hxa, hxb, upa, upb;
reg  [1:0]  rr;
function signed [10:0] up_of(input [15:0] h1, input signed [10:0] px, input wv, input wl,
                             input [7:0] d, input [4:0] al);
    reg signed [10:0] run, dd;
    reg [5:0] sum;
    begin
        run = $signed({3'd0, d}) * 11'sd5;
        dd = wl ? run - px : px - (11'sd320 - run);
        sum = {1'b0, al} + {1'b0, h1[14:10]};
        if (wv)
            up_of = (dd > 0 && dd < 11'sd18) ? 11'sd2 : (dd >= 11'sd18 && dd < 11'sd34) ? 11'sd1 : 11'sd0;
        else
            up_of = (sum == 6'd0 || sum == 6'd31) ? 11'sd1 : 11'sd0;
    end
endfunction
function [23:0] shirt_of(input fans, input [15:0] h1, input [23:0] a, input [23:0] ah);
    shirt_of = !fans ? shirt_rgb(h1[5:3]) : (h1[4:3] == 2'd1) ? FAN_WHITE : (h1[4:3] == 2'd2) ? ah : a;
endfunction
always @* begin
    c_hit = 1'b0; c_rgb = 24'd0; c_kk = 5'd16;
    jok = 1'b0; jrow = 2'd0; vb = 11'sd0;
    for (jj = 0; jj < 3; jj = jj + 1)
        if (v - (H - 11'sd6 - jj * 5) >= 0 && v - (H - 11'sd6 - jj * 5) <= 11'sd4) begin
            jok = 1'b1; jrow = jj[1:0]; vb = H - 11'sd6 - jj * 5;
        end
    dv = v - vb;
    inset = 11'sd7 + {8'd0, jrow, 1'b0};
    rel_b = rel - Z;
    q = rel_b - inset + 11'sd3;
    q171 = q * 20'sd171;                     // q / 3 per q fino a 300
    sx = q171[19:9] - 11'sd1;
    o = q - (sx + 11'sd1) * 11'sd3;
    // posti per fila su W_BASE = 133: (133 - 2*inset + 1) / 3 = 40, 38, 37 (nessuna divisione)
    n = (jrow == 2'd0) ? 8'd40 : (jrow == 2'd1) ? 8'd38 : 8'd37;
    rr = 2'd2 - jrow;
    pa = person(s1, rr, sx, n, inset);
    pb = person(s1, rr, sx + 11'sd1, n, inset);
    ida = {5'd0, s1, rr, sx[7:0]};
    idb = {5'd0, s1, rr, sx[7:0] + 8'd1};
    fha = mix16(ida ^ flash_mix);
    fhb = mix16(idb ^ flash_mix);
    dxa = o; dxb = o - 11'sd3;
    hxa = {10'd0, pa[9]}; hxb = {10'd0, pb[9]};
    upa = up_of(pa[15:0], x0 + Z + inset + sx * 11'sd3, wave, wleft, wdf, alive);
    upb = up_of(pb[15:0], x0 + Z + inset + (sx + 11'sd1) * 11'sd3, wave, wleft, wdf, alive);
    if (near && jok && q >= 0) begin
        // flash da 1 frame: centro bianco; la metà più intensa anche croce grigia
        if (pb[16] && fhb < flash_thr &&
            ((dxb == hxb && dv == 11'sd1) ||
             (fhb < {1'b0, flash_thr[15:1]} &&
              (((dxb - hxb == 1 || hxb - dxb == 1) && dv == 11'sd1) ||
               (dxb == hxb && (dv == 0 || dv == 11'sd2)))))) begin
            c_hit = 1'b1; c_rgb = (dxb == hxb && dv == 11'sd1) ? WHITE : FLASH_GRAY;
        end else if (pa[16] && fha < flash_thr &&
            ((dxa == hxa && dv == 11'sd1) ||
             (fha < {1'b0, flash_thr[15:1]} &&
              (((dxa - hxa == 1 || hxa - dxa == 1) && dv == 11'sd1) ||
               (dxa == hxa && (dv == 0 || dv == 11'sd2)))))) begin
            c_hit = 1'b1; c_rgb = (dxa == hxa && dv == 11'sd1) ? WHITE : FLASH_GRAY;
        // il pubblico: maglia, testa, braccia alzate
        end else if (pb[16] && ((dv == upb && (dxb == 0 || dxb == 1)) || (dv == upb + 1 && dxb == hxb) ||
                                (upb == 2 && dv == 11'sd4 && (dxb == -11'sd1 || dxb == 11'sd2)))) begin
            c_hit = 1'b1;
            c_kk = 5'd13 + {2'd0, rr, 1'b0} + ((upb > 0) ? 5'd5 : 5'd0);
            c_rgb = (dv == upb) ? shirt_of(s1, pb[15:0], acc, acc_half) :
                    (dv == upb + 1) ? head_rgb(pb[8:6]) : SKIN;
        end else if (pa[16] && ((dv == upa && (dxa == 0 || dxa == 1)) || (dv == upa + 1 && dxa == hxa) ||
                                (upa == 2 && dv == 11'sd4 && (dxa == -11'sd1 || dxa == 11'sd2)))) begin
            c_hit = 1'b1;
            c_kk = 5'd13 + {2'd0, rr, 1'b0} + ((upa > 0) ? 5'd5 : 5'd0);
            c_rgb = (dv == upa) ? shirt_of(s1, pa[15:0], acc, acc_half) :
                    (dv == upa + 1) ? head_rgb(pa[8:6]) : SKIN;
        end
    end
end

// --- fari rossi, retrorazzi dorsali, motori posteriori, razzi verso il campo (5, 4) e angoli (3..0)
reg         r_hit;
reg  [23:0] r_rgb;
reg  signed [10:0] px, pv, e, dd, i, ox, oy, nz, plen, rx, adx, rdx, rdv, rad2;
integer     kk;
function [23:0] puff_rgb(input signed [10:0] ii, input signed [10:0] ln, input ht,
                         input [23:0] core, input [23:0] a6, input [23:0] a8,
                         input [23:0] a10, input [23:0] a13, input [23:0] a14);
    begin
        if (ii == 11'sd1) puff_rgb = ht ? WHITE : core;
        else if (ii == 11'sd2) puff_rgb = (ht && ln >= 11'sd5) ? core : (ln >= 11'sd4) ? a14 : a13;
        else if (ii == ln) puff_rgb = a6;
        else if (ii == ln - 11'sd1) puff_rgb = ht ? a10 : a8;
        else puff_rgb = ht ? a13 : a10;
    end
endfunction
always @* begin
    r_hit = 1'b0; r_rgb = 24'd0;
    // fari rossi sugli spigoli (stessa priorità di stands.rs: prima dei razzi)
    if (beacon && v == H - 11'sd4 && (rel == 11'sd7 || rel == W - 11'sd8)) begin
        r_hit = 1'b1; r_rgb = RED;
    end
    // retrorazzi dorsali ai lati del ponte di comando (destro poi sinistro)
    for (kk = 0; kk < 2; kk = kk + 1) begin
        if (!r_hit) begin
            rx = (kk == 0) ? (MID + BW + 11'sd3) : (MID - BW - 11'sd4);
            rdx = (rel >= rx) ? (rel - rx) : (rx - rel);
            rdv = (v >= H - 11'sd1) ? (v - (H - 11'sd1)) : ((H - 11'sd1) - v);
            if (ret_fire && rdx == 11'sd0 && rdv == 11'sd0) begin
                r_hit = 1'b1; r_rgb = ret_hot ? WHITE : acc_core;
            end else if (ret_fire && rdx + rdv == 11'sd1) begin
                r_hit = 1'b1; r_rgb = ret_hot ? acc_core : acc13;
            end else if (ret_fire && even && rdx + rdv == 11'sd2) begin
                r_hit = 1'b1; r_rgb = acc7;
            end else if (v == H - 11'sd1 && rel == rx) begin
                r_hit = 1'b1; r_rgb = NOZZLE;
            end
        end
    end
    // motori principali posteriori lungo il bordo in basso
    if (!r_hit && aft_fire && v >= -11'sd2 && v <= 11'sd3) begin
        for (kk = 0; kk < 2; kk = kk + 1) begin
            if (!r_hit) begin
                px = (kk == 0) ? PODA : PODB;
                adx = (rel >= px) ? (rel - px) : (px - rel);
                if (v <= 11'sd0 && adx <= 11'sd1) begin
                    r_hit = 1'b1; r_rgb = aft_hot ? WHITE : acc_core;
                end else if (v == 11'sd1 && adx <= 11'sd1) begin
                    r_hit = 1'b1; r_rgb = aft_hot ? acc_core : acc13;
                end else if (v == 11'sd2 && adx == 11'sd0) begin
                    r_hit = 1'b1; r_rgb = aft_hot ? acc11 : acc8;
                end else if (even && v <= 11'sd3 && adx <= 11'sd3 && adx + v <= 11'sd4) begin
                    r_hit = 1'b1; r_rgb = aft_hot ? acc8 : acc6;
                end
            end
        end
    end
    // razzi verso il campo (5 poi 4), poi gli angoli (3, 2, 1, 0)
    for (kk = 0; kk < 6; kk = kk + 1) begin
        if (!r_hit) begin
            plen = {7'd0, plen_bus[4 * (5 - kk) +: 4]};
            if (kk < 2) begin
                px = (kk == 0) ? PODB : PODA;
                ox = rel - px;
                oy = v - H - (braking ? 11'sd5 : 11'sd4);
                rad2 = braking ? 11'sd8 : hot[5 - kk] ? 11'sd5 : 11'sd2;
                if (fire[5 - kk] && rel == px && v > H + 11'sd2 && v <= H + 11'sd2 + plen) begin
                    r_hit = 1'b1; r_rgb = puff_rgb(v - H - 11'sd2, plen, hot[5 - kk], acc_core, acc6, acc8, acc10, acc13, acc14);
                end else if (fire[5 - kk] && even && ox >= -11'sd3 && ox <= 11'sd3 && oy >= -11'sd3 && oy <= 11'sd3 && ox * ox + oy * oy <= rad2) begin
                    r_hit = 1'b1; r_rgb = braking ? acc8 : acc6;
                end else if (v == H + 11'sd1 && rel == px) begin
                    r_hit = 1'b1; r_rgb = POD;
                end else if (v == H + 11'sd1 && rel == px + 11'sd1) begin
                    r_hit = 1'b1; r_rgb = POD_LO;
                end else if (v == H + 11'sd2 && rel == px) begin
                    r_hit = 1'b1; r_rgb = NOZZLE;
                end
            end else begin
                pv = (kk == 2 || kk == 4) ? H - 11'sd5 : 11'sd1;
                e = (kk <= 3) ? W - 11'sd1 : 11'sd0;
                dd = (kk <= 3) ? -11'sd1 : 11'sd1;
                nz = e - (dd <<< 1);
                i = (nz - rel) * dd;
                ox = rel - (e - (dd <<< 2));
                oy = v - pv;
                rad2 = hot[5 - kk] ? 11'sd5 : 11'sd2;
                if (fire[5 - kk] && v == pv && i >= 1 && i <= plen) begin
                    r_hit = 1'b1; r_rgb = puff_rgb(i, plen, hot[5 - kk], acc_core, acc6, acc8, acc10, acc13, acc14);
                end else if (fire[5 - kk] && even && ox >= -11'sd2 && ox <= 11'sd2 && oy >= -11'sd2 && oy <= 11'sd2 && ox * ox + oy * oy <= rad2) begin
                    r_hit = 1'b1; r_rgb = acc6;
                end else if (rel == e - dd && v == pv) begin
                    r_hit = 1'b1; r_rgb = POD;
                end else if (rel == e - dd && v == pv + 11'sd1) begin
                    r_hit = 1'b1; r_rgb = POD_LO;
                end else if (rel == nz && v == pv) begin
                    r_hit = 1'b1; r_rgb = NOZZLE;
                end
            end
        end
    end
end

// --- il resto della nave
reg         n_hit;
reg  [23:0] n_rgb;
reg  signed [10:0] bl, br, bi, gx, cc, jv0, jin;
reg  signed [19:0] g171;
reg  [15:0] gp;
integer     j2;
always @* begin
    n_hit = 1'b1; n_rgb = HULL;
    bl = ch_v; br = W - 11'sd1 - ch_v;
    bi = (rel >= bl && rel < bl + 11'sd4) ? rel - bl : (rel <= br && rel > br - 11'sd4) ? br - rel : -11'sd1;
    gp = ({7'd0, hc} * 16'd145) - glow_base;
    gx = rel - 11'sd9;
    g171 = gx * 20'sd171;                    // gx / 6 = g171 >> 10
    cc = v - H - 11'sd1;
    // luci di posizione: verde a destra (prima), rossa a sinistra
    if (rel == W - 11'sd3 && v == H - 11'sd3)
        n_rgb = strobe ? WHITE : GREEN;
    else if (strobe && ((rel == W - 11'sd3 && (v == H - 11'sd2 || v == H - 11'sd4)) ||
                        (v == H - 11'sd3 && (rel == W - 11'sd2 || rel == W - 11'sd4))))
        n_rgb = FLASH_GRAY;
    else if (rel == 11'sd2 && v == H - 11'sd3)
        n_rgb = strobe ? WHITE : RED;
    else if (strobe && ((rel == 11'sd2 && (v == H - 11'sd2 || v == H - 11'sd4)) ||
                        (v == H - 11'sd3 && (rel == 11'sd1 || rel == 11'sd3))))
        n_rgb = FLASH_GRAY;
    // paraurti
    else if (v >= -11'sd2 && v < H && bi >= 0)
        n_rgb = (bi <= 11'sd1) ? ((((v + bi + 11'sd40) >>> 1) & 11'sd1) == 11'sd1 ? STRIPE_Y : STRIPE_K) :
                (bi == 11'sd2) ? BUMP_HI : BUMP_LO;
    // luci di bordo
    else if (v == H - 11'sd1 && rel >= 11'sd10 && rel <= W - 11'sd11 && gx - g171[19:10] * 11'sd6 == 0)
        n_rgb = sc(acc, glow16(gp[13:8]));
    // bordo chiaro
    else if (in_row && (v == H || rel == ch_v || rel == W - 11'sd1 - ch_v))
        n_rgb = (v == H) ? EDGE : (v < (H - 11'sd2) >>> 1) ? EDGE_DIM : EDGE_MID;
    // ponte di comando con le finestre
    else if (v == H + 11'sd2 && rel >= MID - BW + 11'sd3 && rel < MID + BW - 11'sd3 &&
             ((rel - (MID - BW + 11'sd3)) & 11'sd1) == 0)
        n_rgb = (((hc[8:1] + {6'd0, lit}) & 8'd3) != 8'd0) ? WINDOW : WINDOW_OFF;
    else if (v == H + 11'sd4 && rel >= MID - BW + 11'sd4 && rel <= MID + BW - 11'sd5)
        n_rgb = EDGE;
    else if (v >= H + 11'sd1 && v <= H + 11'sd4 && rel >= MID - BW + cc && rel < MID + BW - cc)
        n_rgb = HULL_HI;
    // scaletta
    else if (v >= 0 && v < H - 11'sd2 && !v[0] && (rel == MID - 11'sd1 || rel == MID))
        n_rgb = RAIL_DIM;
    else begin
        n_hit = 1'b0;
        // ponti e parapetti (3 file)
        for (j2 = 2; j2 >= 0; j2 = j2 - 1) begin
            jin = 11'sd6 + j2 * 2;
            jv0 = H - 11'sd7 - j2 * 5;
            if (rel >= jin && rel <= W - 11'sd1 - jin) begin
                if (v >= jv0 - 11'sd1 && v <= jv0 + 11'sd2) begin n_hit = 1'b1; n_rgb = DECK; end
                if (v == jv0 + 11'sd3) begin n_hit = 1'b1; n_rgb = RAIL; end
            end
        end
        if (!n_hit && in_row) begin n_hit = 1'b1; n_rgb = HULL; end
    end
end

// ------------------------------------------------------------------ uscita: due cicli dopo hc
reg        on1 = 1'b0;
reg [23:0] rgb1 = 24'd0;
reg [4:0]  ks1 = 5'd0;
always @(posedge clk) begin
    on1 <= on && near && hc < 9'd320 && vc < 9'd240 && (c_hit || r_hit || n_hit);
    rgb1 <= c_hit ? sc(c_rgb, c_kk) : r_hit ? r_rgb : n_rgb;
    ks1 <= k_ship;
    px_on <= on1;
    px_rgb <= sc(rgb1, ks1);
end

endmodule
`endif
