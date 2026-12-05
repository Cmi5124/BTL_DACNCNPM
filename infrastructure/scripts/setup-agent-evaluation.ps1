$ErrorActionPreference='Stop'
$root=Split-Path (Split-Path $PSScriptRoot -Parent) -Parent
Set-Location -LiteralPath $root
$path=Join-Path $root '.env.agent-test'
$directory=Join-Path $root '.secrets/agent-test'
if (Test-Path -LiteralPath $path) {
    $config=@{}
    foreach ($line in [IO.File]::ReadAllLines($path)) {if ($line -match '^([^#=]+)=(.*)$') {$config[$Matches[1]]=$Matches[2]}}
    if ($config.APP_ENV -ne 'test' -or $config.POSTGRES_DB -ne 'ai_ims_test' -or $config.API_PORT -ne '18084' -or $config.SECRETS_DIR -ne './.secrets/agent-test') {throw 'Unexpected evaluation configuration; preserved without modification.'}
    foreach ($name in @('migration_password','runtime_password')) {if (-not (Test-Path -LiteralPath (Join-Path $directory $name))) {throw 'Incomplete evaluation credentials; no overwrite.'}}
    Write-Output 'Existing isolated evaluation credentials preserved.'
    exit 0
}
foreach ($relative in @('.env.agent-test','.secrets/agent-test/migration_password','.secrets/agent-test/runtime_password')) {
    & git check-ignore -q -- $relative
    if ($LASTEXITCODE -ne 0) {throw "Evaluation secret path is not ignored: $relative"}
    if (& git ls-files -- $relative) {throw "Evaluation secret path is tracked: $relative"}
}
if (Test-Path -LiteralPath $directory) {throw 'Partial credential directory exists; inspect rather than overwrite.'}
$listener=[Net.Sockets.TcpListener]::new([Net.IPAddress]::Loopback,18084)
try {$listener.Start()} finally {$listener.Stop()}
function New-EvaluationSecret {[Convert]::ToHexString([Security.Cryptography.RandomNumberGenerator]::GetBytes(32)).ToLowerInvariant()}
$migration=New-EvaluationSecret
$runtime=New-EvaluationSecret
$seed=New-EvaluationSecret
$sid=[Security.Principal.WindowsIdentity]::GetCurrent().User.Value
New-Item -ItemType Directory -Path $directory | Out-Null
& icacls $directory '/inheritance:r' '/grant:r' "*${sid}:(OI)(CI)F" '/q' | Out-Null
if ($LASTEXITCODE -ne 0) {throw 'Cannot restrict test credential ACL.'}
[IO.File]::WriteAllText((Join-Path $directory 'migration_password'),$migration)
[IO.File]::WriteAllText((Join-Path $directory 'runtime_password'),$runtime)
$content=@"
APP_ENV=test
POSTGRES_DB=ai_ims_test
API_PORT=18084
SECRETS_DIR=./.secrets/agent-test
MIGRATION_DATABASE_URL=postgres://ai_ims_migrator:${migration}@postgres:5432/ai_ims_test
DATABASE_URL=postgres://ai_ims_runtime:${runtime}@postgres:5432/ai_ims_test
SEED_PASSWORD=$seed
"@
New-Item -ItemType File -Path $path | Out-Null
& icacls $path '/inheritance:r' '/grant:r' "*${sid}:(F)" '/q' | Out-Null
if ($LASTEXITCODE -ne 0) {throw 'Cannot restrict test environment ACL.'}
[IO.File]::WriteAllText($path,$content.Replace("`r`n","`n")+"`n")
Write-Output 'Generated ignored evaluation configuration; API loopback 18084, separate project/volume, no credential printed.'
