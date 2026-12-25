param(
    [int]$Seconds = 300,
    [int]$IntervalSeconds = 30,
    [string]$ExePath = (Join-Path $PSScriptRoot '..\target\release\mdlight.exe'),
    [string]$SamplePath = (Join-Path $PSScriptRoot '..\sample.md')
)

$ErrorActionPreference = 'Stop'

if (-not (Test-Path $ExePath)) {
    throw "Executable not found: $ExePath"
}
if (-not (Test-Path $SamplePath)) {
    throw "Sample file not found: $SamplePath"
}

$proc = Start-Process -FilePath $ExePath -ArgumentList @($SamplePath) -PassThru
Start-Sleep -Seconds 2

function Snapshot($label, $processId) {
    $p = Get-Process -Id $processId -ErrorAction Stop
    [pscustomobject]@{
        Label   = $label
        Time    = Get-Date
        CPU_s   = [double]$p.CPU
        PM_MB   = [math]::Round($p.PM / 1MB, 2)
        WS_MB   = [math]::Round($p.WS / 1MB, 2)
        Handles = [int]$p.Handles
    }
}

try {
    $rows = @()
    $rows += Snapshot 'start' $proc.Id

    $deadline = (Get-Date).AddSeconds($Seconds)
    while ((Get-Date) -lt $deadline) {
        Start-Sleep -Seconds $IntervalSeconds
        try {
            $rows += Snapshot 'sample' $proc.Id
        } catch {
            break
        }
    }

    try {
        $rows[-1] = Snapshot 'end' $proc.Id
    } catch {
        # process exited before the final snapshot
    }

    $first = $rows[0]
    $last = $rows[-1]
    $elapsed = ($last.Time - $first.Time).TotalSeconds
    $cpuDelta = [math]::Round($last.CPU_s - $first.CPU_s, 2)
    $avgCores = if ($elapsed -gt 0) { [math]::Round(($last.CPU_s - $first.CPU_s) / $elapsed, 3) } else { 0 }
    $pmDelta = [math]::Round($last.PM_MB - $first.PM_MB, 2)
    $wsDelta = [math]::Round($last.WS_MB - $first.WS_MB, 2)

    "Process: mdlight ($($proc.Id))"
    "Elapsed: {0:N2} s" -f $elapsed
    "CPU delta: {0:N2} s" -f $cpuDelta
    "Average CPU cores: {0:N3}" -f $avgCores
    "Private memory delta: {0:N2} MB" -f $pmDelta
    "Working set delta: {0:N2} MB" -f $wsDelta
    ""
    "Samples:"
    $rows | Format-Table -AutoSize
}
finally {
    try { Stop-Process -Id $proc.Id -Force -ErrorAction SilentlyContinue } catch {}
}
