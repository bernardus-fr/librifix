//! Un dossier donné par l'utilisateur : un projet, ou un simple dossier de textes.
//!
//! À cette étape, un projet peut seulement être lu. Sa création arrive à l'étape 3.

use std::path::{Path, PathBuf};

use crate::erreur::Erreur;
use crate::reglages::fichiers::FichierReglages;

/// Le fichier qui fait d'un dossier un projet.
pub(crate) const FICHIER: &str = "librifix.toml";

/// Un dossier ouvert.
#[derive(Debug)]
pub struct Projet {
    /// Où sont les textes : `sources/` dans un projet, sinon le dossier lui-même.
    pub sources: PathBuf,
    /// Le fichier du projet, s'il y en a un.
    pub fichier: Option<FichierReglages>,
    /// Le dossier des livres finis, dans un projet.
    pub sortie: Option<PathBuf>,
}

impl Projet {
    /// Ouvre un dossier. Il doit exister.
    pub fn ouvrir(dossier: &Path) -> Result<Self, Erreur> {
        // Lire le dossier dit tout de suite s'il manque ou s'il est interdit.
        std::fs::read_dir(dossier).map_err(|cause| Erreur::fichier(dossier, cause))?;
        let Some(fichier) = FichierReglages::lire(&dossier.join(FICHIER))? else {
            return Ok(Self {
                sources: dossier.to_path_buf(),
                fichier: None,
                sortie: None,
            });
        };
        let sources = dossier.join("sources");
        if !sources.is_dir() {
            return Err(Erreur::SansSources(sources));
        }
        Ok(Self {
            sources,
            fichier: Some(fichier),
            sortie: Some(dossier.join("output")),
        })
    }
}
