//! Le chef d'atelier de Librifix : le projet et ses réglages, la chaîne de modules,
//! le compte rendu.
//!
//! Ce crate ne parle à personne : il rend des résultats, et l'interface les affiche.
//! Il ne comprend ni les conventions, ni les textes, ni l'epub.

// Une erreur remonte par `Result`, elle n'arrête jamais le programme (QUA-2).
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
// Seule l'interface parle à l'utilisateur.
#![deny(clippy::print_stdout, clippy::print_stderr)]

pub mod chaine;
pub mod comparaison;
pub mod doutes;
pub mod erreur;
pub mod preferences;
pub mod projet;
pub mod reglages;
pub mod reperes;

use std::path::PathBuf;

use librifix_contrat::livre::Metadonnees;
use librifix_contrat::matiere::Matiere;
use librifix_contrat::signalement::Signalement;

use crate::chaine::atelier::Atelier;
use crate::chaine::catalogue::Catalogue;
use crate::chaine::execution::{Resultat, derouler};
use crate::chaine::plan::{Etape, preparer};
use crate::erreur::Erreur;
use crate::preferences::Preferences;
use crate::projet::Projet;
use crate::reglages::fichiers::FichierReglages;
use crate::reglages::fusion::Couches;

/// Rend la version de Librifix, celle qui est écrite dans le `Cargo.toml` du projet.
///
/// ```
/// assert!(librifix_core::version().starts_with("2."));
/// ```
pub fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

/// Ce qu'il faut pour inspecter un dossier.
#[derive(Debug)]
pub struct Inspection {
    /// Un projet, ou un simple dossier de textes.
    pub dossier: PathBuf,
    /// La langue du livre, si la commande la donne. Elle passe avant celle du projet.
    pub langue: Option<String>,
    /// Les réglages donnés dans la commande : `reader.notes.placement=end`.
    pub choix: Vec<String>,
    /// Le nombre de tâches à mener en même temps. Par défaut, celui de la machine.
    pub threads: Option<usize>,
    /// Les préférences de l'utilisateur.
    pub preferences: Preferences,
    /// La chaîne utilisée si personne n'en donne une (CMD-13).
    pub defaut: FichierReglages,
}

/// Déroule la chaîne jusqu'au premier livre et rend ce qui est compris (CMD-10).
///
/// N'écrit rien dans le dossier. Échoue si les réglages sont mal écrits, ou si un module n'a
/// pas pu travailler. Un problème dans le livre n'est pas un échec : il est signalé.
pub fn inspecter(demande: Inspection, catalogue: &Catalogue) -> Result<Resultat, Erreur> {
    Lecture::ouvrir(demande, catalogue)?.lire(&[])
}

/// Un dossier ouvert, qu'on peut lire plusieurs fois avec d'autres réponses.
pub struct Lecture<'a> {
    etapes: Vec<Etape<'a>>,
    sources: PathBuf,
    livre: Metadonnees,
    threads: usize,
}

impl<'a> Lecture<'a> {
    /// Ouvre un dossier et prépare la chaîne, sans rien lancer.
    ///
    /// Échoue si le dossier est illisible ou si les réglages sont mal écrits.
    pub fn ouvrir(demande: Inspection, catalogue: &'a Catalogue) -> Result<Self, Erreur> {
        let projet = Projet::ouvrir(&demande.dossier)?;
        let mut livre = projet.livre;
        livre.langue = demande.langue.or(livre.langue);
        let threads = demande
            .threads
            .or(demande.preferences.threads)
            .or_else(|| std::thread::available_parallelism().ok().map(usize::from))
            .unwrap_or(1);

        let couches = Couches {
            preferences: demande.preferences.fichier,
            projet: projet.fichier,
            commande: demande.choix,
            dossiers: [Some(demande.dossier.clone()), demande.preferences.dossier]
                .into_iter()
                .flatten()
                .collect(),
        };
        let etapes = preparer(catalogue, &couches, &demande.defaut, Matiere::Livre)
            .map_err(Erreur::Configuration)?;
        let dossier = demande.dossier.display();
        tracing::info!(%dossier, etapes = etapes.len(), threads, "dossier ouvert");
        Ok(Self {
            etapes,
            sources: projet.sources,
            livre,
            threads,
        })
    }

    /// Lit le livre avec ces réponses, rendues par [`doutes::choisir`]. Rien n'est retenu :
    /// la lecture suivante repart des sources.
    ///
    /// Échoue si un module n'a pas pu travailler.
    pub fn lire(&self, reponses: &[Signalement]) -> Result<Resultat, Erreur> {
        let atelier = Atelier::temporaire()?;
        let dossier = atelier.dossier().display();
        tracing::debug!(%dossier, reponses = reponses.len(), "atelier temporaire");
        derouler(
            &self.etapes,
            &self.sources,
            &self.livre,
            self.threads,
            &atelier,
            reponses,
        )
    }
}
