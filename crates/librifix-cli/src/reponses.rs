//! Les réponses données dans la commande : `--answer 4=b` (CMD-21).
//!
//! Chaque réponse porte sur la liste obtenue avec les précédentes. On peut donc regarder la
//! liste, ajouter une réponse à la fin de la commande, et recommencer.

use librifix_contrat::signalement::Signalement;
use librifix_core::Lecture;
use librifix_core::chaine::execution::Resultat;
use librifix_core::doutes::{Question, Refus, choisir, trouver};
use librifix_core::erreur::Erreur;
use serde_json::Value;

/// Une réponse qui n'a pas pu être donnée.
pub struct Refusee {
    /// Ce qui était écrit.
    ecrite: String,
    /// La raison, ou `None` si elle est mal écrite.
    raison: Option<Refus>,
}

impl Refusee {
    /// Rend le code de la phrase qui l'explique, et ses valeurs.
    pub fn decrire(&self) -> (&'static str, Vec<(&'static str, Value)>) {
        let mut valeurs = vec![("text", Value::from(self.ecrite.as_str()))];
        let code = match &self.raison {
            None => "reply-malformed",
            Some(Refus::QuestionInconnue(nombre)) => {
                valeurs.push(("count", Value::from(*nombre)));
                "reply-no-question"
            }
            Some(Refus::ReponseInconnue) => "reply-unknown",
            Some(Refus::AVenir) => "reply-pending",
            Some(Refus::TexteAbsent) => "reply-needs-text",
            Some(Refus::TexteEnTrop) => "reply-takes-no-text",
        };
        (code, valeurs)
    }
}

/// Un livre lu, avec les réponses qu'il a reçues.
pub struct Lu {
    pub resultat: Resultat,
    /// Les doutes réglés, chacun avec sa réponse.
    pub donnees: Vec<Signalement>,
}

/// Une réponse essayée.
pub struct Essai {
    /// Les doutes auxquels elle répond.
    pub repondus: Vec<Signalement>,
    /// Le livre lu avec elle.
    pub resultat: Resultat,
}

/// Une question, avec ses réponses essayées, dans l'ordre de la liste.
pub struct Apercu<'a> {
    pub question: Question<'a>,
    /// Le numéro donné dans la commande, comme `4.2`.
    pub numero: String,
    /// `None` pour une réponse qui ne peut pas être essayée ainsi.
    pub essais: Vec<Option<Essai>>,
}

/// Lit le livre avec ces réponses, une à une.
///
/// Rend `Ok(Err(…))` si l'une d'elles est refusée, et `Err` si la lecture échoue.
pub fn lire(lecture: &Lecture, ecrites: &[String]) -> Result<Result<Lu, Refusee>, Erreur> {
    let mut donnees: Vec<Signalement> = Vec::new();
    let mut resultat = lecture.lire(&donnees)?;
    for ecrite in ecrites {
        let refusee = |raison| Refusee {
            ecrite: ecrite.clone(),
            raison,
        };
        let Some((question, reponse, texte)) = decouper(ecrite) else {
            return Ok(Err(refusee(None)));
        };
        match choisir(&resultat.signalements, question, reponse, texte) {
            Ok(nouvelles) => donnees.extend(nouvelles),
            Err(raison) => return Ok(Err(refusee(Some(raison)))),
        }
        resultat = lecture.lire(&donnees)?;
    }
    Ok(Ok(Lu { resultat, donnees }))
}

/// Essaie les réponses d'une question, sans en retenir aucune. `voulue` est la question, comme
/// `4`, ou une seule réponse, comme `2=a:chapitre 3`.
///
/// Rend `Ok(Err(…))` si la question ou la réponse n'existe pas, et `Err` si la lecture échoue.
pub fn essayer<'a>(
    lecture: &Lecture,
    lu: &'a Lu,
    voulue: &str,
) -> Result<Result<Apercu<'a>, Refusee>, Erreur> {
    let refusee = |raison| Refusee {
        ecrite: voulue.to_string(),
        raison,
    };
    let signalements = &lu.resultat.signalements;
    let (numero, seule) = match (voulue.contains('='), decouper(voulue)) {
        (true, None) => return Ok(Err(refusee(None))),
        (_, Some((numero, reponse, texte))) => (numero, Some((reponse, texte))),
        (false, None) => (voulue, None),
    };
    let question = match trouver(signalements, numero) {
        Ok(question) => question,
        Err(raison) => return Ok(Err(refusee(Some(raison)))),
    };
    let essai = |repondus: Vec<Signalement>| {
        let mut donnees = lu.donnees.clone();
        donnees.extend(repondus.iter().cloned());
        let resultat = lecture.lire(&donnees)?;
        Ok(Essai { repondus, resultat })
    };
    let possibles = &question.signalements[0].reponses;
    let mut essais = Vec::new();
    if let Some((reponse, texte)) = seule {
        let repondus = match choisir(signalements, numero, reponse, texte) {
            Ok(repondus) => repondus,
            Err(raison) => return Ok(Err(refusee(Some(raison)))),
        };
        let choisie = repondus[0].reponse.as_ref().map(|choix| choix.code.clone());
        let fait = essai(repondus)?;
        essais.resize_with(possibles.len(), || None);
        let rang = possibles
            .iter()
            .position(|r| Some(&r.code) == choisie.as_ref());
        if let Some(place) = rang.and_then(|rang| essais.get_mut(rang)) {
            *place = Some(fait);
        }
    } else {
        for possible in possibles {
            // Une réponse à venir, ou qui demande un texte, n'est pas essayée d'office.
            let repondus = choisir(signalements, numero, &possible.code, None).ok();
            essais.push(repondus.map(essai).transpose()?);
        }
    }
    Ok(Ok(Apercu {
        question,
        numero: numero.to_string(),
        essais,
    }))
}

/// Découpe `2=a:chapitre 3` en question, réponse et texte.
fn decouper(ecrite: &str) -> Option<(&str, &str, Option<&str>)> {
    let (question, suite) = ecrite.split_once('=')?;
    let (reponse, texte) = match suite.split_once(':') {
        Some((reponse, texte)) => (reponse, Some(texte)),
        None => (suite, None),
    };
    let (question, reponse) = (question.trim(), reponse.trim());
    (!question.is_empty() && !reponse.is_empty()).then_some((question, reponse, texte))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cmd_21_une_reponse_se_decoupe() {
        assert_eq!(decouper("4=b"), Some(("4", "b", None)));
        assert_eq!(decouper(" 4.2 = b "), Some(("4.2", "b", None)));
        let avec_texte = Some(("2", "a", Some("chapitre 3")));
        assert_eq!(decouper("2=a:chapitre 3"), avec_texte);
        for mauvaise in ["", "4", "=b", "4=", "4=:x"] {
            assert_eq!(decouper(mauvaise), None, "{mauvaise}");
        }
    }
}
