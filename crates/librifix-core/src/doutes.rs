//! Les doutes sur un livre, rangés en questions (SIG-8).
//!
//! Le core ne comprend pas ces doutes : il suit le sujet que chaque module leur donne.
//! `inspect --issues` les montre, et `review` les posera.

use librifix_contrat::signalement::{Choix, Gravite, Reponse, Signalement, Sujet};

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

/// Ce qui empêche de donner une réponse.
#[derive(Debug, Clone, PartialEq)]
pub enum Refus {
    /// Aucune question ne correspond. Donne le nombre de questions.
    QuestionInconnue(usize),
    /// Cette question n'a pas cette réponse.
    ReponseInconnue,
    /// Le module ne sait pas encore appliquer cette réponse.
    AVenir,
    /// Il faut un texte avec cette réponse.
    TexteAbsent,
    /// Cette réponse ne prend pas de texte.
    TexteEnTrop,
}

/// Répond à une question, et rend les doutes qu'elle contient avec leur réponse.
///
/// `question` est son numéro, comme `4`, le numéro d'un seul de ses doutes, comme `4.2`, ou
/// un identifiant. `reponse` est sa lettre dans la liste, ou son code.
pub fn choisir(
    signalements: &[Signalement],
    question: &str,
    reponse: &str,
    texte: Option<&str>,
) -> Result<Vec<Signalement>, Refus> {
    let doutes = trouver(signalements, question)?.signalements;
    let possibles = &doutes[0].reponses;
    let trouvee = lettre(reponse).and_then(|rang| possibles.get(rang));
    let trouvee = trouvee.or_else(|| possibles.iter().find(|r| r.code == reponse));
    let trouvee: &Reponse = trouvee.ok_or(Refus::ReponseInconnue)?;
    if trouvee.a_venir {
        return Err(Refus::AVenir);
    }
    let texte = texte.map(str::trim).filter(|texte| !texte.is_empty());
    match (trouvee.avec_texte, texte) {
        (true, None) => return Err(Refus::TexteAbsent),
        (false, Some(_)) => return Err(Refus::TexteEnTrop),
        _ => {}
    }
    let avec_choix = |doute: &&Signalement| {
        let mut doute = (*doute).clone();
        doute.reponse = Some(Choix {
            code: trouvee.code.clone(),
            texte: texte.map(str::to_string),
        });
        doute
    };
    Ok(doutes.iter().map(avec_choix).collect())
}

/// Retrouve une question par son numéro, comme `4`, ou un seul de ses doutes, comme `4.2`, ou
/// par un identifiant.
///
/// Échoue si aucune ne correspond.
pub fn trouver<'a>(signalements: &'a [Signalement], voulue: &str) -> Result<Question<'a>, Refus> {
    let questions = questions(signalements);
    let inconnue = Refus::QuestionInconnue(questions.len());
    chercher(questions, voulue).ok_or(inconnue)
}

fn chercher<'a>(questions: Vec<Question<'a>>, voulue: &str) -> Option<Question<'a>> {
    let par_id = questions.iter().find_map(|question| {
        let mut doutes = question.signalements.iter();
        let doute = doutes.find(|doute| !doute.id.is_empty() && doute.id == voulue)?;
        Some(Question {
            signalements: vec![doute],
            ..question.clone()
        })
    });
    if par_id.is_some() {
        return par_id;
    }
    let (numero, rang) = match voulue.split_once('.') {
        Some((numero, rang)) => (numero, Some(rang.parse::<usize>().ok()?)),
        None => (voulue, None),
    };
    let numero: usize = numero.parse().ok()?;
    let mut question = questions.into_iter().nth(numero.checked_sub(1)?)?;
    if let Some(rang) = rang {
        question.signalements = vec![*question.signalements.get(rang.checked_sub(1)?)?];
    }
    Some(question)
}

/// Rend 0 pour `a`, 1 pour `b`...
fn lettre(texte: &str) -> Option<usize> {
    let [lettre @ b'a'..=b'z'] = texte.as_bytes() else {
        return None;
    };
    Some(usize::from(lettre - b'a'))
}

/// Dit ce que sont devenues les réponses, après une lecture qui les a reçues.
///
/// Un doute réglé devient une information, avec la réponse choisie : rien de ce que
/// l'utilisateur a décidé ne disparaît (SIG-2). Une réponse restée sans effet est signalée.
pub fn regler(signalements: &mut Vec<Signalement>, reponses: &[Signalement]) {
    for repondu in reponses {
        let mut doutes = signalements.iter_mut();
        let reste = doutes.find(|s| s.gravite > Gravite::Info && s.est_le_meme(repondu));
        match reste {
            None => {
                let mut regle = repondu.clone();
                regle.gravite = Gravite::Info;
                signalements.push(regle);
            }
            // La lecture provisoire est la bonne : le module n'a rien à changer.
            Some(doute) if confirme(repondu) => {
                doute.gravite = Gravite::Info;
                doute.reponse.clone_from(&repondu.reponse);
            }
            Some(_) => {
                let sujet = repondu.sujet.clone().unwrap_or(Sujet::Autre);
                let mut echec = Signalement::a_verifier("answer-not-applied");
                echec = echec.sur_le_sujet(sujet, &[]);
                echec.origine = repondu.origine.clone();
                signalements.push(echec);
            }
        }
    }
}

/// Dit si une réponse confirme la lecture provisoire : c'est la première d'un doute qui ne
/// bloque pas.
fn confirme(repondu: &Signalement) -> bool {
    let premiere = repondu.reponses.first().map(|reponse| &reponse.code);
    repondu.gravite == Gravite::AVerifier
        && premiere == repondu.reponse.as_ref().map(|choix| &choix.code)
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
    /// Trois doutes : deux semblables, et un bloquant qui demande un texte.
    fn doutes() -> Vec<Signalement> {
        let image = |ligne| {
            Signalement::a_verifier("image")
                .sur_le_sujet(Sujet::Manque, &["garder", "retirer", "plus-tard"])
                .dans("a.txt", ligne)
        };
        let nom = Signalement::bloquant("nom")
            .sur_le_sujet(Sujet::Structure, &["nommer", "ecarter"])
            .avec("count", 1)
            .dans_fichier("b.txt");
        let mut doutes = vec![image(3), image(9), nom];
        for doute in &mut doutes[..2] {
            doute.reponses[2].a_venir = true;
        }
        doutes[2].reponses[0].avec_texte = true;
        doutes[0].id = "x-y".to_string();
        doutes
    }

    #[test]
    fn cmd_21_une_reponse_se_donne_par_numero_ou_par_identifiant() {
        let doutes = doutes();
        let lignes = |question: &str, reponse: &str| {
            let choisis = choisir(&doutes, question, reponse, None).unwrap();
            let codes = choisis.iter().map(|d| d.reponse.clone().unwrap().code);
            assert!(codes.into_iter().all(|code| code == "retirer"));
            let lignes = choisis.iter().map(|d| d.origine.ligne.unwrap());
            lignes.collect::<Vec<u32>>()
        };
        assert_eq!(lignes("1", "b"), [3, 9]);
        assert_eq!(lignes("1", "retirer"), [3, 9]);
        assert_eq!(lignes("1.2", "b"), [9]);
        assert_eq!(lignes("x-y", "b"), [3]);
        let nomme = choisir(&doutes, "2", "a", Some(" chapitre 3 ")).unwrap();
        let choix = nomme[0].reponse.clone().unwrap();
        assert_eq!(choix.texte.as_deref(), Some("chapitre 3"));
    }

    #[test]
    fn cmd_21_une_mauvaise_reponse_est_refusee() {
        let doutes = doutes();
        for question in ["0", "3", "1.0", "1.3", "1.a", "a", "", "-1"] {
            let refus = choisir(&doutes, question, "a", None);
            assert_eq!(refus, Err(Refus::QuestionInconnue(2)), "{question}");
        }
        for (question, reponse, texte, refus) in [
            ("1", "d", None, Refus::ReponseInconnue),
            ("1", "B", None, Refus::ReponseInconnue),
            ("1", "c", None, Refus::AVenir),
            ("1", "a", Some("x"), Refus::TexteEnTrop),
            ("2", "a", None, Refus::TexteAbsent),
            ("2", "a", Some("  "), Refus::TexteAbsent),
        ] {
            let obtenu = choisir(&doutes, question, reponse, texte);
            assert_eq!(obtenu, Err(refus), "{question}={reponse}");
        }
    }

    #[test]
    fn sig_10_une_reponse_devient_une_information_ou_un_echec() {
        let repondu = |question: &str, reponse: &str| {
            choisir(&doutes(), question, reponse, None)
                .unwrap()
                .remove(0)
        };
        let regles = |restent: Vec<Signalement>, reponse: Signalement| {
            let mut signalements = restent;
            regler(&mut signalements, &[reponse]);
            let montrer = |s: Signalement| {
                let choix = s.reponse.map(|choix| choix.code).unwrap_or_default();
                format!("{:?} {} {choix}", s.gravite, s.code)
            };
            signalements.into_iter().map(montrer).collect::<Vec<_>>()
        };
        // Appliquée par le module : le doute a disparu, la décision reste.
        assert_eq!(regles(vec![], repondu("1.1", "b")), ["Info image retirer"]);
        // La lecture provisoire est confirmée, sans que le module ait rien à faire.
        let premier = || vec![doutes().remove(0)];
        assert_eq!(
            regles(premier(), repondu("1.1", "a")),
            ["Info image garder"]
        );
        // Sans effet : le doute reste, et c'est dit.
        let attendu = ["AVerifier image ", "AVerifier answer-not-applied "];
        assert_eq!(regles(premier(), repondu("1.1", "b")), attendu);
        // Ce qui bloque n'a pas de lecture provisoire à confirmer.
        let bloquant = vec![doutes().remove(2).avec("count", 2)];
        let nomme = choisir(&doutes(), "2", "a", Some("x")).unwrap().remove(0);
        let attendu = ["Bloquant nom ", "AVerifier answer-not-applied "];
        assert_eq!(regles(bloquant, nomme), attendu);
    }
}
