// Generato da tools/gen_mister_fw.py: non modificare a mano.
// Firmware RISC-V (rust/mister-fw), impronta dei sorgenti a37f6637e8f09de3
localparam integer FW_ROM_BYTES = 524288;   // ROM nella DDR3 (paddws_fw.rom): codice e costanti
localparam integer FW_RAM_BYTES = 32768;   // BRAM: .bss e stack, dall'indirizzo FW_ROM_BYTES
localparam integer FW_IMAGE_BYTES = 411856;   // byte usati di paddws_fw.rom
localparam integer FW_BSS_END = 531192;   // fine di .bss: sopra c'è lo stack
