//! Le numéro de format, contrôlé avant de lire un livre ou un texte brut.
//!
//! Il n'existe qu'un format pour l'instant. Quand il y en aura un deuxième, la
//! conversion des anciens fichiers se fera ici.

use std::error::Error;
use std::fmt;

use serde::Deserialize;
use serde::de::DeserializeOwned;

/// Ce qui empêche de lire un livre ou un texte brut.
#[derive(Debug)]
pub enum ErreurLecture {
    /// Le format n'est pas celui de cette version. Si `lu` est plus grand que `attendu`,
    /// le fichier vient d'une version plus récente de Librifix.
    Format {
        /// Le numéro trouvé.
        lu: u32,
        /// Le numéro que cette version comprend.
        attendu: u32,
    },
    /// Le JSON est mal formé, ou il lui manque un champ. L'erreur donne la ligne.
    Json(serde_json::Error),
}

// Ces phrases vont dans les logs. Celles de l'utilisateur viendront de `lang/`.
impl fmt::Display for ErreurLecture {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Format { lu, attendu } => {
                write!(f, "format {lu} non reconnu, attendu {attendu}")
            }
            Self::Json(cause) => write!(f, "contenu illisible : {cause}"),
        }
    }
}

impl Error for ErreurLecture {}

/// Le seul champ à lire avant de savoir si on comprend le reste.
#[derive(Deserialize)]
struct Entete {
    format: u32,
}

/// Lit un JSON, après avoir vérifié que son format est celui attendu.
///
/// Le numéro est lu seul d'abord : le reste d'un format plus récent peut avoir changé,
/// et donnerait une erreur qui cacherait la vraie cause.
///
/// `T` est le type à lire, choisi par celui qui appelle : un livre ou un texte brut.
pub(crate) fn lire<T: DeserializeOwned>(json: &str, attendu: u32) -> Result<T, ErreurLecture> {
    let entete: Entete = serde_json::from_str(json).map_err(ErreurLecture::Json)?;
    if entete.format != attendu {
        return Err(ErreurLecture::Format {
            lu: entete.format,
            attendu,
        });
    }
    serde_json::from_str(json).map_err(ErreurLecture::Json)
}
