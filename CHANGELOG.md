# PDFnorris — notes de version

## V1.30 - Mises à jour

- Vérification manuelle des nouvelles versions depuis Aide et réglages, avec une interface disponible dans les cinq langues.
- Téléchargement de l'installeur ou de l'archive portable dans le dossier choisi, avec vérification de la taille et de l'empreinte SHA-256 avant validation.
- La version Microsoft Store renvoie vers les mises à jour du Store. Aucun fichier téléchargé n'est exécuté automatiquement.

Les fonctions de lecture et d'édition restent locales et utilisables sans connexion.

## V1.29 - Navigation, sélection et superposition

- Navigation améliorée entre les documents ouverts, avec des flèches lorsque les onglets débordent.
- Commandes de superposition des images, du premier plan à l’arrière-plan.
- Sélection graphique, encadrement du texte et ergonomie des commandes affinés.
- Conservation de l’icône orange harmonisée avec La Salle des Boss.

L’installateur Windows x64 et la version portable partagent le même exécutable. Les empreintes SHA-256 sont jointes.

## V1.28 - Nouvelle icône orange

- Harmonise l’icône du logiciel, de l’installeur et du paquet Microsoft Store avec La Salle des Boss, sans changement fonctionnel.


## V1.27 - Nouvel accueil et cadre de texte

- Un nouvel accueil et de nouveaux pictogrammes rendent les commandes de lecture et d’édition plus faciles à repérer.
- Le cadre d’un bloc de texte édité conserve la géométrie affichée pendant la saisie après validation et nouvelle sélection, y compris si le texte contient une ligne vide.
- L’installateur Windows x64 et le ZIP portable utilisent le même exécutable. Les empreintes SHA-256 sont jointes.

## V1.14 — Maintenance des dépendances

- Mise à jour de serde_json vers 1.0.157 et des trois paquets Serde vers 1.0.230.
- Ajout d’un test de correction d’une consigne, d’enregistrement d’une copie et de réouverture, avec contrôle de l’original.
- Captures récentes et recettes séparées par version.

## V1.13 — Cinq langues et globe

- Sélecteur de langue accessible depuis le globe à côté de Réduire, avec cinq drapeaux et mémorisation du choix.
- Ajout de l’italien et de l’allemand, notamment dans l’aide, l’impression, la récupération et l’OCR.
- Logo d’accueil avec le slogan dans la langue choisie.
- Bouton pour afficher ou masquer les miniatures en Lecture et en Modification.

## V1.12 — Interface multilingue

- Sélection du français, de l’anglais ou de l’espagnol sur l’accueil et dans Aide et réglages. Le choix reste enregistré localement.
- Traduction des commandes principales, des panneaux d’édition, des dialogues PDF et de l’OCR/export, ainsi que des messages PDFnorris courants.
- Préparation des fiches Microsoft Store en anglais et en espagnol. Certains messages fournis par Windows et les pilotes restent dans la langue du système.

## V1.11 — Paragraphes OCR et texte vertical

- Le double-clic sur une image crée directement les blocs modifiables, avec annulation possible.
- Les lignes qui prolongent une même phrase peuvent former un seul bloc. PDFnorris garde les retours à la ligne et utilise une taille de texte commune lorsque l’alignement, l’interligne et le style sont compatibles.
- Le moteur OCR lit les images transparentes sur fond blanc pour conserver le contraste des lettres.
- Le texte vertical reste dans son axe pendant la saisie, le placement du curseur et la sélection. L’orientation est conservée à la réouverture du PDF.

## V1.10 — OCR, détection de texte et exports Office

- Sur les scans sombres, l’OCR local vérifie certains mots fragmentés avec une seconde normalisation du contraste.
- La détection distingue les groupes de mots de colonnes éloignées, même lorsque le moteur les renvoie de droite à gauche.
- Les paragraphes autour des dessins vectoriels peuvent rester éditables dans Word et Writer. Les tabulations sont exportées comme de vraies tabulations.
- Les exports DOCX et ODT conservent mieux la couleur des bordures de tableaux quand plusieurs couleurs de traits coexistent.
- PDFnorris protège le texte servant de masque de découpe pendant l’édition native. La navigation clavier indique plus clairement le focus dans les pages et les dialogues.
- Les schémas et les formules complexes peuvent conserver des parties graphiques. Relisez les titres décoratifs et les tableaux après conversion.

## V1.09 — aide claire et compacte

- Fond et en-tête blancs, titre foncé et commande illustrée pour reprendre un document.
- Hauteur réduite et défilement intérieur pour conserver des marges autour de l’aide.
- Test des marges sur des surfaces de 720 et 1080 pixels de haut.

## V1.08 — aide et reprise des documents

- Pictogrammes sur médaillons clairs, raccourcis illustrés et choix de taille orange.
- Reprise volontaire des documents dans des cartes dédiées, avec noms de fichiers et actions explicites.

## V1.07 — aide et réglages

- L’icône PDFnorris en haut à gauche ouvre l’aide ; F1 reste disponible.
- En-tête anthracite, pictogrammes vectoriels orange, cartes par usage et raccourcis sous forme de touches.
- Réglages de taille et récupération volontaire conservés.

## V1.06 — stabilisation et accessibilité

- F1 : tailles d’interface Normale, Grande et Très grande, mémorisées localement.
- F1 : explications défilantes et fermeture conservée dans les petites surfaces.
- Reprise des brouillons à la demande, sans restauration ni dialogue au lancement.
- Noms accessibles des croix d’onglets identifiant le document.
- Budgets de rétention des textures hors écran en octets, en complément du nombre.
- Lecture bornée des préférences, protocole NVDA/DPI et benchmark synthétique.

- Correction des indices devenus obsolètes pendant la suppression de texte fragmenté et les aperçus Office.
- Fusion de PDF en arrière-plan, annulable, avec validation de destination et rejet des résultats obsolètes.

## V1.05

- Lecture plein écran avec une icône dédiée, le raccourci F11 et la main activée par défaut, y compris après un changement d’onglet.
- Barre d’onglets flottante centrée, avec fond clair, texte foncé et repère orange sur le document actif.
- Onglets escamotables au bord supérieur et curseur de zoom vertical au bord gauche, sans changement de cadrage au survol.
- Sortie par la croix en haut à droite ou Échap.

## V1.04

- Panneau de réglages : les commandes de repli et de réouverture utilisent un fond crème discret, un contour gris fin et un chevron orange, adaptés au panneau clair.

## V1.03

- Panneau de réglages : deux pictogrammes vectoriels dédiés remplacent les boutons textuels de repli et de réouverture, avec des détails cuivrés et une surface anthracite.
- Les commandes conservent une info-bulle et un nom accessible. Le repli préserve l’outil actif et l’adaptation de la page à l’espace disponible.
- Poursuite des contrôles locaux OCR et DOCX/ODT ; les documents du corpus restent privés.

## V1.02

- OCR : rétablissement des coordonnées après le redressement Windows, conservation du texte clair sur fond sombre et nettoyage limité aux pixels des lettres.
- OCR : les fragments isolés incertains dans les titres décoratifs conservent leurs pixels d’origine.
- Miniatures : poignée de défilement plus fine, sans recouvrir les pages ; la gouttière disparaît lorsque toutes les miniatures tiennent dans le panneau.
- Icônes : nouvelle famille de 58 pictogrammes vectoriels, recréée sur une grille commune, avec contours fins, surfaces anthracite et détails cuivrés.
- Historique : budget de 512 Mio pour les tampons PDF des révisions, partagé entre les onglets, en complément des 100 étapes maximum par document. Les étapes les plus anciennes sont supprimées en premier ; le document courant reste intact. Ce budget ne limite pas la mémoire totale du logiciel.
- Exports Office : les numéros encadrés, les libellés de questions et les bordures de cellules ne sont plus interprétés comme des fractions, des exposants ou des soulignements.
- Exports Office : conservation des séparateurs de page et isolation des fractions entre colonnes.
- Les aperçus de tracés denses et leur suppression conservent les limites de décodage de page, sans appliquer le budget de réplication réservé aux déplacements.

## V1.00

Première version sous le nom PDFnorris, issue du code de PDFinator 1.0.10.

- Nouvelle identité orange et anthracite, icône Windows et véritable exécutable PDFnorris.
- Slogan : « Aucun PDF ne lui résiste. »
- Lecture, modification, OCR local, annotations, dessin et gestion des pages.
- Exports DOCX/ODT avec paragraphes et tableaux modifiables ; les blocs mathématiques complexes peuvent être conservés comme images.
- Portable et installeur Windows x64.

Les marqueurs internes des anciens documents et les brouillons de récupération restent compatibles.

## Améliorations après V1.00

- Nouvelle famille de 58 icônes orange et anthracite, avec relief discret.
- Maintenir le bouton central de la souris déplace temporairement la vue, sans changer l’outil actif.
- Une page isolée est centrée verticalement lorsqu’elle tient dans la vue.
- Dans Modifier/Dessin, cliquer dans une cellule d’un tableau dessiné permet d’y saisir du texte ; les bordures restent sélectionnables.

- Correctif du déplacement au bouton central pour les pages entièrement visibles, sans quitter l’outil courant.
- Correctif du rendu des traits horizontaux (réduction de fenêtre et zoom moins).
- Confirmation de fermeture intégrée au thème de l’application, avec sauvegarde, abandon explicite ou annulation.

## V1.01

- Le bouton central est capturé à l’entrée native des événements, avant les contrôles de l’interface. Le maintien du bouton déplace la vue sans modifier le document ni changer l’outil.
- Les fichiers de distribution et les informations Windows portent la version technique 1.0.1.
