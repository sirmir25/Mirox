#![no_std]
#![no_main]
#![feature(abi_x86_interrupt)]

extern crate alloc;

mod gdt;
mod idt;
mod mm;
mod serial;

use alloc::vec;
use alloc::string::String;
use boot_api::{BootInfo, MemoryKind, BOOT_MAGIC};
use core::panic::PanicInfo;

// ── Logging macro (writes to COM1 serial) ─────────────────────────────────────

#[macro_export]
macro_rules! kprintln {
    () => { crate::serial::write_str("\n"); };
    ($fmt:literal $(, $arg:expr)* $(,)?) => {{
        crate::serial::_print(format_args!(concat!($fmt, "\n") $(, $arg)*));
    }};
}

// ── Kernel entry point ────────────────────────────────────────────────────────

#[no_mangle]
pub extern "C" fn kernel_main(boot_info: *const BootInfo) -> ! {
    x86_64::instructions::interrupts::disable();

    serial::init();
    kprintln!("\n=== Mirox kernel B2 ===");

    let info = unsafe { &*boot_info };
    if info.magic != BOOT_MAGIC {
        kprintln!("FATAL: bad boot magic {:#x}", info.magic);
        halt();
    }

    // Print memory map
    kprintln!("Memory map ({} regions):", info.mem_region_len);
    let usable_mb = {
        let mut bytes: u64 = 0;
        for i in 0..info.mem_region_len as usize {
            let r = &info.mem_regions[i];
            let tag = match r.kind {
                MemoryKind::Usable           => "USABLE  ",
                MemoryKind::Reserved         => "RESERVED",
                MemoryKind::AcpiReclaimable  => "ACPI    ",
                MemoryKind::Mmio             => "MMIO    ",
                MemoryKind::BootloaderData   => "BOOTDATA",
                MemoryKind::KernelAndModules => "KERNEL  ",
                MemoryKind::FramebufferData  => "FRAMEBUF",
            };
            kprintln!("  [{}] {:#012x}-{:#012x}  ({} KiB)",
                tag, r.base, r.base + r.length, r.length / 1024);
            if r.kind == MemoryKind::Usable {
                bytes += r.length;
            }
        }
        bytes / (1024 * 1024)
    };
    kprintln!("Usable RAM: {} MiB", usable_mb);

    // ── B2: memory management ─────────────────────────────────────────────────
    mm::init(info);

    // ── Processor state ───────────────────────────────────────────────────────
    gdt::init();
    kprintln!("GDT loaded");

    idt::init();
    kprintln!("IDT loaded");

    x86_64::instructions::interrupts::enable();

    // ── Heap smoke-test ───────────────────────────────────────────────────────
    {
        let v = vec![1u64, 2, 3, 4, 42];
        kprintln!("Heap test: vec {:?}  len={}", v, v.len());

        let s = String::from("Mirox heap OK");
        kprintln!("Heap test: \"{}\"", s);
    }

    kprintln!("\nMirox kernel OK — B2 milestone");
    kprintln!("Halting.");

    halt();
}

fn halt() -> ! {
    loop {
        x86_64::instructions::hlt();
    }
}

#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    x86_64::instructions::interrupts::disable();
    serial::_print(format_args!("\nKERNEL PANIC: {}\n", info));
    loop {
        x86_64::instructions::hlt();
    }
}
