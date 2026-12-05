param([switch]$Test)
$ErrorActionPreference = 'Stop'
$root = Split-Path (Split-Path $PSScriptRoot -Parent) -Parent
$file = Join-Path $root $(if ($Test) {'.env.test'} else {'.env'})
if (Test-Path -LiteralPath $file) { Write-Output 'Configuration already exists; preserved.'; exit 0 }
$directory = Join-Path $root $(if ($Test) {'.secrets/test'} else {'.secrets'})
New-Item -ItemType Directory -Force -Path $directory | Out-Null
function New-Secret { [Convert]::ToHexString([System.Security.Cryptography.RandomNumberGenerator]::GetBytes(24)).ToLowerInvariant() }
$migration = New-Secret
$runtime = New-Secret
$seed = New-Secret
[IO.File]::WriteAllText((Join-Path $directory 'migration_password'), $migration)
[IO.File]::WriteAllText((Join-Path $directory 'runtime_password'), $runtime)
$database = if ($Test) {'ai_ims_test'} else {'ai_ims'}
$port = if ($Test) {'18080'} else {'8080'}
$mode = if ($Test) {'test'} else {'demo'}
$secretPath = if ($Test) {'./.secrets/test'} else {'./.secrets'}
$content = @"
APP_ENV=$mode
POSTGRES_DB=$database
API_PORT=$port
SECRETS_DIR=$secretPath
MIGRATION_DATABASE_URL=postgres://ai_ims_migrator:${migration}@postgres:5432/$database
DATABASE_URL=postgres://ai_ims_runtime:${runtime}@postgres:5432/$database
SEED_PASSWORD=$seed
"@
[IO.File]::WriteAllText($file, $content.Replace("`r`n","`n"))
Write-Output "Generated ignored configuration for $mode. Demo account password is in SEED_PASSWORD; do not publish it."
