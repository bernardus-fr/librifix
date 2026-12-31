//! Le module `epub` : il reçoit un livre compris et en fait un fichier epub.
//!
//! Il ne sait pas comment le livre était écrit : ni `[1]`, ni `.txt`. Il travaille en cinq
//! temps, chacun dans son fichier :
//! - `simplifier` ramène ce qu'il ne sait pas mettre en forme à des paragraphes ;
//! - `plan` décide tout : les pages, leurs noms, les numéros des notes, la cible des liens ;
//! - `pages` écrit le texte, et `paquet` les tables et les fichiers techniques ;
//! - `controle` relit ce qui a été écrit ;
//! - `archive` ferme l'epub.

// Une erreur remonte par `Result`, elle n'arrête jamais le programme (QUA-2).
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
// Seule l'interface parle à l'utilisateur.
#![deny(clippy::print_stdout, clippy::print_stderr)]

mod archive;
mod controle;
mod images;
mod mots;
mod pages;
mod paquet;
mod plan;
mod simplifier;
mod xml;

use std::fs;

use librifix_contrat::livre::Objet;
use librifix_contrat::matiere::{self, ErreurMatiere};
use librifix_contrat::module::{Demande, ErreurModule, Module};
use librifix_contrat::signalement::{Signalement, Sujet};
use serde::Deserialize;
use serde_json::Value;

use crate::images::Images;
use crate::mots::Mots;
use crate::plan::Plan;

/// Le nom du livre fini dans le dossier de sortie. Le core lui donne le sien (MOD-25).
const FICHIER: &str = "book.epub";

/// Le module `epub`.
pub struct Epub;

/// Ses réglages. La fiche leur donne une valeur par défaut.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub(crate) struct Options {
    repeated_notes: String,
    note_numbering: String,
    image_layout: String,
    default_alt: String,
    toc_depth: i64,
}

/// Un fichier de l'epub, avec son chemin dans l'archive.
pub(crate) struct Fichier {
    pub chemin: String,
    pub contenu: Vec<u8>,
}

impl Module for Epub {
    fn fiche(&self) -> &str {
        include_str!("../module.toml")
    }

    fn phrases(&self) -> &[(&str, &str)] {
        &[
            ("en", include_str!("../lang/en.toml")),
            ("fr", include_str!("../lang/fr.toml")),
        ]
    }

    fn verifier(&self, options: &Objet) -> Vec<Signalement> {
        let profondeur = options.get("toc-depth").and_then(Value::as_i64);
        let juste = profondeur.is_some_and(|niveau| (1..=6).contains(&niveau));
        let defaut = Signalement::bloquant("wrong-toc-depth").sur_reglage("toc-depth");
        (!juste).then_some(defaut).into_iter().collect()
    }

    fn travailler(&self, demande: &Demande) -> Result<Vec<Signalement>, ErreurModule> {
        let autre = |texte: String| ErreurModule::Autre(texte);
        let options: Options = serde_json::from_value(Value::Object(demande.options.clone()))
            .map_err(|cause| autre(format!("réglages : {cause}")))?;
        let mut livre = matiere::lire_livre(demande.entree)?;
        let mut signalements = simplifier::simplifier(&mut livre);
        let mots = Mots::pour(livre.metadonnees.langue.as_deref().unwrap_or("en"))
            .map_err(|cause| autre(format!("mots : {cause}")))?;
        let images = Images::lire(&livre, demande.entree, &mut signalements)?;

        let plan = Plan::new(&livre, &options, &mots, &images);
        let ecriture = |cause| autre(format!("écriture : {cause}"));
        let mut fichiers = Vec::new();
        for page in &plan.pages {
            fichiers.push(Fichier {
                chemin: format!("OEBPS/Text/{}", page.fichier),
                contenu: pages::ecrire(page, &plan).map_err(ecriture)?,
            });
        }
        signalements.extend(pages::sans_description(&plan));
        fichiers.extend(paquet::ecrire(&plan).map_err(ecriture)?);
        signalements.extend(mots.absents());

        let defauts = controle::verifier(&fichiers, &plan);
        for detail in &defauts {
            tracing::error!(detail, "epub mal construit");
        }
        if let Some(detail) = defauts.first() {
            // Un epub faux n'est jamais donné comme un livre (EPB-27).
            let defaut = Signalement::bloquant("broken-epub")
                .avec("detail", detail.as_str())
                .avec("count", defauts.len());
            signalements.push(defaut.sur_le_sujet(Sujet::Texte, &[]));
            return Ok(signalements);
        }
        let epub = archive::fermer(&fichiers).map_err(|c| autre(format!("archive : {c}")))?;
        let vers = demande.sortie.join(FICHIER);
        fs::write(&vers, epub).map_err(|cause| ErreurMatiere::fichier(&vers, cause))?;
        tracing::info!(
            pages = plan.pages.len(),
            images = images.nombre(),
            fichiers = fichiers.len(),
            "epub fabriqué"
        );
        Ok(signalements)
    }
}
