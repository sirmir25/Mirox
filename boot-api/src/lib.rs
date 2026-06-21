#![no_std]

pub const BOOT_MAGIC: u64 = 0x4D49524F585F424F; // "MIROX_BO"
pub const MAX_MEM_REGIONS: usize = 128;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum MemoryKind {
    Usable              = 0,
    Reserved            = 1,
    AcpiReclaimable     = 2,
    Mmio                = 3,
    BootloaderData      = 4,
    KernelAndModules    = 5,
    FramebufferData     = 6,
}

#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct MemoryRegion {
    pub base:   u64,
    pub length: u64,
    pub kind:   MemoryKind,
    pub _pad:   u32,
}

/// Passed from bootloader to kernel via rdi (System V AMD64 calling convention).
#[derive(Debug)]
#[repr(C)]
pub struct BootInfo {
    pub magic:          u64,
    pub mem_region_len: u32,
    pub _pad:           u32,
    pub mem_regions:    [MemoryRegion; MAX_MEM_REGIONS],
    pub rsdp_addr:      u64,   // ACPI RSDP physical address (0 = not found)
    pub kernel_phys_start: u64,
    pub kernel_phys_end:   u64,
}
