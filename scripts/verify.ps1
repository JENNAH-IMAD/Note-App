$ErrorActionPreference = 'Stop'
# Cargo writes its progress on stderr. Windows PowerShell 5.1 turns that into
# errors (and stops, under "Stop") as soon as the output is redirected, so each
# tool is judged on its exit code only.
function Invoke-Tool([string]$failure, [scriptblock]$command) {
    $ErrorActionPreference = 'Continue'
    & $command 2>&1 | ForEach-Object { "$_" }
    if ($LASTEXITCODE) { throw $failure }
}
Push-Location (Split-Path -Parent $PSScriptRoot)
try {
    Invoke-Tool 'Format Rust invalide' { cargo fmt --check }
    Invoke-Tool 'Clippy a signale une erreur' { cargo clippy --locked --all-targets -- -D warnings }
    Invoke-Tool 'Echec des tests' { cargo test --release --locked }
    Invoke-Tool 'Echec de compilation' { cargo build --release --locked }
    $preview = Join-Path 'target' ("review-" + [guid]::NewGuid().ToString('N'))
    $process = Start-Process 'target/release/AppelStudio.exe' -ArgumentList '--preview', $preview -WindowStyle Hidden -Wait -PassThru
    if ($process.ExitCode) { throw 'Echec du rendu' }
    foreach ($image in 'Reunion-sources-1307','Reunion-sources-930','Gestion-notes','Mix-Maroc','Notes-actions','Barre-direct','Barre-commandes','Barre-pause','Lot-corbeille','Lot-taches','Lot-notes','Lot-reunions','Alerte-sombre','Corbeille-930','Corbeille-1300','Reunion-traitement','Fiche-media','Historique-captures','Lecteur-audio','Lecteur-video-1310','Lecteur-video-930','Accueil-vide','Vide','Sequences','Horaire-930','Mini-dark','Menu-sombre','Mini-actif','Capture-direct','Reunion-direct','Mini-pause','Confirmation-capture-sombre','Confirmation-capture-clair','Confirmation-alerte-sombre','Captures','Chronologie','Validation','Bureau-1315','Bureau-930','Bureau-1536','Bureau-clair','Accueil-930','Page-930','Page-sombre','Table-sombre','Page-reunion','Page-150','Recherche-1260','Sombre','Kanban','Fiche-930','Calendrier-930','Priorites-1260','Notes-930','Capture-930','Reunions-1260','Brief-ary','Mini-true','Dialogue-clair','Dialogue-sombre','Transition') {
        if (!(Test-Path -LiteralPath "$preview/$image.png")) { throw "Rendu absent $image" }
    }
    Write-Output "Rendus de demonstration dans $preview"
} finally {
    Pop-Location
}
