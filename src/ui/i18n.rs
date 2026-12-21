#[path = "i18n_extra.rs"]
mod extra;

use super::*;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) enum Locale {
    #[default]
    French,
    English,
    Spanish,
    Italian,
    German,
}

impl Locale {
    const ALL: [Self; 5] = [
        Self::French,
        Self::English,
        Self::Spanish,
        Self::Italian,
        Self::German,
    ];

    pub(crate) fn for_context(ctx: &egui::Context) -> Self {
        ctx.data(|d| d.get_temp(egui::Id::new("pdfnorris-interface-locale")))
            .unwrap_or_default()
    }

    pub(super) fn set_context(self, ctx: &egui::Context) {
        ctx.data_mut(|d| d.insert_temp(egui::Id::new("pdfnorris-interface-locale"), self));
    }

    pub(crate) fn text(self, french: &str) -> &str {
        if self == Self::French {
            return french;
        }
        if let Some((italian, german)) = extra::southern_and_german(french) {
            match self {
                Self::Italian => return italian,
                Self::German => return german,
                _ => {}
            }
        }
        let (english, spanish) = match french {
            "Paramètres" => ("Settings", "Configuración"),
            "Masquer les miniatures" => ("Hide thumbnails", "Ocultar miniaturas"),
            "Afficher les miniatures" => ("Show thumbnails", "Mostrar miniaturas"),
            "Aide et réglages · F1" => ("Help and settings · F1", "Ayuda y ajustes · F1"),
            "Lecture" => ("Read", "Lectura"),
            "Modifier" => ("Edit", "Editar"),
            "Pages" => ("Pages", "Páginas"),
            "Ouvrir un autre PDF" => ("Open another PDF", "Abrir otro PDF"),
            "Ouvrir un autre PDF · Ctrl+O" => {
                ("Open another PDF · Ctrl+O", "Abrir otro PDF · Ctrl+O")
            }
            "Barre de titre" => ("Title bar", "Barra de título"),
            "Fermer la fenêtre" => ("Close window", "Cerrar ventana"),
            "Agrandir la fenêtre" => ("Maximize window", "Maximizar ventana"),
            "Réduire la fenêtre" => ("Minimize window", "Minimizar ventana"),
            "Ouvrir un document PDF" => ("Open a PDF document", "Abrir un documento PDF"),
            "Glissez votre PDF dans cette fenêtre ou choisissez un fichier." => (
                "Drop your PDF here or choose a file.",
                "Arrastra un PDF a esta ventana o elige un archivo.",
            ),
            "Choisir un fichier…" => ("Choose a file…", "Elegir un archivo…"),
            "Ouvrir · Ctrl+O" => ("Open · Ctrl+O", "Abrir · Ctrl+O"),
            "Enregistrer · Ctrl+S" => ("Save · Ctrl+S", "Guardar · Ctrl+S"),
            "Imprimer · Ctrl+P" => ("Print · Ctrl+P", "Imprimir · Ctrl+P"),
            "Enregistrer sous · Ctrl+Maj+S" => {
                ("Save as · Ctrl+Shift+S", "Guardar como · Ctrl+Mayús+S")
            }
            "Sélectionner" => ("Select", "Seleccionar"),
            "Main · déplacer la vue" => ("Hand tool · pan the page", "Mano · desplazar la vista"),
            "Surligner" => ("Highlight", "Resaltar"),
            "Commentaire" => ("Comment", "Comentario"),
            "Modifier le texte" => ("Edit text", "Editar texto"),
            "Déplacer" => ("Move", "Mover"),
            "Insérer du texte" => ("Insert text", "Insertar texto"),
            "Insérer une image" => ("Insert an image", "Insertar una imagen"),
            "Dessin" => ("Draw", "Dibujar"),
            "Ajouter une page blanche" => ("Add a blank page", "Añadir una página en blanco"),
            "Annuler · Ctrl+Z" => ("Undo · Ctrl+Z", "Deshacer · Ctrl+Z"),
            "Rétablir · Ctrl+Y" => ("Redo · Ctrl+Y", "Rehacer · Ctrl+Y"),
            "Rechercher · Ctrl+F" => ("Find · Ctrl+F", "Buscar · Ctrl+F"),
            "Exporter en DOCX ou ODT" => ("Export to DOCX or ODT", "Exportar a DOCX u ODT"),
            "Aller à la page" => ("Go to page", "Ir a la página"),
            "Numéro de page" => ("Page number", "Número de página"),
            "Page précédente" => ("Previous page", "Página anterior"),
            "Page suivante" => ("Next page", "Página siguiente"),
            "Réduire le zoom" => ("Zoom out", "Alejar"),
            "Augmenter le zoom" => ("Zoom in", "Acercar"),
            "Adapter à la largeur" => ("Fit width", "Ajustar al ancho"),
            "Page entière" => ("Fit page", "Ajustar a la página"),
            "Lecture plein écran · F11" => (
                "Full-screen reading · F11",
                "Lectura a pantalla completa · F11",
            ),
            "Les bons gestes, à portée de main." => (
                "A quick guide to the tools you need.",
                "Una guía rápida de las herramientas.",
            ),
            "Fermer l’aide" => ("Close help", "Cerrar la ayuda"),
            "MODIFIER VOTRE DOCUMENT" => ("EDIT YOUR DOCUMENT", "EDITAR EL DOCUMENTO"),
            "Corriger un texte" => ("Edit text", "Corregir texto"),
            "Cliquez dans le texte. Double-cliquez une image pour reconnaître son texte." => (
                "Click the text. Double-click an image to recognize its text.",
                "Haz clic en el texto. Haz doble clic en una imagen para reconocer su texto.",
            ),
            "Ajouter du texte" => ("Add text", "Añadir texto"),
            "Glissez pour dessiner le cadre, puis écrivez." => (
                "Drag to draw a text box, then type.",
                "Arrastra para crear un cuadro de texto y escribe dentro.",
            ),
            "Sélectionner et déplacer" => ("Select and move", "Seleccionar y mover"),
            "Glissez un rectangle autour des objets, puis déplacez la sélection." => (
                "Drag a rectangle around the objects, then move the selection.",
                "Traza un rectángulo alrededor de los objetos y mueve la selección.",
            ),
            "Dessiner et créer un tableau" => {
                ("Draw and create a table", "Dibujar y crear una tabla")
            }
            "Choisissez une forme ; sa couleur et son épaisseur se règlent à droite." => (
                "Choose a shape, then set its color and line width on the right.",
                "Elige una forma y ajusta el color y el grosor de la línea a la derecha.",
            ),
            "LIRE ET ORGANISER" => ("READ AND ORGANIZE", "LEER Y ORGANIZAR"),
            "Déplacer la vue" => ("Pan the page", "Desplazar la vista"),
            "Avec la main, glissez la page pour parcourir le PDF." => (
                "Use the hand tool to drag the page and navigate the PDF.",
                "Usa la herramienta Mano para arrastrar la página y recorrer el PDF.",
            ),
            "Surligner et commenter" => ("Highlight and comment", "Resaltar y comentar"),
            "Les deux outils sont disponibles en Lecture." => (
                "Both tools are available in Read mode.",
                "Ambas herramientas están disponibles en el modo Lectura.",
            ),
            "Réorganiser les pages" => ("Reorder pages", "Reordenar páginas"),
            "Glissez les miniatures. Pour un autre PDF, survolez son onglet puis déposez entre ses miniatures." => {
                (
                    "Drag the thumbnails. To move a page to another PDF, hover over its tab and drop the page between its thumbnails.",
                    "Arrastra las miniaturas. Para mover una página a otro PDF, pasa por su pestaña y suéltala entre sus miniaturas.",
                )
            }
            "Lire en plein écran" => ("Read in full screen", "Leer a pantalla completa"),
            "F11 pour entrer ; Échap pour quitter. Tab révèle les onglets et le zoom au clavier ; ils apparaissent aussi au survol." => {
                (
                    "Press F11 to enter and Esc to exit. Press Tab or move the pointer over the controls to reveal the tabs and zoom.",
                    "Pulsa F11 para entrar y Esc para salir. Pulsa Tab o pasa el puntero sobre los controles para mostrar las pestañas y el zoom.",
                )
            }
            "Ouvrir" => ("Open", "Abrir"),
            "Enregistrer" => ("Save", "Guardar"),
            "Rechercher" => ("Find", "Buscar"),
            "Annuler" => ("Undo", "Deshacer"),
            "Rétablir" => ("Redo", "Rehacer"),
            "Reprendre un document" => ("Recover a document", "Recuperar un documento"),
            "Langue de l’interface" => ("Interface language", "Idioma de la interfaz"),
            "La langue a changé pour cette session, mais n’a pas pu être enregistrée." => (
                "The language changed for this session, but could not be saved.",
                "El idioma se ha cambiado para esta sesión, pero no se ha podido guardar.",
            ),
            "Confort de lecture" => ("Interface size", "Tamaño de la interfaz"),
            "Normale" => ("Normal", "Normal"),
            "Grande" => ("Large", "Grande"),
            "Très grande" => ("Extra large", "Muy grande"),
            "Aucun PDF ne lui résiste." => {
                ("No PDF stands in its way.", "No hay PDF que se le resista.")
            }
            "Fermer le message" => ("Dismiss message", "Cerrar mensaje"),
            "Ajouter des PDF à la fin · Ctrl+Maj+O" => (
                "Append PDFs · Ctrl+Shift+O",
                "Añadir PDF al final · Ctrl+Mayús+O",
            ),
            "Tourner à gauche · 90°" => ("Rotate left · 90°", "Girar a la izquierda · 90°"),
            "Tourner à droite · 90°" => ("Rotate right · 90°", "Girar a la derecha · 90°"),
            "Avancer cette page" => ("Move page earlier", "Mover página hacia el principio"),
            "Reculer cette page" => ("Move page later", "Mover página hacia el final"),
            "Nouvelle position de la page" => ("New page position", "Nueva posición de la página"),
            "Appliquer cette position" => ("Apply this position", "Aplicar esta posición"),
            "Dupliquer" => ("Duplicate", "Duplicar"),
            "Supprimer" => ("Delete", "Eliminar"),
            "Sélection" => ("Selection", "Selección"),
            "Diminuer la rotation de 1°" => ("Decrease rotation by 1°", "Reducir la rotación 1°"),
            "Augmenter la rotation de 1°" => {
                ("Increase rotation by 1°", "Aumentar la rotación 1°")
            }
            "Angle de rotation" => ("Rotation angle", "Ángulo de rotación"),
            "Original" => ("Original", "Original"),
            "Rotation" => ("Rotation", "Rotación"),
            "Tourner à gauche" => ("Rotate left", "Girar a la izquierda"),
            "Tourner à droite" => ("Rotate right", "Girar a la derecha"),
            "Extraire vers un nouveau PDF" => ("Extract to a new PDF", "Extraer a un PDF nuevo"),
            "Copier vers un autre PDF" => ("Copy to another PDF", "Copiar a otro PDF"),
            "Déplacer à la page" => ("Move to page", "Mover a la página"),
            "Imprimer" => ("Print", "Imprimir"),
            "Imprimante" => ("Printer", "Impresora"),
            "Aucune imprimante disponible" => {
                ("No printer available", "No hay impresoras disponibles")
            }
            "Toutes les pages" => ("All pages", "Todas las páginas"),
            "Page actuelle" => ("Current page", "Página actual"),
            "Plage personnalisée" => ("Custom range", "Intervalo personalizado"),
            "Ex. : 1-3, 5, 8" => ("e.g. 1-3, 5, 8", "P. ej.: 1-3, 5, 8"),
            "Exemplaires" => ("Copies", "Copias"),
            "Nombre d’exemplaires" => ("Number of copies", "Número de copias"),
            "Couleur" => ("Color", "Color"),
            "Noir et blanc" => ("Black and white", "Blanco y negro"),
            "Impression" => ("Print sides", "Caras"),
            "Recto uniquement" => ("One-sided", "Una cara"),
            "Recto verso · bord long" => ("Two-sided · long edge", "Doble cara · borde largo"),
            "Recto verso · bord court" => ("Two-sided · short edge", "Doble cara · borde corto"),
            "Taille" => ("Scale", "Escala"),
            "Adapter à la zone imprimable" => ("Fit printable area", "Ajustar al área imprimible"),
            "Taille réelle · 100 %" => ("Actual size · 100%", "Tamaño real · 100 %"),
            "Vos modifications sont incluses dans l’impression." => (
                "Your edits are included in the printout.",
                "La impresión incluye tus cambios.",
            ),
            "Fermer" => ("Close", "Cerrar"),
            "Déplier les réglages" => ("Expand settings", "Mostrar ajustes"),
            "Replier les réglages" => ("Collapse settings", "Ocultar ajustes"),
            "Mot ou phrase" => ("Word or phrase", "Palabra o frase"),
            "Recherche…" => ("Searching…", "Buscando…"),
            "Suivant" => ("Next", "Siguiente"),
            "Image" => ("Image", "Imagen"),
            "Surlignage" => ("Highlight", "Resaltado"),
            "Texte" => ("Text", "Texto"),
            "Fermer les réglages" => ("Close settings", "Cerrar ajustes"),
            "Conserver les proportions" => ("Keep aspect ratio", "Mantener las proporciones"),
            "Dimensions" => ("Size", "Dimensiones"),
            "L : " => ("W: ", "An.: "),
            "H : " => ("H: ", "Al.: "),
            "Modifier le texte de l’image" => {
                ("Edit text in the image", "Editar el texto de la imagen")
            }
            "Textes des images de la page" => (
                "Text from images on this page",
                "Texto de las imágenes de esta página",
            ),
            "Remplacer" => ("Replace", "Reemplazar"),
            "Enregistrer les modifications ?" => ("Save changes?", "¿Guardar los cambios?"),
            "Vos modifications ne sont pas encore enregistrées." => (
                "Your changes have not been saved.",
                "Todavía no se han guardado los cambios.",
            ),
            "Ne pas enregistrer" => ("Don’t save", "No guardar"),
            "Annuler la fermeture" => ("Cancel closing", "Cancelar el cierre"),
            "Fermeture après la fin des opérations…" => (
                "Closing when current tasks finish…",
                "Cerrando al terminar las operaciones…",
            ),
            "Ajout de pages en cours ou prêt dans le PDF de destination…" => (
                "Adding pages or waiting in the destination PDF…",
                "Añadiendo páginas o esperando en el PDF de destino…",
            ),
            "Ouverture du PDF…" => ("Opening PDF…", "Abriendo el PDF…"),
            "Enregistrement…" => ("Saving…", "Guardando…"),
            "Afficher le PDF de destination" => {
                ("Show destination PDF", "Mostrar el PDF de destino")
            }
            "Annuler l’ajout" => ("Cancel adding pages", "Cancelar la adición de páginas"),
            "Signature numérique" => ("Digital signature", "Firma digital"),
            "Modifier ce PDF peut invalider sa signature numérique. Continuer ? Conservez l’original avec Enregistrer sous." => {
                (
                    "Editing this PDF may invalidate its digital signature. Continue? Use Save As to keep the original.",
                    "Editar este PDF puede invalidar su firma digital. ¿Continuar? Usa Guardar como para conservar el original.",
                )
            }
            "Documents PDF" => ("PDF documents", "Documentos PDF"),
            "Document PDF" => ("PDF document", "Documento PDF"),
            "document-modifie.pdf" => ("edited-document.pdf", "documento-editado.pdf"),
            "Ce PDF ne contient aucune page lisible." => (
                "This PDF contains no readable pages.",
                "Este PDF no contiene páginas legibles.",
            ),
            "Structure du document récupéré introuvable." => (
                "Could not find the recovered document structure.",
                "No se ha encontrado la estructura del documento recuperado.",
            ),
            "Ce PDF est signé. Une modification peut invalider la signature : confirmez explicitement avant de modifier." => {
                (
                    "This PDF is signed. Editing may invalidate the signature. Confirm before editing.",
                    "Este PDF está firmado. Los cambios pueden invalidar la firma. Confirma antes de editarlo.",
                )
            }
            "Les permissions de ce PDF interdisent cette modification." => (
                "This PDF's permissions do not allow this change.",
                "Los permisos de este PDF no permiten este cambio.",
            ),
            "Cette page n’existe pas dans le document." => (
                "This page does not exist in the document.",
                "Esta página no existe en el documento.",
            ),
            "Page introuvable." => ("Page not found.", "No se ha encontrado la página."),
            "Le document doit conserver au moins une page." => (
                "The document must retain at least one page.",
                "El documento debe conservar al menos una página.",
            ),
            "L’échelle de cette page n’est pas prise en charge." => (
                "This page scale is not supported.",
                "No se admite la escala de esta página.",
            ),
            "Texte introuvable." => ("Text not found.", "No se ha encontrado el texto."),
            "Flux de texte invalide." => ("Invalid text stream.", "Flujo de texto no válido."),
            "Le nouveau texte n’a pas pu être identifié." => (
                "The new text could not be identified.",
                "No se ha podido identificar el texto nuevo.",
            ),
            "Bloc introuvable." => ("Block not found.", "No se ha encontrado el bloque."),
            "Cette couche de texte est invisible (scan/OCR). PDFnorris ne recouvre pas l’image. Ajoutez du texte dans une zone libre." => {
                (
                    "This text layer is invisible (scan/OCR). PDFnorris does not cover the image. Add text in an empty area.",
                    "Esta capa de texto es invisible (escaneo/OCR). PDFnorris no cubre la imagen. Añade texto en una zona libre.",
                )
            }
            "Choisissez une image PNG ou JPEG." => (
                "Choose a PNG or JPEG image.",
                "Elige una imagen PNG o JPEG.",
            ),
            "Le rognage doit conserver une partie de l’image." => (
                "Cropping must retain part of the image.",
                "El recorte debe conservar parte de la imagen.",
            ),
            "Image introuvable." => ("Image not found.", "No se ha encontrado la imagen."),
            "Position de l’image introuvable." => (
                "Image position not found.",
                "No se ha encontrado la posición de la imagen.",
            ),
            "Cette image ne peut pas être isolée proprement." => (
                "This image cannot be isolated reliably.",
                "No se puede aislar esta imagen de forma fiable.",
            ),
            "Ce bloc est un groupe vectoriel, pas une image à reconnaître." => (
                "This block is a vector group, not an image that can be recognized.",
                "Este bloque es un grupo vectorial, no una imagen que se pueda reconocer.",
            ),
            "Le flux de cette image n’est pas accessible." => (
                "The image stream cannot be accessed.",
                "No se puede acceder al flujo de la imagen.",
            ),
            "Les zones reconnues sont invalides. Aucun changement appliqué." => (
                "The recognized areas are invalid. No changes were made.",
                "Las zonas reconocidas no son válidas. No se ha aplicado ningún cambio.",
            ),
            "Une zone de texte contient une valeur invalide." => (
                "A text area contains an invalid value.",
                "Una zona de texto contiene un valor no válido.",
            ),
            "L’élément sélectionné n’est pas une image." => (
                "The selected item is not an image.",
                "El elemento seleccionado no es una imagen.",
            ),
            "Placement d’image invalide." => {
                ("Invalid image placement.", "Posición de imagen no válida.")
            }
            "Le texte reconnu ou ses dimensions ne sont pas valides." => (
                "The recognized text or its dimensions are invalid.",
                "El texto reconocido o sus dimensiones no son válidos.",
            ),
            "L’image à convertir est introuvable." => (
                "The image to convert was not found.",
                "No se ha encontrado la imagen que se va a convertir.",
            ),
            "Aucune couche de texte." => ("No text layer.", "No hay ninguna capa de texto."),
            "Sélection invalide." => ("Invalid selection.", "Selección no válida."),
            "Le fichier a été modifié ailleurs. Utilisez Enregistrer sous." => (
                "The file was changed elsewhere. Use Save As.",
                "El archivo se ha modificado fuera de la aplicación. Usa Guardar como.",
            ),
            "Ajout annulé." => (
                "Adding pages was canceled.",
                "Se ha cancelado la adición de páginas.",
            ),
            "Sources trop volumineuses." => (
                "The source files are too large.",
                "Los archivos de origen son demasiado grandes.",
            ),
            "L’ensemble des PDF à ajouter dépasse 256 Mio. Ajoutez-les en plusieurs opérations." => {
                (
                    "The PDFs to append total more than 256 MiB. Add them in batches.",
                    "Los PDF que quieres añadir superan los 256 MiB en total. Añádelos en varios lotes.",
                )
            }
            "Aucun PDF à ajouter." => ("No PDF to append.", "No hay PDF para añadir."),
            "Confirmez d’abord la modification de ce PDF signé." => (
                "Confirm first that you want to edit this signed PDF.",
                "Confirma primero que quieres modificar este PDF firmado.",
            ),
            "Les permissions de ce PDF interdisent sa modification." => (
                "This PDF's permissions do not allow editing.",
                "Los permisos de este PDF no permiten modificarlo.",
            ),
            "Le document a changé pendant l’ajout. Les modifications actuelles sont conservées ; relancez l’ajout." => {
                (
                    "The document changed while pages were being added. Your edits were kept. Try adding the pages again.",
                    "El documento ha cambiado al añadir las páginas. Se han conservado los cambios. Vuelve a añadir las páginas.",
                )
            }
            "Historique saturé." => (
                "The undo history is full.",
                "El historial de cambios está lleno.",
            ),
            "Ce fichier dépasse la limite de 256 Mo de cette version." => (
                "This file exceeds the 256 MB limit for this version.",
                "Este archivo supera el límite de 256 MB de esta versión.",
            ),
            "Fichier trop volumineux." => {
                ("The file is too large.", "El archivo es demasiado grande.")
            }
            "Le flux du groupe est endommagé ou trop volumineux." => (
                "The group's stream is damaged or too large.",
                "El flujo del grupo está dañado o es demasiado grande.",
            ),
            "Cette page contient trop de flux imbriqués." => (
                "This page contains too many nested streams.",
                "Esta página contiene demasiados flujos anidados.",
            ),
            "Flux de page invalide." => ("Invalid page stream.", "Flujo de página no válido."),
            "Ce groupe contient trop de ressources." => (
                "This group contains too many resources.",
                "Este grupo contiene demasiados recursos.",
            ),
            "Sélectionnez un schéma groupé." => (
                "Select a grouped diagram.",
                "Selecciona un diagrama agrupado.",
            ),
            "Ce schéma contient trop de niveaux de groupes imbriqués." => (
                "This diagram contains too many levels of nested groups.",
                "Este diagrama contiene demasiados niveles de grupos anidados.",
            ),
            "Cette page contient trop de flux pour une sélection simultanée." => (
                "This page contains too many streams to select at once.",
                "Esta página contiene demasiados flujos para seleccionarlos a la vez.",
            ),
            "Flux PDF invalide." => ("Invalid PDF stream.", "Flujo PDF no válido."),
            "Ce contenu PDF ne peut pas être sélectionné de manière fiable." => (
                "This PDF content cannot be selected reliably.",
                "No se puede seleccionar este contenido PDF de forma fiable.",
            ),
            "Cette page contient trop d’objets pour une sélection simultanée." => (
                "This page contains too many objects to select at once.",
                "Esta página contiene demasiados objetos para seleccionarlos a la vez.",
            ),
            "Cette sélection est trop complexe. Déplacez-la en plusieurs parties." => (
                "This selection is too complex. Move it in smaller groups.",
                "La selección es demasiado compleja. Muévela en grupos más pequeños.",
            ),
            "Transformation non inversible." => (
                "The transformation cannot be reversed.",
                "La transformación no se puede invertir.",
            ),
            "La sélection a changé. Sélectionnez de nouveau les éléments." => (
                "The selection has changed. Select the items again.",
                "La selección ha cambiado. Vuelve a seleccionar los elementos.",
            ),
            "Flux invalide." => ("Invalid stream.", "Flujo no válido."),
            "La sélection n’existe plus." => (
                "The selection no longer exists.",
                "La selección ya no existe.",
            ),
            "Bloc de texte introuvable." => (
                "Text block not found.",
                "No se ha encontrado el bloque de texto.",
            ),
            "Annotation invalide." => ("Invalid annotation.", "Anotación no válida."),
            "Déplacement invalide." => ("Invalid move.", "Desplazamiento no válido."),
            "Sélection de pages incorrecte." => {
                ("Invalid page selection.", "Selección de páginas no válida.")
            }
            "Cette position dépasse la fin du document." => (
                "This position is past the end of the document.",
                "Esta posición está más allá del final del documento.",
            ),
            "La rotation doit être un multiple de 90°." => (
                "Rotation must be a multiple of 90°.",
                "La rotación debe ser un múltiplo de 90°.",
            ),
            "Position d’insertion incorrecte." => (
                "Invalid insertion position.",
                "Posición de inserción no válida.",
            ),
            "Ce PDF interdit la copie de ses pages." => (
                "This PDF does not allow its pages to be copied.",
                "Este PDF no permite copiar sus páginas.",
            ),
            "Trop de pages à ajouter." => (
                "Too many pages to add.",
                "Hay demasiadas páginas para añadir.",
            ),
            "Les permissions de ce PDF interdisent l’extraction." => (
                "This PDF's permissions do not allow extraction.",
                "Los permisos de este PDF no permiten extraer páginas.",
            ),
            "Indiquez des pages comme 1-3, 5, 8." => (
                "Enter page numbers such as 1-3, 5, 8.",
                "Indica las páginas, por ejemplo, 1-3, 5, 8.",
            ),
            "Indiquez les pages à imprimer." => (
                "Specify the pages to print.",
                "Indica las páginas que quieres imprimir.",
            ),
            "Le début d’une plage doit précéder sa fin." => (
                "The first page of a range must come before the last.",
                "La primera página de un intervalo debe ser anterior a la última.",
            ),
            "Les permissions de ce PDF interdisent l’impression." => (
                "This PDF's permissions do not allow printing.",
                "Los permisos de este PDF no permiten imprimirlo.",
            ),
            "Plage de pages incorrecte." => {
                ("Invalid page range.", "Intervalo de páginas no válido.")
            }
            "Dimensions d’image non prises en charge pour la reconnaissance." => (
                "Image size not supported for text recognition.",
                "El tamaño de la imagen no es compatible con el reconocimiento de texto.",
            ),
            "Aucun texte lisible n’a été reconnu dans cette image. Essayez une image plus nette." => {
                (
                    "No readable text was found in this image. Try a sharper image.",
                    "No se ha encontrado texto legible en la imagen. Prueba con una imagen más nítida.",
                )
            }
            "La reconnaissance locale nécessite Windows 10 ou 11." => (
                "Local text recognition requires Windows 10 or 11.",
                "El reconocimiento de texto local requiere Windows 10 u 11.",
            ),
            "Ce PDF n’autorise pas l’exportation de son contenu." => (
                "This PDF does not allow its contents to be exported.",
                "Este PDF no permite exportar su contenido.",
            ),
            "Export annulé." => ("Export canceled.", "Exportación cancelada."),
            "Ce PDF n’autorise pas la copie." => (
                "This PDF does not allow copying.",
                "Este PDF no permite copiar su contenido.",
            ),
            "Sélectionnez une image à copier." => (
                "Select an image to copy.",
                "Selecciona una imagen para copiarla.",
            ),
            "Position de collage invalide." => {
                ("Invalid paste position.", "Posición de pegado no válida.")
            }
            "Image vide." => ("Empty image.", "Imagen vacía."),
            "Image invalide." => ("Invalid image.", "Imagen no válida."),
            "Image collée introuvable." => (
                "Pasted image not found.",
                "No se ha encontrado la imagen pegada.",
            ),
            "Sélectionnez un bloc de texte à copier." => (
                "Select a text block to copy.",
                "Selecciona un bloque de texto para copiarlo.",
            ),
            "Une police source est introuvable. Aucun bloc copié." => (
                "A source font was not found. No block was copied.",
                "No se ha encontrado una fuente de origen. No se ha copiado ningún bloque.",
            ),
            "Le bloc à coller est invalide." => (
                "The block to paste is invalid.",
                "El bloque que quieres pegar no es válido.",
            ),
            "Le collage d’un bloc à styles multiples sur une page tournée n’est pas encore pris en charge. Remettez cette page à l’endroit dans Pages avant de coller. Aucun changement appliqué." => {
                (
                    "Pasting a block with multiple styles on a rotated page is not supported yet. Rotate the page upright in Pages before pasting. No changes were made.",
                    "Aún no se pueden pegar bloques con varios estilos en una página girada. Pon la página en posición vertical en Páginas antes de pegar. No se ha aplicado ningún cambio.",
                )
            }
            "La police du bloc ne peut pas être transférée." => (
                "The block's font cannot be transferred.",
                "No se puede transferir la fuente del bloque.",
            ),
            "Flux graphique non pris en charge." => (
                "Unsupported graphics stream.",
                "Flujo gráfico no compatible.",
            ),
            "Les dimensions ou le style du dessin sont invalides." => (
                "The drawing size or style is invalid.",
                "El tamaño o el estilo del dibujo no es válido.",
            ),
            "Flux de dessin introuvable." => (
                "Drawing stream not found.",
                "No se ha encontrado el flujo del dibujo.",
            ),
            "Dessin introuvable." => ("Drawing not found.", "No se ha encontrado el dibujo."),
            "Le trait sélectionné n’existe plus." => (
                "The selected stroke no longer exists.",
                "El trazo seleccionado ya no existe.",
            ),
            "Dessin invalide." => ("Invalid drawing.", "Dibujo no válido."),
            "Le dessin sélectionné n’existe plus." => (
                "The selected drawing no longer exists.",
                "El dibujo seleccionado ya no existe.",
            ),
            "Ce tracé a une transformation non inversible." => (
                "This path has a transformation that cannot be reversed.",
                "Este trazado tiene una transformación que no se puede invertir.",
            ),
            "Ce tableau contient du texte déjà remis en forme. Déplacez ses éléments séparément pour conserver cette mise en forme." => {
                (
                    "This table contains reformatted text. Move its elements individually to retain the formatting.",
                    "Esta tabla contiene texto con formato modificado. Mueve sus elementos por separado para conservar el formato.",
                )
            }
            "Ce dessin n’est pas un rectangle ou un tableau." => (
                "This drawing is not a rectangle or a table.",
                "Este dibujo no es un rectángulo ni una tabla.",
            ),
            "Ouverture impossible (document éventuellement protégé) : " => (
                "Could not open the PDF (it may be protected): ",
                "No se ha podido abrir el PDF (puede estar protegido): ",
            ),
            "Suppression refusée pour préserver le document : " => (
                "Deletion was blocked to preserve the document: ",
                "Se ha bloqueado la eliminación para conservar el documento: ",
            ),
            "Déplacement refusé pour préserver le contenu : " => (
                "The move was blocked to preserve the content: ",
                "Se ha bloqueado el desplazamiento para conservar el contenido: ",
            ),
            "Police non incorporable : " => (
                "Could not embed the font: ",
                "No se ha podido incrustar la fuente: ",
            ),
            "Police incomplète : " => ("Incomplete font: ", "Fuente incompleta: "),
            "Enregistrement impossible : " => ("Could not save: ", "No se ha podido guardar: "),
            "Sélection limitée sur cette page : " => (
                "Selection is limited on this page: ",
                "La selección está limitada en esta página: ",
            ),
            "L’ouverture s’est interrompue." => (
                "Opening was interrupted.",
                "Se ha interrumpido la apertura.",
            ),
            "L’enregistrement s’est interrompu. La copie de récupération est conservée." => {
                (
                    "Saving was interrupted. The recovery copy was kept.",
                    "Se ha interrumpido el guardado. Se ha conservado la copia de recuperación.",
                )
            }
            "Un enregistrement est déjà en cours." => (
                "A save is already in progress.",
                "Ya se está guardando un documento.",
            ),
            "Vos copies de travail sont conservées sur cet ordinateur." => (
                "Your working copies are kept on this computer.",
                "Tus copias de trabajo se guardan en este equipo.",
            ),
            "Document récupéré.pdf" => ("Recovered document.pdf", "Documento recuperado.pdf"),
            "Brouillon de saisie récupéré" => {
                ("Recovered draft text", "Borrador de texto recuperado")
            }
            "Ce texte n’avait pas encore été validé. Copiez-le pour le replacer dans le PDF." => {
                (
                    "This text had not been applied yet. Copy it to put it back in the PDF.",
                    "Este texto aún no se había aplicado. Cópialo para volver a colocarlo en el PDF.",
                )
            }
            "Copier le brouillon" => ("Copy the draft", "Copiar el borrador"),
            "J’ai récupéré ce texte" => {
                ("I have recovered this text", "Ya he recuperado el texto")
            }
            "Reprendre" => ("Recover", "Recuperar"),
            "Quitter le plein écran · Échap" => {
                ("Exit full screen · Esc", "Salir de pantalla completa · Esc")
            }
            "Document récupéré indisponible" => (
                "Recovered document unavailable",
                "El documento recuperado no está disponible",
            ),
            "Les réglages du brouillon sont invalides. Le texte reste disponible." => (
                "The draft settings are invalid. The text is still available.",
                "Los ajustes del borrador no son válidos. El texto sigue disponible.",
            ),
            "Le PDF est récupéré, mais le brouillon n’a pas pu être replacé : " => (
                "The PDF was recovered, but the draft could not be restored: ",
                "Se ha recuperado el PDF, pero no se ha podido restaurar el borrador: ",
            ),
            "Rogner" => ("Crop", "Recortar"),
            "Dissocier le schéma" => ("Ungroup the diagram", "Desagrupar el diagrama"),
            "Position" => ("Position", "Posición"),
            "Ajouter un ou plusieurs PDF à la fin" => {
                ("Append one or more PDFs", "Añadir uno o más PDF al final")
            }
            "Copier dans" => ("Copy to", "Copiar en"),
            "La taille est appliquée pour cette session, mais sa mémorisation a échoué. Vérifiez l’accès au dossier de préférences." => {
                (
                    "The interface size changed for this session, but could not be saved. Check access to the preferences folder.",
                    "El tamaño de la interfaz ha cambiado para esta sesión, pero no se ha podido guardar. Comprueba el acceso a la carpeta de preferencias.",
                )
            }
            "Recherche des imprimantes…" => ("Finding printers…", "Buscando impresoras…"),
            "La recherche des imprimantes s’est interrompue." => (
                "The printer search was interrupted.",
                "Se ha interrumpido la búsqueda de impresoras.",
            ),
            "L’opération d’impression s’est interrompue." => (
                "Printing was interrupted.",
                "Se ha interrumpido la impresión.",
            ),
            "Document transmis à l’imprimante : " => (
                "Document sent to the printer: ",
                "Documento enviado a la impresora: ",
            ),
            "L’impression a échoué : " => ("Printing failed: ", "No se ha podido imprimir: "),
            "Une opération d’impression est déjà en cours." => (
                "A print job is already in progress.",
                "Ya hay una impresión en curso.",
            ),
            "Aucune imprimante Windows disponible." => (
                "No Windows printer is available.",
                "No hay impresoras de Windows disponibles.",
            ),
            "Envoi à l’imprimante…" => ("Sending to the printer…", "Enviando a la impresora…"),
            "Le service d’impression n’a pas pu traiter le document." => (
                "The print service could not process the document.",
                "El servicio de impresión no ha podido procesar el documento.",
            ),
            "par défaut" => ("default", "predeterminada"),
            "Une partie du contenu de cette page n’a pas pu être rendue." => (
                "Part of this page could not be rendered.",
                "No se ha podido mostrar parte de esta página.",
            ),
            "Annuler la reconnaissance" => ("Cancel", "Cancelar"),
            "Taille du texte" => ("Size", "Tamaño"),
            "Le document a changé. Relancez la reconnaissance sur l’image souhaitée." => (
                "The document has changed. Run text recognition again on the intended image.",
                "El documento ha cambiado. Vuelve a ejecutar el reconocimiento en la imagen deseada.",
            ),
            "Reconnaissance du texte…" => ("Recognizing text…", "Reconociendo texto…"),
            "Reconnaissance de l’image, hors ligne…" => (
                "Recognizing the image offline…",
                "Reconociendo la imagen sin conexión…",
            ),
            "Image suivante" => ("Next image", "Imagen siguiente"),
            "Créer les blocs modifiables" => ("Create editable blocks", "Crear bloques editables"),
            "Valider et continuer" => ("Apply and continue", "Aplicar y continuar"),
            "Aucun document." => ("No document.", "No hay ningún documento."),
            "Cette sélection n’est pas une image." => (
                "The selection is not an image.",
                "La selección no es una imagen.",
            ),
            "Aperçu incomplet." => ("Incomplete preview.", "Vista previa incompleta."),
            "Aucun bloc reconnu." => ("No blocks recognized.", "No se reconoció ningún bloque."),
            "L’image est trop petite ou se trouve hors de la page." => (
                "The image is too small or is outside the page.",
                "La imagen es demasiado pequeña o está fuera de la página.",
            ),
            "Dimensions de page non prises en charge." => (
                "Unsupported page dimensions.",
                "Dimensiones de página no compatibles.",
            ),
            "Image de reconnaissance invalide." => (
                "Invalid image for text recognition.",
                "Imagen no válida para el reconocimiento de texto.",
            ),
            "La reconnaissance Windows n’est pas disponible. Vérifiez qu’une langue de reconnaissance est installée dans les paramètres Windows. Aucun changement appliqué." => {
                (
                    "Windows text recognition is unavailable. Check that a recognition language is installed in Windows settings. No changes were made.",
                    "El reconocimiento de texto de Windows no está disponible. Comprueba en la configuración de Windows que haya un idioma de reconocimiento instalado. No se aplicaron cambios.",
                )
            }
            "Exporter en {format}" => ("Export to {format}", "Exportar a {format}"),
            "Document créé :" => ("Document created:", "Documento creado:"),
            "Export impossible :" => ("Could not export:", "No se pudo exportar:"),
            "Conversion : page {current} sur {total}" => (
                "Converting: page {current} of {total}",
                "Convirtiendo: página {current} de {total}",
            ),
            "L’export s’est interrompu. Le PDF est conservé." => (
                "Export was interrupted. The PDF was not changed.",
                "La exportación se interrumpió. El PDF no se modificó.",
            ),
            "Annulation en cours…" => ("Canceling…", "Cancelando…"),
            "Préparation de l’export…" => ("Preparing export…", "Preparando la exportación…"),
            "Finalisation du document…" => ("Finalizing document…", "Finalizando el documento…"),
            "Annuler l’export" => ("Cancel export", "Cancelar exportación"),
            "L’export s’est interrompu." => {
                ("Export was interrupted.", "La exportación se interrumpió.")
            }
            "L’ajout de pages a été interrompu. Le document est conservé." => (
                "Adding pages was interrupted. The document was not changed.",
                "Se interrumpió la adición de páginas. El documento no se modificó.",
            ),
            "Le document a été fermé." => ("The document was closed.", "Se cerró el documento."),
            "L’ensemble des PDF dépasse 256 Mio ; ajoutez-les en plusieurs opérations." => (
                "The PDFs exceed 256 MiB in total. Add them in smaller batches.",
                "El conjunto de PDF supera los 256 MiB. Añádelos en grupos más pequeños.",
            ),
            "Le caractère « {character} » ne peut pas encore être écrit dans cette zone. Corrigez-le dans l’aperçu ; l’image est conservée." => {
                (
                    "The character “{character}” cannot be written in this region yet. Fix it in the preview; the image was not changed.",
                    "Aún no se puede escribir el carácter «{character}» en esta zona. Corrígelo en la vista previa; la imagen no se modificó.",
                )
            }
            "Police" => ("Font", "Fuente"),
            "Rechercher une police…" => ("Find a font…", "Buscar una fuente…"),
            "Gras · Ctrl+B" => ("Bold · Ctrl+B", "Negrita · Ctrl+B"),
            "Italique · Ctrl+I" => ("Italic · Ctrl+I", "Cursiva · Ctrl+I"),
            "Souligner · Ctrl+U" => ("Underline · Ctrl+U", "Subrayar · Ctrl+U"),
            "Barrer" => ("Strikethrough", "Tachar"),
            "Exposant · x²" => ("Superscript · x²", "Superíndice · x²"),
            "Indice · H₂O" => ("Subscript · H₂O", "Subíndice · H₂O"),
            "Couleur du texte" => ("Text color", "Color del texto"),
            "Surligner les caractères sélectionnés" => (
                "Highlight selected characters",
                "Resaltar los caracteres seleccionados",
            ),
            "Couleur du surlignage" => ("Highlight color", "Color de resaltado"),
            "Alignement du bloc" => ("Block alignment", "Alineación del bloque"),
            "Aligner à gauche" => ("Align left", "Alinear a la izquierda"),
            "Centrer" => ("Center", "Centrar"),
            "Aligner à droite" => ("Align right", "Alinear a la derecha"),
            "Justifier" => ("Justify", "Justificar"),
            "Puces" => ("Bullets", "Viñetas"),
            "Interligne" => ("Line spacing", "Interlineado"),
            "Noir" => ("Black", "Negro"),
            "Gris" => ("Gray", "Gris"),
            "Bleu" => ("Blue", "Azul"),
            "Violet" => ("Purple", "Morado"),
            "Rose" => ("Pink", "Rosa"),
            "Rouge" => ("Red", "Rojo"),
            "Orange" => ("Orange", "Naranja"),
            "Vert" => ("Green", "Verde"),
            "Turquoise" => ("Turquoise", "Turquesa"),
            "Brun" => ("Brown", "Marrón"),
            "Jaune" => ("Yellow", "Amarillo"),
            "Blanc" => ("White", "Blanco"),
            "Personnalisée" => ("Custom", "Personalizado"),
            "Autre" => ("Custom", "Personalizado"),
            "Autre taille de police" => ("Custom font size", "Tamaño de fuente personalizado"),
            "Choisir une taille de police" => ("Choose a font size", "Elegir un tamaño de fuente"),
            "D’origine" => ("Original", "Original"),
            "Autre interligne" => ("Custom line spacing", "Interlineado personalizado"),
            "Choisir un interligne" => ("Choose line spacing", "Elegir el interlineado"),
            " — Gras italique" => (" — Bold italic", " — Negrita cursiva"),
            " — Gras" => (" — Bold", " — Negrita"),
            " — Italique" => (" — Italic", " — Cursiva"),
            "Police indisponible." => ("Font unavailable.", "Fuente no disponible."),
            "Commentaires" => ("Comments", "Comentarios"),
            "Page {page}" => ("Page {page}", "Página {page}"),
            "Écrivez votre commentaire…" => ("Write your comment…", "Escribe tu comentario…"),
            "Valider" => ("Apply", "Aplicar"),
            "Cliquez dans la page pour ajouter une note." => (
                "Click the page to add a note.",
                "Haz clic en la página para añadir una nota.",
            ),
            "Nouvelle note" => ("New note", "Nueva nota"),
            "L’image a changé. Sélectionnez-la de nouveau." => (
                "The image has changed. Select it again.",
                "La imagen ha cambiado. Vuelve a seleccionarla.",
            ),
            "Rogner l’image" => ("Crop image", "Recortar imagen"),
            "Gauche" => ("Left", "Izquierda"),
            "Haut" => ("Top", "Arriba"),
            "Droite" => ("Right", "Derecha"),
            "Bas" => ("Bottom", "Abajo"),
            "Rognage Gauche" => ("Crop from left", "Recortar desde la izquierda"),
            "Rognage Haut" => ("Crop from top", "Recortar desde arriba"),
            "Rognage Droite" => ("Crop from right", "Recortar desde la derecha"),
            "Rognage Bas" => ("Crop from bottom", "Recortar desde abajo"),
            "Appliquer le rognage" => ("Apply crop", "Aplicar recorte"),
            "Annuler le rognage" => ("Cancel crop", "Cancelar recorte"),
            "Choisir une épaisseur" => ("Choose a stroke width", "Elegir un grosor de trazo"),
            "Choisir un type de trait" => ("Choose a line style", "Elegir un tipo de línea"),
            "Continu" => ("Solid", "Continuo"),
            "Tirets" => ("Dashed", "A rayas"),
            "Pointillés" => ("Dotted", "Punteado"),
            "Tirets et points" => ("Dash-dot", "Raya y punto"),
            "Tirets longs" => ("Long dashes", "Rayas largas"),
            "Double" => ("Double", "Doble"),
            "Style d’origine" => ("Original style", "Estilo original"),
            "Fermer le dessin" => ("Close drawing tools", "Cerrar las herramientas de dibujo"),
            "Sélectionner un tracé" => ("Select a drawing", "Seleccionar un trazado"),
            "Trait" => ("Line", "Línea"),
            "Cercle" => ("Circle", "Círculo"),
            "Carré" => ("Square", "Cuadrado"),
            "Rectangle" => ("Rectangle", "Rectángulo"),
            "Tableau" => ("Table", "Tabla"),
            "Tout sélectionner" => ("Select all", "Seleccionar todo"),
            "Sélectionner le tableau" => ("Select table", "Seleccionar la tabla"),
            "Couleur du fond" => ("Fill color", "Color de relleno"),
            "Couleur du trait" => ("Stroke color", "Color del trazo"),
            "Épaisseur" => ("Stroke width", "Grosor"),
            "Type de trait" => ("Line style", "Tipo de línea"),
            "Lignes" => ("Rows", "Filas"),
            "Colonnes" => ("Columns", "Columnas"),
            "Longueur" => ("Length", "Longitud"),
            "Modifier les traits séparément" => {
                ("Edit strokes separately", "Editar los trazos por separado")
            }
            "{count} élément(s) sélectionné(s)" => (
                "Selected items: {count}",
                "Elementos seleccionados: {count}",
            ),
            "Supprimer le tableau" => ("Delete table", "Eliminar la tabla"),
            "Supprimer la sélection" => ("Delete selection", "Eliminar la selección"),
            "Ajouter des PDF" => ("Append PDFs", "Añadir PDF"),
            "Précédent" => ("Previous", "Anterior"),
            "Enregistrer sous" => ("Save as", "Guardar como"),
            "Gras" => ("Bold", "Negrita"),
            "Italique" => ("Italic", "Cursiva"),
            "Souligner" => ("Underline", "Subrayar"),
            "Exposant" => ("Superscript", "Superíndice"),
            "Indice" => ("Subscript", "Subíndice"),
            "Copier" => ("Copy", "Copiar"),
            "Couper" => ("Cut", "Cortar"),
            "Coller" => ("Paste", "Pegar"),
            "Suppr" => ("Delete", "Supr"),
            "Document absent." => ("No document is open.", "No hay ningún documento abierto."),
            "Dossier des préférences introuvable." => (
                "Preferences folder not found.",
                "No se ha encontrado la carpeta de preferencias.",
            ),
            "Recherche annulée." => ("Search canceled.", "Búsqueda cancelada."),
            "Élément introuvable." => ("Item not found.", "No se ha encontrado el elemento."),
            _ => return french,
        };
        match self {
            Self::French => french,
            Self::English | Self::Italian | Self::German => english,
            Self::Spanish => spanish,
        }
    }

    /// Translate known PDFnorris diagnostics at display time without modifying the
    /// engine's existing error contract, a file name, or any native error detail.
    pub(super) fn diagnostic(self, original: &str) -> String {
        self.diagnostic_with_depth(original, 4)
    }

    fn diagnostic_with_depth(self, original: &str, depth: u8) -> String {
        if self == Self::French || depth == 0 {
            return original.to_owned();
        }
        for prefix in [
            "Ouverture impossible (document éventuellement protégé) : ",
            "Suppression refusée pour préserver le document : ",
            "Déplacement refusé pour préserver le contenu : ",
            "Police non incorporable : ",
            "Police incomplète : ",
            "Enregistrement impossible : ",
            "Le PDF est récupéré, mais le brouillon n’a pas pu être replacé : ",
            "Document transmis à l’imprimante : ",
            "L’impression a échoué : ",
            "Sélection limitée sur cette page : ",
        ] {
            if let Some(detail) = original.strip_prefix(prefix) {
                return format!(
                    "{}{}",
                    self.text(prefix),
                    self.diagnostic_with_depth(detail, depth - 1)
                );
            }
        }
        self.text(original).to_owned()
    }

    pub(super) fn search_count(self, count: usize) -> String {
        match (self, count) {
            (Self::French, _) => format!("{count} résultat(s)"),
            (Self::English, 1) => "1 result".into(),
            (Self::English, _) => format!("{count} results"),
            (Self::Spanish, 1) => "1 resultado".into(),
            (Self::Spanish, _) => format!("{count} resultados"),
            (Self::Italian, 1) => "1 risultato".into(),
            (Self::Italian, _) => format!("{count} risultati"),
            (Self::German, 1) => "1 Ergebnis".into(),
            (Self::German, _) => format!("{count} Ergebnisse"),
        }
    }

    pub(super) fn cancel(self) -> &'static str {
        match self {
            Self::French => "Annuler",
            Self::English => "Cancel",
            Self::Spanish => "Cancelar",
            Self::Italian => "Annulla",
            Self::German => "Abbrechen",
        }
    }

    pub(super) fn page_drag_count(self, count: usize, copy: bool) -> String {
        match (self, count, copy) {
            (Self::French, _, true) => format!("Copier {count} page(s)"),
            (Self::French, _, false) => format!("{count} page(s)"),
            (Self::English, 1, true) => "Copy 1 page".into(),
            (Self::English, _, true) => format!("Copy {count} pages"),
            (Self::English, 1, false) => "1 page".into(),
            (Self::English, _, false) => format!("{count} pages"),
            (Self::Spanish, 1, true) => "Copiar 1 página".into(),
            (Self::Spanish, _, true) => format!("Copiar {count} páginas"),
            (Self::Spanish, 1, false) => "1 página".into(),
            (Self::Spanish, _, false) => format!("{count} páginas"),
            (Self::Italian, 1, true) => "Copia 1 pagina".into(),
            (Self::Italian, _, true) => format!("Copia {count} pagine"),
            (Self::Italian, 1, false) => "1 pagina".into(),
            (Self::Italian, _, false) => format!("{count} pagine"),
            (Self::German, 1, true) => "1 Seite kopieren".into(),
            (Self::German, _, true) => format!("{count} Seiten kopieren"),
            (Self::German, 1, false) => "1 Seite".into(),
            (Self::German, _, false) => format!("{count} Seiten"),
        }
    }

    pub(super) fn page_selection_count(self, count: usize) -> String {
        match self {
            Self::French => format!("{count} pages sélectionnées"),
            Self::English => format!("{count} pages selected"),
            Self::Spanish => format!("{count} páginas seleccionadas"),
            Self::Italian => format!("{count} pagine selezionate"),
            Self::German => format!("{count} ausgewählte Seiten"),
        }
    }

    pub(super) fn close_document(self, name: &str) -> String {
        match self {
            Self::French => format!("Fermer {name}"),
            Self::English => format!("Close {name}"),
            Self::Spanish => format!("Cerrar {name}"),
            Self::Italian => format!("Chiudi {name}"),
            Self::German => format!("{name} schließen"),
        }
    }

    fn flag(self) -> egui::Image<'static> {
        // Sample only the fabric inside each 96 px keycap, leaving the
        // rounded corners transparent over the menu's hover/selection fill.
        let (source, left, right) = match self {
            Self::French => (
                egui::include_image!("../../assets/impact/flag-fr.png"),
                15.,
                82.,
            ),
            Self::English => (
                egui::include_image!("../../assets/impact/flag-en.png"),
                13.,
                84.,
            ),
            Self::Spanish => (
                egui::include_image!("../../assets/impact/flag-es.png"),
                13.,
                84.,
            ),
            Self::Italian => (
                egui::include_image!("../../assets/impact/flag-it.png"),
                13.,
                84.,
            ),
            Self::German => (
                egui::include_image!("../../assets/impact/flag-de.png"),
                13.,
                83.,
            ),
        };
        egui::Image::new(source)
            .uv(egui::Rect::from_min_max(
                egui::pos2(left / 96., 23. / 96.),
                egui::pos2(right / 96., 75. / 96.),
            ))
            .maintain_aspect_ratio(false)
            .fit_to_exact_size(Vec2::new(24., 16.))
            .corner_radius(3.)
    }

    fn name(self) -> &'static str {
        match self {
            Self::French => "Français",
            Self::English => "English",
            Self::Spanish => "Español",
            Self::Italian => "Italiano",
            Self::German => "Deutsch",
        }
    }
}

pub(super) fn load(path: &std::path::Path) -> Option<Locale> {
    use std::io::Read;
    let mut bytes = Vec::new();
    std::fs::File::open(path)
        .ok()?
        .take(257)
        .read_to_end(&mut bytes)
        .ok()?;
    if bytes.len() > 256 {
        return None;
    }
    serde_json::from_slice(&bytes).ok()
}

impl App {
    pub(super) fn language_button(&mut self, ui: &mut egui::Ui) {
        let old_locale = self.locale;
        let label = old_locale.text("Paramètres");
        let response = icons::button(ui, Icon::Globe, label, false, true, 30.).on_hover_text(label);
        egui::Popup::menu(&response).show(|ui| {
            ui.set_min_width(182.);
            for locale in Locale::ALL {
                let image = locale.flag();
                if ui
                    .add(
                        egui::Button::image_and_text(image, locale.name())
                            .selected(old_locale == locale)
                            .corner_radius(6.)
                            .min_size(Vec2::new(182., 30.)),
                    )
                    .clicked()
                {
                    self.locale = locale;
                    ui.close();
                }
            }
        });
        if old_locale != self.locale {
            ui.ctx().request_repaint();
            if let Some(path) = &self.language_preferences {
                let saved = path.parent().is_some_and(|parent| {
                    std::fs::create_dir_all(parent).is_ok()
                        && serde_json::to_vec(&self.locale)
                            .is_ok_and(|bytes| pdfnorris::files::atomic_write(path, &bytes).is_ok())
                });
                if !saved {
                    self.message = Some(self.locale.text(
                        "La langue a changé pour cette session, mais n’a pas pu être enregistrée.",
                    ).into());
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn localizes_labels_and_leaves_document_names_untouched() {
        assert_eq!(Locale::default().text("Lecture"), "Lecture");
        assert_eq!(Locale::English.text("Lecture"), "Read");
        assert_eq!(Locale::Spanish.text("Pages"), "Páginas");
        assert_eq!(Locale::English.text("Unknown"), "Unknown");
        assert_eq!(
            Locale::Spanish.close_document("Cours.pdf"),
            "Cerrar Cours.pdf"
        );
    }

    #[test]
    fn diagnostic_translates_known_prefixes_but_preserves_native_details() {
        assert_eq!(
            Locale::English.diagnostic("Enregistrement impossible : Page introuvable."),
            "Could not save: Page not found."
        );
        assert_eq!(
            Locale::Spanish.diagnostic("Enregistrement impossible : cours-épreuve.pdf"),
            "No se ha podido guardar: cours-épreuve.pdf"
        );
    }

    #[test]
    fn accepts_saved_locale_and_ignores_invalid_preferences() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("language.json");
        assert_eq!(load(&path), None);
        for locale in Locale::ALL {
            std::fs::write(&path, serde_json::to_vec(&locale).unwrap()).unwrap();
            assert_eq!(load(&path), Some(locale));
        }
        std::fs::write(&path, b"not-json").unwrap();
        assert_eq!(load(&path), None);
        std::fs::write(&path, vec![b' '; 257]).unwrap();
        assert_eq!(load(&path), None);
    }
}
