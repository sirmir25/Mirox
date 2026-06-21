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

Requires the Rust **nightly** toolchain (pinned in `rust-toolchain.toml`) with
`rust-src`, plus `qemu`, `mtools`, and OVMF firmware.

> **Note:** the kernel uses `build-std`, which needs nightly. If a Homebrew
> stable `rustc` shadows rustup on your `PATH`, run `rustup default nightly` or
> put `~/.cargo/bin` ahead of `/opt/homebrew/bin`.

```sh
bash build/make-image.sh   # builds kernel + bootloader, makes build/mirox.img
bash build/qemu-run.sh     # boots the image in QEMU (serial on stdio)
```
