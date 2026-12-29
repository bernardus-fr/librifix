//! La fiche d'un module, `module.toml` : son nom, ce qu'il reçoit et rend, ses réglages.
//!
//! Elle suffit au core pour vérifier une chaîne et repérer une faute de frappe dans un
//! réglage. Elle ne dit pas ce que les réglages signifient : seul le module le sait.

use std::collections::BTreeMap;
use std::error::Error;
use std::fmt;

use serde::{Deserialize, Serialize};
use toml::Value;

use crate::matiere::Matiere;

/// La version des règles d'échange que Librifix connaît (MOD-12).
pub const CONTRAT: u32 = 1;

/// La fiche d'un module.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Fiche {
    /// Qui il est et ce qu'il fait.
    pub module: Description,
    /// Ses réglages, par nom. Un réglage rangé dans une rubrique s'écrit `notes.reference`.
    #[serde(rename = "options", default)]
    pub reglages: BTreeMap<String, Reglage>,
}

/// La rubrique `[module]` d'une fiche.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Description {
    /// Son nom, en minuscules, chiffres et tirets (MOD-2).
    #[serde(rename = "name")]
    pub nom: String,
    /// Sa version, libre.
    pub version: String,
    /// La version des règles d'échange qu'il suit.
    #[serde(rename = "contract")]
    pub contrat: u32,
    /// Sa catégorie, donc sa place logique dans la chaîne (MOD-20).
    #[serde(rename = "stage", default)]
    pub categorie: Option<Categorie>,
    /// Ce qu'il reçoit.
    #[serde(rename = "input")]
    pub entree: Matiere,
    /// Ce qu'il rend.
    #[serde(rename = "output")]
    pub sortie: Matiere,
    /// Ce qu'il sait faire (MOD-11).
    pub actions: Vec<Action>,
    /// Les métadonnées du livre dont il a besoin, comme `language` (MOD-15).
    #[serde(rename = "metadata", default)]
    pub metadonnees: Vec<String>,
}

/// Les catégories de modules, dans l'ordre de la chaîne.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Categorie {
    /// Lire les fichiers.
    Import,
    /// Nettoyer les images de pages.
    Scan,
    /// Lire le texte des images.
    Ocr,
    /// Retirer les numéros de page et les titres courants.
    PageCleanup,
    /// Réparer les lignes.
    LineCleanup,
    /// Comprendre la structure.
    Reader,
    /// Corriger les mots.
    Correction,
    /// Guillemets, espaces.
    Typography,
    /// Préparer les images.
    Media,
    /// Fabriquer.
    Output,
    /// Vérifier.
    Check,
}

impl Categorie {
    /// Dit si un module de cette catégorie peut recevoir et rendre ces matières.
    pub fn accepte(self, entree: Matiere, sortie: Matiere) -> bool {
        use Matiere::{Aucune, Livre, Pages, Publication, Source, Texte};
        match self {
            Self::Import => entree == Source && matches!(sortie, Texte | Pages),
            Self::Scan => (entree, sortie) == (Pages, Pages),
            Self::Ocr => (entree, sortie) == (Pages, Texte),
            Self::PageCleanup | Self::LineCleanup => (entree, sortie) == (Texte, Texte),
            Self::Reader => (entree, sortie) == (Texte, Livre),
            Self::Correction | Self::Typography | Self::Media => (entree, sortie) == (Livre, Livre),
            Self::Output => (entree, sortie) == (Livre, Publication),
            Self::Check => (entree, sortie) == (Publication, Aucune),
        }
    }
}

/// Ce qu'on peut demander à un module.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Action {
    /// Faire le travail. La seule obligatoire.
    Run,
    /// Vérifier le sens de ses réglages, avant que la chaîne commence.
    Check,
    /// Regarder sa matière d'entrée et proposer des réglages.
    Detect,
}

/// Un réglage déclaré par un module.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Reglage {
    /// Les formes acceptées. Le plus souvent une seule.
    #[serde(rename = "type", deserialize_with = "une_ou_plusieurs")]
    pub types: Vec<TypeReglage>,
    /// Les valeurs possibles d'un [`TypeReglage::Choice`].
    #[serde(rename = "values", default)]
    pub valeurs: Vec<String>,
    /// La valeur utilisée si personne ne la donne.
    #[serde(rename = "default", default)]
    pub defaut: Option<Value>,
    /// Vrai si ce réglage est propre à un livre : un modèle ne le recopie pas (PRJ-12).
    #[serde(rename = "per-book", default)]
    pub par_livre: bool,
    /// Vrai si une liste s'ajoute à celle du niveau précédent, au lieu de la remplacer : la
    /// fiche écrit `merge = "add"` (CFG-4).
    #[serde(rename = "merge", default, deserialize_with = "lire_ajout")]
    pub s_ajoute: bool,
    /// Si ce réglage nomme un fichier de réglages, le dossier où le chercher, comme
    /// `conventions` (CFG-10).
    #[serde(rename = "folder", default)]
    pub dossier: Option<String>,
}

/// La forme d'un réglage.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TypeReglage {
    /// Un texte.
    Text,
    /// Un nombre entier.
    Integer,
    /// `true` ou `false`.
    Boolean,
    /// Une liste de textes.
    List,
    /// Des noms libres, chacun avec un texte.
    Table,
    /// Un texte parmi ceux de `values`.
    Choice,
}

impl TypeReglage {
    /// Rend son nom, comme dans une fiche.
    pub fn nom(self) -> &'static str {
        match self {
            Self::Text => "text",
            Self::Integer => "integer",
            Self::Boolean => "boolean",
            Self::List => "list",
            Self::Table => "table",
            Self::Choice => "choice",
        }
    }
}

impl Reglage {
    /// Dit si une valeur a une des formes acceptées.
    pub fn accepte(&self, valeur: &Value) -> bool {
        self.types.iter().any(|forme| match (forme, valeur) {
            (TypeReglage::Text, Value::String(_))
            | (TypeReglage::Integer, Value::Integer(_))
            | (TypeReglage::Boolean, Value::Boolean(_)) => true,
            (TypeReglage::List, Value::Array(liste)) => liste.iter().all(Value::is_str),
            (TypeReglage::Table, Value::Table(table)) => table.values().all(Value::is_str),
            (TypeReglage::Choice, Value::String(texte)) => self.valeurs.contains(texte),
            _ => false,
        })
    }
}

/// Ce qui rend une fiche inutilisable.
#[derive(Debug)]
pub enum ErreurFiche {
    /// Le TOML est mal formé, ou il manque une information. L'erreur donne la ligne.
    Toml(toml::de::Error),
    /// Le module demande des règles d'échange plus récentes que celles de Librifix.
    ContratTropRecent(u32),
    /// Le nom ne contient pas seulement des minuscules, des chiffres et des tirets.
    Nom(String),
    /// Le module ne sait pas travailler : `run` manque dans ses actions.
    SansTravail,
    /// Ce qu'il reçoit et rend ne va pas avec sa catégorie (MOD-20).
    Categorie,
    /// La valeur par défaut de ce réglage n'a pas la forme annoncée.
    Reglage(String),
}

// Ces phrases vont dans les logs. Celles de l'utilisateur viennent de `lang/`.
impl fmt::Display for ErreurFiche {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Toml(cause) => write!(f, "fiche illisible : {cause}"),
            Self::ContratTropRecent(lu) => {
                write!(f, "contrat {lu} trop récent, Librifix connaît {CONTRAT}")
            }
            Self::Nom(nom) => write!(f, "nom de module refusé : {nom}"),
            Self::SansTravail => write!(f, "l'action `run` manque"),
            Self::Categorie => write!(f, "matières incompatibles avec la catégorie"),
            Self::Reglage(nom) => write!(f, "valeur par défaut refusée : {nom}"),
        }
    }
}

impl Error for ErreurFiche {}

impl Fiche {
    /// Lit une fiche et vérifie qu'elle est cohérente.
    ///
    /// ```
    /// use librifix_contrat::fiche::Fiche;
    ///
    /// let fiche = Fiche::depuis_toml(r#"
    ///     [module]
    ///     name = "dehyphenate"
    ///     version = "0.1.0"
    ///     contract = 1
    ///     stage = "line-cleanup"
    ///     input = "text"
    ///     output = "text"
    ///     actions = ["run"]
    /// "#)?;
    /// assert_eq!(fiche.module.nom, "dehyphenate");
    /// # Ok::<(), librifix_contrat::fiche::ErreurFiche>(())
    /// ```
    pub fn depuis_toml(toml: &str) -> Result<Self, ErreurFiche> {
        // Le contrat est lu seul d'abord : le reste d'une fiche plus récente peut avoir
        // changé, et donnerait une erreur qui cacherait la vraie cause.
        let entete: Entete = toml::from_str(toml).map_err(ErreurFiche::Toml)?;
        if entete.module.contract > CONTRAT {
            return Err(ErreurFiche::ContratTropRecent(entete.module.contract));
        }
        let fiche: Self = toml::from_str(toml).map_err(ErreurFiche::Toml)?;
        fiche.verifier()?;
        Ok(fiche)
    }

    fn verifier(&self) -> Result<(), ErreurFiche> {
        let module = &self.module;
        let permis = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-';
        if module.nom.is_empty() || !module.nom.chars().all(permis) {
            return Err(ErreurFiche::Nom(module.nom.clone()));
        }
        if !module.actions.contains(&Action::Run) {
            return Err(ErreurFiche::SansTravail);
        }
        if let Some(categorie) = module.categorie
            && !categorie.accepte(module.entree, module.sortie)
        {
            return Err(ErreurFiche::Categorie);
        }
        for (nom, reglage) in &self.reglages {
            if let Some(defaut) = &reglage.defaut
                && !reglage.accepte(defaut)
            {
                return Err(ErreurFiche::Reglage(nom.clone()));
            }
        }
        Ok(())
    }
}

#[derive(Deserialize)]
struct Entete {
    module: EnteteModule,
}

#[derive(Deserialize)]
struct EnteteModule {
    contract: u32,
}

/// Lit `merge = "add"`, la seule valeur possible.
fn lire_ajout<'de, D: serde::Deserializer<'de>>(source: D) -> Result<bool, D::Error> {
    match String::deserialize(source)?.as_str() {
        "add" => Ok(true),
        autre => Err(serde::de::Error::custom(format!(
            "`merge` vaut {autre}, attendu `add`"
        ))),
    }
}

/// Lit `type = "list"` comme `type = ["choice", "list"]`.
fn une_ou_plusieurs<'de, D>(source: D) -> Result<Vec<TypeReglage>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Forme {
        Une(TypeReglage),
        Plusieurs(Vec<TypeReglage>),
    }
    Ok(match Forme::deserialize(source)? {
        Forme::Une(forme) => vec![forme],
        Forme::Plusieurs(formes) => formes,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Une fiche correcte, dont on remplace un morceau.
    fn fiche(ancien: &str, nouveau: &str) -> Result<Fiche, ErreurFiche> {
        let toml = r#"
            [module]
            name = "ocr-tesseract"
            version = "0.1.0"
            contract = 1
            stage = "ocr"
            input = "pages"
            output = "text"
            actions = ["check", "run"]
            metadata = ["language"]
            command = ["python3", "ocr.py"]

            [options.language]
            type = "text"
            default = "fra"

            [options."notes.placement"]
            type = ["choice", "list"]
            values = ["file", "end"]
        "#;
        assert!(toml.contains(ancien));
        Fiche::depuis_toml(&toml.replace(ancien, nouveau))
    }

    #[test]
    fn la_fiche_d_architecture_est_lue() {
        let fiche = fiche("", "").unwrap();
        assert_eq!(fiche.module.categorie, Some(Categorie::Ocr));
        assert_eq!(fiche.module.metadonnees, ["language"]);
        assert_eq!(fiche.reglages["language"].types, [TypeReglage::Text]);
    }

    #[test]
    fn mod_2_un_nom_mal_ecrit_est_refuse() {
        for nom in ["Ocr", "ocr tesseract", "océan", "../ocr", ""] {
            let erreur = fiche("ocr-tesseract", nom).unwrap_err();
            assert!(matches!(erreur, ErreurFiche::Nom(_)), "{nom}");
        }
    }

    #[test]
    fn mod_11_l_action_run_est_obligatoire() {
        let erreur = fiche(r#"["check", "run"]"#, r#"["check"]"#).unwrap_err();
        assert!(matches!(erreur, ErreurFiche::SansTravail));
    }

    #[test]
    fn mod_12_un_contrat_plus_recent_est_refuse() {
        let erreur = fiche("contract = 1", "contract = 2").unwrap_err();
        assert!(matches!(erreur, ErreurFiche::ContratTropRecent(2)));
    }

    #[test]
    fn mod_12_une_information_ajoutee_plus_tard_ne_casse_rien() {
        assert!(fiche("contract = 1", "contract = 1\nfuture = true").is_ok());
    }

    #[test]
    fn mod_20_les_matieres_doivent_aller_avec_la_categorie() {
        let erreur = fiche(r#"output = "text""#, r#"output = "book""#).unwrap_err();
        assert!(matches!(erreur, ErreurFiche::Categorie));
        assert!(Categorie::PageCleanup < Categorie::LineCleanup);
    }

    #[test]
    fn une_valeur_par_defaut_a_la_forme_annoncee() {
        let erreur = fiche(r#"default = "fra""#, "default = 3").unwrap_err();
        assert!(matches!(erreur, ErreurFiche::Reglage(nom) if nom == "language"));
    }

    #[test]
    fn cfg_4_une_liste_peut_s_ajouter() {
        let avec = |ajout: &str| fiche("default = \"fra\"", &format!("default = \"fra\"\n{ajout}"));
        assert!(!avec("").unwrap().reglages["language"].s_ajoute);
        assert!(avec("merge = \"add\"").unwrap().reglages["language"].s_ajoute);
        assert!(matches!(
            avec("merge = \"ajouter\""),
            Err(ErreurFiche::Toml(_))
        ));
    }

    #[test]
    fn cfg_3_un_reglage_n_accepte_que_ses_formes() {
        let fiche = fiche("", "").unwrap();
        let accepte = |toml: &str| {
            let table: toml::Table = toml::from_str(&format!("v = {toml}")).unwrap();
            fiche.reglages["notes.placement"].accepte(&table["v"])
        };
        assert!(accepte(r#""file""#) && accepte(r#"["a", "b"]"#) && accepte("[]"));
        assert!(!accepte(r#""autre""#) && !accepte("[1]") && !accepte("true"));
    }
}
