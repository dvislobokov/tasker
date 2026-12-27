# Exercise both installers only on a disposable GitHub-hosted Windows runner.
[CmdletBinding()]
param(
    [Parameter(Mandatory)][string]$SourceDir,
    [Parameter(Mandatory)][string]$Version
)
$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest
if ($env:RUNNER_ENVIRONMENT -ne 'github-hosted' -or $env:RUNNER_OS -ne 'Windows') {
    throw 'These installation tests require a clean GitHub-hosted Windows runner.'
}

function Invoke-InstallerTest([string]$File, [string[]]$Arguments) {
    Write-Host "Running $File $Arguments"
    $process = Start-Process -FilePath $File -ArgumentList $Arguments -Wait -WindowStyle Hidden -PassThru
    if ($process.ExitCode -ne 0) { throw "$File exited with $($process.ExitCode)" }
}

function Assert-Installation([string]$Folder, [string]$Shortcut) {
    if (!(Test-Path -LiteralPath $Shortcut -PathType Leaf)) { throw "Missing shortcut: $Shortcut" }
    $files = Get-ChildItem -LiteralPath $SourceDir -Recurse -File
    foreach ($file in $files) {
        $path = Join-Path $Folder ([IO.Path]::GetRelativePath($SourceDir, $file.FullName))
        if ((Get-FileHash -LiteralPath $file.FullName).Hash -ne (Get-FileHash -LiteralPath $path).Hash) {
            throw "Installed file does not match the ZIP: $path"
        }
    }
    $exe = Join-Path $Folder 'Tasker.exe'
    $actual = (& $exe --version | Out-String).Trim()
    if ($LASTEXITCODE -ne 0 -or $actual -ne "Tasker $Version") { throw "Unexpected version: $actual" }
    $language = (& $exe --language ja --print-language | Out-String).Trim()
    if ($LASTEXITCODE -ne 0 -or $language -ne 'ja') { throw "Unexpected language: $language" }
    Write-Host "Verified $actual, Japanese locale, Start menu shortcut and $($files.Count) files in $Folder"
}

function Assert-Clean([string]$Folder, [string]$Shortcut) {
    if ((Test-Path -LiteralPath $Folder) -or (Test-Path -LiteralPath $Shortcut)) {
        throw "Expected a clean installation path and shortcut: $Folder, $Shortcut"
    }
}

$dist = (Resolve-Path -LiteralPath "$PSScriptRoot\..\dist").Path
$base = Join-Path $dist 'Tasker-Windows-x86_64'
$userFolder = Join-Path $env:LOCALAPPDATA 'Programs\Tasker'
$userLink = Join-Path ([Environment]::GetFolderPath('Programs')) 'Tasker.lnk'
$machineFolder = Join-Path $env:ProgramFiles 'Tasker'
$machineLink = Join-Path ([Environment]::GetFolderPath('CommonPrograms')) 'Tasker.lnk'
Assert-Clean $userFolder $userLink
Assert-Clean $machineFolder $machineLink

$silent = @('/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART')
Invoke-InstallerTest "$base-Setup.exe" ($silent + '/SP-' + '/LANG=ja')
try {
    Assert-Installation $userFolder $userLink
} finally {
    Invoke-InstallerTest "$userFolder\unins000.exe" $silent
}
Assert-Clean $userFolder $userLink
Write-Host 'Per-user Setup uninstalled cleanly'

$package = Get-Item -LiteralPath "$base.msi"
Write-Host "Checking $($package.FullName) ($($package.Length) bytes)"
$msi = @(('"{0}"' -f $package.FullName), '/qn', '/norestart', '/L*v')
$log = Join-Path $env:RUNNER_TEMP 'tasker-msi'
$msiexec = Join-Path $env:SystemRoot 'System32\msiexec.exe'
try {
    Invoke-InstallerTest $msiexec (@('/i') + $msi + ('"' + $log + '-install.log"'))
    try {
        Assert-Installation $machineFolder $machineLink
    } finally {
        Invoke-InstallerTest $msiexec (@('/x') + $msi + ('"' + $log + '-remove.log"'))
    }
} catch {
    foreach ($file in Get-ChildItem -Path "$log-*.log") {
        Select-String -LiteralPath $file.FullName -Pattern 'Return value 3' -Context 12,1
        Get-Content -LiteralPath $file.FullName -Tail 30
    }
    throw
}
Assert-Clean $machineFolder $machineLink
Write-Host 'Machine-wide MSI uninstalled cleanly'
