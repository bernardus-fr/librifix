//! `librifix convention` : lister, montrer, créer et vérifier une convention (CMD-22).

use librifix_contrat::signalement::Gravite;
use librifix_core::erreur::Erreur;
use librifix_core::reglages::nommes::{Montre, Nomme, Nommes};
use serde_json::{Value, json};
use toml::Value as Toml;

use crate::affichage::{EXEMPLES, montrer_signalement, montrer_tout};
use crate::arguments::{Communes, Convention};
use crate::langue::Langue;

/// Le sous-dossier des conventions, tel que la fiche de `reader` le déclare.
pub const DOSSIER: &str = "conventions";

/// Fait ce qui est demandé, et compose la réponse.
///
/// Échoue si la convention n'existe pas, si elle est mal écrite ou si son nom est pris.
pub fn repondre(
    voulue: Convention,
    nommes: &Nommes,
    langue: &Langue,
    communes: Communes,
) -> Result<String, Erreur> {
    Ok(match voulue {
        Convention::Lister => {
            let liste = nommes.lister()?;
            if communes.json {
                assembler(liste.iter().map(liste_en_json))
            } else {
                montrer_liste(&liste, nommes, langue)
            }
        }
        Convention::Montrer(nom) => {
            let reglages = nommes.montrer(&nom)?;
            if communes.json {
                assembler(reglages.iter().map(reglage_en_json))
            } else {
                montrer_reglages(&nom, &reglages, langue, communes)
            }
        }
        Convention::Creer { nom, base } => {
            let base = base.unwrap_or_else(|| nommes.defaut().to_string());
            let contenu = |base: &str| {
                let valeurs = [("name", nom.as_str().into()), ("base", base.into())];
                langue.dire_avec("new-convention", &valeurs)
            };
            let chemin = nommes.creer(&nom, &base, contenu)?;
            let chemin = chemin.display().to_string();
            if communes.json {
                assembler([json!({"type": "created", "name": nom, "path": chemin})])
            } else {
                let valeurs = [
                    ("path", chemin.into()),
                    ("name", nom.into()),
                    ("setting", nommes.reglage().into()),
                ];
                langue.dire_avec("convention-created", &valeurs)
            }
        }
        Convention::Verifier(nom) => {
            let signalements = nommes.verifier(&nom)?;
            if communes.json {
                assembler(signalements.iter().map(|signalement| {
                    let mut message = json!(signalement);
                    message["type"] = json!("report");
                    message
                }))
            } else {
                let mut lignes =
                    vec![langue.dire_avec("convention-right", &[("name", nom.into())])];
                let a_dire = signalements.iter().filter(|s| s.gravite > Gravite::Info);
                lignes.extend(a_dire.map(|s| montrer_signalement(s, langue)));
                lignes.join("\n")
            }
        }
    })
}

fn montrer_liste(liste: &[Nomme], nommes: &Nommes, langue: &Langue) -> String {
    let largeur = liste
        .iter()
        .map(|n| n.nom.chars().count())
        .max()
        .unwrap_or(0);
    let montrer = |nomme: &Nomme| {
        let mut remarques = Vec::new();
        if let Some(base) = &nomme.base {
            remarques.push(langue.dire_avec("convention-base", &[("base", base.as_str().into())]));
        }
        if nomme.habituel {
            remarques.push(langue.dire("convention-usual"));
        }
        if nomme.remplace {
            remarques.push(langue.dire("convention-replaces"));
        }
        if let Some(defaut) = &nomme.defaut {
            remarques.push(montrer_signalement(defaut, langue));
        }
        let ligne = format!("  {:largeur$}  {}", nomme.nom, remarques.join(", "));
        ligne.trim_end().to_string()
    };
    let (personnelles, fournies): (Vec<&Nomme>, Vec<&Nomme>) =
        liste.iter().partition(|nomme| nomme.chemin.is_some());
    let mut lignes = vec![langue.dire("conventions-provided")];
    lignes.extend(fournies.into_iter().map(montrer));
    lignes.push(String::new());
    let dossier = nommes.dossier().map(|d| d.display().to_string());
    let dossier = [("path", dossier.unwrap_or_default().into())];
    if personnelles.is_empty() {
        lignes.push(langue.dire_avec("conventions-none", &dossier));
    } else {
        lignes.push(langue.dire_avec("conventions-yours", &dossier));
        lignes.extend(personnelles.into_iter().map(montrer));
    }
    lignes.join("\n")
}

/// Montre d'abord ce que la convention définit, puis ce qu'elle reprend de chaque base.
fn montrer_reglages(nom: &str, reglages: &[Montre], langue: &Langue, communes: Communes) -> String {
    let mut sources = vec![nom];
    for reglage in reglages {
        if !sources.contains(&reglage.source.as_str()) {
            sources.push(&reglage.source);
        }
    }
    let mut sections = Vec::new();
    for source in sources {
        let ici = reglages.iter().filter(|reglage| reglage.source == source);
        let ici: Vec<&Montre> = ici.collect();
        let titre = if source == nom {
            "convention-defines"
        } else {
            "convention-takes"
        };
        let mut lignes = vec![langue.dire_avec(titre, &[("name", source.into())])];
        if ici.is_empty() {
            lignes.push(format!("  {}", langue.dire("convention-nothing")));
        }
        let mut rubrique_en_cours = "";
        for reglage in ici {
            let (rubrique, cle) = match reglage.reglage.split_once('.') {
                Some((rubrique, cle)) => (rubrique, cle),
                None => ("", reglage.reglage.as_str()),
            };
            if rubrique != rubrique_en_cours {
                lignes.push(format!("  [{rubrique}]"));
                rubrique_en_cours = rubrique;
            }
            let valeur = ecrire(&reglage.valeur.valeur, langue, communes);
            let mut ligne = format!("  {cle} = {valeur}");
            if reglage.s_ajoute && source == nom {
                ligne = format!("{ligne}  {}", langue.dire("convention-adds"));
            }
            lignes.push(ligne);
        }
        sections.push(lignes.join("\n"));
    }
    if !montrer_tout(communes) {
        sections.push(langue.dire("convention-whole"));
    }
    sections.join("\n\n")
}

/// Écrit une valeur comme dans le fichier. Une longue liste est raccourcie.
fn ecrire(valeur: &Toml, langue: &Langue, communes: Communes) -> String {
    let Toml::Array(elements) = valeur else {
        return valeur.to_string();
    };
    let ecrits: Vec<String> = elements.iter().map(Toml::to_string).collect();
    // Les listes courtes, comme les motifs d'une note, sont utiles en entier.
    if montrer_tout(communes) || ecrits.len() <= 2 * EXEMPLES {
        return format!("[{}]", ecrits.join(", "));
    }
    let reste = ecrits.len() - EXEMPLES;
    let autres = langue.dire_avec("convention-more", &[("count", reste.into())]);
    format!("[{}, {autres}]", ecrits[..EXEMPLES].join(", "))
}

fn liste_en_json(nomme: &Nomme) -> Value {
    json!({
        "type": "convention",
        "name": nomme.nom,
        "path": nomme.chemin.as_ref().map(|chemin| chemin.display().to_string()),
        "base": nomme.base,
        "usual": nomme.habituel,
        "replaces": nomme.remplace,
        "problem": nomme.defaut,
    })
}

fn reglage_en_json(reglage: &Montre) -> Value {
    json!({
        "type": "setting",
        "name": reglage.reglage,
        "value": reglage.valeur.valeur,
        "from": reglage.source,
        "line": reglage.valeur.origine.ligne,
        "adds": reglage.s_ajoute,
    })
}

fn assembler(messages: impl IntoIterator<Item = Value>) -> String {
    let fin = json!({"type": "end", "exit": 0});
    let lignes = messages.into_iter().chain([fin]);
    lignes.map(|m| m.to_string()).collect::<Vec<_>>().join("\n")
}
