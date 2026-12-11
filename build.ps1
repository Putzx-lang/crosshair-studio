# Build Crosshair Studio tanpa perlu buka "Developer PowerShell for VS".
# Skrip ini menyiapkan compiler MSVC + Windows SDK import libraries, lalu build.

$ErrorActionPreference = "Stop"

$msvcBase = "C:\Program Files (x86)\Microsoft Visual Studio\2022\BuildTools\VC\Tools\MSVC"
$msvc = Get-ChildItem $msvcBase -Directory -ErrorAction SilentlyContinue |
    Sort-Object Name -Descending |
    Select-Object -First 1
if (-not $msvc) {
    throw "MSVC tidak ditemukan di $msvcBase. Install 'Visual Studio Build Tools' dulu."
}

$sdkCandidates = @(
    "$env:LOCALAPPDATA\Programs\winsdk-libs",
    "$env:TEMP\winsdk_nuget\pkg\c"
)
$sdk = $sdkCandidates | Where-Object { Test-Path (Join-Path $_ "um\x64\kernel32.lib") } | Select-Object -First 1
if (-not $sdk) {
    throw "Windows SDK import libraries tidak ditemukan. Lihat README bagian 'Build dari source'."
}

$env:Path = "$env:USERPROFILE\.cargo\bin;$($msvc.FullName)\bin\Hostx64\x64;$($msvc.FullName)\bin\Hostx64;$env:Path"
$env:LIB = "$($msvc.FullName)\lib\x64;$sdk\ucrt\x64;$sdk\um\x64"

$profile = if ($args.Count -gt 0) { $args[0] } else { "release" }
Write-Host "Build profile: $profile" -ForegroundColor Cyan
cargo build --profile $profile
