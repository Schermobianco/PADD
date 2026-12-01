// Tribune del core MiSTer (STANDS & GLASS, come rust/game/src/stands.rs): nelle partite con lo sfondo
// dell'avversario, lungo il bordo in basso, due navi tribuna col pubblico sotto il vetro del campo.
// Paraurti a strisce, ponte di comando, luci di bordo nel colore dell'avversario, razzi di manovra che
// le tengono in posizione, pubblico che a ogni punto fa la ola dal lato di chi ha segnato, flash.
// In stile Neo Geo: colori pieni, nessuna trasparenza.
//
// Lo stesso conto di `Now::pixel` in stands.rs, a numeri interi e per pixel, sul campo di 320 pixel:
// il colore dipende solo dal frame (contatori qui sotto, dall'accensione), dall'ultimo punto e dalla
// posizione. Nessuna memoria: le navi sono geometria, il pubblico viene da un mescolamento a 16 bit
// (`mix16`) del suo posto. Lo stato del frame si aggiorna alla riga 261 (fuori dallo schermo); il colore
// arriva due cicli dopo hc, nei tre cicli del pixel come gli altri renderer: nel primo ciclo il colore
// della cosa che copre il pixel (pubblico già alla sua luminosità), nel secondo la luminosità `fade`.

`timescale 1ns / 1ps

module stands_render (
    input  wire        clk,            // 20 MHz
    input  wire        ce_pix,
    input  wire [8:0]  hc,
    input  wire [8:0]  vc,
    input  wire        on,             // tribune accese (opzione, sfondo acceso, partita o fine partita)
    input  wire [23:0] acc,            // colore dell'avversario
    input  wire [4:0]  fade,           // luminosità in sedicesimi (16 piena)
    input  wire        point,          // un punto (impulso), segnato da sinistra se point_left
    input  wire        point_left,
    output reg         px_on = 1'b0,
    output reg  [23:0] px_rgb = 24'd0
);

// ------------------------------------------------------------------ costanti (campo di 320 pixel)
localparam [7:0] WAVE_FRAMES = 8'd150, BURST_FRAMES = 8'd78;
// navi: estremità sinistra, larghezza, profondità, file, metà, mezza larghezza del ponte, razzi verso
// il campo (layout() in stands.rs con wa = 320)
localparam integer X0 = 10,  W0 = 135, H0 = 22, ROWS0 = 3, MID0 = 68, P0A = 30,  P0B = 105;
localparam integer X1 = 177, W1 = 133, H1 = 26, ROWS1 = 4, MID1 = 67, P1A = 29,  P1B = 104;
localparam integer BW = 14;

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
// primo pixel di uno sbuffo: c * 37 / 64 + 80 (il colore dell'avversario schiarito)
function [7:0] core8(input [7:0] c);
    reg [13:0] p;
    begin
        p = c * 14'd37;
        core8 = p[13:6] + 8'd80;
    end
endfunction

// fasi a 64 passi
function signed [1:0] bob_of(input [5:0] p);
    bob_of = (p >= 6'd5 && p <= 6'd27) ? 2'sd1 : (p >= 6'd37 && p <= 6'd59) ? -2'sd1 : 2'sd0;
endfunction
function signed [1:0] sway_of(input [5:0] p);
    sway_of = (p >= 6'd4 && p <= 6'd28) ? 2'sd1 : (p >= 6'd36 && p <= 6'd60) ? -2'sd1 : 2'sd0;
endfunction
function going_pos(input [5:0] p);
    going_pos = p >= 6'd2 && p <= 6'd13;
endfunction
function going_neg(input [5:0] p);
    going_neg = p >= 6'd34 && p <= 6'd45;
endfunction
function [4:0] glow16(input [5:0] p);
    glow16 = (p <= 6'd3 || p >= 6'd61) ? 5'd16 : (p == 6'd4 || p == 6'd60) ? 5'd12 :
             (p == 6'd5 || p == 6'd6 || p == 6'd58 || p == 6'd59) ? 5'd10 : 5'd8;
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
wire        tick = ce_pix && hc == 9'd0 && vc == 9'd261;
reg  [15:0] f16 = 16'd0;                     // f, 16 bit bassi
reg  [1:0]  c3 = 2'd0, d3 = 2'd0;            // f % 3, (f / 3) % 3
reg  [2:0]  c5 = 3'd0;  reg p5 = 1'b0;       // f % 5, (f / 5) & 1
reg  [2:0]  c6 = 3'd0;  reg [15:0] w6 = 16'd0;   // f % 6, f / 6
reg  [5:0]  c36 = 6'd0; reg [4:0] c31 = 5'd0;    // f % 36, (f / 36) % 31
reg  [5:0]  c54 = 6'd0; reg [1:0] c4 = 2'd0;     // f % 54, (f / 54) % 4
reg  [6:0]  nav0 = 7'd0, nav1 = 7'd31;           // (f + nav_off) % 96
reg  [6:0]  bea0 = 7'd72, bea1 = 7'd23;          // (f + beacon_off) % 81
reg  [15:0] ab0 = 16'd41722, ab1 = 16'd13559;    // f * 124 + bob_off
reg  [15:0] as0 = 16'd5393,  as1 = 16'd23052;    // f * 76 + sway_off
reg  [15:0] a228 = 16'd0, a87 = 16'd0;           // f * 228, f * 87
reg         had_point = 1'b0, from_left = 1'b0;
reg  [7:0]  df = 8'd0;                           // frame dall'ultimo punto (fermo a 255)
always @(posedge clk) begin
    if (tick) begin
        f16 <= f16 + 16'd1;
        c3 <= (c3 == 2'd2) ? 2'd0 : c3 + 2'd1;
        if (c3 == 2'd2) d3 <= (d3 == 2'd2) ? 2'd0 : d3 + 2'd1;
        c5 <= (c5 == 3'd4) ? 3'd0 : c5 + 3'd1;
        if (c5 == 3'd4) p5 <= !p5;
        c6 <= (c6 == 3'd5) ? 3'd0 : c6 + 3'd1;
        if (c6 == 3'd5) w6 <= w6 + 16'd1;
        c36 <= (c36 == 6'd35) ? 6'd0 : c36 + 6'd1;
        if (c36 == 6'd35) c31 <= (c31 == 5'd30) ? 5'd0 : c31 + 5'd1;
        c54 <= (c54 == 6'd53) ? 6'd0 : c54 + 6'd1;
        if (c54 == 6'd53) c4 <= c4 + 2'd1;
        nav0 <= (nav0 == 7'd95) ? 7'd0 : nav0 + 7'd1;
        nav1 <= (nav1 == 7'd95) ? 7'd0 : nav1 + 7'd1;
        bea0 <= (bea0 == 7'd80) ? 7'd0 : bea0 + 7'd1;
        bea1 <= (bea1 == 7'd80) ? 7'd0 : bea1 + 7'd1;
        ab0 <= ab0 + 16'd124;  ab1 <= ab1 + 16'd124;
        as0 <= as0 + 16'd76;   as1 <= as1 + 16'd76;
        a228 <= a228 + 16'd228;
        a87 <= a87 + 16'd87;
        if (df != 8'd255) df <= df + 8'd1;
    end
    if (point) begin
        had_point <= 1'b1;
        from_left <= point_left;
        df <= 8'd0;
    end
end

// ------------------------------------------------------------------ stato del frame
// (un ciclo dopo il frame, dai contatori nuovi)
reg tick_q = 1'b0;
always @(posedge clk) tick_q <= tick;

reg         wave = 1'b0, burst = 1'b0;
reg  [7:0]  wdf = 8'd0;
reg         wleft = 1'b0;
reg  signed [10:0] x0_0 = X0, x0_1 = X1;
reg  signed [1:0]  bob0 = 2'sd0, bob1 = 2'sd0;
reg  [5:0]  fire0 = 6'd0, fire1 = 6'd0;      // razzi accesi: angoli a sinistra (riga 1, h-5), a destra, verso il campo
reg  [5:0]  len4_0 = 6'd0, len4_1 = 6'd0;    // sbuffo lungo 4 (se no 3)
reg         strobe0 = 1'b0, strobe1 = 1'b0, beacon0 = 1'b0, beacon1 = 1'b0;
reg  [4:0]  alive = 5'd0;
reg  [1:0]  lit = 2'd0;
reg  [15:0] flash_mix = 16'd0, glow_base = 16'd0;
reg  [23:0] acc6 = 24'd0, acc8 = 24'd0, acc10 = 24'd0, acc13 = 24'd0, acc14 = 24'd0, acc_core = 24'd0,
            acc_half = 24'd0;

// razzo `pod` (0-5) della nave `s`: acceso (già a scatti)
function fire_of(input s, input [2:0] pod, input [5:0] pb, input [5:0] ps, input bst,
                 input [15:0] f, input [15:0] a, input [1:0] d);
    reg [3:0]  pid;
    reg        drift, settle, shake;
    reg [15:0] sv;
    reg [3:0]  m3;
    begin
        pid = {s, 3'd0} - {s, 1'b0} + {1'b0, pod};   // s * 6 + pod
        drift = (pod <= 3'd1) ? going_neg(ps) : (pod <= 3'd3) ? going_pos(ps) : going_neg(pb);
        sv = a + pid * 16'd10923;
        settle = sv < 16'd2390;
        shake = bst && mix16(f ^ {1'b0, pid, 11'd0}) < 16'd19661;
        m3 = {2'd0, d} + pid;
        fire_of = (drift || settle || shake) && (m3 % 4'd3 != 4'd0);
    end
endfunction

wire wave_n = had_point && df < WAVE_FRAMES;
wire burst_n = had_point && df < BURST_FRAMES;
integer pi;
always @(posedge clk) if (tick_q) begin
    wave <= wave_n;
    burst <= burst_n;
    wdf <= df;
    wleft <= from_left;
    x0_0 <= X0 + sway_of(as0[15:10]);
    x0_1 <= X1 + sway_of(as1[15:10]);
    bob0 <= bob_of(ab0[15:10]);
    bob1 <= bob_of(ab1[15:10]);
    for (pi = 0; pi < 6; pi = pi + 1) begin
        fire0[pi] <= fire_of(1'b0, pi[2:0], ab0[15:10], as0[15:10], burst_n, f16, a228, d3);
        fire1[pi] <= fire_of(1'b1, pi[2:0], ab1[15:10], as1[15:10], burst_n, f16, a228, d3);
        len4_0[pi] <= p5 ^ pi[0];
        len4_1[pi] <= p5 ^ pi[0];          // (6 + pi) & 1 = pi & 1
    end
    strobe0 <= nav0 < 7'd4 || (nav0 >= 7'd11 && nav0 < 7'd15);
    strobe1 <= nav1 < 7'd4 || (nav1 >= 7'd11 && nav1 < 7'd15);
    beacon0 <= bea0 < 7'd27;
    beacon1 <= bea1 < 7'd27;
    alive <= c31;
    lit <= c4;
    flash_mix <= mix16(w6);
    glow_base <= a87;
    acc6 <= sc(acc, 5'd6);
    acc8 <= sc(acc, 5'd8);
    acc10 <= sc(acc, 5'd10);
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
wire signed [10:0] bob = s1 ? {{9{bob1[1]}}, bob1} : {{9{bob0[1]}}, bob0};
wire signed [10:0] W = s1 ? W1 : W0;
wire signed [10:0] H = s1 ? H1 : H0;
wire signed [10:0] MID = s1 ? MID1 : MID0;
wire [2:0]  ROWS = s1 ? ROWS1 : ROWS0;
wire signed [10:0] v = 11'sd239 - y + bob;
wire signed [10:0] rel = x - x0;
wire        near = v >= -11'sd2 && v <= H + 11'sd10 && rel >= -11'sd10 && rel <= W + 11'sd9;
wire [5:0]  fire = s1 ? fire1 : fire0;
wire [5:0]  len4 = s1 ? len4_1 : len4_0;
wire        strobe = s1 ? strobe1 : strobe0;
wire        beacon = s1 ? beacon1 : beacon0;
wire        even = !(hc[0] ^ vc[0]);

function signed [10:0] chamf(input signed [10:0] vv, input signed [10:0] hh);
    chamf = (vv > hh - 11'sd3) ? (vv - (hh - 11'sd3)) <<< 1 : 11'sd0;
endfunction
wire signed [10:0] ch_v = chamf(v, H);
wire        in_row = v >= -11'sd2 && v <= H && rel >= ch_v && rel <= W - 11'sd1 - ch_v;

// --- pubblico e flash (crowd): la fila j (0 la più vicina al campo) con la riga v nelle sue 5
reg         c_hit;
reg  [23:0] c_rgb;
reg  [4:0]  c_kk;
reg  signed [10:0] vb, dv, inset, q, sx, o;
reg  signed [19:0] q171;
reg  [2:0]  jrow;
reg         jok;
reg  [7:0]  n;
integer     jj;
// una persona: valida, id, mescolamento
function [16:0] person(input s, input [1:0] r, input signed [10:0] k, input [7:0] nn,
                       input signed [10:0] ins, input signed [10:0] ww);
    reg [15:0] id, h1;
    reg signed [10:0] st;
    begin
        id = {5'd0, s, r, k[7:0]};
        h1 = mix16(mix16(id));
        st = ((ins + k * 11'sd3) <<< 1) - ww;
        person = {k >= 0 && k < $signed({3'd0, nn}) && (st >= 11'sd6 || st <= -11'sd6) && h1 >= 16'd13107, h1};
    end
endfunction
reg  [16:0] pa, pb;              // posto A (questo) e B (quello dopo)
reg  [15:0] ida, idb;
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
    // la fila della riga v
    jok = 1'b0; jrow = 3'd0; vb = 11'sd0;
    for (jj = 0; jj < 4; jj = jj + 1)
        if (jj < ROWS && v - (H - 11'sd6 - jj * 5) >= 0 && v - (H - 11'sd6 - jj * 5) <= 11'sd4) begin
            jok = 1'b1; jrow = jj[2:0]; vb = H - 11'sd6 - jj * 5;
        end
    dv = v - vb;
    inset = 11'sd7 + {7'd0, jrow, 1'b0};
    q = rel - inset + 11'sd3;
    q171 = q * 20'sd171;                     // q / 3 per q fino a 300
    sx = q171[19:9] - 11'sd1;
    o = q - (sx + 11'sd1) * 11'sd3;
    n = (W - (inset <<< 1) + 11'sd1) / 11'sd3;
    rr = ROWS - 3'd1 - jrow;
    pa = person(s1, rr, sx, n, inset, W);
    pb = person(s1, rr, sx + 11'sd1, n, inset, W);
    ida = {5'd0, s1, rr, sx[7:0]};
    idb = {5'd0, s1, rr, sx[7:0] + 8'd1};
    dxa = o; dxb = o - 11'sd3;
    hxa = {10'd0, pa[9]}; hxb = {10'd0, pb[9]};
    upa = up_of(pa[15:0], x0 + inset + sx * 11'sd3, wave, wleft, wdf, alive);
    upb = up_of(pb[15:0], x0 + inset + (sx + 11'sd1) * 11'sd3, wave, wleft, wdf, alive);
    if (near && jok && q >= 0) begin
        // flash: prima il posto dopo, poi questo
        if (pb[16] && mix16(idb ^ flash_mix) < (burst ? 16'd3000 : 16'd94) &&
            ((dxb == hxb && dv == 11'sd1) || ((dxb - hxb == 1 || hxb - dxb == 1) && dv == 11'sd1) ||
             (dxb == hxb && (dv == 0 || dv == 11'sd2)))) begin
            c_hit = 1'b1; c_rgb = (dxb == hxb && dv == 11'sd1) ? WHITE : FLASH_GRAY;
        end else if (pa[16] && mix16(ida ^ flash_mix) < (burst ? 16'd3000 : 16'd94) &&
            ((dxa == hxa && dv == 11'sd1) || ((dxa - hxa == 1 || hxa - dxa == 1) && dv == 11'sd1) ||
             (dxa == hxa && (dv == 0 || dv == 11'sd2)))) begin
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

// --- razzi: verso il campo (5 poi 4), poi gli angoli (3, 2, 1, 0)
reg         r_hit;
reg  [23:0] r_rgb;
reg  signed [10:0] px, pv, e, dd, i, ox, oy, nz, plen;
integer     kk;
// pixel `ii` (da 1) di uno sbuffo lungo 4 (`l4`) o 3, come Now::puff
function [23:0] puff_rgb(input signed [10:0] ii, input l4, input [23:0] core, input [23:0] a6,
                         input [23:0] a8, input [23:0] a10, input [23:0] a13, input [23:0] a14);
    puff_rgb = (ii == 1) ? core : (ii == 2) ? (l4 ? a14 : a13) : (ii == 3) ? (l4 ? a10 : a8) : a6;
endfunction
always @* begin
    r_hit = 1'b0; r_rgb = 24'd0;
    for (kk = 0; kk < 6; kk = kk + 1) begin
        // dall'ultimo al primo: il primo che copre vince, come i return di stands.rs
        if (!r_hit) begin
            case (kk)
                0: px = s1 ? P1B : P0B;   // razzo 5
                1: px = s1 ? P1A : P0A;   // razzo 4
                default: px = 11'sd0;
            endcase
            if (kk < 2) begin
                plen = len4[5 - kk] ? 11'sd4 : 11'sd3;
                ox = rel - px; oy = v - H - 11'sd4;   // (alone: raggio al quadrato fino a 5)
                if (fire[5 - kk] && rel == px && v > H + 11'sd2 && v <= H + 11'sd2 + plen) begin
                    r_hit = 1'b1; r_rgb = puff_rgb(v - H - 11'sd2, len4[5 - kk], acc_core, acc6, acc8, acc10, acc13, acc14);
                end else if (fire[5 - kk] && even && ox >= -11'sd2 && ox <= 11'sd2 && oy >= -11'sd2 && oy <= 11'sd2 && ox * ox + oy * oy <= 11'sd5) begin
                    r_hit = 1'b1; r_rgb = acc6;
                end else if (v == H + 11'sd1 && rel == px) begin
                    r_hit = 1'b1; r_rgb = POD;
                end else if (v == H + 11'sd1 && rel == px + 11'sd1) begin
                    r_hit = 1'b1; r_rgb = POD_LO;
                end else if (v == H + 11'sd2 && rel == px) begin
                    r_hit = 1'b1; r_rgb = NOZZLE;
                end
            end else begin
                // angoli: kk 2 -> razzo 3 (destra, h-5), 3 -> 2 (destra, 1), 4 -> 1 (sinistra, h-5), 5 -> 0
                pv = (kk == 2 || kk == 4) ? H - 11'sd5 : 11'sd1;
                e = (kk <= 3) ? W - 11'sd1 : 11'sd0;
                dd = (kk <= 3) ? -11'sd1 : 11'sd1;
                nz = e - (dd <<< 1);
                i = (nz - rel) * dd;
                plen = len4[5 - kk] ? 11'sd4 : 11'sd3;
                ox = rel - (e - (dd <<< 2)); oy = v - pv;
                if (fire[5 - kk] && v == pv && i >= 1 && i <= plen) begin
                    r_hit = 1'b1; r_rgb = puff_rgb(i, len4[5 - kk], acc_core, acc6, acc8, acc10, acc13, acc14);
                end else if (fire[5 - kk] && even && ox >= -11'sd2 && ox <= 11'sd2 && oy >= -11'sd2 && oy <= 11'sd2 && ox * ox + oy * oy <= 11'sd5) begin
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
    // fari rossi sugli spigoli
    if (beacon && v == H - 11'sd4 && (rel == 11'sd7 || rel == W - 11'sd8))
        n_rgb = RED;
    // luci di posizione: verde a destra (prima), rossa a sinistra
    else if (rel == W - 11'sd3 && v == H - 11'sd3)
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
        // ponti e parapetti
        for (j2 = 3; j2 >= 0; j2 = j2 - 1) begin
            jin = 11'sd6 + j2 * 2;
            jv0 = H - 11'sd7 - j2 * 5;
            if (j2 < ROWS && rel >= jin && rel <= W - 11'sd1 - jin) begin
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
always @(posedge clk) begin
    on1 <= on && near && hc < 9'd320 && vc < 9'd240 && (c_hit || r_hit || n_hit);
    rgb1 <= c_hit ? sc(c_rgb, c_kk) : r_hit ? r_rgb : n_rgb;
    px_on <= on1;
    px_rgb <= sc(rgb1, fade);
end

endmodule
