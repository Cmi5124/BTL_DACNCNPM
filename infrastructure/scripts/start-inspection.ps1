$ErrorActionPreference='Stop'
$root=Split-Path (Split-Path $PSScriptRoot -Parent) -Parent
Set-Location -LiteralPath $root
& python "$PSScriptRoot/configure-inspection.py"
if ($LASTEXITCODE -ne 0) {exit $LASTEXITCODE}
& docker compose --env-file .env.historical -p ai-ims-history -f compose.yaml -f compose.historical.yaml -f compose.inspection.yaml up -d --no-deps postgres
if ($LASTEXITCODE -ne 0) {exit $LASTEXITCODE}
Write-Output 'Read-only inspection enabled on loopback. Open .secrets/README_DATABASE.md privately for credentials.'
