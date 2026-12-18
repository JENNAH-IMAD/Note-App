param(
    [Parameter(Mandatory)]
    [ValidateSet('moulsot', 'fihria', 'whisperx')]
    [string]$Engine,
    [switch]$Cpu
)

$ErrorActionPreference = 'Stop'
$uv = (Get-Command uv.exe -ErrorAction Stop).Source
$worker = Join-Path $PSScriptRoot 'stt_worker.py'
$homeStt = Join-Path $env:LOCALAPPDATA 'AppelStudio/Moteurs/STT'
$root = Join-Path $homeStt $Engine
$runtime = if ($Engine -eq 'whisperx') { $root } else { Join-Path $homeStt 'qwen' }
$venv = Join-Path $runtime 'venv'
$python = Join-Path $venv 'Scripts/python.exe'

New-Item -Path $root -ItemType Directory -Force | Out-Null
$env:UV_CACHE_DIR = Join-Path $homeStt 'uv-cache'
$env:HF_HOME = Join-Path $root 'hf'
$env:TORCH_HOME = Join-Path $root 'torch'
$env:HF_HUB_DISABLE_IMPLICIT_TOKEN = '1'
$env:PYTHONUTF8 = '1'

if (!(Test-Path -LiteralPath $python)) {
    & $uv venv --python 3.12 $venv
    if ($LASTEXITCODE) { throw "Création de l'environnement Python impossible." }
}
$backend = if ($Cpu -or $Engine -eq 'whisperx') { 'cpu' } else { 'cu128' }
$package = if ($Engine -eq 'whisperx') { 'whisperx==3.8.6' } else { 'qwen-asr==0.0.6' }
& $uv pip install --python $python --torch-backend $backend 'torch==2.8.0' 'torchaudio==2.8.0' $package
if ($LASTEXITCODE) { throw "Installation des dépendances impossible." }
& $python -I -B $worker $Engine $root --prepare
if ($LASTEXITCODE) { throw "Préparation du moteur $Engine impossible." }
Write-Output "$Engine est prêt dans Appel Studio."
