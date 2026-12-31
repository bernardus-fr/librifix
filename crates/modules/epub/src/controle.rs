//! Relire l'epub avant de le rendre (EPB-27) : chaque lien mène quelque part, chaque fichier est
//! déclaré, et tout le texte du livre y est.
//!
//! Ce contrôle ne remplace pas epubcheck, qui connaît toute la norme. Il vérifie ce que lui ne
//! peut pas savoir, comme un paragraphe oublié.

use std::collections::{BTreeMap, HashSet};

use librifix_contrat::livre::{Bloc, Contenu, Texte};
use quick_xml::Reader;
use quick_xml::events::{BytesStart, Event};

use crate::Fichier;
use crate::plan::{Genre, Plan};
use crate::xml::est_interdit;

/// Un document relu.
#[derive(Debug, Default)]
struct Lu {
    ids: HashSet<String>,
    /// Ses liens : `href`, `src` et `full-path`.
    liens: Vec<String>,
    /// Le texte de chaque ligne de contenu, sans ce que le module ajoute.
    textes: Vec<String>,
}

/// Rend la liste des défauts, vide si tout est juste. Elle va dans les logs : un défaut ici est
/// une erreur de ce module, jamais du livre.
pub fn verifier(fichiers: &[Fichier], plan: &Plan) -> Vec<String> {
    let mut defauts = Vec::new();
    let mut lus: BTreeMap<&str, Lu> = BTreeMap::new();
    for fichier in fichiers {
        let en_xml = [".xhtml", ".opf", ".ncx", ".xml"];
        let lu = if en_xml.iter().any(|fin| fichier.chemin.ends_with(fin)) {
            relire(&fichier.contenu).unwrap_or_else(|cause| {
                defauts.push(format!("{} : {cause}", fichier.chemin));
                Lu::default()
            })
        } else {
            Lu::default()
        };
        if lus.insert(&fichier.chemin, lu).is_some() {
            defauts.push(format!("{} est écrit deux fois", fichier.chemin));
        }
    }
    let mut declares = HashSet::new();
    for (chemin, lu) in &lus {
        for lien in &lu.liens {
            if lien.contains(':') {
                continue;
            }
            let (vers, ancre) = lien.split_once('#').unwrap_or((lien, ""));
            let cible = resoudre(chemin, vers);
            match lus.get(cible.as_str()) {
                None => defauts.push(format!("{chemin} : {lien} n'existe pas")),
                Some(cible) if !ancre.is_empty() && !cible.ids.contains(ancre) => {
                    defauts.push(format!("{chemin} : {lien} ne mène nulle part"));
                }
                Some(_) => {}
            }
            if *chemin == "OEBPS/content.opf" {
                declares.insert(cible);
            }
        }
    }
    for chemin in lus.keys() {
        let a_part = *chemin == "OEBPS/content.opf" || chemin.starts_with("META-INF/");
        if !a_part && !declares.contains(*chemin) {
            defauts.push(format!("{chemin} n'est pas déclaré"));
        }
    }
    for page in &plan.pages {
        let attendus = match page.genre {
            Genre::Partie(partie) => {
                let mut textes = vec![en_texte(&partie.titre), en_texte(&partie.sous_titre)];
                textes.extend(textes_des_blocs(&partie.blocs));
                textes
            }
            Genre::Notes(partie) => {
                let mut textes = vec![en_texte(&partie.titre_notes)];
                for note in plan.notes.get(&page.fichier).into_iter().flatten() {
                    textes.extend(textes_des_blocs(&note.note.blocs));
                }
                textes
            }
            Genre::Couverture(_) | Genre::Garde | Genre::Table => continue,
        };
        let chemin = format!("OEBPS/Text/{}", page.fichier);
        let Some(lu) = lus.get(chemin.as_str()) else {
            continue;
        };
        let attendus = attendus.iter().filter(|texte| !texte.trim().is_empty());
        let mut obtenus = lu.textes.iter().filter(|texte| !texte.trim().is_empty());
        for attendu in attendus {
            // Le module peut ajouter une ligne, comme « Notes », jamais en perdre une. Il change
            // aussi l'espace qui précède un appel de note (EPB-29).
            if !obtenus.any(|obtenu| obtenu.split_whitespace().eq(attendu.split_whitespace())) {
                let extrait: String = attendu.chars().take(40).collect();
                defauts.push(format!("{chemin} : texte absent, « {extrait} »"));
                break;
            }
        }
    }
    defauts
}

/// Rend le chemin d'un lien relatif, vu d'un fichier de l'archive.
fn resoudre(depuis: &str, vers: &str) -> String {
    if vers.is_empty() {
        return depuis.to_string();
    }
    // Celui du conteneur part toujours de la racine.
    let mut dossiers: Vec<&str> = if depuis.starts_with("META-INF/") {
        Vec::new()
    } else {
        let mut morceaux: Vec<&str> = depuis.split('/').collect();
        morceaux.pop();
        morceaux
    };
    for morceau in vers.split('/') {
        match morceau {
            ".." => {
                dossiers.pop();
            }
            morceau => dossiers.push(morceau),
        }
    }
    dossiers.join("/")
}

/// Relit un document. Échoue s'il est mal formé.
fn relire(contenu: &[u8]) -> Result<Lu, quick_xml::Error> {
    let texte_entier = String::from_utf8_lossy(contenu);
    let mut lecteur = Reader::from_str(&texte_entier);
    lecteur.config_mut().check_end_names = true;
    let mut lu = Lu::default();
    let mut texte: Option<String> = None;
    // La profondeur de ce qui est ajouté par le module : un numéro de note, un retour.
    let mut ajoute = 0_usize;
    let mut pile: Vec<(String, bool)> = Vec::new();
    loop {
        match lecteur.read_event()? {
            Event::Eof => break,
            Event::Start(balise) => {
                relever(&balise, &mut lu)?;
                let nom = balise.name().as_ref().to_string();
                if est_une_ligne(&nom) {
                    texte = Some(String::new());
                }
                let en_plus = est_un_ajout(&balise)?;
                ajoute += usize::from(en_plus);
                pile.push((nom, en_plus));
            }
            Event::Empty(balise) => {
                relever(&balise, &mut lu)?;
                if balise.name().as_ref() == "br"
                    && let Some(texte) = &mut texte
                {
                    texte.push('\n');
                }
            }
            Event::End(_) => {
                let Some((nom, en_plus)) = pile.pop() else {
                    continue;
                };
                ajoute -= usize::from(en_plus);
                if est_une_ligne(&nom) {
                    lu.textes.extend(texte.take());
                }
            }
            Event::Text(morceau) if ajoute == 0 => {
                if let Some(texte) = &mut texte {
                    texte.push_str(&morceau);
                }
            }
            Event::GeneralRef(code) if ajoute == 0 => {
                let signe = quick_xml::escape::resolve_predefined_entity(&code);
                if let (Some(texte), Some(signe)) = (&mut texte, signe) {
                    texte.push_str(signe);
                }
            }
            _ => {}
        }
    }
    Ok(lu)
}

/// Dit si un élément contient une ligne du livre.
fn est_une_ligne(nom: &str) -> bool {
    matches!(
        nom,
        "p" | "figcaption" | "h1" | "h2" | "h3" | "h4" | "h5" | "h6"
    )
}

fn relever(balise: &BytesStart, lu: &mut Lu) -> Result<(), quick_xml::Error> {
    for attribut in balise.attributes() {
        let attribut = attribut?;
        let valeur = attribut.value.to_string();
        match attribut.key.as_ref() {
            "id" => {
                lu.ids.insert(valeur);
            }
            "href" | "src" | "full-path" => lu.liens.push(valeur),
            _ => {}
        }
    }
    Ok(())
}

/// Dit si un élément est ajouté par ce module, et n'est donc pas le texte du livre.
fn est_un_ajout(balise: &BytesStart) -> Result<bool, quick_xml::Error> {
    for attribut in balise.attributes() {
        let attribut = attribut?;
        let ajouts = ["note-ref", "note-back", "note-number", "note-separator"];
        if attribut.key.as_ref() == "class" && ajouts.contains(&attribut.value.as_ref()) {
            return Ok(true);
        }
    }
    Ok(false)
}

fn textes_des_blocs(blocs: &[Bloc]) -> Vec<String> {
    let en_texte = |bloc: &Bloc| match &bloc.contenu {
        Contenu::Paragraphe(p) => en_texte(&p.textes),
        Contenu::Intertitre(t) => en_texte(&t.textes),
        Contenu::Image(i) => en_texte(&i.legende),
        _ => String::new(),
    };
    blocs.iter().map(en_texte).collect()
}

/// Rend un texte du livre comme il doit être relu : sans appel de note, un retour par `\n`.
fn en_texte(textes: &[Texte]) -> String {
    let en_texte = |texte: &Texte| match texte {
        Texte::Brut(brut) => brut.texte.replace(est_interdit, ""),
        Texte::Italique(g) | Texte::Gras(g) | Texte::Exposant(g) | Texte::Indice(g) => {
            en_texte(&g.textes)
        }
        Texte::Lien(lien) => en_texte(&lien.textes),
        Texte::Etranger(etranger) => en_texte(&etranger.textes),
        Texte::RetourLigne(_) => "\n".to_string(),
        Texte::AppelNote(_) | Texte::Inconnu(_) => String::new(),
    };
    textes.iter().map(en_texte).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn epb_27_un_lien_se_lit_depuis_son_fichier() {
        let depuis = "OEBPS/Text/a.xhtml";
        assert_eq!(resoudre(depuis, "../Images/b.jpg"), "OEBPS/Images/b.jpg");
        assert_eq!(resoudre(depuis, ""), depuis);
        assert_eq!(
            resoudre("META-INF/container.xml", "OEBPS/c.opf"),
            "OEBPS/c.opf"
        );
    }

    #[test]
    fn epb_27_un_document_mal_forme_est_vu() {
        assert!(relire(b"<a><b></a>").is_err());
        let lu = relire(
            b"<p id=\"x\">Un &amp; deux<sup><a class=\"note-ref\" href=\"#n\">1</a></sup><br/>.</p>",
        );
        let lu = lu.unwrap();
        assert_eq!(lu.textes, ["Un & deux\n."]);
        assert!(lu.ids.contains("x"));
        assert_eq!(lu.liens, ["#n"]);
    }
}
