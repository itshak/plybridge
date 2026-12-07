#Requires -Version 5.1
[CmdletBinding()]
param(
  [Parameter(Mandatory=$true)][string]$BinaryDirectory,
  [Parameter(Mandatory=$true)][string]$EvidenceDirectory,
  [ValidateSet('uia','jaws','nvda')][string]$Mode='uia',
  [switch]$AllowExistingReader,
  [string[]]$Candidates=@('gpui','slint','egui','tauri')
)
$ErrorActionPreference='Stop'
if ((Get-Process -Id $PID).SessionId -eq 0) { throw 'Run this batch in an interactive test desktop, not Session 0' }
if ($AllowExistingReader -and $Mode -ne 'uia') { throw 'Existing reader may be retained only in non-owning UIA mode' }
$BinaryDirectory=(Resolve-Path -LiteralPath $BinaryDirectory).Path
New-Item -ItemType Directory -Force -Path $EvidenceDirectory | Out-Null
$EvidenceDirectory=(Resolve-Path -LiteralPath $EvidenceDirectory).Path
foreach($candidate in $Candidates) {
  if ($candidate -notin @('gpui','slint','egui','tauri')) { throw 'Unknown candidate' }
  $binary=Join-Path $BinaryDirectory "plybridge-$candidate-probe.exe"
  $output=Join-Path $EvidenceDirectory "$candidate-$Mode.json"
  if(Test-Path -LiteralPath $output) { throw "Evidence file already exists: $output" }
  $args=@('-NoProfile','-STA','-File',(Join-Path $PSScriptRoot 'desktop-smoke.ps1'),'-Binary',$binary,'-Output',$output,'-Mode',$Mode)
  if($AllowExistingReader){$args+='-AllowExistingReader'}
  & powershell.exe @args
  if(-not(Test-Path -LiteralPath $output)){throw "No evidence for $candidate"}
  $r=Get-Content -LiteralPath $output -Raw | ConvertFrom-Json
  [ordered]@{candidate=$candidate;result=$r.result;matched=$r.matched_steps;reason=$r.reason}|ConvertTo-Json -Compress
  if($Mode -ne 'uia' -and (Get-Process jfw,nvda -ErrorAction SilentlyContinue)) {throw 'A reader remains active; stop the batch without changing its settings or privileges'}
}
