# End-to-end test of the Windows installer (run by CI on a clean machine).
#
# Installs silently with every task, checks the files, the registry entries
# and the user PATH, runs the installed mdread in its smoke mode (exit 0 only
# when the page really rendered), then uninstalls silently and checks that
# the files, the registry entries and the PATH entry are gone.
#
#   pwsh install/test-installer.ps1 -Setup dist/md-files-0.6.0-setup.exe -Doc demo/manual-test.md

param(
    [Parameter(Mandatory = $true)][string]$Setup,
    [Parameter(Mandatory = $true)][string]$Doc
)

$ErrorActionPreference = 'Stop'
$app = Join-Path $env:LOCALAPPDATA 'Programs\md-files'
$failures = @()
function Check([bool]$ok, [string]$what) {
    if ($ok) { "ok      $what" } else { "FAILED  $what"; $script:failures += $what }
}
function UserPath { [Environment]::GetEnvironmentVariable('Path', 'User') }

# 1. Install.
$p = Start-Process -FilePath (Resolve-Path $Setup) -Wait -PassThru -ArgumentList @(
    '/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART', '/CURRENTUSER',
    '/TASKS="path,contextmenu,default,startmenu"', '/LOG="install.log"')
Check ($p.ExitCode -eq 0) "installer exit code 0 (got $($p.ExitCode))"
foreach ($exe in 'mdread.exe', 'md2html.exe', 'md2docx.exe', 'unins000.exe') {
    Check (Test-Path (Join-Path $app $exe)) "installed $exe"
}
$open = (Get-ItemProperty 'HKCU:\Software\Classes\mdfiles.mdread\shell\open\command' -ErrorAction SilentlyContinue).'(default)'
Check ($open -eq "`"$app\mdread.exe`" `"%1`"") 'open command points at the installed mdread'
$default = (Get-ItemProperty 'HKCU:\Software\Classes\.md' -ErrorAction SilentlyContinue).'(default)'
Check ($default -eq 'mdfiles.mdread') '.md opens with mdread by default'
Check (Test-Path 'HKCU:\Software\Classes\SystemFileAssociations\.md\shell\mdfiles.todocx\command') 'Explorer entry Convert to Word'
Check (@((UserPath) -split ';') -contains $app) 'install folder on the user PATH'
Check (Test-Path (Join-Path $env:APPDATA 'Microsoft\Windows\Start Menu\Programs\mdread.lnk')) 'Start menu shortcut'

# 2. The installed mdread really renders a page (not just starts).
$env:MDREAD_SMOKE = '1'
$run = Start-Process -FilePath (Join-Path $app 'mdread.exe') -ArgumentList "`"$((Resolve-Path $Doc).Path)`"" -Wait -PassThru
Remove-Item Env:MDREAD_SMOKE
Check ($run.ExitCode -eq 0) "installed mdread smoke run exit code 0 (got $($run.ExitCode))"
$html = Join-Path $env:RUNNER_TEMP 'installer-test.html'
$conv = Start-Process -FilePath (Join-Path $app 'md2html.exe') -ArgumentList "`"$((Resolve-Path $Doc).Path)`"", '-o', "`"$html`"" -Wait -PassThru -NoNewWindow
Check (($conv.ExitCode -eq 0) -and (Test-Path $html)) 'installed md2html converts the document'

# 3. Uninstall (the uninstaller re-launches itself from a temp copy: wait for the files to go).
$u = Start-Process -FilePath (Join-Path $app 'unins000.exe') -Wait -PassThru -ArgumentList '/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART'
Check ($u.ExitCode -eq 0) "uninstaller exit code 0 (got $($u.ExitCode))"
for ($i = 0; ($i -lt 60) -and (Test-Path (Join-Path $app 'mdread.exe')); $i++) { Start-Sleep -Seconds 1 }
Start-Sleep -Seconds 2
Check (-not (Test-Path (Join-Path $app 'mdread.exe'))) 'program files removed'
Check (-not (Test-Path $app)) 'install folder removed'
Check (-not (Test-Path 'HKCU:\Software\Classes\mdfiles.mdread')) 'document type removed from the registry'
Check (-not (Test-Path 'HKCU:\Software\Classes\SystemFileAssociations\.md\shell\mdfiles.read')) 'Explorer entries removed'
Check (-not (@((UserPath) -split ';') -contains $app)) 'install folder removed from the user PATH'

if ($failures.Count -gt 0) {
    "`n$($failures.Count) check(s) failed. Installer log:"
    if (Test-Path install.log) { Get-Content install.log -Tail 40 }
    exit 1
}
"`nInstaller test passed."
