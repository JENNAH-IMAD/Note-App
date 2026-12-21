# Prépare les liens de téléchargement du site (web\public\downloads\manifest.js) :
# version, taille et empreinte SHA-256 de chaque fichier, sous le nom qu'il porte
# dans la version GitHub (NoteAI-<version>-…).
#   windows   dist\NoteAI-<version>-Setup.exe        (scripts\appel.iss)
#   portable  dist\NoteAI-<version>-Windows.zip      (NoteAI.exe sans installation)
#   android   NoteAI.apk                             (scripts\mobile.ps1)
#   ios       dist\NoteAI-<version>-iPhone-non-signe.ipa (workflow « Application iPhone »)
# Un fichier absent garde son bouton « Pas encore publié ».
#
#   .\scripts\site.ps1 -Release              liens vers la version GitHub v<version>
#   .\scripts\site.ps1 -BaseUrl https://…    fichiers hébergés ailleurs
#   .\scripts\site.ps1                       copie les fichiers dans web\public\downloads (essai local)
param([string]$BaseUrl = '', [switch]$Release)
$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot -Parent
$out = Join-Path $root 'web\public\downloads'
$null = New-Item -ItemType Directory -Force $out
# Only the files of this run: no older installer or APK left behind.
Get-ChildItem $out -File | Remove-Item -Force

$version = ((Get-Content (Join-Path $root 'Cargo.toml')) -match '^version\s*=' | Select-Object -First 1) -replace '.*"(.+)".*', '$1'
if ($Release) { $BaseUrl = "https://github.com/JENNAH-IMAD/Note-App/releases/download/v$version" }
$dist = Join-Path $root 'dist'
$files = @(
    @{ key = 'windows';  name = "NoteAI-$version-Setup.exe";            from = Join-Path $dist "NoteAI-$version-Setup.exe" },
    @{ key = 'portable'; name = "NoteAI-$version-Windows.zip";          from = Join-Path $dist "NoteAI-$version-Windows.zip" },
    @{ key = 'android';  name = "NoteAI-$version-Android.apk";          from = Join-Path $root 'NoteAI.apk' },
    @{ key = 'ios';      name = "NoteAI-$version-iPhone-non-signe.ipa"; from = Join-Path $dist "NoteAI-$version-iPhone-non-signe.ipa" }
)

function Quote([string]$s) { "'" + ($s -replace "\\", '\\' -replace "'", "\'") + "'" }
$lines = @()
foreach ($f in $files) {
    if (-not (Test-Path $f.from)) { Write-Output "Absent : $($f.from) (bouton « Pas encore publié »)"; continue }
    $item = Get-Item $f.from
    $hash = (Get-FileHash $item.FullName -Algorithm SHA256).Hash.ToLower()
    $size = [string]::Format([Globalization.CultureInfo]'fr-FR', '{0:N1} Mo', $item.Length / 1MB)
    if ($BaseUrl) {
        $where = "url: $(Quote ($BaseUrl.TrimEnd('/') + '/' + $f.name))"
    } else {
        Copy-Item $item.FullName (Join-Path $out $f.name) -Force
        $where = "file: $(Quote $f.name)"
    }
    $lines += "  $($f.key): { $where, version: $(Quote $version), size: $(Quote $size), sha256: $(Quote $hash) },"
    Write-Output "$($f.key) : $($f.name) · $size · $hash"
}
$js = "// Généré par scripts/site.ps1. Ne pas modifier à la main.`nwindow.APPEL_DOWNLOADS = {`n$($lines -join "`n")`n};`n"
[IO.File]::WriteAllText((Join-Path $out 'manifest.js'), $js, (New-Object Text.UTF8Encoding $false))
"Liens prêts. Construis le site : cd web; npm run build"
