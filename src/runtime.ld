ENTRY(isles_native_frame)
SECTIONS {
  . = 64;
  .text : { *(.text*) }
  .rodata : { *(.rodata*) }
  .data : { *(.data*) *(.got*) }
  . = 49152;
  .bss (NOLOAD) : { *(.bss*) *(COMMON) }
  /DISCARD/ : { *(.comment) *(.note*) *(.eh_frame*) }
}
ASSERT(SIZEOF(.bss) < 16384, "Extension state exceeds allocation")
ASSERT(ADDR(.data) + SIZEOF(.data) < 32768, "Extension code exceeds RX area")
