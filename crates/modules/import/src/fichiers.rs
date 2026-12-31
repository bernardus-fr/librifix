//! Ce que `import` fait de chaque fichier, d'après son nom.
//!
//! Ce fichier regarde les noms, jamais le contenu.

use librifix_outils::chemins::{est_une_image, est_une_page, extension};
use librifix_outils::disque;

/// Ce que `import` fait d'un fichier ou d'un dossier.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Sorte {
    /// Un `.txt`, à lire.
    Texte,
    /// Une image ou un `.xhtml`, à transmettre tel quel.
    Accompagnement,
    /// Un lien vers un dossier. Le suivre pourrait tourner en rond.
    DossierLie,
    /// Un dossier comme `.git` : ce que des programmes y rangent n'est pas le livre.
    DossierCache,
    /// Le reste, laissé de côté.
    Autre,
}

impl Sorte {
    pub fn de(trouve: &disque::Trouve) -> Self {
        let chemin = trouve.chemin.as_str();
        match trouve.sorte {
            disque::Sorte::DossierLie => Self::DossierLie,
            disque::Sorte::DossierCache => Self::DossierCache,
            disque::Sorte::Fichier if extension(chemin) == "txt" => Self::Texte,
            disque::Sorte::Fichier if est_une_image(chemin) || est_une_page(chemin) => {
                Self::Accompagnement
            }
            disque::Sorte::Fichier => Self::Autre,
        }
    }
}
