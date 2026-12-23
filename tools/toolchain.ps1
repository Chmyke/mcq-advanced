# Loads the MSVC linker into the current shell and pins the Rust flags every build shares.
# Dot-source it before any cargo command: . tools/toolchain.ps1
# PITFALL: never run cargo from Git Bash on Windows; its link.exe shadows MSVC.
# Keep this file pure ASCII.
$ErrorActionPreference = 'Stop'
# On Linux, where build-web.ps1 also runs, cc links and nothing is to load.
if ($env:OS -eq 'Windows_NT' -and -not (Get-Command link.exe -ErrorAction SilentlyContinue)) {
    $locator = Join-Path ${env:ProgramFiles(x86)} 'Microsoft Visual Studio/Installer/vswhere.exe'
    if (-not (Test-Path -LiteralPath $locator)) { throw 'Visual Studio C++ build tools are required.' }
    $studio = & $locator -latest -products '*' -property installationPath
    if (-not $studio) { throw 'Visual Studio C++ build tools are required.' }
    # The linker alone: rustc and the crates that build C find the libraries and headers by
    # themselves. WHY not Launch-VsDevShell: it took minutes on a busy computer.
    $linker = Get-ChildItem (Join-Path $studio 'VC/Tools/MSVC') -Directory |
        Sort-Object Name -Descending |
        ForEach-Object { Join-Path $_.FullName 'bin/HostX64/x64' } |
        Where-Object { Test-Path -LiteralPath (Join-Path $_ 'link.exe') } |
        Select-Object -First 1
    if (-not $linker) { throw 'No x64 MSVC linker found.' }
    $env:PATH = "$linker;$env:PATH"
}
# Binaries are public: map the profile folder to "~" so no build reveals the author's paths.
# cargo keys its cache on this flag, so every build must get the same one.
$profileFolder = if ($env:USERPROFILE) { $env:USERPROFILE } else { $env:HOME }
$remap = "--remap-path-prefix=$profileFolder=~"
$flags = @($env:CARGO_ENCODED_RUSTFLAGS -split [char]0x1f | Where-Object { $_ })
if ($flags -notcontains $remap) { $env:CARGO_ENCODED_RUSTFLAGS = ($flags + $remap) -join [char]0x1f }
