# Mirox

A from-scratch x86-64 operating system kernel written in Rust. Mirox shares no
code with Linux, BSD, or any existing kernel — it boots via UEFI and owns its
own boot protocol, memory manager, and CPU setup.

Mirox is a deliberate **hybrid** of three traditions rather than a clone of any
one: Unix's everything-is-a-file object model, BSD's flat append-only syscall
table and `sysctl` config tree, and Linux's pragmatic unified driver model. See
[`DESIGN.md`](DESIGN.md) for the full charter.

## Status

| Milestone | Description | State |
|-----------|-------------|-------|
| B1 | UEFI bootloader: load `kernel.elf`, hand off `BootInfo` | ✅ done |
| B2 | Memory management: frame allocator + kernel heap, GDT/IDT | ✅ done |
| B3 | Syscall gate + first Mirox syscalls | planned |
| B4 | Processes & scheduler | planned |
| B5 | VFS (everything-is-a-file) + `sysctl` tree | planned |
| B6 | Driver model + first user-space server | planned |

## Layout

```
boot-api/    Shared boot protocol (BootInfo, memory map, boot magic)
bootloader/  UEFI bootloader (x86_64-unknown-uefi): ELF loader + handoff
kernel/      The kernel (x86_64-unknown-none): mm, gdt, idt, serial
build/        Image-build and QEMU-run scripts
```

## Build & run

Mirox builds on Linux, Windows, and macOS. Every host needs the pinned Rust
**nightly** toolchain with `rust-src`, QEMU with OVMF/EDK2 firmware, and mtools.
The generated image is always `build/mirox.img`.

### Linux

Install host packages (Debian/Ubuntu example):

```sh
sudo apt install qemu-system-x86 ovmf mtools
rustup toolchain install nightly --component rust-src --target x86_64-unknown-uefi
bash build/make-image.sh
bash build/qemu-run.sh
```

Fedora uses `qemu-system-x86`, `edk2-ovmf`, and `mtools`; Arch uses `qemu-full`,
`edk2-ovmf`, and `mtools`. The runner detects their common firmware layouts.
Set `MIROX_OVMF=/path/to/OVMF_CODE.fd` if your distribution stores it elsewhere.

### Windows

Native PowerShell builds are supported. Install Rust through rustup, QEMU, and
mtools, make sure their executables are on `PATH`, then run:

```powershell
rustup toolchain install nightly --component rust-src --target x86_64-unknown-uefi
powershell -ExecutionPolicy Bypass -File build\make-image.ps1
powershell -ExecutionPolicy Bypass -File build\qemu-run.ps1
```

If QEMU's firmware is outside its normal `Program Files` location, set it once:

```powershell
$env:MIROX_OVMF = "C:\path\to\edk2-x86_64-code.fd"
```

WSL2 is also supported: install the Linux packages inside WSL and use the Linux
commands above. Add `-display gtk` or another QEMU display option when a GUI is
available; the default runner keeps serial output in the terminal.

### macOS

```sh
brew install qemu mtools
rustup toolchain install nightly --component rust-src --target x86_64-unknown-uefi
bash build/make-image.sh
bash build/qemu-run.sh
```

The kernel uses Cargo `build-std`, so nightly is required on every host. The
repository's `rust-toolchain.toml` pins the toolchain and both x86-64 targets.
