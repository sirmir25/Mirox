#!/usr/bin/env bash
# Boot mirox.img in QEMU on Linux or macOS.
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT_DIR"

IMGFILE="build/mirox.img"

if [ ! -f "$IMGFILE" ]; then
    echo "Error: $IMGFILE not found. Run: bash build/make-image.sh"
    exit 1
fi

# Find OVMF/EDK2 firmware across common Linux and Homebrew layouts. Override
# discovery with MIROX_OVMF=/absolute/path/to/OVMF_CODE.fd when necessary.
OVMF="${MIROX_OVMF:-}"
BREW_QEMU_PREFIX=""
if command -v brew >/dev/null 2>&1; then
    BREW_QEMU_PREFIX="$(brew --prefix qemu 2>/dev/null || true)"
fi

for candidate in \
    "$OVMF" \
    "${BREW_QEMU_PREFIX:+$BREW_QEMU_PREFIX/share/qemu/edk2-x86_64-code.fd}" \
    "/usr/share/OVMF/OVMF_CODE.fd" \
    "/usr/share/OVMF/OVMF_CODE_4M.fd" \
    "/usr/share/qemu/OVMF.fd" \
    "/usr/share/qemu/edk2-x86_64-code.fd" \
    "/usr/share/edk2/ovmf/OVMF_CODE.fd" \
    "/usr/share/edk2/x64/OVMF_CODE.fd" \
    "/usr/share/edk2/x64/OVMF_CODE.4m.fd" \
    "/usr/share/edk2-ovmf/x64/OVMF_CODE.fd" \
    "/run/current-system/sw/share/qemu/edk2-x86_64-code.fd"; do
    if [ -f "$candidate" ]; then
        OVMF="$candidate"
        break
    fi
done

if [ -z "$OVMF" ]; then
    echo "Error: OVMF firmware not found." >&2
    echo "Install QEMU + OVMF, or set MIROX_OVMF to the firmware path." >&2
    exit 1
fi

if ! command -v qemu-system-x86_64 >/dev/null 2>&1; then
    echo "Error: qemu-system-x86_64 was not found. Install QEMU first." >&2
    exit 1
fi

echo "==> Booting $IMGFILE with UEFI firmware: $OVMF"
qemu-system-x86_64 \
    -machine q35 \
    -cpu qemu64 \
    -m 256M \
    -drive if=pflash,format=raw,readonly=on,file="$OVMF" \
    -drive format=raw,file="$IMGFILE" \
    -serial stdio \
    -debugcon file:/dev/stderr \
    -display none \
    "$@"
