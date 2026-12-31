//! Les notes écrites à la fin d'un texte, sans fichier à part (NOT-2).
//!
//! La preuve qu'une ligne est une note, c'est que le texte l'appelle. Un titre comme
//! « Notes » ou un trait la renforce. Sans preuve, le texte reste tel quel.

use std::collections::BTreeSet;
use std::ops::Range;

use librifix_contrat::livre::SortePartie;
use librifix_contrat::signalement::Signalement;
use librifix_motifs::noms::Nom;

use crate::convention::{Convention, Placement};
use crate::notes::partage::{entete, titre_simple};
use crate::notes::{self, Decision, Notes};
use crate::structure::decoupe::nommer;
use crate::structure::noms::{correspond, nommee_dans_un_texte, sans_separateur};
use crate::structure::sommaire::texte_du_titre;
use crate::texte::lignes::Ligne;
use crate::texte::{Appel, Morceau, analyser, appels_de};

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
    retirer(lignes, trouvees.debut..trouvees.fin, convention);
    (trouvees.lues, signalements)
}

/// Retire des notes d'un texte. Ce qui les suivait n'appelle plus rien en tête de ligne : dans
/// une bibliographie, « [1] Turing » n'est pas un appel à la note 1.
pub fn retirer(lignes: &mut Vec<Ligne>, notes: Range<usize>, convention: &Convention) {
    let debut = notes.start;
    let premiere = lignes[debut].avec_texte("");
    lignes.drain(notes);
    if convention.ligne_vide {
        // Sans elle, le paragraphe d'avant les notes et celui d'après n'en feraient qu'un.
        lignes.insert(debut, premiere);
    }
    let echappement = convention.echappement.as_str();
    for ligne in &mut lignes[debut..] {
        let morceaux = analyser(&ligne.texte, convention, ligne.numero);
        if !echappement.is_empty() && matches!(morceaux.first(), Some(Morceau::Appel(_))) {
            ligne.texte.insert_str(0, echappement);
        }
    }
}

/// Dit si un texte finit par ses propres notes.
pub fn a_ses_notes(lignes: &[Ligne], convention: &Convention) -> bool {
    let trouvees = chercher(lignes, false, convention);
    trouvees.is_some_and(|trouvees| trouvees.appelees > 0)
}

/// Cherche, à la fin du dernier chapitre d'un fichier coupé, les notes de tout le fichier.
///
/// `autres` sont les textes des autres chapitres, et `titres` ceux qui peuvent annoncer leurs
/// notes, simplifiés. Rend les lignes à retirer du chapitre, et
/// la première à lire : les traits au-dessus sont laissés.
pub fn partagees(
    lignes: &[Ligne],
    autres: &[&[Ligne]],
    titres: &BTreeSet<String>,
    convention: &Convention,
) -> Option<(Range<usize>, usize)> {
    if convention.placement == Placement::Fichier {
        return None;
    }
    let titre = lignes.iter().position(|ligne| !ligne.est_vide())?;
    let est_une_note = |ligne: &Ligne| notes::debut(ligne, convention).is_some();
    let est_un_entete = |ligne: &Ligne| {
        entete(ligne, convention).is_some() || titres.contains(&titre_simple(ligne, convention))
    };
    let suivante = |i: usize| {
        let passe =
            |l: &&Ligne| !l.est_vide() && !est_un_trait(&l.texte, convention) && !est_un_entete(l);
        lignes[i + 1..].iter().find(passe)
    };
    let mene_aux_notes = |i: usize| suivante(i).is_some_and(est_une_note);
    let annonce_i = (titre + 1..lignes.len())
        .find(|i| est_un_titre_de_notes(&lignes[*i], convention) && mene_aux_notes(*i));
    let premiere = annonce_i.map_or_else(|| debut_des_groupes(lignes, titre, convention), Some)?;
    let (debut, au_dessus) = annonce(lignes, premiere, convention);
    if debut <= titre {
        return None;
    }
    // Deux titres de notes à la suite : le premier est lu avec elles.
    let au_dessus = au_dessus.first().map(|titre| titre.numero);
    let au_dessus = lignes[..premiere]
        .iter()
        .position(|ligne| Some(ligne.numero) == au_dessus);
    let premiere = au_dessus.unwrap_or(premiere);
    // Un titre qui n'annonce pas de notes les arrête, comme « Bibliographie » (NOT-11).
    let derniere = lignes.iter().rposition(est_une_note)?;
    let arrete = |i: &usize| {
        let bibliographie = nommer(&lignes[*i].texte, convention)
            .is_some_and(|debut| debut.genre.sorte == SortePartie::Bibliographie);
        est_un_titre(&lignes[*i], convention)
            && (bibliographie || !est_un_entete(&lignes[*i]) || !mene_aux_notes(*i))
    };
    let mut suite = premiere + 1..lignes.len();
    let fin = suite
        .find(|i| *i > premiere && arrete(i))
        .unwrap_or(lignes.len());
    let bloc = &lignes[premiere..fin];
    if derniere < premiere || !bloc.iter().any(est_une_note) {
        return None;
    }

    let marques: Vec<String> = bloc
        .iter()
        .filter_map(|ligne| Some(notes::debut(ligne, convention)?.0))
        .collect();
    let distinctes: BTreeSet<&String> = marques.iter().collect();
    let ici = marques_appelees(&lignes[..debut], convention);
    let ailleurs = autres
        .iter()
        .flat_map(|texte| marques_appelees(texte, convention))
        .collect::<BTreeSet<String>>();
    let plusieurs = distinctes.len() < marques.len() || bloc.iter().any(est_un_entete);
    // Si ce chapitre appelle toutes les notes, ce sont les siennes.
    let a_lui = !plusieurs && distinctes.iter().all(|marque| ici.contains(*marque));
    if a_lui || !distinctes.iter().any(|marque| ailleurs.contains(*marque)) {
        return None;
    }
    let annoncees = annonce_i.is_some() || debut < premiere;
    let prouvees = annoncees
        || distinctes
            .iter()
            .all(|marque| ici.contains(*marque) || ailleurs.contains(*marque));
    prouvees.then_some((debut..fin, premiere))
}

/// Remonte depuis la dernière note, même si les numéros repartent à 1.
fn debut_des_groupes(lignes: &[Ligne], titre: usize, convention: &Convention) -> Option<usize> {
    let mut debut = notes::debut_a_la_fin(lignes, false, convention)?;
    while let Some(avant) = lignes[..debut].iter().rposition(|ligne| !ligne.est_vide()) {
        if avant <= titre {
            break;
        }
        if entete(&lignes[avant], convention).is_some() {
            debut = avant;
        } else if notes::debut(&lignes[avant], convention).is_some() {
            debut = notes::debut_a_la_fin(&lignes[..=avant], false, convention)?;
        } else {
            break;
        }
    }
    Some(debut)
}

/// Rend les numéros appelés dans un texte, sauf en tête de ligne : c'est peut-être une liste.
fn marques_appelees(texte: &[Ligne], convention: &Convention) -> BTreeSet<String> {
    let appels = relever_appels(texte, convention);
    appels.into_iter().map(|appel| appel.marque).collect()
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

pub fn est_un_titre_de_notes(ligne: &Ligne, convention: &Convention) -> bool {
    let texte = texte_du_titre(ligne, convention);
    let nom = Nom::new(sans_separateur(&texte, convention));
    correspond(&nom, &convention.titres_notes)
}

/// Dit si une ligne sépare le texte des notes : le même signe, trois fois ou plus, ou une
/// coupure entre deux scènes.
pub fn est_un_trait(texte: &str, convention: &Convention) -> bool {
    let trait_ = |signe: &String| {
        let signes = texte.split_whitespace().collect::<String>();
        !signe.is_empty()
            && signes.matches(signe.as_str()).count() >= 3
            && signes.replace(signe.as_str(), "").is_empty()
    };
    convention.est_un_separateur(texte) || convention.traits_notes.iter().any(trait_)
}

/// Dit si une ligne est sûrement un titre : écrite avec un signe, ou au nom d'une partie
/// connue, comme « Bibliographie ».
fn est_un_titre(ligne: &Ligne, convention: &Convention) -> bool {
    convention.est_un_intertitre(&ligne.texte)
        || nommee_dans_un_texte(&ligne.texte, convention).is_some()
}

fn relever_appels(texte: &[Ligne], convention: &Convention) -> Vec<Appel> {
    // Un numéro en tête de ligne est peut-être celui d'une liste : il ne prouve rien.
    let sans_numero = |ligne: &Ligne| {
        notes::debut(ligne, convention).map_or_else(|| ligne.clone(), |(_, suite)| suite)
    };
    let lignes: Vec<Ligne> = texte.iter().map(sans_numero).collect();
    appels_de(&lignes, convention)
}

/// Compte les notes appelées dans un texte, avec les règles des vrais appels (NOT-8).
fn compter_appelees(texte: &[Ligne], notes: &Notes, convention: &Convention) -> usize {
    let appels = relever_appels(texte, convention);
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
