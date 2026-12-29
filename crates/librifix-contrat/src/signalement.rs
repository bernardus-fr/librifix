//! Un signalement : ce que Librifix dit à l'utilisateur à propos de son livre.
//!
//! Il contient un code et des valeurs, jamais la phrase affichée : elle dépend de la
//! langue, et l'interface la compose avec [`Phrases`]. Ce qui concerne le programme va dans
//! les logs, et ce qui empêche de travailler est une erreur.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::livre::{Objet, Origine};

/// À quel point un signalement demande de l'attention (SIG-7).
///
/// L'ordre compte : `Bloquant` est plus grand que `Info`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Gravite {
    /// C'est fait, et c'est sûr.
    #[serde(rename = "info")]
    Info,
    /// À vérifier : Librifix a un doute.
    #[serde(rename = "warning")]
    AVerifier,
    /// Pas de livre tant que la cause n'est pas réglée.
    #[serde(rename = "blocking")]
    Bloquant,
}

/// Ce qui a été corrigé, ce qui est douteux, ou ce qui bloque.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Signalement {
    /// Info, à vérifier ou bloquant.
    #[serde(rename = "severity")]
    pub gravite: Gravite,
    /// Son code, qui ne change jamais, comme `unreferenced-note` (SIG-1).
    pub code: String,
    /// Le réglage en cause, comme `notes.reference`, si c'en est un (MOD-11).
    #[serde(rename = "option", default, skip_serializing_if = "Option::is_none")]
    pub reglage: Option<String>,
    /// De quoi compléter la phrase, comme `{"note": "12"}`.
    #[serde(rename = "values", default, skip_serializing_if = "Map::is_empty")]
    pub valeurs: Objet,
    /// L'endroit des sources, si on le connaît : `file`, `line` et `page`.
    #[serde(flatten)]
    pub origine: Origine,
}

impl Signalement {
    /// Crée un signalement sans origine ni valeurs.
    ///
    /// ```
    /// use librifix_contrat::signalement::Signalement;
    ///
    /// let signalement = Signalement::a_verifier("unreferenced-note")
    ///     .avec("note", "12")
    ///     .dans("chapitre3.txt", 41);
    /// assert_eq!(signalement.origine.ligne, Some(41));
    /// ```
    pub fn new(gravite: Gravite, code: &str) -> Self {
        Self {
            gravite,
            code: code.to_string(),
            reglage: None,
            valeurs: Map::new(),
            origine: Origine::default(),
        }
    }

    /// Crée un signalement de gravité [`Gravite::Info`].
    pub fn info(code: &str) -> Self {
        Self::new(Gravite::Info, code)
    }

    /// Crée un signalement de gravité [`Gravite::AVerifier`].
    pub fn a_verifier(code: &str) -> Self {
        Self::new(Gravite::AVerifier, code)
    }

    /// Crée un signalement de gravité [`Gravite::Bloquant`].
    pub fn bloquant(code: &str) -> Self {
        Self::new(Gravite::Bloquant, code)
    }

    /// Ajoute une valeur pour compléter la phrase.
    pub fn avec(mut self, nom: &str, valeur: impl Into<Value>) -> Self {
        self.valeurs.insert(nom.to_string(), valeur.into());
        self
    }

    /// Nomme le réglage en cause.
    pub fn sur_reglage(mut self, nom: &str) -> Self {
        self.reglage = Some(nom.to_string());
        self
    }

    /// Dit de quel fichier il s'agit.
    pub fn dans_fichier(mut self, fichier: &str) -> Self {
        self.origine.fichier = Some(fichier.to_string());
        self
    }

    /// Dit de quel fichier et de quelle ligne il s'agit.
    pub fn dans(self, fichier: &str, ligne: u32) -> Self {
        let mut signalement = self.dans_fichier(fichier);
        signalement.origine.ligne = Some(ligne);
        signalement
    }
}

/// Les phrases d'une langue, rangées par code.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Phrases {
    modeles: BTreeMap<String, String>,
}

impl Phrases {
    /// Lit des phrases écrites en TOML : `unreferenced-note = "note {note} jamais appelée"`.
    ///
    /// Échoue si le TOML est mal formé, ou si une valeur n'est pas un texte.
    pub fn depuis_toml(toml: &str) -> Result<Self, toml::de::Error> {
        let modeles = toml::from_str(toml)?;
        Ok(Self { modeles })
    }

    /// Ajoute d'autres phrases. Celles qui existent déjà sont gardées.
    pub fn completer(&mut self, autres: Self) {
        for (code, modele) in autres.modeles {
            self.modeles.entry(code).or_insert(modele);
        }
    }

    /// Rend les codes connus.
    pub fn codes(&self) -> impl Iterator<Item = &str> {
        self.modeles.keys().map(String::as_str)
    }

    /// Compose une phrase, en remplaçant `{note}` par la valeur nommée `note`.
    ///
    /// S'il n'y a pas de phrase pour ce code, rend le code suivi des valeurs (SIG-6).
    pub fn composer(&self, code: &str, valeurs: &Objet) -> String {
        let Some(modele) = self.modeles.get(code) else {
            let details: Vec<String> = valeurs
                .iter()
                .map(|(nom, valeur)| format!("{nom}={}", en_texte(valeur)))
                .collect();
            return format!("{code} {}", details.join(" ")).trim().to_string();
        };
        // Un seul passage : une valeur qui contient `{...}` ne doit pas être remplacée.
        let mut phrase = String::new();
        let mut reste = modele.as_str();
        while let Some(debut) = reste.find('{') {
            let (avant, apres) = reste.split_at(debut);
            phrase.push_str(avant);
            let trouvee = apres
                .find('}')
                .and_then(|fin| Some((fin, valeurs.get(&apres[1..fin])?)));
            match trouvee {
                Some((fin, valeur)) => {
                    phrase.push_str(&en_texte(valeur));
                    reste = &apres[fin + 1..];
                }
                None => {
                    phrase.push('{');
                    reste = &apres[1..];
                }
            }
        }
        phrase.push_str(reste);
        phrase
    }
}

/// Écrit une valeur sans les guillemets du JSON.
fn en_texte(valeur: &Value) -> String {
    match valeur {
        Value::String(texte) => texte.clone(),
        autre => autre.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn sig_1_et_7_un_signalement_garde_sa_forme_en_json() {
        let signalement = Signalement::a_verifier("unreferenced-note")
            .avec("note", "12")
            .dans("chapitre3.txt", 41);
        let json = json!({
            "severity": "warning", "code": "unreferenced-note", "values": {"note": "12"},
            "file": "chapitre3.txt", "line": 41
        });
        assert_eq!(serde_json::to_value(&signalement).unwrap(), json);
        let relu: Signalement = serde_json::from_value(json).unwrap();
        assert_eq!(relu, signalement);
    }

    #[test]
    fn un_signalement_de_module_externe_peut_se_limiter_a_l_essentiel() {
        // L'exemple d'ARCHITECTURE.md.
        let json = r#"{"severity": "warning", "code": "unreadable-word", "page": 12}"#;
        let lu: Signalement = serde_json::from_str(json).unwrap();
        assert_eq!(lu.origine.page, Some(12));
    }

    #[test]
    fn sig_7_les_gravites_sont_ordonnees() {
        assert!(Gravite::Bloquant > Gravite::AVerifier);
        assert!(Gravite::AVerifier > Gravite::Info);
    }

    #[test]
    fn sig_6_la_phrase_est_composee_ou_le_code_est_montre() {
        let phrases = Phrases::depuis_toml(r#"a = "note {note} : {n} fois {autre} {""#).unwrap();
        let signalement = Signalement::info("a").avec("note", "{n}").avec("n", 3);
        assert_eq!(
            phrases.composer("a", &signalement.valeurs),
            "note {n} : 3 fois {autre} {"
        );
        assert_eq!(
            phrases.composer("b", &signalement.valeurs),
            "b n=3 note={n}"
        );
        assert_eq!(phrases.composer("b", &Map::new()), "b");
    }
}
