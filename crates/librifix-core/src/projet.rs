//! Un dossier donné par l'utilisateur : un projet, ou un simple dossier de textes.
//!
//! À cette étape, un projet peut seulement être lu. Sa création arrive à l'étape 3.

use std::path::{Path, PathBuf};

use librifix_contrat::livre::Metadonnees;
use librifix_contrat::signalement::Signalement;
use toml::{Table, Value};

use crate::erreur::Erreur;
use crate::reglages::fichiers::FichierReglages;
use crate::reglages::fusion::{inconnu, mauvais_type};

/// Le fichier qui fait d'un dossier un projet.
const FICHIER: &str = "librifix.toml";

/// Un dossier ouvert.
#[derive(Debug)]
pub struct Projet {
    /// Où sont les textes : `sources/` dans un projet, sinon le dossier lui-même.
    pub sources: PathBuf,
    /// Le fichier du projet, s'il y en a un.
    pub fichier: Option<FichierReglages>,
    /// Ce que ce fichier dit du livre.
    pub livre: Metadonnees,
}

impl Projet {
    /// Ouvre un dossier. Il doit exister.
    pub fn ouvrir(dossier: &Path) -> Result<Self, Erreur> {
        // Lire le dossier dit tout de suite s'il manque ou s'il est interdit.
        std::fs::read_dir(dossier).map_err(|cause| Erreur::fichier(dossier, cause))?;
        let Some(fichier) = FichierReglages::lire(&dossier.join(FICHIER))? else {
            return Ok(Self {
                sources: dossier.to_path_buf(),
                fichier: None,
                livre: Metadonnees::default(),
            });
        };
        let livre = lire_livre(&fichier).map_err(Erreur::Configuration)?;
        let sources = dossier.join("sources");
        if !sources.is_dir() {
            return Err(Erreur::SansSources(sources));
        }
        Ok(Self {
            sources,
            fichier: Some(fichier),
            livre,
        })
    }
}

/// Lit la rubrique `[book]`.
fn lire_livre(fichier: &FichierReglages) -> Result<Metadonnees, Vec<Signalement>> {
    let place = |defaut: Signalement, chemin: &[&str]| {
        let chemin: Vec<String> = chemin.iter().map(|nom| nom.to_string()).collect();
        let origine = fichier.origine(&chemin);
        vec![Signalement { origine, ..defaut }]
    };
    let table = match fichier.table.get("book") {
        None => return Ok(Metadonnees::default()),
        Some(Value::Table(table)) => table.clone(),
        Some(_) => return Err(place(mauvais_type("book", "table"), &["book"])),
    };
    // Chaque champ est essayé seul : l'erreur peut ainsi nommer le bon, avec sa ligne.
    for (nom, valeur) in &table {
        let seul = Table::from_iter([(nom.clone(), valeur.clone())]);
        match seul.try_into::<Metadonnees>() {
            Ok(lu) if !lu.inconnus.is_empty() => {
                let connus = CHAMPS.iter().copied();
                let defaut = inconnu("unknown-setting", nom, connus);
                return Err(place(defaut, &["book", nom]));
            }
            Ok(_) => {}
            Err(cause) => {
                let defaut = Signalement::bloquant("wrong-book-field")
                    .avec("name", nom.as_str())
                    .avec("detail", cause.message());
                return Err(place(defaut, &["book", nom]));
            }
        }
    }
    table
        .try_into()
        .map_err(|_| place(mauvais_type("book", "table"), &["book"]))
}

/// Les champs de `[book]`, pour proposer le bon en cas de faute de frappe.
const CHAMPS: [&str; 14] = [
    "title",
    "subtitle",
    "authors",
    "contributors",
    "language",
    "publisher",
    "date",
    "identifier",
    "isbn",
    "series",
    "subjects",
    "description",
    "rights",
    "source",
];

#[cfg(test)]
mod tests {
    use super::*;

    fn livre(toml: &str) -> Result<Metadonnees, Vec<Signalement>> {
        lire_livre(&FichierReglages::depuis_toml("librifix.toml", toml).unwrap())
    }

    #[test]
    fn tous_les_champs_proposes_existent() {
        for champ in CHAMPS {
            // Un champ connu refuse un booléen, un champ inconnu l'accepte.
            assert!(
                livre(&format!("[book]\n{champ} = true")).is_err(),
                "{champ}"
            );
        }
    }

    #[test]
    fn cfg_3_une_faute_dans_book_donne_sa_ligne() {
        let defauts = livre("[book]\ntitle = \"a\"\nlangage = \"fr\"").unwrap_err();
        assert_eq!(defauts[0].code, "unknown-setting-suggestion");
        assert_eq!(defauts[0].valeurs["suggestion"], "language");
        assert_eq!(defauts[0].origine.ligne, Some(3));

        let defauts = livre("[book]\nauthors = \"Jean\"").unwrap_err();
        assert_eq!(defauts[0].code, "wrong-book-field");
        assert_eq!(defauts[0].origine.ligne, Some(2));
    }
}
