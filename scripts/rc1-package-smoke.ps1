param([Parameter(Mandatory=$true)][string]$Installer,[Parameter(Mandatory=$true)][string]$Exe,[Parameter(Mandatory=$true)][string]$PortableZip,[string]$PreviousInstaller = "")
$ErrorActionPreference = 'Stop'
$root = Join-Path ([System.IO.Path]::GetTempPath()) ('Hatoriel-RC-' + [guid]::NewGuid().ToString('N'))
$install = Join-Path $root 'installed'
$unpacked = Join-Path $root 'unpacked'
$expected = (Get-FileHash -Algorithm SHA256 -LiteralPath $Exe).Hash
function Assert-Hash($path) {
    if (!(Test-Path -LiteralPath $path -PathType Leaf)) { throw "Missing file: $path" }
    if ((Get-FileHash -Algorithm SHA256 -LiteralPath $path).Hash -ne $expected) { throw "EXE hash mismatch: $path" }
}
function Invoke-Setup([string]$SetupPath = $Installer) {
    $setupArgs = @('/VERYSILENT','/SUPPRESSMSGBOXES','/NORESTART','/SP-','/TASKS=""',('/DIR="' + $install + '"'),('/LOG="' + (Join-Path $root 'setup.log') + '"'))
    $p = Start-Process -FilePath $SetupPath -ArgumentList $setupArgs -Wait -PassThru
    if ($p.ExitCode -ne 0) { throw "Installer exited $($p.ExitCode)" }
}
try {
    New-Item -ItemType Directory -Path $root -Force | Out-Null
    $marker = Join-Path $install 'rc-preserve.txt'
    if ($PreviousInstaller) {
        Invoke-Setup $PreviousInstaller
        $oldExe = Join-Path $install 'hatori_ai.exe'
        if (!(Test-Path -LiteralPath $oldExe)) { throw 'Previous EXE missing' }
        if ((Get-FileHash -Algorithm SHA256 -LiteralPath $oldExe).Hash -eq $expected) { throw 'Previous EXE unexpectedly identical to candidate' }
        Set-Content -LiteralPath $marker -Value 'preserve'
        Invoke-Setup
        Assert-Hash $oldExe
        if (!(Test-Path -LiteralPath $marker)) { throw 'Upgrade removed unrelated file' }
        Write-Output 'PASS: previous installer to candidate installer upgrade and EXE hash.'
    } else {
        Invoke-Setup
        Assert-Hash (Join-Path $install 'hatori_ai.exe')
        Set-Content -LiteralPath $marker -Value 'preserve'
    }
    Invoke-Setup
    Assert-Hash (Join-Path $install 'hatori_ai.exe')
    if (!(Test-Path -LiteralPath $marker)) { throw 'Reinstall removed unrelated file' }
    $uninstaller = Join-Path $install 'unins000.exe'
    if (!(Test-Path -LiteralPath $uninstaller)) { throw 'Uninstaller missing' }
    $p = Start-Process -FilePath $uninstaller -ArgumentList @('/VERYSILENT','/SUPPRESSMSGBOXES','/NORESTART') -Wait -PassThru
    if ($p.ExitCode -ne 0) { throw "Uninstaller exited $($p.ExitCode)" }
    if (Test-Path -LiteralPath (Join-Path $install 'hatori_ai.exe')) { throw 'Installed EXE still present' }
    if (!(Test-Path -LiteralPath $marker)) { throw 'Uninstall removed unrelated file' }
    Expand-Archive -LiteralPath $PortableZip -DestinationPath $unpacked
    Assert-Hash (Join-Path $unpacked 'hatori_ai.exe')
    foreach ($name in @('portable.flag','README.txt','models/README.txt','runtime/README.txt')) {
        if (!(Test-Path -LiteralPath (Join-Path $unpacked $name))) { throw "Missing portable entry: $name" }
    }
    Write-Output 'PASS: silent install, same-version reinstall, uninstall, unrelated-file preservation, portable ZIP contents and EXE hashes.'
} finally {
    if (Test-Path -LiteralPath (Join-Path $root 'setup.log')) { Copy-Item -LiteralPath (Join-Path $root 'setup.log') -Destination 'RC1_SETUP.log' -Force }
    if (Test-Path -LiteralPath $root) { Remove-Item -LiteralPath $root -Recurse -Force }
}
