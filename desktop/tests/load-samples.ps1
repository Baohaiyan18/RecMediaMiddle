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
$memory = [Collections.Generic.List[object]]::new()
$paths = '\GPU Engine(*)\Utilization Percentage','\GPU Process Memory(*)\Dedicated Usage','\GPU Process Memory(*)\Shared Usage'
# Wildcards include unrelated processes that can exit mid-sample. Validate our own counters below.
$gpu = @(Get-Counter $paths -SampleInterval 1 -MaxSamples 8 -ErrorAction SilentlyContinue | ForEach-Object {
    $matching = @($_.CounterSamples | Where-Object {
        $_.InstanceName -match '^pid_(\d+)_' -and [int]$Matches[1] -in $ids
    })
    if ($matching | Where-Object Status -NotIn 0,1) { throw 'Invalid counter for a measured process' }
    $sample = @{}
    foreach ($kind in 'Dedicated','Shared') {
        $usage = $matching | Where-Object Path -Like "*\$kind Usage" | Measure-Object CookedValue -Sum
        if (!$usage.Count) { throw "Missing GPU memory counter: $kind" }
        $sample[$kind] = $usage.Sum
    }
    $memory.Add($sample)
    $engines = $matching | Where-Object Path -Like '*\Utilization Percentage' | Group-Object { $_.InstanceName -replace '^pid_\d+_', '' } | ForEach-Object {
        ($_.Group | Measure-Object CookedValue -Sum).Sum
    }
    if (!$engines.Count) { throw 'GPU counters unavailable for the measured processes' }
    ($engines | Measure-Object -Maximum).Maximum
})
if ($gpu.Count -ne 8) { throw 'Incomplete GPU samples' }
$after = (Get-Process -Id $ids | Measure-Object CPU -Sum).Sum
$seconds = $watch.Elapsed.TotalSeconds
[pscustomobject]@{ seconds=$seconds; processes=$ids.Count; cpuPercent=100*($after-$before)/$seconds/[Environment]::ProcessorCount; gpuPercent=$gpu; gpuMemoryBytes=$memory } | ConvertTo-Json -Compress
