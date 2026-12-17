<#
Kiểm thử bộ cài Middle Control trên máy thật / Windows Sandbox / máy sạch.
Chạy trong PowerShell "Run as administrator":

  powershell -ExecutionPolicy Bypass -File install-check.ps1 -Installer "<...>-setup.exe" -Out "<thư mục kết quả>"

Các bước: ghi môi trường → cài im lặng (/S) → kiểm file, chữ ký, registry, shortcut, firewall →
mở ứng dụng 15 giây, đọc log tự kiểm tra thành phần → gỡ im lặng → kiểm rule firewall và file đã xóa,
log và cấu hình được giữ. Kết quả: install-check.txt (+ log, file crash nếu có) trong thư mục -Out.
-KeepInstalled: bỏ qua bước gỡ.
#>
param(
  [Parameter(Mandatory)] [string] $Installer,
  [Parameter(Mandatory)] [string] $Out,
  [switch] $KeepInstalled
)
$ErrorActionPreference = 'Stop'
$Rule = 'Middle Control (RecMedia)'
$UninstallKey = 'HKLM:\Software\Microsoft\Windows\CurrentVersion\Uninstall\Middle Control'
$LogDir = Join-Path $env:LOCALAPPDATA 'studio.recmedia.middlecontrol\logs'
New-Item -ItemType Directory -Force $Out | Out-Null
$Report = Join-Path $Out 'install-check.txt'
$results = New-Object System.Collections.Generic.List[string]
$failed = 0

function Note([string] $text) { $results.Add($text); Write-Host $text }
function Check([string] $name, [bool] $ok, [string] $detail = '') {
  $state = if ($ok) { 'ĐẠT ' } else { 'LỖI ' }
  if (-not $ok) { $script:failed++ }
  Note ("[{0}] {1}{2}" -f $state, $name, $(if ($detail) { " · $detail" } else { '' }))
}
# Đọc phần log ghi thêm từ byte offset (log đang mở bởi ứng dụng, tiếng Việt nhiều byte).
function Read-Since([string] $file, [long] $offset) {
  if (-not (Test-Path $file)) { return '' }
  $fs = [IO.File]::Open($file, 'Open', 'Read', 'ReadWrite')
  try {
    $start = [Math]::Min($offset, $fs.Length)
    $fs.Position = $start
    $buffer = New-Object byte[] ($fs.Length - $start)
    [void]$fs.Read($buffer, 0, $buffer.Length)
    return [Text.Encoding]::UTF8.GetString($buffer)
  } finally { $fs.Dispose() }
}
function Save { $results | Set-Content $Report -Encoding utf8 }
function Wait-Until([scriptblock] $condition, [int] $seconds) {
  $deadline = (Get-Date).AddSeconds($seconds)
  while ((Get-Date) -lt $deadline) { if (& $condition) { return $true }; Start-Sleep -Milliseconds 500 }
  return [bool](& $condition)
}

$admin = ([Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)
if (-not $admin) { throw 'Cần chạy PowerShell bằng quyền Administrator.' }
$Installer = (Resolve-Path $Installer).Path

# 1. Môi trường
$os = Get-CimInstance Win32_OperatingSystem
Note "Middle Control install-check · $(Get-Date -Format 'yyyy-MM-dd HH:mm:ss zzz')"
Note "Máy: $env:COMPUTERNAME · $($os.Caption) $($os.Version) · user $env:USERNAME"
Note "Bộ cài: $Installer"
Note "SHA-256: $((Get-FileHash $Installer -Algorithm SHA256).Hash.ToLower())"
$wv = Get-ItemProperty 'HKLM:\SOFTWARE\WOW6432Node\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}' -ErrorAction SilentlyContinue
Note "WebView2 trước khi cài: $(if ($wv) { $wv.pv } else { 'không có' })"
Note "node trên PATH: $(if (Get-Command node -ErrorAction SilentlyContinue) { (Get-Command node).Source } else { 'không có' })"
Note "ffmpeg trên PATH: $(if (Get-Command ffmpeg -ErrorAction SilentlyContinue) { (Get-Command ffmpeg).Source } else { 'không có' })"
$sig = Get-AuthenticodeSignature $Installer
Check 'Bộ cài có chữ ký số' ($sig.Status -ne 'NotSigned') "$($sig.Status) · $($sig.SignerCertificate.Subject)"
Note ''

# 2. Cài im lặng
$started = Get-Date
$p = Start-Process $Installer -ArgumentList '/S' -Wait -PassThru
Check 'Bộ cài thoát mã 0' ($p.ExitCode -eq 0) "mã $($p.ExitCode), $([int]((Get-Date) - $started).TotalSeconds) s"
$reg = Get-ItemProperty $UninstallKey -ErrorAction SilentlyContinue
Check 'Có mục gỡ cài đặt trong HKLM (cài cho cả máy)' ($null -ne $reg) "$($reg.DisplayName) $($reg.DisplayVersion) · $($reg.Publisher)"
$dir = if ($reg -and $reg.InstallLocation) { $reg.InstallLocation.Trim('"') } else { Join-Path $env:ProgramFiles 'Middle Control' }
Note "Thư mục cài: $dir"
foreach ($f in 'middle-control.exe', 'uninstall.exe', 'runtime\node\node.exe', 'runtime\manifest.json',
               'atem\atem.cjs', 'atem\atem-link.cjs', 'atem\atemSocketChild.cjs') {
  Check "Có file $f" (Test-Path (Join-Path $dir $f))
}
$exe = Join-Path $dir 'middle-control.exe'
foreach ($f in $exe, (Join-Path $dir 'uninstall.exe')) {
  if (Test-Path $f) {
    $s = Get-AuthenticodeSignature $f
    Check "Chữ ký $(Split-Path $f -Leaf)" ($s.Status -ne 'NotSigned') "$($s.Status) · $($s.SignerCertificate.Subject)"
  }
}
$links = @("$env:ProgramData\Microsoft\Windows\Start Menu\Programs\Middle Control.lnk",
           "$env:ProgramData\Microsoft\Windows\Start Menu\Programs\Middle Control\Middle Control.lnk")
Check 'Có shortcut Start menu' ([bool]($links | Where-Object { Test-Path $_ })) (($links | Where-Object { Test-Path $_ }) -join ', ')
$fw = Get-NetFirewallRule -DisplayName $Rule -ErrorAction SilentlyContinue
if ($fw) {
  $app = ($fw | Get-NetFirewallApplicationFilter).Program
  Check 'Rule firewall đã thêm' $true "$($fw.Direction) $($fw.Action) · profile $($fw.Profile) · $app"
  Check 'Rule firewall trỏ đúng exe' ($app -ieq $exe) $app
  Check 'Rule chỉ cho mạng Private/Domain' ("$($fw.Profile)" -notmatch 'Public|Any') "$($fw.Profile)"
  Check 'Chỉ có một rule (không trùng)' (@($fw).Count -eq 1) "$(@($fw).Count) rule"
} else { Check 'Rule firewall đã thêm' $false }
$wv = Get-ItemProperty 'HKLM:\SOFTWARE\WOW6432Node\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}' -ErrorAction SilentlyContinue
Check 'WebView2 có sau khi cài' ($null -ne $wv) "$($wv.pv)"
Note ''
Save

# 3. Mở ứng dụng
$crashBefore = @(Get-ChildItem $LogDir -Filter 'crash-*.txt' -ErrorAction SilentlyContinue).Count
$logFile = Join-Path $LogDir 'middle-control.log'
$offset = if (Test-Path $logFile) { (Get-Item $logFile).Length } else { 0 }
$app = Start-Process $exe -PassThru
$ready = Wait-Until { (Read-Since $logFile $offset) -match 'Thành phần: Middle Updater' } 30
Start-Sleep -Seconds 3
Check 'Ứng dụng còn chạy sau khi mở' (-not $app.HasExited) "PID $($app.Id)"
$session = Read-Since $logFile $offset
Check 'Log phiên mới có dòng khởi động' ($session -match 'Middle Control khởi động')
Check 'Có kết quả tự kiểm tra thành phần' $ready
$node = ($session -split "`r?`n" | Where-Object { $_ -match 'Thành phần: Node\.js' }) -join ''
Check 'Node.js dùng bản trong bộ cài' ($node -match '\[OK\]' -and $node -match [regex]::Escape((Join-Path $dir 'runtime\node\node.exe'))) $node.Trim()
$session -split "`r?`n" | Where-Object { $_ -match 'Thành phần|Hệ điều hành|WebView2|Card mạng|ERROR|WARN' } | ForEach-Object { Note "    $_" }
$session | Set-Content (Join-Path $Out 'session.log') -Encoding utf8
if (-not $app.HasExited) { Stop-Process -Id $app.Id -Force; $app.WaitForExit(10000) | Out-Null }
$crashAfter = @(Get-ChildItem $LogDir -Filter 'crash-*.txt' -ErrorAction SilentlyContinue)
Check 'Không sinh file crash mới' ($crashAfter.Count -eq $crashBefore) "$($crashAfter.Count - $crashBefore) file mới"
$crashAfter | Copy-Item -Destination $Out -ErrorAction SilentlyContinue
Note ''
Save

if ($KeepInstalled) { Note 'Bỏ qua bước gỡ (-KeepInstalled).' }
else {
  # 4. Gỡ im lặng (bộ gỡ NSIS tự chép ra thư mục tạm rồi chạy, nên chờ theo registry)
  $u = Start-Process (Join-Path $dir 'uninstall.exe') -ArgumentList '/S' -Wait -PassThru
  $gone = Wait-Until { -not (Test-Path $UninstallKey) } 90
  Check 'Gỡ xong, xóa mục gỡ cài đặt' $gone "mã $($u.ExitCode)"
  Start-Sleep -Seconds 2
  Check 'Đã xóa exe' (-not (Test-Path $exe))
  Check 'Đã xóa runtime\node' (-not (Test-Path (Join-Path $dir 'runtime\node\node.exe')))
  Check 'Đã xóa rule firewall' ($null -eq (Get-NetFirewallRule -DisplayName $Rule -ErrorAction SilentlyContinue))
  Check 'Giữ lại thư mục log' (Test-Path $LogDir)
}
Note ''
Note $(if ($failed) { "KẾT QUẢ: $failed mục LỖI" } else { 'KẾT QUẢ: tất cả ĐẠT' })
Save
exit $failed
