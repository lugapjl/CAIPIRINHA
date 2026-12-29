$ErrorActionPreference = 'Stop'
$managerPath = (Resolve-Path -LiteralPath (Join-Path $PSScriptRoot '..\vidra-manager.ps1')).ProviderPath
$tokens = $null
$parseErrors = $null
$tree = [Management.Automation.Language.Parser]::ParseFile($managerPath, [ref]$tokens, [ref]$parseErrors)
if ($parseErrors.Count) { throw "Manager has syntax errors: $parseErrors" }
$definition = $tree.Find({ param($node) $node -is [Management.Automation.Language.FunctionDefinitionAst] -and $node.Name -eq 'Build-Both' }, $true)
if (-not $definition) { throw 'Build-Both was not found.' }
Invoke-Expression $definition.Extent.Text

$repo = (Resolve-Path -LiteralPath (Join-Path $PSScriptRoot '..\..')).ProviderPath
$script:hasPnpm = $true
$script:received = $null
function Get-PnpmCommand {
    if (-not $script:hasPnpm) { throw 'fixture: pnpm missing' }
    [pscustomobject]@{ Path = (Join-Path $env:SystemRoot 'System32\cmd.exe') }
}
$buildRelease = {
    param([switch]$SkipInstaller, [switch]$AllowDirty, [switch]$SkipFrontendBuild, [string]$OutputDirectory)
    $script:received = @{ SkipInstaller = $SkipInstaller.IsPresent; AllowDirty = $AllowDirty.IsPresent
        SkipFrontendBuild = $SkipFrontendBuild.IsPresent; OutputDirectory = $OutputDirectory }
    $global:LASTEXITCODE = 0
}
$originalPath = $env:Path
Build-Both -Separate
if (-not $script:received.SkipInstaller -or -not $script:received.AllowDirty -or $script:received.SkipFrontendBuild -or
    -not $script:received.OutputDirectory.StartsWith((Join-Path $repo 'vidra-test-'), [StringComparison]::OrdinalIgnoreCase)) {
    throw 'Separate build options are incorrect.'
}
if ($env:Path -cne $originalPath) { throw 'Manager did not restore PATH.' }
$script:hasPnpm = $false
Build-Both -Separate
if (-not $script:received.SkipFrontendBuild -or -not $script:received.OutputDirectory) {
    throw 'Fallback must retain separate output and use the existing frontend.'
}
Build-Both
if ($script:received.OutputDirectory) { throw 'Normal builds must retain the default destination.' }
Write-Host 'CAIPIRINHA Manager checks passed.'
