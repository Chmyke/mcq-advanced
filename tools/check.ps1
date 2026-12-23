# The one authoritative check of MCQ Advanced. Run it at the end of every change; its verdict is final.
# Run: powershell -NoProfile -ExecutionPolicy Bypass -File tools/check.ps1
# What does not depend on each other runs at the same time, in lanes: this script starts itself
# again with -Lane <name> for each, then prints their reports one after the other.
# Keep this file pure ASCII.
param([string]$Lane)
$ErrorActionPreference = 'Stop'
$tools = $PSScriptRoot
$root = Split-Path -Parent $tools
$web = Join-Path $root 'target/web-check'
$script:failed = @()

function Invoke-Tool([string]$name, [string[]]$arguments) {
    Write-Output "== $name $arguments"
    & powershell -NoProfile -ExecutionPolicy Bypass -File (Join-Path $tools $name) @arguments
    if ($LASTEXITCODE -ne 0) { $script:failed += $name }
}
function Invoke-Cargo([string]$name, [string[]]$arguments) {
    Write-Output "== cargo $name"
    & cargo @arguments 2>&1 | ForEach-Object { "$_" }
    if ($LASTEXITCODE -ne 0) { $script:failed += "cargo $name" }
}
function Invoke-Node([string]$name, [string[]]$arguments) {
    Write-Output "== $name"
    & node @arguments 2>&1 | ForEach-Object { "$_" }
    if ($LASTEXITCODE -ne 0) { $script:failed += $name }
}
# A web app in its debug build, for the browser lanes.
function Invoke-WebBuild([string]$app) {
    Write-Output "== web build of the $app"
    & powershell -NoProfile -ExecutionPolicy Bypass -File (Join-Path $tools 'build-web.ps1') -App $app -Debug -Out (Join-Path $web $app) 2>&1 |
        Where-Object { "$_" -match 'error|failed|warning' } | ForEach-Object { "$_" }
    if ($LASTEXITCODE -ne 0) { $script:failed += "web build of the $app" }
}

$lanes = @{
    guards = {
        Invoke-Tool 'guard-content.test.ps1'
        Invoke-Tool 'guard-content.ps1'
        Invoke-Tool 'check-dashes.test.ps1'
        Invoke-Tool 'check-dashes.ps1'
        # The GitHub release compares digests and takes its notes from CHANGELOG.md.
        Invoke-Tool 'release-github.ps1' @('-SelfTest')
    }
    native = {
        . (Join-Path $tools 'toolchain.ps1')
        # Native tools write progress to stderr: keep it from turning into terminating errors.
        $ErrorActionPreference = 'Continue'
        Invoke-Cargo 'rustfmt' @('fmt', '--all', '--check')
        Invoke-Cargo 'clippy' @('clippy', '--workspace', '--all-targets', '--quiet', '--', '-D', 'warnings')
        # Tests write the markup the layout and motion lanes look at.
        Invoke-Cargo 'tests' @('test', '--workspace', '--quiet')
        Invoke-Cargo 'command line and room' @('build', '--quiet', '-p', 'mcq-cli', '-p', 'mcq-studio', '--bins', '--example', 'room')
        # The installed program, whose window the tests never open.
        Invoke-Cargo 'studio desktop' @('check', '--quiet', '-p', 'mcq-studio', '--features', 'desktop')
        # Real papers never enter the repository. When a private list of their folders exists,
        # every answer key in them must pass the CLI without error; on CI the list is absent.
        $corpus = Join-Path $root '_prive/corpus-local.txt'
        if (Test-Path -LiteralPath $corpus) {
            Write-Output '== local corpus'
            $utf8 = New-Object System.Text.UTF8Encoding($false)
            $folders = @([IO.File]::ReadAllLines($corpus, $utf8) | ForEach-Object { $_.Trim() } | Where-Object { $_ -and -not $_.StartsWith('#') })
            $papers = @($folders | ForEach-Object { Get-ChildItem -LiteralPath $_ -Filter '*.md' -File } |
                Where-Object { $_.Name -notmatch ' - Sujet\.md$' } | ForEach-Object { $_.FullName })
            if ($papers.Count -eq 0) {
                Write-Output 'local corpus: no paper found'
                $script:failed += 'local corpus'
            } else {
                & (Join-Path $root 'target/debug/mcq.exe') check --quiet @papers 2>&1 | Where-Object { "$_" -match 'error\[|FAIL|OK:' } | ForEach-Object { "$_" }
                if ($LASTEXITCODE -ne 0) { $script:failed += 'local corpus' }
            }
        }
    }
    wasm = {
        # The licenses of the crates the builds embed travel with them: the file must be current.
        Invoke-Tool 'notices.ps1' @('-Check')
        . (Join-Path $tools 'toolchain.ps1')
        $ErrorActionPreference = 'Continue'
        # The pure core must build for the browser: no file, clock or window inside it.
        $core = 'model', 'format', 'grade', 'lint', 'crypto', 'engine', 'edit', 'publish', 'analysis', 'convert', 'math' |
            ForEach-Object { '-p'; "mcq-$_" }
        Invoke-Cargo 'wasm core' (@('build', '--quiet', '--target', 'wasm32-unknown-unknown') + $core)
        if (Get-Command wasm-bindgen -ErrorAction SilentlyContinue) {
            Invoke-WebBuild 'player'
            Invoke-WebBuild 'studio'
        } else {
            Invoke-Cargo 'web' @('build', '--quiet', '--target', 'wasm32-unknown-unknown', '-p', 'mcq-player', '-p', 'mcq-studio', '--features', 'mcq-player/web,mcq-studio/web')
        }
    }
    # The correction's theme lines laid out by a real browser, from the markup the render test wrote;
    # then every control of the student's screens answers the pointer, and reduced motion stills it.
    screens = {
        $ErrorActionPreference = 'Continue'
        Invoke-Node 'layout' @((Join-Path $tools 'layout-check.mjs'))
        Invoke-Node 'motion' @((Join-Path $tools 'motion-check.mjs'))
    }
    # The two apps driven as a teacher and a student would.
    web = {
        $ErrorActionPreference = 'Continue'
        # A practice package of the fictional demo, signed by a throwaway identity.
        $mcq = Join-Path $root 'target/debug/mcq.exe'
        $id = Join-Path $web 'check.mcqid'
        if (Test-Path -LiteralPath $id) { Remove-Item -LiteralPath $id }
        'web-check-passphrase' | & $mcq identity new $id 2>&1 | Out-Null
        'web-check-passphrase' | & $mcq publish (Join-Path $root 'examples/demo/fr.qcm.md') --identity $id --out (Join-Path $web 'player/check.mcqpack') --practice 2>&1 | Out-Null
        if ($LASTEXITCODE -ne 0) { $script:failed += 'web check package' }
        Invoke-Node 'web check' @((Join-Path $tools 'web-check.mjs'), $web)
    }
    # A class in an exam room, with its incidents: no copy lost, none counted twice.
    room = {
        $ErrorActionPreference = 'Continue'
        $copies = Join-Path $web 'room'
        if (Test-Path -LiteralPath $copies) { Remove-Item -LiteralPath $copies -Recurse -Force }
        Invoke-Node 'room' @((Join-Path $tools 'room-check.mjs'), (Join-Path $root 'target/debug/examples/room.exe'), (Join-Path $web 'player'), (Join-Path $root 'examples/gallery/physics-fr.qcm.md'), $copies)
    }
}

if ($Lane) {
    Push-Location $root
    try { & $lanes[$Lane] } finally { Pop-Location }
    if ($script:failed.Count -gt 0) { Write-Output ("LANE FAIL: {0}" -f ($script:failed -join ', ')); exit 1 }
    exit 0
}

# Starts the lanes together, prints each report when all are done, and keeps the failed ones.
function Start-Lanes([string[]]$names) {
    $folder = Join-Path $root 'target/check'
    New-Item -ItemType Directory -Force $folder | Out-Null
    $running = foreach ($name in $names) {
        $log = Join-Path $folder "$name.log"
        $arguments = "-NoProfile -ExecutionPolicy Bypass -File `"$PSCommandPath`" -Lane $name"
        $process = Start-Process powershell -ArgumentList $arguments -PassThru -NoNewWindow -RedirectStandardOutput $log -RedirectStandardError "$log.err"
        # PITFALL: without reading its handle, a process started this way loses its exit code.
        $null = $process.Handle
        @{ Name = $name; Process = $process; Log = $log }
    }
    foreach ($one in $running) {
        $one.Process.WaitForExit()
        $seconds = [int]($one.Process.ExitTime - $one.Process.StartTime).TotalSeconds
        Write-Host "---- $($one.Name) ($seconds s)"
        foreach ($file in $one.Log, "$($one.Log).err") { Get-Content -LiteralPath $file | ForEach-Object { Write-Host $_ } }
        if ($one.Process.ExitCode -ne 0) { $script:failed += $one.Name }
    }
}

Start-Lanes @('guards', 'native', 'wasm')
$edge = @("${env:ProgramFiles(x86)}\Microsoft\Edge\Application\msedge.exe", "$env:ProgramFiles\Microsoft\Edge\Application\msedge.exe") |
    Where-Object { Test-Path -LiteralPath $_ }
if ((Get-Command node -ErrorAction SilentlyContinue) -and (Get-Command wasm-bindgen -ErrorAction SilentlyContinue) -and $edge) {
    # On builds that failed, the browser would judge the former ones.
    if ($script:failed.Count -eq 0) { Start-Lanes @('screens', 'web', 'room') } else { Write-Host 'browser lanes: skipped (fix the above first)' }
} else {
    Write-Host 'browser lanes: skipped (need Node, Microsoft Edge and wasm-bindgen)'
}

if ($script:failed.Count -gt 0) {
    Write-Output ("CHECK: FAIL ({0})" -f ($script:failed -join ', '))
    exit 1
}
Write-Output 'CHECK: OK'
