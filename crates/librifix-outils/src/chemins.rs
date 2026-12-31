//! Les chemins à l'intérieur d'un livre, comme `textes/partie1/chapitre1.txt`.
//!
//! Ils sont écrits avec `/` sur tous les systèmes, pour que le même livre donne le même
//! résultat partout. Ce ne sont donc pas des `Path`, qui suivent le système.

/// Rend `textes/partie1` pour `textes/partie1/chapitre1.txt`, et rien à la racine.
pub fn dossier(chemin: &str) -> Option<&str> {
    chemin.rsplit_once('/').map(|(dossier, _)| dossier)
}

/// Rend le nom d'un fichier ou d'un dossier, sans son chemin.
pub fn dernier(chemin: &str) -> &str {
    chemin.rsplit('/').next().unwrap_or(chemin)
}

/// Rend `chapitre1` pour `textes/chapitre1.txt`.
pub fn sans_extension(chemin: &str) -> &str {
    let nom = dernier(chemin);
    nom.rsplit_once('.').map_or(nom, |(avant, _)| avant)
}

/// Rend l'extension d'un fichier, en minuscules et sans son point. Vide s'il n'en a pas.
///
/// ```
/// use librifix_outils::chemins::extension;
///
/// assert_eq!(extension("photos/Carte.PNG"), "png");
/// assert_eq!(extension("photos.d/carte"), "");
/// ```
pub fn extension(chemin: &str) -> String {
    let extension = dernier(chemin).rsplit_once('.').map(|(_, e)| e);
    extension.unwrap_or_default().to_lowercase()
}

/// Dit si un nom est celui d'une image que Librifix sait mettre dans un livre.
pub fn est_une_image(chemin: &str) -> bool {
    ["jpg", "jpeg", "png", "gif"].contains(&extension(chemin).as_str())
}

/// Dit si un nom est celui d'une page toute faite.
pub fn est_une_page(chemin: &str) -> bool {
    extension(chemin) == "xhtml"
}

/// Dit si un nom est celui d'un texte dans un format que Librifix ne sait pas encore lire.
pub fn est_un_document(chemin: &str) -> bool {
    const FORMATS: [&str; 9] = [
        "md", "markdown", "html", "htm", "doc", "docx", "odt", "rtf", "pdf",
    ];
    FORMATS.contains(&extension(chemin).as_str())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn un_chemin_se_coupe_en_dossier_nom_et_extension() {
        let chemin = "textes/partie1/Chapitre 1.txt";
        assert_eq!(dossier(chemin), Some("textes/partie1"));
        assert_eq!(dernier(chemin), "Chapitre 1.txt");
        assert_eq!(sans_extension(chemin), "Chapitre 1");
        assert_eq!(dossier("a.txt"), None);
        assert_eq!(sans_extension("dossier.d/notes"), "notes");
    }

    #[test]
    fn les_images_et_les_pages_sont_reconnues_a_leur_extension() {
        assert!(est_une_image("a/Carte.JPEG"));
        assert!(!est_une_image("carte"));
        assert!(!est_une_image("carte.txt"));
        assert!(est_une_page("Garde.XHTML"));
        assert!(est_un_document("Chapitre 1.DOCX"));
        assert!(!est_un_document("chapitre 1.txt") && !est_un_document("style.css"));
    }
}
