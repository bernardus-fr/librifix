//! Préparer la chaîne et la vérifier avant tout travail.
//!
//! Tous les défauts trouvés sont donnés ensemble, pour les corriger en une fois.

use std::path::Path;

use librifix_contrat::livre::Objet;
use librifix_contrat::matiere::Matiere;
use librifix_contrat::signalement::{Gravite, Signalement};
use toml::{Table, Value};

use super::catalogue::{Catalogue, Disponible};
use crate::reglages::fichiers::FichierReglages;
use crate::reglages::fusion::{
    Couches, PourModule, Reglages, assembler, couper_choix, inconnu, mauvais_type,
};

/// Une étape prête à être lancée.
pub struct Etape<'a> {
    /// Le module.
    pub disponible: &'a Disponible,
    /// Ses réglages, contrôlés.
    pub options: Objet,
}

/// Une étape telle qu'elle est écrite : un nom, ou un nom et des réglages.
struct Ecrite {
    module: String,
    options: Option<Table>,
}

/// La chaîne, prête à être déroulée.
pub struct Chaine<'a> {
    /// Ses étapes, dans l'ordre.
    pub etapes: Vec<Etape<'a>>,
    /// Les modules placés après le livre fini, et absents. Le livre se fait sans eux, mais il
    /// n'est pas vérifié (MOD-3).
    pub absents: Vec<String>,
}

/// Prépare la chaîne, jusqu'au premier module qui rend `but`.
///
/// Pour un livre compris, les modules suivants ne sont pas regardés : `inspect` n'a pas besoin
/// de `epub`. Pour un livre fini, ceux qui le contrôlent sont gardés.
pub fn preparer<'a>(
    catalogue: &'a Catalogue,
    couches: &Couches,
    defaut: &FichierReglages,
    but: Matiere,
) -> Result<Chaine<'a>, Vec<Signalement>> {
    let mut defauts = Vec::new();
    for fichier in [&couches.preferences, &couches.projet]
        .into_iter()
        .flatten()
    {
        verifier_rubriques(catalogue, fichier, &mut defauts);
    }
    verifier_commande(catalogue, &couches.commande, &mut defauts);

    let fichier = [&couches.projet, &couches.preferences]
        .into_iter()
        .flatten()
        .find(|fichier| fichier.table.contains_key("pipeline"))
        .unwrap_or(defaut);
    let chemin = ["pipeline".to_string(), "steps".to_string()];
    let origine = fichier.origine(&chemin);
    let place = |defaut: Signalement| Signalement {
        origine: origine.clone(),
        ..defaut
    };
    let ecrites = match lire_etapes(&fichier.table) {
        Ok(ecrites) => ecrites,
        Err(defaut) => {
            defauts.push(place(*defaut));
            return Err(defauts);
        }
    };

    let mut etapes = Vec::new();
    let mut absents = Vec::new();
    let mut matiere = Matiere::Source;
    for ecrite in &ecrites {
        let Some(disponible) = catalogue.trouver(&ecrite.module) else {
            if matiere == Matiere::Publication {
                absents.push(ecrite.module.clone());
                continue;
            }
            defauts.push(place(inconnu(
                "unknown-module",
                &ecrite.module,
                catalogue.noms(),
            )));
            return Err(defauts);
        };
        let fiche = &disponible.fiche;
        if fiche.module.entree != matiere {
            defauts.push(place(
                Signalement::bloquant("wrong-order").avec("module", ecrite.module.as_str()),
            ));
            return Err(defauts);
        }
        match controler(couches, disponible, ecrite.options.as_ref()) {
            Err(trouves) => defauts.extend(trouves),
            Ok((reglages, options)) => {
                montrer_choix(&ecrite.module, &reglages);
                etapes.push(Etape {
                    disponible,
                    options,
                });
            }
        }
        if fiche.module.sortie != Matiere::Aucune {
            matiere = fiche.module.sortie;
        }
        if matiere == but && but != Matiere::Publication {
            break;
        }
    }
    if matiere != but && defauts.is_empty() {
        let code = match but {
            Matiere::Publication => "no-output",
            _ => "no-reader",
        };
        defauts.push(place(Signalement::bloquant(code)));
    }
    if defauts.iter().any(|d| d.gravite == Gravite::Bloquant) {
        Err(defauts)
    } else {
        Ok(Chaine { etapes, absents })
    }
}

/// Assemble les réglages d'un module et les lui fait juger. `etape` donne ceux qui sont écrits
/// avec l'étape.
///
/// Échoue avec tous les défauts trouvés.
pub(crate) fn controler(
    couches: &Couches,
    disponible: &Disponible,
    etape: Option<&Table>,
) -> Result<(Reglages, Objet), Vec<Signalement>> {
    let fiche = &disponible.fiche;
    let module = PourModule {
        fiche,
        fournis: disponible.module.reglages_fournis(),
        etape,
    };
    let reglages = assembler(couches, &module)?;
    let options = reglages.en_objet().map_err(|cause| {
        let defaut = Signalement::bloquant("wrong-type");
        let defaut = defaut.avec("name", fiche.module.nom.as_str());
        vec![defaut.avec("expected", cause.to_string())]
    })?;
    // Le module juge le sens. Le core sait où le réglage est écrit.
    let situer = |defaut: Signalement| {
        let valeur = defaut.reglage.as_ref();
        let valeur = valeur.and_then(|nom| reglages.valeurs.get(nom));
        let origine = valeur.map(|v| v.origine.clone()).unwrap_or_default();
        Signalement { origine, ..defaut }
    };
    let defauts = disponible.module.verifier(&options).into_iter();
    let defauts: Vec<Signalement> = defauts.map(situer).collect();
    if defauts.is_empty() {
        Ok((reglages, options))
    } else {
        Err(defauts)
    }
}

/// Écrit dans les logs quel fichier a fixé quel réglage, sauf pour ceux de Librifix.
fn montrer_choix(module: &str, reglages: &Reglages) {
    for (reglage, valeur) in &reglages.valeurs {
        // Les valeurs fournies avec un module n'ont pas de dossier dans leur nom.
        let fichier = valeur.origine.fichier.as_deref().unwrap_or_default();
        let fourni = !fichier.starts_with("--") && Path::new(fichier).components().count() < 2;
        if !fourni && !fichier.ends_with("module.toml") {
            let ligne = valeur.origine.ligne.unwrap_or_default();
            tracing::debug!(module, reglage, fichier, ligne, "réglage choisi");
        }
    }
}

/// Vérifie les noms du premier niveau, et ceux des modules sous `[options]`.
fn verifier_rubriques(
    catalogue: &Catalogue,
    fichier: &FichierReglages,
    defauts: &mut Vec<Signalement>,
) {
    let projet = ["book", "options", "pipeline"];
    let preferences = ["book", "language", "options", "pipeline", "threads"];
    let est_projet = fichier.nom.ends_with("librifix.toml");
    let connues: &[&str] = if est_projet { &projet } else { &preferences };
    for nom in fichier.table.keys() {
        if !connues.contains(&nom.as_str()) {
            let defaut = inconnu("unknown-setting", nom, connues.iter().copied());
            let origine = fichier.origine(std::slice::from_ref(nom));
            defauts.push(Signalement { origine, ..defaut });
        }
    }
    let modules = match fichier.table.get("options") {
        None => return,
        Some(Value::Table(modules)) => modules,
        Some(_) => {
            let origine = fichier.origine(&["options".to_string()]);
            defauts.push(Signalement {
                origine,
                ..mauvais_type("options", "table")
            });
            return;
        }
    };
    for (nom, valeur) in modules {
        let defaut = if catalogue.trouver(nom).is_none() {
            inconnu("unknown-module", nom, catalogue.noms())
        } else if !valeur.is_table() {
            mauvais_type(nom, "table")
        } else {
            continue;
        };
        let origine = fichier.origine(&["options".to_string(), nom.clone()]);
        defauts.push(Signalement { origine, ..defaut });
    }
}

/// Vérifie que chaque `--set` a la bonne forme et vise un module connu.
fn verifier_commande(catalogue: &Catalogue, choix: &[String], defauts: &mut Vec<Signalement>) {
    for choix in choix {
        let defaut = match couper_choix(choix) {
            None => Signalement::bloquant("wrong-set").avec("text", choix.as_str()),
            Some((module, _, _)) if catalogue.trouver(module).is_none() => {
                inconnu("unknown-module", module, catalogue.noms())
            }
            Some(_) => continue,
        };
        defauts.push(defaut.dans_fichier("--set"));
    }
}

/// Lit `[pipeline] steps`.
fn lire_etapes(table: &Table) -> Result<Vec<Ecrite>, Box<Signalement>> {
    let mal_ecrit = || Box::new(mauvais_type("pipeline.steps", "list"));
    let pipeline = table.get("pipeline").and_then(Value::as_table);
    let pipeline = pipeline.ok_or_else(mal_ecrit)?;
    if let Some(nom) = pipeline.keys().find(|nom| *nom != "steps") {
        return Err(Box::new(inconnu("unknown-setting", nom, ["steps"])));
    }
    let etapes = pipeline.get("steps").and_then(Value::as_array);
    etapes
        .ok_or_else(mal_ecrit)?
        .iter()
        .map(|etape| match etape {
            Value::String(module) => Ok(Ecrite {
                module: module.clone(),
                options: None,
            }),
            Value::Table(champs) => {
                // MOD-9 : un livre ne peut pas apporter de programme à lancer.
                if let Some(nom) = champs.keys().find(|n| *n != "module" && *n != "options") {
                    return Err(Box::new(inconnu(
                        "unknown-setting",
                        nom,
                        ["module", "options"],
                    )));
                }
                let module = champs.get("module").and_then(Value::as_str);
                let options = match champs.get("options") {
                    None => None,
                    Some(Value::Table(options)) => Some(options.clone()),
                    Some(_) => return Err(Box::new(mauvais_type("options", "table"))),
                };
                Ok(Ecrite {
                    module: module.ok_or_else(mal_ecrit)?.to_string(),
                    options,
                })
            }
            _ => Err(mal_ecrit()),
        })
        .collect()
}
