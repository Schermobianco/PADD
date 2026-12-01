/* Firmware del core MiSTer: codice e costanti nella ROM (DDR3, file paddws_fw.rom caricato dal
   .mra, letta attraverso la cache L2 di rom_cache.v), .bss e stack nella RAM (BRAM di
   pong_logic_rv.v), subito dopo la ROM. Le dimensioni devono coincidere con map::ROM_SIZE e
   map::RAM_SIZE e con FW_ROM_BYTES e FW_RAM_BYTES di rtl/gen/pong_fw.vh (tools/gen_mister_fw.py
   controlla che codice, dati e stack ci stiano). */
MEMORY {
  ROM : ORIGIN = 0x00000000, LENGTH = 512K
  RAM : ORIGIN = 0x00080000, LENGTH = 32K
}
ENTRY(_start)
SECTIONS {
  .text : { KEEP(*(.text.init)) *(.text .text.*) } > ROM
  .rodata : ALIGN(4) { *(.srodata .srodata.*) *(.rodata .rodata.*) } > ROM
  /* niente dati inizializzati in scrittura: la RAM non ha un'immagine da caricare */
  .data : ALIGN(4) { *(.sdata .sdata.*) *(.data .data.*) } > RAM
  ASSERT(SIZEOF(.data) == 0, "il firmware non deve avere .data")
  .bss (NOLOAD) : ALIGN(4) { __bss_start = .; *(.sbss .sbss.*) *(.bss .bss.*) *(COMMON) . = ALIGN(4); __bss_end = .; } > RAM
  __stack_top = ORIGIN(RAM) + LENGTH(RAM);
  /DISCARD/ : { *(.eh_frame) *(.eh_frame_hdr) }
}
