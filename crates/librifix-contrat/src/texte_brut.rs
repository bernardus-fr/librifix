//! Le texte brut : des fichiers et leurs lignes, avant que `reader` en fasse un livre.
//!
//! Ce fichier décrit cette forme et la convertit en JSON, dans les deux sens. Il ne lit
//! pas les textes de l'utilisateur, et n'y cherche ni titre, ni note, ni style.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::versions::{self, ErreurLecture};

/// Le numéro du format écrit par cette version de Librifix.
///
/// Il n'augmente que si un champ est retiré ou change de sens, jamais pour un ajout.
pub const FORMAT: u32 = 1;

/// Les textes d'un livre, tels qu'ils circulent avant d'être compris.
///
/// ```
/// use librifix_contrat::texte_brut::{Fichier, Ligne, TexteBrut};
///
/// let lignes = vec![Ligne::new(1, "Enfance"), Ligne::new(2, "")];
/// let texte = TexteBrut::new(vec![Fichier::new("chapitre1.txt", lignes)]);
///
/// let json = texte.vers_json()?;
/// assert_eq!(TexteBrut::depuis_json(&json)?, texte);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TexteBrut {
    /// Le numéro du format, voir [`FORMAT`].
    pub format: u32,
    /// Les fichiers de texte.
    #[serde(rename = "files")]
    pub fichiers: Vec<Fichier>,
    /// Les champs que cette version ne connaît pas, gardés et réécrits (BRU-6).
    #[serde(flatten)]
    pub inconnus: Map<String, Value>,
}

/// Un fichier de texte et ses lignes.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Fichier {
    /// Son chemin depuis le dossier des sources, avec des `/` sur tous les systèmes.
    #[serde(rename = "path")]
    pub chemin: String,
    /// Ses lignes, même vides.
    #[serde(rename = "lines")]
    pub lignes: Vec<Ligne>,
    /// Les champs que cette version ne connaît pas, gardés et réécrits (BRU-6).
    #[serde(flatten)]
    pub inconnus: Map<String, Value>,
}

/// Une ligne de texte, et l'endroit d'où elle vient.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Ligne {
    /// Son numéro dans le fichier d'origine, à partir de 1. Une correction ne le change
    /// pas : un signalement montre ainsi la bonne ligne (BRU-3).
    #[serde(rename = "line")]
    pub numero: u32,
    /// Son texte, sans la fin de ligne.
    #[serde(rename = "text")]
    pub texte: String,
    /// Sa page, si on la connaît. Sinon, le champ n'est pas écrit dans le JSON.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page: Option<u32>,
    /// Les champs que cette version ne connaît pas, gardés et réécrits (BRU-6).
    #[serde(flatten)]
    pub inconnus: Map<String, Value>,
}

impl TexteBrut {
    /// Crée un texte brut au format actuel.
    pub fn new(fichiers: Vec<Fichier>) -> Self {
        Self {
            format: FORMAT,
            fichiers,
            inconnus: Map::new(),
        }
    }

    /// Lit un texte brut écrit en JSON.
    ///
    /// Échoue si le JSON est mal formé, s'il lui manque un champ obligatoire, ou si son
    /// format n'est pas celui de cette version.
    pub fn depuis_json(json: &str) -> Result<Self, ErreurLecture> {
        versions::lire(json, FORMAT)
    }

    /// Écrit ce texte brut en JSON, indenté pour rester lisible.
    ///
    /// L'échec vient de `serde_json`. Il n'est pas attendu avec ces structures.
    pub fn vers_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(self)
    }
}

impl Fichier {
    /// Crée un fichier à partir de son chemin et de ses lignes.
    pub fn new(chemin: &str, lignes: Vec<Ligne>) -> Self {
        Self {
            chemin: chemin.to_string(),
            lignes,
            inconnus: Map::new(),
        }
    }
}

impl Ligne {
    /// Crée une ligne dont la page est inconnue.
    pub fn new(numero: u32, texte: &str) -> Self {
        Self {
            numero,
            texte: texte.to_string(),
            page: None,
            inconnus: Map::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Lit puis réécrit un JSON, et compare le contenu sans tenir compte de la mise en page.
    fn verifier_aller_retour(json: &str) {
        let reecrit = TexteBrut::depuis_json(json).unwrap().vers_json().unwrap();
        let avant: Value = serde_json::from_str(json).unwrap();
        let apres: Value = serde_json::from_str(&reecrit).unwrap();
        assert_eq!(avant, apres);
    }

    #[test]
    fn bru_1_chaque_ligne_garde_son_fichier_son_numero_et_son_texte() {
        let json = r#"{"format": 1, "files": [{"path": "chapitre1.txt", "lines": [
            {"line": 1, "text": "Enfance"},
            {"line": 2, "text": ""},
            {"line": 3, "text": "Turing[1] naît à Londres.", "page": 7}
        ]}]}"#;

        let texte = TexteBrut::depuis_json(json).unwrap();

        let mut derniere = Ligne::new(3, "Turing[1] naît à Londres.");
        derniere.page = Some(7);
        let lignes = vec![Ligne::new(1, "Enfance"), Ligne::new(2, ""), derniere];
        let attendu = TexteBrut::new(vec![Fichier::new("chapitre1.txt", lignes)]);
        assert_eq!(texte, attendu);
    }

    #[test]
    fn bru_7_lire_puis_reecrire_ne_perd_rien() {
        verifier_aller_retour(
            r#"{"format": 1, "files": [
                {"path": "vide.txt", "lines": []},
                {"path": "tome 1/été.txt", "lines": [
                    {"line": 1, "text": "  « R&D » <b> \"x\" \\[3]\t²  ", "page": 1},
                    {"line": 4, "text": ""}
                ]}
            ]}"#,
        );
    }

    #[test]
    fn bru_6_un_champ_inconnu_est_garde_a_chaque_niveau() {
        verifier_aller_retour(
            r#"{"format": 1, "futur": [1, null], "files": [{
                "path": "a.txt", "futur": {"b": true}, "lines": [{
                    "line": 1, "text": "a",
                    "extensions": {"ocr-tesseract": {"confidence": 0.82}}
                }]
            }]}"#,
        );
    }

    #[test]
    fn bru_1_une_page_inconnue_n_est_pas_ecrite() {
        let fichier = Fichier::new("a.txt", vec![Ligne::new(1, "a")]);
        let json = TexteBrut::new(vec![fichier]).vers_json().unwrap();
        assert!(!json.contains("page"));
    }

    #[test]
    fn bru_6_un_format_plus_recent_est_refuse_meme_si_le_reste_a_change() {
        let erreur = TexteBrut::depuis_json(r#"{"format": 2, "documents": {}}"#).unwrap_err();
        assert!(matches!(erreur, ErreurLecture::Format { lu: 2, .. }));
    }

    #[test]
    fn un_champ_obligatoire_absent_est_une_erreur() {
        let json = r#"{"format": 1, "files": [{"path": "a.txt", "lines": [{"line": 1}]}]}"#;
        let erreur = TexteBrut::depuis_json(json).unwrap_err();
        assert!(erreur.to_string().contains("`text`"), "{erreur}");
    }

    #[test]
    fn un_json_coupe_est_une_erreur() {
        let erreur = TexteBrut::depuis_json(r#"{"format": 1, "files": ["#).unwrap_err();
        assert!(matches!(erreur, ErreurLecture::Json(_)));
    }
}
