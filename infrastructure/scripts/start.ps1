param([switch]$WithAI,[ValidateSet('golden','demo','none')][string]$Seed='demo')
$ErrorActionPreference='Stop'
$root=Split-Path (Split-Path $PSScriptRoot -Parent) -Parent
Set-Location -LiteralPath $root
& "$PSScriptRoot/setup.ps1"
if ($LASTEXITCODE -ne 0) {exit $LASTEXITCODE}
$arguments=@('compose','--env-file','.env')
if ($WithAI) {$arguments+=@('--profile','ai')}
& docker @arguments up -d --build
if ($LASTEXITCODE -ne 0) {exit $LASTEXITCODE}
if ($Seed -ne 'none') {& docker compose --env-file .env exec -T backend /app/ai-ims-backend seed $Seed; if ($LASTEXITCODE -ne 0) {exit $LASTEXITCODE}}
Invoke-RestMethod http://127.0.0.1:8080/ready
