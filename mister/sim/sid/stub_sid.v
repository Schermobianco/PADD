// SID finto per writes.cpp: al posto del SID del core C64 stampa ogni scrittura nei registri del primo
// chip ("W indirizzo valore"), così si registra la sequenza del player senza simulare il suono. Il
// secondo chip (voci di partita e boato, bus `_r`) ha il suo banco: roar.ps1.

`timescale 1ns / 1ps

module sid_top #(
    parameter MULTI_FILTERS = 0,
    parameter DUAL = 1
) (
    input  wire        reset,
    input  wire        clk,
    input  wire        ce_1m,
    input  wire [1:0]  cs,
    input  wire        we,
    input  wire [4:0]  addr,
    input  wire [7:0]  data_in,
    output wire [7:0]  data_out,
    input  wire        we_r,
    input  wire [4:0]  addr_r,
    input  wire [7:0]  data_in_r,
    input  wire [12:0] fc_offset_l,
    input  wire [7:0]  pot_x_l,
    input  wire [7:0]  pot_y_l,
    input  wire [17:0] ext_in_l,
    output wire [17:0] audio_l,
    input  wire [12:0] fc_offset_r,
    input  wire [7:0]  pot_x_r,
    input  wire [7:0]  pot_y_r,
    input  wire [17:0] ext_in_r,
    output wire [17:0] audio_r,
    output wire [47:0] scope,
    input  wire [1:0]  filter_en,
    input  wire [1:0]  mode,
    input  wire [3:0]  cfg,
    input  wire [6:0]  gain_1,
    input  wire [6:0]  gain_2,
    input  wire [6:0]  gain_3,
    input  wire [6:0]  gain_1_r,
    input  wire [6:0]  gain_2_r,
    input  wire [6:0]  gain_3_r,
    input  wire        ld_clk,
    input  wire [11:0] ld_addr,
    input  wire [15:0] ld_data,
    input  wire        ld_wr
);

assign data_out = 8'd0;
assign audio_l = 18'd0;
assign audio_r = 18'd0;
assign scope = 48'd0;

always @(posedge clk)
    if (we && cs[0]) $display("W %02x %02x", addr, data_in);

endmodule
