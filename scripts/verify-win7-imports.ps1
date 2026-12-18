# Verifies that built executables do not import APIs/DLLs that are missing on Windows 7.
# Usage (from a Visual Studio Developer PowerShell):
#   ./scripts/verify-win7-imports.ps1 path\to\a.exe [path\to\b.exe ...]
param(
    [string[]]$ExePaths
)

$ErrorActionPreference = 'Stop'

if (-not $ExePaths -or $ExePaths.Count -eq 0) {
    throw 'Usage: ./scripts/verify-win7-imports.ps1 <exe> [exe ...]'
}

$dumpbin = Get-Command dumpbin.exe -ErrorAction SilentlyContinue
if (-not $dumpbin) {
    throw 'dumpbin.exe not found. Run this from a Visual Studio Developer PowerShell (or use ilammy/msvc-dev-cmd in CI).'
}

# Each entry is a regex matched against 'dumpbin /IMPORTS' output.
$forbidden = @(
    @{ Pattern = 'combase\.dll';                    Why = 'Win8+ COM base DLL (Win7 uses ole32.dll)' },
    @{ Pattern = 'bcryptprimitives\.dll';           Why = 'Win10 ProcessPrng lives here; Win7 must not import it' },
    @{ Pattern = 'ProcessPrng';                     Why = 'Win10+ bcryptprimitives export used by Rust std since 1.78' },
    @{ Pattern = 'EventSetInformation';             Why = 'Win8+ advapi32 export' },
    @{ Pattern = 'GetSystemTimePreciseAsFileTime';  Why = 'Win8+ kernel32 export' },
    @{ Pattern = 'WaitOnAddress|WakeByAddressSingle|WakeByAddressAll'; Why = 'Win8+ kernel32 exports (load dynamically on Win7)' },
    @{ Pattern = 'GetDpiForWindow|SetProcessDpiAwarenessContext|GetDpiForSystem'; Why = 'Win10 user32 exports (load dynamically on Win7)' },
    @{ Pattern = 'SetThreadDescription|GetThreadDescription'; Why = 'Win10 1607 kernel32 exports' }
)

$failed = $false
$report = [System.Collections.Generic.List[string]]::new()

foreach ($exe in $ExePaths) {
    if (-not (Test-Path -LiteralPath $exe)) {
        throw "Executable not found: $exe"
    }
    Write-Host "== Checking $exe"
    $imports = & $dumpbin.Source /IMPORTS $exe
    if ($LASTEXITCODE -ne 0) {
        throw "dumpbin failed for $exe (exit $LASTEXITCODE)"
    }
    $report.Add("== $exe ($(@($imports).Count) lines)")
    foreach ($rule in $forbidden) {
        $hits = @($imports | Select-String -Pattern $rule.Pattern)
        if ($hits.Count -gt 0) {
            $failed = $true
            Write-Host "  [FAIL] $($rule.Pattern) - $($rule.Why)" -ForegroundColor Red
            foreach ($hit in $hits) {
                $line = $hit.Line.Trim()
                Write-Host "    $line"
                $report.Add("$($rule.Pattern): $line")
                $safe = $line.Replace('%', '%25').Replace("\`r", '%0D').Replace("\`n", '%0A')
                if ($safe.Length -gt 800) {
                    $safe = $safe.Substring(0, 800)
                }
                Write-Host "::error title=Win7 incompatible import::$safe"
            }
        }
    }
}

if ($env:GITHUB_STEP_SUMMARY) {
    Add-Content -Path $env:GITHUB_STEP_SUMMARY -Value ("### Windows 7 import check\`n" + ($report -join "\`n"))
}

if ($failed) {
    throw 'Windows 7 incompatible imports found.'
}
Write-Host 'OK: no Windows 7 incompatible imports found.'
