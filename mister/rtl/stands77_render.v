// PADD 77 (macro PADD77): le tribune come balconate dell'arena sotterranea della Grid League, al posto
// delle navi tribuna di stands_render.v (che con la macro PADD77 non c'è: questo modulo ne prende il
// nome e le porte). Lo stesso conto di `Now77::pixel` in rust/game/src/stands77.rs, a numeri interi e
// per pixel, sul campo di 320 pixel:
// - due balconate uguali lungo il bordo in basso, con il varco per la mezzeria: davanti il parapetto
//   scuro con la striscia al neon (ciano a sinistra, nel colore dell'avversario a destra) e la fila di
//   LED che scorre; dietro il pubblico in controluce, tre file di sagome contro il muro illuminato
//   (magenta a sinistra, il colore dell'avversario a destra), con i bastoncini luminosi dei tifosi a
//   destra; ai capi i pilastri con la luce rossa;
// - a inizio partita salgono dal basso sui pistoni con i tempi delle navi (ENTER_DY) e i LED si
//   accendono quando arrivano; ola dal lato di chi segna, flash dei telefoni (più fitti al match point,
//   raffica sul punto decisivo).
// Lo stato del frame si aggiorna su `tick` (riga 261, fuori dallo schermo); uscita due cicli dopo hc,
// come stands_render.v.

`timescale 1ns / 1ps

`ifdef PADD77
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

// ------------------------------------------------------------------ costanti (stands.rs, stands77.rs)
localparam [7:0] WAVE_FRAMES = 8'd150, BURST_FRAMES = 8'd78;
// balconate: estremità (layout di stands.rs con il campo di 320), larghezza, altezza, parapetto, pilastri
localparam signed [10:0] X0 = 11'sd10, X1 = 11'sd177, DW = 11'sd133, DH = 11'sd26;
localparam signed [10:0] PARAPET = 11'sd12, PILLAR = 11'sd3;
// pistoni al 22% e al 78% della larghezza
localparam signed [10:0] PIS_A = 11'sd29, PIS_B = 11'sd103;
// colori della tavolozza 77
localparam [23:0] NOTTE = 24'h04050E, GRAFITE = 24'h0E1226, ACC_SCURO = 24'h1D2542, PALAZZO = 24'h121933,
                  CROMO_MEDIO = 24'h344166, ACCIAIO = 24'h5A6D94, CIANO = 24'h18F0FF, MAGENTA = 24'hFF2A85,
                  ROSSO = 24'hFF3A3A, BODY_MID = 24'h090B1A, WHITE = 24'hFFFFFF, FLASH_GRAY = 24'h9698A4;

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

// ------------------------------------------------------------------ contatori dei frame
// (i nomi di quelli letti da mister/sim/frames sono gli stessi di stands_render.v)
reg  [15:0] f16 = 16'd0;
reg  [5:0]  c36 = 6'd0; reg [4:0] c31 = 5'd0;    // f % 36, (f / 36) % 31
reg  [6:0]  bea0 = 7'd72, bea1 = 7'd23;          // (f + beacon_off) % 81
reg  [3:0]  c15 = 4'd0; reg [15:0] f15 = 16'd0;  // f % 15, f / 15: (f / 3) / 5 = f / 15, (f / 3) % 5 = c15 / 3
reg  [1:0]  c8m3 = 2'd0;                         // (f / 8) % 3
reg         had_point = 1'b0, from_left = 1'b0, final_pt = 1'b0;
reg  [7:0]  df = 8'd0;                           // frame dall'ultimo punto (fermo a 255)
always @(posedge clk) begin
    if (tick) begin
        f16 <= f16 + 16'd1;
        c36 <= (c36 == 6'd35) ? 6'd0 : c36 + 6'd1;
        if (c36 == 6'd35) c31 <= (c31 == 5'd30) ? 5'd0 : c31 + 5'd1;
        bea0 <= (bea0 == 7'd80) ? 7'd0 : bea0 + 7'd1;
        bea1 <= (bea1 == 7'd80) ? 7'd0 : bea1 + 7'd1;
        c15 <= (c15 == 4'd14) ? 4'd0 : c15 + 4'd1;
        if (c15 == 4'd14) f15 <= f15 + 16'd1;
        if (f16[2:0] == 3'd7) c8m3 <= (c8m3 == 2'd2) ? 2'd0 : c8m3 + 2'd1;
        if (df != 8'd255) df <= df + 8'd1;
    end
    if (point) begin
        had_point <= 1'b1;
        from_left <= point_left;
        final_pt <= point_final;
        df <= 8'd0;
    end
end

// ------------------------------------------------------------------ stato del frame (Now77::new)
reg tick_q = 1'b0;
always @(posedge clk) tick_q <= tick;
reg         wave = 1'b0, burst = 1'b0, wleft = 1'b0;
reg  [7:0]  wdf = 8'd0;
reg  [15:0] flash_thr = 16'd180, flash_mix = 16'd0;
reg  [4:0]  alive = 5'd0;
reg  signed [7:0] dy_0 = 8'sd40, dy_1 = 8'sd40;
reg         lift_0 = 1'b1, lift_1 = 1'b1, brake_0 = 1'b0, brake_1 = 1'b0, leds_0 = 1'b0, leds_1 = 1'b0;
reg         beacon_0 = 1'b0, beacon_1 = 1'b0;
reg         fbit2 = 1'b0;                        // (f / 4) % 2
reg  [14:0] fhalf = 15'd0;                       // f / 2
reg  [15:0] led_q = 16'd0;                       // (f / 3) / 5
reg  [2:0]  led_r = 3'd0;                        // (f / 3) % 5
reg  [1:0]  f8m3 = 2'd0;                         // (f / 8) % 3
wire        wave_n = had_point && df < WAVE_FRAMES;
wire        burst_n = wave_n && df < BURST_FRAMES;
wire signed [7:0] et0 = $signed({1'b0, intro_f}) - 8'sd18;
wire signed [7:0] et1 = $signed({1'b0, intro_f}) - 8'sd34;
wire signed [6:0] edy0 = enter_dy_of(et0), edy1 = enter_dy_of(et1);
always @(posedge clk) if (tick_q) begin
    wave <= wave_n;
    burst <= burst_n;
    wleft <= from_left;
    wdf <= df;
    flash_thr <= (final_pt && wave_n) ? 16'd6400 : burst_n ? 16'd2600 : match_point ? 16'd1100 : 16'd180;
    flash_mix <= mix16(f16);
    alive <= c31;
    dy_0 <= {edy0[6], edy0};
    dy_1 <= {edy1[6], edy1};
    lift_0 <= et0 < 8'sd44;  lift_1 <= et1 < 8'sd44;
    brake_0 <= et0 >= 8'sd20 && et0 < 8'sd44;  brake_1 <= et1 >= 8'sd20 && et1 < 8'sd44;
    leds_0 <= et0 >= 8'sd52;  leds_1 <= et1 >= 8'sd52;
    beacon_0 <= bea0 < 7'd27;  beacon_1 <= bea1 < 7'd27;
    fbit2 <= f16[2];
    fhalf <= f16[15:1];
    led_q <= f15;
    led_r <= (c15 >= 4'd12) ? 3'd4 : (c15 >= 4'd9) ? 3'd3 : (c15 >= 4'd6) ? 3'd2 : (c15 >= 4'd3) ? 3'd1 : 3'd0;
    f8m3 <= c8m3;
end

// ------------------------------------------------------------------ il pixel (Now77::layers)
wire        s1 = hc >= 9'd160;                                  // balconata di destra (i tifosi)
wire signed [10:0] x = {2'd0, hc};
wire signed [10:0] y = {2'd0, vc};
wire signed [10:0] x0 = s1 ? X1 : X0;
wire signed [10:0] DY = s1 ? {{3{dy_1[7]}}, dy_1} : {{3{dy_0[7]}}, dy_0};
wire signed [10:0] v = 11'sd239 - y + DY;
wire signed [10:0] rel = x - x0;
wire        lifting = s1 ? lift_1 : lift_0;
wire        braking = s1 ? brake_1 : brake_0;
wire        leds = s1 ? leds_1 : leds_0;
wire        beacon = s1 ? beacon_1 : beacon_0;
wire        even = !(hc[0] ^ vc[0]);
wire [23:0] neon = s1 ? acc : CIANO;
wire [23:0] backl = s1 ? acc : MAGENTA;

// --- il pubblico: la persona della fila j sotto il pixel (crowd di stands77.rs)
function [24:0] person(input [1:0] j, input signed [10:0] rr, input signed [10:0] vv, input fans,
                       input [23:0] a, input [23:0] bl);
    reg signed [10:0] dv, q, o, k, pxx, run, dd, up, lean, j4, j2, upg;
    reg [15:0] id, h1, fh;
    reg [23:0] body;
    reg [5:0] alive_sum;
    begin
        person = 25'd0;
        j4 = $signed({7'd0, j, 2'b00});
        j2 = $signed({8'd0, j, 1'b0});
        dv = vv - PARAPET - 11'sd1 - j4;
        q = rr - PILLAR - 11'sd1 - j2;
        k = q >>> 2;
        o = $signed({9'd0, q[1:0]});
        if (dv >= 11'sd0 && dv <= 11'sd7 && q >= 11'sd0 && k < ((j == 2'd0) ? 11'sd31 : 11'sd30)) begin
            id = {5'd0, fans, j, k[7:0]};
            h1 = mix16(mix16(id));
            if (h1 >= 16'd9000) begin
                pxx = x0 + PILLAR + 11'sd1 + j2 + (k <<< 2);
                if (wave) begin
                    run = 11'sd5 * $signed({3'd0, wdf});
                    dd = wleft ? run - pxx : pxx - (11'sd320 - run);
                    up = (dd > 11'sd0 && dd < 11'sd18) ? 11'sd2 : (dd >= 11'sd18 && dd < 11'sd34) ? 11'sd1 : 11'sd0;
                end else begin
                    alive_sum = {1'b0, alive} + {1'b0, h1[14:10]};
                    up = (alive_sum == 6'd0 || alive_sum == 6'd31) ? 11'sd1 : 11'sd0;
                end
                fh = mix16(id ^ flash_mix);
                body = (j == 2'd0) ? NOTTE : (j == 2'd1) ? BODY_MID : GRAFITE;
                lean = $signed({10'd0, h1[9]});
                upg = up + ((up > 11'sd0) ? 11'sd1 : 11'sd0);
                // flash dei telefoni alzati sopra la testa
                if (fh < flash_thr && o == 11'sd1 && dv == up + 11'sd5)
                    person = {1'b1, WHITE};
                else if (fh < (flash_thr >> 1) &&
                         (((o == 11'sd0 || o == 11'sd2) && dv == up + 11'sd5) ||
                          (o == 11'sd1 && (dv == up + 11'sd4 || dv == up + 11'sd6))))
                    person = {1'b1, FLASH_GRAY};
                // spalle e corpo
                else if ((dv >= up && dv <= up + 11'sd1) ||
                         (dv == up + 11'sd2 && o >= 11'sd1 - lean && o <= 11'sd3 - lean))
                    person = {1'b1, body};
                // la testa, col bordo preso dalla luce del muro
                else if (dv >= up + 11'sd3 && dv <= up + 11'sd4 && o >= 11'sd2 - lean && o <= 11'sd3 - lean)
                    person = (dv == up + 11'sd4 && o == 11'sd3 - lean) ? {1'b1, sc(bl, 5'd8)} : {1'b1, body};
                // braccia alzate nella ola
                else if (up == 11'sd2 && dv >= up + 11'sd3 && dv <= up + 11'sd5 && (o == 11'sd0 || o == 11'sd3))
                    person = {1'b1, body};
                // tifosi a destra: il bastoncino luminoso, che si alza con la ola
                else if (fans && h1[4:3] == 2'd2 && o == 11'sd3 && dv >= upg + 11'sd3 && dv <= upg + 11'sd4)
                    person = {1'b1, sc(a, (mod3(f8m3, k[4:0]) == 2'd0) ? 5'd16 : 5'd11)};
                // a sinistra qualche schermo di telefono acceso
                else if (!fans && h1[5:3] == 3'd5 && o == 11'sd0 && dv == up + 11'sd3)
                    person = {1'b1, sc(CIANO, 5'd6)};
            end
        end
    end
endfunction
// (f / 8 + k) % 3, con f / 8 % 3 = m e k < 32
function [1:0] mod3(input [1:0] m, input [4:0] k);
    reg [5:0] s;
    begin
        s = {4'd0, m} + {1'b0, k};
        mod3 = s % 6'd3;
    end
endfunction

reg         p_hit;
reg  [23:0] p_rgb;
reg  [24:0] pj0, pj1, pj2;
reg  [6:0]  hr;                                   // rel / 2 (rel < 133)
reg  [3:0]  hq5;
reg  [2:0]  hr5;
reg  [3:0]  sr;
reg  [15:0] ledb, ledq;
reg  [2:0]  ledr;
always @* begin
    p_hit = 1'b0;
    p_rgb = 24'd0;
    pj0 = person(2'd0, rel, v, s1, acc, backl);
    pj1 = person(2'd1, rel, v, s1, acc, backl);
    pj2 = person(2'd2, rel, v, s1, acc, backl);
    // colonna dei LED = rel / 2 + f / 3: quoziente e resto per 5 dalle due parti
    hr = rel[7:1];
    hq5 = hr / 7'd5;
    hr5 = hr % 7'd5;
    sr = {1'b0, hr5} + {1'b0, led_r};
    ledq = led_q + {12'd0, hq5} + ((sr >= 4'd5) ? 16'd1 : 16'd0);
    ledr = (sr >= 4'd5) ? sr[2:0] - 3'd5 : sr[2:0];
    ledb = mix16(ledq ^ {6'd0, s1, 9'd0});
    if (rel < 11'sd0 || rel >= DW || v > DH + 11'sd1) begin
        p_hit = 1'b0;
    end else if (v < 11'sd0) begin
        // pistoni sotto la balconata mentre sale
        if (lifting) begin
            if (rel - PIS_A == -11'sd2 || rel - PIS_A == 11'sd2 || rel - PIS_B == -11'sd2 || rel - PIS_B == 11'sd2) begin
                p_hit = 1'b1; p_rgb = GRAFITE;
            end else if (rel - PIS_A == -11'sd1 || rel - PIS_A == 11'sd1 || rel - PIS_B == -11'sd1 || rel - PIS_B == 11'sd1) begin
                p_hit = 1'b1; p_rgb = ACCIAIO;
            end else if (rel == PIS_A || rel == PIS_B) begin
                p_hit = 1'b1;
                p_rgb = (braking && ((v[1:0] + fhalf[1:0]) == 2'd0)) ? neon : CROMO_MEDIO;
            end
        end
    end else if (rel < PILLAR || rel >= DW - PILLAR) begin
        // pilastri ai capi, con la luce rossa
        p_hit = 1'b1;
        if (v == DH - 11'sd2 && rel == ((rel < PILLAR) ? 11'sd1 : DW - 11'sd2) && beacon)
            p_rgb = ROSSO;
        else
            p_rgb = (rel == 11'sd0 || rel == DW - 11'sd1) ? ACC_SCURO : PALAZZO;
    end else if (v <= PARAPET) begin
        // il parapetto: striscia al neon in cima, fila di LED in fondo
        p_hit = 1'b1;
        if (v == PARAPET)
            p_rgb = sc(neon, 5'd14);
        else if (v == 11'sd0)
            p_rgb = ACC_SCURO;
        else if (((rel - PILLAR) % 11'sd24) == 11'sd0)
            p_rgb = ACC_SCURO;
        else if (v == 11'sd1 && !rel[0] && leds) begin
            if (burst && !fbit2)
                p_rgb = sc(neon, 5'd13);
            else
                p_rgb = (ledb[1:0] != 2'd0 && ledr != 3'd4) ? sc(neon, 5'd7) : NOTTE;
        end else
            p_rgb = GRAFITE;
    end else if (v == PARAPET + 11'sd1 && even) begin
        p_hit = 1'b1; p_rgb = sc(neon, 5'd5);
    end else if (pj0[24]) begin
        p_hit = 1'b1; p_rgb = pj0[23:0];
    end else if (pj1[24]) begin
        p_hit = 1'b1; p_rgb = pj1[23:0];
    end else if (pj2[24]) begin
        p_hit = 1'b1; p_rgb = pj2[23:0];
    end else if (v == DH + 11'sd1) begin
        p_hit = 1'b1; p_rgb = sc(backl, 5'd6);
    end else begin
        // il muro illuminato dietro il pubblico
        p_hit = 1'b1;
        if (v >= 11'sd17 && v <= 11'sd20)
            p_rgb = sc(backl, even ? 5'd4 : 5'd3);
        else if (v >= 11'sd21 && v <= 11'sd25)
            p_rgb = sc(backl, 5'd5);
        else
            p_rgb = sc(backl, 5'd3);
    end
end

// ------------------------------------------------------------------ uscita: due cicli dopo hc
reg        on1 = 1'b0;
reg [23:0] rgb1 = 24'd0;
always @(posedge clk) begin
    on1 <= on && fade != 5'd0 && hc < 9'd320 && vc < 9'd240 && p_hit;
    rgb1 <= p_rgb;
    px_on <= on1;
    px_rgb <= sc(rgb1, fade);
end

endmodule
`endif
