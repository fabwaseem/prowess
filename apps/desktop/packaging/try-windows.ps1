# Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
# SPDX-License-Identifier: AGPL-3.0-only

# Installs a package on a clean computer, starts it, and removes it again.
# With -Site it is also updated: the folder holds latest.json files that have
# to be refused (bad-*.json) and one that has to work (good.json).
# For CI only. It installs into the account that runs it.
param([Parameter(Mandatory)]$Setup, [Parameter(Mandatory)]$Shots, $Site, $NewVersion)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes, System.Drawing, System.Windows.Forms
$home2 = Join-Path $env:LOCALAPPDATA 'Prowess'
$exe = Join-Path $home2 'prowess-desktop.exe'
$key = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\Prowess'

function Shot($name) {
  $size = [Windows.Forms.Screen]::PrimaryScreen.Bounds
  $picture = New-Object Drawing.Bitmap $size.Width, $size.Height
  [Drawing.Graphics]::FromImage($picture).CopyFromScreen(0, 0, 0, 0, $picture.Size)
  $picture.Save((Join-Path $Shots "$name.png"))
}
function Find-Button($like, $seconds) {
  $end = (Get-Date).AddSeconds($seconds)
  do {
    $app = Get-Process prowess-desktop -ErrorAction SilentlyContinue | Where-Object MainWindowHandle -ne 0 | Select-Object -First 1
    if ($app) {
      try {
        $root = [Windows.Automation.AutomationElement]::FromHandle($app.MainWindowHandle)
        $found = $root.FindAll('Descendants', [Windows.Automation.Condition]::TrueCondition) |
          Where-Object { $_.Current.ControlType.ProgrammaticName -eq 'ControlType.Button' -and $_.Current.Name -like $like } |
          Select-Object -First 1
        if ($found) { return $found }
      } catch [Windows.Automation.ElementNotAvailableException] { }
    }
    Start-Sleep -Milliseconds 400
  } while ((Get-Date) -lt $end)
}
function Need-Button($like, $seconds = 60) {
  $found = Find-Button $like $seconds
  if (-not $found) { Shot 'failed'; throw "there is no button '$like'" }
  $found
}
function Press($button) { $button.GetCurrentPattern([Windows.Automation.InvokePattern]::Pattern).Invoke() }
# As a terminal that is opened now would see it.
function Get-List { (Get-Item 'HKCU:\Environment').GetValue('Path', '', 'DoNotExpandEnvironmentNames') }
function Test-Command {
  if ((Get-List).Split(';') -notcontains $home2) { throw 'terminals do not find the command line' }
  $said = & "$home2\prowess.exe" --version
  if ($LASTEXITCODE -ne 0 -or $said -notlike 'prowess *') { throw "the command line does not work: $said" }
}
function Close-App { Get-Process prowess-desktop -ErrorAction SilentlyContinue | Stop-Process -Force; Start-Sleep 1 }

New-Item -ItemType Directory -Force $Shots, "$env:USERPROFILE\.vscode\extensions\anthropic.claude-code-2.1.0" | Out-Null
$listBefore = Get-List
$run = Start-Process $Setup '/S' -Wait -PassThru
if ($run.ExitCode -ne 0) { throw "the installer ended with $($run.ExitCode)" }
foreach ($file in $exe, "$home2\THIRD-PARTY.txt", "$home2\LICENSE.txt") { if (-not (Test-Path $file)) { throw "$file is missing" } }
Test-Command
if (-not (Get-List).StartsWith($listBefore)) { throw 'the other folders were changed' }
'Terminals find the command line.'
Start-Process $exe
# A clean computer sees the first start.
Press (Need-Button 'Go to Home')
[void](Need-Button 'Show your Skills')
Shot 'windows'
'It starts.'
Start-Process 'prowess://skill/anthropics/skills/pdf'
[void](Need-Button 'Look at it')
Shot 'link'
Press (Need-Button 'Not now')
if (@(Get-Process prowess-desktop).Count -ne 1) { throw 'the link started it twice' }
'A link opens it, and only asks.'

if ($Site) {
  foreach ($bad in Get-ChildItem $Site -Filter 'bad-*.json') {
    Close-App
    Copy-Item $bad.FullName "$Site\latest.json" -Force
    Start-Process $exe
    Press (Need-Button 'Settings')
    # It looks by itself after four seconds, and this asks again.
    Press (Need-Button 'Check now')
    if (Find-Button 'Prowess * is ready' 15) { throw "$($bad.Name) was accepted" }
    Shot $bad.BaseName
    "$($bad.Name) was refused."
  }
  Close-App
  Copy-Item "$Site\good.json" "$Site\latest.json" -Force
  Start-Process $exe
  Press (Need-Button "Prowess $NewVersion is ready")
  Start-Sleep 1; Shot 'update'
  # An agent may use the command line meanwhile.
  $info = New-Object Diagnostics.ProcessStartInfo "$home2\prowess.exe", 'mcp'
  $info.UseShellExecute = $false; $info.RedirectStandardInput = $true; $info.RedirectStandardOutput = $true
  $agent = [Diagnostics.Process]::Start($info)
  $old = (Get-Process prowess-desktop | Select-Object -First 1).Id
  Press (Need-Button 'Update and restart')
  $end = (Get-Date).AddSeconds(90)
  do { Start-Sleep 1; $now = Get-Process prowess-desktop -ErrorAction SilentlyContinue | Where-Object Id -ne $old }
  while ((-not $now -or (Get-ItemProperty $key).DisplayVersion -ne $NewVersion) -and (Get-Date) -lt $end)
  if (-not $now) { Shot 'failed'; throw 'the new version did not start' }
  Press (Need-Button 'Settings')
  Start-Sleep 1; Shot 'updated'
  if ((Get-ItemProperty $key).DisplayVersion -ne $NewVersion) { throw 'the old version is still installed' }
  if ($agent.HasExited) { throw 'the running command line was stopped' }
  $agent.Kill()
  Test-Command
  "It updated itself to $NewVersion and started again."
}

Close-App
Start-Process "$home2\uninstall.exe" '/S' -Wait
$end = (Get-Date).AddSeconds(30)
while ((Test-Path $exe) -and (Get-Date) -lt $end) { Start-Sleep 1 }
if (Test-Path $exe) { throw 'it is still there after removing it' }
if ((Get-List) -ne $listBefore) { throw 'it left its folder in the list for terminals' }
if (Test-Path 'HKCU:\Software\Classes\prowess') { throw 'links still point to it' }
'It can be removed.'
