//! La réponse pour un programme : un message JSON par ligne (CMD-3).
//!
//! Elle contient des codes et des valeurs, pas de phrases : la gui a les siennes.

use librifix_contrat::signalement::Signalement;
use librifix_core::chaine::execution::Resultat;
use librifix_core::doutes::{Question, questions};
use serde_json::{Value, json};

/// Compose le résultat de `inspect`.
pub fn inspection(resultat: &Resultat, sortie: u8) -> String {
    let mut lignes = signalements(&resultat.signalements);
    if let Some(livre) = &resultat.livre {
        lignes.push(json!({"type": "book", "book": livre}));
    }
    lignes.push(fin(sortie));
    assembler(&lignes)
}

/// Compose la liste des questions de `inspect --issues` : un message par question.
pub fn doutes(resultat: &Resultat, sortie: u8) -> String {
    let en_message = |question: Question| {
        json!({
            "type": "issue",
            "number": question.numero,
            "topic": question.sujet,
            "blocking": question.bloque(),
            "reports": question.signalements,
        })
    };
    let questions = questions(&resultat.signalements).into_iter();
    let repondus = resultat.signalements.iter().filter(|s| s.reponse.is_some());
    let repondus: Vec<Signalement> = repondus.cloned().collect();
    let mut lignes = signalements(&repondus);
    lignes.extend(questions.map(en_message));
    lignes.push(fin(sortie));
    assembler(&lignes)
}

/// Compose des défauts de configuration.
pub fn defauts(defauts: &[Signalement], sortie: u8) -> String {
    let mut lignes = signalements(defauts);
    lignes.push(fin(sortie));
    assembler(&lignes)
}

/// Compose une erreur.
pub fn erreur(code: &str, valeurs: &[(&str, Value)], sortie: u8) -> String {
    let valeurs = valeurs.iter().map(|(n, v)| (n.to_string(), v.clone()));
    let valeurs = Value::Object(valeurs.collect());
    assembler(&[
        json!({"type": "error", "code": code, "values": valeurs}),
        fin(sortie),
    ])
}

fn signalements(signalements: &[Signalement]) -> Vec<Value> {
    let en_message = |signalement| {
        let mut message = json!(signalement);
        message["type"] = json!("report");
        message
    };
    signalements.iter().map(en_message).collect()
}

fn fin(sortie: u8) -> Value {
    json!({"type": "end", "exit": sortie})
}

fn assembler(lignes: &[Value]) -> String {
    let lignes: Vec<String> = lignes.iter().map(Value::to_string).collect();
    lignes.join("\n")
}
