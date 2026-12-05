param([switch]$Reset)
$ErrorActionPreference='Stop'
if (-not $Reset) {throw 'Explicit -Reset is required for the isolated ai-ims-test environment.'}
$root=Split-Path (Split-Path $PSScriptRoot -Parent) -Parent
Set-Location -LiteralPath $root
$configuration=Get-Content -LiteralPath .env.test
if ('POSTGRES_DB=ai_ims_test' -notin $configuration -or 'APP_ENV=test' -notin $configuration) {throw 'Refuse to reset a non-test configuration.'}
$volume='ai-ims-test_postgres_data'
$exists=& docker volume ls --filter "name=^${volume}$" --format '{{.Name}}'
if ($exists) {
  $project=& docker volume inspect $volume --format '{{index .Labels "com.docker.compose.project"}}'
  if ($project -ne 'ai-ims-test' -or $exists -ne $volume) {throw 'Test volume ownership mismatch.'}
}
$arguments=@('compose','--env-file','.env.test','-p','ai-ims-test','-f','compose.yaml','-f','compose.test.yaml','--profile','ai')
& docker @arguments down --volumes
if ($LASTEXITCODE -ne 0) {exit $LASTEXITCODE}
& docker @arguments up -d
if ($LASTEXITCODE -ne 0) {exit $LASTEXITCODE}
& docker @arguments exec -T backend /app/ai-ims-backend seed golden
exit $LASTEXITCODE
