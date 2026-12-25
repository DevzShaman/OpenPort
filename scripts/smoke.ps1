$ErrorActionPreference = 'Stop'
$dir = 'D:\OpenPort-validation'
if (Test-Path $dir) { throw 'Expected clean runner' }
function Test-Window([string]$file) {
  $app = Start-Process -FilePath $file -PassThru
  try {
    for ($i=0; $i -lt 45; $i++) {
      Start-Sleep 1
      $app.Refresh()
      if ($app.HasExited) { throw "Early exit $($app.ExitCode)" }
      if ($app.MainWindowTitle -eq 'OpenPort' -and $app.Responding) {
        Start-Sleep 5
        $app.Refresh()
        if ($app.HasExited -or !$app.Responding) { throw 'Dashboard stopped responding' }
        Write-Output "Responsive OpenPort window, host working set $($app.WorkingSet64) bytes"
        return
      }
    }
    throw 'Window timed out'
  } finally {
    if (!$app.HasExited) {
      [void]$app.CloseMainWindow()
      if (!$app.WaitForExit(10000)) { $app.Kill(); $app.WaitForExit() }
    }
  }
}
function Invoke-Installer([string]$file,[string]$options) {
  $p = Start-Process -FilePath $file -ArgumentList $options -PassThru
  if (!$p.WaitForExit(120000)) { throw 'Installer timeout' }
  if ($p.ExitCode -ne 0) { throw "Installer exit $($p.ExitCode)" }
}
Expand-Archive artifacts/OpenPort-Portable-x64.zip D:\OpenPort-portable
Test-Window D:\OpenPort-portable\openport.exe
Invoke-Installer "$PWD\artifacts\OpenPort-Setup-x64.exe" "/S /D=$dir"
Test-Window "$dir\openport.exe"
$installedHash=(Get-FileHash "$dir\openport.exe").Hash
Invoke-Installer "$dir\uninstall.exe" '/S'
Start-Sleep 5
if (Test-Path "$dir\openport.exe") { throw 'NSIS removal failed' }
$old='D:\previous-openport.exe'
Invoke-WebRequest 'https://github.com/DevzShaman/OpenPort/releases/download/v0.1.0-preview.1/OpenPort-Setup-x64.exe' -OutFile $old
if((Get-FileHash $old).Hash -ne '0294f229b8d6f621be64e031ab0e02c75e6ed1a7f946f9d9aa9c9a126516f215'){throw 'Previous installer checksum mismatch'}
Invoke-Installer $old "/S /D=$dir"
Test-Window "$dir\openport.exe"
$before=(Get-FileHash "$dir\openport.exe").Hash
Invoke-Installer "$PWD\artifacts\OpenPort-Setup-x64.exe" "/S /D=$dir"
Start-Sleep 5
$after=(Get-FileHash "$dir\openport.exe").Hash
Write-Output "Previous $before Clean $installedHash Upgraded $after"
if($after -eq $before -or $after -ne $installedHash){throw 'Upgrade executable mismatch'}
Test-Window "$dir\openport.exe"
Write-Output 'NSIS upgrade verified against clean installation'
Invoke-Installer "$dir\uninstall.exe" '/S'
Start-Sleep 5
$msi = "$PWD\artifacts\OpenPort-x64.msi"
Invoke-Installer msiexec.exe "/i `"$msi`" /qn /norestart INSTALLDIR=D:\OpenPort-msi /L*v D:\openport-install.log"
try {
  $exe = Get-ChildItem $dir,'D:\OpenPort-msi',"$env:ProgramFiles\OpenPort" -Filter openport.exe -Recurse -ErrorAction SilentlyContinue | Select-Object -First 1
  if (!$exe) {
    Select-String -Path D:\openport-install.log -Pattern 'INSTALLDIR|openport.exe' | Select-Object -Last 12
    $exe = Get-ChildItem -Path $env:ProgramFiles,${env:ProgramFiles(x86)},$env:LOCALAPPDATA,'D:\OpenPort-msi' -Filter openport.exe -Recurse -ErrorAction SilentlyContinue | Select-Object -First 1
    if (!$exe) { throw 'MSI executable missing' }
  }
  Test-Window $exe.FullName
} finally { Invoke-Installer msiexec.exe "/x `"$msi`" /qn /norestart" }
if (Test-Path $exe.FullName) { throw 'MSI removal failed' }


