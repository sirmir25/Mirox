#!/usr/bin/env bash
# Build Mirox bootable UEFI disk image: build/mirox.img
set -e
cd "$(dirname "$0")/.."

source "$HOME/.cargo/env" 2>/dev/null || true

IMGFILE="build/mirox.img"
BOOTLOADER_EFI="target/x86_64-unknown-uefi/release/bootloader.efi"
KERNEL_ELF="target/x86_64-unknown-none/release/kernel"

echo "==> Building kernel..."
cargo build -p kernel --target x86_64-unknown-none --release

echo "==> Building bootloader..."
cargo build -p bootloader --target x86_64-unknown-uefi --release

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
