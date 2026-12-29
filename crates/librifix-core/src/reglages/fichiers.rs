//! Lire un fichier de réglages en retenant la ligne de chaque valeur.

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::Path;

use librifix_contrat::livre::Origine;
use librifix_contrat::signalement::Signalement;
use toml::Table;
use toml::de::{DeTable, DeValue};

use crate::erreur::Erreur;

/// Un fichier de réglages, avec de quoi montrer la bonne ligne en cas d'erreur.
#[derive(Debug, Clone, Default)]
pub struct FichierReglages {
    /// Le nom à montrer à l'utilisateur.
    pub nom: String,
    /// Son contenu.
    pub table: Table,
    /// La ligne de chaque réglage, par chemin : `["notes", "reference"]`.
    lignes: BTreeMap<Vec<String>, u32>,
    /// La ligne à donner pour un réglage dont on ne connaît pas la place.
    a_defaut: Option<u32>,
}

impl FichierReglages {
    /// Prépare la lecture d'une table écrite à l'intérieur d'un autre fichier, dont seule la
    /// ligne de départ est connue.
    pub fn a_cet_endroit(origine: Origine) -> Self {
        Self {
            nom: origine.fichier.unwrap_or_default(),
            a_defaut: origine.ligne,
            ..Self::default()
        }
    }

    /// Lit des réglages déjà en mémoire. `nom` est montré dans les messages.
    ///
    /// Échoue avec un seul défaut, `invalid-toml`, si le TOML est mal formé.
    pub fn depuis_toml(nom: &str, toml: &str) -> Result<Self, Box<Signalement>> {
        let mal_forme = |erreur: toml::de::Error| {
            let ligne = erreur.span().map_or(1, |place| ligne_de(toml, place.start));
            let defaut = Signalement::bloquant("invalid-toml").avec("detail", erreur.message());
            Box::new(defaut.dans(nom, ligne))
        };
        let table: Table = toml::from_str(toml).map_err(mal_forme)?;
        let avec_places = DeTable::parse(toml).map_err(mal_forme)?;
        let mut lignes = BTreeMap::new();
        relever_lignes(toml, avec_places.get_ref(), &mut Vec::new(), &mut lignes);
        Ok(Self {
            nom: nom.to_string(),
            table,
            lignes,
            a_defaut: None,
        })
    }

    /// Lit un fichier. Rend `None` s'il n'existe pas : aucun n'est obligatoire (CFG-6).
    pub fn lire(chemin: &Path) -> Result<Option<Self>, Erreur> {
        match fs::read_to_string(chemin) {
            Ok(toml) => Self::depuis_toml(&chemin.display().to_string(), &toml)
                .map(Some)
                .map_err(|defaut| Erreur::Configuration(vec![*defaut])),
            Err(cause) if cause.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(cause) => Err(Erreur::fichier(chemin, cause)),
        }
    }

    /// Rend l'endroit où un réglage est écrit.
    pub fn origine(&self, chemin: &[String]) -> Origine {
        Origine {
            fichier: Some(self.nom.clone()),
            ligne: self.lignes.get(chemin).copied().or(self.a_defaut),
            ..Origine::default()
        }
    }
}

/// Retient la ligne de chaque nom, à tous les niveaux.
fn relever_lignes(
    toml: &str,
    table: &DeTable<'_>,
    chemin: &mut Vec<String>,
    lignes: &mut BTreeMap<Vec<String>, u32>,
) {
    for (nom, valeur) in table {
        chemin.push(nom.get_ref().to_string());
        lignes.insert(chemin.clone(), ligne_de(toml, nom.span().start));
        if let DeValue::Table(table) = valeur.get_ref() {
            relever_lignes(toml, table, chemin, lignes);
        }
        chemin.pop();
    }
}

/// Compte les lignes jusqu'à cette position, à partir de 1.
fn ligne_de(toml: &str, position: usize) -> u32 {
    let fins = toml.bytes().take(position).filter(|octet| *octet == b'\n');
    u32::try_from(fins.count() + 1).unwrap_or(u32::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chaque_reglage_retient_sa_ligne() {
        let toml = "name = \"é\"\n\n[notes]\nreference = [\n  \"a\",\n]\nstart = []\n";
        let fichier = FichierReglages::depuis_toml("a.toml", toml).unwrap();
        let ligne = |chemin: &[&str]| {
            let chemin: Vec<String> = chemin.iter().map(|c| c.to_string()).collect();
            fichier.origine(&chemin).ligne
        };
        assert_eq!(ligne(&["name"]), Some(1));
        assert_eq!(ligne(&["notes", "reference"]), Some(4));
        assert_eq!(ligne(&["notes", "start"]), Some(7));
        assert_eq!(ligne(&["absent"]), None);
    }

    #[test]
    fn cfg_1_un_toml_mal_forme_donne_sa_ligne() {
        let defaut = FichierReglages::depuis_toml("a.toml", "a = 1\nb = \n").unwrap_err();
        assert_eq!(defaut.code, "invalid-toml");
        assert_eq!(defaut.origine.ligne, Some(2));
    }
}
