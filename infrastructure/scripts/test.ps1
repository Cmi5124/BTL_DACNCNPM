param([switch]$E2E)
$ErrorActionPreference='Stop'
$root=Split-Path (Split-Path $PSScriptRoot -Parent) -Parent
Set-Location -LiteralPath $root
$env:PATH="$env:USERPROFILE\.cargo\bin;"+$env:PATH
Get-Content -LiteralPath .env.test | ForEach-Object {
  if ($_ -match '^SEED_PASSWORD=(.*)$') {$env:SEED_PASSWORD=$Matches[1]}
  if ($_ -match '^MIGRATION_DATABASE_URL=(.*)$') {$env:DATABASE_URL=$Matches[1].Replace('@postgres:5432/','@127.0.0.1:15432/')}
}
& cargo test --locked --manifest-path services/backend/Cargo.toml --jobs 2 -- --test-threads=2
if ($LASTEXITCODE -ne 0) {exit $LASTEXITCODE}
& cargo clippy --locked --manifest-path services/backend/Cargo.toml --all-targets --jobs 2 -- -D warnings
if ($LASTEXITCODE -ne 0) {exit $LASTEXITCODE}
& npm test --prefix apps/desktop
if ($LASTEXITCODE -ne 0) {exit $LASTEXITCODE}
& npm run build --prefix apps/desktop
if ($LASTEXITCODE -ne 0) {exit $LASTEXITCODE}
if ($E2E) {& npm run e2e --prefix apps/desktop; exit $LASTEXITCODE}
