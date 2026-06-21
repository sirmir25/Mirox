ENTRY(kernel_main)

SECTIONS {
    . = 0x200000;

    .text : ALIGN(4096) {
        KEEP(*(.text.kernel_main))
        *(.text .text.*)
    }

    .rodata : ALIGN(4096) {
        *(.rodata .rodata.*)
    }

    .data : ALIGN(4096) {
        *(.data .data.*)
        *(.got .got.plt)
    }

    .bss (NOLOAD) : ALIGN(4096) {
        __bss_start = .;
        *(.bss .bss.*)
        *(COMMON)
        __bss_end = .;
    }

    /DISCARD/ : {
        *(.dynamic)
        *(.dynsym .dynstr .rela.dyn .rela.plt)
        *(.eh_frame .eh_frame_hdr)
        *(.comment)
        *(.note*)
    }
}
