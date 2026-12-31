//! Ce qui peut empêcher le core de travailler.
//!
//! Un problème dans le livre n'est pas une erreur : c'est un signalement.

use std::error::Error;
use std::fmt;
use std::io;
use std::path::{Path, PathBuf};

use librifix_contrat::fiche::ErreurFiche;
use librifix_contrat::module::ErreurModule;
use librifix_contrat::signalement::Signalement;

/// Une erreur du core.
#[derive(Debug)]
pub enum Erreur {
    /// Les réglages ou la chaîne sont mal écrits. Tous les défauts trouvés sont donnés, pour
    /// les corriger en une fois.
    Configuration(Vec<Signalement>),
    /// Le système refuse de lire ou d'écrire.
    Fichier {
        /// Le fichier ou le dossier en cause.
        chemin: PathBuf,
        /// La raison donnée par le système.
        cause: io::Error,
    },
    /// Un projet n'a pas de dossier `sources`.
    SansSources(PathBuf),
    /// Un livre porte déjà ce nom, et rien ne dit de le remplacer (PRJ-7).
    DejaLa(PathBuf),
    /// Le livre fini irait dans le dossier des sources (PRJ-2).
    DansLesSources(PathBuf),
    /// La fiche d'un module est inutilisable.
    Fiche(ErreurFiche),
    /// Un module n'a pas pu faire son travail.
    Module {
        /// Le nom du module.
        nom: String,
        /// Ce qui l'en a empêché.
        cause: ErreurModule,
    },
}

impl Erreur {
    pub(crate) fn fichier(chemin: &Path, cause: io::Error) -> Self {
        Self::Fichier {
            chemin: chemin.to_path_buf(),
            cause,
        }
    }
}

// Ces phrases vont dans les logs. Celles de l'utilisateur viennent de `lang/`.
impl fmt::Display for Erreur {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Configuration(defauts) => {
                let codes: Vec<&str> = defauts.iter().map(|d| d.code.as_str()).collect();
                write!(f, "configuration refusée : {}", codes.join(", "))
            }
            Self::Fichier { chemin, cause } => write!(f, "{} : {cause}", chemin.display()),
            Self::SansSources(chemin) => write!(f, "dossier absent : {}", chemin.display()),
            Self::DejaLa(chemin) => write!(f, "fichier déjà là : {}", chemin.display()),
            Self::DansLesSources(chemin) => write!(f, "dans les sources : {}", chemin.display()),
            Self::Fiche(cause) => cause.fmt(f),
            Self::Module { nom, cause } => write!(f, "module {nom} : {cause}"),
        }
    }
}

impl Error for Erreur {}
