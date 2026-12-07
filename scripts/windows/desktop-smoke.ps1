#Requires -Version 5.1
[CmdletBinding()]
param(
    [Parameter(Mandatory=$true)][string]$Binary,
    [Parameter(Mandatory=$true)][string]$Output,
    [ValidateSet('uia','jaws','nvda')][string]$Mode='uia',
    [string]$JawsExe='C:\Program Files\Freedom Scientific\JAWS\2027\jfw.exe',
    [string]$NvdaExe='C:\Program Files\NVDA\nvda.exe'
)
$ErrorActionPreference='Stop'
Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes, System.Windows.Forms
Add-Type @'
using System;
using System.Runtime.InteropServices;
public static class PlyBridgeWindow {
  [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr h);
  [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
  [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr h, out uint pid);
}
'@
$report=[ordered]@{
  mode=$Mode; session=(Get-Process -Id $PID).SessionId; binary=(Split-Path -Leaf $Binary)
  binary_sha256=$null; reader_version=$null; result='blocked'; reason=$null
  tree=@(); steps=@(); keyboard_traversal=@(); speech_roundtrip=$false; speech_capture='not attempted'
}
$target=$null; $reader=$null; $clip=$null; $clipSaved=$false; $nvdaLog=$null
function Assert-Foreground {
  [uint32]$owner=0
  [void][PlyBridgeWindow]::GetWindowThreadProcessId([PlyBridgeWindow]::GetForegroundWindow(),[ref]$owner)
  if ($owner -ne $target.Id) { throw "Foreground is not the launched probe; no input sent" }
}
function Read-Tree {
  $target.Refresh()
  $root=[System.Windows.Automation.AutomationElement]::FromHandle($target.MainWindowHandle)
  $nodes=$root.FindAll([System.Windows.Automation.TreeScope]::Descendants,[System.Windows.Automation.Condition]::TrueCondition)
  $rows=@()
  for ($i=0; $i -lt [Math]::Min($nodes.Count,500); $i++) {
    try {
      $n=$nodes.Item($i)
      $rows += [ordered]@{name=$n.Current.Name; role=$n.Current.ControlType.ProgrammaticName
        focusable=$n.Current.IsKeyboardFocusable; focused=$n.Current.HasKeyboardFocus; offscreen=$n.Current.IsOffscreen}
    } catch {}
  }
  return ,$rows
}
function Focus-Named([string]$Name) {
  Assert-Foreground
  $root=[System.Windows.Automation.AutomationElement]::FromHandle($target.MainWindowHandle)
  $condition=New-Object System.Windows.Automation.PropertyCondition(
    [System.Windows.Automation.AutomationElement]::NameProperty,$Name)
  $nodes=$root.FindAll([System.Windows.Automation.TreeScope]::Descendants,$condition)
  $element=$null
  for ($i=0; $i -lt $nodes.Count; $i++) {
    $n=$nodes.Item($i)
    if ($n.Current.IsKeyboardFocusable -and $n.Current.ControlType -eq [System.Windows.Automation.ControlType]::Button) {
      $element=$n; break
    }
  }
  if ($null -eq $element) { throw "No keyboard-focusable button named $Name" }
  $element.SetFocus()
  Start-Sleep -Milliseconds 350
  Assert-Foreground
  if (-not $element.Current.HasKeyboardFocus) { throw "Focus not confirmed for $Name" }
}
function Capture-Jaws {
  $sentinel="PlyBridge sentinel $([guid]::NewGuid())"
  [System.Windows.Forms.Clipboard]::SetText($sentinel)
  if (-not $jaws.RunScript('CopySpeechHistoryToClipboard')) { throw 'JAWS copy dispatch failed' }
  for ($i=0;$i -lt 15;$i++) {
    Start-Sleep -Milliseconds 150
    $s=[System.Windows.Forms.Clipboard]::GetText()
    if ($s -and $s -ne $sentinel) { return $s }
  }
  throw 'JAWS speech history unavailable or stale'
}
try {
  if ($report.session -eq 0) { throw 'Interactive session required' }
  if (Get-Process jfw,nvda -ErrorAction SilentlyContinue) { throw 'Screen reader already running; refusing to disturb existing session' }
  $Binary=(Resolve-Path -LiteralPath $Binary).Path
  $report.binary_sha256=(Get-FileHash -LiteralPath $Binary -Algorithm SHA256).Hash
  if ($Mode -eq 'jaws') {
    $report.reader_version=(Get-Item -LiteralPath $JawsExe).VersionInfo.ProductVersion
    $clip=[System.Windows.Forms.Clipboard]::GetDataObject(); $clipSaved=$true
    $reader=Start-Process -FilePath $JawsExe -PassThru
    Start-Sleep -Seconds 8
    $jaws=New-Object -ComObject FreedomSci.JawsApi
  } elseif ($Mode -eq 'nvda') {
    $report.reader_version=(Get-Item -LiteralPath $NvdaExe).VersionInfo.ProductVersion
    $profile=Join-Path (Split-Path -Parent $Output) ('nvda-profile-'+[guid]::NewGuid())
    New-Item -ItemType Directory -Path $profile | Out-Null
    $nvdaLog=Join-Path $profile 'nvda.log'
    $reader=Start-Process -FilePath $NvdaExe -ArgumentList @('-c',"`"$profile`"",'-f',"`"$nvdaLog`"",'-l','10','--disable-addons','--no-sr-flag') -PassThru
    Start-Sleep -Seconds 8
  }
  $timer=[Diagnostics.Stopwatch]::StartNew()
  $target=Start-Process -FilePath $Binary -PassThru
  for ($i=0;$i -lt 60;$i++) {
    Start-Sleep -Milliseconds 250
    $target.Refresh()
    if ($target.HasExited) { throw 'Probe exited before window' }
    if ($target.MainWindowHandle -ne [IntPtr]::Zero) { break }
  }
  if ($target.MainWindowHandle -eq [IntPtr]::Zero) { throw 'No top-level probe window' }
  $report.window_ms=$timer.ElapsedMilliseconds
  [void][PlyBridgeWindow]::SetForegroundWindow($target.MainWindowHandle)
  Start-Sleep -Milliseconds 2000
  Assert-Foreground
  $report.tree=Read-Tree
  $report.result='tested'
  if ($Mode -eq 'jaws') {
    if (-not $jaws.RunScript('ClearSpeechHistory')) { throw 'JAWS clear dispatch failed' }
    Start-Sleep -Milliseconds 150
    $marker="PlyBridge speech probe $([guid]::NewGuid().ToString('N'))"
    [void]$jaws.SayString($marker,$false)
    Start-Sleep -Milliseconds 700
    $report.speech_roundtrip=(Capture-Jaws).Contains($marker)
    if (-not $report.speech_roundtrip) { throw 'JAWS synthetic round-trip did not match' }
    $report.speech_capture='JAWS speech history (not acoustic playback)'
  }
  # Distinguish programmatic focus from real keyboard traversal.
  try {
    Focus-Named 'First'
    foreach ($key in '{TAB}','+{TAB}') {
      Assert-Foreground
      [System.Windows.Forms.SendKeys]::SendWait($key)
      Start-Sleep -Milliseconds 400
      Assert-Foreground
      $f=[System.Windows.Automation.AutomationElement]::FocusedElement
      $report.keyboard_traversal+=@{key=$key;name=$f.Current.Name;role=$f.Current.ControlType.ProgrammaticName}
    }
  } catch { $report.keyboard_traversal+=@{error=$_.Exception.Message} }
  foreach ($step in @(
      @{button='Next'; expected='Synthetic game 21'},
      @{button='Last'; expected='Synthetic game 1000000'},
      @{button='First'; expected='Synthetic game 1'},
      @{button='Start work'; expected='Completed: 1000000 / 1000000; checksum 500000500000'}
  )) {
    $s=[ordered]@{button=$step.button; expected=$step.expected; action='not sent'; state_match=$false; speech=$null; speech_matches_button=$false; speech_error=$null; status_nodes=@(); elapsed_ms=$null; error=$null}
    try {
      if ($Mode -eq 'jaws') {
        if (-not $jaws.RunScript('ClearSpeechHistory')) { throw 'JAWS clear failed' }
        Start-Sleep -Milliseconds 150
      }
      Focus-Named $step.button
      if ($Mode -eq 'jaws') {
        try {
          $s.speech=Capture-Jaws
          $s.speech_matches_button=$s.speech -match [regex]::Escape($step.button)
        } catch { $s.speech_error=$_.Exception.Message }
      }
      Assert-Foreground
      $actionTimer=[Diagnostics.Stopwatch]::StartNew()
      [System.Windows.Forms.SendKeys]::SendWait('{ENTER}')
      $s.action='keyboard Enter'
      do {
        Start-Sleep -Milliseconds 200
        Assert-Foreground
        $tree=Read-Tree
        $s.state_match=($tree | Where-Object {$_.name -eq $step.expected} | Measure-Object).Count -gt 0
        $s.status_nodes=@($tree | Where-Object {$_.name -match '^(Idle|Running:|Completed:|Cancelled:|Rows |Worker error:)'} | ForEach-Object {$_.name})
      } while (-not $s.state_match -and $actionTimer.ElapsedMilliseconds -lt 10000)
      $s.elapsed_ms=$actionTimer.ElapsedMilliseconds
    } catch { $s.error=$_.Exception.Message }
    $report.steps+= $s
  }
  if ($Mode -eq 'nvda') {
    # Debug log is diagnostic, not a speech transcript. Only retain lines
    # matching the synthetic button names; do not copy whole desktop logs.
    if (Test-Path -LiteralPath $nvdaLog) {
      $report.speech_capture='NVDA diagnostic log (not verified speech output)'
      $report.nvda_fixture_matches=@(Select-String -LiteralPath $nvdaLog -Pattern 'Speaking.*(Next|Last|First|Start work)' | ForEach-Object {$_.Line})
    }
  }
} catch { $report.reason=$_.Exception.Message; if ($report.result -eq 'tested') { $report.result='incomplete' } }
finally {
  if ($target -and -not $target.HasExited) { $target.CloseMainWindow() | Out-Null; Start-Sleep -Milliseconds 400; if (-not $target.HasExited) { Stop-Process -Id $target.Id -ErrorAction SilentlyContinue } }
  if ($reader -and -not $reader.HasExited) { $reader.CloseMainWindow() | Out-Null; Start-Sleep -Milliseconds 300; if (-not $reader.HasExited) { Stop-Process -Id $reader.Id -ErrorAction SilentlyContinue } }
  if ($clipSaved) {
    try { if ($clip) { [System.Windows.Forms.Clipboard]::SetDataObject($clip,$true) } else { [System.Windows.Forms.Clipboard]::Clear() } } catch {}
  }
  $report | ConvertTo-Json -Depth 8 | Set-Content -LiteralPath $Output -Encoding UTF8
}
