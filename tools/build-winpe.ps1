<#
.SYNOPSIS
  Builds the lean WinSetly WinPE boot image.

.DESCRIPTION
  Uses the Windows ADK + WinPE add-on to create a boot.wim that contains
  only WinPE, the WinSetly agent and the critical network/storage drivers
  you point it at. Windows images, driver packs and app installers stay
  on the server (or on the offline USB), never inside boot.wim.

  Outputs in -OutDir:
    boot.wim, boot.sdi, BCD   for iPXE/wimboot network boot
    winsetly.iso              optional, with -MakeIso
    USB media                 optional, with -UsbDrive (ERASES the drive)

.EXAMPLE
  .\build-winpe.ps1 -AgentExe .\winsetly-agent.exe -DriversDir .\drivers\boot
  .\build-winpe.ps1 -AgentExe .\winsetly-agent.exe -MakeIso
#>
[CmdletBinding()]
param(
    [Parameter(Mandatory = $true)][string]$AgentExe,
    [string]$DriversDir,
    [string]$OutDir = ".\out",
    [string]$WorkDir = ".\winpe-work",
    [switch]$MakeIso,
    [string]$UsbDrive
)

$ErrorActionPreference = "Stop"

function Find-Adk {
    $roots = @(
        "${env:ProgramFiles(x86)}\Windows Kits\10\Assessment and Deployment Kit",
        "$env:ProgramFiles\Windows Kits\10\Assessment and Deployment Kit"
    )
    foreach ($root in $roots) {
        if (Test-Path "$root\Windows Preinstallation Environment\copype.cmd") {
            return $root
        }
    }
    throw "Windows ADK with the WinPE add-on was not found. Install both, then retry."
}

if (-not (Test-Path $AgentExe)) { throw "Agent executable not found: $AgentExe" }
$adk = Find-Adk
$winpe = "$adk\Windows Preinstallation Environment"
$dism = "$adk\Deployment Tools\amd64\DISM\dism.exe"
if (-not (Test-Path $dism)) { $dism = "dism.exe" }

# Fresh working copy of WinPE (amd64).
if (Test-Path $WorkDir) { Remove-Item $WorkDir -Recurse -Force }
& "$winpe\copype.cmd" amd64 $WorkDir
if ($LASTEXITCODE -ne 0) { throw "copype failed" }

$mount = "$WorkDir\mount"
New-Item -ItemType Directory -Force $mount | Out-Null
& $dism /Mount-Image /ImageFile:"$WorkDir\media\sources\boot.wim" /Index:1 /MountDir:$mount
if ($LASTEXITCODE -ne 0) { throw "DISM mount failed" }

try {
    # Critical boot drivers only (NIC + storage), so WinPE can see the
    # network and the target disk on as much hardware as possible.
    if ($DriversDir) {
        if (-not (Test-Path $DriversDir)) { throw "DriversDir not found: $DriversDir" }
        & $dism /Image:$mount /Add-Driver /Driver:$DriversDir /Recurse
        if ($LASTEXITCODE -ne 0) { throw "DISM Add-Driver failed" }
    }

    # The agent itself.
    $agentDir = "$mount\WinSetly"
    New-Item -ItemType Directory -Force $agentDir | Out-Null
    Copy-Item $AgentExe "$agentDir\winsetly-agent.exe"

    # Start networking, then launch the agent. wpeinit loads drivers and
    # brings up the network stack; the agent takes it from there.
    $startnet = "$mount\Windows\System32\startnet.cmd"
    @"
@echo off
wpeinit
X:\WinSetly\winsetly-agent.exe
"@ | Set-Content -Encoding ascii $startnet
}
finally {
    & $dism /Unmount-Image /MountDir:$mount /Commit
    if ($LASTEXITCODE -ne 0) { throw "DISM unmount/commit failed" }
}

# Network boot payload for the server (iPXE + wimboot).
New-Item -ItemType Directory -Force $OutDir | Out-Null
Copy-Item "$WorkDir\media\sources\boot.wim" "$OutDir\boot.wim"
Copy-Item "$WorkDir\media\Boot\boot.sdi" "$OutDir\boot.sdi"
Copy-Item "$WorkDir\media\EFI\Microsoft\Boot\BCD" "$OutDir\BCD"
Write-Host "Network boot files written to $OutDir (boot.wim, boot.sdi, BCD)"

if ($MakeIso) {
    $oscdimg = "$adk\Deployment Tools\amd64\Oscdimg\oscdimg.exe"
    & "$winpe\MakeWinPEMedia.cmd" /ISO $WorkDir "$OutDir\winsetly.iso"
    if ($LASTEXITCODE -ne 0) { throw "MakeWinPEMedia ISO failed" }
    Write-Host "ISO written to $OutDir\winsetly.iso"
}

if ($UsbDrive) {
    Write-Warning "This ERASES $UsbDrive completely."
    $answer = Read-Host "Type ERASE to continue"
    if ($answer -ne "ERASE") { throw "Cancelled." }
    & "$winpe\MakeWinPEMedia.cmd" /UFD $WorkDir $UsbDrive
    if ($LASTEXITCODE -ne 0) { throw "MakeWinPEMedia UFD failed" }
    Write-Host "Bootable USB written to $UsbDrive"
}
