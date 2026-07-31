#!/usr/bin/env bash
# Build a bootable Mirox UEFI disk image on Linux or macOS.
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT_DIR"

if [ -f "${HOME}/.cargo/env" ]; then
    # shellcheck disable=SC1091
    source "${HOME}/.cargo/env"
fi

require_command() {
    if ! command -v "$1" >/dev/null 2>&1; then
        printf 'Error: required command `%s` was not found.\n' "$1" >&2
        exit 1
    fi
}

require_command rustup
require_command cargo
require_command mformat
require_command mmd
require_command mcopy

# Mirox needs nightly for build-std. Pinning remains in rust-toolchain.toml;
# `rustup run` keeps builds deterministic when a system cargo shadows rustup.
if ! rustup toolchain list | grep -q '^nightly'; then
    printf 'Error: Rust nightly is not installed. Run: rustup toolchain install nightly --component rust-src\n' >&2
    exit 1
fi

NIGHTLY_CARGO="$(rustup which --toolchain nightly cargo)"
NIGHTLY_RUSTC="$(rustup which --toolchain nightly rustc)"
NIGHTLY_BIN="$(dirname "$NIGHTLY_RUSTC")"
export PATH="$NIGHTLY_BIN:$PATH"
export RUSTC="$NIGHTLY_RUSTC"

if ! rustup target list --toolchain nightly --installed | grep -q '^x86_64-unknown-uefi$'; then
    printf 'Error: the nightly UEFI target is missing. Run: rustup target add --toolchain nightly x86_64-unknown-uefi\n' >&2
    exit 1
fi

IMGFILE="build/mirox.img"
BOOTLOADER_EFI="target/x86_64-unknown-uefi/release/bootloader.efi"
KERNEL_ELF="target/x86_64-unknown-none/release/kernel"

# Each crate carries its own target + build-std in its .cargo/config.toml, so
# build from inside each directory (cargo only reads config from CWD upward).
echo "==> Building kernel..."
( cd kernel && "$NIGHTLY_CARGO" build --release )

echo "==> Building bootloader..."
( cd bootloader && "$NIGHTLY_CARGO" build --release )

echo "==> Creating disk image (64 MiB)..."
mkdir -p "$(dirname "$IMGFILE")"
if command -v truncate >/dev/null 2>&1; then
    truncate -s 64M "$IMGFILE"
else
    dd if=/dev/zero of="$IMGFILE" bs=1m count=64 2>/dev/null
fi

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
