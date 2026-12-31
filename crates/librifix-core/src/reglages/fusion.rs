//! Empiler les réglages d'un module, par priorité croissante (CFG-2) : le programme, les
//! préférences, la convention, le projet, la commande.
//!
//! Chaque couche cache la précédente, valeur par valeur. Une liste cache toute la liste
//! précédente, sauf si la fiche demande de les ajouter (CFG-4). Chaque valeur retient d'où
//! elle vient.

use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

use librifix_contrat::fiche::{Fiche, Reglage, TypeReglage};
use librifix_contrat::livre::{Objet, Origine};
use librifix_contrat::signalement::Signalement;
use librifix_outils::proche::nom_proche;
use toml::{Table, Value};

use super::fichiers::FichierReglages;

/// Les noms réservés dans un fichier de réglages nommé, comme une convention.
const RESERVES: [&str; 3] = ["name", "version", "base"];

/// Une valeur et l'endroit où elle est écrite.
#[derive(Debug, Clone, PartialEq)]
pub struct Valeur {
    /// La valeur.
    pub valeur: Value,
    /// Le fichier et la ligne.
    pub origine: Origine,
}

/// Les réglages d'un module, une fois toutes les couches empilées.
#[derive(Debug, Clone, Default)]
pub struct Reglages {
    /// Les valeurs, par nom complet comme `notes.reference`.
    pub valeurs: BTreeMap<String, Valeur>,
}

/// D'où viennent les réglages.
#[derive(Debug, Default)]
pub struct Couches {
    /// Les préférences de l'utilisateur, `config.toml`.
    pub preferences: Option<FichierReglages>,
    /// Le fichier du projet, `librifix.toml`.
    pub projet: Option<FichierReglages>,
    /// Les choix de la commande : `reader.notes.placement=end` (CFG-11).
    pub commande: Vec<String>,
    /// Où chercher les fichiers nommés, comme `conventions/braces.toml` : le projet d'abord.
    pub dossiers: Vec<PathBuf>,
}

/// Ce qu'il faut savoir d'un module pour assembler ses réglages.
pub struct PourModule<'a> {
    /// Sa fiche.
    pub fiche: &'a Fiche,
    /// Les fichiers de réglages fournis avec lui.
    pub fournis: &'a [(&'a str, &'a str)],
    /// Les réglages écrits avec l'étape : `{ module = "...", options = { ... } }`.
    pub etape: Option<&'a Table>,
}

/// Assemble les réglages d'un module (CFG-9).
///
/// Échoue avec tous les défauts trouvés : nom inconnu, mauvaise forme, fichier absent.
pub fn assembler(couches: &Couches, module: &PourModule) -> Result<Reglages, Vec<Signalement>> {
    let nom = module.fiche.module.nom.as_str();
    let mut defauts = Vec::new();

    let mut programme = Reglages::default();
    for (reglage, declare) in &module.fiche.reglages {
        if let Some(valeur) = &declare.defaut {
            let origine = Origine {
                fichier: Some(format!("{nom}/module.toml")),
                ..Origine::default()
            };
            let valeur = Valeur {
                valeur: valeur.clone(),
                origine,
            };
            programme.valeurs.insert(reglage.clone(), valeur);
        }
    }
    let section = |fichier: &Option<FichierReglages>, defauts: &mut Vec<Signalement>| {
        fichier.as_ref().map_or_else(Reglages::default, |fichier| {
            let chemin = ["options".to_string(), nom.to_string()];
            let table = descendre(&fichier.table, &chemin);
            table.map_or_else(Reglages::default, |table| {
                lire_table(table, fichier, &chemin, module.fiche, defauts)
            })
        })
    };
    let preferences = section(&couches.preferences, &mut defauts);
    let projet = section(&couches.projet, &mut defauts);
    let mut etape = Reglages::default();
    if let (Some(ecrite), Some(fichier)) = (module.etape, &couches.projet) {
        // La ligne exacte n'est pas connue dans une liste : celle de la chaîne la remplace.
        let steps = ["pipeline".to_string(), "steps".to_string()];
        let places = FichierReglages::a_cet_endroit(fichier.origine(&steps));
        etape = lire_table(ecrite, &places, &[], module.fiche, &mut defauts);
    }
    let commande = lire_commande(&couches.commande, module.fiche, &mut defauts);

    // Les fichiers nommés se choisissent avec tous les autres niveaux, y compris la commande.
    let mut nommes = Vec::new();
    for (reglage, declare) in &module.fiche.reglages {
        let Some(dossier) = &declare.dossier else {
            continue;
        };
        let defaut = declare.defaut.as_ref().and_then(Value::as_str);
        let recherche = Recherche {
            couches,
            module,
            dossier,
            defaut,
        };
        if let Some(defaut) = defaut {
            // Il reste au niveau du programme, sinon il masquerait les préférences (CFG-2).
            let origine = Origine::default();
            for couche in recherche.charger(defaut, &origine, &mut defauts) {
                programme.recouvrir(couche, module.fiche);
            }
        }
        let choisi = [&commande, &etape, &projet, &preferences]
            .into_iter()
            .find_map(|couche| couche.valeurs.get(reglage));
        if let Some(choisi) = choisi
            && let Some(choix) = choisi.valeur.as_str()
            && Some(choix) != defaut
        {
            nommes.extend(recherche.charger(choix, &choisi.origine, &mut defauts));
        }
    }

    let mut reglages = programme;
    let couches = [preferences].into_iter().chain(nommes);
    for couche in couches.chain([projet, etape, commande]) {
        reglages.recouvrir(couche, module.fiche);
    }
    if defauts.is_empty() {
        Ok(reglages)
    } else {
        Err(defauts)
    }
}

impl Reglages {
    /// Pose une couche au-dessus de celle-ci.
    fn recouvrir(&mut self, couche: Self, fiche: &Fiche) {
        for (nom, mut valeur) in couche.valeurs {
            let s_ajoute = fiche.reglages.get(&nom).is_some_and(|r| r.s_ajoute);
            if s_ajoute
                && let Value::Array(nouvelles) = &mut valeur.valeur
                // Une liste vide coupe la rubrique (CNV-3) : rien n'y est repris.
                && !nouvelles.is_empty()
                && let Some(Value::Array(anciennes)) = self.valeurs.get(&nom).map(|v| &v.valeur)
            {
                // Les nouvelles passent devant : la première qui convient gagne.
                for ancienne in anciennes {
                    if !nouvelles.contains(ancienne) {
                        nouvelles.push(ancienne.clone());
                    }
                }
            }
            self.valeurs.insert(nom, valeur);
        }
    }

    /// Rend les réglages sous la forme donnée au module : `notes.reference` est rangé dans
    /// une rubrique `notes`.
    ///
    /// Échoue si une valeur n'existe pas en JSON, ce que la fiche ne permet pas.
    pub fn en_objet(&self) -> Result<Objet, serde_json::Error> {
        let mut objet = Objet::new();
        for (nom, valeur) in &self.valeurs {
            let json = serde_json::to_value(&valeur.valeur)?;
            match nom.split_once('.') {
                None => {
                    objet.insert(nom.clone(), json);
                }
                Some((rubrique, nom)) => {
                    let rubrique = objet.entry(rubrique).or_insert_with(|| Objet::new().into());
                    if let Some(rubrique) = rubrique.as_object_mut() {
                        rubrique.insert(nom.to_string(), json);
                    }
                }
            }
        }
        Ok(objet)
    }
}

/// La recherche d'un fichier de réglages nommé, comme une convention (CFG-10).
struct Recherche<'a> {
    couches: &'a Couches,
    module: &'a PourModule<'a>,
    dossier: &'a str,
    defaut: Option<&'a str>,
}

impl Recherche<'_> {
    /// Charge un fichier et ceux qu'il reprend avec `base`, du plus lointain au plus proche. `origine` est l'endroit où ce nom est écrit.
    fn charger(
        &self,
        nom: &str,
        origine: &Origine,
        defauts: &mut Vec<Signalement>,
    ) -> Vec<Reglages> {
        let est_defaut = Some(nom) == self.defaut;
        let mut pile = Vec::new();
        let mut vus: Vec<String> = Vec::new();
        let mut suivant = Some((nom.to_string(), origine.clone()));
        while let Some((nom, origine)) = suivant.take() {
            if vus.contains(&nom) {
                let boucle = vus.join(" → ");
                let mut defaut = Signalement::bloquant("settings-loop")
                    .avec("loop", format!("{boucle} → {nom}"));
                defaut.origine = origine;
                defauts.push(defaut);
                break;
            }
            let fichier = match self.trouver(&nom) {
                Ok(Some(fichier)) => fichier,
                Ok(None) => {
                    let mut defaut =
                        Signalement::bloquant("missing-settings-file").avec("name", nom);
                    defaut.origine = origine;
                    defauts.push(defaut);
                    break;
                }
                Err(defaut) => {
                    defauts.push(*defaut);
                    break;
                }
            };
            let mut table = fichier.table.clone();
            table.retain(|cle, _| !RESERVES.contains(&cle));
            pile.push(lire_table(
                &table,
                &fichier,
                &[],
                self.module.fiche,
                defauts,
            ));
            match fichier.table.get("base") {
                // Celui par défaut est déjà tout en dessous : inutile de le reprendre.
                Some(Value::String(base)) if est_defaut || Some(base.as_str()) != self.defaut => {
                    let origine = fichier.origine(&["base".to_string()]);
                    suivant = Some((base.clone(), origine));
                }
                Some(Value::String(_)) | None => {}
                Some(_) => {
                    let mut defaut = mauvais_type("base", TypeReglage::Text.nom());
                    defaut.origine = fichier.origine(&["base".to_string()]);
                    defauts.push(defaut);
                }
            }
            vus.push(nom);
        }
        pile.reverse();
        pile
    }

    /// Cherche dans les dossiers, puis parmi les fichiers fournis avec le module.
    fn trouver(&self, nom: &str) -> Result<Option<FichierReglages>, Box<Signalement>> {
        if !nom_permis(nom) {
            return Ok(None);
        }
        let fichier = format!("{nom}.toml");
        for dossier in &self.couches.dossiers {
            let chemin = dossier.join(self.dossier).join(&fichier);
            if chemin.is_file() {
                let affiche = chemin.display().to_string();
                let toml = fs::read_to_string(&chemin).map_err(|cause| {
                    let defaut = Signalement::bloquant("unreadable-settings-file");
                    let defaut = defaut.avec("detail", cause.to_string());
                    Box::new(defaut.dans_fichier(&affiche))
                })?;
                return FichierReglages::depuis_toml(&affiche, &toml).map(Some);
            }
        }
        let fourni = self.module.fournis.iter().find(|(connu, _)| *connu == nom);
        fourni
            .map(|(_, toml)| FichierReglages::depuis_toml(&fichier, toml))
            .transpose()
    }
}

/// Dit si un fichier de réglages peut porter ce nom. Ce n'est pas un chemin : `../ailleurs` ne
/// doit pas sortir du dossier.
pub(crate) fn nom_permis(nom: &str) -> bool {
    let permis = |c: char| c.is_alphanumeric() || c == '-' || c == '_';
    nom.chars().all(permis)
}

/// Lit une table de réglages en la comparant à la fiche. `chemin` est sa place dans le
/// fichier, pour retrouver les lignes.
fn lire_table(
    table: &Table,
    fichier: &FichierReglages,
    chemin: &[String],
    fiche: &Fiche,
    defauts: &mut Vec<Signalement>,
) -> Reglages {
    let mut reglages = Reglages::default();
    let mut a_lire = vec![(String::new(), chemin.to_vec(), table)];
    while let Some((avant, chemin, table)) = a_lire.pop() {
        for (cle, valeur) in table {
            let nom = format!("{avant}{cle}");
            let mut chemin = chemin.clone();
            chemin.push(cle.clone());
            let origine = fichier.origine(&chemin);
            let rubrique = format!("{nom}.");
            let defaut = if let Some(declare) = fiche.reglages.get(&nom) {
                if declare.accepte(valeur) {
                    let valeur = valeur.clone();
                    reglages.valeurs.insert(nom, Valeur { valeur, origine });
                    continue;
                }
                mauvaise_valeur(&nom, declare)
            } else if fiche.reglages.keys().any(|r| r.starts_with(&rubrique)) {
                match valeur {
                    Value::Table(dedans) => {
                        a_lire.push((rubrique, chemin, dedans));
                        continue;
                    }
                    _ => mauvais_type(&nom, TypeReglage::Table.nom()),
                }
            } else {
                inconnu(
                    "unknown-setting",
                    &nom,
                    noms_proposables(fiche, valeur.is_table()),
                )
            };
            defauts.push(Signalement { origine, ..defaut });
        }
    }
    reglages
}

/// Rend les noms à proposer pour une faute de frappe : des rubriques ou des réglages.
fn noms_proposables(fiche: &Fiche, rubriques: bool) -> Vec<&str> {
    let noms = fiche.reglages.keys().map(String::as_str);
    if rubriques {
        noms.filter_map(|nom| nom.split_once('.'))
            .map(|(rubrique, _)| rubrique)
            .collect()
    } else {
        noms.collect()
    }
}

/// Lit les choix de la commande qui concernent ce module.
fn lire_commande(choix: &[String], fiche: &Fiche, defauts: &mut Vec<Signalement>) -> Reglages {
    let mut reglages = Reglages::default();
    let origine = Origine {
        fichier: Some("--set".to_string()),
        ..Origine::default()
    };
    for choix in choix {
        let Some((module, nom, texte)) = couper_choix(choix) else {
            continue;
        };
        if module != fiche.module.nom {
            continue;
        }
        let defaut = match fiche.reglages.get(nom) {
            Some(declare) => match convertir(texte, declare) {
                Some(valeur) => {
                    let origine = origine.clone();
                    let valeur = Valeur { valeur, origine };
                    reglages.valeurs.insert(nom.to_string(), valeur);
                    continue;
                }
                None => mauvaise_valeur(nom, declare),
            },
            None => inconnu("unknown-setting", nom, noms_proposables(fiche, false)),
        };
        defauts.push(Signalement {
            origine: origine.clone(),
            ..defaut
        });
    }
    reglages
}

/// Coupe `reader.notes.placement=end` en module, réglage et valeur.
pub fn couper_choix(choix: &str) -> Option<(&str, &str, &str)> {
    let (nom, texte) = choix.split_once('=')?;
    let (module, reglage) = nom.trim().split_once('.')?;
    Some((module, reglage, texte.trim()))
}

/// Donne à un texte tapé dans la commande la forme attendue par le réglage.
fn convertir(texte: &str, declare: &Reglage) -> Option<Value> {
    // `true`, `3` et `["a"]` se lisent comme dans un fichier. Le reste est un texte, sans
    // avoir à taper des guillemets que le shell retirerait.
    let lu = toml::from_str::<Table>(&format!("v = {texte}"))
        .ok()
        .and_then(|mut table| table.remove("v"));
    lu.into_iter()
        .chain([Value::String(texte.to_string())])
        .find(|valeur| declare.accepte(valeur))
}

pub(crate) fn descendre<'a>(table: &'a Table, chemin: &[String]) -> Option<&'a Table> {
    chemin
        .iter()
        .try_fold(table, |table, nom| table.get(nom)?.as_table())
}

/// Un défaut pour un nom inconnu, avec le plus proche s'il y en a un.
pub(crate) fn inconnu<'a>(
    code: &str,
    nom: &str,
    connus: impl IntoIterator<Item = &'a str>,
) -> Signalement {
    match nom_proche(nom, connus) {
        Some(proche) => Signalement::bloquant(&format!("{code}-suggestion"))
            .avec("suggestion", proche)
            .avec("name", nom),
        None => Signalement::bloquant(code).avec("name", nom),
    }
}

fn mauvaise_valeur(nom: &str, declare: &Reglage) -> Signalement {
    if declare.valeurs.is_empty() {
        let formes: Vec<&str> = declare.types.iter().map(|forme| forme.nom()).collect();
        mauvais_type(nom, &formes.join(", "))
    } else {
        Signalement::bloquant("wrong-choice")
            .avec("name", nom)
            .avec("expected", declare.valeurs.join(", "))
    }
}

pub(crate) fn mauvais_type(nom: &str, attendu: &str) -> Signalement {
    Signalement::bloquant("wrong-type")
        .avec("name", nom)
        .avec("expected", attendu)
}
