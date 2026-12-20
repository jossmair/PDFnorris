# Validation de PDFnorris

## Espacements natifs et titres · 16 décembre 2026 · développement local

Windows, sondes `bee5aee161bc` puis `82e28b504387`. Même insertion d’un
mot sur le premier bloc éligible des trois premières pages, mêmes 469
empreintes, budget de 1 536 Mio et délai de 45 s. Les 89 fichiers sans
bloc éligible sont exclus des 380 insertions. Les empreintes des originaux
sont intactes. Les 380 annulations, rétablissements et réouvertures passent.

| Mesure | Avant | Après |
| --- | ---: | ---: |
| Refus | 0 | 0 |
| Nombre de lignes différent parmi les 31 cas suivis | 31 | 24 |
| Même nombre de lignes sur la page éditée (MuPDF) | 303 | 310 |
| Écarts de pixels hors zone détectés | 34 | 18 |
| Écarts de géométrie seuls | 69 | 67 |
| Contrôle strict réussi en 45 s | 273 | 290 |
| Mots retrouvés après normalisation des blancs | 378 | 378 |

Les sept gains de lignes conservent les noms de polices et la hauteur
maximale des fragments à 1 % près. Aucune perte de ligne parmi les 303
anciens succès. Les 24 cas ciblés restants incluent 10 des 18 écarts de
pixels. Les 328 pages avec voisins mesurables conservent ces voisins.
Sur 67 écarts géométriques, 64 concernent uniquement les positions des
retours CR/LF sur la page éditée. Ils restent comptés.

18 nouveaux succès stricts, aucun nouvel écart de pixels détecté. Un ancien
succès dépasse deux fois les 45 s de comparaison indépendante. Trois erreurs
de lecture et un écart de texte subsistent. Le contrôle isolé du fichier lent
réussit en 53,97 s avec un délai de 120 s, hors score principal. 289 copies passent à la fois
le contrôle strict et lexical dans le délai. Le résultat ne mesure pas
l’identité visuelle à l’intérieur de la zone changée.

Après épuisement mémoire en compilation parallèle, les tests en série
(binaire, text_fragments, selection, drawings, overprinted_text) passent
tous, soit 222 tests. Formatage conforme.


## Lignes isolées et espaces de fin · 16 décembre 2026 · développement local

Sondes Windows `545f9f6d0eae` et `bee5aee161bc`. Scénario d’insertion inchangé,
mêmes 469 empreintes et mêmes seuils. Les 89 fichiers sans bloc éligible ne
comptent pas comme des réussites. Les 380 insertions ont été annulées,
rétablies et rouvertes. Les originaux conservent leurs empreintes.

| Mesure | Avant | Après |
| --- | ---: | ---: |
| Refus | 0 | 0 |
| Nombre de lignes différent parmi les 37 cas ciblés | 37 | 31 |
| Pages avec même nombre de lignes MuPDF sur 380 | 297 | 303 |
| Écarts de pixels hors zone | 60 | 34 |
| Écarts de géométrie seuls | 67 | 69 |
| Succès stricts | 249 | 273 |
| Mots retrouvés après normalisation des blancs | 378 | 378 |

Sur les 37 cas ciblés, six retrouvent le nombre de lignes initial et 17
présentent encore des écarts de pixels. Les deux ensembles de problèmes se
recoupent. Aucune nouvelle différence de pixels hors zone. Sur les autres
pages, une ligne supplémentaire apparaît et une autre disparaît dans le
décompte des écarts. Sur le nouveau cas, PDFium retrouve les deux occurrences
du mot sur la même ligne avec de l’encre aux deux positions.

25 nouveaux succès stricts et un ancien succès perdu. Ce dernier porte sur
les positions CR/LF après conservation d’une espace terminale. Le contrôle
complémentaire attribue 64 des 69 écarts géométriques seuls aux seuls CR/LF.
Ils restent comptés. Trois erreurs de lecture indépendante et un écart de texte
persistent. 272 copies passent les contrôles strict et lexical ensemble.
MuPDF retrouve les voisins des 328 cas comparables, 52 sont sans voisin.

220 tests ciblés réussis après correction du dépassement de texture observé
au premier passage du test d’aide (157 pour le binaire, 11 dessins, 2
surimpressions, 13 sélections, 38 fragments). Formatage vérifié. Le rendu
de l’interface et la typographie à l’intérieur du bloc ne sont pas certifiés
par le contrôle de pixels hors zone.

## Grands titres · 16 décembre 2026 · troisième passe locale Windows

Sondes `1b3575b6a324` puis `545f9f6d0eae`, mêmes 469 empreintes et mêmes
seuils. Une insertion par copie éligible. Les 89 fichiers hors scénario
restent exclus. Les 380 insertions, annulations, rétablissements et
réouvertures aboutissent. Les originaux conservent leurs empreintes.

| Mesure | Avant | Après |
| --- | ---: | ---: |
| Refus | 0 | 0 |
| Nombre de lignes rétabli parmi les 78 cas ciblés | 0 | 41 |
| Écarts de pixels hors zone | 106 | 60 |
| Écarts de géométrie seuls | 32 | 67 |
| Succès stricts | 238 | 249 |
| Mots retrouvés après normalisation des blancs | 378 | 378 |

Les 238 succès sont conservés. Parmi les 41 cas rétablis, six passent
le contrôle strict et 35 conservent un écart géométrique seul. Pour ces
41 pages, MuPDF retrouve les mêmes noms de polices dans la zone. La hauteur
maximale des boîtes de texte y diminue de 0 à 17 % (arrondi au point de
pourcentage), ce qui ne mesure pas directement le corps typographique.

Sur les 127 écarts stricts, 62 concernent uniquement les positions des
CR/LF extraits sur la page éditée, cinq d’autres différences géométriques
sans écart de pixels et 60 des pixels hors zone. Trois erreurs de lecture
indépendante et un écart de texte restent comptés séparément. 248 copies
passent à la fois le contrôle strict et le contrôle des mots. Six différences
de voisinage persistent. 216 tests ciblés réussis, dont 35 sur les fragments.

## Recomposition · 16 décembre 2026 · deuxième passe locale Windows

Comparaison de la sonde `b2bf7fc3d26b` à `1b3575b6a324` sur les mêmes
469 empreintes, dans le même ordre. Même insertion d’un mot court du bloc,
même masque, même marge de deux points, mêmes seuils PDFium et pypdf.
Seconde exécution indépendante pour les mesures MuPDF. Les deux passages
ont conservé les originaux. Les 89 fichiers sans bloc éligible sont exclus
des réussites. Les résultats portent sur une insertion par copie.

| Mesure | Avant | Après |
| --- | ---: | ---: |
| Refus sur les 380 éligibles | 0 | 0 |
| Annulation et rétablissement exacts, réouverture | 380 | 380 |
| Mots retrouvés après normalisation des blancs | 378 | 378 |
| Pages avec le même nombre de lignes selon MuPDF | 224 | 256 |
| Copies avec pixels modifiés hors zone | 153 | 106 |
| Copies avec écart géométrique seul | 8 | 32 |
| Écarts stricts de rendu ou de géométrie | 161 | 138 |
| Texte différent hors blancs sans écart strict de rendu | 1 | 1 |
| Erreurs de lecture indépendante | 3 | 3 |
| Succès stricts | 215 | 238 |
| Succès stricts avec les mots attendus | 214 | 237 |

Les 215 succès restent acquis. Sur les 110 écarts initiaux avec changement
du nombre de lignes, 32 retrouvent le nombre d’origine. Parmi ces 32, huit
passent le contrôle strict et 24 conservent un écart de géométrie sans
différence de pixels hors zone. Parmi les 78 autres, une copie passe le
contrôle strict, 72 présentent un écart de pixels et cinq de géométrie seule.
Aucune page auparavant stable ne change de nombre de lignes.

Une vérification complémentaire de la page éditée des 32 copies avec
écart géométrique seul attribue 27 écarts aux seuls CR/LF extraits par
PDFium. Ils restent comptés dans les 138. MuPDF détecte six différences
de voisinage et ne trouve pas de voisin à comparer dans 52 cas. Les
contrôles ne garantissent pas la fidélité typographique dans la zone modifiée.

Formatage et 215 tests ciblés réussis (155 pour le binaire, 11 dessins,
2 surimpressions, 13 sélections, 34 fragments). Un premier essai avait
déplacé une ligne sur un ornement extérieur au texte. Le calcul du centrage
plus strict a rétabli les deux lignes du cas concerné avant la passe finale.

## Insertion d’un mot · 16 décembre 2026 · développement local Windows

Base `c720738` avec modifications locales. Sonde optimisée `b2bf7fc3d26b`
(début du SHA-256). Même cohorte ordonnée et mêmes seuils que le 14 décembre.
`scripts/p0_corpus.py --phase insert` répète un mot court déjà présent dans
le bloc après la première espace. Un bloc au plus parmi les trois premières
pages. Cette mesure ne couvre ni une saisie arbitraire ni tout le document.

| Mesure | 14 décembre | 16 décembre |
| --- | ---: | ---: |
| PDF sans bloc éligible sur 469 | 89 | 89 |
| Refus sur 380 éligibles | 69 | 0 |
| Copies rouvertes | 311 | 380 |
| Mots retrouvés après normalisation des blancs | 309 | 378 |
| Contrôle différentiel strict réussi | 150 | 215 |
| Écart hors zone ou de structure | 158 | 161 |
| Texte différent hors blancs, sans écart hors zone | 1 | 1 |
| Lecture indépendante impossible (PdfReadError) | 2 | 3 |

Les 150 succès restent acquis. Sur les 158 anciens écarts, 10 sont corrigés
et 148 persistent. Les 69 anciens refus donnent 55 succès, 13 écarts et
une erreur de lecture indépendante. Aucun échec de lecture ne compte comme succès.
Les 380 annulations et rétablissements ont restauré les octets attendus.
Les 469 empreintes d’origine sont inchangées.

PDFium relève 151 écarts de pixels et de géométrie des glyphes, 8 écarts
de géométrie seuls et 2 de pixels seuls. MuPDF détecte un changement du
nombre de lignes dans 110 des 161 cas. Sur les 380 copies, il retrouve les
voisins dans 322 cas, relève 6 différences et ne trouve aucun voisin à comparer
dans 52 cas. Le contrôle strict ignore les blancs dans la comparaison de texte.
Un de ses 215 succès échoue au contrôle des mots. Les deux critères réunis
laissent donc 214 copies sur 380, sans garantir la typographie dans la zone.

Formatage vérifié. Tests ciblés réussis sous Windows avec `cargo test --locked`
pour le binaire (155), drawings (11), overprinted_text (2), selection (13)
et text_fragments (31 après ajout du cas de symbole privé). Un premier passage
avait échoué sur un delta de texture non consommé dans le test de trait oblique.
Le test décharge désormais ce delta après la simulation de Maj+clic.

## Édition et sélection · 14 décembre 2026 · développement local

Base `c720738` avec les correctifs locaux déjà présents au début de la séance.
Les deux mesures ont été refaites sous Windows sur les mêmes 469 empreintes.
Sondes optimisées `4fd7c3bbbe7e` puis `6e299e1e7d6c` (préfixes SHA-256).
Chaque scénario cherche un seul bloc éligible sur les trois premières pages.
Les originaux ont conservé leurs empreintes. Aucun fichier de la cohorte n’est joint.

| Scénario | Avant | Après |
| --- | ---: | ---: |
| Correction d’une lettre, copies rouvertes sur 383 éligibles | 379 | 379 |
| Correction, mots retrouvés après normalisation des blancs | 378 | 378 |
| Correction, MuPDF retrouve une seule substitution | 369 | 369 |
| Correction, styles identiques parmi les substitutions isolées | 355 | 355 |
| Insertion d’un mot, copies rouvertes sur 380 éligibles | 310 | 311 |
| Insertion, mots retrouvés après normalisation des blancs | 308 | 309 |
| Insertion, contrôle différentiel strict réussi | 149 | 150 |
| Insertion, différences hors zone ou de structure | 158 | 158 |
| Insertion, texte différent hors blancs | 1 | 1 |
| Insertion, erreur de lecture indépendante | 2 | 2 |

Les 149 succès initiaux restent acquis. Un refus lié à une police passe le contrôle.
Il reste 66 refus de police et trois autres refus. Les 69 refus conservent les octets
d’origine. Les 89 fichiers sans insertion possible et les 86 sans correction possible
sont hors scénario. La sonde exerce le moteur natif sans le remplacement de polices
Windows de l’interface. Les annulations et rétablissements sont vérifiés sur les copies.

Le banc `scripts/p0_corpus.py --phase insert` utilise PDFium et pypdf, une limite de
45 secondes par opération et 1 536 Mio par processus. La marge de comparaison
reste de deux points. La mesure stricte exige un changement visible dans la zone,
le texte attendu hors blancs et la stabilité des contrôles extérieurs. Elle ne
certifie pas la typographie à l’intérieur. Deux erreurs PdfReadError restent ouvertes.
Le contrôle MuPDF de `scripts/check_text_layout.py` a été effectué sur des copies
temporaires régénérées avec la même sonde. Pour les insertions, 262 pages ont
des caractères voisins vérifiables, tous retrouvés, et 49 n’en ont pas.
181 pages sur 311 gardent le même nombre de lignes. Pour les corrections,
20 pages changent de nombre d’espaces et quatre de nombre de lignes.
Un premier essai abaissait de 355 à 351 le nombre de styles identiques.
Le réglage final récupère ces quatre cas sans gain net sur ce critère.

207 tests ciblés réussis avec `cargo test --locked --bin pdfnorris --test text_fragments --test selection --test drawings --test overprinted_text`.
Formatage vérifié. Les tests egui couvrent le double et triple clic en lecture,
Maj+clic, les extrémités proches et la sélection successive du fond et du trait.
Aucun comparatif Acrobat exécuté.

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

## 19 décembre 2026 — V1.23, Windows x64, édition de paragraphes

Le corpus privé reprend les 469 empreintes de la campagne précédente. Les originaux ont conservé leurs empreintes. Aucun fichier privé ni détail nominatif dans ce rapport.

| Scénario | Résultat et limites |
|---|---|
| Tests de l’application et text_fragments | 158 + 40 réussis. Les deux tests de désélection comparent les lignes après réouverture, dont un paragraphe mêlant gras à 16 pt, couleur et texte courant. |
| Éditeur egui sans écran, zoom 100 % | 380 insertions, annulations, rétablissements et réouvertures en mémoire. Sur ces 380, 332 correspondances de lignes, 43 non confirmées, 5 retours au calcul habituel. 89 autres PDF sans bloc candidat. |
| Insertion directe dans le moteur, sans disposition egui | 380 réussites techniques, 89 sans candidat. Comparaison stricte sur copies avec délai de 120 s et limite de 1 536 Mio. 291 conformes, 18 différences de pixels hors masque, 67 différences géométriques seules, 1 divergence de texte et 3 erreurs du comparateur. |
| MuPDF avant et après ajout d’un mot | Nombre de lignes inchangé sur 310 des 380 pages. Un ajout peut légitimement créer une ligne. |

Pour reproduire le contrôle de désélection, compiler avec cargo test --locked --bin pdfnorris --no-run puis exécuter python scripts/check_blur.py EXE_TEST DOSSIER_PDF RAPPORT_JSON avec le rapport local de scripts/p0_corpus.py --phase insert. Le test modifie le premier bloc éligible des trois premières pages, utilise un fond factice et appelle finish_text. Il cherche une suite de lignes sur les mêmes lignes de base dans le texte extrait, sans espaces ni lignes vides. Un échec de correspondance peut aussi provenir du regroupement des fragments. Ce contrôle ne garantit ni la position absolue, ni l’identité pixel par pixel, ni la stabilité de tous les blocs du fichier.

## 19 décembre 2026 — édition après V1.23, base 687f64d, Windows local

Contrôle hors écran à 100 % avec le même corpus privé. Le test compare les débuts de lignes visibles de l’aperçu egui au PDF rouvert après validation, annulation et rétablissement. On retient la distance maximale par document. Une ligne est identifiée par son contenu sans espaces. Les lignes vides, la forme des lettres et les espacements internes ne sont donc pas certifiés.

| Contrôle | Résultat |
|---|---|
| 43 cas non confirmés et 5 recompositions | 48 correspondances de lignes. 20 écarts de position au plus égaux à 0,01 pt et 28 autres au plus égaux à 0,5 pt. |
| Comparaison PDFium séparée, avant les derniers ajustements de l’aperçu | Original contre copie après insertion, masque initial fixe. 79 contrôles sans écart détecté, 290 différences de pixels hors masque, 8 écarts géométriques seuls et 3 erreurs de comparaison. Un débordement peut franchir le masque. Cette mesure ne compare pas les deux états de sélection. |
| Tests locaux | 161 tests applicatifs et 41 tests de fragments réussis. Sonde ignorée par défaut exécutée séparément. Formatage et Clippy réussis, avertissements existants de winprint. |
| Corpus complet, dernière passe | 469 PDF examinés. 380 modifications validées, annulées, rétablies et rouvertes. Les lignes attendues ont été retrouvées dans les 380 copies. 89 PDF sans bloc éligible. |
| Positions après désélection, dernière passe | 137 PDF à 0,01 pt ou moins, 240 autres à 0,5 pt ou moins et 3 au-delà. Soit 377 sur 380 dans la tolérance retenue. |

## 20 décembre 2026 — validation du correctif V1.24 sous Windows

L’aperçu prend la largeur des espaces dans la source de mise en forme du texte saisi. Le correctif vise notamment le cas où une ligne commence après un retour automatique au sein d’un bloc qui mélange plusieurs tailles de police.

| Contrôle | Résultat |
|---|---|
| Trois retraits signalés | Le début de ligne reste à 0,5 pt ou moins dans les trois cas. Les positions individuelles à plus de 0,5 pt passent de 67 à 26 sur ces cas. |
| Corpus privé complet | 469 PDF examinés. 380 modifications réussies, avec annulation, rétablissement et réouverture. 89 PDF sans bloc éligible. |
| Débuts de ligne | 139 PDF à 0,01 pt ou moins, 241 autres à 0,5 pt ou moins. Aucun au-delà dans la sonde de position. |
| Caractères visibles | PDFium a associé 24 580 positions. 595 à 0,01 pt ou moins, 11 673 autres à 0,5 pt ou moins, 12 312 au-delà. 2 948 caractères sans correspondance certifiée sur la ligne complète. |

Reproduction avec la sonde compilée localement et le corpus privé sur une copie de travail. Commande de comparaison des positions **python scripts/check_blur.py EXE_TEST DOSSIER_PDF RAPPORT_JSON ORACLE_DIR characters**. La comparaison couvre les origines des caractères visibles, espaces exclus. Les ligatures, l’ordre d’extraction et les lignes fragmentées peuvent empêcher leur appariement. Les contours des glyphes, la couleur et l’identité pixel par pixel ne sont pas mesurés. Les traces visuelles et copies temporaires restent locales et les originaux sont vérifiés par empreinte.

La suite de la V1.24 sous Windows a exécuté 376 tests avec succès. Deux sondes restent ignorées par défaut, dont la sonde de désélection exécutée séparément sur le corpus avec le même code d’édition avant le changement du numéro de version.

## 20 décembre 2026 — redimensionnement de texte, V1.25

Contrôle Windows sur une copie locale de la page illustrée dans le signalement. Agrandissement horizontal de 306,35 à 536,11 pt, avec origine fixe. Comparaison des rendus PDFium à 2× avant redimensionnement et après réouverture de la copie. Le titre intermédiaire, les autres lignes de texte, leurs espacements verticaux et la figure adjacente restent à leur place à l’œil. Les 167 caractères visibles mesurés sont appariés et le plus grand écart de position est de 0,46 pt. Le rendu peut présenter de légères différences entre glyphes. L’empreinte de l’original est restée identique.

Le test de non-régression synthétique manipule le cadre à la souris. Il contrôle sa largeur après relâchement, les lignes de base après réouverture, ainsi que l’annulation. Le scénario de rétrécissement contrôle les sauts de ligne enregistrés.

## 20 décembre 2026 — PDFnorris V1.26, réduction puis agrandissement

Recette Windows sur la copie locale du cours de la vidéo. Le geste par la poignée réduit la largeur du bloc de 306,35 à 106 pt. Le bloc passe de quatre à douze lignes. Après réouverture et agrandissement à 346,35 pt, il retrouve les quatre lignes et le texte exact du bloc source. Les rendus des trois états ont été examinés avec PDFium. Le cadre étroit peut empiéter sur le texte voisin et un filet de soulignement du PDF reste à sa position initiale. Après réagrandissement, l’espacement vertical diffère encore de l’original. Les PDF et les captures de cette recette restent locaux.
