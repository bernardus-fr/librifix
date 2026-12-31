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
pub mod ecriture;
pub mod erreur;
pub mod metadonnees;
pub mod preferences;
pub mod projet;
pub mod reglages;
pub mod reperes;

use std::path::{Path, PathBuf};

use librifix_contrat::livre::Metadonnees;
use librifix_contrat::matiere::Matiere;
use librifix_contrat::signalement::{Signalement, Sujet};

use crate::chaine::atelier::Atelier;
use crate::chaine::catalogue::Catalogue;
use crate::chaine::execution::{Resultat, derouler};
use crate::chaine::plan::{Chaine, Etape, preparer};
use crate::ecriture::Destination;
use crate::erreur::Erreur;
use crate::metadonnees::{Champ, Rangement};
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
    /// Ce que la commande ou l'interface dit du livre : `("title", "Alan Turing")`. Ces champs
    /// passent avant ceux du projet (MET-4).
    pub livre: Vec<Champ>,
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
    chaine: Chaine<'a>,
    sources: PathBuf,
    sortie: Option<PathBuf>,
    livre: Metadonnees,
    threads: usize,
}

/// Un livre fabriqué, ou ce qui l'a empêché.
#[derive(Debug)]
pub struct Construit {
    /// Le livre compris, et tout ce que les modules ont signalé.
    pub resultat: Resultat,
    /// Le fichier créé. `None` si un signalement bloque.
    pub fichier: Option<PathBuf>,
    /// Les modules de contrôle absents : sans eux, le livre n'est pas vérifié (MOD-3).
    pub absents: Vec<String>,
}

impl<'a> Lecture<'a> {
    /// Ouvre un dossier et prépare la chaîne jusqu'au livre compris, sans rien lancer.
    ///
    /// Échoue si le dossier est illisible ou si les réglages sont mal écrits.
    pub fn ouvrir(demande: Inspection, catalogue: &'a Catalogue) -> Result<Self, Erreur> {
        Self::jusqu_a(Matiere::Livre, demande, catalogue)
    }

    /// Ouvre un dossier et prépare toute la chaîne, pour [`Lecture::construire`].
    ///
    /// Échoue aussi si le titre ou la langue manquent (MET-1).
    pub fn pour_construire(demande: Inspection, catalogue: &'a Catalogue) -> Result<Self, Erreur> {
        let lecture = Self::jusqu_a(Matiere::Publication, demande, catalogue)?;
        let manques = metadonnees::manques(&lecture.livre);
        if manques.is_empty() {
            Ok(lecture)
        } else {
            Err(Erreur::Configuration(manques))
        }
    }

    fn jusqu_a(
        but: Matiere,
        demande: Inspection,
        catalogue: &'a Catalogue,
    ) -> Result<Self, Erreur> {
        let projet = Projet::ouvrir(&demande.dossier)?;
        let garde = match Rangement::de(&demande.dossier, &demande.preferences) {
            Some(rangement) => rangement.lire()?,
            None => None,
        };
        let livre = metadonnees::assembler(
            demande.preferences.fichier.as_ref(),
            garde.as_ref(),
            &demande.livre,
        )
        .map_err(Erreur::Configuration)?;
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
        let chaine =
            preparer(catalogue, &couches, &demande.defaut, but).map_err(Erreur::Configuration)?;
        let dossier = demande.dossier.display();
        tracing::info!(%dossier, etapes = chaine.etapes.len(), threads, "dossier ouvert");
        Ok(Self {
            chaine,
            sources: projet.sources,
            sortie: projet.sortie,
            livre,
            threads,
        })
    }

    /// Lit le livre avec ces réponses, rendues par [`doutes::choisir`]. Rien n'est retenu :
    /// la lecture suivante repart des sources.
    ///
    /// Échoue si un module n'a pas pu travailler.
    pub fn lire(&self, reponses: &[Signalement]) -> Result<Resultat, Erreur> {
        // `build` répond aux mêmes questions que `inspect` : la suite de la chaîne n'en ajoute
        // pas ici.
        let etapes = &self.chaine.etapes;
        let rend_un_livre = |etape: &Etape| etape.disponible.fiche.module.sortie == Matiere::Livre;
        let fin = etapes.iter().position(rend_un_livre);
        let etapes = &etapes[..fin.map_or(etapes.len(), |fin| fin + 1)];
        self.derouler(etapes, &Atelier::temporaire()?, reponses)
    }

    /// Fabrique le livre et le pose à sa place. Rien n'est posé si un signalement bloque.
    ///
    /// Échoue si un module n'a pas pu travailler, si un fichier porte déjà ce nom et ne doit
    /// pas être remplacé, ou si le livre irait dans les sources.
    pub fn construire(
        &self,
        reponses: &[Signalement],
        destination: &Destination,
    ) -> Result<Construit, Erreur> {
        let atelier = Atelier::temporaire()?;
        let mut resultat = self.derouler(&self.chaine.etapes, &atelier, reponses)?;
        if self.livre.auteurs.is_empty() {
            resultat
                .signalements
                .push(Signalement::a_verifier("missing-author").sur_le_sujet(Sujet::Manque, &[]));
        }
        // Tant que l'atelier existe : le livre fini est encore dedans.
        let fichier = match resultat.publication.take() {
            Some(fini) => Some(self.poser(&fini, destination)?),
            None => None,
        };
        Ok(Construit {
            resultat,
            fichier,
            absents: self.chaine.absents.clone(),
        })
    }

    fn poser(&self, fini: &Path, destination: &Destination) -> Result<PathBuf, Erreur> {
        let titre = self.livre.titre.as_deref().unwrap_or_default();
        let extension = fini.extension().unwrap_or_default().to_string_lossy();
        let (chemin, remplacer) = destination.chemin(self.sortie.as_deref(), titre, &extension);
        ecriture::verifier_place(&chemin, &self.sources)?;
        ecriture::poser(fini, &chemin, remplacer)?;
        tracing::info!(fichier = %chemin.display(), "livre posé");
        Ok(chemin)
    }

    fn derouler(
        &self,
        etapes: &[Etape],
        atelier: &Atelier,
        reponses: &[Signalement],
    ) -> Result<Resultat, Erreur> {
        let dossier = atelier.dossier().display();
        tracing::debug!(%dossier, reponses = reponses.len(), "atelier temporaire");
        derouler(
            etapes,
            &self.sources,
            &self.livre,
            self.threads,
            atelier,
            reponses,
        )
    }
}
