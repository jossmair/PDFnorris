pub(super) fn southern_and_german(french: &str) -> Option<(&'static str, &'static str)> {
    Some(match french {
        "Sélection" => ("Selezione", "Auswahl"),
        "Tourner à gauche" => ("Ruota a sinistra", "Nach links drehen"),
        "Tourner à droite" => ("Ruota a destra", "Nach rechts drehen"),
        "Diminuer la rotation de 1°" => ("Riduci la rotazione di 1°", "Drehung um 1° verringern"),
        "Augmenter la rotation de 1°" => ("Aumenta la rotazione di 1°", "Drehung um 1° erhöhen"),
        "Angle de rotation" => ("Angolo di rotazione", "Drehwinkel"),
        "Original" => ("Originale", "Original"),
        "Rotation" => ("Rotazione", "Drehung"),
        "Paramètres" => ("Impostazioni", "Einstellungen"),
        "Langue de l’interface" => ("Lingua dell’interfaccia", "Sprache der Benutzeroberfläche"),
        "La langue n’a pas pu être mémorisée." => (
            "Impossibile salvare la lingua.",
            "Die Sprache konnte nicht gespeichert werden.",
        ),
        "Lecture" => ("Lettura", "Lesen"),
        "Modifier" => ("Modifica", "Bearbeiten"),
        "Pages" => ("Pagine", "Seiten"),
        "Aide et réglages · F1" => ("Aiuto e impostazioni · F1", "Hilfe und Einstellungen · F1"),
        "Fermer la fenêtre" => ("Chiudi finestra", "Fenster schließen"),
        "Agrandir la fenêtre" => ("Ingrandisci finestra", "Fenster maximieren"),
        "Réduire la fenêtre" => ("Riduci a icona", "Fenster minimieren"),
        "Masquer les miniatures" => ("Nascondi miniature", "Miniaturansichten ausblenden"),
        "Afficher les miniatures" => ("Mostra miniature", "Miniaturansichten anzeigen"),
        "Ouvrir un document PDF" => ("Apri un documento PDF", "PDF-Dokument öffnen"),
        "Glissez votre PDF dans cette fenêtre ou choisissez un fichier." => (
            "Trascina qui il PDF o scegli un file.",
            "PDF hierher ziehen oder eine Datei auswählen.",
        ),
        "Choisir un fichier…" => ("Scegli un file…", "Datei auswählen…"),
        "Ouvrir · Ctrl+O" => ("Apri · Ctrl+O", "Öffnen · Strg+O"),
        "Enregistrer · Ctrl+S" => ("Salva · Ctrl+S", "Speichern · Strg+S"),
        "Imprimer · Ctrl+P" => ("Stampa · Ctrl+P", "Drucken · Strg+P"),
        "Enregistrer sous · Ctrl+Maj+S" => (
            "Salva con nome · Ctrl+Maiusc+S",
            "Speichern unter · Strg+Umschalt+S",
        ),
        "Sélectionner" => ("Seleziona", "Auswählen"),
        "Main · déplacer la vue" => ("Mano · sposta la vista", "Hand · Ansicht verschieben"),
        "Surligner" => ("Evidenzia", "Hervorheben"),
        "Commentaire" => ("Commento", "Kommentar"),
        "Modifier le texte" => ("Modifica testo", "Text bearbeiten"),
        "Déplacer" => ("Sposta", "Verschieben"),
        "Insérer du texte" => ("Inserisci testo", "Text einfügen"),
        "Insérer une image" => ("Inserisci immagine", "Bild einfügen"),
        "Dessin" => ("Disegno", "Zeichnen"),
        "Ajouter une page blanche" => ("Aggiungi pagina vuota", "Leere Seite hinzufügen"),
        "Annuler · Ctrl+Z" => ("Annulla · Ctrl+Z", "Rückgängig · Strg+Z"),
        "Rétablir · Ctrl+Y" => ("Ripeti · Ctrl+Y", "Wiederholen · Strg+Y"),
        "Rechercher · Ctrl+F" => ("Cerca · Ctrl+F", "Suchen · Strg+F"),
        "Exporter en DOCX ou ODT" => ("Esporta in DOCX o ODT", "Als DOCX oder ODT exportieren"),
        "Aller à la page" => ("Vai alla pagina", "Zur Seite wechseln"),
        "Numéro de page" => ("Numero di pagina", "Seitennummer"),
        "Page précédente" => ("Pagina precedente", "Vorherige Seite"),
        "Page suivante" => ("Pagina successiva", "Nächste Seite"),
        "Réduire le zoom" => ("Riduci zoom", "Verkleinern"),
        "Augmenter le zoom" => ("Aumenta zoom", "Vergrößern"),
        "Adapter à la largeur" => ("Adatta alla larghezza", "An Breite anpassen"),
        "Page entière" => ("Pagina intera", "Ganze Seite"),
        "Lecture plein écran · F11" => {
            ("Lettura a schermo intero · F11", "Vollbild-Lesemodus · F11")
        }
        "Police" => ("Carattere", "Schriftart"),
        "Taille" => ("Dimensione", "Größe"),
        "Couleur du texte" => ("Colore del testo", "Textfarbe"),
        "Alignement du bloc" => ("Allineamento del blocco", "Blockausrichtung"),
        "Interligne" => ("Interlinea", "Zeilenabstand"),
        "Personnalisée" => ("Personalizzato", "Benutzerdefiniert"),
        "Barre de titre" => ("Barra del titolo", "Titelleiste"),
        "Aucun PDF ne lui résiste." => {
            ("Nessun PDF gli resiste.", "Kein PDF kann ihm widerstehen.")
        }
        "Les bons gestes, à portée de main." => (
            "Gli strumenti essenziali a portata di mano.",
            "Die wichtigsten Werkzeuge griffbereit.",
        ),
        "Fermer l’aide" => ("Chiudi la guida", "Hilfe schließen"),
        "MODIFIER VOTRE DOCUMENT" => ("MODIFICARE IL DOCUMENTO", "DOKUMENT BEARBEITEN"),
        "Corriger un texte" => ("Correggere il testo", "Text korrigieren"),
        "Cliquez dans le texte. Double-cliquez une image pour reconnaître son texte." => (
            "Fai clic sul testo. Fai doppio clic su un’immagine per riconoscerne il testo.",
            "Klicken Sie in den Text. Doppelklicken Sie auf ein Bild, um dessen Text zu erkennen.",
        ),
        "Ajouter du texte" => ("Aggiungere testo", "Text hinzufügen"),
        "Glissez pour dessiner le cadre, puis écrivez." => (
            "Trascina per disegnare una casella, poi scrivi.",
            "Ziehen Sie einen Textrahmen auf und schreiben Sie hinein.",
        ),
        "Sélectionner et déplacer" => ("Selezionare e spostare", "Auswählen und verschieben"),
        "Glissez un rectangle autour des objets, puis déplacez la sélection." => (
            "Traccia un rettangolo attorno agli oggetti, poi sposta la selezione.",
            "Ziehen Sie einen Rahmen um die Objekte und verschieben Sie die Auswahl.",
        ),
        "Dessiner et créer un tableau" => (
            "Disegnare e creare una tabella",
            "Zeichnen und Tabellen erstellen",
        ),
        "Choisissez une forme ; sa couleur et son épaisseur se règlent à droite." => (
            "Scegli una forma e imposta colore e spessore a destra.",
            "Wählen Sie eine Form und stellen Sie Farbe und Linienstärke rechts ein.",
        ),
        "LIRE ET ORGANISER" => ("LEGGERE E ORGANIZZARE", "LESEN UND ORGANISIEREN"),
        "Déplacer la vue" => ("Spostare la vista", "Ansicht verschieben"),
        "Avec la main, glissez la page pour parcourir le PDF." => (
            "Usa lo strumento Mano per trascinare la pagina.",
            "Ziehen Sie mit dem Handwerkzeug an der Seite.",
        ),
        "Surligner et commenter" => ("Evidenziare e commentare", "Hervorheben und kommentieren"),
        "Les deux outils sont disponibles en Lecture." => (
            "Entrambi gli strumenti sono nella modalità Lettura.",
            "Beide Werkzeuge sind im Lesemodus verfügbar.",
        ),
        "Réorganiser les pages" => ("Riordinare le pagine", "Seiten neu anordnen"),
        "Lire en plein écran" => ("Leggere a schermo intero", "Im Vollbild lesen"),
        "Ouvrir" => ("Apri", "Öffnen"),
        "Enregistrer" => ("Salva", "Speichern"),
        "Rechercher" => ("Cerca", "Suchen"),
        "Annuler" => ("Annulla", "Abbrechen"),
        "Rétablir" => ("Ripeti", "Wiederholen"),
        "Annuler la modification" => ("Annulla modifica", "Rückgängig"),
        "Reprendre un document" => ("Recupera un documento", "Dokument wiederherstellen"),
        "Confort de lecture" => ("Comfort di lettura", "Lesekomfort"),
        "Normale" => ("Normale", "Normal"),
        "Grande" => ("Grande", "Groß"),
        "Très grande" => ("Molto grande", "Sehr groß"),
        "Enregistrer les modifications ?" => ("Salvare le modifiche?", "Änderungen speichern?"),
        "Vos modifications ne sont pas encore enregistrées." => (
            "Le modifiche non sono ancora state salvate.",
            "Ihre Änderungen wurden noch nicht gespeichert.",
        ),
        "Ne pas enregistrer" => ("Non salvare", "Nicht speichern"),
        "Vos copies de travail sont conservées sur cet ordinateur." => (
            "Le copie di lavoro sono conservate su questo computer.",
            "Arbeitskopien werden auf diesem Computer gespeichert.",
        ),
        "Reprendre" => ("Recupera", "Wiederherstellen"),
        "Fermer" => ("Chiudi", "Schließen"),
        "Brouillon de saisie récupéré" => (
            "Bozza di testo recuperata",
            "Wiederhergestellter Textentwurf",
        ),
        "Copier le brouillon" => ("Copia la bozza", "Entwurf kopieren"),
        "J’ai récupéré ce texte" => ("Fatto", "Fertig"),
        "Afficher le PDF de destination" => ("Mostra il PDF di destinazione", "Ziel-PDF anzeigen"),
        "Annuler l’ajout" => ("Annulla importazione", "Import abbrechen"),
        "Annuler la fermeture" => ("Annulla chiusura", "Schließen abbrechen"),
        "Reconnaissance du texte…" => ("Riconoscimento del testo…", "Text wird erkannt…"),
        "Reconnaissance de l’image, hors ligne…" => (
            "Riconoscimento dell’immagine offline…",
            "Bild wird offline erkannt…",
        ),
        "Image suivante" => ("Immagine successiva", "Nächstes Bild"),
        "Créer les blocs modifiables" => (
            "Crea blocchi di testo modificabili",
            "Bearbeitbare Textblöcke erstellen",
        ),
        "Valider et continuer" => ("Applica e continua", "Anwenden und fortfahren"),
        "Imprimer" => ("Stampa", "Drucken"),
        "Imprimante" => ("Stampante", "Drucker"),
        "Aucune imprimante disponible" => {
            ("Nessuna stampante disponibile", "Kein Drucker verfügbar")
        }
        "par défaut" => ("predefinita", "Standard"),
        "Toutes les pages" => ("Tutte le pagine", "Alle Seiten"),
        "Page actuelle" => ("Pagina corrente", "Aktuelle Seite"),
        "Plage personnalisée" => ("Intervallo personalizzato", "Benutzerdefinierter Bereich"),
        "Ex. : 1-3, 5, 8" => ("Ad es. 1-3, 5, 8", "Z. B. 1-3, 5, 8"),
        "Exemplaires" => ("Copie", "Exemplare"),
        "Nombre d’exemplaires" => ("Numero di copie", "Anzahl der Exemplare"),
        "Couleur" => ("Colore", "Farbe"),
        "Noir et blanc" => ("Bianco e nero", "Schwarzweiß"),
        "Impression" => ("Stampa", "Druck"),
        "Recto uniquement" => ("Solo fronte", "Einseitig"),
        "Recto verso · bord long" => ("Fronte-retro · lato lungo", "Beidseitig · lange Kante"),
        "Recto verso · bord court" => ("Fronte-retro · lato corto", "Beidseitig · kurze Kante"),
        "Adapter à la zone imprimable" => {
            ("Adatta all’area stampabile", "An Druckbereich anpassen")
        }
        "Taille réelle · 100 %" => ("Dimensioni effettive · 100%", "Tatsächliche Größe · 100 %"),
        "Vos modifications sont incluses dans l’impression." => (
            "La stampa include le modifiche.",
            "Ihre Änderungen werden mitgedruckt.",
        ),
        "Recherche…" => ("Ricerca…", "Suche läuft…"),
        "résultat(s)" => ("risultato/i", "Ergebnis(se)"),
        "La langue a changé pour cette session, mais n’a pas pu être enregistrée." => (
            "Lingua cambiata per questa sessione. Impossibile salvare la preferenza.",
            "Sprache für diese Sitzung geändert. Die Einstellung konnte nicht gespeichert werden.",
        ),
        "Annuler la reconnaissance" => ("Annulla il riconoscimento", "Texterkennung abbrechen"),
        "Annuler l’export" => ("Annulla esportazione", "Export abbrechen"),
        "Aperçu incomplet." => ("Anteprima incompleta.", "Vorschau unvollständig."),
        "Aucun bloc reconnu." => ("Nessun blocco riconosciuto.", "Kein Textblock erkannt."),
        "Aucun document." => ("Nessun documento.", "Kein Dokument."),
        "Aucun texte lisible n’a été reconnu dans cette image. Essayez une image plus nette." => {
            (
                "Non è stato riconosciuto testo leggibile. Prova con un’immagine più nitida.",
                "In diesem Bild wurde kein lesbarer Text erkannt. Versuchen Sie ein schärferes Bild.",
            )
        }
        "Aucune imprimante Windows disponible." => (
            "Nessuna stampante Windows disponibile.",
            "Kein Windows-Drucker verfügbar.",
        ),
        "Cette image ne peut pas être isolée proprement." => (
            "Impossibile isolare correttamente l’immagine.",
            "Dieses Bild lässt sich nicht sauber isolieren.",
        ),
        "Cette sélection n’est pas une image." => (
            "La selezione non è un’immagine.",
            "Die Auswahl ist kein Bild.",
        ),
        "Ce bloc est un groupe vectoriel, pas une image à reconnaître." => (
            "Questo blocco è un gruppo vettoriale e non un’immagine da riconoscere.",
            "Dieser Block ist eine Vektorgruppe und kein Bild für die Texterkennung.",
        ),
        "Dimensions de page non prises en charge." => (
            "Dimensioni della pagina non supportate.",
            "Seitengröße wird nicht unterstützt.",
        ),
        "Dimensions d’image non prises en charge pour la reconnaissance." => (
            "Dimensioni dell’immagine non supportate per il riconoscimento.",
            "Bildabmessungen werden von der Texterkennung nicht unterstützt.",
        ),
        "Image de reconnaissance invalide." => (
            "Immagine non valida per il riconoscimento.",
            "Ungültiges Bild für die Texterkennung.",
        ),
        "Image introuvable." => ("Immagine non trovata.", "Bild nicht gefunden."),
        "La recherche des imprimantes s’est interrompue." => (
            "La ricerca delle stampanti è stata interrotta.",
            "Die Druckersuche wurde unterbrochen.",
        ),
        "La reconnaissance locale nécessite Windows 10 ou 11." => (
            "Il riconoscimento locale richiede Windows 10 o 11.",
            "Die lokale Texterkennung erfordert Windows 10 oder 11.",
        ),
        "La reconnaissance Windows n’est pas disponible. Vérifiez qu’une langue de reconnaissance est installée dans les paramètres Windows. Aucun changement appliqué." => {
            (
                "Il riconoscimento di Windows non è disponibile. Verifica nelle impostazioni di Windows che sia installata una lingua di riconoscimento. Nessuna modifica applicata.",
                "Die Windows-Texterkennung ist nicht verfügbar. Prüfen Sie in den Windows-Einstellungen, ob eine Erkennungssprache installiert ist. Es wurden keine Änderungen vorgenommen.",
            )
        }
        "Le document a changé. Relancez la reconnaissance sur l’image souhaitée." => (
            "Il documento è cambiato. Avvia di nuovo il riconoscimento sull’immagine desiderata.",
            "Das Dokument wurde geändert. Starten Sie die Erkennung für das gewünschte Bild erneut.",
        ),
        "Le flux de cette image n’est pas accessible." => (
            "Impossibile accedere ai dati dell’immagine.",
            "Auf die Daten dieses Bildes kann nicht zugegriffen werden.",
        ),
        "Les zones reconnues sont invalides. Aucun changement appliqué." => (
            "Le aree riconosciute non sono valide. Nessuna modifica applicata.",
            "Die erkannten Bereiche sind ungültig. Es wurden keine Änderungen vorgenommen.",
        ),
        "L’image est trop petite ou se trouve hors de la page." => (
            "L’immagine è troppo piccola o si trova fuori dalla pagina.",
            "Das Bild ist zu klein oder liegt außerhalb der Seite.",
        ),
        "Page introuvable." => ("Pagina non trovata.", "Seite nicht gefunden."),
        "Position de l’image introuvable." => (
            "Posizione dell’immagine non trovata.",
            "Position des Bildes nicht gefunden.",
        ),
        "Taille du texte" => ("Dimensione del testo", "Textgröße"),
        "Une zone de texte contient une valeur invalide." => (
            "Un’area di testo contiene un valore non valido.",
            "Ein Textbereich enthält einen ungültigen Wert.",
        ),
        "Indiquez les pages à imprimer." => (
            "Indica le pagine da stampare.",
            "Geben Sie die zu druckenden Seiten an.",
        ),
        "Indiquez des pages comme 1-3, 5, 8." => (
            "Indica le pagine, ad es. 1-3, 5, 8.",
            "Geben Sie Seiten an, z. B. 1-3, 5, 8.",
        ),
        "Recherche des imprimantes…" => ("Ricerca delle stampanti…", "Drucker werden gesucht…"),
        "Envoi à l’imprimante…" => ("Invio alla stampante…", "Wird an den Drucker gesendet…"),
        "Document PDF" => ("Documento PDF", "PDF-Dokument"),
        "Documents PDF" => ("Documenti PDF", "PDF-Dokumente"),
        "Document récupéré.pdf" => (
            "Documento recuperato.pdf",
            "Wiederhergestelltes Dokument.pdf",
        ),
        "Document récupéré indisponible" => (
            "Documento recuperato non disponibile",
            "Wiederhergestelltes Dokument nicht verfügbar",
        ),
        "Enregistrement impossible : " => ("Impossibile salvare: ", "Speichern fehlgeschlagen: "),
        "Document transmis à l’imprimante : " => (
            "Documento inviato alla stampante: ",
            "Dokument an den Drucker gesendet: ",
        ),
        "Les permissions de ce PDF interdisent l’impression." => (
            "Le autorizzazioni del PDF vietano la stampa.",
            "Die PDF-Berechtigungen verbieten das Drucken.",
        ),
        "Le service d’impression n’a pas pu traiter le document." => (
            "Il servizio di stampa non ha potuto elaborare il documento.",
            "Der Druckdienst konnte das Dokument nicht verarbeiten.",
        ),
        "L’impression a échoué : " => ("Stampa non riuscita: ", "Drucken fehlgeschlagen: "),
        "L’opération d’impression s’est interrompue." => (
            "L’operazione di stampa è stata interrotta.",
            "Der Druckvorgang wurde unterbrochen.",
        ),
        "Signature numérique" => ("Firma digitale", "Digitale Signatur"),
        "Modifier ce PDF peut invalider sa signature numérique. Continuer ? Conservez l’original avec Enregistrer sous." => {
            (
                "La modifica può invalidare la firma digitale del PDF. Continuare? Conserva l’originale con Salva con nome.",
                "Das Bearbeiten kann die digitale Signatur ungültig machen. Fortfahren? Bewahren Sie das Original mit „Speichern unter“ auf.",
            )
        }
        "Fermeture après la fin des opérations…" => (
            "Chiusura al termine delle operazioni…",
            "Das Fenster wird nach Abschluss der Vorgänge geschlossen…",
        ),
        "Ajout de pages en cours ou prêt dans le PDF de destination…" => (
            "Aggiunta delle pagine in corso o pronta nel PDF di destinazione…",
            "Seiten werden dem Ziel-PDF hinzugefügt oder stehen dort bereit…",
        ),
        "Ouverture du PDF…" => ("Apertura del PDF…", "PDF wird geöffnet…"),
        "Enregistrement…" => ("Salvataggio…", "Wird gespeichert…"),
        "Enregistrer sous" => ("Salva con nome", "Speichern unter"),
        "Préparation de l’export…" => (
            "Preparazione dell’esportazione…",
            "Export wird vorbereitet…",
        ),
        "Finalisation du document…" => (
            "Completamento del documento…",
            "Dokument wird fertiggestellt…",
        ),
        "Conversion : page {current} sur {total}" => (
            "Conversione: pagina {current} di {total}",
            "Konvertierung: Seite {current} von {total}",
        ),
        "Exporter en {format}" => ("Esporta in {format}", "Als {format} exportieren"),
        "Export annulé." => ("Esportazione annullata.", "Export abgebrochen."),
        "Export impossible :" => ("Impossibile esportare:", "Export fehlgeschlagen:"),
        "Le document a été fermé." => (
            "Il documento è stato chiuso.",
            "Das Dokument wurde geschlossen.",
        ),
        "Plage de pages incorrecte." => (
            "Intervallo di pagine non valido.",
            "Ungültiger Seitenbereich.",
        ),
        "Le début d’une plage doit précéder sa fin." => (
            "L’inizio dell’intervallo deve precedere la fine.",
            "Der Anfang des Bereichs muss vor seinem Ende liegen.",
        ),
        "Autre" => ("Altro", "Andere"),
        "Autre interligne" => ("Altro interlinea", "Anderer Zeilenabstand"),
        "Autre taille de police" => ("Altra dimensione del carattere", "Andere Schriftgröße"),
        "Gras" => ("Grassetto", "Fett"),
        "Italique" => ("Corsivo", "Kursiv"),
        "Barrer" => ("Barrato", "Durchstreichen"),
        "Souligner" => ("Sottolinea", "Unterstreichen"),
        "Aligner à droite" => ("Allinea a destra", "Rechtsbündig"),
        "Aligner à gauche" => ("Allinea a sinistra", "Linksbündig"),
        "Centrer" => ("Centra", "Zentrieren"),
        "Justifier" => ("Giustifica", "Blocksatz"),
        "Puces" => ("Elenco puntato", "Aufzählungszeichen"),
        "Exposant" => ("Apice", "Hochgestellt"),
        "Indice" => ("Pedice", "Tiefgestellt"),
        "Replier les réglages" => ("Riduci le impostazioni", "Einstellungen einklappen"),
        "Déplier les réglages" => ("Espandi le impostazioni", "Einstellungen ausklappen"),
        "Ouvrir un autre PDF" => ("Apri un altro PDF", "Weiteres PDF öffnen"),
        "Ouvrir un autre PDF · Ctrl+O" => {
            ("Apri un altro PDF · Ctrl+O", "Weiteres PDF öffnen · Strg+O")
        }
        "Quitter le plein écran · Échap" => {
            ("Esci da schermo intero · Esc", "Vollbild verlassen · Esc")
        }
        "F11 pour entrer ; Échap pour quitter. Tab révèle les onglets et le zoom au clavier ; ils apparaissent aussi au survol." => {
            (
                "Premi F11 per entrare ed Esc per uscire. Premi Tab o passa il puntatore per mostrare schede e zoom.",
                "Drücken Sie F11 zum Starten und Esc zum Beenden. Tab oder der Mauszeiger blendet Registerkarten und Zoom ein.",
            )
        }
        "Glissez les miniatures. Pour un autre PDF, survolez son onglet puis déposez entre ses miniatures." => {
            (
                "Trascina le miniature. Per un altro PDF, passa sulla scheda e rilascia tra le miniature.",
                "Ziehen Sie die Miniaturansichten. Für ein anderes PDF halten Sie den Zeiger über dessen Registerkarte und legen die Seiten zwischen seinen Miniaturansichten ab.",
            )
        }
        "Le caractère « {character} » ne peut pas encore être écrit dans cette zone. Corrigez-le dans l’aperçu ; l’image est conservée." => {
            (
                "Il carattere « {character} » non può essere scritto in quest’area. Correggilo nell’anteprima. L’immagine viene conservata.",
                "Das Zeichen „{character}“ kann in diesem Bereich nicht geschrieben werden. Korrigieren Sie es in der Vorschau. Das Bild bleibt erhalten.",
            )
        }
        "Ce texte n’avait pas encore été validé. Copiez-le pour le replacer dans le PDF." => (
            "Questo testo era in sospeso. Copialo per reinserirlo nel PDF.",
            "Dieser Text war noch nicht übernommen. Kopieren Sie ihn zurück in die PDF-Datei.",
        ),
        "Annulation en cours…" => ("Annullamento in corso…", "Wird abgebrochen…"),
        "Ce PDF n’autorise pas l’exportation de son contenu." => (
            "Questo PDF non consente l’esportazione del contenuto.",
            "Diese PDF-Datei erlaubt keinen Export ihres Inhalts.",
        ),
        "Document créé :" => ("Documento creato:", "Dokument erstellt:"),
        "L’export s’est interrompu." => (
            "L’esportazione è stata interrotta.",
            "Der Export wurde unterbrochen.",
        ),
        _ => return None,
    })
}
