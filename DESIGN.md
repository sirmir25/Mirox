# Mirox — Design Charter

Mirox is a from-scratch x86-64 kernel written in Rust. It boots via UEFI, owns
its own boot protocol, memory manager, and CPU setup — it shares **no code** with
Linux, BSD, or any existing kernel. The only thing it inherits from the wider
world is the hardware-mandated **System V AMD64 calling convention** (used by
Linux, the BSDs, illumos, and macOS alike — it is not "the Linux ABI").

This document is the north star for the subsystems that don't exist yet
(syscalls, processes, VFS, drivers). The goal is a deliberate **hybrid** of three
traditions rather than a clone of any one of them.

## What Mirox is NOT

- **Not Linux-compatible.** No `/proc`-as-API contract, no Linux syscall numbers,
  no glibc/ABI bug-for-bug compatibility, no cgroups/namespaces baggage.
- **Not POSIX-bound.** POSIX is a reference, not a cage. Where POSIX is good
  (file descriptors, `fork` semantics' clarity) we follow it; where it ossifies
  bad 1980s decisions we diverge openly.
- **Not a microkernel purist nor a monolith purist.** See "Kernel shape" below.

## What Mirox borrows, and from whom

| Concern              | Tradition taken | Rationale |
|----------------------|-----------------|-----------|
| Everything-is-a-file | **Unix**        | Uniform object model: files, devices, pipes, sockets all reached through one descriptor namespace. |
| Syscall numbering & stability | **BSD** | Flat, append-only, well-documented syscall table; numbers never reused. No Linux-style per-arch divergence. |
| `sysctl` config tree | **BSD**         | Hierarchical, typed kernel knobs (`kern.*`, `vm.*`, `hw.*`) instead of an ad-hoc `/proc` + `/sys` split. |
| Device model         | **Linux (pragmatic)** | A single driver model with hotplug and a unified bus abstraction beats BSD's historically per-subsystem glue. |
| Memory zones / frame allocator | **own** (Linux-influenced) | Bitmap frame allocator (already implemented), zone-aware later. |
| Capability / security | **BSD (Capsicum-style)** | Capability-oriented sandboxing as a first-class primitive, not bolted on like Linux LSMs. |
| Userland tone        | **Unix**        | Small, composable tools; text streams as the default interchange. |

## Kernel shape

Mirox is a **hybrid kernel**: a monolithic core for the hot paths (scheduler, VM,
the primary filesystem) with the option to move non-critical drivers
(filesystems, network protocols, USB) into isolated user-space servers reached
over a synchronous message port. Lean monolith first; carve out servers only
where isolation pays for the IPC cost.

## Naming & ABI conventions (binding for new code)

- **Identity string:** `Mirox`. Boot magic is `"MIROX_BO"`
  (`0x4D49524F585F424F`), defined once in `boot-api`.
- **Syscall ABI:** System V AMD64 register passing. Syscall number in `rax`;
  args in `rdi, rsi, rdx, r10, r8, r9` (kernel-entry convention, `rcx`/`r11`
  clobbered by `syscall`). This is the hardware convention, *not* a Linux
  borrowing — Mirox assigns its **own** syscall numbers from a flat BSD-style
  table starting at 0.
- **Error reporting:** negated error code in `rax` on failure (`-Exxx`), like
  the SysV convention; error names are Mirox's own `mx_errno` set, seeded from
  the common Unix names (`EAGAIN`, `ENOENT`, …) but owned by Mirox.
- **Kernel symbols / source:** subsystem prefixes (`mm::`, `vfs::`, `proc::`),
  not Linux's underscore soup.

## Milestones

- **B1** — UEFI bootloader: load `kernel.elf`, hand off `BootInfo`. *(done)*
- **B2** — Memory management: frame allocator + kernel heap, GDT/IDT. *(done)*
- **B3** — Syscall gate + first Mirox syscalls (BSD-style table, Unix fd model).
- **B4** — Processes & scheduler.
- **B5** — VFS with the everything-is-a-file object model; `sysctl` tree.
- **B6** — Driver model + first user-space server.
