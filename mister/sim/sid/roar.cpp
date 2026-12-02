// Registra le scritture del boato del pubblico del core (rtl/roar.v) passo per passo, con un
// programma fisso di punti e di voci di partita che prendono il chip 2: è il riferimento del player
// Rust (rust/sid/tests/roar_writes.txt, verificato da cargo test -p paddws-sid). Lo registra roar.ps1.
//
// Formato: "P n" passo n; prima del passo "T" (un punto), "V 1" (una voce di partita prende il chip:
// il boato conta ma non scrive) e "V 0" (la voce lo lascia); "W r v" il boato scrive v nel registro r
// in quel passo.

#include <cstdint>
#include <cstdio>

#include "Vroar.h"
#include "verilated.h"

double sc_time_stamp() { return 0; }

static const uint64_t STEP = 20000;   // clk per passo (1 kHz a 20 MHz)
static const int STEPS = 15000;

// comandi prima del passo n: 'T', 'V' (prende), 'v' (lascia)
struct Cmd {
    int step;
    char c;
};
static const Cmd PROGRAM[] = {
    {100, 'T'},   // un punto
    {1500, 'T'},  // un altro nella coda
    {1800, 'V'},  // YOU WIN subito dopo un punto: il boato riparte dopo la voce
    {2700, 'v'},
    {6000, 'T'},
    {6100, 'V'},  // due voci di fila
    {6250, 'V'},
    {6500, 'v'},
    {9000, 'T'},
    {9800, 'V'},  // voce nella coda: il boato riprende da dove è
    {10100, 'v'},
    {12000, 'V'}, // voce senza boato, e un punto mentre la voce ha il chip
    {12050, 'T'},
    {12300, 'v'},
};

int main(int argc, char** argv) {
    Verilated::commandArgs(argc, argv);
    Vroar top;
    uint64_t cycle = 0;
    auto tick = [&]() {
        top.clk = 0;
        top.eval();
        top.clk = 1;
        top.eval();
        cycle++;
        top.trigger = 0;
        top.lost = 0;
    };
    top.reset = 1;
    top.trigger = top.lost = 0;
    top.free = 1;
    tick();
    top.reset = 0;
    // il primo passo del modulo è al ciclo STEP - 1 dopo il reset
    size_t pc = 0;
    for (int n = 0; n < STEPS; n++) {
        // comandi a metà del periodo prima del passo n
        while (cycle < uint64_t(n) * STEP + STEP / 2) tick();
        std::printf("P %d\n", n);
        while (pc < sizeof PROGRAM / sizeof PROGRAM[0] && PROGRAM[pc].step == n) {
            const char c = PROGRAM[pc].c;
            if (c == 'T') {
                top.trigger = 1;
                std::printf("T\n");
            } else if (c == 'V') {
                top.free = 0;
                top.lost = 1;
                std::printf("V 1\n");
            } else {
                top.free = 1;
                std::printf("V 0\n");
            }
            tick();
            pc++;
        }
        // il passo e le sue scritture (al più 27 cicli dopo)
        while (cycle < uint64_t(n + 1) * STEP + STEP / 2 - 100) {
            tick();
            if (top.we) std::printf("W %02x %02x\n", top.addr, top.data);
        }
    }
    return 0;
}
