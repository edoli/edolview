$ErrorActionPreference = 'Stop'

$Runs = 5
$IdleTimeoutMs = 10000
$PollIntervalMs = 50
$TargetPaths = @()

for ($argIndex = 0; $argIndex -lt $args.Count; $argIndex++) {
    $argValue = [string]$args[$argIndex]

    switch -Regex ($argValue) {
        '^-Runs$' {
            $argIndex++
            if ($argIndex -ge $args.Count) {
                throw 'Missing value for -Runs'
            }
            $Runs = [int]$args[$argIndex]
            continue
        }
        '^-IdleTimeoutMs$' {
            $argIndex++
            if ($argIndex -ge $args.Count) {
                throw 'Missing value for -IdleTimeoutMs'
            }
            $IdleTimeoutMs = [int]$args[$argIndex]
            continue
        }
        '^-PollIntervalMs$' {
            $argIndex++
            if ($argIndex -ge $args.Count) {
                throw 'Missing value for -PollIntervalMs'
            }
            $PollIntervalMs = [int]$args[$argIndex]
            continue
        }
        default {
            $TargetPaths += $argValue
        }
    }
}

if ($TargetPaths.Count -eq 0) {
    throw 'Pass one or more executable paths. Example: .\\measure-startup.ps1 -Runs 5 app1.exe app2.exe'
}

function Stop-ExistingEdolview {
    Get-Process edolview -ErrorAction SilentlyContinue | ForEach-Object {
        try {
            Stop-Process -Id $_.Id -Force -ErrorAction Stop
        } catch {
            Write-Warning "Failed to stop existing edolview process $($_.Id): $($_.Exception.Message)"
        }
    }
    Start-Sleep -Milliseconds 700
}

function Measure-Startup {
    param(
        [string]$Path
    )

    Stop-ExistingEdolview

    $proc = New-Object System.Diagnostics.Process
    $proc.StartInfo = New-Object System.Diagnostics.ProcessStartInfo
    $proc.StartInfo.FileName = $Path
    $proc.StartInfo.UseShellExecute = $true

    $sw = [System.Diagnostics.Stopwatch]::StartNew()
    $null = $proc.Start()

    $waitForIdleOk = $false
    try {
        $waitForIdleOk = $proc.WaitForInputIdle($IdleTimeoutMs)
    } catch {
    }

    do {
        Start-Sleep -Milliseconds $PollIntervalMs
        try {
            $proc.Refresh()
        } catch {
            break
        }
    } until ($proc.HasExited -or $proc.MainWindowHandle -ne 0)

    $sw.Stop()

    $result = [pscustomobject]@{
        Path          = $Path
        ElapsedMs     = [math]::Round($sw.Elapsed.TotalMilliseconds, 2)
        WaitForIdleOk = $waitForIdleOk
        HasWindow     = (-not $proc.HasExited) -and ($proc.MainWindowHandle -ne 0)
        ExitedEarly   = $proc.HasExited
        ProcessId     = $proc.Id
    }

    if (-not $proc.HasExited) {
        try {
            if ($proc.CloseMainWindow()) {
                if (-not $proc.WaitForExit(2000)) {
                    Stop-Process -Id $proc.Id -Force -ErrorAction Stop
                }
            } else {
                Stop-Process -Id $proc.Id -Force -ErrorAction Stop
            }
        } catch {
            Write-Warning "Failed to stop measured process $($proc.Id): $($_.Exception.Message)"
        }
    }

    Start-Sleep -Milliseconds 500
    return $result
}

foreach ($targetPath in $TargetPaths) {
    if (-not (Test-Path -LiteralPath $targetPath)) {
        throw "Target executable not found: $targetPath"
    }

    Write-Host "TARGET`t$targetPath"

    $measurements = for ($i = 1; $i -le $Runs; $i++) {
        $measurement = Measure-Startup -Path $targetPath
        [pscustomobject]@{
            Run           = $i
            ElapsedMs     = $measurement.ElapsedMs
            WaitForIdleOk = $measurement.WaitForIdleOk
            HasWindow     = $measurement.HasWindow
            ExitedEarly   = $measurement.ExitedEarly
        }
    }

    $measurements | Format-Table -AutoSize

    $avg = ($measurements | Measure-Object -Property ElapsedMs -Average).Average
    $min = ($measurements | Measure-Object -Property ElapsedMs -Minimum).Minimum
    $max = ($measurements | Measure-Object -Property ElapsedMs -Maximum).Maximum

    Write-Host ("SUMMARY`tavg_ms={0:N2}`tmin_ms={1:N2}`tmax_ms={2:N2}" -f $avg, $min, $max)
    Write-Host ''
}

Stop-ExistingEdolview
