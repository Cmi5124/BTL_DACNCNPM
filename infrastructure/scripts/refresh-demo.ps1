$ErrorActionPreference='Stop'
$root=Split-Path (Split-Path $PSScriptRoot -Parent) -Parent
Set-Location -LiteralPath $root
$lines=Get-Content -LiteralPath .env
$configuration=@{}
foreach ($line in $lines) {if ($line -match '^([^#=]+)=(.*)$') {$configuration[$Matches[1]]=$Matches[2]}}
if ($configuration.APP_ENV -ne 'demo' -or $configuration.POSTGRES_DB -notin @('ai_ims','ai_ims_demo_v2')) {throw 'Expected the existing local demo configuration.'}
$target='ai_ims_demo_v2'
$exists=& docker exec ai-ims-postgres-1 psql -U ai_ims_migrator -d postgres -At -v ON_ERROR_STOP=1 -c "SELECT count(*) FROM pg_database WHERE datname='$target'"
if ($LASTEXITCODE -ne 0) {throw 'Cannot inspect local demo PostgreSQL.'}
if ($exists -eq '0') {
  & docker exec ai-ims-postgres-1 createdb -U ai_ims_migrator -O ai_ims_migrator $target
  if ($LASTEXITCODE -ne 0) {throw 'Cannot create the replacement demo database.'}
}
$keys=@('DATABASE_URL','MIGRATION_DATABASE_URL','POSTGRES_DB')
$previous=@{}
foreach ($key in $keys) {$previous[$key]=[Environment]::GetEnvironmentVariable($key,'Process')}
try {
  $env:DATABASE_URL=$configuration.DATABASE_URL -replace '/ai_ims(?:_demo_v2)?$',"/$target"
  $env:MIGRATION_DATABASE_URL=$configuration.MIGRATION_DATABASE_URL -replace '/ai_ims(?:_demo_v2)?$',"/$target"
  $env:POSTGRES_DB=$target
  if (-not $env:DATABASE_URL.EndsWith("/$target") -or -not $env:MIGRATION_DATABASE_URL.EndsWith("/$target")) {throw 'Unexpected database URL; no configuration changed.'}
  & docker compose --env-file .env run --rm --no-deps migrate
  if ($LASTEXITCODE -ne 0) {throw 'Migration failed; original database retained.'}
  & docker compose --env-file .env run --rm --no-deps backend seed demo
  if ($LASTEXITCODE -ne 0) {throw 'Seed failed; original database retained.'}
  $counts=& docker exec ai-ims-postgres-1 psql -U ai_ims_migrator -d $target -At -v ON_ERROR_STOP=1 -c 'SELECT (SELECT count(*) FROM products)||'':''||(SELECT count(*) FROM stock_transactions)||'':''||(SELECT count(*) FROM stock_transaction_items)'
  if ($LASTEXITCODE -ne 0 -or $counts -ne '500:5000:25000') {throw 'Replacement demo validation failed; original configuration retained.'}
  $updated=foreach ($line in $lines) {
    if ($line -match '^(DATABASE_URL|MIGRATION_DATABASE_URL|POSTGRES_DB)=') {"$($Matches[1])=$([Environment]::GetEnvironmentVariable($Matches[1],'Process'))"} else {$line}
  }
  [IO.File]::WriteAllLines((Join-Path $root '.env'),[string[]]$updated)
  & docker compose --env-file .env up -d backend
  if ($LASTEXITCODE -ne 0) {throw 'Demo seeded but service restart failed; inspect local Docker status.'}
  Write-Output 'Demo refreshed: 500 products, 5000 documents, 25000 lines. Original ai_ims database retained for rollback.'
} finally {
  foreach ($key in $keys) {[Environment]::SetEnvironmentVariable($key,$previous[$key],'Process')}
}
