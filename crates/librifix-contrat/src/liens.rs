//! Les liens d'un livre qui ne mènent nulle part (LIV-20).
//!
//! Ce fichier les trouve et les signale. Il ne corrige rien : le texte du lien reste.

use std::collections::HashSet;

use serde_json::Value;

use crate::livre::Livre;
use crate::signalement::{Signalement, Sujet};

/// Cherche les appels de note et les liens internes dont la cible n'existe pas.
///
/// Échoue si le livre ne peut pas être converti en JSON, ce qui n'est pas attendu.
pub fn verifier(livre: &Livre) -> Result<Vec<Signalement>, serde_json::Error> {
    // Le JSON a la même forme partout : le parcourir évite de citer chaque sorte de bloc, et
    // voit aussi ce que contient une sorte inconnue.
    let valeur = serde_json::to_value(livre)?;
    let mut ids = HashSet::new();
    relever(&valeur, &mut ids);
    let mut signalements = Vec::new();
    chercher(&valeur, &ids, None, &mut signalements);
    Ok(signalements)
}

fn relever<'a>(valeur: &'a Value, ids: &mut HashSet<&'a str>) {
    match valeur {
        Value::Object(champs) => {
            if let Some(Value::String(id)) = champs.get("id") {
                ids.insert(id);
            }
            champs.values().for_each(|champ| relever(champ, ids));
        }
        Value::Array(valeurs) => valeurs.iter().for_each(|v| relever(v, ids)),
        _ => {}
    }
}

/// `origine` est celle du bloc qui contient `valeur`.
fn chercher<'a>(
    valeur: &'a Value,
    ids: &HashSet<&str>,
    origine: Option<&'a Value>,
    signalements: &mut Vec<Signalement>,
) {
    match valeur {
        Value::Object(champs) => {
            let origine = champs.get("origin").or(origine);
            let cible = match champs.get("type").and_then(Value::as_str) {
                Some("note_ref") => champs.get("note"),
                Some("link") => champs.get("ref"),
                _ => None,
            };
            if let Some(Value::String(cible)) = cible
                && !ids.contains(cible.as_str())
            {
                let mut signalement = Signalement::a_verifier("broken-link")
                    .avec("target", cible.as_str())
                    .sur_le_sujet(Sujet::Texte, &[]);
                signalement.origine = origine
                    .and_then(|o| serde_json::from_value(o.clone()).ok())
                    .unwrap_or_default();
                signalements.push(signalement);
            }
            for champ in champs.values() {
                chercher(champ, ids, origine, signalements);
            }
        }
        Value::Array(valeurs) => {
            for valeur in valeurs {
                chercher(valeur, ids, origine, signalements);
            }
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn liv_20_un_lien_qui_ne_mene_nulle_part_est_signale() {
        let livre = Livre::depuis_json(include_str!("../tests/livre_complet.json")).unwrap();
        assert_eq!(verifier(&livre).unwrap(), []);

        let json = include_str!("../tests/livre_complet.json")
            .replace(r#""ref": "other-chronologie""#, r#""ref": "chapter-9""#);
        let livre = Livre::depuis_json(&json).unwrap();
        let attendu = Signalement::a_verifier("broken-link")
            .avec("target", "chapter-9")
            .sur_le_sujet(Sujet::Texte, &[]);
        let mut attendu = attendu.dans("chapitre1.txt", 3);
        attendu.origine.page = Some(7);
        assert_eq!(verifier(&livre).unwrap(), [attendu]);
    }
}
