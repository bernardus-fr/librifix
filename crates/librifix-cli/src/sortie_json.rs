//! La réponse pour un programme : un message JSON par ligne (CMD-3).
//!
//! Elle contient des codes et des valeurs, pas de phrases : la gui a les siennes.

use std::path::Path;

use librifix_contrat::livre::Partie;
use librifix_contrat::signalement::Signalement;
use librifix_core::Construit;
use librifix_core::chaine::execution::Resultat;
use librifix_core::comparaison::{Changement, comparer};
use librifix_core::doutes::{Question, questions};
use serde_json::{Value, json};

use crate::reponses::Apercu;

/// Compose le résultat de `inspect`.
pub fn inspection(resultat: &Resultat, sortie: u8) -> String {
    let mut lignes = signalements(&resultat.signalements);
    if let Some(livre) = &resultat.livre {
        lignes.push(json!({"type": "book", "book": livre}));
    }
    lignes.push(fin(sortie));
    assembler(&lignes)
}

/// Compose le résultat de `build`.
pub fn construction(construit: &Construit, garde: Option<&Path>, sortie: u8) -> String {
    let mut lignes = signalements(&construit.resultat.signalements);
    if let Some(garde) = garde {
        lignes.push(json!({"type": "metadata", "path": garde}));
    }
    if let Some(fichier) = &construit.fichier {
        lignes.push(json!({
            "type": "output",
            "path": fichier,
            "checked": construit.absents.is_empty(),
            "missing": construit.absents,
        }));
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

/// Compose l'aperçu d'une question : un message par réponse essayée.
pub fn apercu(apercu: &Apercu, avant: &Resultat, sortie: u8) -> String {
    let premier = apercu.question.signalements[0];
    let mut lignes = Vec::new();
    for (reponse, essai) in premier.reponses.iter().zip(&apercu.essais) {
        let Some(essai) = essai else {
            continue;
        };
        let consequences = comparer(avant, &essai.resultat, &essai.repondus);
        let changements: Vec<Value> = consequences.parties.iter().map(changement).collect();
        lignes.push(json!({
            "type": "preview",
            "number": apercu.question.numero,
            "answer": reponse.code,
            "changes": changements,
            "gone": consequences.disparus,
            "new": consequences.apparus,
            "left": consequences.restent,
            "unblocked": consequences.debloque,
        }));
    }
    lignes.push(fin(sortie));
    assembler(&lignes)
}

/// Décrit un changement par les identifiants des parties.
fn changement(changement: &Changement) -> Value {
    let ids = |parties: &[&Partie]| -> Vec<String> {
        parties.iter().map(|partie| partie.id.clone()).collect()
    };
    let id = |partie: &Option<&Partie>| partie.map(|partie| partie.id.clone());
    match changement {
        Changement::Ajoutees(parties) => json!({"change": "added", "parts": ids(parties)}),
        Changement::Retirees(parties) => json!({"change": "removed", "parts": ids(parties)}),
        Changement::Deplacees {
            parties,
            depuis,
            vers,
        } => json!({
            "change": "moved", "parts": ids(parties), "from": id(depuis), "to": id(vers)
        }),
        Changement::Modifiees(parties) => json!({"change": "changed", "parts": ids(parties)}),
        Changement::Renommee { avant, apres } => json!({
            "change": "renamed", "parts": [apres.id], "before": avant.id
        }),
        Changement::Ordre { dans, parties } => {
            json!({"change": "order", "parts": ids(parties), "in": id(dans)})
        }
    }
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
