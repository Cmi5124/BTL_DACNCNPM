param([switch]$WithAI,[switch]$RetainedRuntime)
$ErrorActionPreference='Stop'
$root=Split-Path (Split-Path $PSScriptRoot -Parent) -Parent
Set-Location -LiteralPath $root
$sourceText=Get-Content -LiteralPath "$root/services/backend/Cargo.toml" -Raw
$sourceVersion=[regex]::Match($sourceText,'(?m)^version\s*=\s*"([0-9.]+)"').Groups[1].Value
$historicalText=Get-Content -LiteralPath "$root/compose.historical.yaml" -Raw
$historicalVersions=@([regex]::Matches($historicalText,'image:\s*ai-ims-backend:([0-9.]+)') | ForEach-Object {$_.Groups[1].Value} | Select-Object -Unique)
if (-not $sourceVersion -or $historicalVersions.Count -ne 1) {throw 'Cannot verify source/runtime version; no services changed.'}
if ($RetainedRuntime) {
    # Start the already verified containers with their existing images/config/ports.
    # Never run setup, build, migrate or seed from the newer candidate worktree.
    $names=@('ai-ims-history-postgres-1','ai-ims-history-backend-1')
    if ($WithAI) {$names+=@('ai-ims-history-ai-1')}
    foreach ($name in $names) {
        $project=& docker inspect $name --format '{{index .Config.Labels "com.docker.compose.project"}}'
        if ($LASTEXITCODE -ne 0 -or $project.Trim() -ne 'ai-ims-history') {throw 'Retained historical container is missing or has unexpected ownership.'}
    }
    $backendImage=& docker inspect ai-ims-history-backend-1 --format '{{.Config.Image}}'
    if ($backendImage.Trim() -ne "ai-ims-backend:$($historicalVersions[0])") {throw 'Retained backend image does not match the pinned historical version.'}
    foreach ($name in $names) {& docker start $name; if ($LASTEXITCODE -ne 0) {exit $LASTEXITCODE}}
    Write-Output 'Started retained historical containers only. No build, migration, seed or configuration replacement.'
    exit 0
}
if ($sourceVersion -ne $historicalVersions[0]) {
    throw "Source $sourceVersion differs from retained historical $($historicalVersions[0]); refusing rebuild/migration. Use -RetainedRuntime for the existing app, or tests/location_candidate.py for the isolated candidate."
}
& "$PSScriptRoot/setup-historical.ps1"
if ($LASTEXITCODE -ne 0) {exit $LASTEXITCODE}
$arguments=@('compose','--env-file','.env.historical','-p','ai-ims-history','-f','compose.yaml','-f','compose.historical.yaml')
if ($WithAI) {$arguments+=@('--profile','ai')}
& docker @arguments up -d --build
if ($LASTEXITCODE -ne 0) {exit $LASTEXITCODE}
Write-Output 'Historical stack started in its own namespace. Seed and independent validation must finish before desktop cutover.'
