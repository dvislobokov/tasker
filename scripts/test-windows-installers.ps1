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

# Simulate a user who opted in. The hosted runner needs no interactive desktop,
# Explorer session or synthetic keystrokes to exercise upgrade and removal.
$hasHotkey = [version]$Version -ge [version]'1.0.0'
$runKey = 'HKEY_CURRENT_USER\Software\Microsoft\Windows\CurrentVersion\Run'
$hotkeyName = 'Tasker (Ctrl+Shift+Esc)'

function Assert-TaskerHotkey([string]$Expected) {
    if (!$hasHotkey) { return }
    $actual = [Microsoft.Win32.Registry]::GetValue($runKey, $hotkeyName, $null)
    if ($Expected) {
        if ($actual -ne $Expected) { throw 'MSI upgrade changed the opt-in Tasker shortcut' }
    } elseif ($null -ne $actual) {
        throw 'Expected no Tasker hotkey at sign-in'
    }
}

function Set-TaskerHotkeyFixture([string]$Folder) {
    if (!$hasHotkey) { return }
    Assert-TaskerHotkey ''
    $command = '"{0}\Tasker.exe" --tasker-shortcut' -f $Folder
    [Microsoft.Win32.Registry]::SetValue($runKey, $hotkeyName, $command)
    return $command
}

function Get-TaskerProductCode {
    $key = 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall'
    $products = @(Get-ChildItem -LiteralPath $key | Where-Object { $_.GetValue('DisplayName') -eq 'Tasker' })
    if ($products.Count -ne 1) { throw "Expected one installed Tasker MSI, got $($products.Count)" }
    return $products[0].PSChildName
}

function Assert-Installation([string]$Folder, [string]$Shortcut) {
    $exe = Join-Path $Folder 'Tasker.exe'
    & $checkShortcut -Shortcut $Shortcut -Exe $exe
    # Manual repackaging can use older ZIPs containing docs. Never accept these
    # as a reference inventory for either installer.
    $files = @(Get-ChildItem -LiteralPath $Folder -Force -Recurse -File)
    foreach ($file in $files) {
        $path = [IO.Path]::GetRelativePath($Folder, $file.FullName)
        if ($Folder -eq $userFolder -and $path -match '^unins\d{3}\.(exe|dat|msg)$') { continue }
        if ($path -notin 'Tasker.exe', 'THIRD-PARTY-NOTICES.txt') { throw "Unexpected installed file: $path" }
    }
    foreach ($name in 'Tasker.exe', 'THIRD-PARTY-NOTICES.txt') {
        $installedFile = Get-Item -LiteralPath (Join-Path $Folder $name)
        $sourceFile = Join-Path $SourceDir $name
        if (!$installedFile.Length) { throw "Empty file: $name" }
        if ($name -eq 'THIRD-PARTY-NOTICES.txt' -and !(Test-Path -LiteralPath $sourceFile)) { continue }
        if ((Get-FileHash -LiteralPath $installedFile.FullName).Hash -ne (Get-FileHash -LiteralPath $sourceFile).Hash) {
            throw "Installed file does not match the ZIP: $name"
        }
    }
    $actual = (& $exe --version | Out-String).Trim()
    if ($LASTEXITCODE -ne 0 -or $actual -ne "Tasker $Version") { throw "Unexpected version: $actual" }
    $language = (& $exe --language ja --print-language | Out-String).Trim()
    if ($LASTEXITCODE -ne 0 -or $language -ne 'ja') { throw "Unexpected language: $language" }
    Write-Host "Verified $actual, Japanese locale, Start menu shortcut and minimal payload in $Folder"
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
    $null = Set-TaskerHotkeyFixture $userFolder
} finally {
    Invoke-InstallerTest "$userFolder\unins000.exe" $silent
}
Assert-Clean $userFolder $userLink
Assert-TaskerHotkey ''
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
        $expectedHotkey = Set-TaskerHotkeyFixture $machineFolder
        # Simulate the shell's saved copy without interacting with the runner's taskbar.
        Copy-Item -LiteralPath $machineLink -Destination $savedLink

        Invoke-TaskerMsi '/i' "$base.msi" 'upgrade'
        $installed = "$base.msi"
        if ((Get-TaskerProductCode) -eq $previousProduct) { throw 'MSI upgrade did not change ProductCode' }
        Assert-Installation $machineFolder $machineLink
        Assert-TaskerHotkey $expectedHotkey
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
Assert-TaskerHotkey ''
Write-Host 'Machine-wide MSI uninstalled cleanly'
