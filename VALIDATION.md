# Validation de PDFnorris

## V1.14 — Maintenance des dépendances · 10 décembre 2026

Windows x64, build 26300. La V1.14 met à jour `serde_json` vers 1.0.157 et `serde`, `serde_core` et `serde_derive` vers 1.0.230.

| Scénario | Version | Environnement | Résultat | Preuve et suite |
| --- | --- | --- | --- | --- |
| RustSec avec refus des paquets retirés | V1.14 | Windows, Cargo.lock de diffusion | Réussi | `cargo audit --json --deny yanked` sort avec le code 0. Zéro vulnérabilité connue et zéro retrait signalé. Six avertissements de maintenance persistent, sur `chrono`, `proc-macro-error`, `ttf-parser`, `zbus_names`, `zvariant` et `zvariant_derive`. |
| Fiche, correction, enregistrement et réouverture d’une copie | V1.14 | Test d’intégration du moteur Windows | Réussi | `tests/teacher_copy.rs` utilise deux chemins avec espaces et accents. La consigne corrigée est lisible dans la copie rouverte et les octets de l’original sont identiques. |
| Parcours enseignant depuis l’Explorateur | V1.13 portable | Bureau Windows | Non testé | La fiche synthétique a été ouverte en passant son chemin à l’exécutable, puis la consigne a été sélectionnée en mode Modifier. Le parcours de bout en bout avec l’Explorateur reste à faire. |
| Impression sur papier | V1.14 | Bureau Windows | Non testé | Une file HP Smart Tank 7000 est présente. Le rendu sur papier n’a pas été vérifié. |
| Lecture NVDA | V1.14 | Bureau Windows | Non testé | Aucune session NVDA disponible. Les tests AccessKit simulés n’établissent pas les annonces vocales. |
| Fidélité Microsoft Word | V1.14 | Bureau Windows | Non testé | Word était déjà ouvert. Le script de vérification a laissé la session intacte. |
| Fidélité LibreOffice Writer | V1.13 | Rendu Writer et PDFium | Réussi pour le devoir et le multipage, échoué pour l’ODT du scan | Résultats et images de comparaison dans la recette V1.13. Une recette indépendante sur les exports V1.14 reste à faire. |
| Gros PDF | Sonde du tag V1.13 | Windows, exécutable de sonde Debug | Réussi dans le périmètre mesuré | Temps d’ouverture et d’analyse de la première page ci-dessous. Le rendu initial, le défilement et la mémoire restent à mesurer séparément. |

### Gros PDF mesurés sur le tag V1.13

Médianes de trois lancements. Les chronos incluent le démarrage du processus de sonde. Les fichiers multipages contiennent du texte simple. Les PDF image contiennent une seule image RVB brute. La limite d’entrée de 256 Mio est une condition d’acceptation.

| Fixture synthétique | Taille réelle | Médiane | Résultat |
| --- | ---: | ---: | --- |
| 100 pages texte | 33 723 octets | 41,5 ms | Ouvert |
| 300 pages texte | 101 323 octets | 77,9 ms | Ouvert |
| 500 pages texte | 168 932 octets | 118,1 ms | Ouvert |
| 1 page avec image brute | 33 546 912 octets | 241,7 ms | Ouvert |
| 1 page avec image brute | 134 210 211 octets | 285,6 ms | Ouvert |
| 1 page avec image brute au-delà de la limite | 269 476 515 octets | 48,3 ms | Refus conforme |

Rapports locaux `test-output/post-v113/open/`, `test-output/post-v113/large-images.json` et `test-output/post-v113/v114-rustsec.json`. Les captures récentes du README proviennent de l’exécutable V1.13 et montrent exclusivement des documents synthétiques.

### Commandes principales

```powershell
cargo update -p serde_json --precise 1.0.157
cargo update -p serde --precise 1.0.230
cargo fmt --all -- --check
cargo clippy --locked --all-targets -j 2 -- -D warnings
cargo test --locked -j 2 -- --test-threads=2
cargo audit --json --deny yanked
python scripts/benchmark_open.py --probe test-output/post-v113/probe-v113.exe --output test-output/post-v113/open
```

## Archives par version

- [V1.13 — recette du 10 décembre 2026, identité de l’exécutable et du MSIX, OCR, exports et RustSec](docs/validation/v1.13.md)
- [V1.00 à V1.04 et notes antérieures sur le plein écran](docs/validation/archives-v100-v104.md)
