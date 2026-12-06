use super::*;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(super) enum Locale {
    #[default]
    French,
    English,
    Spanish,
}

impl Locale {
    const ALL: [Self; 3] = [Self::French, Self::English, Self::Spanish];

    pub(super) fn text(self, french: &'static str) -> &'static str {
        if self == Self::French {
            return french;
        }
        let (english, spanish) = match french {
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
            _ => return french,
        };
        match self {
            Self::French => french,
            Self::English => english,
            Self::Spanish => spanish,
        }
    }

    pub(super) fn close_document(self, name: &str) -> String {
        match self {
            Self::French => format!("Fermer {name}"),
            Self::English => format!("Close {name}"),
            Self::Spanish => format!("Cerrar {name}"),
        }
    }

    fn name(self) -> &'static str {
        match self {
            Self::French => "Français",
            Self::English => "English",
            Self::Spanish => "Español",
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
    pub(super) fn language_controls(&mut self, ui: &mut egui::Ui) {
        let old_locale = self.locale;
        ui.label(old_locale.text("Langue de l’interface"));
        ui.horizontal_wrapped(|ui| {
            for locale in Locale::ALL {
                if ui
                    .selectable_label(old_locale == locale, locale.name())
                    .clicked()
                {
                    self.locale = locale;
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
