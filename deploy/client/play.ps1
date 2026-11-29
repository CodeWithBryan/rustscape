<#
.SYNOPSIS
Starts the rs09 client against a world server, downloading the game cache
from that server first if this folder has none.

.DESCRIPTION
The server address is, in order: -Server HOST:PORT, the RS09_SERVER
environment variable, the first line of server.txt next to this script, and
the development world 130.12.140.15:43594. The cache lives in .\cache.

On the first run (no cache yet) the client downloads the whole cache before
its title screen (--update-whole-cache). Every run asks the server to check
the cache and repair or update what differs (--update-cache), so an
interrupted first download is finished by the next run. Audio starts muted
(--mute); remove that switch below to keep the saved volumes.
#>
param([string]$Server)
$ErrorActionPreference = 'Stop'
Set-Location $PSScriptRoot

if (-not $Server) { $Server = $env:RS09_SERVER }
$serverFile = Join-Path $PSScriptRoot 'server.txt'
if (-not $Server -and (Test-Path $serverFile)) {
    $Server = (Get-Content $serverFile -TotalCount 1).Trim()
}
if (-not $Server) { $Server = '130.12.140.15:43594' }

$cache = Join-Path $PSScriptRoot 'cache'
$arguments = @('--connect', $Server, '--cache', $cache, '--update-cache', '--mute')
if (-not (Test-Path (Join-Path $cache 'main_file_cache.dat2'))) {
    New-Item -ItemType Directory -Force $cache | Out-Null
    Write-Host "First run: downloading the game cache from $Server into $cache"
    $arguments += '--update-whole-cache'
}
Write-Host "Connecting to $Server"
& (Join-Path $PSScriptRoot 'rs09-client.exe') @arguments
exit $LASTEXITCODE
