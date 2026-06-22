#!/usr/bin/env bash
# Build Mirox bootable UEFI disk image: build/mirox.img
set -e
cd "$(dirname "$0")/.."

source "$HOME/.cargo/env" 2>/dev/null || true

# Mirox needs the nightly toolchain (build-std). A Homebrew `rustc` on PATH can
# shadow rustup's nightly, so put the nightly toolchain's bin dir up front.
NIGHTLY_BIN="$(dirname "$(rustup which --toolchain nightly rustc 2>/dev/null)" 2>/dev/null)"
if [ -n "$NIGHTLY_BIN" ] && [ -d "$NIGHTLY_BIN" ]; then
    export PATH="$NIGHTLY_BIN:$PATH"
fi

IMGFILE="build/mirox.img"
BOOTLOADER_EFI="target/x86_64-unknown-uefi/release/bootloader.efi"
KERNEL_ELF="target/x86_64-unknown-none/release/kernel"

# Each crate carries its own target + build-std in its .cargo/config.toml, so
# build from inside each directory (cargo only reads config from CWD upward).
echo "==> Building kernel..."
( cd kernel && cargo build --release )

echo "==> Building bootloader..."
( cd bootloader && cargo build --release )

echo "==> Creating disk image (64 MiB)..."
dd if=/dev/zero of="$IMGFILE" bs=1M count=64 2>/dev/null

echo "==> Formatting FAT32..."
mformat -i "$IMGFILE" -F ::

echo "==> Installing files..."
mmd    -i "$IMGFILE" ::EFI
mmd    -i "$IMGFILE" ::EFI/BOOT
mcopy  -i "$IMGFILE" "$BOOTLOADER_EFI" "::EFI/BOOT/BOOTX64.EFI"
mcopy  -i "$IMGFILE" "$KERNEL_ELF"     "::kernel.elf"

echo ""
echo "Image ready: $IMGFILE"
echo "Run:  bash build/qemu-run.sh"
