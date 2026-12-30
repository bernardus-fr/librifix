//! Les modules disponibles.
//!
//! Le core n'en nomme aucun : c'est la commande qui apporte la liste.

use librifix_contrat::fiche::Fiche;
use librifix_contrat::module::Module;
use librifix_contrat::signalement::Phrases;

use crate::erreur::Erreur;

/// Un module et sa fiche, déjà lue.
pub struct Disponible {
    /// Sa fiche.
    pub fiche: Fiche,
    /// Le module.
    pub module: Box<dyn Module>,
}

/// Tous les modules disponibles.
pub struct Catalogue {
    modules: Vec<Disponible>,
}

impl Catalogue {
    /// Lit la fiche de chaque module.
    ///
    /// Échoue si une fiche est inutilisable.
    pub fn new(modules: Vec<Box<dyn Module>>) -> Result<Self, Erreur> {
        let mut disponibles = Vec::new();
        for module in modules {
            let fiche = Fiche::depuis_toml(module.fiche()).map_err(Erreur::Fiche)?;
            disponibles.push(Disponible { fiche, module });
        }
        Ok(Self {
            modules: disponibles,
        })
    }

    /// Trouve un module par son nom.
    pub fn trouver(&self, nom: &str) -> Option<&Disponible> {
        self.modules.iter().find(|m| m.fiche.module.nom == nom)
    }

    /// Rend tous les modules.
    pub fn tous(&self) -> impl Iterator<Item = &Disponible> {
        self.modules.iter()
    }

    /// Rend les noms de tous les modules.
    pub fn noms(&self) -> impl Iterator<Item = &str> {
        self.modules.iter().map(|m| m.fiche.module.nom.as_str())
    }

    /// Rend les phrases de tous les modules dans cette langue, complétées par l'anglais.
    ///
    /// Échoue si un module fournit des phrases mal écrites.
    pub fn phrases(&self, langue: &str) -> Result<Phrases, toml::de::Error> {
        let mut phrases = Phrases::default();
        for voulue in [langue, "en"] {
            for disponible in &self.modules {
                let fournies = disponible.module.phrases();
                if let Some((_, toml)) = fournies.iter().find(|(connue, _)| *connue == voulue) {
                    phrases.completer(Phrases::depuis_toml(toml)?);
                }
            }
        }
        Ok(phrases)
    }
}
