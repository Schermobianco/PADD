// Generato da tools/gen_mister_fw.py: non modificare a mano.
// Firmware RISC-V (rust/mister-fw), impronta dei sorgenti 0f46b1193a45bd84
localparam integer FW_RAM_BYTES = 163840;   // BRAM: codice, costanti, .bss e stack
localparam integer FW_IMAGE_WORDS = 28765;   // parole nei file pong_fw_b*.hex
localparam integer FW_BSS_END = 120208;   // fine di .bss: sopra c'è lo stack
