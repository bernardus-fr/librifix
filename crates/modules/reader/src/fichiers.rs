//! Reconnaître les fichiers à leur nom : quelle partie du livre, ou les notes de laquelle.

use std::cmp::Ordering;
use std::collections::BTreeSet;

use librifix_contrat::livre::{Genre, Objet, Partie, SortePartie};
use librifix_contrat::signalement::Signalement;
use librifix_contrat::texte_brut::Fichier;
use librifix_motifs::noms::Nom;
use librifix_motifs::{Case, Motif};

use crate::convention::Convention;

/// Une partie du livre et les fichiers qui la contiennent.
pub struct PartieTrouvee<'a> {
    pub genre: Genre,
    pub texte: &'a Fichier,
    pub notes: Option<&'a Fichier>,
    /// Sa place parmi les sortes de parties.
    rang: usize,
}

/// Les fichiers d'un livre, rangés selon leur rôle.
pub struct Classement<'a> {
    /// Les parties, dans l'ordre du livre.
    pub parties: Vec<PartieTrouvee<'a>>,
    /// La table des matières écrite par l'auteur, s'il y en a une.
    pub table: Option<&'a Fichier>,
}

/// Classe les fichiers et les met dans l'ordre du livre.
pub fn classer<'a>(
    fichiers: &'a [Fichier],
    convention: &Convention,
) -> (Classement<'a>, Vec<Signalement>) {
    let mut signalements = Vec::new();
    let mut parties: Vec<PartieTrouvee> = Vec::new();
    let mut notes = Vec::new();
    let mut table: Option<&Fichier> = None;
    for fichier in fichiers {
        let nom = Nom::new(sans_extension(&fichier.chemin));
        let motifs = convention.fichiers_notes.iter();
        let de_la_partie = motifs.filter_map(|motif| {
            let trouve = motif.nom(&nom)?;
            reconnaitre(&Nom::new(nom.case(&trouve, Case::Fichier)?), convention)
        });
        // Les notes d'abord : « notes chapitre 1 » ne doit pas être pris pour autre chose.
        if let Some((_, genre)) = de_la_partie.into_iter().next() {
            notes.push((fichier, genre));
        } else if porte_un_nom(&fichier.chemin, &convention.table_des_matieres) {
            match table {
                None => table = Some(fichier),
                Some(autre) => {
                    let signalement = Signalement::a_verifier("duplicate-contents")
                        .avec("other", autre.chemin.as_str());
                    signalements.push(signalement.dans_fichier(&fichier.chemin));
                }
            }
        } else if let Some((rang, genre)) = reconnaitre(&nom, convention) {
            if let Some(autre) = parties.iter().find(|p| p.genre == genre) {
                // FIC-5 : choisir l'un des deux ferait disparaître l'autre.
                let signalement = Signalement::bloquant("duplicate-part")
                    .avec("other", autre.texte.chemin.as_str());
                signalements.push(signalement.dans_fichier(&fichier.chemin));
                continue;
            }
            parties.push(PartieTrouvee {
                genre,
                texte: fichier,
                notes: None,
                rang,
            });
        } else {
            signalements.push(Signalement::bloquant("unknown-text").dans_fichier(&fichier.chemin));
        }
    }
    for (fichier, genre) in notes {
        let partie = parties.iter_mut().find(|p| p.genre == genre);
        let signalement = match partie {
            None => Signalement::bloquant("notes-without-text"),
            Some(partie) => match partie.notes {
                None => {
                    partie.notes = Some(fichier);
                    continue;
                }
                Some(autre) => {
                    Signalement::bloquant("duplicate-notes").avec("other", autre.chemin.as_str())
                }
            },
        };
        signalements.push(signalement.dans_fichier(&fichier.chemin));
    }
    signalements.extend(chercher_trous(&parties));
    signalements.extend(ordonner(&mut parties, &convention.ordre));
    (Classement { parties, table }, signalements)
}

/// Reconnaît une partie à son nom, et rend aussi sa place dans l'ordre du livre.
pub fn reconnaitre(nom: &Nom, convention: &Convention) -> Option<(usize, Genre)> {
    let mut parties = convention.parties.iter().enumerate();
    parties.find_map(|(rang, (sorte, motifs))| {
        motifs.iter().find_map(|motif| {
            let trouve = motif.nom(nom)?;
            let numero = match trouve.nombre(nom.simple()) {
                Some(numero) => Some(numero.parse().ok()?),
                None => None,
            };
            let genre = Genre {
                sorte: sorte.clone(),
                numero,
                nom: nom.case(&trouve, Case::Texte).map(str::to_string),
                inconnus: Objet::new(),
            };
            Some((rang, genre))
        })
    })
}

/// Dit si un fichier porte un de ces noms.
pub fn porte_un_nom(chemin: &str, motifs: &[Motif]) -> bool {
    let nom = Nom::new(sans_extension(chemin));
    motifs.iter().any(|motif| motif.nom(&nom).is_some())
}

/// Rend `chapitre1` pour `textes/chapitre1.txt`.
fn sans_extension(chemin: &str) -> &str {
    let nom = chemin.rsplit('/').next().unwrap_or(chemin);
    nom.rsplit_once('.').map_or(nom, |(avant, _)| avant)
}

/// Cherche les numéros qui manquent, comme 3 dans les chapitres 1, 2, 4 (FIC-7).
fn chercher_trous(parties: &[PartieTrouvee]) -> Vec<Signalement> {
    let rangs: BTreeSet<usize> = parties.iter().map(|p| p.rang).collect();
    let mut signalements = Vec::new();
    for rang in rangs {
        let memes = parties.iter().filter(|p| p.rang == rang);
        let mut numeros: Vec<(u32, &str)> = memes
            .filter_map(|p| Some((p.genre.numero?, p.texte.chemin.as_str())))
            .collect();
        numeros.sort_unstable();
        for paire in numeros.windows(2) {
            let [(avant, _), (apres, fichier)] = paire else {
                continue;
            };
            let manquants = match apres - avant {
                0 | 1 => continue,
                2 => (avant + 1).to_string(),
                _ => format!("{}-{}", avant + 1, apres - 1),
            };
            let signalement = Signalement::a_verifier("missing-number").avec("numbers", manquants);
            signalements.push(signalement.dans_fichier(fichier));
        }
    }
    signalements
}

/// Met les parties dans l'ordre du livre, ou dans celui voulu par l'utilisateur (FIC-3).
fn ordonner(parties: &mut [PartieTrouvee], ordre: &[String]) -> Vec<Signalement> {
    let voulus: Vec<Nom> = ordre.iter().map(|nom| Nom::new(sans_txt(nom))).collect();
    let place = |partie: &PartieTrouvee| {
        let nom = Nom::new(sans_extension(&partie.texte.chemin));
        voulus
            .iter()
            .position(|voulu| voulu.simple() == nom.simple())
    };
    let mut signalements = Vec::new();
    if !ordre.is_empty() {
        for partie in parties.iter().filter(|p| place(p).is_none()) {
            let signalement = Signalement::a_verifier("not-in-order").sur_reglage("order");
            signalements.push(signalement.dans_fichier(&partie.texte.chemin));
        }
        for (rang, nom) in ordre.iter().enumerate() {
            if !parties.iter().any(|p| place(p) == Some(rang)) {
                let signalement = Signalement::a_verifier("unknown-in-order");
                signalements.push(signalement.avec("name", nom.as_str()).sur_reglage("order"));
            }
        }
    }
    parties.sort_by(|a, b| {
        let choisi = match (place(a), place(b)) {
            (Some(a), Some(b)) => a.cmp(&b),
            (Some(_), None) => Ordering::Less,
            (None, Some(_)) => Ordering::Greater,
            (None, None) => Ordering::Equal,
        };
        choisi
            .then(a.rang.cmp(&b.rang))
            .then(a.genre.numero.cmp(&b.genre.numero))
            .then(a.texte.chemin.cmp(&b.texte.chemin))
    });
    signalements
}

/// Dans la liste `order`, l'extension est facultative.
fn sans_txt(nom: &str) -> &str {
    let court = nom
        .len()
        .checked_sub(4)
        .and_then(|fin| nom.split_at_checked(fin));
    match court {
        Some((avant, fin)) if fin.eq_ignore_ascii_case(".txt") => avant,
        _ => nom,
    }
}

impl PartieTrouvee<'_> {
    /// Crée la partie du livre, encore vide.
    pub fn creer(&self) -> Partie {
        let mut partie = Partie::new(SortePartie::Autre);
        partie.genre = self.genre.clone();
        partie
    }
}
