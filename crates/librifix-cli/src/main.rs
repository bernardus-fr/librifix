//! La commande `librifix` : elle appelle le core et affiche ses réponses.
//!
//! Aucune règle sur les livres ici : leur place est dans le core ou dans un module.

mod affichage;
mod apercu;
mod arguments;
mod bilan;
mod conventions;
mod doutes;
mod guide;
mod journal;
mod langue;
mod modules;
mod reponses;
mod sortie_json;

use std::env;
use std::error::Error;
use std::io::{self, ErrorKind, Write};
use std::path::PathBuf;
use std::process::ExitCode;

use librifix_contrat::signalement::Gravite;
use librifix_core::chaine::catalogue::Catalogue;
use librifix_core::ecriture::Destination;
use librifix_core::erreur::Erreur;
use librifix_core::metadonnees::Rangement;
use librifix_core::preferences::Preferences;
use librifix_core::reglages::fichiers::FichierReglages;
use librifix_core::reglages::nommes::Nommes;
use librifix_core::{Inspection, Lecture};
use serde_json::Value;

use crate::arguments::{Communes, Construire, Convention, Demande, Inspecter};
use crate::langue::Langue;
use crate::reponses::Refusee;

/// Les codes de sortie (CMD-4).
const REUSSI: u8 = 0;
const ECHEC: u8 = 1;
const MAL_ECRIT: u8 = 2;

fn main() -> ExitCode {
    match lancer() {
        Ok(code) => ExitCode::from(code),
        Err(cause) => {
            // Rien n'est prêt pour traduire : c'est un défaut de Librifix, pas du livre.
            eprintln!("librifix: {cause}");
            ExitCode::from(ECHEC)
        }
    }
}

fn lancer() -> Result<u8, Box<dyn Error>> {
    // Un argument qui n'est pas de l'Unicode est gardé au mieux : le fichier ne sera pas
    // trouvé, et le message le dira.
    let arguments: Vec<String> = env::args_os()
        .skip(1)
        .map(|argument| argument.to_string_lossy().into_owned())
        .collect();
    let (communes, demandee) = arguments::reperer(&arguments);
    journal::preparer(communes);
    let catalogue = Catalogue::new(modules::internes())?;

    let preferences = Preferences::lire();
    let preferee = preferences.as_ref().ok().and_then(|p| p.langue.as_deref());
    let nom = demandee
        .and_then(langue::reconnaitre)
        .or_else(|| preferee.and_then(langue::reconnaitre))
        .unwrap_or_else(langue::du_systeme);
    let langue = Langue::new(nom, &catalogue)?;
    let (version, systeme) = (librifix_core::version(), env::consts::OS);
    tracing::debug!(version, systeme, langue = nom, "librifix lancé");

    match arguments::analyser(&arguments, &langue) {
        Ok(Demande::Texte(texte)) => {
            repondre(texte.trim_end())?;
            Ok(REUSSI)
        }
        Ok(Demande::Inspecter(choix)) => match preferences {
            Ok(preferences) => inspection(choix, preferences, &catalogue, &langue, communes),
            Err(cause) => echouer(&cause, &langue, communes),
        },
        Ok(Demande::Construire(voulu)) => match preferences {
            Ok(preferences) => construction(voulu, preferences, &catalogue, &langue, communes),
            Err(cause) => echouer(&cause, &langue, communes),
        },
        Ok(Demande::Convention(voulue)) => match preferences {
            Ok(preferences) => conventions(voulue, &preferences, &catalogue, &langue, communes),
            Err(cause) => echouer(&cause, &langue, communes),
        },
        Err(phrase) => {
            if communes.json {
                let valeurs = [("detail", Value::from(phrase))];
                repondre(&sortie_json::erreur("wrong-usage", &valeurs, MAL_ECRIT))?;
            } else {
                eprintln!("{} {phrase}", langue.dire("error"));
            }
            Ok(MAL_ECRIT)
        }
    }
}

/// Lit la chaîne utilisée quand personne n'en donne une (CMD-13).
fn chaine_habituelle(langue: &Langue) -> Result<FichierReglages, String> {
    FichierReglages::depuis_toml("defaults.toml", include_str!("defaults.toml"))
        .map_err(|defaut| langue.signalement(&defaut))
}

fn construction(
    voulu: Construire,
    preferences: Preferences,
    catalogue: &Catalogue,
    langue: &Langue,
    communes: Communes,
) -> Result<u8, Box<dyn Error>> {
    let rangement = Rangement::de(&voulu.dossier, &preferences);
    let demande = Inspection {
        dossier: voulu.dossier.clone(),
        livre: voulu.livre.clone(),
        choix: voulu.choix,
        threads: voulu.threads,
        preferences,
        defaut: chaine_habituelle(langue)?,
    };
    let lecture = match Lecture::pour_construire(demande, catalogue) {
        Ok(lecture) => lecture,
        Err(cause) => return echouer(&cause, langue, communes),
    };
    // Dès que la commande est juste, et même si le livre est ensuite bloqué : l'utilisateur
    // n'aura pas à tout retaper (MET-3).
    let mut garde = None;
    if let Some(rangement) = rangement.filter(|_| !voulu.livre.is_empty()) {
        if let Err(cause) = rangement.enregistrer(&voulu.livre) {
            return echouer(&cause, langue, communes);
        }
        garde = Some(rangement.fichier);
    }
    let mut reponses = Vec::new();
    if !voulu.reponses.is_empty() {
        // Chaque réponse porte sur la liste obtenue avec les précédentes (CMD-21).
        match reponses::lire(&lecture, &voulu.reponses) {
            Ok(Ok(lu)) => reponses = lu.donnees,
            Ok(Err(refus)) => return refuser(&refus, langue, communes),
            Err(cause) => return echouer(&cause, langue, communes),
        }
    }
    let destination = Destination {
        choisie: voulu.sortie,
        courant: PathBuf::new(),
        remplacer: voulu.remplacer,
    };
    match lecture.construire(&reponses, &destination) {
        Ok(construit) => {
            let code = if construit.fichier.is_some() {
                REUSSI
            } else {
                ECHEC
            };
            repondre(&if communes.json {
                sortie_json::construction(&construit, garde.as_deref(), code)
            } else {
                affichage::construction(
                    &construit,
                    &voulu.dossier,
                    garde.as_deref(),
                    langue,
                    communes,
                )
            })?;
            Ok(code)
        }
        Err(cause) => echouer(&cause, langue, communes),
    }
}

fn inspection(
    choix: Inspecter,
    preferences: Preferences,
    catalogue: &Catalogue,
    langue: &Langue,
    communes: Communes,
) -> Result<u8, Box<dyn Error>> {
    let defaut = chaine_habituelle(langue)?;
    let demande = Inspection {
        dossier: choix.dossier,
        livre: choix.livre,
        choix: choix.choix,
        threads: choix.threads,
        preferences,
        defaut,
    };
    let lecture = match Lecture::ouvrir(demande, catalogue) {
        Ok(lecture) => lecture,
        Err(cause) => return echouer(&cause, langue, communes),
    };
    match reponses::lire(&lecture, &choix.reponses) {
        Ok(Err(refus)) => refuser(&refus, langue, communes),
        Ok(Ok(lu)) => {
            let resultat = &lu.resultat;
            let mut signalements = resultat.signalements.iter();
            let bloque = signalements.any(|s| s.gravite == Gravite::Bloquant);
            let code = if bloque { ECHEC } else { REUSSI };
            if let Some(voulue) = &choix.apercu {
                let apercu = match reponses::essayer(&lecture, &lu, voulue) {
                    Ok(Ok(apercu)) => apercu,
                    Ok(Err(refus)) => return refuser(&refus, langue, communes),
                    Err(cause) => return echouer(&cause, langue, communes),
                };
                repondre(&if communes.json {
                    sortie_json::apercu(&apercu, resultat, code)
                } else {
                    apercu::montrer(&apercu, resultat, langue, communes)
                })?;
                return Ok(code);
            }
            repondre(&match (choix.doutes, communes.json) {
                (true, true) => sortie_json::doutes(resultat, code),
                (true, false) => doutes::montrer(resultat, langue, communes),
                (false, true) => sortie_json::inspection(resultat, code),
                (false, false) => affichage::inspection(resultat, langue, communes),
            })?;
            Ok(code)
        }
        Err(cause) => echouer(&cause, langue, communes),
    }
}

fn conventions(
    voulue: Convention,
    preferences: &Preferences,
    catalogue: &Catalogue,
    langue: &Langue,
    communes: Communes,
) -> Result<u8, Box<dyn Error>> {
    let nommes = Nommes::ouvrir(catalogue, preferences, conventions::DOSSIER)
        .ok_or("aucun module n'utilise de convention")?;
    match conventions::repondre(voulue, &nommes, langue, communes) {
        Ok(texte) => {
            repondre(&texte)?;
            Ok(REUSSI)
        }
        Err(cause) => echouer(&cause, langue, communes),
    }
}

/// Explique pourquoi une réponse est refusée.
fn refuser(refus: &Refusee, langue: &Langue, communes: Communes) -> Result<u8, Box<dyn Error>> {
    let (code, valeurs) = refus.decrire();
    if communes.json {
        repondre(&sortie_json::erreur(code, &valeurs, MAL_ECRIT))?;
    } else {
        eprintln!(
            "{} {}",
            langue.dire("error"),
            langue.dire_avec(code, &valeurs)
        );
    }
    Ok(MAL_ECRIT)
}

/// Explique une erreur du core, et rend le code de sortie.
fn echouer(cause: &Erreur, langue: &Langue, communes: Communes) -> Result<u8, Box<dyn Error>> {
    tracing::debug!(%cause, "travail arrêté");
    if let Erreur::Configuration(defauts) = cause {
        if communes.json {
            repondre(&sortie_json::defauts(defauts, MAL_ECRIT))?;
        } else {
            eprintln!("{}", affichage::defauts(defauts, langue));
        }
        return Ok(MAL_ECRIT);
    }
    let (code, valeurs): (&str, Vec<(&str, Value)>) = match cause {
        Erreur::Fichier { chemin, cause } => {
            let chemin = Value::from(chemin.display().to_string());
            if cause.kind() == ErrorKind::NotFound {
                ("error-file-missing", vec![("path", chemin)])
            } else {
                let detail = Value::from(cause.to_string());
                ("error-file", vec![("path", chemin), ("detail", detail)])
            }
        }
        Erreur::SansSources(chemin) => {
            let chemin = Value::from(chemin.display().to_string());
            ("error-no-sources", vec![("path", chemin)])
        }
        Erreur::DejaLa(chemin) => {
            let chemin = Value::from(chemin.display().to_string());
            ("error-file-exists", vec![("path", chemin)])
        }
        Erreur::DansLesSources(chemin) => {
            let chemin = Value::from(chemin.display().to_string());
            ("error-in-sources", vec![("path", chemin)])
        }
        Erreur::Module { nom, cause } => {
            let (nom, detail) = (Value::from(nom.as_str()), Value::from(cause.to_string()));
            ("error-module", vec![("name", nom), ("detail", detail)])
        }
        Erreur::Fiche(cause) => {
            let detail = Value::from(cause.to_string());
            ("error-descriptor", vec![("detail", detail)])
        }
        Erreur::Configuration(_) => ("usage-other", Vec::new()),
    };
    if communes.json {
        repondre(&sortie_json::erreur(code, &valeurs, ECHEC))?;
    } else {
        let phrase = langue.dire_avec(code, &valeurs);
        eprintln!("{} {phrase}", langue.dire("error"));
    }
    Ok(ECHEC)
}

/// Écrit un résultat sur la sortie standard (CMD-2).
fn repondre(texte: &str) -> io::Result<()> {
    match writeln!(io::stdout().lock(), "{texte}") {
        // `librifix inspect livre | head` ferme la sortie avant la fin : ce n'est pas un échec.
        Err(cause) if cause.kind() == ErrorKind::BrokenPipe => Ok(()),
        resultat => resultat,
    }
}
