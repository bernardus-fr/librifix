//! Les préférences de l'utilisateur : son dossier de configuration et `config.toml`.

use std::env;
use std::path::PathBuf;

use librifix_contrat::signalement::Signalement;
use toml::Value;

use crate::erreur::Erreur;
use crate::reglages::fichiers::FichierReglages;
use crate::reglages::fusion::mauvais_type;

/// La variable qui remplace le dossier de configuration habituel.
const VARIABLE: &str = "LIBRIFIX_CONFIG_DIR";

/// Les préférences de l'utilisateur. Toutes sont facultatives (CFG-6).
#[derive(Debug, Default)]
pub struct Preferences {
    /// Le dossier de configuration, où se trouvent aussi ses conventions.
    pub dossier: Option<PathBuf>,
    /// Le dossier où Librifix range ses propres données, comme les fiches des livres (MET-2).
    pub donnees: Option<PathBuf>,
    /// Son fichier `config.toml`.
    pub fichier: Option<FichierReglages>,
    /// La langue des messages, `language`.
    pub langue: Option<String>,
    /// Le nombre de tâches à mener en même temps, `threads`.
    pub threads: Option<usize>,
}

impl Preferences {
    /// Lit les préférences. Un fichier absent n'est pas une erreur.
    pub fn lire() -> Result<Self, Erreur> {
        let Some(dossier) = dossier_habituel() else {
            return Ok(Self::default());
        };
        let fichier = FichierReglages::lire(&dossier.join("config.toml"))?;
        let mut preferences = Self {
            dossier: Some(dossier),
            donnees: dossier_des_donnees(),
            ..Self::default()
        };
        if let Some(fichier) = fichier {
            let defaut = |nom: &str, attendu: &str| {
                let origine = fichier.origine(&[nom.to_string()]);
                let defaut = mauvais_type(nom, attendu);
                Erreur::Configuration(vec![Signalement { origine, ..defaut }])
            };
            match fichier.table.get("language") {
                None => {}
                Some(Value::String(langue)) => preferences.langue = Some(langue.clone()),
                Some(_) => return Err(defaut("language", "text")),
            }
            if let Some(valeur) = fichier.table.get("threads") {
                let nombre = valeur.as_integer().and_then(|n| usize::try_from(n).ok());
                let nombre = nombre.filter(|n| *n > 0);
                preferences.threads = Some(nombre.ok_or_else(|| defaut("threads", "integer"))?);
            }
            preferences.fichier = Some(fichier);
        }
        Ok(preferences)
    }
}

/// Lit une variable qui contient un dossier. Vide, elle compte comme absente.
fn variable(nom: &str) -> Option<PathBuf> {
    let valeur = env::var_os(nom).filter(|valeur| !valeur.is_empty());
    valeur.map(PathBuf::from)
}

/// Rend le dossier des données, selon l'usage de chaque système. Avec un dossier de
/// configuration choisi à la main, elles sont rangées dedans : tout reste au même endroit.
fn dossier_des_donnees() -> Option<PathBuf> {
    if let Some(dossier) = variable(VARIABLE) {
        return Some(dossier.join("data"));
    }
    let parent = if cfg!(windows) {
        variable("LOCALAPPDATA")
    } else if cfg!(target_os = "macos") {
        env::home_dir().map(|maison| maison.join("Library").join("Application Support"))
    } else {
        let maison = || env::home_dir().map(|m| m.join(".local").join("share"));
        variable("XDG_DATA_HOME").or_else(maison)
    };
    parent.map(|parent| parent.join("librifix"))
}

/// Rend le dossier de configuration, selon l'usage de chaque système.
fn dossier_habituel() -> Option<PathBuf> {
    if let Some(dossier) = variable(VARIABLE) {
        return Some(dossier);
    }
    let parent = if cfg!(windows) {
        variable("APPDATA")
    } else if cfg!(target_os = "macos") {
        env::home_dir().map(|maison| maison.join("Library").join("Application Support"))
    } else {
        variable("XDG_CONFIG_HOME").or_else(|| env::home_dir().map(|m| m.join(".config")))
    };
    parent.map(|parent| parent.join("librifix"))
}
