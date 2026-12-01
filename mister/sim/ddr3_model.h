// Modello della porta DDR3 del framework MiSTer (Avalon, parole a 64 bit) per i banchi Verilator
// (sim/frames/frames.cpp, sim/rv/tb_rv.cpp). Una transazione alla volta, come la usa ddr_arb.v:
// la richiesta è accettata se non c'è una lettura in corso (BUSY alto durante la lettura), la prima
// parola di una lettura arriva LATENCY fronti di clk_cpu dopo, le altre del burst una per fronte. Le
// scritture sono di una parola. Indirizzi da 0x3000_0000 (in parole: BASE).
//
// Come una memoria vera, a ogni fronte di salita di clk_cpu il modello guarda le richieste del ciclo
// che finisce: `in` va preso prima di eval() (le uscite dei registri sono ancora quelle del ciclo),
// `edge` dopo, e le uscite del modello valgono per il ciclo che comincia.
//
// LATENCY di default 20 cicli di clk_cpu (333 ns a 60 MHz); PONG_DDR_LATENCY la cambia, per vedere
// quanto pesa una DDR3 più lenta (sul MiSTer la dividono anche Linux e lo scaler).

#pragma once

#include <algorithm>
#include <cstdint>
#include <cstdio>
#include <cstdlib>
#include <vector>

struct Ddr3Model {
    static constexpr uint32_t BASE = 0x06000000;
    int latency = 20;
    std::vector<uint64_t> mem = std::vector<uint64_t>(1 << 17, 0);   // 1 MB
    bool reading = false;
    int wait = 0;           // fronti alla prossima parola della lettura in corso
    uint32_t raddr = 0;     // prossima parola da dare
    unsigned left = 0;      // parole della lettura ancora da dare

    Ddr3Model() {
        if (const char* e = std::getenv("PONG_DDR_LATENCY")) latency = std::max(1, std::atoi(e));
    }

    // copia di un file alla posizione `offset` (byte dall'inizio, multiplo di 8), senza passare dal
    // caricamento del .mra
    void preload(const std::vector<uint8_t>& bytes, size_t offset) {
        for (size_t i = 0; i < bytes.size(); i++) {
            const size_t a = offset + i;
            if (a / 8 >= mem.size()) break;
            mem[a / 8] = (mem[a / 8] & ~(uint64_t(0xFF) << (8 * (a % 8)))) | (uint64_t(bytes[i]) << (8 * (a % 8)));
        }
    }

    // richieste del ciclo: prese prima del fronte di salita di clk_cpu
    struct In {
        bool rd = false, we = false;
        uint32_t addr = 0;
        unsigned burst = 1;
        uint64_t din = 0;
    } in;
    void sample(bool rd, bool we, uint32_t addr, unsigned burst, uint64_t din) { in = {rd, we, addr, burst, din}; }

    // fronte di salita di clk_cpu, dopo eval: le richieste prese con `sample`, le uscite per il ciclo dopo
    template <class Busy, class Ready, class Dout>
    void edge(Busy& busy, Ready& ready, Dout& dout) {
        const bool rd = in.rd, we = in.we;
        const uint32_t addr = in.addr;
        const unsigned burst = in.burst;
        const uint64_t din = in.din;
        ready = 0;
        if (reading) {
            if (--wait <= 0) {
                dout = raddr < mem.size() ? mem[raddr] : 0;
                ready = 1;
                raddr++;
                wait = 1;
                if (--left == 0) reading = false;
            }
        } else if (rd) {
            reading = true;
            raddr = addr - BASE;
            left = burst ? burst : 1;
            wait = latency;
        } else if (we) {
            const uint32_t a = addr - BASE;
            if (a < mem.size()) mem[a] = din;
        }
        busy = reading;
    }

    // stato per i checkpoint del simulatore dei frame
    template <class Io>
    void io(Io&& f) {
        f(mem.data(), mem.size() * sizeof mem[0]);
        f(&reading, sizeof reading); f(&wait, sizeof wait); f(&raddr, sizeof raddr); f(&left, sizeof left);
        f(&in, sizeof in);
    }
};

// file intero in un vettore (vuoto se non si legge)
inline std::vector<uint8_t> read_file(const char* path) {
    std::vector<uint8_t> v;
    if (FILE* f = std::fopen(path, "rb")) {
        int c;
        while ((c = std::fgetc(f)) != EOF) v.push_back(uint8_t(c));
        std::fclose(f);
    }
    return v;
}
