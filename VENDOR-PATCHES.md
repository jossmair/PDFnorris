# Correctifs locaux du moteur

## 16 décembre 2026 · ajustement d’un mot ajouté

Dans `text.rs` et `text_regions.rs`, le calcul de largeur accepte aussi les
espaces insécables et certains signes courants, ainsi qu’une approche
initiale négative jusqu’à 0,005 em. Le dernier recours sur une ligne simple
tolère un espacement de mots de 0,02 em en valeur absolue et le remet à
l’échelle avec le corps. Le soulignement ne doit pas compter cet espace deux fois.

Le seuil de 18 points tolère un arrondi de 0,005 point. Quand le corps
préféré ne tient pas, le texte courant peut descendre de 90 à 86 % de
largeur horizontale. La réduction du corps reste limitée à 8 % pour le
texte courant et à 20 % pour les titres, avec un minimum de 10 points pour
cette réduction. La forme des lettres peut donc varier. Aucun changement
d’API. Tests de réouverture dans `tests/text_fragments.rs`.


## 16 décembre 2026 · lignes isolées et espaces terminaux

`text.rs` et `text_regions.rs` partagent le calcul de dernier recours pour
un mot ajouté. Il accepte aussi les fragments alignés de même corps et
conserve leurs ressources de police. La réduction du corps est plafonnée
à 8 % sous 18 points, sans descendre sous 10 points, et à 20 % à partir
de 18 points. Les tailles déjà inférieures à 10 points restent intactes.
Ces bornes ne concernent pas l’échelle horizontale. Les espaces ordinaires
en fin de ligne explicite sont conservés pour ne pas souder deux mots
portés par des objets distincts. Voir les tests dans `tests/text_fragments.rs`.

## 16 décembre 2026 · troisième passe sur les grands titres

Dans `text_regions.rs`, en dernier recours pour un seul mot ajouté, une ligne
homogène de 24 points ou plus peut réduire le corps de 20 % au maximum.
La règle conserve la ressource de police et la ligne de base. Elle exclut
les réglages explicites, les changements de police et les fragments en
exposant. Le calcul distingue les intervalles entre glyphes de la fin de ligne.
L’ajustement d’approche admet aussi les apostrophes courbes, les tirets
typographiques et les guillemets français encodables en un seul code.

## 16 décembre 2026 · seconde passe sur les retours à la ligne

Dans `text_regions.rs`, une ligne centrée peut désormais occuper les deux
côtés de la colonne si chaque ligne possède un seul fragment et si l’écart
entre son centre et celui du bloc reste inférieur ou égal au quart du corps
de référence. Un retrait asymétrique peut correspondre à un ornement
extérieur à la couche de texte. Dans ce cas, le calcul conserve la largeur
disponible depuis le départ de la ligne.

Dans `text.rs`, `fit_tracking` mutualise l’ajustement des lignes simples et
des fragments. Si les réglages précédents ne suffisent pas pour un mot ajouté,
la réduction d’approche peut atteindre 0,030 em avec une échelle horizontale
minimale de 90 %, ou 0,035 em et 86 % à partir de 20 points de hauteur.
Ces bornes s’appliquent à l’ajustement de la ligne, en plus de la transformation
du document. La hauteur et la police restent celles de la source. Une insertion
peut donc modifier la largeur des lettres. Au-delà des bornes, le moteur
conserve le comportement de retour à la ligne ou de débordement.

## 16 décembre 2026 · insertion et polices incorporées

Correctifs locaux de PDFnorris dans `pdfcraft-edit`, sans changement d’API.

- `text_regions.rs` recherche un seul sous-ensemble capable de coder le mot
  ajouté. Il privilégie le fragment voisin sur la même ligne ou une occurrence
  du mot dans le paragraphe. Les commandes de police explicites gardent la priorité.
- Pour une modification sur une seule ligne, les symboles privés des autres
  lignes peuvent rester dans leurs opérateurs natifs. Ce traitement est limité
  aux blocs sans portée marquée. Il ne crée pas de glyphe absent.
- La recomposition peut reporter des mots sur plusieurs lignes continues.
  Elle annule les reports si la dernière ligne ne peut les accueillir.
  La réduction d’approche tient compte de chaque fragment et reste limitée
  à 0,025 em en cas d’allongement, 0,020 em sinon.
- `text.rs` effectue la composition dans le repère du texte pour les blocs
  verticaux à polices multiples avec un axe commun, sans mise en forme imposée.
  Les matrices PDF conservent la rotation de départ.

Tests dans `tests/text_fragments.rs`. Les mesures du banc d’insertion
figurent dans `VALIDATION.md`. Le moteur peut encore dépasser le cadre
quand le texte ajouté excède la place disponible.

Base applicative : PDFnorris V1.05, commit `8ca41a9e3d8eaa94d61b4732fe8203bab802e76a`.
Le paquet fournisseur annonce `pdfcraft-edit 0.9.0`. Le commit amont exact de
l’ensemble de ce snapshot vendored n’est pas établi par cette passe ; ne pas
confondre la base applicative avec un commit PdfCraft amont.

## Remplacement de texte et espaces · 14 décembre 2026

Correctif local de PDFnorris dans `crates/edit/src/text.rs` et
`crates/edit/src/text_regions.rs`, sans changement de l’API de PdfCraft.
Le moteur mesure aussi les remplacements de longueur constante. Pour ces
corrections, il conserve les proportions des lettres et peut resserrer
l’approche de 0,02 em au maximum sur une ligne homogène. Si cette marge
ne suffit pas, la recomposition normale reste prioritaire. Les insertions
plus longues gardent leurs propres bornes. Le moteur conserve le retrait
et les espaces intérieurs dans le chemin simple. Il ne crée plus de ligne
vide avant un premier mot trop large dans le chemin multistyle.

Le signalement de police de remplacement concerne les glyphes réécrits.
Une ligne conservée avec ses opérateurs natifs ne doit pas à elle seule
bloquer la correction d’une autre ligne. Les tests de réouverture et
d’historique se trouvent dans `tests/text_fragments.rs`.

## Suppression groupée de paragraphes

Fichier : `vendor/pdfcraft/crates/edit/src/text.rs`.

- Ajout de `clear_blocks` ; `clear_block` délègue pour un seul bloc.
- Résolution des indices et des scopes avant toute réécriture.
- Conservation des avances TJ et des opérateurs de positionnement.
- Fusion des scopes sélectionnés, limites de sélection et d’imbrication,
  refus d’un scope sélectionné incomplet et des textes utilisés comme découpe.
- Adaptation ciblée dans `src/selection.rs`, sans rasteriser une page.

Preuve : `cargo test --locked --test selection fragmented_overlapping_text`.
La fixture échoue sur la base avant correctif, puis vérifie aperçu, suppression,
annulation/rétablissement et création DOCX/ODT. Les tests de sélection incluent
également une Form textuelle et un scope marqué.

Le test unitaire autonome du workspace fournisseur ne peut pas être lancé en
mode hors ligne avec les entrées disponibles : sa résolution exige une révision
de `craft-libs` non présente dans le cache. Cet échec de préparation est conservé
comme limitation, et non déclaré réussi. Les tests d’intégration PDFnorris
exécutent directement les fonctions modifiées.

SHA-256 du fichier de base : `3071e5a1482cdc5cc5f2441d0b8027760683204e897df6a533edb12b45df49aa`.

SHA-256 du fichier corrigé : `dfc024b79d286ef3f335424f62c6dd97074b8f98ed89c3e3764c53eba7ad36b2`.

Pour une mise à jour fournisseur : comparer le diff à cette base, rechercher
l’équivalent amont, exécuter la régression avant de retirer le correctif, puis
refaire la recette des scopes, du clipping, du rendu et des exports. Conserver
les notices et la provenance des ressources.

## Révisions PDF et mise à niveau progressive

L’adaptateur interne `src/engine.rs` regroupe l’ouverture des octets,
l’inspection de la révision et la sérialisation incrémentale de l’éditeur.
La transaction, ses contrôles de permissions, son historique et la validation
du nombre de pages restent dans `src/document.rs`. Le rendu et les opérations
spécialisées utilisent encore des types PdfCraft.

La révision amont examinée est `4f23ee1c1c2afc6611ca3a71b38162f6259629fb`.
Le premier portage ciblé reprend la suppression de l’ancienne entrée
`/DL` lors de la réécriture d’un flux. Elle décrit la longueur des données
décodées avant édition. La référence du flux partagé et les marques du flux
sont conservées pour les objets non modifiés. Le format de l’API publique
et la version déclarée des crates locales restent ceux du snapshot.
[Implémentation amont de PageStreams](https://github.com/storytold/pdfcraft/blob/4f23ee1c1c2afc6611ca3a71b38162f6259629fb/crates/edit/src/page_streams.rs)

Les protections locales supplémentaires portent sur la suppression d’un texte
servant de masque dans un paragraphe marqué et sur le refus d’éditer un
contenu que le moteur ne peut intégralement décoder. Le décodage strict de
l’inventaire des textes dispose d’un budget cumulé de 16 Mio et de 4 096 flux
par page. Une page légitime dépassant ce budget peut être refusée pour cette
opération. Le lecteur conserve son chemin de rendu habituel.

Pour vérifier le portage, lancer `cargo test --locked --test p0_fidelity`
puis comparer deux exécutables du même exemple `fidelity_probe` avec le
protocole ci-dessous. Refaire ces vérifications pour chaque nouveau portage.

## Comparaison de deux moteurs sur les mêmes documents

Compiler `cargo build --locked --example fidelity_probe` dans chaque révision
avec le même fichier source de sonde. Copier chaque exécutable sous un nom
distinct. Le test utilise Python, pypdf, pypdfium2 et NumPy. ReportLab et
Pillow permettent également de générer les 26 PDF synthétiques.

```powershell
python scripts/p0_fixtures.py fixtures --oracle-dir $oracle
python scripts/p0_corpus.py --sources $sources --limit 469 --phase move --probe $reference --oracle-dir $oracle --output essai-avant
python scripts/p0_corpus.py --sources $sources --cohort essai-avant/report.json --phase move --probe $candidat --oracle-dir $oracle --output essai-apres
python scripts/p0_compare.py essai-avant essai-apres
```

Utiliser des dossiers de sortie neufs en dehors des sources. Le banc dédoublonne
par SHA-256 et vérifie les originaux en fin de traitement. Pour le corpus
synthétique, employer `--sources fixtures --expect-fixtures fixtures/manifest.json`.
La sonde déplace le premier bloc natif admissible des trois premières pages de
3 et 2 points PDF, contrôle les octets après annulation et rétablissement,
puis enregistre et rouvre une copie. PDFium rend toutes les pages, à 1,5 pixel
par point au maximum et au plus 1 400 pixels sur le grand côté. Le contrôle
signale tout pixel hors sélection dont un canal varie de plus de 2 sur 255,
avec 2 points de marge autour du bloc, et compare les positions des glyphes.
Il signale aussi une modification sans effet visuel. pypdf contrôle des
structures de page et de catalogue. Les temps incluent le processus de sonde
et les contrôles indépendants. Pour étudier la vitesse, réserver le poste et
répéter les deux passages en alternant leur ordre.

Conserver les sorties privées en local. Un refus, une différence de rendu,
une erreur du vérificateur et une absence de texte éditable sont des résultats
distincts. Ce parcours échantillonne une édition par document.

## Édition de texte et séparation des exercices

Correctif local sur la base applicative `cd0b2b4` (V1.16), sans mise à jour
de PdfCraft. Les fichiers concernés sont `crates/edit/src/text.rs` et
`crates/edit/src/text_regions.rs` sous `vendor/pdfcraft`.

- Le nouveau point d’entrée `text::grouping_revision` distingue les deux
  anciens regroupements (0 et 1) du regroupement courant (2). Conserver
  cette correspondance pour restaurer les indices de blocs des brouillons.
- Dans les blocs natifs, un titre gras bien séparé et certaines ruptures
  entre paragraphes commencent une nouvelle sélection. Les cadres déjà
  balisés par l’éditeur et le regroupement des exports restent distincts.
- Lors d’un remplacement, le style du premier caractère remplacé prime.
  Le moteur tient compte des espaces insécables absentes de la police
  et conserve les lignes de base lors des changements de style compatibles.

Pour contrôler un nouveau portage, exécuter `cargo test --locked --test roundtrip heading`,
`cargo test --locked --bin pdfnorris mixed_type` et les tests de restauration
des brouillons. La distinction entre fin de ligne et fin de paragraphe
reste une hypothèse géométrique lorsque le PDF ne décrit aucune structure.

### Corrections locales dans un mot

Dans `text.rs`, `correct_native_run` essaie d'abord de modifier l'opérateur
`Tj` ou `TJ` du mot corrigé. Cette voie exige un même nombre de lettres, un
seul opérateur source, une police capable d'encoder puis de redécoder les
lettres et aucune demande de changement de style. Le moteur vérifie la
correspondance avec la ligne et refuse cette voie pour le texte invisible,
les doublons superposés et les glyphes couverts par `ActualText`. Les
séquences voisines, y compris les ligatures balisées, restent en place.

Une différence d'avance admissible se compense de préférence dans
l'espace suivant. Pour une lettre plus large sans espace disponible,
la réduction est limitée à 0,014 em par intervalle et 0,08 em au total.
Si ces conditions ne sont pas réunies, la composition habituelle reste
responsable de la mise en page. Les contrôles de découpe et de police
restent actifs. Cette modification interne n'ajoute aucune dépendance.

Exécuter `cargo test --locked --test text_fragments` avant tout remplacement
du moteur. Vérifier également l'édition répétée après réouverture et les
titres dont la ponctuation est placée indépendamment.

### Espacement et ajouts dans les lignes à positionnement explicite

Certains sous-ensembles de polices déclarent une espace de largeur nulle.
Dans `text.rs`, `measured_gap` estime l’espace à partir des intervalles
entre mots du document. La mesure et le dessin doivent tous deux utiliser
ce même espacement. Pour une ligne compatible dessinée par un seul
opérateur `TJ`, `positioned_words` conserve les chaînes et le crénage
des mots inchangés. Le moteur vérifie l’encodage des nouveaux mots et
la commande qui repositionne le texte suivant avant d’utiliser cette voie.

Après V1.19, le débordement sur le texte voisin est autorisé. Le test
`overflow_is_allowed_and_preserves_the_next_question` couvre la validation,
l’annulation, le rétablissement et le déplacement après réouverture.

La conservation du crénage couvre aussi une ligne de paragraphe lorsque l’ajout tient dans la largeur disponible.

Après V1.19, text.rs et text_regions.rs ajustent horizontalement les ajouts courts sur une ligne horizontale compatible, avec une réduction plafonnée à 8 % par édition. Les transformations explicites gardent la priorité. Vérifier les tests text_fragments lors du portage.

La seconde passe locale peut déplacer une coupure héritée entre deux lignes compatibles quand la suite commence par une minuscule. Elle limite le resserrement supplémentaire de l’espacement à 0,02 em par caractère pour les lignes admissibles. Vérifier la réouverture, les titres et les lignes explicites avec text_fragments.

Déplacement et redimensionnement de texte marqué (text.rs). Les délimiteurs BDC et EMC associés à ActualText restent dans le flux. Seuls les opérateurs de dessin doivent recevoir une correction de position. Les contrôles de complétude restent actifs pour les glyphes. Tests dans tests/text_fragments.rs pour les balises internes et externes à BT/ET.

Après V1.19, le moteur local distingue une puce isolée suivie d’un retrait et conserve la position horizontale du corps de liste. Le regroupement tient compte du retrait de la ligne suivante et de son style. Pour le texte natif simple, un point de contenu marqué `/PNContinuation << /BlankRows n >> DP` avant BT décrit les lignes vides entre deux parties du même paragraphe. Le lecteur limite ce nombre à 64 et contrôle la géométrie avant regroupement. Ce repère ne dessine aucun glyphe. Un rééditeur tiers peut le supprimer. Tests de portage dans `tests/text_fragments.rs` et `src/ui/tests.rs`.

## V1.20 · text.rs et text_regions.rs

Les marqueurs PNMove isolent les groupes déplacés. Les traits horizontaux simples m/l/S compatibles en couleur, épaisseur et position sont translatés dans leur repère natif. Les formes remplies et les tracés complexes sont exclus.

## V1.23 — Retours à la ligne de l’éditeur

Correctif local PDFnorris dans pdfcraft-edit, text.rs et text_regions.rs. BlockStyle.fixed_rows (false par défaut) demande de respecter les lignes fournies, y compris pour les plages de style. Ce champ public doit être renseigné pour toute construction exhaustive de BlockStyle. Une coupure remplace uniquement une espace ASCII, de même longueur en UTF-8, pour conserver les indices des plages. Les appels sans disposition capturée conservent le calcul du moteur.

## Après V1.23 — Position des lignes à la désélection

Correctifs locaux dans pdfcraft-edit, text_regions.rs. Avec fixed_rows, une ligne sans alignement explicite conserve son origine horizontale quand la largeur reste celle du bloc. Le moteur ne déduit plus un centrage après la saisie. Les appels sans fixed_rows gardent le comportement antérieur. La nouvelle méthode TextLine::edited_space_width réutilise la même calibration que la réécriture du paragraphe. Elle permet à l’éditeur de calculer en amont la largeur d’une espace de retrait. Aucun nouveau composant externe.
