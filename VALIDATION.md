# Validation de PDFnorris

## Recomposition et débordements · 13 décembre 2026 · essai local

Sur la même cohorte de 469 fichiers Windows x64, nouvelle exécution du scénario d’insertion uniquement, paramètres et seuils identiques. Les 469 empreintes d’entrée sont inchangées.

| Contrôle | Ajustement précédent | Recomposition |
| --- | ---: | ---: |
| Hors scénario | 89 | 89 |
| Refus | 80 | 77 |
| Annulation, rétablissement et réouverture réussis | 300 | 303 |
| Mots conformes | 298 | 301 |
| Réussites strictes | 122 | 152 |
| Écarts hors cadre ou de structure | 176 | 149 |
| Texte différent hors blancs | 1 | 1 |
| Erreur du lecteur indépendant | 1 | 1 |
| Pages éditées avec nombre de lignes inchangé selon MuPDF | 163 | 180 |

Les 122 réussites sont conservées. 27 écarts et trois refus passent désormais le contrôle strict. Les 77 refus se répartissent entre polices indisponibles (65), chevauchements (9) et autres motifs (3). Un écart de séparation des mots est inclus dans les 149 écarts. Sur les 254 pages avec voisins mesurables, MuPDF retrouve les caractères voisins d’origine. Ce résultat ne garantit pas la conformité visuelle de tout le bloc.

Formatage et Clippy réussis, 342 tests Rust réussis, un ignoré. Le premier test du PNG a échoué au chargement initial. Après chargement synchrone et mise en cache, la suite complète passe. Les neuf images ICO intégrées à l’exécutable local sont vérifiées par `scripts/verify_executable_icon.py`. Aucune publication.

## Après V1.19 · essais locaux du 13 décembre 2026

Même cohorte et mêmes critères que la campagne d’insertion V1.19 ci-dessous, sans agrandir le masque de comparaison. Seul le scénario d’insertion a été relancé sur les 469 PDF. Toutes les empreintes des sources sont restées identiques.

| Insertion | V1.19 | Avec ajustement |
| --- | ---: | ---: |
| Hors scénario | 89 | 89 |
| Refus | 82 | 80 |
| Annulation, rétablissement et réouverture réussis | 298 | 300 |
| Mots conformes | 296 | 298 |
| Contrôle strict réussi | 60 | 122 |
| Écart détecté hors cadre ou de structure | 236 | 176 |
| Texte différent hors blancs | 1 | 1 |
| Erreur du lecteur indépendant | 1 | 1 |
| Nombre de lignes inchangé sur la page selon MuPDF | 137 | 163 |

Les 60 succès initiaux restent validés. 60 écarts et deux refus deviennent des succès. Les 80 refus comprennent 65 polices indisponibles, 12 risques de chevauchement et trois autres causes. Les 176 écarts restants incluent un écart de séparation des mots. Les caractères voisins restent mesurables et préservés sur 251 copies, avec 49 autres sans voisin à contrôler. Ce protocole ne valide pas toute la typographie dans la zone modifiée.

Windows x64, sonde release, formatage et Clippy réussis, 339 tests Rust réussis, un ignoré. Deux nouveaux tests couvrent les ajouts courts sur ligne simple et paragraphe, la largeur des ajouts longs et le respect de l’échelle explicite. Aucun changement de la version déjà distribuée.

## V1.19 — Espacement et édition de texte · 13 décembre 2026

Windows x64, application 1.0.19. Deux passages sur la même cohorte privée de 469 PDF, vérifiée localement par empreintes SHA-256. Chaque passage cherche un bloc visible d’au moins trois mots et d’au plus 2 048 octets dans les trois premières pages. La correction remplace une lettre comme en V1.17. L’insertion répète après la première espace un mot de deux à six lettres déjà présent dans le bloc. Les sélections de blocs peuvent donc différer. Le banc exerce le moteur natif sans le remplacement de polices Windows de l’interface.

| Contrôle | Correction | Insertion |
| --- | ---: | ---: |
| Hors scénario | 86 | 89 |
| Refus sans modification | 4 | 82 |
| Copies enregistrées et rouvertes | 379 | 298 |
| Mots attendus après réouverture | 378 | 296 |
| Contrôle historique strict réussi | 375 | 60 |
| Différence inattendue | 1 | 236 |
| Texte différent hors blancs, catégorie distincte | 0 | 1 |
| Erreur du contrôle indépendant | 3 | 1 |
| Médiane / P95 en secondes | 0,532 / 2,297 | 0,422 / 1,922 |

Les contrôles de rendu PDFium et de structure pypdf reprennent le protocole V1.17 ci-dessous. Le contrôle historique du texte ignore les blancs. Le contrôle supplémentaire des mots tolère des changements de nombre de blancs ou de sauts de ligne entre deux mots, mais signale deux mots fusionnés. Une copie rouverte ne garantit donc pas à elle seule une modification fidèle.

Les quatre refus de correction concernent une police indisponible. Pour les insertions, 65 refus concernent les polices, 14 un chevauchement et 3 d’autres causes. Une correction classée en erreur de contrôle présente aussi un écart de texte. Une insertion classée en différence inattendue conserve les lettres mais échoue au contrôle des mots. Les durées incluent la concurrence du banc.

**Limites de la comparaison.** L’ajout d’un mot peut étendre la ligne au-delà du rectangle initial ou créer une nouvelle ligne. Tout dépassement du seuil hors cadre reste signalé. Pour distinguer ce phénomène du déplacement des voisins, PyMuPDF vérifie aussi que chaque caractère non blanc initialement hors cadre sur la page éditée est retrouvé avec sa police, ses attributs, sa couleur, sa taille au centième de point et son origine à 0,05 point près sur chaque axe. Chaque occurrence ne compte qu’une fois. Ce contrôle complémentaire ne garantit ni l’absence de superposition, ni la préservation des dessins.

Sur les copies où des caractères voisins étaient mesurables, tous ont été retrouvés dans 321 corrections sur 321 et 249 insertions sur 249. Les 58 autres corrections et 49 autres insertions n’avaient aucun voisin mesurable. Dans le cadre initial, le nombre de lignes reste identique pour seulement 137 insertions sur 298. Ces mesures ne reclassent aucun écart en réussite.

**Tests automatisés.** Formatage, Clippy, 337 tests Rust réussis, aucun échec, un diagnostic DOCX privé ignoré. Onze tests de texte fragmenté couvrent notamment les espaces de largeur nulle, les ajouts sur une ligne courte d’un paragraphe, les fins de ligne et les chevauchements. RustSec signale zéro vulnérabilité connue et six avertissements de maintenance. L’installateur a été testé en dossier isolé et le ZIP vérifié par comparaison des fichiers extraits.

**Reproduction.** Reprendre les commandes V1.17 avec la même cohorte et des sorties distinctes pour `--phase text` et `--phase insert`, puis passer les deux dossiers à `scripts/check_text_layout.py --sources $corpus --results $corrections $insertions`. Seuls les comptes agrégés sont publics.

## V1.18 — Sélection des traits · 13 décembre 2026

Windows x64, application 1.0.18. Le test egui `selected_diagonal_follows_the_segment_without_a_box` inspecte les formes dessinées. Il vérifie que le segment orange joint les extrémités et qu’aucun contour quadrilatéral fermé ne l’accompagne.

| Scénario | Résultat |
| --- | --- |
| Diagonales synthétiques dans les deux sens | Réussi |
| Première page d’un PDF privé chargé en mémoire | 12 diagonales vérifiées. Le fichier reste en dehors du dépôt. |
| Déplacement d’une extrémité et annulation, rotation d’image | Réussi |
| Formatage, Clippy et tests Rust | 333 réussites, 0 échec, 1 diagnostic DOCX privé ignoré |
| RustSec avec refus des paquets retirés | 0 vulnérabilité connue signalée, 6 avertissements de maintenance |

Pour répéter le contrôle, exécuter `cargo test --locked --bin pdfnorris selected_diagonal -- --nocapture`. La variable facultative `PDFNORRIS_LINE_FIXTURE` permet de fournir un PDF local comportant au moins deux diagonales sur sa première page. Il s’agit d’un test de rendu automatisé de l’interface. La campagne de 469 PDF ci-dessous concerne uniquement la V1.17.

## V1.17 — Édition de texte · 13 décembre 2026

Windows x64, Rust 1.99.1, application 1.0.17. Deux passages sur la même cohorte privée de 469 fichiers identifiés localement par SHA-256. La référence est le candidat local V1.17 avant la correction des opérateurs de texte. Elle inclut déjà les changements de regroupement et de saisie. Aucune mesure n’est attribuée rétroactivement à la V1.16.

### Une correction par document

Dans les trois premières pages, la sonde choisit un bloc visible d’au moins trois mots et d’au plus 2 048 octets, puis remplace une lettre par une autre déjà présente. Elle passe par `Editor::rewrite` sans la recherche de polices Windows de l’interface. Elle compare les octets après annulation et rétablissement, enregistre une copie puis la rouvre. Les refus et les documents sans échantillon adapté restent comptés à part.

| Résultat sur les mêmes 469 fichiers | Avant | V1.17 |
| --- | ---: | ---: |
| Hors scénario | 86 | 86 |
| Édition refusée | 9 | 4 |
| Copies modifiées et rouvertes | 374 | 379 |
| Contrôles de texte, de structure et de rendu réussis | 351 | 375 |
| Écart hors bloc ou de structure | 18 | 1 |
| Écart de texte seul | 2 | 0 |
| Analyse indépendante impossible | 3 | 3 |

Les 351 réussites initiales sont conservées. Les 24 gains viennent de 17 écarts hors bloc, deux écarts de texte et cinq refus résolus. Sur les 379 éditions acceptées, l’annulation et le rétablissement restituent exactement les octets attendus. Les 469 originaux ont conservé leur empreinte.

- Le dernier écart concerne 4 pixels au-delà du seuil sur 4 296 888 hors zone. Aucun déplacement de caractère hors zone ni écart de structure n’a été relevé sur ce fichier.
- Trois erreurs de lecture stricte (`PdfReadError`) empêchent la validation. Sur l’une de ces copies, le texte attendu n’est pas retrouvé à l’identique par la sonde. Ce cas figure uniquement dans les erreurs de lecture pour éviter de le compter deux fois.
- Quatre corrections nécessitent des caractères absents de la police. Elles sont refusées sans mutation du document ni création d’historique.
- Durée médiane du scénario complet de 0,390 s avant et 0,484 s après, P95 de 1,469 s et 1,906 s. Les compilations et essais concurrents différaient. Ces durées incluent les vérifications externes et ne mesurent pas la latence de frappe.

La sonde vérifie que le bloc attendu se retrouve après suppression des blancs. pypdf 6.21.1 en mode strict compare notamment les dimensions, rotations, annotations, signets et formulaires. PDFium via pypdfium2 5.14.0 compare toutes les pages à 1,5 pixel par point, dans la limite de 1 400 pixels sur le grand côté. Il faut une différence visible dans la zone modifiée. À l’extérieur du rectangle augmenté de 2 points, tout pixel avec un écart supérieur à 2/255 par canal ou tout changement des caractères et de leurs coordonnées au centième de point signale un écart.

### Dans la page modifiée

PyMuPDF 1.27.2.3 extrait les caractères dans l’ordre du flux et applique la normalisation Unicode NFKC. Cette seconde mesure porte sur les 374 copies produites lors des **deux** passages. Les trois derniers contrôles exigent aussi une seule substitution détectée hors blancs.

| Contrôle indépendant | Avant | V1.17 |
| --- | ---: | ---: |
| Nombre de blancs extrait différent | 116 | 18 |
| Nombre de lignes extrait différent | 60 | 4 |
| Une seule lettre différente dans l’ordre d’extraction | 317 | 364 |
| Police, attributs, couleur et taille au centième de point identiques | 133 | 350 |
| Ordonnées inchangées à 0,05 point près | 308 | 363 |
| Positions X et Y inchangées à 0,05 point près | 46 | 185 |

Sur les 379 copies finales, MuPDF détecte une seule substitution dans 369 cas et retrouve les mêmes styles dans 355 cas. Les dix autres extractions demandent un examen individuel. Un changement d’ordre d’extraction ou de segmentation peut modifier ces mesures sans perte visible. Une différence horizontale peut être nécessaire pour une lettre plus large. Les contrôles ne prouvent ni l’identité complète du rendu dans le bloc, ni la qualité de toutes les insertions longues, polices ou écritures complexes.

### Contrôles de diffusion

| Scénario | Résultat et preuve |
| --- | --- |
| Formatage et analyse statique | `cargo fmt --all -- --check` et `cargo clippy --locked --offline --all-targets -j 2 -- -D warnings` réussis. Avertissements de code inutilisé dans la dépendance locale winprint. |
| Tests Rust | `cargo test --locked --offline --no-fail-fast -j 2 -- --test-threads=2` donne 332 réussites, aucun échec et un diagnostic privé DOCX ignoré. Les cas de `tests/text_fragments.rs` incluent six corrections successives avec annulation, rétablissement et réouverture, ainsi qu’une ponctuation placée séparément. |
| Reprise après interruption | `recovery_probe` termine le premier processus avec le code attendu 77, puis récupère deux pages et le brouillon Unicode avec sa mise en forme. |
| RustSec | `cargo audit --json --deny yanked` se termine avec le code 0. Zéro vulnérabilité connue signalée et six avertissements de maintenance sur chrono, proc-macro-error, ttf-parser, zbus_names, zvariant et zvariant_derive. |
| Installateur et ZIP portable | `verify_portable.py` et `verify-setup.ps1` vérifient le contenu, les empreintes des fichiers livrés et la version de l’exécutable. Installation et désinstallation en dossier isolé. |
| Utilisation réelle | Cette campagne teste le moteur et des interactions egui automatisées. Elle ne constitue pas une recette manuelle du bureau Windows, de NVDA ou de l’impression. |

### Reproduction locale

Utiliser des dossiers de sortie neufs hors du corpus. Les rapports détaillés contiennent des empreintes et de la géométrie. Les garder privés avec les copies. Le premier passage fournit le fichier de cohorte du suivant. La comparaison de mise en page nécessite PyMuPDF en plus des outils du banc. Ces outils ne sont pas distribués avec PDFnorris.

```powershell
cargo build --locked --release --example fidelity_probe
python scripts/p0_corpus.py --sources $corpus --oracle-dir $oracle --phase text --probe target/release/examples/fidelity_probe.exe --cohort $cohorte --timeout 45 --keep --output $apres
python scripts/check_text_layout.py --sources $corpus --results $avant $apres
```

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

## V1.20 · 13 décembre 2026 · Windows x64

349 tests réussis, un ignoré. Formatage et Clippy réussis, RustSec sans vulnérabilité signalée. Sur une copie locale après deux déplacements, MuPDF retrouve le titre et son soulignement décalés de 23 points vers la droite et 134 vers le bas. Trois traits homologues restent en place. Tests synthétiques dans text_fragments. Les mesures antérieures sur 469 documents ne constituent pas une validation de cette version.
