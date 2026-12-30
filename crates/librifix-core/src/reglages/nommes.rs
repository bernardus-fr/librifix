//! Les fichiers de réglages nommés, comme les conventions : les lister, les montrer, en
//! créer un, et en vérifier un sans avoir besoin d'un livre (CMD-22).
//!
//! Le core ne sait pas ce qu'est une convention. Il sait qu'un module range des réglages sous
//! un nom, dans un sous-dossier que sa fiche déclare (CFG-10).

use std::fs::{self, OpenOptions};
use std::io::{ErrorKind, Write};
use std::path::PathBuf;

use librifix_contrat::signalement::Signalement;
use toml::Value;

use super::fichiers::FichierReglages;
use super::fusion::{Couches, Valeur, descendre, inconnu, nom_permis};
use crate::chaine::catalogue::{Catalogue, Disponible};
use crate::chaine::plan::controler;
use crate::erreur::Erreur;
use crate::preferences::Preferences;

/// Les fichiers nommés d'un module : ceux qu'il fournit, et ceux de l'utilisateur.
pub struct Nommes<'a> {
    disponible: &'a Disponible,
    /// Le réglage qui choisit l'un d'eux, comme `convention`.
    reglage: &'a str,
    /// Celui qui sert si rien n'est choisi.
    defaut: &'a str,
    /// Celui qui sert à cet utilisateur, d'après ses préférences.
    habituel: String,
    /// Le dossier de configuration.
    configuration: Option<PathBuf>,
    /// Le dossier de ceux de l'utilisateur. Il n'existe pas forcément.
    dossier: Option<PathBuf>,
}

/// Un fichier nommé.
#[derive(Debug, Clone, PartialEq)]
pub struct Nomme {
    /// Son nom, sans l'extension.
    pub nom: String,
    /// Son chemin, s'il est à l'utilisateur.
    pub chemin: Option<PathBuf>,
    /// Celui qu'il reprend.
    pub base: Option<String>,
    /// Vrai si c'est celui qui sert quand rien n'est choisi.
    pub habituel: bool,
    /// Vrai s'il porte le nom d'un fichier fourni, qu'il remplace.
    pub remplace: bool,
    /// Pourquoi il est illisible, s'il l'est.
    pub defaut: Option<Signalement>,
}

/// Un réglage d'un fichier nommé, après avoir repris sa base.
#[derive(Debug, Clone, PartialEq)]
pub struct Montre {
    /// Son nom complet, comme `notes.reference`.
    pub reglage: String,
    /// Sa valeur, et l'endroit où elle est écrite.
    pub valeur: Valeur,
    /// Le nom du fichier nommé d'où elle vient.
    pub source: String,
    /// Vrai si elle s'ajoute à celle de la base au lieu de la remplacer.
    pub s_ajoute: bool,
}

impl<'a> Nommes<'a> {
    /// Trouve le module qui range ses fichiers dans ce sous-dossier, comme `conventions`.
    pub fn ouvrir(
        catalogue: &'a Catalogue,
        preferences: &Preferences,
        sous_dossier: &str,
    ) -> Option<Self> {
        let (disponible, reglage, declare) = catalogue.tous().find_map(|disponible| {
            let mut reglages = disponible.fiche.reglages.iter();
            let (nom, declare) =
                reglages.find(|(_, r)| r.dossier.as_deref() == Some(sous_dossier))?;
            Some((disponible, nom.as_str(), declare))
        })?;
        let defaut = declare.defaut.as_ref().and_then(Value::as_str)?;
        let chemin = ["options".to_string(), disponible.fiche.module.nom.clone()];
        let prefere = preferences.fichier.as_ref();
        let prefere = prefere.and_then(|f| descendre(&f.table, &chemin)?.get(reglage)?.as_str());
        let configuration = preferences.dossier.clone();
        Some(Self {
            disponible,
            reglage,
            defaut,
            habituel: prefere.unwrap_or(defaut).to_string(),
            dossier: configuration.as_ref().map(|d| d.join(sous_dossier)),
            configuration,
        })
    }

    /// Rend le nom du module et du réglage qui choisit un fichier, comme `reader.convention`.
    pub fn reglage(&self) -> String {
        format!("{}.{}", self.disponible.fiche.module.nom, self.reglage)
    }

    /// Rend celui qui sert si rien n'est choisi, préférences mises à part.
    pub fn defaut(&self) -> &str {
        self.defaut
    }

    /// Rend le dossier de ceux de l'utilisateur.
    pub fn dossier(&self) -> Option<&PathBuf> {
        self.dossier.as_ref()
    }

    /// Rend tous les fichiers, par nom : ceux du module, puis ceux de l'utilisateur.
    ///
    /// Échoue si son dossier est illisible. Un fichier mal écrit est dans la liste, avec son
    /// défaut.
    pub fn lister(&self) -> Result<Vec<Nomme>, Erreur> {
        let mut fournis: Vec<Nomme> = self
            .fournis()
            .map(|(nom, toml)| {
                self.decrire(nom, None, FichierReglages::depuis_toml(&fichier(nom), toml))
            })
            .collect();
        fournis.sort_by(|a, b| a.nom.cmp(&b.nom));

        let mut personnels = Vec::new();
        for (nom, chemin) in self.personnels()? {
            let toml = fs::read_to_string(&chemin).map_err(|c| Erreur::fichier(&chemin, c))?;
            let lu = FichierReglages::depuis_toml(&chemin.display().to_string(), &toml);
            personnels.push(self.decrire(&nom, Some(chemin), lu));
        }
        personnels.sort_by(|a, b| a.nom.cmp(&b.nom));
        fournis.extend(personnels);
        Ok(fournis)
    }

    fn decrire(
        &self,
        nom: &str,
        chemin: Option<PathBuf>,
        lu: Result<FichierReglages, Box<Signalement>>,
    ) -> Nomme {
        let (base, defaut) = match lu {
            Ok(fichier) => {
                let base = fichier.table.get("base").and_then(Value::as_str);
                (base.map(str::to_string), None)
            }
            Err(defaut) => (None, Some(*defaut)),
        };
        Nomme {
            nom: nom.to_string(),
            habituel: nom == self.habituel,
            remplace: chemin.is_some() && self.fournis().any(|(fourni, _)| fourni == nom),
            chemin,
            base,
            defaut,
        }
    }

    /// Rend tous les réglages d'un fichier, ceux de sa base compris : les siens d'abord, puis
    /// ceux de sa base, puis ceux de la base de celle-ci.
    ///
    /// Échoue s'il n'existe pas ou s'il est mal écrit.
    pub fn montrer(&self, nom: &str) -> Result<Vec<Montre>, Erreur> {
        let declares = &self.disponible.fiche.reglages;
        let reglages = self.controler(nom)?;
        let montrer = |(reglage, valeur): (String, Valeur)| {
            let ecrit = valeur.origine.fichier.as_deref()?;
            // Ce que le module fixe lui-même n'est dans aucun fichier nommé.
            if ecrit.starts_with("--") || ecrit.ends_with("/module.toml") {
                return None;
            }
            let source = PathBuf::from(ecrit);
            let source = source.file_stem()?.to_string_lossy().into_owned();
            let s_ajoute = declares.get(&reglage).is_some_and(|r| r.s_ajoute);
            Some(Montre {
                reglage,
                valeur,
                source,
                s_ajoute,
            })
        };
        let mut montres: Vec<Montre> = reglages.into_iter().filter_map(montrer).collect();
        let suite = self.remonter(nom)?;
        // Le tri garde l'ordre des noms dans un même fichier. Celui par défaut est toujours tout
        // en dessous, même sans être repris : il vient à la fin.
        let rang = |m: &Montre| suite.iter().position(|nom| *nom == m.source);
        montres.sort_by_key(|m| rang(m).unwrap_or(usize::MAX));
        Ok(montres)
    }

    /// Rend un fichier et tous ceux qu'il reprend, du plus proche au plus lointain.
    fn remonter(&self, nom: &str) -> Result<Vec<String>, Erreur> {
        let liste = self.lister()?;
        let mut suite = vec![nom.to_string()];
        while let Some(dernier) = suite.last() {
            // Celui de l'utilisateur est à la fin de la liste, et passe avant le fourni.
            let nomme = liste.iter().rfind(|nomme| nomme.nom == *dernier);
            match nomme.and_then(|nomme| nomme.base.clone()) {
                Some(base) if !suite.contains(&base) => suite.push(base),
                _ => break,
            }
        }
        Ok(suite)
    }

    /// Vérifie qu'un fichier est bien écrit et qu'il a un sens pour son module. Rend ce qui
    /// est à vérifier sans l'empêcher de servir.
    ///
    /// Échoue avec tous ses défauts.
    pub fn verifier(&self, nom: &str) -> Result<Vec<Signalement>, Erreur> {
        self.controler(nom)?;
        let liste = self.lister()?;
        let mut memes = liste.iter().filter(|nomme| nomme.nom == nom);
        let remplace = memes.find(|nomme| nomme.remplace);
        let signaler = |nomme: &Nomme| {
            let signalement = Signalement::a_verifier("settings-file-replaces");
            let chemin = nomme.chemin.as_ref()?.display().to_string();
            Some(signalement.avec("name", nom).dans_fichier(&chemin))
        };
        Ok(remplace.and_then(signaler).into_iter().collect())
    }

    /// Crée un fichier de l'utilisateur, et rend son chemin. `contenu` reçoit la base.
    ///
    /// Échoue si le nom est mal écrit ou déjà pris, ou si la base est inutilisable. N'écrase
    /// jamais un fichier.
    pub fn creer(
        &self,
        nom: &str,
        base: &str,
        contenu: impl Fn(&str) -> String,
    ) -> Result<PathBuf, Erreur> {
        let refus = |defaut: Signalement| Erreur::Configuration(vec![defaut]);
        if nom.is_empty() || !nom_permis(nom) {
            let defaut = Signalement::bloquant("wrong-settings-name");
            return Err(refus(defaut.avec("name", nom)));
        }
        // Windows et macOS ne distinguent pas `Notes.toml` de `notes.toml`.
        let meme = |autre: &str| autre.to_lowercase() == nom.to_lowercase();
        let liste = self.lister()?;
        if let Some(pris) = liste.iter().find(|nomme| meme(&nomme.nom)) {
            let defaut = Signalement::bloquant(if pris.chemin.is_some() {
                "settings-name-taken"
            } else {
                "settings-name-provided"
            });
            return Err(refus(defaut.avec("name", pris.nom.as_str())));
        }
        self.controler(base)?;
        let Some(dossier) = &self.dossier else {
            return Err(refus(Signalement::bloquant("no-settings-folder")));
        };
        fs::create_dir_all(dossier).map_err(|cause| Erreur::fichier(dossier, cause))?;
        let chemin = dossier.join(fichier(nom));
        // `create_new` refuse un fichier apparu entre-temps : rien n'est jamais écrasé.
        let mut ouvert = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&chemin)
            .map_err(|cause| Erreur::fichier(&chemin, cause))?;
        ouvert
            .write_all(contenu(base).as_bytes())
            .map_err(|cause| Erreur::fichier(&chemin, cause))?;
        tracing::info!(chemin = %chemin.display(), base, "fichier de réglages créé");
        Ok(chemin)
    }

    /// Assemble un fichier et sa base, sans les préférences, et le fait juger par le module.
    fn controler(&self, nom: &str) -> Result<Vec<(String, Valeur)>, Erreur> {
        let liste = self.lister()?;
        if !liste.iter().any(|nomme| nomme.nom == nom) {
            let connus = liste.iter().map(|nomme| nomme.nom.as_str());
            let defaut = inconnu("unknown-settings-file", nom, connus);
            return Err(Erreur::Configuration(vec![defaut]));
        }
        let couches = Couches {
            commande: vec![format!("{}={nom}", self.reglage())],
            dossiers: self.configuration.iter().cloned().collect(),
            ..Couches::default()
        };
        let controle = controler(&couches, self.disponible, None);
        let (reglages, _) = controle.map_err(Erreur::Configuration)?;
        Ok(reglages.valeurs.into_iter().collect())
    }

    fn fournis(&self) -> impl Iterator<Item = (&str, &str)> {
        self.disponible.module.reglages_fournis().iter().copied()
    }

    /// Rend les fichiers de l'utilisateur. Un dossier absent n'est pas une erreur (CFG-6).
    fn personnels(&self) -> Result<Vec<(String, PathBuf)>, Erreur> {
        let Some(dossier) = &self.dossier else {
            return Ok(Vec::new());
        };
        let entrees = match fs::read_dir(dossier) {
            Ok(entrees) => entrees,
            Err(cause) if cause.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
            Err(cause) => return Err(Erreur::fichier(dossier, cause)),
        };
        let mut trouves = Vec::new();
        for entree in entrees {
            let chemin = entree
                .map_err(|cause| Erreur::fichier(dossier, cause))?
                .path();
            let est_toml = chemin.extension().is_some_and(|e| e == "toml");
            let nom = chemin.file_stem().and_then(|nom| nom.to_str());
            if let Some(nom) = nom.filter(|nom| est_toml && nom_permis(nom)) {
                trouves.push((nom.to_string(), chemin));
            }
        }
        Ok(trouves)
    }
}

fn fichier(nom: &str) -> String {
    format!("{nom}.toml")
}
