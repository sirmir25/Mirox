#!/usr/bin/env bash
# Boot mirox.img in QEMU with UEFI firmware
set -e
cd "$(dirname "$0")/.."

IMGFILE="build/mirox.img"

if [ ! -f "$IMGFILE" ]; then
    echo "Error: $IMGFILE not found. Run: bash build/make-image.sh"
    exit 1
fi

# Find OVMF/EDK2 firmware (QEMU ships it)
OVMF=""
for candidate in \
    "$(brew --prefix qemu)/share/qemu/edk2-x86_64-code.fd" \
    "/usr/share/OVMF/OVMF_CODE.fd" \
    "/usr/share/qemu/OVMF.fd"; do
    if [ -f "$candidate" ]; then
        OVMF="$candidate"
        break
    fi
done

if [ -z "$OVMF" ]; then
    echo "Error: OVMF firmware not found. Install QEMU via: brew install qemu"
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
