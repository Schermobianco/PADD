// Sfondo degli avversari del core MiSTer (come rust/game/src/backdrop.rs): nella scalata di NEXT contro la
// CPU, dietro il campo, il cielo del personaggio. Lo disegna il firmware RISC-V (rust/mister-ui/src/bg.rs)
// a ogni frame in un'immagine di 160x120 pixel a 16 colori, mostrata a pixel doppi (2x2): qui l'immagine
// e la tavolozza. pong_top lo mette solo sui pixel di sfondo del campo (`bg` di pong_render): mezzeria,
// palla, racchette e scritte ci stanno sopra.
//
// Un solo banco: con due (19 blocchi M10K) la sintesi superava il tetto dei blocchi RAM e spostava in
// logica le RAM piccole del resto del core (gamma, classifica, cache del processore, scaler): 10.000 ALM
// in più e il clock HDMI fuori tempo. Il firmware disegna l'immagine nella sua RAM e la copia qui tutta
// insieme all'inizio del frame, in pochi microsecondi (qualche riga del raster): al più le prime righe
// mostrano per un frame l'immagine di prima, che su uno sfondo lento non si vede.
//
// Registri del firmware (indirizzi in parole, scritture, nel dominio di clk_cpu):
//   0x2000-0x295F  immagine: 20 parole per riga, 8 pixel per parola (4 bit ciascuno, il primo nei bit
//                  bassi); colore 0 = niente sfondo (resta il nero del campo)
//   0x2970-0x297F  tavolozza: 16 colori RGB a 24 bit (la voce 0 non si usa)
//   0x2980         fine del frame: [0] sfondo acceso ([1] scambio: ignorato, c'è un banco solo)
// I due clock vengono dalla stessa PLL con i fronti allineati: passaggi registro a registro.
//
// Pixel: la parola (vc / 2) * 20 + hc / 16, il pixel hc / 2 % 8; due cicli dopo hc il colore, nei tre
// cicli del pixel come i renderer.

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
    output wire        active,         // sfondo acceso (le tribune di stands_render ci stanno sopra)
    output reg         px_on = 1'b0,   // sfondo acceso e pixel con un colore
    output reg  [23:0] px_rgb = 24'd0
);

localparam integer WORDS = 2400;       // 160 x 120 pixel a 4 bit

reg [31:0] img [0:WORDS - 1];
reg [23:0] pal [0:15];

// ---- firmware (clk_cpu)
reg        on_c = 1'b0;
always @(posedge clk_cpu) begin
    if (cpu_wr && cpu_addr[13] && cpu_addr < 14'h2000 + WORDS)
        img[cpu_addr[11:0]] <= cpu_wdata;
    if (cpu_wr && cpu_addr[13:4] == 10'h297)
        pal[cpu_addr[3:0]] <= cpu_wdata[23:0];
    if (cpu_wr && cpu_addr == 14'h2980)
        on_c <= cpu_wdata[0];
end

// ---- video (clk): l'accensione cambia solo fra un frame e l'altro (riga 261)
reg        on = 1'b0;
always @(posedge clk)
    if (ce_pix && hc == 9'd0 && vc == 9'd261)
        on <= on_c;
assign active = on;

reg [31:0] word;
reg [2:0]  nib;
reg        in_area;
wire [11:0] raddr = {vc[8:1], 4'd0} + {2'd0, vc[8:1], 2'd0} + {7'd0, hc[8:4]};
always @(posedge clk) begin
    word <= img[raddr];
    nib <= hc[3:1];
    in_area <= hc < 9'd320 && vc < 9'd240;
end
wire [3:0] idx = word[{nib, 2'b00} +: 4];
always @(posedge clk) begin
    px_rgb <= pal[idx];
    px_on <= on && in_area && idx != 4'd0;
end

endmodule
