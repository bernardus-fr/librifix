//! Les notes : les trouver dans leur fichier, et décider quels appels y mènent.

pub mod fautes;
pub mod fin_de_texte;
pub mod partage;

use std::collections::{HashMap, HashSet};

use crate::convention::Convention;
use crate::texte::Appel;
use crate::texte::lignes::Ligne;
use librifix_motifs::Case;

/// Une note lue.
#[derive(Debug, Clone, PartialEq)]
pub struct Note {
    /// Son numéro.
    pub marque: String,
    /// La ligne où elle commence.
    pub numero_ligne: u32,
    /// Son texte. La première ligne ne contient plus le numéro.
    pub lignes: Vec<Ligne>,
}

/// Ce que contient un fichier de notes.
#[derive(Debug, Default)]
pub struct Notes {
    /// Les lignes écrites avant la première note, comme « Notes du chapitre 1 ».
    pub titre: Vec<Ligne>,
    pub notes: Vec<Note>,
}

/// Reconnaît le début d'une note : son numéro, et la ligne sans ce numéro.
pub fn debut(ligne: &Ligne, convention: &Convention) -> Option<(String, Ligne)> {
    let texte = ligne.texte.as_str();
    convention.debuts_notes.iter().find_map(|motif| {
        let trouve = motif.ligne(texte)?;
        let marque = trouve.nombre(texte)?;
        let suite = trouve.place(Case::Texte).map_or("", |place| &texte[place]);
        Some((marque, ligne.avec_texte(suite.trim())))
    })
}

/// Lit des notes. Chacune continue jusqu'au début de la suivante (NOT-3).
pub fn lire(lignes: &[Ligne], convention: &Convention) -> Notes {
    let mut lues = Notes::default();
    for ligne in lignes {
        if let Some((marque, premiere)) = debut(ligne, convention) {
            lues.notes.push(Note {
                marque,
                numero_ligne: ligne.numero,
                lignes: vec![premiere],
            });
        } else if let Some(note) = lues.notes.last_mut() {
            note.lignes.push(ligne.clone());
        } else if !ligne.est_vide() {
            lues.titre.push(ligne.clone());
        }
    }
    lues
}

/// Cherche où commencent les notes écrites à la fin d'un texte (NOT-2).
///
/// Part de la dernière et remonte tant que les numéros diminuent : un paragraphe du texte
/// qui commence par un numéro n'est pas pris pour une note. Avec `strict`, un numéro répété
/// arrête aussi la recherche.
pub fn debut_a_la_fin(lignes: &[Ligne], strict: bool, convention: &Convention) -> Option<usize> {
    let mut place = None;
    let mut suivant = u64::MAX;
    for (i, ligne) in lignes.iter().enumerate().rev() {
        if let Some((marque, _)) = debut(ligne, convention) {
            // Un nombre démesuré n'est pas un numéro de note : la ligne est du texte.
            let Ok(numero) = marque.parse() else {
                continue;
            };
            if numero > suivant || strict && numero == suivant {
                break;
            }
            suivant = numero;
            place = Some(i);
        }
    }
    place
}

/// Ce qu'on fait d'un candidat.
#[derive(Debug, Clone, PartialEq)]
pub enum Decision {
    /// C'est un appel de la note qui porte cet identifiant.
    Lier(String),
    /// Aucune note ne porte ce numéro : il reste dans le texte (NOT-1).
    SansNote,
    /// La note existe, mais ce n'est pas encore son tour (NOT-8).
    TropTot,
    /// La note est appelée une fois de plus, dans une convention où c'est douteux.
    Repete(String),
}

/// Décide du sort de chaque candidat, dans l'ordre du texte.
///
/// `ids` donne l'identifiant de chaque note, dans l'ordre des notes, par numéro.
pub fn decider(appels: &[&Appel], ids: &[(String, String)], en_ordre: bool) -> Vec<Decision> {
    // Si deux notes ont le même numéro, l'appel va à la première (NOT-6).
    let mut rangs: HashMap<&str, usize> = HashMap::new();
    for (rang, (marque, _)) in ids.iter().enumerate() {
        rangs.entry(marque).or_insert(rang);
    }
    let candidats: Vec<Option<usize>> = appels
        .iter()
        .map(|appel| rangs.get(appel.marque.as_str()).copied())
        .collect();
    let premiers = if en_ordre {
        plus_longue_suite(&candidats)
    } else {
        HashSet::new()
    };
    let mut appelees = HashSet::new();
    candidats
        .into_iter()
        .enumerate()
        .map(|(place, rang)| {
            let Some(rang) = rang else {
                return Decision::SansNote;
            };
            let id = ids[rang].1.clone();
            if !en_ordre || premiers.contains(&place) {
                appelees.insert(rang);
                Decision::Lier(id)
            } else if appelees.contains(&rang) {
                Decision::Repete(id)
            } else {
                Decision::TropTot
            }
        })
        .collect()
}

/// Choisit les premiers appels : la plus longue suite de notes qui se suivent.
///
/// Dans « 5 m² … note¹ … note² », la suite 1, 2 est plus longue que 2 seul : le « ² » de
/// « m² » n'est donc pas un appel. Rend la place de chaque appel choisi.
fn plus_longue_suite(candidats: &[Option<usize>]) -> HashSet<usize> {
    // `fins[l]` est la place du dernier appel de la meilleure suite de `l + 1` appels, celle
    // qui se termine par la plus petite note. `avant` permet de remonter la suite.
    let mut fins: Vec<usize> = Vec::new();
    let mut avant: Vec<Option<usize>> = vec![None; candidats.len()];
    for (place, rang) in candidats.iter().enumerate() {
        let Some(rang) = rang else {
            continue;
        };
        let longueur = fins.partition_point(|fin| candidats[*fin] < Some(*rang));
        avant[place] = longueur.checked_sub(1).map(|l| fins[l]);
        match fins.get(longueur) {
            // À égalité, le premier appel de la note est gardé, pas une répétition.
            Some(fin) if candidats[*fin] == Some(*rang) => {}
            Some(_) => fins[longueur] = place,
            None => fins.push(place),
        }
    }
    let mut suite = HashSet::new();
    let mut place = fins.last().copied();
    while let Some(p) = place {
        suite.insert(p);
        place = avant[p];
    }
    suite
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Rend `L` pour un lien, `R` pour une répétition, `T` pour trop tôt, `-` sans note.
    fn decisions(appels: &[u32], notes: &[u32], en_ordre: bool) -> String {
        let appels: Vec<Appel> = appels
            .iter()
            .map(|n| Appel {
                marque: n.to_string(),
                ecrit: format!("({n})"),
                ligne: 1,
            })
            .collect();
        let ids: Vec<(String, String)> = notes
            .iter()
            .map(|n| (n.to_string(), format!("note-{n}")))
            .collect();
        let appels: Vec<&Appel> = appels.iter().collect();
        decider(&appels, &ids, en_ordre)
            .iter()
            .map(|decision| match decision {
                Decision::Lier(_) => 'L',
                Decision::Repete(_) => 'R',
                Decision::TropTot => 'T',
                Decision::SansNote => '-',
            })
            .collect()
    }

    #[test]
    fn not_4_une_note_peut_etre_appelee_plusieurs_fois() {
        assert_eq!(decisions(&[1, 2, 1, 1], &[1, 2], false), "LLLL");
        assert_eq!(decisions(&[1, 2, 1, 1], &[1, 2], true), "LLRR");
    }

    #[test]
    fn not_8_les_premiers_appels_suivent_la_numerotation() {
        assert_eq!(decisions(&[2, 1, 2], &[1, 2], true), "TLL");
        assert_eq!(decisions(&[3, 1, 2, 3], &[1, 2, 3], true), "TLLL");
        // La note 2 n'est jamais appelée : elle est sautée.
        assert_eq!(decisions(&[1, 3], &[1, 2, 3], true), "LL");
        assert_eq!(decisions(&[1978, 1], &[1], true), "-L");
        assert_eq!(decisions(&[2, 1, 2], &[1, 2], false), "LLL");
    }
}
