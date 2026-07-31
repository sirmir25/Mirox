# Build a bootable Mirox UEFI disk image on native Windows PowerShell.
[CmdletBinding()]
param()

$ErrorActionPreference = "Stop"
$RootDir = Split-Path -Parent $PSScriptRoot
Set-Location $RootDir

function Assert-Command {
    param([Parameter(Mandatory = $true)][string]$Name)
    if (-not (Get-Command $Name -ErrorAction SilentlyContinue)) {
        throw "Required command '$Name' was not found on PATH."
    }
}

Assert-Command "rustup"
Assert-Command "cargo"
Assert-Command "mformat"
Assert-Command "mmd"
Assert-Command "mcopy"

$NightlyInstalled = rustup toolchain list | Select-String -Pattern '^nightly'
if (-not $NightlyInstalled) {
    throw "Rust nightly is not installed. Run: rustup toolchain install nightly --component rust-src"
}

$NightlyCargo = rustup which --toolchain nightly cargo
$NightlyRustc = rustup which --toolchain nightly rustc
$NightlyBin = Split-Path -Parent $NightlyRustc
$env:PATH = "$NightlyBin;$env:PATH"
$env:RUSTC = $NightlyRustc

$UefiTargetInstalled = rustup target list --toolchain nightly --installed | Select-String -Pattern '^x86_64-unknown-uefi$'
if (-not $UefiTargetInstalled) {
    throw "The nightly UEFI target is missing. Run: rustup target add --toolchain nightly x86_64-unknown-uefi"
}

$ImageFile = Join-Path $RootDir "build\mirox.img"
$BootloaderEfi = Join-Path $RootDir "target\x86_64-unknown-uefi\release\bootloader.efi"
$KernelElf = Join-Path $RootDir "target\x86_64-unknown-none\release\kernel"

Write-Host "==> Building kernel..."
Push-Location (Join-Path $RootDir "kernel")
try { & $NightlyCargo build --release } finally { Pop-Location }

Write-Host "==> Building bootloader..."
Push-Location (Join-Path $RootDir "bootloader")
try { & $NightlyCargo build --release } finally { Pop-Location }

Write-Host "==> Creating disk image (64 MiB)..."
$Stream = [System.IO.File]::Open($ImageFile, [System.IO.FileMode]::Create)
try { $Stream.SetLength(64MB) } finally { $Stream.Dispose() }

Write-Host "==> Formatting FAT32..."
& mformat -i $ImageFile -F '::'

Write-Host "==> Installing files..."
& mmd -i $ImageFile '::EFI'
& mmd -i $ImageFile '::EFI/BOOT'
& mcopy -i $ImageFile $BootloaderEfi '::EFI/BOOT/BOOTX64.EFI'
& mcopy -i $ImageFile $KernelElf '::kernel.elf'

Write-Host ""
Write-Host "Image ready: $ImageFile"
Write-Host "Run:  powershell -ExecutionPolicy Bypass -File build\qemu-run.ps1"
