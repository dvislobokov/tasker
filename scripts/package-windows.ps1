# Package the exact x64 payload already staged by build-windows.cmd.
[CmdletBinding()]
param(
    [string]$SourceDir = "$PSScriptRoot\..\dist\Tasker-Windows-x86_64",
    [string]$OutputDir = "$PSScriptRoot\..\dist",
    [switch]$MsiOnly
)
$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest

function Find-PackagingTool([string]$Name, [string[]]$Directories) {
    $command = Get-Command $Name -CommandType Application -ErrorAction SilentlyContinue | Select-Object -First 1
    if ($command) { return $command.Source }
    foreach ($directory in $Directories) {
        $path = Join-Path $directory $Name
        if (Test-Path -LiteralPath $path -PathType Leaf) { return $path }
    }
    throw "Cannot find $Name. Install Inno Setup 6 and WiX Toolset 3.14 as described in build.md."
}

$programs = [Environment]::GetFolderPath('ProgramFilesX86')
$wixDirs = @("$programs\WiX Toolset v3.14\bin")
if ($env:WIX) { $wixDirs += (Join-Path $env:WIX 'bin') }
if (!$MsiOnly) {
    $iscc = Find-PackagingTool 'ISCC.exe' @("$programs\Inno Setup 6", "$env:LOCALAPPDATA\Programs\Inno Setup 6")
}
$candle = Find-PackagingTool 'candle.exe' $wixDirs
$light = Find-PackagingTool 'light.exe' $wixDirs

$root = (Resolve-Path -LiteralPath "$PSScriptRoot\..").Path
$source = (Resolve-Path -LiteralPath $SourceDir).Path
$output = [IO.Directory]::CreateDirectory($OutputDir).FullName
$exe = Join-Path $source 'Tasker.exe'
$icon = Join-Path $root 'assets\tasker.ico'
$definitions = Join-Path $root 'packaging\windows'
$reader = [IO.BinaryReader]::new([IO.File]::OpenRead($exe))
try {
    $reader.BaseStream.Position = 0x3c
    $reader.BaseStream.Position = $reader.ReadUInt32()
    if ($reader.ReadUInt32() -ne 0x4550 -or $reader.ReadUInt16() -ne 0x8664) {
        throw 'Tasker.exe must be an AMD64 PE executable.'
    }
} finally {
    $reader.Dispose()
}
$banner = (& $exe --version | Out-String).Trim()
if ($LASTEXITCODE -ne 0 -or $banner -notmatch '^Tasker ([0-9]+\.[0-9]+\.[0-9]+)$') {
    throw "Invalid Tasker version output: $banner"
}
$version = $Matches[1]

$tempRoot = (Resolve-Path -LiteralPath ([IO.Path]::GetTempPath())).Path
$work = Join-Path $tempRoot "tasker-wix-$([Guid]::NewGuid().ToString('N'))"
[void][IO.Directory]::CreateDirectory($work)
Push-Location -LiteralPath $work
try {
    $notices = Join-Path $source 'THIRD-PARTY-NOTICES.txt'
    if (!(Test-Path -LiteralPath $notices -PathType Leaf)) {
        # The manual installer workflow also accepts verified ZIPs from older releases.
        $notices = Join-Path $work 'THIRD-PARTY-NOTICES.txt'
        & python "$root\scripts\stage-package.py" $work --legacy-windows "$source\licenses"
        if ($LASTEXITCODE) { throw 'Could not collect notices from the legacy ZIP' }
    }
    $defines = @("TaskerVersion=$version", "TaskerExe=$exe", "TaskerIcon=$icon", "TaskerNotices=$notices")
    # Older ZIPs do not recognize --remove-tasker-shortcut and would open the UI.
    if ([version]$version -ge [version]'1.0.0') { $defines += 'TaskerShortcut=1' }
    if (!$MsiOnly) {
        $innoArgs = $defines | ForEach-Object { "/D$_" }
        & $iscc /Q "/O$output" @innoArgs "$definitions\Tasker.iss"
        if ($LASTEXITCODE) { throw "Inno Setup failed ($LASTEXITCODE)" }
    }

    $wixArgs = $defines | ForEach-Object { "-d$_" }
    & $candle -nologo -arch x64 @wixArgs "$definitions\Tasker.wxs"
    if ($LASTEXITCODE) { throw "WiX Candle failed ($LASTEXITCODE)" }
    & $light -nologo -spdb -out "$output\Tasker-Windows-x86_64.msi" Tasker.wixobj
    if ($LASTEXITCODE) { throw "WiX Light failed ($LASTEXITCODE)" }
} finally {
    Pop-Location
    if ((Resolve-Path -LiteralPath $work).Path -eq $work -and (Split-Path -Parent $work) -eq $tempRoot.TrimEnd('\')) {
        Remove-Item -LiteralPath $work -Recurse -Force
    }
}
