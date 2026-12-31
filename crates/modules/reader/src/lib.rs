//! Le module `reader` : il applique la convention au texte brut et en tire un livre.
//!
//! Il est le seul à savoir ce que `[1]` veut dire. Il ne lit pas les fichiers de
//! l'utilisateur, et ne sait rien de l'epub.

// Une erreur remonte par `Result`, elle n'arrête jamais le programme (QUA-2).
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
// Seule l'interface parle à l'utilisateur.
#![deny(clippy::print_stdout, clippy::print_stderr)]

mod conservation;
mod convention;
mod doutes;
mod livre;
mod notes;
mod reponses;
mod structure;
mod texte;

use std::collections::BTreeSet;

use librifix_contrat::livre::{Bloc, Contenu, Image, Livre, Objet, Partie, SortePartie};
use librifix_contrat::matiere::{self, ACCOMPAGNEMENT, ErreurMatiere};
use librifix_contrat::module::{Demande, ErreurModule, Module};
use librifix_contrat::signalement::{Gravite, Signalement};
use librifix_outils::chemins::{est_un_document, est_une_page};
use librifix_outils::disque::{self, Echec};

use crate::convention::Convention;
use crate::notes::fautes;
use crate::reponses::Reponses;
use crate::structure::fichiers;
use crate::texte::images::Images;

/// Le sous-dossier des images d'un livre.
const MEDIA: &str = "media";

/// Le module `reader`.
pub struct Reader;

impl Module for Reader {
    fn fiche(&self) -> &str {
        include_str!("../module.toml")
    }

    fn phrases(&self) -> &[(&str, &str)] {
        &[
            ("en", include_str!("../lang/en.toml")),
            ("fr", include_str!("../lang/fr.toml")),
        ]
    }

    fn reglages_fournis(&self) -> &[(&str, &str)] {
        &[
            (
                "librifix",
                include_str!("../../../../conventions/librifix.toml"),
            ),
            (
                "file-names",
                include_str!("../../../../conventions/file-names.toml"),
            ),
            (
                "braces",
                include_str!("../../../../conventions/braces.toml"),
            ),
            (
                "parentheses",
                include_str!("../../../../conventions/parentheses.toml"),
            ),
        ]
    }

    fn verifier(&self, options: &Objet) -> Vec<Signalement> {
        Convention::preparer(options).err().unwrap_or_default()
    }

    fn travailler(&self, demande: &Demande) -> Result<Vec<Signalement>, ErreurModule> {
        let mut convention = Convention::preparer(demande.options)
            .map_err(|defauts| ErreurModule::Autre(format!("réglages refusés : {defauts:?}")))?;
        convention.reponses = Reponses::new(demande.reponses);
        let mut texte = matiere::lire_texte(demande.entree)?;
        let ecartes = convention.reponses.fichiers_ecartes();
        texte.fichiers.retain(|f| !ecartes.contains(&f.chemin));
        fautes::corriger(&mut texte.fichiers, &convention);
        let accompagnement = demande.entree.join(ACCOMPAGNEMENT);
        let trouves = if accompagnement.is_dir() {
            disque::lister(&accompagnement).map_err(en_erreur)?
        } else {
            Vec::new()
        };
        let chemins = trouves.iter().map(|trouve| trouve.chemin.as_str());
        let (pages, autres): (Vec<&str>, Vec<&str>) =
            chemins.partition(|chemin| est_une_page(chemin));
        let (documents, images): (Vec<&str>, Vec<&str>) =
            autres.iter().partition(|chemin| est_un_document(chemin));

        let (mut classement, mut signalements) = fichiers::classer(&texte.fichiers, &convention);
        if classement.parties.is_empty() {
            signalements.push(Signalement::bloquant("no-text"));
        }
        for page in pages {
            // FIC-21 : son texte manquerait au livre. L'utilisateur seul peut s'en passer.
            if !ecartes.contains(page) {
                signalements.push(Signalement::bloquant("xhtml-not-read").dans_fichier(page));
            }
        }
        for document in documents {
            if ecartes.contains(document) {
                continue;
            }
            // FIC-22 : son nom dit que son texte manquerait au livre.
            let signalement = if fichiers::manquerait(document, &texte.fichiers, &convention) {
                Signalement::bloquant("document-not-read")
            } else {
                Signalement::info("unknown-file")
            };
            signalements.push(signalement.dans_fichier(document));
        }
        let connues = Images::new(images.iter().copied());
        let mut justifiees = std::mem::take(&mut classement.justifiees);
        for fichier in &texte.fichiers {
            let chemin = &fichier.chemin;
            justifiees.ajouter(chemin, convention.reponses.images_retirees(chemin));
        }
        let mut livre = livre::assembler(
            &classement,
            &convention,
            &connues,
            &mut justifiees,
            &mut signalements,
        )?;
        // Un livre bloqué est incomplet, et le dit déjà.
        if signalements.iter().all(|s| s.gravite < Gravite::Bloquant) {
            signalements.extend(conservation::verifier(
                &mut livre,
                &texte.fichiers,
                &justifiees,
                &convention,
            ));
        }
        placer_couvertures(&mut livre, &images, &convention);

        let citees = images_du_livre(&livre);
        for image in images {
            if citees.contains(image) {
                let copie = demande.sortie.join(MEDIA).join(image);
                disque::copier(&accompagnement.join(image), &copie).map_err(en_erreur)?;
            } else {
                signalements.push(Signalement::info("unused-image").dans_fichier(image));
            }
        }
        matiere::ecrire_livre(demande.sortie, &livre)?;
        Ok(doutes::completer(signalements))
    }
}

/// Place l'image de couverture, et celle de la quatrième de couverture à la fin du livre.
fn placer_couvertures(livre: &mut Livre, images: &[&str], convention: &Convention) {
    let trouver = |motifs: &[_]| {
        // Celle du livre est à la racine, avant celle d'un dossier.
        let couvertures = images
            .iter()
            .filter(|image| fichiers::porte_un_nom(image, motifs));
        couvertures.min_by_key(|image| image.matches('/').count())
    };
    livre.couverture = trouver(&convention.couverture).map(|image| image.to_string());
    let quatrieme = SortePartie::QuatriemeDeCouverture;
    let motifs = convention
        .parties
        .iter()
        .find(|(sorte, _)| *sorte == quatrieme);
    let Some(image) = motifs.and_then(|(_, motifs)| trouver(motifs)) else {
        return;
    };
    let bloc = Bloc::new(Contenu::Image(Image {
        fichier: image.to_string(),
        ..Image::default()
    }));
    match livre
        .parties
        .iter_mut()
        .find(|p| p.genre.sorte == quatrieme)
    {
        Some(partie) => partie.blocs.push(bloc),
        None => {
            let mut partie = Partie::new(quatrieme);
            partie.blocs.push(bloc);
            livre.parties.push(partie);
        }
    }
}

/// Relève les images utilisées par le livre.
fn images_du_livre(livre: &Livre) -> BTreeSet<String> {
    let mut images: BTreeSet<String> = livre.couverture.iter().cloned().collect();
    let mut a_voir: Vec<&Partie> = livre.parties.iter().collect();
    while let Some(partie) = a_voir.pop() {
        a_voir.extend(&partie.sous_parties);
        let blocs = partie.blocs.iter();
        let blocs = blocs.chain(partie.notes.iter().flat_map(|note| &note.blocs));
        images.extend(blocs.filter_map(|bloc| match &bloc.contenu {
            Contenu::Image(image) => Some(image.fichier.clone()),
            _ => None,
        }));
    }
    images
}

fn en_erreur(echec: Echec) -> ErreurMatiere {
    ErreurMatiere::fichier(&echec.chemin, echec.cause)
}
