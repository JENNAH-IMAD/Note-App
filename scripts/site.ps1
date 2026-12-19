# Prépare le site (dossier site) avec les fichiers à télécharger :
# l'installeur Windows (dist\NoteAI-*-Setup.exe, sinon AppelStudio.exe)
# et l'application Android (NoteAI.apk, voir scripts\mobile.ps1).
# Écrit site\downloads\manifest.js : version, taille et empreinte SHA-256.
#
#   .\scripts\site.ps1                      copie les fichiers dans site\downloads
#   .\scripts\site.ps1 -BaseUrl https://…   fichiers hébergés ailleurs (ex. une page de versions)
#   .\scripts\site.ps1 -Source https://…    ajoute le lien « Code source » au pied de page
param([string]$BaseUrl = '', [string]$Source = '')
$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot -Parent
$out = Join-Path $root 'web\public\downloads'
$null = New-Item -ItemType Directory -Force $out
# Only the files of this run: no older installer or APK left behind.
Get-ChildItem $out -File | Remove-Item -Force

$version = ((Get-Content (Join-Path $root 'Cargo.toml')) -match '^version\s*=' | Select-Object -First 1) -replace '.*"(.+)".*', '$1'
$setup = Get-ChildItem (Join-Path $root 'dist') -Filter 'NoteAI-*-Setup.exe' -ErrorAction SilentlyContinue |
    Sort-Object LastWriteTime -Descending | Select-Object -First 1
$files = @(
    @{ key = 'windows'; name = $(if ($setup) { 'NoteAI-Setup.exe' } else { 'NoteAI.exe' })
       from = $(if ($setup) { $setup.FullName } else { Join-Path $root 'AppelStudio.exe' }) },
    @{ key = 'android'; name = 'NoteAI.apk'; from = Join-Path $root 'NoteAI.apk' }
)

function Quote([string]$s) { "'" + ($s -replace "\\", '\\' -replace "'", "\'") + "'" }
$lines = @()
foreach ($f in $files) {
    if (-not (Test-Path $f.from)) { Write-Output "Absent : $($f.from) (bouton « Bientôt disponible »)"; continue }
    $item = Get-Item $f.from
    $hash = (Get-FileHash $item.FullName -Algorithm SHA256).Hash.ToLower()
    $size = '{0:N1} Mo' -f ($item.Length / 1MB)
    if ($BaseUrl) {
        $where = "url: $(Quote ($BaseUrl.TrimEnd('/') + '/' + $f.name))"
    } else {
        Copy-Item $item.FullName (Join-Path $out $f.name) -Force
        $where = "file: $(Quote $f.name)"
    }
    $lines += "  $($f.key): { $where, version: $(Quote $version), size: $(Quote $size), sha256: $(Quote $hash) },"
    Write-Output "$($f.key) : $($f.name) · $size · $hash"
}
if ($Source) { $lines += "  source: $(Quote $Source)," }
$js = "// Généré par scripts/site.ps1. Ne pas modifier à la main.`nwindow.APPEL_DOWNLOADS = {`n$($lines -join "`n")`n};`n"
[IO.File]::WriteAllText((Join-Path $out 'manifest.js'), $js, (New-Object Text.UTF8Encoding $false))
"Téléchargements prêts pour le site. Construis-le : cd web; npm install; npm run build (résultat dans site)"
