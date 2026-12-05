param([ValidateRange(1024,65535)][int]$ApiPort=18082,[ValidateRange(1024,65535)][int]$InspectionPort=15435)
$ErrorActionPreference='Stop'
$root=Split-Path (Split-Path $PSScriptRoot -Parent) -Parent
Set-Location -LiteralPath $root
$environmentPath=Join-Path $root '.env.historical'
$secretDirectory=Join-Path $root '.secrets/historical'
if (Test-Path -LiteralPath $environmentPath) {
    $configuration=@{}
    foreach ($line in [IO.File]::ReadAllLines($environmentPath)) {
        if ($line -match '^([^#=]+)=(.*)$') {$configuration[$Matches[1]]=$Matches[2]}
    }
    if ($configuration.POSTGRES_DB -ne 'ai_ims_demo_v3' -or $configuration.APP_ENV -ne 'demo' -or $configuration.SECRETS_DIR -ne './.secrets/historical') {throw 'Unexpected historical configuration; no file overwritten.'}
    foreach ($name in @('migration_password','runtime_password','inspector_password')) {
        if (-not (Test-Path -LiteralPath (Join-Path $secretDirectory $name))) {throw 'Existing historical configuration is incomplete; no credential regenerated.'}
    }
    Write-Output 'Existing historical configuration and credentials preserved.'
    exit 0
}
foreach ($path in @('.env.historical','.secrets/historical/migration_password','.secrets/historical/runtime_password','.secrets/historical/inspector_password','.secrets/README_DATABASE.md')) {
    & git check-ignore -q -- $path
    if ($LASTEXITCODE -ne 0) {throw "Local-only path is not ignored: $path"}
    $tracked=& git ls-files -- $path
    if ($tracked) {throw "Local-only path is tracked: $path"}
}
if (Test-Path -LiteralPath $secretDirectory) {throw 'Partial historical credentials already exist; refusing to overwrite.'}
foreach ($port in @($ApiPort,$InspectionPort)) {
    $listener=[Net.Sockets.TcpListener]::new([Net.IPAddress]::Loopback,$port)
    try {$listener.Start()} finally {$listener.Stop()}
}
function New-HistoricalSecret { [Convert]::ToHexString([Security.Cryptography.RandomNumberGenerator]::GetBytes(32)).ToLowerInvariant() }
$migration=New-HistoricalSecret
$runtime=New-HistoricalSecret
$inspector=New-HistoricalSecret
$application=New-HistoricalSecret
New-Item -ItemType Directory -Path $secretDirectory | Out-Null
$sid=[Security.Principal.WindowsIdentity]::GetCurrent().User.Value
& icacls $secretDirectory '/inheritance:r' '/grant:r' "*${sid}:(OI)(CI)F" '/q' | Out-Null
if ($LASTEXITCODE -ne 0) {throw 'Cannot restrict new historical credential directory ACL.'}
foreach ($pair in @(@('migration_password',$migration),@('runtime_password',$runtime),@('inspector_password',$inspector))) {
    [IO.File]::WriteAllText((Join-Path $secretDirectory $pair[0]),$pair[1])
}
$content=@"
APP_ENV=demo
POSTGRES_DB=ai_ims_demo_v3
API_PORT=$ApiPort
INSPECTION_PORT=$InspectionPort
SECRETS_DIR=./.secrets/historical
MIGRATION_DATABASE_URL=postgres://ai_ims_migrator:${migration}@postgres:5432/ai_ims_demo_v3
DATABASE_URL=postgres://ai_ims_runtime:${runtime}@postgres:5432/ai_ims_demo_v3
SEED_PASSWORD=$application
"@
[IO.File]::WriteAllText($environmentPath,$content.Replace("`r`n","`n")+"`n")
& icacls $environmentPath '/inheritance:r' '/grant:r' "*${sid}:(F)" '/q' | Out-Null
if ($LASTEXITCODE -ne 0) {throw 'Cannot restrict historical environment file ACL.'}
Write-Output 'Generated ignored, account-restricted historical configuration; no credential printed.'
