//! Ce que tout module sait faire.
//!
//! Le core ne connaît les modules que par ce contrat. Un module interne le remplit en Rust.
//! Un programme extérieur le remplira par des messages JSON, à l'étape 3.

use std::error::Error;
use std::fmt;
use std::path::Path;

use crate::livre::{Metadonnees, Objet};
use crate::matiere::ErreurMatiere;
use crate::signalement::Signalement;

/// Un module, vu par le core.
pub trait Module {
    /// Rend sa fiche, `module.toml`.
    fn fiche(&self) -> &str;

    /// Rend ses phrases, par langue : `[("en", "..."), ("fr", "...")]` (SIG-6).
    fn phrases(&self) -> &[(&str, &str)];

    /// Rend les fichiers de réglages fournis avec lui, par nom (CFG-10). Pour `reader`, ce
    /// sont les conventions intégrées.
    fn reglages_fournis(&self) -> &[(&str, &str)] {
        &[]
    }

    /// Vérifie le sens de ses réglages, avant que la chaîne commence. Un défaut est un
    /// signalement bloquant qui nomme le réglage (MOD-11).
    fn verifier(&self, _options: &Objet) -> Vec<Signalement> {
        Vec::new()
    }

    /// Fait son travail : lit la matière dans `demande.entree`, écrit la sienne dans
    /// `demande.sortie`, et rend ce qu'il a à dire sur le livre.
    ///
    /// Une erreur veut dire que le travail n'a pas pu se faire. Un problème dans le livre
    /// n'en est pas une : c'est un signalement.
    fn travailler(&self, demande: &Demande) -> Result<Vec<Signalement>, ErreurModule>;
}

/// Ce que le core donne à un module pour travailler.
#[derive(Debug, Clone, Copy)]
pub struct Demande<'a> {
    /// Le dossier de la matière reçue. Il ne doit pas être modifié.
    pub entree: &'a Path,
    /// Le dossier où écrire la matière rendue. Il existe et il est vide.
    pub sortie: &'a Path,
    /// Ses réglages, tous déjà contrôlés d'après sa fiche.
    pub options: &'a Objet,
    /// Les métadonnées qu'il a demandées dans sa fiche, et pas d'autres (MOD-15).
    pub livre: &'a Metadonnees,
    /// Les doutes auxquels l'utilisateur a déjà répondu, chacun avec son choix (SIG-10). Le
    /// module applique ceux qu'il reconnaît, et ne les signale plus.
    pub reponses: &'a [Signalement],
    /// Le nombre de tâches qu'il peut mener en même temps.
    pub threads: usize,
}

/// Ce qui empêche un module de travailler.
#[derive(Debug)]
pub enum ErreurModule {
    /// Une matière n'a pas pu être lue ou écrite.
    Matiere(ErreurMatiere),
    /// Une autre cause, décrite pour les logs.
    Autre(String),
}

impl fmt::Display for ErreurModule {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Matiere(cause) => cause.fmt(f),
            Self::Autre(cause) => cause.fmt(f),
        }
    }
}

impl Error for ErreurModule {}

// Permet d'écrire `lire_texte(dossier)?` dans un module : `?` fait la conversion.
impl From<ErreurMatiere> for ErreurModule {
    fn from(cause: ErreurMatiere) -> Self {
        Self::Matiere(cause)
    }
}
