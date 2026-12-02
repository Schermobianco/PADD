// Sfondo degli avversari del core MiSTer (come rust/game/src/backdrop.rs): nella scalata di NEXT contro la
// CPU, dietro il campo, il cielo del personaggio. Lo disegna il firmware RISC-V (rust/mister-ui/src/bg.rs)
// a ogni frame in un'immagine di 320x240 pixel a 16 colori, a piena risoluzione: qui l'immagine, in due
// banchi (uno si mostra, nell'altro si disegna il frame dopo: niente strappi), un piccolo motore di
// disegno e la tavolozza. pong_top lo mette solo sui pixel di sfondo del campo (`bg` di pong_render):
// mezzeria, palla, racchette e scritte ci stanno sopra.
//
// Il firmware non scrive l'immagine parola per parola: manda comandi al motore, che li esegue nel banco
// nascosto (dominio di clk_cpu, 60 MHz). Registri, indirizzi in parole, scritture:
//   0x2990  PX     un pixel: [8:0] x, [16:9] y, [20:17] colore (fuori dall'immagine: niente)
//   0x2991  SPAN   riga orizzontale da x0 a x1 escluso: [8:0] x0, [17:9] x1, [25:18] y, [29:26] colore;
//                  il firmware la taglia all'immagine. Quattro pixel per ciclo
//   0x2992  CLEAR  tutto il banco nascosto di un colore ([3:0], di solito 0): 19.200 cicli (0,32 ms)
//   0x2993  DENS   retino dei comandi SPAN che seguono: [4:0] densità 0-16 (16 = pieno, il valore
//                  all'accensione): si scrive il pixel (x, y) solo se la soglia di Bayer 4x4 è sotto la
//                  densità, come il retino ordinato del PC (`bayer` di backdrop.rs)
//   0x2994  LINE0  inizio di una linea: [9:0] x, [19:10] y, con segno (anche fuori dall'immagine)
//   0x2995  LINE1  fine della linea, [9:0] x, [19:10] y, con segno, [23:20] colore: la disegna (Bresenham,
//                  un pixel per ciclo, estremi compresi, solo i pixel dentro l'immagine)
//   0x2996  CUR    posizione delle immagini: [8:0] x (multiplo di 8), [16:9] y
//   0x2997  PX8    otto pixel di un'immagine alla posizione, il primo nei bit bassi (4 bit ciascuno, 0 =
//                  niente sfondo); la posizione va avanti di 8 e alla fine della riga passa alla dopo.
//                  Due cicli (le illustrazioni della fine di OMEGA, 9.600 parole per immagine)
//   0x2980  CTRL   fine del frame: [0] sfondo acceso, [1] scambio dei banchi
//   0x2970-0x297F  tavolozza: 16 colori RGB a 24 bit (la voce 0 non si usa: colore 0 = niente sfondo)
// Un comando che arriva mentre il motore lavora ferma il processore (`stall`: pong_logic_rv non conferma
// la scrittura) finché il motore non è libero; i comandi di disegno aspettano anche lo scambio chiesto e
// non ancora fatto, così non si disegna mai nel banco mostrato. Scambio, tavolozza e accensione valgono
// insieme allo scambio dei banchi dello schermo a oggetti (`ui_front` di ui_render, alla riga 261): lo
// sfondo e gli oggetti di un frame si vedono sempre insieme.
//
// Memoria: quattro RAM da 4 bit (il pixel x sta nella RAM x % 4, alla parola y * 80 + x / 4), due banchi
// da 19.200 parole ciascuna. I due clock vengono dalla stessa PLL con i fronti allineati: passaggi
// registro a registro.
//
// Pixel: due cicli dopo hc il colore, nei tre cicli del pixel come i renderer.

`timescale 1ns / 1ps

module bg_render (
    input  wire        clk,            // 20 MHz: video
    input  wire        clk_cpu,        // 60 MHz: firmware
    input  wire        ce_pix,
    input  wire [8:0]  hc,
    input  wire [8:0]  vc,
    input  wire        cpu_wr,
    input  wire [13:0] cpu_addr,
    input  wire [31:0] cpu_wdata,
    input  wire        ui_front,       // (clk_cpu) banco mostrato dello schermo a oggetti: cambia allo scambio
    output wire        stall,          // (clk_cpu) scrittura da non confermare ancora
    output wire        active,         // sfondo acceso (le tribune di stands_render ci stanno sopra)
    output reg         px_on = 1'b0,   // sfondo acceso e pixel con un colore
    output reg  [23:0] px_rgb = 24'd0
);

localparam integer GROUPS = 19200;     // parole di un banco: 320 x 240 / 4
localparam integer DEPTH = 2 * GROUPS;
localparam [13:0] A_CTRL = 14'h2980, A_PX = 14'h2990, A_SPAN = 14'h2991, A_CLEAR = 14'h2992,
                  A_DENS = 14'h2993, A_LINE0 = 14'h2994, A_LINE1 = 14'h2995, A_CUR = 14'h2996, A_PX8 = 14'h2997;

reg [3:0]  img0 [0:DEPTH - 1];
reg [3:0]  img1 [0:DEPTH - 1];
reg [3:0]  img2 [0:DEPTH - 1];
reg [3:0]  img3 [0:DEPTH - 1];
reg [23:0] pal_c [0:15];               // tavolozza scritta dal firmware...
reg [23:0] pal [0:15];                 // ...e quella del frame mostrato

// ---- banchi e scambio, tutto in clk_cpu (il video li legge registro a registro: cambiano alla riga 261)
reg        front = 1'b0;               // banco mostrato
reg        pending = 1'b0;             // scambio chiesto e non ancora fatto
reg        on_c = 1'b0;                // acceso, dall'ultimo CTRL
reg        on = 1'b0;                  // acceso nel frame mostrato
reg        uf_q = 1'b0;
wire       ui_flip = ui_front != uf_q;
integer    k;
always @(posedge clk_cpu) begin
    uf_q <= ui_front;
    if (ui_flip) begin
        on <= on_c;
        for (k = 0; k < 16; k = k + 1) pal[k] <= pal_c[k];
        if (pending) front <= ~front;
    end
end
assign active = on;

// ---- motore di disegno (clk_cpu)
wire       reg_area = cpu_addr[13:5] == 9'h14C;           // 0x2980-0x299F: CTRL e comandi
wire       is_draw = cpu_addr == A_PX || cpu_addr == A_SPAN || cpu_addr == A_CLEAR || cpu_addr == A_LINE1 ||
                     cpu_addr == A_PX8;
localparam [1:0] OP_IDLE = 2'd0, OP_SPAN = 2'd1, OP_LINE = 2'd2, OP_PX8 = 2'd3;
reg [1:0]  op = OP_IDLE;
wire       busy = op != OP_IDLE;
assign stall = reg_area && (busy || (is_draw && pending));
wire       accept = cpu_wr && is_draw && !busy && !pending;
wire [15:0] back_base = front ? 16'd0 : GROUPS[15:0];     // banco nascosto (il video legge l'altro, `raddr`)
reg [3:0]  col = 4'd0;
reg [4:0]  dens = 5'd16;

// segmenti (SPAN, PX, CLEAR): parole da ga a ga_end, pixel della riga fra x0 e x1
reg [15:0] ga = 16'd0, ga_end = 16'd0;
reg [8:0]  gx = 9'd0;                   // x del primo pixel della parola
reg [8:0]  x0 = 9'd0, x1 = 9'd0;
reg        all = 1'b0;                  // CLEAR: tutti i pixel
reg [3:0]  dmask = 4'hF;                // retino della riga: pixel x % 4 da scrivere
// immagini (PX8): posizione, otto pixel, seconda metà
reg [8:0]  cur_x = 9'd0;
reg [7:0]  cur_y = 8'd0;
reg [31:0] px8 = 32'd0;
reg        px8_hi = 1'b0;
wire [15:0] cur_base = back_base + {2'd0, cur_y, 6'd0} + {4'd0, cur_y, 4'd0} + {9'd0, cur_x[8:2]};

// Bayer 4x4 (riga y % 4): bit p acceso se la soglia del pixel p è sotto la densità d
function [3:0] bayer_row(input [1:0] y, input [4:0] d);
    reg [3:0] t0, t1, t2, t3;
    begin
        case (y)
            2'd0: begin t0 = 4'd0;  t1 = 4'd8;  t2 = 4'd2;  t3 = 4'd10; end
            2'd1: begin t0 = 4'd12; t1 = 4'd4;  t2 = 4'd14; t3 = 4'd6;  end
            2'd2: begin t0 = 4'd3;  t1 = 4'd11; t2 = 4'd1;  t3 = 4'd9;  end
            default: begin t0 = 4'd15; t1 = 4'd7; t2 = 4'd13; t3 = 4'd5; end
        endcase
        bayer_row = {{1'b0, t3} < d, {1'b0, t2} < d, {1'b0, t1} < d, {1'b0, t0} < d};
    end
endfunction

// comando in arrivo
wire [8:0]  c_x0 = cpu_wdata[8:0];
wire [8:0]  c_x1r = (cpu_addr == A_PX) ? cpu_wdata[8:0] + 9'd1 : cpu_wdata[17:9];
wire [8:0]  c_x1 = (c_x1r > 9'd320) ? 9'd320 : c_x1r;
wire [7:0]  c_y = (cpu_addr == A_PX) ? cpu_wdata[16:9] : cpu_wdata[25:18];
wire [3:0]  c_col = (cpu_addr == A_PX) ? cpu_wdata[20:17] : (cpu_addr == A_SPAN) ? cpu_wdata[29:26] :
                    (cpu_addr == A_LINE1) ? cpu_wdata[23:20] : cpu_wdata[3:0];
wire [15:0] row_base = back_base + {2'd0, c_y, 6'd0} + {4'd0, c_y, 4'd0};   // + y * 80
wire [8:0]  c_last = c_x1 - 9'd1;

// linee: Bresenham, estremi con segno a 10 bit
reg signed [9:0]  lx = 10'sd0, ly = 10'sd0, lx1 = 10'sd0, ly1 = 10'sd0;
reg signed [11:0] ldx = 12'sd0, ldy = 12'sd0, lerr = 12'sd0;   // dx >= 0, dy <= 0
reg               lsx = 1'b0, lsy = 1'b0;                     // passo indietro in x, in y
wire signed [9:0]  n_x1 = cpu_wdata[9:0], n_y1 = cpu_wdata[19:10];
wire signed [11:0] n_dx = {{2{n_x1[9]}}, n_x1} - {{2{lx[9]}}, lx};
wire signed [11:0] n_dy = {{2{n_y1[9]}}, n_y1} - {{2{ly[9]}}, ly};
wire signed [11:0] n_adx = n_dx[11] ? -n_dx : n_dx;
wire signed [11:0] n_ady = n_dy[11] ? -n_dy : n_dy;
wire signed [12:0] e2 = {lerr, 1'b0};
// i confronti con segno: una concatenazione è sempre senza segno e renderebbe senza segno tutto il
// confronto (con ldy negativo nessun passo, e il motore fermo per sempre sulla linea)
wire               step_x = e2 >= $signed({ldy[11], ldy});
wire               step_y = e2 <= $signed({ldx[11], ldx});
wire               l_end = lx == lx1 && ly == ly1;
wire               l_in = lx >= 10'sd0 && lx < 10'sd320 && ly >= 10'sd0 && ly < 10'sd240;
wire [7:0]         l_y8 = ly[7:0];
wire [15:0]        l_addr = back_base + {2'd0, l_y8, 6'd0} + {4'd0, l_y8, 4'd0} + {9'd0, lx[8:2]};

always @(posedge clk_cpu) begin
    if (cpu_wr && cpu_addr == A_DENS) dens <= cpu_wdata[4:0];
    if (cpu_wr && cpu_addr == A_CUR) begin
        cur_x <= cpu_wdata[8:0];
        cur_y <= cpu_wdata[16:9];
    end
    if (cpu_wr && cpu_addr == A_LINE0) begin
        lx <= cpu_wdata[9:0];
        ly <= cpu_wdata[19:10];
    end
    if (accept) begin
        col <= c_col;
        if (cpu_addr == A_PX8) begin
            // otto pixel: due parole, poi la posizione va avanti
            px8 <= cpu_wdata;
            px8_hi <= 1'b0;
            ga <= cur_base;
            op <= (cur_y < 8'd240) ? OP_PX8 : OP_IDLE;
            if (cur_x >= 9'd312) begin
                cur_x <= 9'd0;
                cur_y <= cur_y + 8'd1;
            end else
                cur_x <= cur_x + 9'd8;
        end else if (cpu_addr == A_LINE1) begin
            lx1 <= n_x1;
            ly1 <= n_y1;
            ldx <= n_adx;
            ldy <= -n_ady;
            lerr <= n_adx - n_ady;
            lsx <= n_dx[11];
            lsy <= n_dy[11];
            op <= OP_LINE;
        end else if (cpu_addr == A_CLEAR) begin
            all <= 1'b1;
            dmask <= 4'hF;
            ga <= back_base;
            ga_end <= back_base + GROUPS[15:0] - 16'd1;
            gx <= 9'd0;
            op <= OP_SPAN;
        end else if (c_y < 8'd240 && c_x0 < c_x1) begin
            all <= 1'b0;
            dmask <= (cpu_addr == A_SPAN) ? bayer_row(c_y[1:0], dens) : 4'hF;
            x0 <= c_x0;
            x1 <= c_x1;
            ga <= row_base + {9'd0, c_x0[8:2]};
            ga_end <= row_base + {9'd0, c_last[8:2]};
            gx <= {c_x0[8:2], 2'b00};
            op <= OP_SPAN;
        end
    end else if (op == OP_SPAN) begin
        ga <= ga + 16'd1;
        gx <= gx + 9'd4;
        if (ga == ga_end) op <= OP_IDLE;
    end else if (op == OP_PX8) begin
        ga <= ga + 16'd1;
        px8_hi <= 1'b1;
        if (px8_hi) op <= OP_IDLE;
    end else if (op == OP_LINE) begin
        if (l_end)
            op <= OP_IDLE;
        else begin
            lerr <= lerr + (step_x ? ldy : 12'sd0) + (step_y ? ldx : 12'sd0);
            if (step_x) lx <= lsx ? lx - 10'sd1 : lx + 10'sd1;
            if (step_y) ly <= lsy ? ly - 10'sd1 : ly + 10'sd1;
        end
    end
    if (cpu_wr && cpu_addr[13:4] == 10'h297)
        pal_c[cpu_addr[3:0]] <= cpu_wdata[23:0];
    if (cpu_wr && cpu_addr == A_CTRL) begin
        on_c <= cpu_wdata[0];
        if (cpu_wdata[1]) pending <= 1'b1;
    end else if (ui_flip)
        pending <= 1'b0;
end

// scritture: i quattro pixel della parola ga (segmenti) o il pixel della linea
wire [3:0] span_we;
genvar p;
generate
    for (p = 0; p < 4; p = p + 1) begin : wen
        wire [8:0] x = gx + p;
        assign span_we[p] = dmask[p] && (all || (x >= x0 && x < x1));
    end
endgenerate
wire        is_line = op == OP_LINE;
wire        is_px8 = op == OP_PX8;
wire [3:0]  we = is_line ? ((l_in ? 4'b0001 : 4'b0000) << lx[1:0]) : (op == OP_SPAN) ? span_we : is_px8 ? 4'b1111 :
                 4'b0000;
wire [15:0] wa = is_line ? l_addr : ga;
// dato di ognuna delle quattro RAM: il colore, o il pixel dell'immagine
wire [15:0] px4 = px8_hi ? px8[31:16] : px8[15:0];
wire [15:0] wd = is_px8 ? px4 : {4{col}};
always @(posedge clk_cpu) if (we[0]) img0[wa] <= wd[3:0];
always @(posedge clk_cpu) if (we[1]) img1[wa] <= wd[7:4];
always @(posedge clk_cpu) if (we[2]) img2[wa] <= wd[11:8];
always @(posedge clk_cpu) if (we[3]) img3[wa] <= wd[15:12];

// ---- video (clk)
wire [15:0] raddr = (front ? GROUPS[15:0] : 16'd0) + {1'b0, vc[7:0], 6'd0} + {3'd0, vc[7:0], 4'd0} +
                    {9'd0, hc[8:2]};
reg [3:0]  q0, q1, q2, q3;
reg [1:0]  sel;
reg        in_area;
always @(posedge clk) begin
    q0 <= img0[raddr];
    q1 <= img1[raddr];
    q2 <= img2[raddr];
    q3 <= img3[raddr];
    sel <= hc[1:0];
    in_area <= hc < 9'd320 && vc < 9'd240;
end
wire [3:0] idx = (sel == 2'd0) ? q0 : (sel == 2'd1) ? q1 : (sel == 2'd2) ? q2 : q3;
always @(posedge clk) begin
    px_rgb <= pal[idx];
    px_on <= on && in_area && idx != 4'd0;
end

endmodule
