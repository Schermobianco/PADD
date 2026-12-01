// Generato da tools/gen_mister_fw.py: non modificare a mano.
// Firmware RISC-V (rust/mister-fw), impronta dei sorgenti d35e3925ab4b0f45
localparam integer FW_RAM_BYTES = 163840;   // BRAM: codice, costanti, .bss e stack
localparam integer FW_IMAGE_WORDS = 32741;   // parole nei file pong_fw_b*.hex
localparam integer FW_BSS_END = 146264;   // fine di .bss: sopra c'è lo stack
