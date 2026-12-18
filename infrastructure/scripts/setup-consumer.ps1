#Requires -Version 7.2
# First use on Windows. Reuse the existing projects, never replace their volumes or credentials.
param([switch]$PrepareOnly)
$ErrorActionPreference = 'Stop'
$root = Split-Path (Split-Path $PSScriptRoot -Parent) -Parent
Set-Location -LiteralPath $root

function Invoke-ConsumerDocker {
    & docker @args
    if ($LASTEXITCODE -ne 0) { throw 'Docker failed. Check Docker Desktop and Compose.' }
}

$login = '.secrets/historical/demo_login_password'
foreach ($path in @('.env.test', '.env.historical', '.secrets/test/migration_password', '.secrets/test/runtime_password', $login)) {
    & git check-ignore -q -- $path
    if ($LASTEXITCODE -ne 0) { throw "Expected a Git-ignored local file at $path." }
}
if (-not (Test-Path .env.test) -and (Test-Path .secrets/test)) {
    throw 'Incomplete test configuration. Restore the matching .env.test before continuing.'
}
foreach ($key in @('POSTGRES_DB', 'SECRETS_DIR', 'MIGRATION_DATABASE_URL', 'DATABASE_URL', 'SEED_PASSWORD')) {
    if (Test-Path "Env:$key") { throw "Remove the shell override for $key first." }
}
if (-not $PrepareOnly) {
    foreach ($project in @('ai-ims-test', 'ai-ims-history', 'ai-ims-consumer-47')) {
        $ids = Invoke-ConsumerDocker ps -aq --filter "label=com.docker.compose.project=$project"
        foreach ($id in $ids) {
            $owner = Invoke-ConsumerDocker inspect $id --format '{{index .Config.Labels "com.docker.compose.project.working_dir"}}'
            if ($owner -ne $root) { throw "Project $project belongs to a different checkout. Use its original directory." }
        }
    }
    $volume = Invoke-ConsumerDocker volume ls -q --filter 'name=^ai-ims-test_postgres_data$'
    if ($volume -and (-not (Test-Path .env.test) -or -not (Test-Path $login))) {
        throw 'Test data already exists. Restore the original local settings and demo password.'
    }
}

if (-not (Test-Path .env.test)) { & "$PSScriptRoot/setup.ps1" -Test | Out-Null }
foreach ($file in @('migration_password', 'runtime_password')) {
    if (-not (Test-Path ".secrets/test/$file" -PathType Leaf)) { throw 'Missing local test credentials.' }
}
$testSettings = Get-Content -LiteralPath .env.test
if ($testSettings -cnotcontains 'POSTGRES_DB=ai_ims_test' -or $testSettings -cnotcontains 'SECRETS_DIR=./.secrets/test' -or $testSettings -cnotcontains 'APP_ENV=test') {
    throw 'Expected the isolated ai_ims_test environment.'
}
& "$PSScriptRoot/setup-historical.ps1"
if (-not (Test-Path $login)) {
    $bytes = [Text.Encoding]::ASCII.GetBytes([Convert]::ToHexString([Security.Cryptography.RandomNumberGenerator]::GetBytes(24)))
    $stream = [IO.File]::Open((Join-Path $root $login), [IO.FileMode]::CreateNew)
    try { $stream.Write($bytes) } finally { $stream.Dispose() }
}
if ((Get-Item -LiteralPath $login).Length -eq 0) { throw 'The local demo password is empty.' }

$pg = @('compose', '--env-file', '.env.test', '-p', 'ai-ims-test', '-f', 'compose.yaml', '-f', 'compose.test.yaml')
$ai = @('compose', '--env-file', '.env.historical', '-p', 'ai-ims-history', '-f', 'compose.yaml', '-f', 'compose.historical.yaml', '--profile', 'ai')
Invoke-ConsumerDocker @pg config --quiet
Invoke-ConsumerDocker @ai config --quiet
if ($PrepareOnly) {
    Write-Output 'Local files and Compose configuration checked. No service started.'
    return
}
& "$PSScriptRoot/model.ps1"
if ($LASTEXITCODE -ne 0) { throw 'Model preparation failed.' }
Invoke-ConsumerDocker @pg up -d --no-recreate --wait postgres
Invoke-ConsumerDocker @ai up -d --no-recreate --wait ai
Write-Output 'Ready. Run python infrastructure/scripts/consumer-web.py --build'
