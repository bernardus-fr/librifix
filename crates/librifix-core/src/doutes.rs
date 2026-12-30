//! Les doutes sur un livre, rangés en questions (SIG-8).
//!
//! Le core ne comprend pas ces doutes : il suit le sujet que chaque module leur donne.
//! `inspect --issues` les montre, et `review` les posera.

use librifix_contrat::signalement::{Gravite, Signalement, Sujet};

/// Un doute, ou plusieurs doutes semblables qui appellent la même réponse.
#[derive(Debug, Clone, PartialEq)]
pub struct Question<'a> {
    /// Sa place dans la liste, à partir de 1. Elle change dès qu'un doute disparaît.
    pub numero: usize,
    /// Ce qu'elle concerne.
    pub sujet: Sujet,
    /// Ce que les modules ont signalé. Il y en a toujours au moins un, et tous ont le même
    /// code et les mêmes réponses possibles.
    pub signalements: Vec<&'a Signalement>,
}

impl Question<'_> {
    /// Dit si aucun livre ne peut être fabriqué tant qu'elle est sans réponse.
    pub fn bloque(&self) -> bool {
        let mut signalements = self.signalements.iter();
        signalements.any(|s| s.gravite == Gravite::Bloquant)
    }
}

/// Fait des questions de tout ce qui est à vérifier ou bloquant.
///
/// Elles suivent l'ordre des sujets, car une réponse peut faire disparaître des questions
/// des sujets suivants. Dans un sujet, ce qui bloque passe devant.
pub fn questions(signalements: &[Signalement]) -> Vec<Question<'_>> {
    let mut questions: Vec<Question> = Vec::new();
    for signalement in signalements.iter().filter(|s| s.gravite > Gravite::Info) {
        let sujet = signalement.sujet.clone().unwrap_or(Sujet::Autre);
        // Chaque doute sur la structure a ses propres conséquences : il reste seul.
        let semblable = questions.iter_mut().find(|question| {
            let premier = question.signalements[0];
            sujet != Sujet::Structure
                && question.sujet == sujet
                && premier.code == signalement.code
                && premier.gravite == signalement.gravite
                && premier.reponses == signalement.reponses
        });
        match semblable {
            Some(question) => question.signalements.push(signalement),
            None => questions.push(Question {
                numero: 0,
                sujet,
                signalements: vec![signalement],
            }),
        }
    }
    questions.sort_by_key(|question| (question.sujet.rang(), !question.bloque()));
    for (numero, question) in (1..).zip(&mut questions) {
        question.numero = numero;
    }
    questions
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Montre des questions : `1 missing a!`, le `!` pour celles qui bloquent.
    fn montrer(signalements: &[Signalement]) -> Vec<String> {
        let montrer = |question: Question| {
            let sujet = serde_json::to_value(&question.sujet).unwrap();
            let codes = question.signalements.iter().map(|s| s.code.as_str());
            let codes = codes.collect::<Vec<_>>().join(" ");
            let bloque = if question.bloque() { "!" } else { "" };
            format!(
                "{} {} {codes}{bloque}",
                question.numero,
                sujet.as_str().unwrap()
            )
        };
        questions(signalements).into_iter().map(montrer).collect()
    }

    #[test]
    fn sig_8_et_9_les_sujets_sont_traites_dans_l_ordre() {
        let doute = |code, sujet| Signalement::a_verifier(code).sur_le_sujet(sujet, &[]);
        let signalements = [
            Signalement::a_verifier("sans-sujet"),
            doute("futur", Sujet::Inconnu("musique".to_string())),
            doute("titre", Sujet::Texte),
            Signalement::info("rien"),
            doute("note", Sujet::Notes),
            doute("ordre", Sujet::Structure),
            Signalement::bloquant("double").sur_le_sujet(Sujet::Structure, &[]),
            doute("image", Sujet::Manque),
        ];
        let attendues = [
            "1 missing image",
            "2 structure double!",
            "3 structure ordre",
            "4 notes note",
            "5 text titre",
            "6 other sans-sujet",
            "7 musique futur",
        ];
        assert_eq!(montrer(&signalements), attendues);
    }

    #[test]
    fn sig_8_des_doutes_semblables_font_une_question() {
        let titre = |reponses: &[&str]| {
            Signalement::a_verifier("titre").sur_le_sujet(Sujet::Texte, reponses)
        };
        let ordre = || Signalement::a_verifier("ordre").sur_le_sujet(Sujet::Structure, &["a"]);
        let bloquant = Signalement::bloquant("titre").sur_le_sujet(Sujet::Texte, &["a"]);
        let autre = Signalement::a_verifier("titre").sur_le_sujet(Sujet::Notes, &["a"]);
        let signalements = [
            titre(&["a"]),
            ordre(),
            titre(&["b"]),
            titre(&["a"]),
            ordre(),
            bloquant,
            autre,
        ];
        let attendues = [
            "1 structure ordre",
            "2 structure ordre",
            "3 notes titre",
            "4 text titre!",
            "5 text titre titre",
            "6 text titre",
        ];
        assert_eq!(montrer(&signalements), attendues);
    }
}
