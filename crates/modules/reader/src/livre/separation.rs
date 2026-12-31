//! Séparer le titre, le texte et les notes de chaque partie.

use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;

use librifix_contrat::signalement::Signalement;
use librifix_contrat::texte_brut;

use crate::conservation::Justifiees;
use crate::convention::Convention;
use crate::notes::fin_de_texte;
use crate::notes::partage::{self, Membre, Source, titre_simple};
use crate::notes::{self, Notes};
use crate::structure::fichiers::{Classement, PartieTrouvee};
use crate::structure::titre;
use crate::texte::images::Images;
use crate::texte::lignes::{self, Ligne};

/// Le texte d'une partie, dont le titre et les notes ont été séparés.
pub struct Separee<'a> {
    pub fichier: &'a str,
    pub fichier_notes: &'a str,
    pub titre: Vec<Ligne>,
    pub corps: Vec<Ligne>,
    pub notes: Notes,
}

/// Des notes écrites à la fin d'un fichier coupé, pour tous ses chapitres.
pub struct Finales<'a> {
    /// Le chapitre où elles sont.
    pub dernier: usize,
    pub retirer: Range<usize>,
    /// Toutes les parties qui viennent de ce fichier.
    pub membres: Vec<usize>,
    pub source: Source<'a>,
}

/// Cherche les notes à la fin de chaque fichier coupé (NOT-12).
pub fn chercher_notes_finales<'a>(
    classement: &Classement<'a>,
    convention: &Convention,
) -> Vec<Finales<'a>> {
    let mut par_fichier: BTreeMap<&'a str, Vec<usize>> = BTreeMap::new();
    for (i, partie) in classement.parties.iter().enumerate() {
        if partie.etendue.is_some() {
            let membres = par_fichier.entry(&partie.texte.chemin).or_default();
            membres.push(i);
        }
    }
    let mut finales = Vec::new();
    for (fichier, membres) in par_fichier {
        let debut = |i: &usize| classement.parties[*i].etendue.as_ref().map(|e| e.start);
        let Some(dernier) = membres.iter().copied().max_by_key(debut) else {
            continue;
        };
        let partie = &classement.parties[dernier];
        // Un fichier de notes l'emporte, celui du chapitre ou de sa partie.
        let dans = |d: &Option<usize>| *d == partie.division;
        if partie.notes.is_some() || classement.notes_partagees.iter().any(|(d, _)| dans(d)) {
            continue;
        }
        let lignes_de = |i: usize| lignes::lire(classement.parties[i].lignes()).0;
        let autres = membres.iter().copied().filter(|i| *i != dernier);
        let autres: Vec<Vec<Ligne>> = autres.map(lignes_de).collect();
        if autres
            .iter()
            .any(|texte| fin_de_texte::a_ses_notes(texte, convention))
        {
            continue;
        }
        let lignes = lignes_de(dernier);
        let titres = autres.iter().chain([&lignes]).flat_map(|texte| {
            let ecrites = texte.iter().filter(|ligne| !ligne.est_vide());
            ecrites.take(1).map(|ligne| titre_simple(ligne, convention))
        });
        let titres: BTreeSet<String> = titres.collect();
        let autres: Vec<&[Ligne]> = autres.iter().map(Vec::as_slice).collect();
        if let Some((retirer, premiere)) =
            fin_de_texte::partagees(&lignes, &autres, &titres, convention)
        {
            finales.push(Finales {
                dernier,
                source: Source {
                    fichier,
                    lignes: lignes[premiere..retirer.end].to_vec(),
                    division: partie.division,
                },
                retirer,
                membres,
            });
        }
    }
    finales
}

/// Répartit les notes qui servent à plusieurs parties. Celles qui ont les leurs n'en
/// reçoivent pas.
pub fn partager_notes<'a>(
    classement: &Classement<'a>,
    finales: &[Finales<'a>],
    separees: &mut [Separee<'a>],
    convention: &Convention,
    justifiees: &mut Justifiees,
    signalements: &mut Vec<Signalement>,
) {
    let dossiers = &classement.dossiers;
    let mut fichiers = Vec::new();
    for (division, fichier) in &classement.notes_partagees {
        fichiers.push(Source {
            fichier: &fichier.chemin,
            lignes: lire_lignes(&fichier.lignes, &fichier.chemin, signalements),
            division: *division,
        });
    }
    let finales = finales.iter().map(|f| (&f.source, Some(&f.membres)));
    for (source, voulus) in finales.chain(fichiers.iter().map(|source| (source, None))) {
        let parties = classement.parties.iter().zip(separees.iter()).enumerate();
        let membres = parties.filter(|(i, (partie, separee))| {
            let dedans = match (voulus, source.division) {
                (Some(voulus), _) => voulus.contains(i),
                (None, Some(d)) => dossiers.remonter(partie.division).any(|m| m == d),
                (None, None) => true,
            };
            dedans && separee.notes.notes.is_empty()
        });
        let membres: Vec<Membre> = membres
            .map(|(place, (partie, separee))| Membre {
                place,
                genre: &partie.genre,
                division: partie.division,
                titre: &separee.titre,
                corps: &separee.corps,
            })
            .collect();
        match partage::repartir(source, &membres, dossiers, convention) {
            Ok(partagees) => {
                signalements.extend(partagees.signalements);
                justifiees.ajouter(source.fichier, partagees.reperes);
                for (place, notes) in partagees.notes {
                    separees[place].notes = notes;
                    separees[place].fichier_notes = source.fichier;
                }
            }
            Err(defauts) => signalements.extend(defauts),
        }
    }
}

/// Lit les fichiers d'une partie, et sépare le titre, le texte et les notes. `retirer` donne
/// les lignes de notes qui servent aussi à d'autres parties.
pub fn separer<'a>(
    trouvee: &PartieTrouvee<'a>,
    retirer: Option<Range<usize>>,
    convention: &Convention,
    images: &Images,
    signalements: &mut Vec<Signalement>,
) -> Separee<'a> {
    let fichier = trouvee.texte.chemin.as_str();
    let texte = trouvee.lignes();
    let mut lignes = lire_lignes(texte, fichier, signalements);
    let retirees = retirer.is_some();
    if let Some(retirer) = retirer {
        fin_de_texte::retirer(&mut lignes, retirer, convention);
    }
    let mut fichier_notes = fichier;
    let mut notes = Notes::default();
    if let Some(texte_notes) = trouvee.notes {
        fichier_notes = texte_notes.chemin.as_str();
        notes = notes::lire(
            &lire_lignes(&texte_notes.lignes, fichier_notes, signalements),
            convention,
        );
        if notes.notes.is_empty() {
            // Sans notes reconnues, ce texte n'aurait pas de place dans le livre.
            let signalement = Signalement::bloquant("no-note-found");
            signalements.push(signalement.dans_fichier(fichier_notes));
        }
        if notes.titre.len() > 1 {
            let signalement = Signalement::a_verifier("text-before-notes");
            signalements.push(signalement.dans(fichier_notes, notes.titre[0].numero));
        }
    }
    let ailleurs = trouvee.notes.is_some() || retirees;
    let (a_la_fin, trouves) = fin_de_texte::separer(&mut lignes, ailleurs, convention, fichier);
    signalements.extend(trouves);
    if !ailleurs {
        notes = a_la_fin;
    }

    if lignes.iter().all(Ligne::est_vide) {
        signalements.push(Signalement::a_verifier("empty-text").dans_fichier(fichier));
    }
    let sorte = &trouvee.genre.sorte;
    let (titre, doute) = titre::prendre(&mut lignes, sorte, fichier, images, convention);
    signalements.extend(doute);
    Separee {
        fichier,
        fichier_notes,
        titre,
        corps: lignes,
        notes,
    }
}

pub fn lire_lignes(
    lignes: &[texte_brut::Ligne],
    fichier: &str,
    signalements: &mut Vec<Signalement>,
) -> Vec<Ligne> {
    let (lignes, retires) = lignes::lire(lignes);
    if retires > 0 {
        let signalement = Signalement::info("control-characters").avec("count", retires);
        signalements.push(signalement.dans_fichier(fichier));
    }
    lignes
}
