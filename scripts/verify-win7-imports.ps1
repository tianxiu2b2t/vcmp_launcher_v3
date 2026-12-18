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

# Fatal: these imports make the launcher fail to start on a patched Windows 7 SP1.
# Each entry is a regex matched against 'dumpbin /IMPORTS' output.
$forbidden = @(
    @{ Pattern = 'combase\.dll';                    Why = 'Win8+ COM base DLL (Win7 uses ole32.dll)' },
    @{ Pattern = 'bcryptprimitives\.dll';           Why = 'Win10 ProcessPrng lives here; Win7 must not import it' },
    @{ Pattern = 'ProcessPrng';                     Why = 'Win10+ bcryptprimitives export used by Rust std since 1.78' },
    @{ Pattern = 'GetSystemTimePreciseAsFileTime';  Why = 'Win8+ kernel32 export' },
    @{ Pattern = 'WaitOnAddress|WakeByAddressSingle|WakeByAddressAll'; Why = 'Win8+ kernel32 exports (load dynamically on Win7)' },
    @{ Pattern = 'GetDpiForWindow|SetProcessDpiAwarenessContext|GetDpiForSystem'; Why = 'Win10 user32 exports (load dynamically on Win7)' },
    @{ Pattern = 'SetThreadDescription|GetThreadDescription'; Why = 'Win10 1607 kernel32 exports' }
)

# Known Windows 7 prerequisite: Microsoft's WebView2Loader (statically linked from
# webview2-com-sys) imports EventSetInformation from advapi32.dll. It exists on Windows 7 SP1
# after installing KB3080149 (x64: download id 48636, x86: 48638), which is the same answer
# Tauri gave in https://github.com/tauri-apps/tauri/issues/5163. Warn instead of failing.
$knownRequirements = @(
    @{ Pattern = 'EventSetInformation'; Why = 'Microsoft WebView2Loader imports it; Windows 7 SP1 requires KB3080149 (x64: id=48636, x86: id=48638)' }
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
                $report.Add("[FAIL] $($rule.Pattern): $line")
                $safe = $line.Replace('%', '%25').Replace([char]13, '%0D').Replace([char]10, '%0A')
                if ($safe.Length -gt 800) {
                    $safe = $safe.Substring(0, 800)
                }
                Write-Host "::error title=Win7 incompatible import::$safe"
            }
        }
    }
    foreach ($rule in $knownRequirements) {
        $hits = @($imports | Select-String -Pattern $rule.Pattern)
        if ($hits.Count -gt 0) {
            Write-Host "  [WARN] $($rule.Pattern) - $($rule.Why)" -ForegroundColor Yellow
            foreach ($hit in $hits) {
                $line = $hit.Line.Trim()
                Write-Host "    $line"
                $report.Add("[WARN] $($rule.Pattern): $line")
                Write-Host "::notice title=Win7 prerequisite::$($rule.Why)"
            }
        }
    }
}

if ($env:GITHUB_STEP_SUMMARY) {
    $summary = "### Windows 7 import check" + [char]10 + ($report -join [char]10)
    Add-Content -Path $env:GITHUB_STEP_SUMMARY -Value $summary
}

if ($failed) {
    throw 'Windows 7 incompatible imports found.'
}
Write-Host 'OK: no Windows 7 incompatible imports found.'
