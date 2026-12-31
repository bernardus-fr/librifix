//! Les appels et les notes mal écrits : `[2` au lieu de `[2]` (NOT-14).
//!
//! Un signe oublié ne prouve rien tout seul. Il faut que la note manque justement de l'autre
//! côté : un appel mal écrit vers une note que rien n'appelle, ou une note mal écrite à la place
//! d'un numéro absent. Même alors, le texte reste tel quel : c'est à l'utilisateur de dire.

use std::collections::{HashMap, HashSet};

use librifix_contrat::signalement::Signalement;
use librifix_contrat::texte_brut::Fichier;

use crate::convention::Convention;
use crate::notes::{self, Notes};
use crate::texte::lignes::Ligne;
use crate::texte::{Morceau, analyser, appels_de, extrait};

/// Le texte et les notes d'une partie.
pub struct Partie<'a> {
    pub fichier: &'a str,
    pub fichier_notes: &'a str,
    pub titre: &'a [Ligne],
    pub corps: &'a [Ligne],
    pub notes: &'a Notes,
}

/// Ce qui a été trouvé.
#[derive(Default)]
pub struct Trouvees {
    pub signalements: Vec<Signalement>,
    /// Les notes dont l'appel est peut-être mal écrit : leur fichier et leur ligne. Dire aussi
    /// qu'elles ne sont jamais appelées poserait deux fois la même question.
    pub soupconnees: HashSet<(String, u32)>,
}

/// Cherche les appels et les notes mal écrits d'une partie.
pub fn chercher(partie: &Partie, convention: &Convention, trouvees: &mut Trouvees) {
    chercher_notes(partie, convention, trouvees);
    chercher_appels(partie, convention, trouvees);
}

/// Cherche des appels mal écrits, vers des notes que rien n'appelle.
fn chercher_appels(partie: &Partie, convention: &Convention, trouvees: &mut Trouvees) {
    let texte = partie.titre.iter().chain(partie.corps);
    let dans_les_notes = partie.notes.notes.iter().flat_map(|note| &note.lignes);
    let appels = appels_de(texte.clone().chain(dans_les_notes), convention);
    let appelees: HashSet<&str> = appels.iter().map(|appel| appel.marque.as_str()).collect();
    let mut manquantes: HashMap<&str, u32> = HashMap::new();
    for note in &partie.notes.notes {
        if !appelees.contains(note.marque.as_str()) {
            manquantes.entry(&note.marque).or_insert(note.numero_ligne);
        }
    }
    if manquantes.is_empty() {
        return;
    }
    for ligne in texte {
        let mut textes = Vec::new();
        relever_textes(
            &analyser(&ligne.texte, convention, ligne.numero),
            &mut textes,
        );
        for texte in textes {
            for (nombre, ecrit) in ressemblances(&texte, convention) {
                let Some(ligne_de_la_note) = manquantes.get(nombre.as_str()).copied() else {
                    continue;
                };
                let signalement = Signalement::a_verifier("maybe-reference")
                    .avec("note", nombre.as_str())
                    .avec("text", ecrit)
                    .dans(partie.fichier, ligne.numero);
                if convention.reponses.connait(&signalement) {
                    continue;
                }
                manquantes.remove(nombre.as_str());
                trouvees.signalements.push(signalement);
                let place = (partie.fichier_notes.to_string(), ligne_de_la_note);
                trouvees.soupconnees.insert(place);
            }
        }
    }
}

/// Rend ce qui ressemble à un appel : son numéro, et ce qui est écrit.
fn ressemblances(texte: &str, convention: &Convention) -> Vec<(String, String)> {
    let mut toutes = Vec::new();
    for fautes in &convention.fautes_appels {
        for trouvee in fautes.chercher(texte) {
            let ecrit = texte[trouvee.place].to_string();
            toutes.push((trouvee.nombre, ecrit));
        }
    }
    toutes
}

/// Rend les textes d'une ligne, sans les appels déjà reconnus.
fn relever_textes(morceaux: &[Morceau], textes: &mut Vec<String>) {
    for morceau in morceaux {
        match morceau {
            Morceau::Texte(texte) => textes.push(texte.clone()),
            Morceau::Style(_, dedans) => relever_textes(dedans, textes),
            Morceau::Appel(_) | Morceau::Code { .. } | Morceau::Retour => {}
        }
    }
}

/// Cherche des notes mal écrites, avalées par la note d'avant ou restées au-dessus.
fn chercher_notes(partie: &Partie, convention: &Convention, trouvees: &mut Trouvees) {
    let notes = &partie.notes.notes;
    let marques: HashSet<&str> = notes.iter().map(|note| note.marque.as_str()).collect();
    let numero = |rang: usize| notes.get(rang)?.marque.parse::<u64>().ok();
    let mut signaler = |ligne: &Ligne, fichier: &str, convient: &dyn Fn(u64) -> bool| {
        let (marque, _) = debut_mal_ecrit(ligne, convention)?;
        let nombre: u64 = marque.parse().ok()?;
        if marques.contains(marque.as_str()) || !convient(nombre) {
            return None;
        }
        let signalement = Signalement::a_verifier("maybe-note")
            .avec("note", marque)
            .avec("text", extrait(&ligne.texte))
            .dans(fichier, ligne.numero);
        // Une note appelée depuis deux chapitres est copiée dans les deux.
        let deja = trouvees.signalements.contains(&signalement);
        if !deja && !convention.reponses.connait(&signalement) {
            trouvees.signalements.push(signalement);
        }
        Some(nombre)
    };

    // Au-dessus de la première : dans leur fichier, ou restées dans le texte.
    let mut suivante = numero(0);
    let au_dessus = |suivante: Option<u64>| {
        move |n: u64| suivante.is_none_or(|suivante| n.checked_add(1) == Some(suivante))
    };
    for ligne in partie.notes.titre.iter().rev() {
        suivante = signaler(ligne, partie.fichier_notes, &au_dessus(suivante)).or(suivante);
    }
    if partie.fichier == partie.fichier_notes
        && let Some(premiere) = notes.first()
    {
        let avant = partie.corps.iter().rev();
        let avant = avant.filter(|l| l.numero < premiere.numero_ligne && !l.est_vide());
        for ligne in avant {
            let trouvee = signaler(ligne, partie.fichier, &au_dessus(suivante));
            if trouvee.is_none() {
                break;
            }
            suivante = trouvee;
        }
    }
    // Avalées par la note d'avant.
    for (rang, note) in notes.iter().enumerate() {
        let mut courante = numero(rang);
        let suivante = numero(rang + 1);
        for ligne in note.lignes.iter().skip(1) {
            let convient = |n: u64| {
                courante.is_some_and(|courante| {
                    let entre = suivante.is_some_and(|suivante| n < suivante);
                    n > courante && (entre || n - courante == 1)
                })
            };
            courante = signaler(ligne, partie.fichier_notes, &convient).or(courante);
        }
    }
}

/// Reconnaît une note dont le numéro est mal écrit : `2] Deux.` donne 2 et « Deux. ».
fn debut_mal_ecrit(ligne: &Ligne, convention: &Convention) -> Option<(String, String)> {
    if notes::debut(ligne, convention).is_some() {
        return None;
    }
    let texte = ligne.texte.as_str();
    convention.fautes_notes.iter().find_map(|fautes| {
        let premiere = fautes.chercher(texte).into_iter().next()?;
        let suite = texte[premiere.place.end..].trim().to_string();
        (premiere.place.start == 0).then_some((premiere.nombre, suite))
    })
}

/// Récrit les lignes que l'utilisateur a reconnues comme mal écrites, avant toute lecture. Ses
/// fichiers ne changent pas : seule la copie lue ici est corrigée (SIG-10).
pub fn corriger(fichiers: &mut [Fichier], convention: &Convention) {
    let reponses = &convention.reponses;
    for fichier in fichiers {
        let notes = reponses.lignes("maybe-note", &fichier.chemin, "is-note");
        let appels = reponses.valeurs("maybe-reference", &fichier.chemin, "is-reference");
        if notes.is_empty() && appels.is_empty() {
            continue;
        }
        for ligne in &mut fichier.lignes {
            for (numero, ecrit) in &appels {
                if *numero == ligne.numero
                    && let Some(corrige) = corriger_appel(&ligne.texte, ecrit, convention)
                {
                    ligne.texte = corrige;
                }
            }
            if notes.contains(&ligne.numero)
                && let Some(corrige) = corriger_note(&ligne.texte, convention)
            {
                ligne.texte = corrige;
            }
        }
    }
}

fn corriger_appel(texte: &str, ecrit: &str, convention: &Convention) -> Option<String> {
    let trouvees = convention.fautes_appels.iter();
    let mut trouvees = trouvees.flat_map(|fautes| fautes.chercher(texte));
    let trouvee = trouvees.find(|t| &texte[t.place.clone()] == ecrit)?;
    let juste = convention.appels.first()?.ecrire(&trouvee.nombre, "");
    let mut corrige = texte.to_string();
    corrige.replace_range(trouvee.place, &juste);
    Some(corrige)
}

fn corriger_note(texte: &str, convention: &Convention) -> Option<String> {
    let mut ligne = Ligne {
        numero: 0,
        page: None,
        retrait: 0,
        texte: texte.trim().to_string(),
    };
    let (marque, suite) = debut_mal_ecrit(&ligne, convention)?;
    convention.debuts_notes.iter().find_map(|motif| {
        ligne.texte = motif.ecrire(&marque, &suite).trim().to_string();
        let relue = notes::debut(&ligne, convention)?;
        // Un motif sans texte, comme `[{n}]`, perdrait celui de la note.
        (relue.0 == marque && relue.1.texte == suite).then(|| ligne.texte.clone())
    })
}
