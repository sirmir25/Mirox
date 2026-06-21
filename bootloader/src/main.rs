#![no_std]
#![no_main]

extern crate alloc;

use alloc::vec::Vec;
use boot_api::{BootInfo, MemoryKind, MemoryRegion, BOOT_MAGIC, MAX_MEM_REGIONS};
use uefi::mem::memory_map::MemoryMap;
use uefi::prelude::*;
use uefi::proto::loaded_image::LoadedImage;
use uefi::proto::media::file::{File, FileAttribute, FileInfo, FileMode};
use uefi::proto::media::fs::SimpleFileSystem;
use uefi::{boot, cstr16};

// ── ELF64 types ───────────────────────────────────────────────────────────────

const ELF_MAGIC: [u8; 4] = [0x7f, b'E', b'L', b'F'];
const PT_LOAD: u32 = 1;

#[repr(C)]
struct Elf64Ehdr {
    e_ident:     [u8; 16],
    e_type:      u16,
    e_machine:   u16,
    e_version:   u32,
    e_entry:     u64,
    e_phoff:     u64,
    _e_shoff:    u64,
    _e_flags:    u32,
    _e_ehsize:   u16,
    e_phentsize: u16,
    e_phnum:     u16,
    _rest:       [u16; 3],
}

#[repr(C)]
struct Elf64Phdr {
    p_type:   u32,
    _p_flags: u32,
    p_offset: u64,
    p_vaddr:  u64,
    p_paddr:  u64,
    p_filesz: u64,
    p_memsz:  u64,
    _p_align: u64,
}

// ── Load segments from ELF data into physical memory ─────────────────────────

unsafe fn load_elf(data: &[u8]) -> Option<u64> {
    if data.len() < core::mem::size_of::<Elf64Ehdr>() {
        return None;
    }
    let hdr = &*(data.as_ptr() as *const Elf64Ehdr);
    if hdr.e_ident[..4] != ELF_MAGIC || hdr.e_ident[4] != 2 /* ELFCLASS64 */ {
        return None;
    }

    let ph_base = data.as_ptr().add(hdr.e_phoff as usize) as *const Elf64Phdr;

    for i in 0..hdr.e_phnum as usize {
        let ph = &*ph_base.add(i);
        if ph.p_type != PT_LOAD || ph.p_memsz == 0 {
            continue;
        }

        let pages = ((ph.p_memsz as usize) + 0xFFF) / 0x1000;
        let phys = ph.p_paddr;

        // Allocate at specific physical address
        match boot::allocate_pages(
            uefi::boot::AllocateType::Address(phys),
            uefi::boot::MemoryType::LOADER_DATA,
            pages,
        ) {
            Ok(_) => {}
            Err(e) => {
                log::error!("allocate_pages at {:#x} failed: {:?}", phys, e);
                return None;
            }
        }

        let dst = phys as *mut u8;
        // Copy file image
        let src = data.as_ptr().add(ph.p_offset as usize);
        core::ptr::copy_nonoverlapping(src, dst, ph.p_filesz as usize);
        // Zero BSS (memsz > filesz)
        if ph.p_memsz > ph.p_filesz {
            core::ptr::write_bytes(
                dst.add(ph.p_filesz as usize),
                0,
                (ph.p_memsz - ph.p_filesz) as usize,
            );
        }
        log::info!("  segment paddr={:#010x} filesz={:#x} memsz={:#x}", phys, ph.p_filesz, ph.p_memsz);
    }

    Some(hdr.e_entry)
}

// ── Read kernel.elf from the boot partition ───────────────────────────────────

fn read_kernel() -> Option<Vec<u8>> {
    let image_handle = boot::image_handle();
    let loaded_image = unsafe {
        boot::open_protocol::<LoadedImage>(
            boot::OpenProtocolParams {
                handle: image_handle,
                agent: image_handle,
                controller: None,
            },
            boot::OpenProtocolAttributes::GetProtocol,
        )
    }.ok()?;

    let device = loaded_image.device()?;
    // GetProtocol-opened ScopedProtocol must not be dropped — uefi's Drop asserts
    // close_protocol returns SUCCESS, but UEFI returns NOT_FOUND for GetProtocol.
    core::mem::forget(loaded_image);
    let mut fs = boot::open_protocol_exclusive::<SimpleFileSystem>(device).ok()?;
    let mut root = fs.open_volume().ok()?;

    let file_handle = root
        .open(cstr16!("kernel.elf"), FileMode::Read, FileAttribute::empty())
        .ok()?;

    let mut file = file_handle.into_regular_file()?;

    // Get file size via FileInfo
    let mut info_buf = [0u8; 512];
    let info: &FileInfo = file.get_info::<FileInfo>(&mut info_buf).ok()?;
    let size = info.file_size() as usize;

    if size == 0 {
        log::error!("kernel.elf is empty");
        return None;
    }
    log::info!("kernel.elf: {} bytes", size);

    let mut data = alloc::vec![0u8; size];
    let n = file.read(&mut data).ok()?;
    data.truncate(n);

    Some(data)
}

// ── Convert UEFI memory type to our MemoryKind ────────────────────────────────

fn convert_mem_type(ty: uefi::boot::MemoryType) -> MemoryKind {
    use uefi::boot::MemoryType;
    match ty {
        MemoryType::CONVENTIONAL => MemoryKind::Usable,
        MemoryType::ACPI_RECLAIM => MemoryKind::AcpiReclaimable,
        MemoryType::MMIO | MemoryType::MMIO_PORT_SPACE => MemoryKind::Mmio,
        MemoryType::LOADER_CODE | MemoryType::LOADER_DATA => MemoryKind::BootloaderData,
        _ => MemoryKind::Reserved,
    }
}

// ── UEFI entry point ──────────────────────────────────────────────────────────

#[entry]
fn main() -> Status {
    uefi::helpers::init().unwrap();
    log::info!("Mirox bootloader B1");

    // 1. Read kernel ELF
    log::info!("Loading kernel.elf...");
    let kernel_data = match read_kernel() {
        Some(d) => d,
        None => {
            log::error!("Failed to read kernel.elf from boot partition");
            boot::stall(5_000_000);
            return Status::ABORTED;
        }
    };

    // 2. Load ELF segments into physical memory
    log::info!("Parsing ELF...");
    let entry_point = unsafe {
        match load_elf(&kernel_data) {
            Some(e) => e,
            None => {
                log::error!("Invalid ELF");
                boot::stall(5_000_000);
                return Status::ABORTED;
            }
        }
    };
    log::info!("Kernel entry point: {:#x}", entry_point);

    // 3. Allocate BootInfo page (stays valid after ExitBootServices)
    let boot_info_phys = boot::allocate_pages(
        boot::AllocateType::AnyPages,
        boot::MemoryType::LOADER_DATA,
        1,
    ).expect("allocate BootInfo page").as_ptr() as *mut BootInfo;

    // 4. Exit boot services — UEFI is gone after this line
    // (log::info! cannot be used after this point)
    let mmap = unsafe { boot::exit_boot_services(boot::MemoryType::LOADER_DATA) };

    // 5. Fill BootInfo from memory map (no UEFI calls allowed after here)
    let boot_info = unsafe { &mut *boot_info_phys };
    boot_info.magic = BOOT_MAGIC;
    boot_info.rsdp_addr = 0;

    let mut n = 0usize;
    for region in mmap.entries() {
        if n >= MAX_MEM_REGIONS { break; }
        boot_info.mem_regions[n] = MemoryRegion {
            base:   region.phys_start,
            length: region.page_count * 0x1000,
            kind:   convert_mem_type(region.ty),
            _pad:   0,
        };
        n += 1;
    }
    boot_info.mem_region_len = n as u32;

    // 6. Jump to kernel (System V AMD64: first arg in rdi)
    let kernel_main: extern "C" fn(*const BootInfo) -> ! =
        unsafe { core::mem::transmute(entry_point as usize) };
    kernel_main(boot_info_phys as *const BootInfo);
}
