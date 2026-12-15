# Contribuer à Appel Studio

Travaille sur Windows x64 avec Rust stable MSVC, les outils C++ et le SDK Windows. Crée une branche par correction. Conserve les couches décrites dans [l’architecture](ARCHITECTURE.md).

1. Reproduis le problème sur données fictives dans un répertoire temporaire. Ne joins ni réunion personnelle, ni journal contenant du texte transcrit, ni clé de signature.
2. Ajoute un test de régression. Donne une valeur par défaut à chaque champ persistant et vérifie la migration des anciennes données.
3. Exécute `cargo fmt`, puis `.\scripts\verify.ps1`. Examine les PNG produits dans le répertoire indiqué. Vérifie en particulier les petites fenêtres, le thème sombre, le zoom à 150 % et les textes arabes.
4. Si Windows dispose d’une langue OCR, exécute aussi `cargo test --release --locked local_slide -- --ignored`. Ce test dessine une diapositive en mémoire.
5. Décris le changement, ses limites, les tests exécutés et les effets sur les données locales. Pour valider l’installateur, compile `scripts\appel.iss` avec Inno Setup 6 après le build release.

Le test d’une capture réelle se fait séparément, avec accord des participants et un bureau de démonstration. Les moteurs d’IA sont facultatifs pour les tests automatisés.
