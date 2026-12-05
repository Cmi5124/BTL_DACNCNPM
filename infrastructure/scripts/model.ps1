$ErrorActionPreference='Stop'
$root=Split-Path (Split-Path $PSScriptRoot -Parent) -Parent
Set-Location -LiteralPath $root
$model=Get-Content -Raw -LiteralPath infrastructure/ai/model.json | ConvertFrom-Json
$path=Join-Path $root "models/$($model.filename)"
if (-not (Test-Path -LiteralPath $path)) {
  & hf download $model.gguf_repository $model.filename --revision $model.revision --local-dir models
  if ($LASTEXITCODE -ne 0) {exit $LASTEXITCODE}
}
$hash=(Get-FileHash -Algorithm SHA256 -LiteralPath $path).Hash.ToLowerInvariant()
if ($hash -ne $model.sha256) {throw 'Model checksum mismatch; do not start inference.'}
Write-Output "Verified $($model.filename), revision $($model.revision), SHA256 $hash"
