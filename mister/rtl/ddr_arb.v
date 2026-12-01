// Arbitro della porta DDR3 del framework (Avalon, parole a 64 bit) fra due master nel dominio di
// clk_cpu (DDRAM_CLK = clk_cpu): 0 la cache L2 della ROM del firmware (rom_cache.v), 1 la grafica
// (gfx_ddr.v: caricamento del .mra e copie nella finestra dello schermo a oggetti). Il master 0 ha la
// precedenza: il processore aspetta la riga, la copia della grafica no.
//
// Una transazione alla volta: un master prende la porta (il ciclo dopo la sua richiesta, se è
// libera) e la tiene finché la richiesta non è accettata e, per una lettura, finché non sono arrivate
// tutte le parole del burst. Le scritture devono essere di una parola (BURSTCNT 1), come quelle di
// gfx_ddr. A un master che non ha la porta si mostra BUSY alto: per l'Avalon aspetta e basta.

`timescale 1ns / 1ps

module ddr_arb (
    input  wire        clk,

    // master 0
    output wire        m0_busy,
    input  wire [7:0]  m0_burstcnt,
    input  wire [28:0] m0_addr,
    input  wire        m0_rd,
    input  wire [63:0] m0_din,
    input  wire [7:0]  m0_be,
    input  wire        m0_we,
    output wire        m0_dout_ready,

    // master 1
    output wire        m1_busy,
    input  wire [7:0]  m1_burstcnt,
    input  wire [28:0] m1_addr,
    input  wire        m1_rd,
    input  wire [63:0] m1_din,
    input  wire [7:0]  m1_be,
    input  wire        m1_we,
    output wire        m1_dout_ready,

    // porta della DDR3 (DDRAM_DOUT va a tutti e due: conta DOUT_READY)
    input  wire        DDRAM_BUSY,
    output wire [7:0]  DDRAM_BURSTCNT,
    output wire [28:0] DDRAM_ADDR,
    input  wire        DDRAM_DOUT_READY,
    output wire        DDRAM_RD,
    output wire [63:0] DDRAM_DIN,
    output wire [7:0]  DDRAM_BE,
    output wire        DDRAM_WE
);

reg        own0 = 1'b0, own1 = 1'b0;   // chi ha la porta (al più uno)
reg        reading = 1'b0;             // lettura accettata: si aspettano le parole
reg  [7:0] left = 8'd0;                // parole della lettura ancora da arrivare

assign DDRAM_BURSTCNT = own1 ? m1_burstcnt : m0_burstcnt;
assign DDRAM_ADDR     = own1 ? m1_addr : m0_addr;
assign DDRAM_DIN      = own1 ? m1_din : m0_din;
assign DDRAM_BE       = own1 ? m1_be : m0_be;
// la richiesta passa solo dal master che ha la porta, e non dopo che è stata accettata
assign DDRAM_RD = !reading && (own0 ? m0_rd : own1 ? m1_rd : 1'b0);
assign DDRAM_WE = !reading && (own0 ? m0_we : own1 ? m1_we : 1'b0);

assign m0_busy = !own0 || reading || DDRAM_BUSY;
assign m1_busy = !own1 || reading || DDRAM_BUSY;
assign m0_dout_ready = own0 && reading && DDRAM_DOUT_READY;
assign m1_dout_ready = own1 && reading && DDRAM_DOUT_READY;

always @(posedge clk) begin
    if (!own0 && !own1) begin
        // porta libera: al master che la chiede (prima lo 0)
        if (m0_rd || m0_we)
            own0 <= 1'b1;
        else if (m1_rd || m1_we)
            own1 <= 1'b1;
    end else if (reading) begin
        if (DDRAM_DOUT_READY) begin
            left <= left - 8'd1;
            if (left == 8'd1) begin
                reading <= 1'b0;
                own0 <= 1'b0;
                own1 <= 1'b0;
            end
        end
    end else if (!DDRAM_BUSY) begin
        if (DDRAM_RD) begin
            // lettura accettata: la porta resta a questo master fino all'ultima parola
            reading <= 1'b1;
            left <= DDRAM_BURSTCNT;
        end else if (DDRAM_WE) begin
            own0 <= 1'b0;
            own1 <= 1'b0;
        end
    end
end

endmodule
