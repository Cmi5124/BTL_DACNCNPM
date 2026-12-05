param([switch]$Seed)
$ErrorActionPreference='Stop'
$root=Split-Path (Split-Path $PSScriptRoot -Parent) -Parent
Set-Location -LiteralPath $root
& "$PSScriptRoot/setup-agent-evaluation.ps1"
if ($LASTEXITCODE -ne 0) {exit $LASTEXITCODE}
& python "$PSScriptRoot/check-evaluation-networks.py"
if ($LASTEXITCODE -ne 0) {exit $LASTEXITCODE}
$arguments=@('compose','--env-file','.env.agent-test','-p','ai-ims-agent-test','-f','compose.yaml','-f','compose.agent-test.yaml')
& docker @arguments up -d --build
if ($LASTEXITCODE -ne 0) {exit $LASTEXITCODE}
if ($Seed) {& docker @arguments exec -T backend /app/ai-ims-backend seed golden; if ($LASTEXITCODE -ne 0) {exit $LASTEXITCODE}}
Write-Output 'Isolated Agent evaluation stack ready; original test/demo/performance volumes retained.'
