//! Le module `import` : il lit les fichiers de l'utilisateur et rend du texte brut.
//!
//! Il garde toutes les lignes et n'interprète rien : ni titre, ni note, ni style (BRU-2).
//! Il ne modifie jamais les sources.

// Une erreur remonte par `Result`, elle n'arrête jamais le programme (QUA-2).
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
// Seule l'interface parle à l'utilisateur.
#![deny(clippy::print_stdout, clippy::print_stderr)]

mod encodage;
mod fichiers;

use std::fs;

use librifix_contrat::livre::Objet;
use librifix_contrat::matiere::{self, ACCOMPAGNEMENT, ErreurMatiere};
use librifix_contrat::module::{Demande, ErreurModule, Module};
use librifix_contrat::signalement::{Signalement, Sujet};
use librifix_contrat::texte_brut::{Fichier, Ligne, TexteBrut};
use librifix_outils::chemins::dernier;
use librifix_outils::disque::{self, Echec};
use serde::Deserialize;
use serde_json::Value;

use crate::fichiers::Sorte;

/// Le module `import`.
pub struct Import;

/// Ses réglages. La fiche leur donne une valeur par défaut.
#[derive(Deserialize)]
struct Options {
    ignore: Vec<String>,
}

impl Module for Import {
    fn fiche(&self) -> &str {
        include_str!("../module.toml")
    }

    fn phrases(&self) -> &[(&str, &str)] {
        &[
            ("en", include_str!("../lang/en.toml")),
            ("fr", include_str!("../lang/fr.toml")),
        ]
    }

    fn travailler(&self, demande: &Demande) -> Result<Vec<Signalement>, ErreurModule> {
        let options = lire_options(demande.options)?;
        let ancien = encodage::ancien_encodage(demande.livre.langue.as_deref());
        let mut textes = Vec::new();
        let mut signalements = Vec::new();
        let mut a_ignorer: Vec<(String, bool)> =
            options.ignore.into_iter().map(|n| (n, false)).collect();

        for trouve in disque::lister(demande.entree).map_err(en_erreur)? {
            let sorte = Sorte::de(&trouve);
            let chemin = trouve.chemin.as_str();
            if ignorer(chemin, &mut a_ignorer) {
                tracing::debug!(fichier = chemin, "fichier ignoré, comme demandé");
                signalements.push(Signalement::info("ignored-file").dans_fichier(chemin));
                continue;
            }
            if sorte != Sorte::Texte {
                tracing::debug!(fichier = chemin, ?sorte, "fichier transmis ou laissé");
            }
            match sorte {
                Sorte::Texte => {
                    let octets = fs::read(&trouve.reel)
                        .map_err(|cause| ErreurMatiere::fichier(&trouve.reel, cause))?;
                    match encodage::decoder(&octets, ancien) {
                        Some(lu) => {
                            let encodage = lu.devine.unwrap_or("unicode");
                            tracing::debug!(fichier = chemin, encodage, "fichier lu");
                            if let Some(nom) = lu.devine {
                                let signalement = Signalement::a_verifier("guessed-encoding")
                                    .sur_le_sujet(Sujet::Texte, &["reading-is-right"])
                                    .avec("encoding", nom);
                                signalements.push(signalement.dans_fichier(chemin));
                            }
                            if lu.repares > 0 {
                                let signalement = Signalement::info("repaired-characters")
                                    .avec("count", lu.repares);
                                signalements.push(signalement.dans_fichier(chemin));
                            }
                            textes.push(Fichier::new(chemin, decouper(&lu.texte)));
                        }
                        None => {
                            let signalement = Signalement::bloquant("unreadable-file")
                                .sur_le_sujet(Sujet::Manque, &["leave-out"])
                                .avec("encoding", ancien.name());
                            let signalement = signalement.dans_fichier(chemin);
                            // Réglé d'avance : l'utilisateur fait le livre sans ce fichier.
                            if !demande.reponses.iter().any(|r| r.est_le_meme(&signalement)) {
                                signalements.push(signalement);
                            }
                        }
                    }
                }
                Sorte::Accompagnement => {
                    let copie = demande.sortie.join(ACCOMPAGNEMENT).join(chemin);
                    disque::copier(&trouve.reel, &copie).map_err(en_erreur)?;
                }
                Sorte::DossierLie => signalements.push(
                    Signalement::a_verifier("linked-folder")
                        .sur_le_sujet(Sujet::Manque, &["continue-without"])
                        .dans_fichier(chemin),
                ),
                Sorte::DossierCache => {
                    signalements.push(Signalement::info("hidden-folder").dans_fichier(chemin))
                }
                Sorte::Autre => {
                    signalements.push(Signalement::info("unknown-file").dans_fichier(chemin))
                }
            }
        }
        for (nom, servi) in a_ignorer {
            if !servi {
                let signalement = Signalement::a_verifier("ignored-file-missing")
                    .sur_le_sujet(Sujet::Manque, &["continue-without"]);
                signalements.push(signalement.avec("name", nom).sur_reglage("ignore"));
            }
        }
        let lignes: usize = textes.iter().map(|texte| texte.lignes.len()).sum();
        tracing::info!(fichiers = textes.len(), lignes, "textes lus");
        matiere::ecrire_texte(demande.sortie, &TexteBrut::new(textes))?;
        Ok(signalements)
    }
}

fn en_erreur(echec: Echec) -> ErreurMatiere {
    ErreurMatiere::fichier(&echec.chemin, echec.cause)
}

fn lire_options(options: &Objet) -> Result<Options, ErreurModule> {
    serde_json::from_value(Value::Object(options.clone()))
        .map_err(|cause| ErreurModule::Autre(format!("réglages : {cause}")))
}

/// Dit si un fichier est à ignorer, et retient que ce nom a servi.
fn ignorer(chemin: &str, a_ignorer: &mut [(String, bool)]) -> bool {
    let nom = dernier(chemin);
    let mut trouve = false;
    for (demande, servi) in a_ignorer {
        if demande == chemin || demande == nom {
            *servi = true;
            trouve = true;
        }
    }
    trouve
}

/// Coupe un texte en lignes, avec les fins de ligne Linux, Windows et ancien Mac (TXT-3).
fn decouper(texte: &str) -> Vec<Ligne> {
    let texte = texte.replace("\r\n", "\n").replace('\r', "\n");
    // Une fin de ligne termine la dernière ligne, elle n'en commence pas une nouvelle.
    let texte = texte.strip_suffix('\n').unwrap_or(&texte);
    if texte.is_empty() {
        return Vec::new();
    }
    (1..)
        .zip(texte.split('\n'))
        .map(|(numero, ligne)| Ligne::new(numero, ligne))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn txt_3_les_trois_fins_de_ligne_donnent_les_memes_lignes() {
        let attendu = vec![Ligne::new(1, "a"), Ligne::new(2, ""), Ligne::new(3, " b")];
        for texte in [
            "a\n\n b\n",
            "a\r\n\r\n b\r\n",
            "a\r\r b\r",
            "a\n\n b",
            "a\r\n\n b",
        ] {
            assert_eq!(decouper(texte), attendu, "{texte:?}");
        }
        assert_eq!(decouper(""), []);
    }
}
