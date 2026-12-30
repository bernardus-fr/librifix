//! La langue des messages : la choisir, et composer les phrases (CMD-5).

use librifix_contrat::signalement::{Choix, Phrases, Reponse, Signalement};
use librifix_core::chaine::catalogue::Catalogue;
use serde_json::{Map, Value};

/// Les langues fournies.
const LANGUES: [(&str, &str); 2] = [
    ("en", include_str!("../../../lang/en.toml")),
    ("fr", include_str!("../../../lang/fr.toml")),
];

/// De quoi écrire à l'utilisateur dans sa langue.
pub struct Langue {
    /// Son nom court, comme `fr`.
    pub nom: String,
    phrases: Phrases,
}

/// Dit si une langue est fournie, et rend son nom court : `fr` pour `fr_FR.UTF-8`.
pub fn reconnaitre(langue: &str) -> Option<&'static str> {
    let courte = langue.split(['-', '_', '.']).next()?.to_lowercase();
    let trouvee = LANGUES.iter().find(|(nom, _)| *nom == courte);
    trouvee.map(|(nom, _)| *nom)
}

/// Rend la langue du système, ou l'anglais si elle n'est pas fournie.
pub fn du_systeme() -> &'static str {
    let systeme = sys_locale::get_locale();
    systeme.as_deref().and_then(reconnaitre).unwrap_or("en")
}

impl Langue {
    /// Prépare les phrases de la commande et des modules.
    ///
    /// Échoue si un fichier de phrases est mal écrit, ce que les tests excluent.
    pub fn new(nom: &str, catalogue: &Catalogue) -> Result<Self, Box<dyn std::error::Error>> {
        let mut phrases = Phrases::default();
        for voulue in [nom, "en"] {
            if let Some((_, toml)) = LANGUES.iter().find(|(connue, _)| *connue == voulue) {
                phrases.completer(Phrases::depuis_toml(toml)?);
            }
        }
        phrases.completer(catalogue.phrases(nom)?);
        Ok(Self {
            nom: nom.to_string(),
            phrases,
        })
    }

    /// Rend une phrase sans valeur.
    pub fn dire(&self, code: &str) -> String {
        self.phrases.composer(code, &Map::new())
    }

    /// Rend une phrase avec ses valeurs.
    pub fn dire_avec(&self, code: &str, valeurs: &[(&str, Value)]) -> String {
        let valeurs = valeurs
            .iter()
            .map(|(nom, valeur)| (nom.to_string(), valeur.clone()));
        self.phrases.composer(code, &valeurs.collect())
    }

    /// Rend la phrase d'un signalement.
    pub fn signalement(&self, signalement: &Signalement) -> String {
        self.phrases
            .composer(&signalement.code, &signalement.valeurs)
    }

    /// Rend la phrase d'une réponse possible, avec les valeurs du doute.
    pub fn reponse(&self, signalement: &Signalement, reponse: &Reponse) -> String {
        let mut valeurs = signalement.valeurs.clone();
        valeurs.extend(reponse.valeurs.clone());
        let code = format!("answer-{}", reponse.code);
        let phrase = self.phrases.composer(&code, &valeurs);
        let precision = match reponse {
            r if r.a_venir => "reply-later",
            r if r.avec_texte => "reply-with-text",
            _ => return phrase,
        };
        self.dire_avec(precision, &[("answer", phrase.into())])
    }

    /// Rend la phrase de la réponse que l'utilisateur a choisie.
    pub fn choix(&self, signalement: &Signalement, choix: &Choix) -> String {
        let code = format!("answer-{}", choix.code);
        let phrase = self.phrases.composer(&code, &signalement.valeurs);
        match &choix.texte {
            Some(texte) => format!("{phrase} : {texte}"),
            None => phrase,
        }
    }

    /// Dit comment corriger un problème soi-même, si un module l'explique.
    pub fn correction(&self, signalement: &Signalement) -> Option<String> {
        let code = format!("fix-{}", signalement.code);
        let phrase = || self.phrases.composer(&code, &signalement.valeurs);
        self.phrases.connait(&code).then(phrase)
    }

    /// Compte des choses : `compter("note", 3)` donne « 3 notes ».
    pub fn compter(&self, chose: &str, nombre: usize) -> String {
        let accord = if nombre == 1 { "one" } else { "many" };
        self.dire_avec(&format!("{chose}-{accord}"), &[("count", nombre.into())])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cmd_5_les_langues_ont_les_memes_phrases() {
        let codes = |toml| {
            let phrases = Phrases::depuis_toml(toml).unwrap();
            phrases.codes().map(str::to_string).collect::<Vec<_>>()
        };
        assert_eq!(codes(LANGUES[0].1), codes(LANGUES[1].1));
    }

    #[test]
    fn cmd_5_la_langue_du_systeme_est_reconnue() {
        assert_eq!(reconnaitre("fr_FR.UTF-8"), Some("fr"));
        assert_eq!(reconnaitre("EN-us"), Some("en"));
        assert_eq!(reconnaitre("xx"), None);
    }
}
