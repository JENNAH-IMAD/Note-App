$ErrorActionPreference = 'Stop'
Push-Location (Split-Path -Parent $PSScriptRoot)
try {
    cargo fmt --check
    if ($LASTEXITCODE) { throw 'Format Rust invalide' }
    cargo clippy --locked --all-targets -- -D warnings
    if ($LASTEXITCODE) { throw 'Clippy a signale une erreur' }
    cargo test --release --locked
    if ($LASTEXITCODE) { throw 'Echec des tests' }
    cargo build --release --locked
    if ($LASTEXITCODE) { throw 'Echec de compilation' }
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
