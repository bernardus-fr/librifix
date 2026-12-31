//! Le titre d'une partie : la première ligne écrite, sauf quand elle n'en est pas un (TXT-4).

use librifix_contrat::livre::SortePartie;
use librifix_contrat::signalement::Signalement;

use crate::convention::Convention;
use crate::structure::decoupe::{self, a_la_forme, a_un_titre_dessous, nommer};
use crate::texte::images::Images;
use crate::texte::lignes::Ligne;
use crate::texte::{extrait, lire_visible};

/// En dessous, une ligne qui finit par un point peut encore être un titre : « Il pleut. »
const PHRASE_MIN: usize = 60;

/// Sépare le titre du texte. Rend aussi un doute, si ce titre ressemble à un paragraphe.
///
/// Rien n'est rendu pour un texte sans titre : une dédicace, ou des images seules.
pub fn prendre(
    lignes: &mut Vec<Ligne>,
    sorte: &SortePartie,
    fichier: &str,
    images: &Images,
    convention: &Convention,
) -> (Vec<Ligne>, Option<Signalement>) {
    // Une image au-dessus du titre reste une image. Les lignes vides ne comptent pas.
    let mut ecrites = lignes.iter().enumerate().filter(|(_, l)| !l.est_vide());
    let Some(debut) = ecrites
        .find(|(_, ligne)| !images.est_citee(&ligne.texte, fichier, convention))
        .map(|(i, _)| i)
    else {
        return (Vec::new(), None);
    };
    let ligne = &lignes[debut];
    let signe = decoupe::sans_signe(&ligne.texte, convention).is_some();
    let nomme = nommer(&ligne.texte, convention);
    let sans_titre = convention.sans_titre.contains(sorte);
    if sans_titre && !signe {
        // « Dédicace », en haut de la dédicace, est bien son titre.
        let son_nom = |debut: &decoupe::Debut| debut.nu && debut.genre.sorte == *sorte;
        if !nomme.as_ref().is_some_and(son_nom) {
            return (Vec::new(), None);
        }
    }
    let mut doute = None;
    if !signe && nomme.is_none() && est_une_phrase(&ligne.texte, convention) {
        let signalement = Signalement::a_verifier("title-looks-like-text")
            .avec("text", extrait(&ligne.texte))
            .dans(fichier, ligne.numero);
        match convention.reponses.a(&signalement) {
            Some("is-paragraph") => return (Vec::new(), None),
            Some(_) => {}
            None => doute = Some(signalement),
        }
    }
    // Le titre peut être sous « Chapitre 2 », mais « À ma mère » n'est pas celui de « Dédicace ».
    let deux = !sans_titre && a_un_titre_dessous(lignes, debut, convention);
    let vide = lignes[debut].avec_texte("");
    let mut suite = lignes.split_off(debut);
    let titre = suite.drain(..=usize::from(deux)).collect();
    // Ce qui reste au-dessus : des images, et des lignes vides qui ne séparent plus rien.
    lignes.retain(|ligne| !ligne.est_vide());
    if !lignes.is_empty() {
        // Sans elle, une image absente ne ferait qu'un paragraphe avec le texte d'après.
        lignes.push(vide);
    }
    lignes.append(&mut suite);
    (titre, doute)
}

/// Dit si une ligne a plutôt l'allure d'un paragraphe : trop longue, ou une phrase entière.
fn est_une_phrase(texte: &str, convention: &Convention) -> bool {
    let vu = lire_visible(texte, convention);
    let longueur = vu.chars().count();
    !a_la_forme(&vu) && (longueur > PHRASE_MIN || vu.ends_with([',', ';']))
}
