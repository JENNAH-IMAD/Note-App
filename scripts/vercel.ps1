# Publie le site (dossier site) sur Vercel, projet noteapp de l'équipe jennah-imads-projects.
# Le site est statique : Vercel ne le recompile pas (voir web\public\vercel.json).
#
#   .\scripts\vercel.ps1            construit le site puis le met en production
#   .\scripts\vercel.ps1 -Preview   construit le site et publie une version d'aperçu
#
# Une seule fois avant : npx vercel login
param([switch]$Preview, [string]$Project = 'noteapp', [string]$Scope = 'jennah-imads-projects')
$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot -Parent
$site = Join-Path $root 'site'

& (Join-Path $PSScriptRoot 'site.ps1')
Push-Location (Join-Path $root 'web')
try {
    if (-not (Test-Path 'node_modules')) { npm install; if ($LASTEXITCODE) { throw 'npm install a échoué' } }
    npm run build
    if ($LASTEXITCODE) { throw 'Construction du site échouée' }
} finally { Pop-Location }

# Vercel refuse les fichiers de plus de 100 Mo : l'APK doit rester en dessous.
Get-ChildItem (Join-Path $site 'downloads') -File -ErrorAction SilentlyContinue | Where-Object { $_.Length -gt 100MB } | ForEach-Object {
    throw "$($_.Name) dépasse 100 Mo : héberge-le ailleurs avec .\scripts\site.ps1 -BaseUrl"
}

# La construction vide le dossier site : le lien au projet est refait à chaque fois.
npx --yes vercel@latest link --yes --project $Project --scope $Scope --cwd $site
if ($LASTEXITCODE) { throw 'Lien au projet Vercel impossible (npx vercel login ?)' }
$deploy = @('--yes', 'vercel@latest', 'deploy', '--yes', '--scope', $Scope, '--cwd', $site)
if (-not $Preview) { $deploy += '--prod' }
npx @deploy
if ($LASTEXITCODE) { throw 'Déploiement Vercel échoué' }
