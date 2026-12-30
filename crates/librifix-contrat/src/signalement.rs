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

/// Ce qu'un doute concerne (SIG-8).
///
/// Les questions suivent cet ordre : une réponse sur la structure peut faire disparaître des
/// doutes sur les notes, jamais l'inverse.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Sujet {
    /// Ce qui manque, comme une image absente.
    #[serde(rename = "missing")]
    Manque,
    /// Les parties du livre et leur ordre.
    #[serde(rename = "structure")]
    Structure,
    /// Les notes, et à qui elles sont.
    #[serde(rename = "notes")]
    Notes,
    /// Le texte lui-même : ses titres, ses lettres.
    #[serde(rename = "text")]
    Texte,
    /// Le reste.
    #[serde(rename = "other")]
    Autre,
    /// Un sujet que cette version ne connaît pas.
    #[serde(untagged)]
    Inconnu(String),
}

impl Sujet {
    /// Rend sa place dans l'ordre des questions.
    pub fn rang(&self) -> u8 {
        match self {
            Self::Manque => 0,
            Self::Structure => 1,
            Self::Notes => 2,
            Self::Texte => 3,
            Self::Autre => 4,
            Self::Inconnu(_) => 5,
        }
    }
}

/// Une réponse possible à un doute.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Reponse {
    /// Son code, qui ne change jamais, comme `remove-line`. Sa phrase est rangée sous
    /// `answer-remove-line`.
    pub code: String,
    /// De quoi compléter la phrase, en plus des valeurs du signalement.
    #[serde(rename = "values", default, skip_serializing_if = "Map::is_empty")]
    pub valeurs: Objet,
    /// Vrai si elle demande un texte de plus, comme le nom d'une partie.
    #[serde(rename = "text", default, skip_serializing_if = "est_faux")]
    pub avec_texte: bool,
    /// Vrai si le module ne sait pas encore l'appliquer.
    #[serde(rename = "pending", default, skip_serializing_if = "est_faux")]
    pub a_venir: bool,
}

/// La réponse que l'utilisateur a choisie.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Choix {
    /// Le code de la réponse.
    pub code: String,
    /// Le texte donné avec elle, si elle en demande un.
    #[serde(rename = "text", default, skip_serializing_if = "Option::is_none")]
    pub texte: Option<String>,
}

fn est_faux(valeur: &bool) -> bool {
    !valeur
}

/// Ce qui a été corrigé, ce qui est douteux, ou ce qui bloque.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Signalement {
    /// Info, à vérifier ou bloquant.
    #[serde(rename = "severity")]
    pub gravite: Gravite,
    /// Son code, qui ne change jamais, comme `unreferenced-note` (SIG-1).
    pub code: String,
    /// De quoi retrouver ce doute à la prochaine lecture (SIG-11). Le core le remplit, un
    /// module le laisse vide. Il n'est pas montré à l'utilisateur.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub id: String,
    /// Le réglage en cause, comme `notes.reference`, si c'en est un (MOD-11).
    #[serde(rename = "option", default, skip_serializing_if = "Option::is_none")]
    pub reglage: Option<String>,
    /// De quoi compléter la phrase, comme `{"note": "12"}`.
    ///
    /// Une valeur écrite en texte désigne la chose, un nombre la compte : seules les premières
    /// servent à retrouver un doute.
    #[serde(rename = "values", default, skip_serializing_if = "Map::is_empty")]
    pub valeurs: Objet,
    /// Ce qu'il concerne, si c'est un doute.
    #[serde(rename = "topic", default, skip_serializing_if = "Option::is_none")]
    pub sujet: Option<Sujet>,
    /// Les réponses possibles. La première est celle de la lecture provisoire, s'il y en a
    /// une.
    #[serde(rename = "answers", default, skip_serializing_if = "Vec::is_empty")]
    pub reponses: Vec<Reponse>,
    /// La réponse choisie par l'utilisateur. Un module reçoit ainsi les doutes déjà réglés
    /// (SIG-10), et n'a pas à remplir ce champ.
    #[serde(rename = "answer", default, skip_serializing_if = "Option::is_none")]
    pub reponse: Option<Choix>,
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
            id: String::new(),
            reglage: None,
            valeurs: Map::new(),
            sujet: None,
            reponses: Vec::new(),
            reponse: None,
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

    /// Dit ce que ce doute concerne, et les codes de ses réponses possibles.
    pub fn sur_le_sujet(mut self, sujet: Sujet, reponses: &[&str]) -> Self {
        self.sujet = Some(sujet);
        let reponse = |code: &&str| Reponse {
            code: code.to_string(),
            valeurs: Map::new(),
            avec_texte: false,
            a_venir: false,
        };
        self.reponses = reponses.iter().map(reponse).collect();
        self
    }

    /// Dit si deux signalements d'une même version des sources parlent de la même chose.
    ///
    /// Les nombres ne comptent pas : une autre réponse a pu les changer.
    pub fn est_le_meme(&self, autre: &Self) -> bool {
        let textes = |s: &Self| -> Vec<(String, Value)> {
            let textes = s.valeurs.iter().filter(|(_, valeur)| valeur.is_string());
            textes.map(|(n, v)| (n.clone(), v.clone())).collect()
        };
        self.code == autre.code
            && self.reglage == autre.reglage
            && self.origine == autre.origine
            && textes(self) == textes(autre)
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

    /// Dit s'il y a une phrase pour ce code.
    pub fn connait(&self, code: &str) -> bool {
        self.modeles.contains_key(code)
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
    fn sig_8_un_doute_garde_son_sujet_et_ses_reponses() {
        let doute = Signalement::a_verifier("missing-image")
            .sur_le_sujet(Sujet::Manque, &["keep-as-text", "remove-line"]);
        let json = json!({
            "severity": "warning", "code": "missing-image", "topic": "missing",
            "answers": [{"code": "keep-as-text"}, {"code": "remove-line"}]
        });
        assert_eq!(serde_json::to_value(&doute).unwrap(), json);
        assert_eq!(serde_json::from_value::<Signalement>(json).unwrap(), doute);
        // Un sujet plus récent que cette version est gardé tel quel.
        let json = json!({"severity": "warning", "code": "a", "topic": "music"});
        let lu: Signalement = serde_json::from_value(json.clone()).unwrap();
        assert_eq!(lu.sujet, Some(Sujet::Inconnu("music".to_string())));
        assert_eq!(serde_json::to_value(&lu).unwrap(), json);
    }

    #[test]
    fn sig_10_le_meme_doute_est_reconnu_meme_si_un_comptage_change() {
        let doute = |nom: &str, nombre: u32, ligne| {
            let doute = Signalement::a_verifier("a").avec("name", nom);
            doute.avec("count", nombre).dans("f", ligne)
        };
        let ici = doute("x", 1, 3);
        assert!(ici.est_le_meme(&doute("x", 2, 3)));
        assert!(!ici.est_le_meme(&doute("y", 1, 3)));
        assert!(!ici.est_le_meme(&doute("x", 1, 4)));
        assert!(!ici.est_le_meme(&doute("x", 1, 3).sur_reglage("order")));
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
