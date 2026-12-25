$ErrorActionPreference='Stop'
$cli='D:\OpenPort-portable\openport-cli.exe'
if (!(Test-Path $cli)) {throw 'Missing portable CLI'}
$fixture='D:\fixture'
New-Item -ItemType Directory $fixture | Out-Null
'{}' | Set-Content "$fixture\package.json"
"require('net').createServer().listen(0,'127.0.0.1',function(){require('fs').writeFileSync('D:/fixture/port.txt',String(this.address().port))})" | Set-Content "$fixture\server.js"
$child=Start-Process node.exe -ArgumentList "$fixture\server.js" -PassThru
try {
  for ($i=0;$i -lt 50 -and !(Test-Path "$fixture\port.txt");$i++){Start-Sleep -Milliseconds 200}
  $port=[int](Get-Content "$fixture\port.txt" -First 1)
  if ($port -lt 1) {throw 'Fixture failed'}
  $rows=& $cli inspect $port | ConvertFrom-Json
  Write-Output "Matched $($rows.name) PID $($rows.pid) project $($rows.project) framework $($rows.framework)"
  if ($rows.pid -ne $child.Id -or $rows.project -ne $fixture -or $rows.framework -ne 'node') {throw 'Unexpected project attribution'}
  $free=& $cli find-free $port | ConvertFrom-Json
  if (!$free.port -or $free.port -eq $port) {throw 'Invalid port recommendation'}
  $tools='{"jsonrpc":"2.0","id":1,"method":"tools/list"}' | & $cli mcp | ConvertFrom-Json
  if ($tools.result.tools.Count -ne 8) {throw 'MCP tools missing'}
  Add-Type -AssemblyName UIAutomationClient
  Add-Type -AssemblyName UIAutomationTypes
  Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
public static class FixtureDialog {
 [DllImport("user32.dll")] public static extern IntPtr GetDlgItem(IntPtr parent,int id);
 [DllImport("user32.dll")] public static extern bool PostMessageW(IntPtr window,uint msg,IntPtr w,IntPtr l);
}
"@
  foreach ($decision in @('7','6')) {
    $request=Start-Process $cli -NoNewWindow -ArgumentList "stop $port" -PassThru
    try {
      for ($i=0;$i -lt 50;$i++) {
        Start-Sleep -Milliseconds 200
        $request.Refresh()
        if ($request.MainWindowHandle -ne 0 -or $request.HasExited) {break}
      }
      if ($request.HasExited -or $request.MainWindowTitle -ne 'OpenPort • Confirm force stop') {throw 'Expected native consent dialog'}
      $dialog=[Windows.Automation.AutomationElement]::FromHandle($request.MainWindowHandle)
      $scope=[Windows.Automation.TreeScope]::Descendants
      $labels=$dialog.FindAll($scope,[Windows.Automation.Condition]::TrueCondition) | ForEach-Object {$_.Current.Name}
      if (($labels -join ' ') -notlike "*PID $($child.Id)?*" -or $child.HasExited) {throw 'Fixture identity mismatch'}
      $button=[FixtureDialog]::GetDlgItem($request.MainWindowHandle,[int]$decision)
      if ($button -eq [IntPtr]::Zero -or ![FixtureDialog]::PostMessageW($button,0xF5,[IntPtr]::Zero,[IntPtr]::Zero)) {throw 'Test button unavailable'}
      if (!$request.WaitForExit(10000)) {throw 'Consent timeout'}
      if ($decision -eq '7' -and $child.HasExited) {throw 'Cancellation failed'}
      if ($decision -eq '6' -and !$child.WaitForExit(5000)) {throw 'Fixture still alive'}
    } finally {if (!$request.HasExited) {$request.Kill()}}
  }
  Write-Output 'Project, CLI, MCP, cancellation and force-stop checks passed'
} finally {if (!$child.HasExited){$child.Kill()}}


