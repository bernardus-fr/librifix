//! Le module `reader` : il applique la convention au texte brut et en tire un livre.
//!
//! Il est le seul à savoir ce que `[1]` veut dire. Il ne lit pas les fichiers de
//! l'utilisateur, et ne sait rien de l'epub.

// Une erreur remonte par `Result`, elle n'arrête jamais le programme (QUA-2).
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
// Seule l'interface parle à l'utilisateur.
#![deny(clippy::print_stdout, clippy::print_stderr)]

mod analyse;
mod convention;
mod croisement;
mod decoupe;
mod divisions;
mod dossiers;
mod doutes;
mod fichiers;
mod fin_de_texte;
mod images;
mod lignes;
mod notes;
mod ordre;
mod partage;
mod partie;
mod reponses;
mod sommaire;
mod structure;
mod texte;

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use librifix_contrat::livre::{Bloc, Contenu, Image, Livre, Objet, Partie, SortePartie};
use librifix_contrat::matiere::{self, ACCOMPAGNEMENT, ErreurMatiere};
use librifix_contrat::module::{Demande, ErreurModule, Module};
use librifix_contrat::signalement::Signalement;

use crate::convention::Convention;
use crate::images::Images;
use crate::reponses::Reponses;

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
        let accompagnement = demande.entree.join(ACCOMPAGNEMENT);
        let mut chemins = BTreeSet::new();
        if accompagnement.is_dir() {
            lister(&accompagnement, "", &mut chemins)?;
        }
        let (pages, images): (Vec<&str>, Vec<&str>) = chemins
            .iter()
            .map(String::as_str)
            .partition(|chemin| chemin.to_lowercase().ends_with(".xhtml"));

        let (classement, mut signalements) = fichiers::classer(&texte.fichiers, &convention);
        if classement.parties.is_empty() {
            signalements.push(Signalement::bloquant("no-text"));
        }
        for page in pages {
            signalements.push(Signalement::a_verifier("xhtml-not-read").dans_fichier(page));
        }
        let connues = Images::new(images.iter().copied());
        let mut livre = partie::assembler(&classement, &convention, &connues, &mut signalements)?;
        placer_couvertures(&mut livre, &images, &convention);

        let citees = images_du_livre(&livre);
        for image in images {
            if citees.contains(image) {
                copier(&accompagnement, &demande.sortie.join(MEDIA), image)?;
            } else {
                signalements.push(Signalement::info("unused-image").dans_fichier(image));
            }
        }
        matiere::ecrire_livre(demande.sortie, &livre)?;
        Ok(doutes::completer(signalements))
    }
}

/// Liste les fichiers d'un dossier préparé par `import`.
fn lister(
    dossier: &Path,
    avant: &str,
    chemins: &mut BTreeSet<String>,
) -> Result<(), ErreurMatiere> {
    let erreur = |cause| ErreurMatiere::fichier(dossier, cause);
    for entree in fs::read_dir(dossier).map_err(erreur)? {
        let entree = entree.map_err(erreur)?;
        let chemin = format!("{avant}{}", entree.file_name().to_string_lossy());
        if entree.path().is_dir() {
            lister(&entree.path(), &format!("{chemin}/"), chemins)?;
        } else {
            chemins.insert(chemin);
        }
    }
    Ok(())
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

fn copier(depuis: &Path, vers: &Path, image: &str) -> Result<(), ErreurMatiere> {
    let copie = vers.join(image);
    if let Some(dossier) = copie.parent() {
        fs::create_dir_all(dossier).map_err(|cause| ErreurMatiere::fichier(dossier, cause))?;
    }
    fs::copy(depuis.join(image), &copie)
        .map(|_| ())
        .map_err(|cause| ErreurMatiere::fichier(&copie, cause))
}
