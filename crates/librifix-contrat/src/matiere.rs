//! Les matières : ce qu'un module reçoit et ce qu'il rend, rangé dans un dossier.
//!
//! Ce fichier sait lire et écrire un texte brut et un livre dans leur dossier. Il ne
//! choisit pas les dossiers, et ne regarde pas ce que la matière contient.

use std::error::Error;
use std::fmt;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::livre::Livre;
use crate::texte_brut::TexteBrut;
use crate::versions::ErreurLecture;

/// Le fichier qui contient un texte brut.
const TEXTE: &str = "text.json";
/// Le fichier qui contient un livre.
const LIVRE: &str = "book.json";
/// Le sous-dossier des images et des `.xhtml` qui accompagnent un texte brut (BRU-5).
pub const ACCOMPAGNEMENT: &str = "files";

/// Ce qui circule entre les modules.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Matiere {
    /// Le dossier de l'utilisateur, en lecture seule.
    #[serde(rename = "source")]
    Source,
    /// Des images de pages.
    #[serde(rename = "pages")]
    Pages,
    /// Du texte brut, ligne par ligne.
    #[serde(rename = "text")]
    Texte,
    /// Le livre structuré.
    #[serde(rename = "book")]
    Livre,
    /// Le résultat, l'epub.
    #[serde(rename = "publication")]
    Publication,
    /// Rien : un module de contrôle ne change pas ce qu'il lit (MOD-17).
    #[serde(rename = "none")]
    Aucune,
}

/// Ce qui empêche de lire ou d'écrire une matière.
#[derive(Debug)]
pub enum ErreurMatiere {
    /// Le système refuse de lire ou d'écrire ce fichier.
    Fichier {
        /// Le fichier ou le dossier en cause.
        chemin: PathBuf,
        /// La raison donnée par le système.
        cause: io::Error,
    },
    /// Le fichier est lisible, mais son contenu n'est pas celui attendu.
    Contenu {
        /// Le fichier en cause.
        chemin: PathBuf,
        /// Ce qui ne va pas.
        cause: ErreurLecture,
    },
    /// Une publication ne contient pas un fichier et un seul (MOD-25).
    Publication {
        /// Le dossier en cause.
        chemin: PathBuf,
        /// Le nombre d'éléments trouvés.
        nombre: usize,
    },
}

// Ces phrases vont dans les logs. Celles de l'utilisateur viennent de `lang/`.
impl fmt::Display for ErreurMatiere {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Fichier { chemin, cause } => write!(f, "{} : {cause}", chemin.display()),
            Self::Contenu { chemin, cause } => write!(f, "{} : {cause}", chemin.display()),
            Self::Publication { chemin, nombre } => {
                let chemin = chemin.display();
                write!(
                    f,
                    "{chemin} : un seul fichier était attendu, {nombre} trouvé(s)"
                )
            }
        }
    }
}

impl Error for ErreurMatiere {}

impl ErreurMatiere {
    /// Range une erreur du système avec le chemin concerné.
    pub fn fichier(chemin: &Path, cause: io::Error) -> Self {
        Self::Fichier {
            chemin: chemin.to_path_buf(),
            cause,
        }
    }
}

/// Lit le texte brut rangé dans un dossier.
pub fn lire_texte(dossier: &Path) -> Result<TexteBrut, ErreurMatiere> {
    lire(&dossier.join(TEXTE), TexteBrut::depuis_json)
}

/// Écrit un texte brut dans un dossier, qui doit exister.
pub fn ecrire_texte(dossier: &Path, texte: &TexteBrut) -> Result<(), ErreurMatiere> {
    ecrire(&dossier.join(TEXTE), texte.vers_json())
}

/// Lit le livre rangé dans un dossier.
pub fn lire_livre(dossier: &Path) -> Result<Livre, ErreurMatiere> {
    lire(&dossier.join(LIVRE), Livre::depuis_json)
}

/// Écrit un livre dans un dossier, qui doit exister.
pub fn ecrire_livre(dossier: &Path, livre: &Livre) -> Result<(), ErreurMatiere> {
    ecrire(&dossier.join(LIVRE), livre.vers_json())
}

/// Trouve le livre fini dans le dossier d'une publication : le seul fichier qu'il contient
/// (MOD-25). Rien ici ne sait ce que c'est.
pub fn lire_publication(dossier: &Path) -> Result<PathBuf, ErreurMatiere> {
    let erreur = |cause| ErreurMatiere::fichier(dossier, cause);
    let mut trouves = Vec::new();
    for entree in fs::read_dir(dossier).map_err(erreur)? {
        trouves.push(entree.map_err(erreur)?.path());
    }
    match &trouves[..] {
        [fichier] if fichier.is_file() => Ok(fichier.clone()),
        _ => Err(ErreurMatiere::Publication {
            chemin: dossier.to_path_buf(),
            nombre: trouves.len(),
        }),
    }
}

fn lire<T>(
    chemin: &Path,
    convertir: fn(&str) -> Result<T, ErreurLecture>,
) -> Result<T, ErreurMatiere> {
    let json = fs::read_to_string(chemin).map_err(|cause| ErreurMatiere::fichier(chemin, cause))?;
    convertir(&json).map_err(|cause| ErreurMatiere::Contenu {
        chemin: chemin.to_path_buf(),
        cause,
    })
}

fn ecrire(chemin: &Path, json: Result<String, serde_json::Error>) -> Result<(), ErreurMatiere> {
    let json = json.map_err(|cause| ErreurMatiere::Contenu {
        chemin: chemin.to_path_buf(),
        cause: ErreurLecture::Json(cause),
    })?;
    fs::write(chemin, json).map_err(|cause| ErreurMatiere::fichier(chemin, cause))
}
