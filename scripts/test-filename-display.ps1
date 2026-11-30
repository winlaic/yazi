param(
    [ValidateSet('wrap', 'truncate')]
    [string] $Mode = 'wrap',

    [ValidateRange(1, 255)]
    [int] $MaxLines = 2,

    [switch] $Striped
)

$OriginalLocation = Get-Location
$OriginalEnv = [Environment]::GetEnvironmentVariables('Process')

try {
    $ErrorActionPreference = 'Stop'
    $PSNativeCommandUseErrorActionPreference = $true
    $ErrorView = 'NormalView'
    Set-StrictMode -Version Latest

    $RepoRoot = Split-Path -Parent $PSScriptRoot
    $BinaryName = if ($IsWindows) { 'yazi.exe' } else { 'yazi' }
    $Binary = Join-Path $RepoRoot "target/debug/$BinaryName"
    if (-not (Test-Path -LiteralPath $Binary -PathType Leaf)) {
        throw "Build Yazi first: cargo build -p yazi-fm. Missing binary: $Binary"
    }

    Set-Location -LiteralPath $RepoRoot
    Write-Host "Starting isolated filename display demo: mode=$Mode, max_lines=$MaxLines, striped=$Striped"

    $SessionId = [Guid]::NewGuid().ToString('N')
    $RunRoot = Join-Path $RepoRoot "tmp/yazi-filename-demo/$SessionId"
    $ConfigRoot = Join-Path $RunRoot 'config'
    $FixtureRoot = Join-Path $RunRoot 'files'
    $StateRoot = Join-Path $RunRoot 'state'
    $CacheRoot = Join-Path $RunRoot 'cache'
    foreach ($Directory in @($ConfigRoot, $FixtureRoot, $StateRoot, $CacheRoot)) {
        New-Item -ItemType Directory -Path $Directory -Force | Out-Null
    }

    $Utf8 = [System.Text.UTF8Encoding]::new($false)
    $Config = @"
[mgr]
ratio = [1, 3, 2]
sort_dir_first = false
linemode = "size"
scrolloff = 2
filename_display = "$Mode"
filename_max_lines = $MaxLines
"@
    [System.IO.File]::WriteAllText((Join-Path $ConfigRoot 'yazi.toml'), "$Config`n", $Utf8)
    $Theme = @"
[mgr]
linemode = { fg = "#8a8a8a" }
"@
    if ($Striped) {
        $Theme += "`n" + 'stripe = { bg = "#202020" }'
    }
    [System.IO.File]::WriteAllText((Join-Path $ConfigRoot 'theme.toml'), "$Theme`n", $Utf8)

    for ($Index = 1; $Index -le 80; $Index++) {
        $Suffix = switch ($Index % 4) {
            0 { 'short' }
            1 { 'long_filename_for_wrapping_' * 7 }
            2 { '中文长文件名_' * 8 }
            3 { '组合é👩‍💻_' * 7 }
        }
        $Name = '{0:D3}_{1}.txt' -f $Index, $Suffix
        [System.IO.File]::WriteAllText(
            (Join-Path $FixtureRoot $Name), "Filename display demo`n$Name`n", $Utf8
        )
    }

    $PreviewRoot = Join-Path $FixtureRoot '000_目录预览'
    New-Item -ItemType Directory -Path $PreviewRoot | Out-Null
    for ($Index = 1; $Index -le 25; $Index++) {
        $Name = '{0:D3}_{1}.txt' -f $Index, ('preview_file_name_' * 10)
        [System.IO.File]::WriteAllText((Join-Path $PreviewRoot $Name), "Preview demo`n", $Utf8)
    }

    $Environment = @{
        YAZI_CONFIG_HOME = $ConfigRoot
        XDG_STATE_HOME = $StateRoot
        TMPDIR = $CacheRoot
        TMP = $CacheRoot
        TEMP = $CacheRoot
        YAZI_LOG = 'debug'
    }
    foreach ($Name in $Environment.Keys) {
        [System.Environment]::SetEnvironmentVariable($Name, $Environment[$Name], 'Process')
    }

    Write-Host "Configuration: $ConfigRoot"
    Write-Host "Demo files:    $FixtureRoot"
    Write-Host "State/cache:   $RunRoot"
    Write-Host 'Try clicking continuation rows, scrolling, and dragging the dividers. Press q to exit.'
    $CommandArgs = @($FixtureRoot)
    & $Binary @CommandArgs
    Write-Host "Demo exited. Files and logs are retained at: $RunRoot"
}
finally {
    try {
        $CurrentEnv = [Environment]::GetEnvironmentVariables('Process')
        foreach ($Name in $CurrentEnv.Keys) {
            if (-not $OriginalEnv.Contains($Name)) {
                [Environment]::SetEnvironmentVariable($Name, [NullString]::Value, 'Process')
            }
        }
        foreach ($Name in $OriginalEnv.Keys) {
            [Environment]::SetEnvironmentVariable($Name, $OriginalEnv[$Name], 'Process')
        }
    }
    finally {
        Set-Location -LiteralPath $OriginalLocation.Path -ErrorAction Stop
    }
}
