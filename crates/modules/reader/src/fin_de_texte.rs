//! Les notes écrites à la fin d'un texte, sans fichier à part (NOT-2).
//!
//! La preuve qu'une ligne est une note, c'est que le texte l'appelle. Un titre comme
//! « Notes » ou un trait la renforce. Sans preuve, le texte reste tel quel.

use std::collections::BTreeSet;

use librifix_contrat::livre::SortePartie;
use librifix_contrat::signalement::Signalement;
use librifix_motifs::noms::Nom;

use crate::convention::{Convention, Placement};
use crate::fichiers::reconnaitre;
use crate::lignes::Ligne;
use crate::notes::{self, Decision, Notes};
use crate::sommaire::texte_du_titre;
use crate::texte::{Appel, analyser, relever};

/// Des notes trouvées à la fin d'un texte.
struct Trouvees {
    /// Où commence ce qui les annonce : un titre, un trait, ou la première note.
    debut: usize,
    premiere: usize,
    /// Où finit la dernière.
    fin: usize,
    /// Vrai si un titre ou un trait les annonce.
    annoncees: bool,
    lues: Notes,
    appelees: usize,
}

/// Sépare un texte et ses notes, si elles sont à la fin. `ailleurs` est vrai si elles ont
/// déjà leur fichier : il l'emporte, et rien n'est retiré du texte.
pub fn separer(
    lignes: &mut Vec<Ligne>,
    ailleurs: bool,
    convention: &Convention,
    fichier: &str,
) -> (Notes, Vec<Signalement>) {
    let rien = (Notes::default(), Vec::new());
    if convention.placement == Placement::Fichier {
        return rien;
    }
    let force = convention.placement == Placement::Fin;
    let Some(trouvees) = chercher(lignes, force, convention) else {
        return rien;
    };
    let numero = lignes[trouvees.premiere].numero;
    let nombre = trouvees.lues.notes.len();
    let signalement = |code: Signalement| code.avec("count", nombre).dans(fichier, numero);
    let prouvees = if trouvees.annoncees {
        trouvees.appelees > 0
    } else {
        trouvees.appelees == nombre
    };
    let lues = !ailleurs && (force || prouvees);
    tracing::debug!(
        fichier,
        ligne = numero,
        nombre,
        appelees = trouvees.appelees,
        annoncees = trouvees.annoncees,
        fichier_a_part = ailleurs,
        lues,
        "notes cherchées à la fin du texte"
    );
    if ailleurs {
        let doute = prouvees.then(|| signalement(Signalement::a_verifier("end-notes-ignored")));
        return (rien.0, doute.into_iter().collect());
    }
    if !lues {
        // Une liste numérotée dont rien n'est appelé n'a rien d'une suite de notes.
        let douteux = trouvees.annoncees || trouvees.appelees > 0;
        let doute = douteux.then(|| {
            signalement(Signalement::a_verifier("maybe-end-notes"))
                .avec("missing", nombre - trouvees.appelees)
        });
        return (rien.0, doute.into_iter().collect());
    }

    let mut signalements = Vec::new();
    if !force {
        signalements.push(signalement(if trouvees.annoncees {
            Signalement::info("end-notes-found")
        } else {
            Signalement::a_verifier("end-notes-guessed")
        }));
    }
    if let Some(douteuse) = suite_douteuse(&trouvees.lues) {
        let signalement = Signalement::a_verifier("text-after-notes");
        signalements.push(signalement.dans(fichier, douteuse));
    }
    lignes.drain(trouvees.debut..trouvees.fin);
    (trouvees.lues, signalements)
}

/// Cherche des notes à la fin d'un texte, avant les titres qui peuvent les suivre.
fn chercher(lignes: &[Ligne], force: bool, convention: &Convention) -> Option<Trouvees> {
    let titre = lignes.iter().position(|ligne| !ligne.est_vide())?;
    let mut fin = lignes.len();
    loop {
        let morceau = &lignes[..fin];
        let souple = notes::debut_a_la_fin(morceau, false, convention)?;
        // Un numéro répété est peut-être une note en double, ou une ligne du texte qui
        // commence par un appel. Seul ce qui annonce les notes permet de trancher.
        let premiere = if force || annonce(morceau, souple, convention).0 < souple {
            souple
        } else {
            notes::debut_a_la_fin(morceau, true, convention)?
        };
        let (debut, titres) = annonce(morceau, premiere, convention);
        let avant = lignes[..debut].iter().rposition(|ligne| !ligne.est_vide());
        if let Some(avant) = avant.filter(|_| debut == premiere && !force)
            && est_un_titre(&lignes[avant], convention)
        {
            // Une bibliographie numérotée, par exemple. Les notes sont peut-être avant elle.
            fin = avant;
            continue;
        }
        if debut <= titre {
            return None;
        }
        let derniere = morceau
            .iter()
            .rposition(|ligne| notes::debut(ligne, convention).is_some())?;
        // Le même titre peut aussi suivre les notes : il n'appartient pas à la dernière.
        let mut suite = derniere + 1..fin;
        if let Some(apres) = suite.find(|i| est_un_titre(&lignes[*i], convention)) {
            fin = apres;
        }
        let mut lues = notes::lire(&lignes[premiere..fin], convention);
        lues.titre = titres;
        let appelees = compter_appelees(&lignes[titre..debut], &lues, convention);
        return Some(Trouvees {
            debut,
            premiere,
            fin,
            annoncees: debut < premiere,
            lues,
            appelees,
        });
    }
}

/// Remonte au-dessus de la première note : un titre des notes, des traits, des lignes vides.
/// Rend où ça commence, et le titre.
fn annonce(lignes: &[Ligne], premiere: usize, convention: &Convention) -> (usize, Vec<Ligne>) {
    let mut debut = premiere;
    let mut titre = Vec::new();
    for (i, ligne) in lignes[..premiere].iter().enumerate().rev() {
        if ligne.est_vide() {
            continue;
        }
        if titre.is_empty() && est_un_titre_de_notes(ligne, convention) {
            titre.push(ligne.avec_texte(&texte_du_titre(ligne, convention)));
        } else if !est_un_trait(&ligne.texte, convention) {
            break;
        }
        debut = i;
    }
    (debut, titre)
}

fn est_un_titre_de_notes(ligne: &Ligne, convention: &Convention) -> bool {
    let texte = texte_du_titre(ligne, convention);
    let nom = Nom::new(texte.trim_end_matches([':', ' ', '\u{a0}', '\u{202f}']));
    let mut motifs = convention.titres_notes.iter();
    motifs.any(|motif| motif.nom(&nom).is_some())
}

/// Dit si une ligne sépare le texte des notes : le même signe, trois fois ou plus, ou une
/// coupure entre deux scènes.
fn est_un_trait(texte: &str, convention: &Convention) -> bool {
    let mut coupures = convention.separateurs.iter();
    let trait_ = |signe: &String| {
        let signes = texte.split_whitespace().collect::<String>();
        !signe.is_empty()
            && signes.matches(signe.as_str()).count() >= 3
            && signes.replace(signe.as_str(), "").is_empty()
    };
    coupures.any(|motif| motif.ligne(texte).is_some()) || convention.traits_notes.iter().any(trait_)
}

/// Dit si une ligne est sûrement un titre : écrite avec un signe, ou au nom d'une partie
/// connue, comme « Bibliographie ».
fn est_un_titre(ligne: &Ligne, convention: &Convention) -> bool {
    let mut signes = convention.intertitres.iter();
    signes.any(|(_, motif)| motif.ligne(&ligne.texte).is_some())
        // « Autre {texte} » reconnaîtrait des phrases ordinaires.
        || reconnaitre(&Nom::new(&ligne.texte), convention)
            .is_some_and(|(_, genre)| genre.sorte != SortePartie::Autre)
}

/// Compte les notes appelées dans un texte, avec les règles des vrais appels (NOT-8).
fn compter_appelees(texte: &[Ligne], notes: &Notes, convention: &Convention) -> usize {
    let mut appels: Vec<Appel> = Vec::new();
    for ligne in texte {
        // Un numéro en tête de ligne est peut-être celui d'une liste : il ne prouve rien.
        let suite = notes::debut(ligne, convention).map(|(_, suite)| suite);
        let morceaux = analyser(&suite.as_ref().unwrap_or(ligne).texte, convention, 0);
        let mut trouves = Vec::new();
        relever(&morceaux, &mut trouves);
        appels.extend(trouves.into_iter().cloned());
    }
    let places = (0..notes.notes.len()).map(|place| place.to_string());
    let marques = notes.notes.iter().map(|note| note.marque.clone());
    let ids: Vec<(String, String)> = marques.zip(places).collect();
    let appels: Vec<&Appel> = appels.iter().collect();
    let decisions = notes::decider(&appels, &ids, convention.appels_en_ordre);
    let liees = decisions.into_iter().filter_map(|decision| match decision {
        Decision::Lier(place) => Some(place),
        Decision::Repete(_) | Decision::TropTot | Decision::SansNote => None,
    });
    liees.collect::<BTreeSet<String>>().len()
}

/// Rend la ligne où la dernière note contient peut-être autre chose qu'elle : elle est la
/// seule à avoir plusieurs lignes.
fn suite_douteuse(notes: &Notes) -> Option<u32> {
    let suite = |note: &notes::Note| {
        let mut suite = note.lignes.iter().skip(1);
        suite.find(|ligne| !ligne.est_vide()).map(|l| l.numero)
    };
    let (derniere, autres) = notes.notes.split_last()?;
    if autres.is_empty() || autres.iter().any(|note| suite(note).is_some()) {
        return None;
    }
    suite(derniere)
}
