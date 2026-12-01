// Boato del pubblico a ogni punto, con le tribune accese (OSD Stands & glass): lo stesso modello a numeri
// interi di rust/sid/src/crowd.rs (stessi campioni: impronta 0x3F370E48 nel suo test e nel banco
// sim/sid/crowd.ps1). Un passo a 31.250 Hz (20 MHz / 640):
// - il muro di voci: rumore da un LFSR a 16 bit in un passa-banda (due filtri a un polo in basso meno uno
//   lento), con un inviluppo (attacco lineare di 0,13 s, tenuta di 0,45 s, coda esponenziale di circa
//   1,5 s) e un'ondulazione lenta, tre onde triangolari: la folla respira;
// - applausi: raffiche di 8-16 ms di rumore filtrato, più fitte quando la folla è forte;
// - fischi: al più tre nei primi tre quarti di secondo, onde triangolari che salgono e scendono.
// Il passo si fa in 8 cicli con un solo moltiplicatore 18x18 (un DSP): fatto in un ciclo prendeva una
// quarantina di DSP e il clock di sistema usciva dai tempi. Le moltiplicazioni per costanti sono somme di
// scorrimenti. Stesse operazioni del modello nello stesso ordine, interi con segno a 32 bit come gli i32
// di Rust. Il passo comincia 16 cicli prima della fine dei 640 e il campione è pronto prima della fine.
// pong_top somma l'uscita all'audio con il volume degli effetti.

`timescale 1ns / 1ps

module crowd (
    input  wire               clk,        // 20 MHz
    input  wire               reset,      // il boato si ferma
    input  wire               trigger,    // impulso: un punto (il boato riparte al passo dopo)
    output reg  signed [17:0] sample = 18'sd0   // campione del passo (picco circa 16.000)
);

localparam integer DIV = 640;
localparam integer START = DIV - 16;      // ciclo del periodo in cui comincia il passo

reg [9:0]  div = 10'd0;
reg        go = 1'b0;                     // punto arrivato, per il prossimo passo
reg [2:0]  st = 3'd0;                     // fase del passo (0 = in attesa)

// stato del modello
reg [15:0] s = 16'hACE1, r = 16'h1D2B;
reg        on = 1'b0;
reg [1:0]  phase = 2'd0;
reg signed [31:0] env = 0, lp1 = 0, lp2 = 0, lp3 = 0, cn1 = 0, cn2 = 0;
reg [31:0] hold = 0, t = 0;
reg [5:0]  t48 = 6'd0;                    // t % 48
reg [15:0] p1 = 16'd0, p2 = 16'd0, p3 = 16'd0, wh_ph = 16'd0;
reg signed [31:0] clap_left = 0, clap_amp = 0, wh_left = 0, wh_age = 0, wh_rise = 0;
reg [31:0] wh_step = 0;
reg [1:0]  wh_count = 2'd0;

// valori del passo in corso
reg signed [31:0] band = 0, wob = 0, roar = 0, clap = 0, whistle = 0;
reg signed [17:0] ma = 18'sd0, mb = 18'sd0;
wire signed [35:0] mprod = ma * mb;       // l'unico moltiplicatore: operandi scritti nella fase prima

// onda triangolare dalla fase a 16 bit: da -16384 a 16384 (`tri` è una parola riservata)
function signed [31:0] tri_wave(input [15:0] p);
    reg signed [31:0] d;
    begin
        d = $signed({16'd0, p}) - 32'sd32768;
        tri_wave = (d < 0 ? -d : d) - 32'sd16384;
    end
endfunction

// variabili delle fasi (assegnamenti bloccanti, come le righe del modello)
reg [15:0]        ns, nr;
reg               bit0;
reg signed [31:0] n, ta, tb, tc, tw, amp, len;

always @(posedge clk) begin
    if (trigger) go <= 1'b1;
    div <= (div == DIV - 1) ? 10'd0 : div + 10'd1;
    if (reset) begin
        on = 1'b0;
        go <= 1'b0;
        st <= 3'd0;
        sample <= 18'sd0;
    end else case (st)
        3'd0: if (div == START) begin
            // un punto: il boato riparte dall'intensità che ha
            if (go || trigger) begin
                go <= 1'b0;
                on = 1'b1;
                phase = 2'd0;
                hold = 0;
                t = 0;
                t48 = 6'd0;
                wh_count = 2'd0;
            end
            // rumore e caso
            bit0 = s[0] ^ s[2] ^ s[3] ^ s[5];
            ns = {bit0, s[15:1]};
            s = ns;
            n = $signed({20'd0, ns[11:0]}) - 32'sd2048;
            nr = r ^ {r[8:0], 7'd0};
            nr = nr ^ {9'd0, nr[15:9]};
            nr = nr ^ {nr[7:0], 8'd0};
            r = nr;
            // filtri: passa-banda del boato e rumore degli applausi
            lp1 = lp1 + ((n - lp1) >>> 2);
            lp2 = lp2 + ((lp1 - lp2) >>> 2);
            lp3 = lp3 + ((lp2 - lp3) >>> 5);
            band = lp2 - lp3;
            cn1 = cn1 + ((n - cn1) >>> 1);
            cn2 = cn2 + ((cn1 - cn2) >>> 1);
            if (!on)
                sample <= 18'sd0;
            else begin
                // inviluppo
                case (phase)
                    2'd0: begin
                        env = env + 1;
                        if (env >= 4095) begin
                            env = 4095;
                            phase = 2'd1;
                        end
                    end
                    2'd1: begin
                        hold = hold + 1;
                        if (hold >= 14063) phase = 2'd2;
                    end
                    default: if (t48 == 6'd0) begin
                        env = env - ((env >>> 8) + 1);
                        if (env <= 0) begin
                            env = 0;
                            on = 1'b0;
                        end
                    end
                endcase
                t = t + 1;
                t48 = (t48 == 6'd47) ? 6'd0 : t48 + 6'd1;
                // la folla respira: per 45, 27 e 18 con gli scorrimenti
                p1 = p1 + 16'd7;
                p2 = p2 + 16'd11;
                p3 = p3 + 16'd18;
                ta = tri_wave(p1);
                tb = tri_wave(p2);
                tc = tri_wave(p3);
                wob = 256 + (((ta <<< 5) + (ta <<< 3) + (ta <<< 2) + ta + (tb <<< 4) + (tb <<< 3) + (tb <<< 1) + tb +
                              (tc <<< 4) + (tc <<< 1)) >>> 14);
                ma <= band[17:0];
                mb <= env[17:0];
                st <= 3'd1;
            end
        end
        3'd1: begin
            // (band * env) >> 12, poi per l'ondulazione
            ma <= mprod[29:12];
            mb <= wob[17:0];
            st <= 3'd2;
        end
        3'd2: begin
            roar = $signed(mprod[31:0]) >>> 8;
            // applausi
            clap = 0;
            if (clap_left > 0) begin
                ma <= cn2[17:0];
                mb <= clap_amp[17:0];
                st <= 3'd3;
            end else begin
                if ($signed({16'd0, r}) < (env >>> 6)) begin
                    clap_left = 256 + $signed({24'd0, s[7:0]});
                    clap_amp = 102 + $signed({25'd0, s[14:8]});
                end
                st <= 3'd5;
            end
        end
        3'd3: begin
            // (cn2 * clap_amp) >> 8, poi per la coda della raffica
            ma <= mprod[25:8];
            mb <= clap_left[17:0];
            st <= 3'd4;
        end
        3'd4: begin
            clap = $signed(mprod[31:0]) >>> 9;
            clap_left = clap_left - 1;
            st <= 3'd5;
        end
        3'd5: begin
            // fischi
            whistle = 0;
            if (wh_left > 0) begin
                wh_ph = wh_ph + wh_step[15:0];
                if (wh_age < wh_rise) begin
                    if (!wh_age[0]) wh_step = wh_step + 1;
                end else if (wh_age[2:0] == 3'd0)
                    wh_step = wh_step - 1;
                amp = wh_age;
                if (wh_left < amp) amp = wh_left;
                if (amp > 1024) amp = 1024;
                tw = tri_wave(wh_ph);
                tw = (tw <<< 8) + (tw <<< 5) + (tw <<< 4) + (tw <<< 1) + tw;   // per 307
                ma <= tw[31:14];
                mb <= amp[17:0];
                st <= 3'd6;
            end else begin
                if (wh_count < 2'd3 && t > 1562 && t < 24062 && r < 16'd9) begin
                    len = 4688 + $signed({20'd0, s[11:0]});
                    wh_left = len;
                    wh_age = 0;
                    wh_rise = (len >>> 1) - (len >>> 3);
                    wh_step = 2726 + ((({22'd0, s[15:6]} << 1) + {22'd0, s[15:6]}) >> 2);
                    wh_count = wh_count + 2'd1;
                end
                st <= 3'd7;
            end
        end
        3'd6: begin
            whistle = $signed(mprod[31:0]) >>> 10;
            wh_age = wh_age + 1;
            wh_left = wh_left - 1;
            st <= 3'd7;
        end
        default: begin
            sample <= (roar + (clap >>> 1) + whistle) <<< 3;
            st <= 3'd0;
        end
    endcase
end

endmodule
