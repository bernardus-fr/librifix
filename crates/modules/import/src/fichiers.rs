//! Trouver les fichiers d'un dossier, toujours dans le même ordre.
//!
//! Ce fichier regarde les noms, jamais le contenu.

use std::fs;
use std::path::{Path, PathBuf};

use librifix_contrat::matiere::ErreurMatiere;

/// Un fichier trouvé.
pub struct Trouve {
    /// Son chemin depuis le dossier des sources, avec des `/` sur tous les systèmes.
    pub chemin: String,
    /// Son chemin réel, pour le lire.
    pub reel: PathBuf,
    /// Ce qu'on en fait.
    pub sorte: Sorte,
}

/// Ce que `import` fait d'un fichier.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Sorte {
    /// Un `.txt`, à lire.
    Texte,
    /// Une image ou un `.xhtml`, à transmettre tel quel.
    Accompagnement,
    /// Un lien vers un dossier. Le suivre pourrait tourner en rond.
    DossierLie,
    /// Le reste, laissé de côté.
    Autre,
}

/// Rend les fichiers d'un dossier et de ses sous-dossiers, par ordre de chemin.
pub fn lister(dossier: &Path) -> Result<Vec<Trouve>, ErreurMatiere> {
    let mut trouves = Vec::new();
    parcourir(dossier, "", &mut trouves)?;
    // L'ordre donné par le système change d'une machine à l'autre (QUA-4).
    trouves.sort_by(|a, b| a.chemin.cmp(&b.chemin));
    Ok(trouves)
}

fn parcourir(dossier: &Path, avant: &str, trouves: &mut Vec<Trouve>) -> Result<(), ErreurMatiere> {
    let erreur = |cause| ErreurMatiere::fichier(dossier, cause);
    for entree in fs::read_dir(dossier).map_err(erreur)? {
        let entree = entree.map_err(erreur)?;
        let reel = entree.path();
        let chemin = format!("{avant}{}", entree.file_name().to_string_lossy());
        let est_lien = entree.file_type().map_err(erreur)?.is_symlink();
        if reel.is_dir() && !est_lien {
            parcourir(&reel, &format!("{chemin}/"), trouves)?;
        } else {
            let sorte = if reel.is_dir() {
                Sorte::DossierLie
            } else {
                sorte(&reel)
            };
            trouves.push(Trouve {
                chemin,
                reel,
                sorte,
            });
        }
    }
    Ok(())
}

fn sorte(fichier: &Path) -> Sorte {
    let extension = fichier.extension().unwrap_or_default().to_string_lossy();
    match extension.to_lowercase().as_str() {
        "txt" => Sorte::Texte,
        "jpg" | "jpeg" | "png" | "gif" | "xhtml" => Sorte::Accompagnement,
        _ => Sorte::Autre,
    }
}
