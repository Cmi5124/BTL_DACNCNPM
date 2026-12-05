$ErrorActionPreference='Stop'
$root=Split-Path (Split-Path $PSScriptRoot -Parent) -Parent
Set-Location -LiteralPath $root
& docker compose --env-file .env.historical -p ai-ims-history -f compose.yaml -f compose.historical.yaml up -d --no-deps postgres
if ($LASTEXITCODE -ne 0) {exit $LASTEXITCODE}
Write-Output 'Inspection host port removed; historical data volume retained. Existing inspector grants remain available inside the isolated network.'
