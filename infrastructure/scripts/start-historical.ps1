param([switch]$WithAI)
$ErrorActionPreference='Stop'
$root=Split-Path (Split-Path $PSScriptRoot -Parent) -Parent
Set-Location -LiteralPath $root
& "$PSScriptRoot/setup-historical.ps1"
if ($LASTEXITCODE -ne 0) {exit $LASTEXITCODE}
$arguments=@('compose','--env-file','.env.historical','-p','ai-ims-history','-f','compose.yaml','-f','compose.historical.yaml')
if ($WithAI) {$arguments+=@('--profile','ai')}
& docker @arguments up -d --build
if ($LASTEXITCODE -ne 0) {exit $LASTEXITCODE}
Write-Output 'Historical stack started in its own namespace. Seed and independent validation must finish before desktop cutover.'
