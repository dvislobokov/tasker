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

$checkShortcut = Join-Path $PSScriptRoot 'check-windows-shortcut.ps1'

function Get-TaskerProductCode {
    $key = 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall'
    $products = @(Get-ChildItem -LiteralPath $key | Where-Object { $_.GetValue('DisplayName') -eq 'Tasker' })
    if ($products.Count -ne 1) { throw "Expected one installed Tasker MSI, got $($products.Count)" }
    return $products[0].PSChildName
}

function Assert-Installation([string]$Folder, [string]$Shortcut) {
    $exe = Join-Path $Folder 'Tasker.exe'
    & $checkShortcut -Shortcut $Shortcut -Exe $exe
    $files = Get-ChildItem -LiteralPath $SourceDir -Recurse -File
    foreach ($file in $files) {
        $path = Join-Path $Folder ([IO.Path]::GetRelativePath($SourceDir, $file.FullName))
        if ((Get-FileHash -LiteralPath $file.FullName).Hash -ne (Get-FileHash -LiteralPath $path).Hash) {
            throw "Installed file does not match the ZIP: $path"
        }
    }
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

# Two independently linked packages exercise a real ProductCode change. The MSI
# supports same-version major upgrades, so both can use the current trusted ZIP.
$previousDir = Join-Path $env:RUNNER_TEMP 'Tasker previous MSI'
& "$PSScriptRoot\package-windows.ps1" -SourceDir $SourceDir -OutputDir $previousDir -MsiOnly
$previousMsi = Join-Path $previousDir 'Tasker-Windows-x86_64.msi'
$savedLink = Join-Path $previousDir 'Pinned Tasker.lnk'
$exe = Join-Path $machineFolder 'Tasker.exe'
$log = Join-Path $env:RUNNER_TEMP 'tasker-msi'
$msiexec = Join-Path $env:SystemRoot 'System32\msiexec.exe'
$installed = $null
function Invoke-TaskerMsi([string]$Action, [string]$Msi, [string]$Step) {
    Invoke-InstallerTest $msiexec @($Action, ('"{0}"' -f $Msi), '/qn', '/norestart', '/L*v', ('"{0}-{1}.log"' -f $log, $Step))
}

try {
    try {
        Invoke-TaskerMsi '/i' $previousMsi 'install'
        $installed = $previousMsi
        $previousProduct = Get-TaskerProductCode
        # Simulate the shell's saved copy without interacting with the runner's taskbar.
        Copy-Item -LiteralPath $machineLink -Destination $savedLink

        Invoke-TaskerMsi '/i' "$base.msi" 'upgrade'
        $installed = "$base.msi"
        if ((Get-TaskerProductCode) -eq $previousProduct) { throw 'MSI upgrade did not change ProductCode' }
        Assert-Installation $machineFolder $machineLink
        & $checkShortcut -Shortcut $savedLink -Exe $exe
        $probe = Start-Process -FilePath $savedLink -ArgumentList '--version' -WindowStyle Hidden -PassThru
        if (!$probe -or !$probe.WaitForExit(15000) -or $probe.ExitCode -ne 0) {
            throw 'The pre-upgrade shortcut could not launch the upgraded Tasker'
        }
        Write-Host 'The original shortcut still launches Tasker after the MSI upgrade'
    } finally {
        if ($installed) { Invoke-TaskerMsi '/x' $installed 'remove' }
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
