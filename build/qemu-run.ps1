# Boot mirox.img in QEMU with UEFI firmware on native Windows.
[CmdletBinding()]
param(
    [Parameter(ValueFromRemainingArguments = $true)]
    [string[]]$QemuArgs
)

$ErrorActionPreference = "Stop"
$RootDir = Split-Path -Parent $PSScriptRoot
Set-Location $RootDir

$ImageFile = Join-Path $RootDir "build\mirox.img"
if (-not (Test-Path $ImageFile -PathType Leaf)) {
    throw "Image not found: $ImageFile. Run build\make-image.ps1 first."
}

$QemuCommand = Get-Command "qemu-system-x86_64.exe" -ErrorAction SilentlyContinue
if ($QemuCommand) {
    $QemuPath = $QemuCommand.Source
} else {
    $BundledQemu = Join-Path $env:ProgramFiles "qemu\qemu-system-x86_64.exe"
    if (Test-Path $BundledQemu -PathType Leaf) {
        $QemuPath = $BundledQemu
    } else {
        throw "qemu-system-x86_64.exe was not found. Install QEMU and add it to PATH."
    }
}

$Candidates = @()
if ($env:MIROX_OVMF) {
    $Candidates += $env:MIROX_OVMF
}
if ($env:ProgramFiles) {
    $Candidates += Join-Path $env:ProgramFiles "qemu\share\edk2-x86_64-code.fd"
    $Candidates += Join-Path $env:ProgramFiles "qemu\share\OVMF_CODE.fd"
}
$ProgramFilesX86 = [Environment]::GetFolderPath("ProgramFilesX86")
if ($ProgramFilesX86) {
    $Candidates += Join-Path $ProgramFilesX86 "qemu\share\edk2-x86_64-code.fd"
}

$Ovmf = $Candidates | Where-Object { Test-Path $_ -PathType Leaf } | Select-Object -First 1
if (-not $Ovmf) {
    throw "OVMF firmware was not found. Set MIROX_OVMF to the full path of edk2-x86_64-code.fd."
}

Write-Host "==> Booting $ImageFile with UEFI firmware: $Ovmf"
& $QemuPath `
    -machine q35 `
    -cpu qemu64 `
    -m 256M `
    -drive "if=pflash,format=raw,readonly=on,file=$Ovmf" `
    -drive "format=raw,file=$ImageFile" `
    -serial stdio `
    -debugcon file:/dev/stderr `
    -display none `
    @QemuArgs
