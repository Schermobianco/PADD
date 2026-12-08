// Generato da tools/gen_mister_fw.py: non modificare a mano.
// Firmware RISC-V (rust/mister-fw), impronta dei sorgenti d1351fa1095b284b
localparam integer FW_ROM_BYTES = 524288;   // ROM nella DDR3 (padd_fw.rom): codice e costanti
localparam integer FW_RAM_BYTES = 32768;   // BRAM: .bss e stack, dall'indirizzo FW_ROM_BYTES
localparam integer FW_IMAGE_BYTES = 431504;   // byte usati di padd_fw.rom
localparam integer FW_BSS_END = 531232;   // fine di .bss: sopra c'è lo stack
