// Boato del pubblico a ogni punto (con le tribune, STANDS & GLASS) sulle tre voci del secondo SID:
// port di rust/sid/src/roar.rs, con le stesse scritture nello stesso ordine. Un passo ogni
// ROAR_STEP clk (1 kHz a 20 MHz): nel ciclo del passo si calcola tutto lo stato nuovo e quali gruppi
// di scritture servono, poi le scritture escono una per ciclo (`k`), in ordine fisso, sul bus del
// chip 2.
//
// - voce 1, il muro di voci: rumore nel passa-banda, attacco di 68 ms, tenuta fino a WALL_HOLD,
//   rilascio di 2,4 s; la folla respira con tre onde triangolari: il taglio ondeggia e nella tenuta il
//   gate si chiude per brevi tratti (il volume scende e risale, senza toccare $D418);
// - voce 2, gli applausi: raffiche di fruscio, 2-6 passi nell'attacco di 8 ms e poi il decadimento,
//   circa trenta al secondo con la folla forte;
// - voce 3, i fischi: triangolare che sale e poi scivola giù, al più tre nei primi 0,77 s.
//
// Con una voce di partita sul chip 2 (`free` basso) il boato conta ma non scrive; `lost` (la voce
// ha preso il chip) fa riscrivere tutto alla fine, e da capo se il boato era ancora nella tenuta.

`timescale 1ns / 1ps

module roar #(
    parameter integer ROAR_STEP = 20_000
) (
    input  wire       clk,
    input  wire       reset,
    input  wire       trigger,    // impulso: un punto
    input  wire       free,       // il chip 2 è del boato (nessuna voce di partita)
    input  wire       lost,       // impulso: una voce di partita ha preso il chip 2
    output wire       on,         // il boato suona
    output reg        we = 1'b0,
    output reg  [4:0] addr = 5'd0,
    output reg  [7:0] data = 8'd0
);

localparam [15:0] WALL_FREQ = 16'h0600;
localparam [11:0] WALL_HOLD = 12'd650;
localparam signed [11:0] FC_BASE = 12'sd88;
localparam [3:0]  RES = 4'h6;
localparam [7:0]  MODE_VOL = 8'h2F;
localparam [11:0] ROAR_END = 12'd3600;
localparam [11:0] BREATH_FROM = 12'd130;
localparam signed [10:0] BREATH_LOW = -11'sd25;
localparam [11:0] WH_FROM = 12'd50, WH_UNTIL = 12'd770;

reg        r_on = 1'b0;
assign on = r_on;
reg [11:0] t = 12'd0;
reg [15:0] s = 16'hACE1, r = 16'h1D2B;
reg        setup = 1'b0, again = 1'b0, wall_gate = 1'b0, wall_open = 1'b0;
reg [15:0] p1 = 16'd0, p2 = 16'd0, p3 = 16'd0;
reg [2:0]  clap_left = 3'd0;
reg [6:0]  clap_gap = 7'd0;
reg [8:0]  wh_left = 9'd0, wh_age = 9'd0;
reg [7:0]  wh_rise = 8'd0, wh_up = 8'd0;
reg [15:0] wh_freq = 16'd0;
reg [1:0]  wh_count = 2'd0;

// ------------------------------------------------------------------ valori del passo

// generatori a caso del passo
wire [15:0] s_n = {s[0] ^ s[2] ^ s[3] ^ s[5], s[15:1]};
wire [15:0] r_a = r ^ {r[8:0], 7'd0};
wire [15:0] r_b = r_a ^ {9'd0, r_a[15:9]};
wire [15:0] r_n = r_b ^ {r_b[7:0], 8'd0};

// il passo: con `free` e `again` riparte da capo
wire        restart = free && again;
wire [11:0] tt = restart ? 12'd0 : t;
wire [1:0]  wcount = restart ? 2'd0 : wh_count;

// respiro: fasi nuove, onde triangolari, taglio
wire [15:0] p1_n = p1 + 16'd219, p2_n = p2 + 16'd344, p3_n = p3 + 16'd563;
function signed [16:0] triw(input [15:0] p);
    triw = (p[15] ? $signed({1'b0, p}) - 17'sd32768 : 17'sd32768 - $signed({1'b0, p})) - 17'sd16384;
endfunction
wire signed [16:0] t1 = triw(p1_n), t2 = triw(p2_n), t3 = triw(p3_n);
wire signed [24:0] wsum = t1 * 25'sd45 + t2 * 25'sd27 + t3 * 25'sd18;
wire signed [10:0] wob = wsum >>> 14;
wire signed [13:0] wob3 = wob * 14'sd3;
wire [10:0] fc = FC_BASE + (wob3 >>> 3);

// intensità della folla 0-255
wire [11:0] lev_tail = 12'd255 - ((tt - 12'd700) >> 1);
wire [7:0]  lev = tt < 12'd100 ? (tt * 5) >> 1 : tt < 12'd700 ? 8'd255 :
                  ((tt - 12'd700) >> 1) >= 12'd255 ? 8'd0 : lev_tail[7:0];

// gate del muro nella tenuta: segue il respiro (prima del respiro resta com'è, dopo la tenuta si chiude)
wire        breath_open = (tt >= BREATH_FROM && tt < WALL_HOLD && wob >= BREATH_LOW) ||
                          (tt < BREATH_FROM && wall_open);

// fischio che comincia
wire [8:0]  wlen = 9'd150 + {2'd0, r_n[13:7]};
wire [15:0] wfreq0 = 16'd21800 + (({4'd0, r_n[14:3]} * 16'd13) >> 3);

// ------------------------------------------------------------------ gruppi di scritture

reg        g_setup = 1'b0, g_gate = 1'b0, g_filt = 1'b0, g_coff = 1'b0, g_con = 1'b0,
           g_wrun = 1'b0, g_wend = 1'b0, g_wstart = 1'b0, g_end = 1'b0;
reg [7:0]  gate_v = 8'h80, clap_f = 8'd0, wh_ad = 8'd0;
reg [10:0] fc_q = 11'd0;

// k-esima scrittura possibile del passo: valida, registro, valore
reg        k_ok;
reg [4:0]  k_reg;
reg [7:0]  k_val;
reg [4:0]  k = 5'd0;
always @* begin
    k_ok = 1'b0; k_reg = 5'h00; k_val = 8'h00;
    case (k)
        5'd0:  begin k_ok = g_setup; k_reg = 5'h00; k_val = WALL_FREQ[7:0]; end
        5'd1:  begin k_ok = g_setup; k_reg = 5'h01; k_val = WALL_FREQ[15:8]; end
        5'd2:  begin k_ok = g_setup; k_reg = 5'h05; k_val = 8'h60; end
        5'd3:  begin k_ok = g_setup; k_reg = 5'h06; k_val = 8'hFB; end
        5'd4:  begin k_ok = g_setup; k_reg = 5'h04; k_val = 8'h80; end
        5'd5:  begin k_ok = g_setup; k_reg = 5'h0C; k_val = 8'h11; end
        5'd6:  begin k_ok = g_setup; k_reg = 5'h0D; k_val = 8'h00; end
        5'd7:  begin k_ok = g_setup; k_reg = 5'h0B; k_val = 8'h80; end
        5'd8:  begin k_ok = g_setup; k_reg = 5'h12; k_val = 8'h10; end
        5'd9:  begin k_ok = g_setup; k_reg = 5'h17; k_val = {RES, 4'h1}; end
        5'd10: begin k_ok = g_setup; k_reg = 5'h18; k_val = MODE_VOL; end
        5'd11: begin k_ok = g_gate;  k_reg = 5'h04; k_val = gate_v; end
        5'd12: begin k_ok = g_filt;  k_reg = 5'h15; k_val = {5'd0, fc_q[2:0]}; end
        5'd13: begin k_ok = g_filt;  k_reg = 5'h16; k_val = fc_q[10:3]; end
        5'd14: begin k_ok = g_coff;  k_reg = 5'h0B; k_val = 8'h80; end
        5'd15: begin k_ok = g_con;   k_reg = 5'h08; k_val = clap_f; end
        5'd17: begin k_ok = g_con;   k_reg = 5'h0B; k_val = 8'h81; end
        5'd18: begin k_ok = g_wrun | g_wstart; k_reg = 5'h0E; k_val = wh_freq[7:0]; end
        5'd19: begin k_ok = g_wrun | g_wstart; k_reg = 5'h0F; k_val = wh_freq[15:8]; end
        5'd20: begin k_ok = g_wend;   k_reg = 5'h12; k_val = 8'h10; end
        5'd21: begin k_ok = g_wstart; k_reg = 5'h13; k_val = wh_ad; end
        5'd22: begin k_ok = g_wstart; k_reg = 5'h14; k_val = 8'hF3; end
        5'd23: begin k_ok = g_wstart; k_reg = 5'h12; k_val = 8'h11; end
        5'd24: begin k_ok = g_end;   k_reg = 5'h04; k_val = 8'h80; end
        5'd25: begin k_ok = g_end;   k_reg = 5'h0B; k_val = 8'h80; end
        5'd26: begin k_ok = g_end;   k_reg = 5'h12; k_val = 8'h10; end
        default: ;
    endcase
end

// ------------------------------------------------------------------ passi

reg [14:0] div = 15'd0;
wire       tick = div == ROAR_STEP - 1;
reg        busy = 1'b0;           // le scritture del passo stanno uscendo

always @(posedge clk) begin
    we <= 1'b0;
    div <= tick ? 15'd0 : div + 15'd1;
    if (reset) begin
        r_on <= 1'b0;
        busy <= 1'b0;
        s <= 16'hACE1;
        r <= 16'h1D2B;
        div <= 15'd0;
    end else begin
        if (busy) begin
            // una voce di partita appena partita ha il chip: le scritture rimaste si perdono
            if (k_ok && free) begin
                we <= 1'b1;
                addr <= k_reg;
                data <= k_val;
            end
            k <= k + 5'd1;
            if (k == 5'd26) busy <= 1'b0;
        end
        if (tick) begin
            s <= s_n;
            r <= r_n;
            {g_setup, g_gate, g_filt, g_coff, g_con, g_wrun, g_wend, g_wstart, g_end} <= 9'd0;
            if (r_on) begin
                k <= 5'd0;
                busy <= free;
                if (restart) again <= 1'b0;
                // muro di voci
                if (free && setup) begin
                    g_setup <= 1'b1;
                    setup <= 1'b0;
                    wall_gate <= tt < WALL_HOLD;
                    wall_open <= 1'b0;
                end else if (wall_gate) begin
                    g_gate <= 1'b1;
                    gate_v <= 8'h81;
                    wall_gate <= 1'b0;
                    wall_open <= 1'b1;
                end else if (breath_open != wall_open) begin
                    g_gate <= 1'b1;
                    gate_v <= {7'b1000000, breath_open};
                    wall_open <= breath_open;
                end
                // respiro
                p1 <= p1_n;
                p2 <= p2_n;
                p3 <= p3_n;
                fc_q <= fc;
                g_filt <= 1'b1;
                // applausi
                if (clap_left != 3'd0) begin
                    clap_left <= clap_left - 3'd1;
                    g_coff <= clap_left == 3'd1;
                end else if (clap_gap != 7'd0) begin
                    clap_gap <= clap_gap - 7'd1;
                end else if (lev != 8'd0) begin
                    if (s_n[15:8] < lev) begin
                        g_con <= 1'b1;
                        clap_f <= 8'h10 | (s_n[7:0] & 8'h0B);
                        clap_left <= 3'd2 + {1'b0, s_n[5:4]} + {2'd0, lev[7]};
                    end
                    clap_gap <= 7'd12 + {2'd0, s_n[4:0]} + {2'd0, ~lev[7:3]};
                end
                // fischi (da capo: il conteggio riparte, anche con un fischio in corso)
                if (restart) wh_count <= 2'd0;
                if (wh_left != 9'd0) begin
                    wh_left <= wh_left - 9'd1;
                    wh_age <= wh_age + 9'd1;
                    wh_freq <= (wh_age + 9'd1 < {1'b0, wh_rise}) ? wh_freq + {8'd0, wh_up} : wh_freq - 16'd25;
                    g_wrun <= 1'b1;
                    g_wend <= wh_left == 9'd1;
                end else if (wcount < 2'd3 && tt >= WH_FROM && tt < WH_UNTIL && r_n[6:0] == 7'd0) begin
                    wh_left <= wlen;
                    wh_age <= 9'd0;
                    wh_rise <= wlen[8:2] + wlen[8:4];
                    wh_up <= 8'd96 + {2'd0, r_n[9:4]};
                    wh_freq <= wfreq0;
                    wh_ad <= r_n[15] ? 8'hB0 : 8'hC0;
                    g_wstart <= 1'b1;
                    wh_count <= wcount + 2'd1;
                end
                t <= tt + 12'd1;
                if (tt + 12'd1 >= ROAR_END) begin
                    g_end <= 1'b1;
                    r_on <= 1'b0;
                end
            end
        end
        // un punto, o una voce di partita che prende il chip: dopo il passo dello stesso ciclo
        if (trigger) begin
            r_on <= 1'b1;
            t <= 12'd0;
            setup <= 1'b1;
            again <= 1'b0;
            wall_gate <= 1'b1;
            wh_count <= 2'd0;
        end else if (lost && r_on) begin
            setup <= 1'b1;
            again <= t < WALL_HOLD;
            wall_open <= 1'b0;
            clap_left <= 3'd0;
            wh_left <= 9'd0;
        end
    end
end

endmodule
