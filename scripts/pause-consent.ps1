param([int]$Owner,[int]$Fixture)
$ErrorActionPreference='Stop'
Add-Type -AssemblyName UIAutomationClient
Add-Type -AssemblyName UIAutomationTypes
Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
public static class TestPause {
 [DllImport("user32.dll")] public static extern IntPtr GetDlgItem(IntPtr p,int id);
 [DllImport("user32.dll")] public static extern bool PostMessageW(IntPtr h,uint msg,IntPtr w,IntPtr l);
}
"@
$root=[Windows.Automation.AutomationElement]::RootElement
$match=[Windows.Automation.PropertyCondition]::new([Windows.Automation.AutomationElement]::NameProperty,'OpenPort • Confirm pause')
for($i=0;$i -lt 60;$i++){
  Start-Sleep -Milliseconds 200
  $dialog=$root.FindFirst([Windows.Automation.TreeScope]::Children,$match)
  if(!$dialog -or $dialog.Current.ProcessId -ne $Owner){continue}
  $labels=$dialog.FindAll([Windows.Automation.TreeScope]::Descendants,[Windows.Automation.Condition]::TrueCondition) | ForEach-Object {$_.Current.Name}
  if(($labels -join ' ') -notlike "*Pause PID $Fixture?*" -or (Get-Process -Id $Fixture).ProcessName -ne 'node'){throw 'Unexpected fixture'}
  $btn=[TestPause]::GetDlgItem([IntPtr]$dialog.Current.NativeWindowHandle,6)
  if($btn -eq [IntPtr]::Zero -or ![TestPause]::PostMessageW($btn,0xF5,[IntPtr]::Zero,[IntPtr]::Zero)){throw 'Fixture dialog inaccessible'}
  exit 0
}
throw 'Missing pause confirmation'
