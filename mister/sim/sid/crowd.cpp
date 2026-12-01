// Banco di prova di crowd.v (Verilator): gli stessi campioni del modello rust/sid/src/crowd.rs, come
// il suo test (`the_roar_matches_the_reference_model`): 1000 passi a vuoto, il punto, 2,4 s di boato
// (75.000 passi) con l'impronta 0x3F370E48 e il picco 15.600; poi il boato deve essere finito.
// Uso: crowd.ps1 (compila ed esegue).

#include <algorithm>
#include <cstdint>
#include <cstdio>
#include <cstdlib>

#include "Vcrowd.h"
#include "verilated.h"

double sc_time_stamp() { return 0; }

int main(int argc, char** argv) {
    Verilated::commandArgs(argc, argv);
    Vcrowd top;
    top.clk = 0;
    top.reset = 0;
    top.trigger = 0;
    top.eval();
    auto tick = [&]() {
        top.clk = 1;
        top.eval();
        top.clk = 0;
        top.eval();
    };
    // un passo: 640 cicli di clk (il passo si fa all'ultimo); con `point` il punto arriva al primo
    auto step = [&](bool point) -> int32_t {
        for (int k = 0; k < 640; k++) {
            top.trigger = point && k == 0;
            tick();
        }
        return int32_t(uint32_t(top.sample) << 14) >> 14;   // 18 bit con segno
    };
    int errors = 0;
    for (int i = 0; i < 1000; i++)
        if (step(false) != 0) errors++;
    uint32_t check = 0;
    int32_t peak = 0;
    for (int i = 0; i < 31250 * 24 / 10; i++) {
        const int32_t v = step(i == 0);
        check = check * 31 + uint32_t(v);
        peak = std::max(peak, std::abs(v));
    }
    int32_t after = 0;
    for (int i = 0; i < 100; i++) after |= step(false);
    std::printf("crowd.v: impronta %08X (attesa 3F370E48), picco %d (atteso 15600), dopo %s, %d campioni non nulli "
                "prima del punto\n",
                check, peak, after ? "suona ancora" : "silenzio", errors);
    return (check == 0x3F370E48u && peak == 15600 && !after && !errors) ? 0 : 1;
}
