//! Le module `images` : il reçoit un livre et rend le même, avec des images plus légères.
//!
//! Il travaille sur une copie : les images de l'utilisateur ne changent pas. Chacune garde son
//! nom, même si son format change : c'est le contenu d'un fichier qui dit ce qu'il est. Le livre
//! et les messages parlent ainsi toujours du fichier que l'utilisateur connaît.
//!
//! - `lire` ouvre une image ;
//! - `traiter` décide de ce qu'elle devient ;
//! - `ecrire` fait des JPEG et des PNG.

// Une erreur remonte par `Result`, elle n'arrête jamais le programme (QUA-2).
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
// Seule l'interface parle à l'utilisateur.
#![deny(clippy::print_stdout, clippy::print_stderr)]

mod ecrire;
mod lire;
mod traiter;

use std::fs;
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

use librifix_contrat::livre::Objet;
use librifix_contrat::matiere::{self, ErreurMatiere};
use librifix_contrat::module::{Demande, ErreurModule, Module};
use librifix_contrat::signalement::{Signalement, Sujet};
use librifix_outils::disque::{self, Echec, Sorte, Trouve};
use serde_json::Value;

use crate::traiter::{Reglages, Sort, Traitee, traiter};

/// Le sous-dossier des images d'un livre.
const MEDIA: &str = "media/";
/// Le livre lui-même, que ce module relit et réécrit.
const LIVRE: &str = "book.json";
/// En dessous, dans les deux sens, une couverture est agrandie sur presque tous les écrans.
const PETITE_COUVERTURE: (u32, u32) = (1000, 1500);

/// Le module `images`.
pub struct Images;

impl Module for Images {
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
        let nombre = |nom: &str| options.get(nom).and_then(Value::as_i64);
        let regles = [
            ("max-width", 0..=65535, "wrong-image-limit"),
            ("max-height", 0..=65535, "wrong-image-limit"),
            ("jpeg-quality", 1..=100, "wrong-jpeg-quality"),
        ];
        let mut defauts = Vec::new();
        for (nom, permis, code) in regles {
            if !nombre(nom).is_some_and(|valeur| permis.contains(&valeur)) {
                defauts.push(Signalement::bloquant(code).sur_reglage(nom));
            }
        }
        defauts
    }

    fn travailler(&self, demande: &Demande) -> Result<Vec<Signalement>, ErreurModule> {
        let reglages: Reglages = serde_json::from_value(Value::Object(demande.options.clone()))
            .map_err(|cause| ErreurModule::Autre(format!("réglages : {cause}")))?;
        let livre = matiere::lire_livre(demande.entree)?;
        matiere::ecrire_livre(demande.sortie, &livre)?;

        let mut images = Vec::new();
        for trouve in disque::lister(demande.entree).map_err(en_erreur)? {
            if trouve.sorte != Sorte::Fichier || trouve.chemin == LIVRE {
                continue;
            }
            if trouve.chemin.starts_with(MEDIA) {
                images.push(trouve);
            } else {
                // Ce module ne sait pas ce que c'est : il le transmet.
                let copie = demande.sortie.join(&trouve.chemin);
                disque::copier(&trouve.reel, &copie).map_err(en_erreur)?;
            }
        }
        let faites = en_parallele(&images, demande.threads, |image| {
            une_image(image, demande.sortie, &reglages)
        })?;
        Ok(raconter(&images, &faites, livre.couverture.as_deref()))
    }
}

/// Ce qu'une image pesait, ce qu'elle pèse, et ce qui lui est arrivé.
struct Faite {
    avant: usize,
    apres: usize,
    traitee: Traitee,
}

/// Traite une image et l'écrit dans le dossier de sortie.
fn une_image(image: &Trouve, sortie: &Path, reglages: &Reglages) -> Result<Faite, ErreurModule> {
    let contenu =
        fs::read(&image.reel).map_err(|cause| ErreurMatiere::fichier(&image.reel, cause))?;
    let mut traitee = traiter(&contenu, reglages);
    let nouveau = traitee.nouveau.take();
    let ecrit = nouveau.as_deref().unwrap_or(&contenu);
    let vers = sortie.join(&image.chemin);
    if let Some(dossier) = vers.parent() {
        fs::create_dir_all(dossier).map_err(|cause| ErreurMatiere::fichier(dossier, cause))?;
    }
    fs::write(&vers, ecrit).map_err(|cause| ErreurMatiere::fichier(&vers, cause))?;
    tracing::debug!(
        image = image.chemin,
        avant = ?traitee.avant,
        apres = ?traitee.apres,
        octets_avant = contenu.len(),
        octets_apres = ecrit.len(),
        raison = traitee.raison,
        "image traitée"
    );
    Ok(Faite {
        avant: contenu.len(),
        apres: ecrit.len(),
        traitee,
    })
}

/// Fait un travail sur chaque élément, plusieurs à la fois. Les résultats sont rendus dans
/// l'ordre des éléments, quel que soit celui qui finit le premier.
fn en_parallele<T: Sync, R: Send>(
    elements: &[T],
    threads: usize,
    travail: impl Fn(&T) -> Result<R, ErreurModule> + Sync,
) -> Result<Vec<R>, ErreurModule> {
    let suivant = AtomicUsize::new(0);
    // Un thread ne connaît pas le nom du module qui l'a lancé : les logs le perdraient.
    let module = tracing::Span::current();
    let un_thread = || {
        let _garde = module.enter();
        let mut faits = Vec::new();
        loop {
            let rang = suivant.fetch_add(1, Ordering::Relaxed);
            let Some(element) = elements.get(rang) else {
                return faits;
            };
            faits.push((rang, travail(element)));
        }
    };
    let mut faits = Vec::new();
    thread::scope(|tous| {
        let nombre = threads.clamp(1, elements.len().max(1));
        let lances: Vec<_> = (0..nombre).map(|_| tous.spawn(un_thread)).collect();
        for lance in lances {
            let rendus = lance.join();
            faits.extend(
                rendus.map_err(|_| ErreurModule::Autre("un thread s'est arrêté".to_string()))?,
            );
        }
        Ok::<(), ErreurModule>(())
    })?;
    faits.sort_by_key(|(rang, _)| *rang);
    faits.into_iter().map(|(_, fait)| fait).collect()
}

/// Dit à l'utilisateur ce qui a été fait, et ce qui n'a pas pu l'être.
fn raconter(images: &[Trouve], faites: &[Faite], couverture: Option<&str>) -> Vec<Signalement> {
    let mut signalements = Vec::new();
    let mut trop_grandes = Vec::new();
    let (mut nombre, mut avant, mut apres) = (0, 0, 0);
    for (image, faite) in images.iter().zip(faites) {
        let nom = image.chemin.strip_prefix(MEDIA).unwrap_or(&image.chemin);
        if faite.apres < faite.avant {
            nombre += 1;
            avant += faite.avant;
            apres += faite.apres;
        }
        match faite.traitee.sort {
            Sort::Juste => {}
            Sort::TropGrande => trop_grandes.push(nom),
            Sort::Abimee => {
                let signalement = Signalement::a_verifier("damaged-image");
                signalements.push(
                    signalement
                        .sur_le_sujet(Sujet::Manque, &[])
                        .dans_fichier(nom),
                );
            }
        }
        let (largeur, hauteur) = faite.traitee.avant;
        let petite = largeur < PETITE_COUVERTURE.0 && hauteur < PETITE_COUVERTURE.1;
        if couverture == Some(nom) && largeur > 0 && petite {
            let signalement = Signalement::info("small-cover")
                .avec("width", largeur)
                .avec("height", hauteur);
            signalements.push(signalement.dans_fichier(nom));
        }
    }
    if !trop_grandes.is_empty() {
        let signalement = Signalement::info("image-not-reduced")
            .avec("count", trop_grandes.len())
            .avec("names", trop_grandes.join(", "));
        signalements.push(signalement);
    }
    if nombre > 0 {
        let signalement = Signalement::info("images-lightened")
            .avec("count", nombre)
            .avec("before", avant.div_ceil(1000))
            .avec("after", apres.div_ceil(1000));
        signalements.push(signalement);
    }
    tracing::info!(images = images.len(), allegees = nombre, "images traitées");
    signalements
}

fn en_erreur(echec: Echec) -> ErreurMatiere {
    ErreurMatiere::fichier(&echec.chemin, echec.cause)
}
