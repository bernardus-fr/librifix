//! La réponse pour les humains.

use std::path::Path;

use librifix_contrat::livre::{Livre, Partie, texte_seul};
use librifix_contrat::signalement::{Gravite, Signalement};
use librifix_core::Construit;
use librifix_core::chaine::execution::Resultat;

use crate::arguments::Communes;
use crate::bilan::Bilan;
use crate::langue::Langue;

/// Au-delà, les signalements de même code sont regroupés (SIG-5).
pub const EXEMPLES: usize = 3;
/// La largeur donnée au titre d'une partie.
const TITRE: usize = 50;

/// Compose le résultat de `inspect`.
pub fn inspection(resultat: &Resultat, langue: &Langue, communes: Communes) -> String {
    let mut sections = Vec::new();
    if !communes.quiet {
        sections.push(match &resultat.livre {
            Some(livre) => montrer_livre(livre, langue),
            None => langue.dire("no-book"),
        });
    }
    sections.extend(montrer_suite(resultat, langue, communes, None));
    sections.join("\n\n")
}

/// Compose le résultat de `build` pour ce dossier. `garde` est le fichier où ce que la commande dit du livre a
/// été enregistré.
pub fn construction(
    construit: &Construit,
    dossier: &Path,
    garde: Option<&Path>,
    langue: &Langue,
    communes: Communes,
) -> String {
    let resultat = &construit.resultat;
    let mut debut = Vec::new();
    if let Some(fichier) = &construit.fichier {
        let chemin = fichier.display().to_string();
        let mut valeurs = vec![("path", chemin.into())];
        // Un livre non vérifié n'est jamais annoncé autrement, même avec --quiet.
        let code = if construit.absents.is_empty() {
            "book-created"
        } else {
            valeurs.push(("modules", construit.absents.join(", ").into()));
            "book-created-unchecked"
        };
        debut.push(langue.dire_avec(code, &valeurs));
        if let Some(livre) = resultat.livre.as_ref().filter(|_| !communes.quiet) {
            debut.push(compter(livre, langue));
        }
    } else {
        debut.push(langue.dire("book-not-created"));
    }
    if let Some(garde) = garde.filter(|_| !communes.quiet) {
        let chemin = garde.display().to_string();
        debut.push(langue.dire_avec("metadata-kept", &[("path", chemin.into())]));
    }
    let mut sections = vec![debut.join("\n")];
    sections.extend(montrer_suite(resultat, langue, communes, Some(dossier)));
    sections.join("\n\n")
}

/// Rend `4 parties, 12 paragraphes, 3 notes` pour un livre entier.
fn compter(livre: &Livre, langue: &Langue) -> String {
    let mut total = Bilan::default();
    let mut nombre = 0;
    let mut a_voir: Vec<&Partie> = livre.parties.iter().collect();
    while let Some(partie) = a_voir.pop() {
        total.ajouter(Bilan::new(partie));
        nombre += 1;
        a_voir.extend(&partie.sous_parties);
    }
    let comptes = [langue.compter("part", nombre), montrer_bilan(total, langue)];
    let comptes = comptes.into_iter().filter(|compte| !compte.is_empty());
    comptes.collect::<Vec<String>>().join(", ")
}

/// Compose ce qui suit le livre : les réponses, puis ce qui bloque, est douteux ou à savoir.
/// `construit` est le dossier donné à `build`.
fn montrer_suite(
    resultat: &Resultat,
    langue: &Langue,
    communes: Communes,
    construit: Option<&Path>,
) -> Vec<String> {
    let mut sections = Vec::new();
    sections.extend(montrer_reponses(resultat, langue, communes));
    let bloquants = trier(&resultat.signalements, Gravite::Bloquant);
    if !bloquants.is_empty() {
        sections.push(montrer_groupe("to-fix", &bloquants, langue, communes));
    }
    if !communes.quiet {
        let a_verifier = trier(&resultat.signalements, Gravite::AVerifier);
        if !a_verifier.is_empty() {
            sections.push(montrer_groupe("to-check", &a_verifier, langue, communes));
        }
        let mut infos = trier(&resultat.signalements, Gravite::Info);
        infos.retain(|info| info.reponse.is_none());
        if !infos.is_empty() {
            sections.push(if montrer_tout(communes) {
                montrer_groupe("notices", &infos, langue, communes)
            } else {
                let voir = langue.dire("see-notices");
                format!("{} ({})  {voir}", langue.dire("notices"), infos.len())
            });
        }
    }
    let doutes = |s: &Signalement| s.gravite > Gravite::Info;
    if !communes.quiet && resultat.signalements.iter().any(doutes) {
        sections.push(match construit {
            None => langue.dire("see-issues"),
            // `build` n'a pas cette option : c'est `inspect` qui montre les questions.
            Some(dossier) => {
                let dossier = dossier.display().to_string();
                langue.dire_avec("see-issues-build", &[("folder", dossier.into())])
            }
        });
    }
    sections
}

/// Rappelle les réponses de l'utilisateur : ce qu'elles changent n'est jamais caché.
pub fn montrer_reponses(
    resultat: &Resultat,
    langue: &Langue,
    communes: Communes,
) -> Option<String> {
    let repondus = resultat.signalements.iter();
    let repondus = repondus.filter_map(|s| Some((s, s.reponse.as_ref()?)));
    let mut lignes: Vec<String> = repondus
        .map(|(signalement, choix)| {
            let choix = langue.choix(signalement, choix);
            format!(
                "  {}\n    → {choix}",
                montrer_signalement(signalement, langue)
            )
        })
        .collect();
    if lignes.is_empty() || communes.quiet {
        return None;
    }
    lignes.insert(0, format!("{} ({})", langue.dire("answered"), lignes.len()));
    Some(lignes.join("\n"))
}

/// Compose des défauts de configuration.
pub fn defauts(defauts: &[Signalement], langue: &Langue) -> String {
    let tous: Vec<&Signalement> = defauts.iter().collect();
    let communes = Communes {
        verbose: true,
        ..Communes::default()
    };
    montrer_groupe("to-fix", &tous, langue, communes)
}

pub fn montrer_tout(communes: Communes) -> bool {
    communes.verbose || communes.debug
}

fn trier(signalements: &[Signalement], gravite: Gravite) -> Vec<&Signalement> {
    let voulus = signalements.iter().filter(|s| s.gravite == gravite);
    voulus.collect()
}

fn montrer_livre(livre: &Livre, langue: &Langue) -> String {
    let mut lignes = Vec::new();
    let mut total = Bilan::default();
    let mut nombre = 0;
    let mut a_montrer: Vec<(usize, &Partie)> = livre.parties.iter().rev().map(|p| (0, p)).collect();
    let largeur = mesurer(&livre.parties, 0);
    while let Some((retrait, partie)) = a_montrer.pop() {
        let bilan = Bilan::new(partie);
        total.ajouter(bilan);
        nombre += 1;
        let titre = raccourcir(&texte_seul(&partie.titre));
        let contenu = montrer_bilan(bilan, langue);
        let id = format!("{}{}", " ".repeat(retrait * 2), partie.id);
        let ligne = format!("  {id:largeur$}  {titre:TITRE$}  {contenu}");
        lignes.push(ligne.trim_end().to_string());
        a_montrer.extend(partie.sous_parties.iter().rev().map(|p| (retrait + 1, p)));
    }
    let mut comptes = vec![langue.compter("part", nombre)];
    let bilan = montrer_bilan(total, langue);
    if !bilan.is_empty() {
        comptes.push(bilan);
    }
    let titre = langue.dire("book-title");
    format!("{titre} {}\n{}", comptes.join(", "), lignes.join("\n"))
}

/// Rend la largeur du plus long identifiant, retrait compris, pour aligner les titres.
fn mesurer(parties: &[Partie], retrait: usize) -> usize {
    let mesures = parties.iter().map(|partie| {
        let ici = retrait * 2 + partie.id.chars().count();
        ici.max(mesurer(&partie.sous_parties, retrait + 1))
    });
    mesures.max().unwrap_or(0)
}

/// Rend `12 paragraphes, 3 notes`, sans ce qui est à zéro.
fn montrer_bilan(bilan: Bilan, langue: &Langue) -> String {
    let comptes = [
        ("paragraph", bilan.paragraphes),
        ("heading", bilan.intertitres),
        ("image", bilan.images),
        ("note", bilan.notes),
    ];
    let comptes = comptes.into_iter().filter(|(_, nombre)| *nombre > 0);
    let comptes = comptes.map(|(chose, nombre)| langue.compter(chose, nombre));
    comptes.collect::<Vec<String>>().join(", ")
}

pub fn raccourcir(titre: &str) -> String {
    if titre.chars().count() <= TITRE {
        return titre.to_string();
    }
    let debut: String = titre.chars().take(TITRE - 1).collect();
    format!("{}…", debut.trim_end())
}

fn montrer_groupe(
    titre: &str,
    signalements: &[&Signalement],
    langue: &Langue,
    communes: Communes,
) -> String {
    let titre = langue.dire(titre);
    let mut lignes = vec![format!("{titre} ({})", signalements.len())];
    // Dans l'ordre d'arrivée des codes, pour suivre celui du livre.
    let mut codes: Vec<&str> = Vec::new();
    for signalement in signalements {
        if !codes.contains(&signalement.code.as_str()) {
            codes.push(&signalement.code);
        }
    }
    for code in codes {
        let memes: Vec<&&Signalement> = signalements.iter().filter(|s| s.code == code).collect();
        // Remplacer un seul signalement par « et 1 de plus » n'économiserait rien.
        let regrouper = !montrer_tout(communes) && memes.len() > EXEMPLES + 1;
        let montres = if regrouper { EXEMPLES } else { memes.len() };
        for signalement in &memes[..montres] {
            let mut ligne = format!("  {}", montrer_signalement(signalement, langue));
            // CMD-7 : ce qui bloque dit tout de suite quoi faire.
            if signalement.gravite == Gravite::Bloquant
                && let Some(correction) = langue.correction(signalement)
            {
                ligne = format!("{ligne}\n    → {correction}");
            }
            lignes.push(ligne);
        }
        if regrouper {
            let reste = memes.len() - EXEMPLES;
            let autres = langue.dire_avec("and-others", &[("count", reste.into())]);
            lignes.push(format!("  {autres}"));
        }
    }
    lignes.join("\n")
}

/// Rend `chapitre3.txt:41  note 12 jamais appelée`.
pub fn montrer_signalement(signalement: &Signalement, langue: &Langue) -> String {
    let phrase = langue.signalement(signalement);
    let origine = &signalement.origine;
    let place = match (&origine.fichier, origine.ligne) {
        (Some(fichier), Some(ligne)) => format!("{fichier}:{ligne}"),
        (Some(fichier), None) => fichier.clone(),
        (None, _) => signalement.reglage.clone().unwrap_or_default(),
    };
    if place.is_empty() {
        phrase
    } else {
        format!("{place}  {phrase}")
    }
}
