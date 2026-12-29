param()

$ErrorActionPreference = 'Stop'
$repo = (Resolve-Path (Join-Path $PSScriptRoot '..')).ProviderPath
$launcher = Join-Path $repo 'launcher'
$buildRelease = Join-Path $PSScriptRoot 'build-release.ps1'
$targetTriple = 'x86_64-pc-windows-msvc'

function Get-PnpmCommand {
    foreach ($name in @('pnpm.cmd', 'pnpm')) {
        $command = Get-Command $name -CommandType Application -ErrorAction SilentlyContinue | Select-Object -First 1
        if ($command) { return [pscustomobject]@{ Path = $command.Source; Prefix = @() } }
    }
    foreach ($name in @('corepack.cmd', 'corepack')) {
        $command = Get-Command $name -CommandType Application -ErrorAction SilentlyContinue | Select-Object -First 1
        if ($command) { return [pscustomobject]@{ Path = $command.Source; Prefix = @('pnpm') } }
    }

    $pnpmHomes = @(
        $env:PNPM_HOME,
        (Join-Path $env:APPDATA 'npm'),
        (Join-Path $env:LOCALAPPDATA 'pnpm'),
        (Join-Path $env:ProgramFiles 'nodejs')
    ) | Where-Object { $_ }
    foreach ($pnpmHomePath in $pnpmHomes) {
        foreach ($name in @('pnpm.cmd', 'pnpm.exe')) {
            $candidate = Join-Path $pnpmHomePath $name
            if (Test-Path -LiteralPath $candidate -PathType Leaf) {
                return [pscustomobject]@{ Path = $candidate; Prefix = @() }
            }
        }
        $candidate = Join-Path $pnpmHomePath 'corepack.cmd'
        if (Test-Path -LiteralPath $candidate -PathType Leaf) {
            return [pscustomobject]@{ Path = $candidate; Prefix = @('pnpm') }
        }
    }
    throw 'pnpm was not found. Install Node.js 24 and pnpm 11, or make corepack.cmd available on PATH; then close and reopen this menu.'
}

function Invoke-Checked([scriptblock]$Command, [string]$Label) {
    & $Command
    if ($LASTEXITCODE -ne 0) { throw "$Label failed with exit code $LASTEXITCODE." }
}

function Build-Launcher {
    $manager = $null
    try { $manager = Get-PnpmCommand } catch { Write-Warning $_ }
    if ($manager) {
        $managerPath = $manager.Path
        $managerArgs = @($manager.Prefix) + @('tauri', 'build', '--no-bundle')
        Push-Location $launcher
        try {
            Invoke-Checked { & $managerPath @managerArgs } 'Launcher build'
        } finally {
            Pop-Location
        }
    } else {
        $frontendIndex = Join-Path $launcher 'dist\index.html'
        if (-not (Test-Path -LiteralPath $frontendIndex -PathType Leaf)) {
            throw 'pnpm is missing and launcher/dist is not built. Install Node.js 24 with pnpm 11, or build the frontend first.'
        }
        Write-Warning 'pnpm is missing; compiling the Rust launcher with the existing launcher/dist frontend. New UI source edits will not be included.'
        Push-Location (Join-Path $launcher 'src-tauri')
        try {
            Invoke-Checked { cargo build --release --locked } 'Launcher build'
        } finally {
            Pop-Location
        }
    }
    Write-Host "Launcher: $(Join-Path $launcher 'src-tauri\target\release\larp-launcher.exe')"
}

function Build-Runtime {
    Push-Location $repo
    try {
        Invoke-Checked { cargo build --release --locked -p larp --target $targetTriple } 'Runtime build'
    } finally {
        Pop-Location
    }
    Write-Host "Runtime: $(Join-Path $repo "target\$targetTriple\release\vodka.exe")"
}

function Build-Both([switch]$Separate) {
    $outputDir = if ($Separate) { Join-Path $repo ('vidra-test-' + [guid]::NewGuid().ToString('N')) } else { Join-Path $repo 'dist' }
    $buildOptions = @{ SkipInstaller = $true; AllowDirty = $true }
    if ($Separate) { $buildOptions.OutputDirectory = $outputDir }
    $manager = $null
    try { $manager = Get-PnpmCommand } catch { Write-Warning $_ }
    if ($manager) {
        $previousPath = $env:Path
        $env:Path = (Split-Path -Parent $manager.Path) + ';' + $previousPath
        try {
            & $buildRelease @buildOptions
            if ($LASTEXITCODE -ne 0) { throw "Combined build failed with exit code $LASTEXITCODE." }
        } finally {
            $env:Path = $previousPath
        }
    } else {
        Write-Warning 'pnpm is missing; building both executables and the package with the existing launcher/dist frontend.'
        $buildOptions.SkipFrontendBuild = $true
        & $buildRelease @buildOptions
        if ($LASTEXITCODE -ne 0) { throw "Combined build failed with exit code $LASTEXITCODE." }
    }
    Write-Host "Release package: $(Join-Path $outputDir 'VIdra-win64.zip')"
    Write-Host "Checksums:       $(Join-Path $outputDir 'SHA256SUMS.txt')"
}

function Replace-ExactlyOnce([string]$Text, [string]$Pattern, [scriptblock]$Replacement, [string]$Label) {
    $matches = [regex]::Matches($Text, $Pattern)
    if ($matches.Count -ne 1) { throw "Expected one $Label; found $($matches.Count). No version files were changed." }
    [regex]::Replace($Text, $Pattern, [System.Text.RegularExpressions.MatchEvaluator]$Replacement, 1)
}

function Update-ReleaseVersions([string]$Version, [string]$Title, [string]$Notes) {
    $versionPath = Join-Path $repo 'launcher\src-tauri\Cargo.toml'
    $currentText = [IO.File]::ReadAllText($versionPath)
    $currentMatch = [regex]::Match($currentText, '(?m)^version\s*=\s*"(\d+\.\d+\.\d+)"\s*$')
    if (-not $currentMatch.Success) { throw 'Could not read the current launcher version.' }
    $old = $currentMatch.Groups[1].Value

    $currentParts = @($old.Split('.') | ForEach-Object { [int]$_ })
    $nextParts = @($Version.Split('.') | ForEach-Object { [int]$_ })
    $isNewer = $false
    for ($i = 0; $i -lt 3; $i++) {
        if ($nextParts[$i] -gt $currentParts[$i]) { $isNewer = $true; break }
        if ($nextParts[$i] -lt $currentParts[$i]) { break }
    }
    if (-not $isNewer) { throw "Version $Version must be newer than $old." }

    $encoding = [Text.UTF8Encoding]::new($false)
    $changes = [ordered]@{}
    $changes['apps/larp/Cargo.toml'] = Replace-ExactlyOnce `
        ([IO.File]::ReadAllText((Join-Path $repo 'apps\larp\Cargo.toml'))) `
        '(?ms)(^\[package\][^\[]*?^version\s*=\s*")[^"]+("\s*$)' `
        { param($m) $m.Groups[1].Value + $Version + $m.Groups[2].Value } 'runtime package version'
    $changes['launcher/src-tauri/Cargo.toml'] = Replace-ExactlyOnce `
        $currentText '(?ms)(^\[package\][^\[]*?^version\s*=\s*")[^"]+("\s*$)' `
        { param($m) $m.Groups[1].Value + $Version + $m.Groups[2].Value } 'launcher package version'
    $changes['launcher/src-tauri/tauri.conf.json'] = Replace-ExactlyOnce `
        ([IO.File]::ReadAllText((Join-Path $repo 'launcher\src-tauri\tauri.conf.json'))) `
        '(?m)^\s*"version"\s*:\s*"[^"]+"' `
        { param($m) $m.Value -replace '"[^"]+"$', ('"' + $Version + '"') } 'Tauri version'
    $changes['launcher/package.json'] = Replace-ExactlyOnce `
        ([IO.File]::ReadAllText((Join-Path $repo 'launcher\package.json'))) `
        '(?m)^\s*"version"\s*:\s*"[^"]+"' `
        { param($m) $m.Value -replace '"[^"]+"$', ('"' + $Version + '"') } 'npm package version'
    $changes['Cargo.lock'] = Replace-ExactlyOnce `
        ([IO.File]::ReadAllText((Join-Path $repo 'Cargo.lock'))) `
        '(?ms)(^\[\[package\]\]\r?\nname = "larp"\r?\nversion = ")[^"]+("\s*\r?\n)' `
        { param($m) $m.Groups[1].Value + $Version + $m.Groups[2].Value } 'runtime Cargo.lock version'
    $changes['launcher/src-tauri/Cargo.lock'] = Replace-ExactlyOnce `
        ([IO.File]::ReadAllText((Join-Path $repo 'launcher\src-tauri\Cargo.lock'))) `
        '(?ms)(^\[\[package\]\]\r?\nname = "larp-launcher"\r?\nversion = ")[^"]+("\s*\r?\n)' `
        { param($m) $m.Groups[1].Value + $Version + $m.Groups[2].Value } 'launcher Cargo.lock version'

    $readmePath = Join-Path $repo 'README.md'
    $changes['README.md'] = Replace-ExactlyOnce `
        ([IO.File]::ReadAllText($readmePath)) `
        ('(?m)(It should show \*\*v)' + [regex]::Escape($old) + '(\*\*\.)') `
        { param($m) $m.Groups[1].Value + $Version + $m.Groups[2].Value } 'README version example'

    $changelogPath = Join-Path $repo 'CHANGELOG.md'
    $changelog = [IO.File]::ReadAllText($changelogPath)
    if ($changelog -notmatch '(?m)^# Changelog\s*$') { throw 'Could not find the CHANGELOG.md heading. No version files were changed.' }
    $entry = "## $Version - $Title`r`n`r`n"
    if (-not [string]::IsNullOrWhiteSpace($Notes)) { $entry += "- $Notes`r`n`r`n" }
    $changes['CHANGELOG.md'] = [regex]::Replace($changelog, '(?m)^# Changelog\s*$', { param($m) $m.Value.TrimEnd() + "`r`n`r`n" + $entry.TrimEnd() }, 1)

    foreach ($relative in $changes.Keys) {
        [IO.File]::WriteAllText((Join-Path $repo $relative), $changes[$relative], $encoding)
    }
    Write-Host "Updated release version $old -> $Version in manifests, lockfiles, README and CHANGELOG."
}

function Prepare-Release {
    $currentText = [IO.File]::ReadAllText((Join-Path $repo 'launcher\src-tauri\Cargo.toml'))
    $current = [regex]::Match($currentText, '(?m)^version\s*=\s*"([^"]+)"').Groups[1].Value
    $version = Read-Host "New stable version (current: $current; format X.Y.Z)"
    if ($version -notmatch '^\d+\.\d+\.\d+$') { throw 'Enter a stable version such as 1.0.3.' }
    $title = Read-Host 'Short release title (Enter for CAIPIRINHA release)'
    if ([string]::IsNullOrWhiteSpace($title)) { $title = 'CAIPIRINHA release' }
    $notes = Read-Host 'One-line release note (optional)'
    Update-ReleaseVersions $version $title $notes
    Build-Both
    Write-Host ''
    Write-Host "Prepared tag: vidra-$version"
    Write-Host 'Upload/publish is not automatic. Review and commit the version changes, then rebuild option 3 from that commit before publishing.'
    Write-Host "GitHub release page: https://github.com/luisgabriel-eng/VIdra/releases/new?tag=vidra-$version"
}

do {
    Write-Host ''
    Write-Host 'CAIPIRINHA project builder'
    Write-Host '1. Compile launcher only'
    Write-Host '2. Compile runtime only'
    Write-Host '3. Compile both and prepare package'
    Write-Host '4. Bump version and prepare a GitHub release'
    Write-Host '5. Compile both into a separate test folder'
    Write-Host '0. Exit'
    $choice = Read-Host 'Choose an option'
    try {
        switch ($choice) {
            '1' { Build-Launcher }
            '2' { Build-Runtime }
            '3' { Build-Both }
            '4' { Prepare-Release }
            '5' { Build-Both -Separate }
            '0' { break }
            default { Write-Host 'Choose 0, 1, 2, 3, 4 or 5.' }
        }
    } catch {
        Write-Host "`nOperation stopped: $_" -ForegroundColor Red
    }
    if ($choice -ne '0') { [void](Read-Host 'Press Enter to return to the menu') }
} while ($choice -ne '0')
