# Inspect an existing .lnk without launching its target or installing a product.
[CmdletBinding()]
param(
    [Parameter(Mandatory)][string]$Shortcut,
    [Parameter(Mandatory)][string]$Exe
)
$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest

if (!(Test-Path -LiteralPath $Shortcut -PathType Leaf)) { throw "Missing shortcut: $Shortcut" }
# MS-SHLLINK 2.1: SLDF_HAS_DARWINID in LinkFlags binds a link to an MSI product.
$flags = [BitConverter]::ToUInt32([IO.File]::ReadAllBytes($Shortcut), 0x14)
if ($flags -band 0x1000) { throw "Shortcut still references a Windows Installer product: $Shortcut" }
$link = (New-Object -ComObject WScript.Shell).CreateShortcut($Shortcut)
if ($link.TargetPath -ne $Exe -or $link.Arguments) {
    throw "Expected a direct shortcut to $Exe, got $($link.TargetPath) $($link.Arguments)"
}
# An empty location uses the target's embedded icon. Never use an MSI cache path.
$icon = $link.IconLocation -replace ',\s*-?\d+$', ''
if ($icon -and $icon -ne $Exe) { throw "Unexpected shortcut icon: $icon" }
