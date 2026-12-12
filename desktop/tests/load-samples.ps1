param([int]$RootProcess)
$ErrorActionPreference = 'Stop'
$tree = Get-CimInstance Win32_Process | Select-Object ProcessId,ParentProcessId
$ids = @($RootProcess)
do {
    $newIds = @($tree | Where-Object { $_.ParentProcessId -in $ids -and $_.ProcessId -notin $ids } | ForEach-Object ProcessId)
    $ids += $newIds
} while ($newIds.Count)
$ids = @($ids | Where-Object { (Get-Process -Id $_ -ErrorAction SilentlyContinue).Name -in 'middle-control','msedgewebview2' })
$watch = [Diagnostics.Stopwatch]::StartNew()
$before = (Get-Process -Id $ids | Measure-Object CPU -Sum).Sum
$gpu = @(Get-Counter '\GPU Engine(*)\Utilization Percentage' -SampleInterval 1 -MaxSamples 8 | ForEach-Object {
    $matching = @($_.CounterSamples | Where-Object {
        $_.InstanceName -match '^pid_(\d+)_' -and [int]$Matches[1] -in $ids -and $_.Status -in 0,1
    })
    if (!$matching.Count) { throw 'GPU counters unavailable for the measured processes' }
    $engines = $matching | Group-Object { $_.InstanceName -replace '^pid_\d+_', '' } | ForEach-Object {
        ($_.Group | Measure-Object CookedValue -Sum).Sum
    }
    ($engines | Measure-Object -Maximum).Maximum
})
$after = (Get-Process -Id $ids | Measure-Object CPU -Sum).Sum
$seconds = $watch.Elapsed.TotalSeconds
[pscustomobject]@{ seconds=$seconds; processes=$ids.Count; cpuPercent=100*($after-$before)/$seconds/[Environment]::ProcessorCount; gpuPercent=$gpu } | ConvertTo-Json -Compress
