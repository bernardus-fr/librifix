//! La liste des doutes, avec leurs réponses possibles : `inspect --issues` (CMD-19).

use librifix_contrat::signalement::Sujet;
use librifix_core::chaine::execution::Resultat;
use librifix_core::doutes::{Question, questions};

use crate::affichage::{EXEMPLES, montrer_reponses, montrer_signalement, montrer_tout};
use crate::arguments::Communes;
use crate::langue::Langue;

/// Compose la liste, un paragraphe par sujet.
pub fn montrer(resultat: &Resultat, langue: &Langue, communes: Communes) -> String {
    let mut questions = questions(&resultat.signalements);
    let reponses = montrer_reponses(resultat, langue, communes);
    if communes.quiet {
        questions.retain(Question::bloque);
    }
    if questions.is_empty() {
        return if communes.quiet {
            String::new()
        } else {
            let sections = reponses.into_iter().chain([langue.dire("no-issue")]);
            sections.collect::<Vec<_>>().join("\n\n")
        };
    }
    let mut titre = langue.compter("issue", questions.len());
    let bloquantes = questions
        .iter()
        .filter(|question| question.bloque())
        .count();
    if bloquantes > 0 {
        let suite = langue.compter("blocking", bloquantes);
        titre = format!("{titre}, {suite}");
    }
    let mut sections: Vec<String> = reponses.into_iter().chain([titre]).collect();
    for memes in questions.chunk_by(|a, b| a.sujet == b.sujet) {
        let mut lignes = vec![nommer(&memes[0].sujet, langue)];
        for question in memes {
            lignes.push(montrer_question(question, langue, communes, |_| Vec::new()));
        }
        sections.push(lignes.join("\n"));
    }
    let possible = |question: &Question| {
        let mut reponses = question.signalements[0].reponses.iter();
        reponses.any(|reponse| !reponse.a_venir)
    };
    if questions.iter().any(possible) {
        sections.push(langue.dire("issues-how"));
    }
    sections.join("\n\n")
}

/// Rend le titre d'un sujet.
pub fn nommer(sujet: &Sujet, langue: &Langue) -> String {
    langue.dire(match sujet {
        Sujet::Manque => "topic-missing",
        Sujet::Structure => "topic-structure",
        Sujet::Notes => "topic-notes",
        Sujet::Texte => "topic-text",
        Sujet::Autre | Sujet::Inconnu(_) => "topic-other",
    })
}

/// Montre une question et ses réponses. `suite` rend les lignes à écrire sous une réponse, par
/// son rang.
pub fn montrer_question(
    question: &Question,
    langue: &Langue,
    communes: Communes,
    suite: impl Fn(usize) -> Vec<String>,
) -> String {
    let doutes = &question.signalements;
    let premier = doutes[0];
    let mut tete = format!("  {}. ", question.numero);
    let marge = " ".repeat(tete.chars().count());
    if question.bloque() {
        tete.push_str(&format!("[{}] ", langue.dire("blocking")));
    }
    let mut lignes = Vec::new();
    if doutes.len() == 1 {
        lignes.push(format!("{tete}{}", montrer_signalement(premier, langue)));
    } else {
        lignes.push(format!("{tete}{}", langue.compter("similar", doutes.len())));
        let regrouper = !montrer_tout(communes) && doutes.len() > EXEMPLES + 1;
        let montres = if regrouper { EXEMPLES } else { doutes.len() };
        for (rang, doute) in (1..).zip(&doutes[..montres]) {
            // `4.2` désigne ce doute seul, pour répondre au cas par cas.
            let numero = question.numero;
            let doute = montrer_signalement(doute, langue);
            lignes.push(format!("{marge}{numero}.{rang}  {doute}"));
        }
        if regrouper {
            let reste = doutes.len() - EXEMPLES;
            let autres = langue.dire_avec("and-others", &[("count", reste.into())]);
            lignes.push(format!("{marge}{autres}"));
        }
    }
    for (rang, (lettre, reponse)) in ('a'..).zip(&premier.reponses).enumerate() {
        let reponse = langue.reponse(premier, reponse);
        lignes.push(format!("{marge}  {lettre}) {reponse}"));
        let suite = suite(rang).into_iter();
        lignes.extend(suite.map(|ligne| format!("{marge}       {ligne}")));
    }
    if premier.reponses.is_empty() {
        lignes.push(format!("{marge}  {}", langue.dire("no-answer")));
    }
    if let Some(correction) = langue.correction(premier) {
        let ou = langue.dire("fix-yourself");
        lignes.push(format!("{marge}  {ou} {correction}"));
    }
    lignes.join("\n")
}

#[cfg(test)]
mod tests {
    use librifix_contrat::signalement::Signalement;
    use librifix_core::chaine::catalogue::Catalogue;

    use super::*;

    fn liste(signalements: Vec<Signalement>) -> String {
        let catalogue = Catalogue::new(crate::modules::internes()).unwrap();
        let langue = Langue::new("fr", &catalogue).unwrap();
        let resultat = Resultat {
            signalements,
            ..Resultat::default()
        };
        montrer(&resultat, &langue, Communes::default())
    }

    #[test]
    fn sig_8_un_doute_sans_sujet_ni_reponse_est_simplement_enonce() {
        // Un module écrit par quelqu'un d'autre, qui n'a même pas donné de phrase.
        let doute = Signalement::a_verifier("unreadable-word").avec("word", "ab?e");
        let attendu = "1 question sur ce livre\n\nLe reste\n  \
                       1. chapitre3.txt:12  unreadable-word word=ab?e\n       \
                       Rien à choisir ici : vérifie ce point toi-même.";
        let doute = doute.dans("chapitre3.txt", 12);
        assert_eq!(liste(vec![doute.clone()]), attendu);
        // La façon de répondre n'est dite que s'il y a une réponse à donner.
        let image = Signalement::a_verifier("missing-image")
            .avec("name", "a.png")
            .sur_le_sujet(Sujet::Manque, &["remove-line"]);
        let liste = liste(vec![doute, image]);
        assert!(liste.contains("--answer"));
        assert_eq!(liste.matches("Rien à choisir ici").count(), 1);
    }
}
