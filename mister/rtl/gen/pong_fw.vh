// Generato da tools/gen_mister_fw.py: non modificare a mano.
// Firmware RISC-V (rust/mister-fw), impronta dei sorgenti 6963995dd4103a87
localparam integer FW_ROM_BYTES = 524288;   // ROM nella DDR3 (paddws_fw.rom): codice e costanti
localparam integer FW_RAM_BYTES = 32768;   // BRAM: .bss e stack, dall'indirizzo FW_ROM_BYTES
localparam integer FW_IMAGE_BYTES = 400780;   // byte usati di paddws_fw.rom
localparam integer FW_BSS_END = 531136;   // fine di .bss: sopra c'è lo stack
