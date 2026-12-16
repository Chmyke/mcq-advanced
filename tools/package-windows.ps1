# Builds the two Windows installers into target/dist, with their lines in SHA256-windows.txt:
# MCQ-Advanced-Setup-<version>.exe, the teacher's (Studio and candidate program), then
# MCQ-Advanced-Candidate-Setup-<version>.exe, the candidate program alone.
# Needs Inno Setup 6 (ISCC.exe). The version is the workspace's, from Cargo.toml.
# Run: powershell -NoProfile -ExecutionPolicy Bypass -File tools/package-windows.ps1
# Keep this file pure ASCII.
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
# What is published must be what is committed.
if (git -C $root status --porcelain) { throw 'Commit every change before building what is published.' }
$version = [regex]::Match([IO.File]::ReadAllText((Join-Path $root 'Cargo.toml')), '(?m)^version = "([^"]+)"').Groups[1].Value
if (-not $version) { throw 'No workspace version in Cargo.toml' }
# The licenses of what the desktop builds link travel with them: the notices must be current.
& powershell -NoProfile -ExecutionPolicy Bypass -File (Join-Path $PSScriptRoot 'notices.ps1') -Check
if ($LASTEXITCODE -ne 0) { throw 'Third-party notices are out of date' }

. (Join-Path $PSScriptRoot 'toolchain.ps1')
Push-Location $root
try {
    $ErrorActionPreference = 'Continue'
    foreach ($app in 'mcq-player', 'mcq-studio') {
        & cargo build --release --locked -p $app --features desktop 2>&1 | ForEach-Object { "$_" }
        if ($LASTEXITCODE -ne 0) { throw "Desktop build of $app failed" }
    }
    $ErrorActionPreference = 'Stop'
} finally { Pop-Location }

$compiler = Join-Path $env:LOCALAPPDATA 'Programs/Inno Setup 6/ISCC.exe'
if (-not (Test-Path -LiteralPath $compiler)) { $compiler = (Get-Command ISCC.exe -ErrorAction Stop).Source }
$script = Join-Path $root 'packaging/windows/mcq-advanced.iss'
$sums = ''
foreach ($installer in @(
        @{ Name = "MCQ-Advanced-Setup-$version.exe"; Defines = @() },
        @{ Name = "MCQ-Advanced-Candidate-Setup-$version.exe"; Defines = @('/DCandidate') })) {
    & $compiler /Q "/DAppVersion=$version" @($installer.Defines) $script
    if ($LASTEXITCODE -ne 0) { throw "Compilation of $($installer.Name) failed" }
    $setup = Join-Path $root "target/dist/$($installer.Name)"
    $hash = (Get-FileHash -LiteralPath $setup -Algorithm SHA256).Hash
    $sums += "$hash  $($installer.Name)`n"
    Write-Output "Installer: $setup"
    Write-Output "SHA256: $hash"
}
[IO.File]::WriteAllText((Join-Path $root 'target/dist/SHA256-windows.txt'), $sums, (New-Object Text.UTF8Encoding($false)))
