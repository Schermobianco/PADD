// Cache L2 della ROM del firmware: codice e costanti del processore di pong_logic_rv stanno nella
// DDR3 (file paddws_fw.rom, caricato dal .mra con la grafica, vedi gfx_ddr.v), e qui ne resta una
// copia delle righe usate di recente, nelle M10K.
//
// Le due cache del VexRiscv (istruzioni e dati, 4 KB ciascuna, righe da 32 byte) chiedono una riga
// alla volta sul loro bus Wishbone (classic, burst di 8 parole allineati alla riga, CTI 010 e 111
// sull'ultima). Questa cache, a mappatura diretta con le stesse righe, risponde come la BRAM di prima:
// se la riga c'è, una parola per ciclo dopo due cicli di controllo; se manca, la legge dalla DDR3 con
// un burst di 4 parole da 64 bit, la scrive qui e poi risponde come se ci fosse. La ROM è di sola
// lettura: nessuna scrittura da riportare nella DDR3.
//
// Una richiesta alla volta; se le chiedono tutte e due, prima la cache dati. Il download del .mra
// (`flush`) svuota la cache: il contenuto della DDR3 cambia, e intanto il processore è fermo.
//
// Tutto nel dominio di clk_cpu, come il processore e la DDR3 (DDRAM_CLK = clk_cpu).

`timescale 1ns / 1ps

module rom_cache #(
    parameter integer ROM_AW = 17,             // ROM in parole da 32 bit: 2^17 = 512 KB
    parameter integer LINES_AW = 10,           // righe da 32 byte: 2^10 = 32 KB
    parameter [28:0]  DDR_BASE = 29'h0600_0000 // la ROM nella DDR3, in parole da 64 bit (0x3000_0000)
) (
    input  wire              clk,
    input  wire              flush,            // download in corso: righe tutte da rileggere

    // richieste dalle cache del processore (Wishbone, solo letture; indirizzi in parole)
    input  wire              i_req,
    input  wire [ROM_AW-1:0] i_adr,
    input  wire [2:0]        i_cti,
    output wire              i_ack,
    input  wire              d_req,
    input  wire [ROM_AW-1:0] d_adr,
    input  wire [2:0]        d_cti,
    output wire              d_ack,
    output wire [31:0]       q,                // dato della parola confermata (tutte e due le porte)

    // DDR3 (Avalon, parole a 64 bit), attraverso ddr_arb
    input  wire              ddr_busy,
    output reg               ddr_rd = 1'b0,
    output reg  [28:0]       ddr_addr = 29'd0,
    output wire [7:0]        ddr_burstcnt,
    input  wire [63:0]       ddr_dout,
    input  wire              ddr_dout_ready,

    output reg               miss = 1'b0       // impulso a ogni riga letta dalla DDR3 (per le misure)
);

localparam integer TAG_W = ROM_AW - 3 - LINES_AW;   // indirizzo della riga oltre l'indice
localparam integer DAW = LINES_AW + 2;               // parole da 64 bit: 4 per riga

assign ddr_burstcnt = 8'd4;

// memorie: dati a 64 bit (4 per riga) e etichette con il bit di validità in cima
reg [63:0]      data [0:(1 << DAW) - 1];
reg [TAG_W:0]   tags [0:(1 << LINES_AW) - 1];
integer k;
initial for (k = 0; k < (1 << LINES_AW); k = k + 1) tags[k] = {(TAG_W + 1){1'b0}};

localparam [2:0] S_IDLE = 3'd0, S_TAG = 3'd1, S_HIT = 3'd2, S_REQ = 3'd3, S_FILL = 3'd4;
reg [2:0]  state = S_IDLE;
reg        sel = 1'b0;                     // porta servita: 0 istruzioni, 1 dati
reg        ack = 1'b0;
reg [1:0]  beat = 2'd0;
reg [LINES_AW-1:0] fcnt = {LINES_AW{1'b0}};

wire              req = sel ? d_req : i_req;
wire [ROM_AW-1:0] adr = sel ? d_adr : i_adr;
wire [2:0]        cti = sel ? d_cti : i_cti;
assign i_ack = ack && !sel;
assign d_ack = ack && sel;

// riga in lettura dalla DDR3: presa dall'indirizzo della richiesta, che il master tiene fermo
reg [LINES_AW-1:0] adr_fill = {LINES_AW{1'b0}};
reg [TAG_W-1:0]    tag_fill = {TAG_W{1'b0}};
always @(posedge clk)
    if (state == S_TAG) begin
        adr_fill <= adr[LINES_AW+2:3];
        tag_fill <= adr[ROM_AW-1:LINES_AW+3];
    end

// in attesa: la porta da servire adesso (prima i dati)
wire              pick = d_req ? 1'b1 : 1'b0;
wire [ROM_AW-1:0] pick_adr = pick ? d_adr : i_adr;

// etichette: lette con l'indirizzo della richiesta nuova (in attesa) o di quella in corso
wire [LINES_AW-1:0] t_raddr = (state == S_IDLE) ? pick_adr[LINES_AW+2:3] : adr[LINES_AW+2:3];
reg  [TAG_W:0]      tag_q;
always @(posedge clk) tag_q <= tags[t_raddr];
wire hit = tag_q == {1'b1, adr[ROM_AW-1:LINES_AW+3]};

// dati: come la BRAM di prima, nei burst si legge in anticipo la parola dopo (indirizzo + ack)
wire [2:0]     w_next = adr[2:0] + {2'd0, ack};
reg  [63:0]    data_q;
reg            hi_q = 1'b0;
always @(posedge clk) begin
    data_q <= data[{adr[LINES_AW+2:3], w_next[2:1]}];
    hi_q <= w_next[0];
end
assign q = hi_q ? data_q[63:32] : data_q[31:0];

always @(posedge clk) begin
    miss <= 1'b0;
    case (state)
        S_IDLE: begin
            ack <= 1'b0;
            if (flush) begin
                // svuotamento: una riga per ciclo, finché dura il download
                tags[fcnt] <= {(TAG_W + 1){1'b0}};
                fcnt <= fcnt + 1'd1;
            end else if (d_req || i_req) begin
                sel <= pick;
                state <= S_TAG;
            end
        end
        S_TAG: begin
            // etichetta della riga letta: c'è o va presa dalla DDR3
            if (!req)
                state <= S_IDLE;           // richiesta ritirata (reset del processore)
            else if (hit)
                state <= S_HIT;
            else begin
                ddr_addr <= DDR_BASE + {{(29 - ROM_AW + 1){1'b0}}, adr[ROM_AW-1:3], 2'b00};
                ddr_rd <= 1'b1;
                miss <= 1'b1;
                state <= S_REQ;
            end
        end
        S_HIT: begin
            // una parola per ciclo; dopo l'ultima del burst (o una lettura singola) si torna in attesa
            if (!req || (ack && cti != 3'b010)) begin
                ack <= 1'b0;
                state <= S_IDLE;
            end else
                ack <= 1'b1;
        end
        S_REQ: if (!ddr_busy) begin
            ddr_rd <= 1'b0;
            beat <= 2'd0;
            state <= S_FILL;
        end
        S_FILL: if (ddr_dout_ready) begin
            // la riga si completa anche se il processore nel frattempo è ripartito: l'Avalon vuole
            // che tutte le parole del burst siano lette
            data[{adr_fill, beat}] <= ddr_dout;
            beat <= beat + 2'd1;
            if (beat == 2'd3) begin
                tags[adr_fill] <= {1'b1, tag_fill};
                state <= S_IDLE;           // la richiesta (se c'è ancora) ora trova la riga
            end
        end
        default: state <= S_IDLE;
    endcase
end

endmodule
