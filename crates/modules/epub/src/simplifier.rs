//! Ramener à des paragraphes ce que ce module ne sait pas encore mettre en forme (LIV-10).
//!
//! Le texte est gardé en entier, et la perte de mise en forme est signalée. Les autres fichiers
//! n'ont ainsi que quatre sortes de blocs à connaître.

use std::collections::BTreeMap;

use librifix_contrat::livre::{
    Bloc, Brut, Cellule, Contenu, Livre, Objet, Paragraphe, Partie, RetourLigne, Texte,
};
use librifix_contrat::signalement::{Signalement, Sujet};
use quick_xml::Reader;
use quick_xml::events::Event;
use serde_json::Value;

/// Ce qui a été simplifié : le premier endroit et le nombre, par sorte.
type Simplifies = BTreeMap<String, (Bloc, usize)>;

/// Simplifie un livre, et dit ce qui a perdu sa mise en forme.
pub fn simplifier(livre: &mut Livre) -> Vec<Signalement> {
    let mut simplifies = Simplifies::new();
    for partie in &mut livre.parties {
        simplifier_partie(partie, &mut simplifies);
    }
    let signaler = |(sorte, (premier, nombre)): (String, (Bloc, usize))| {
        let mut signalement = Signalement::a_verifier("not-formatted")
            .avec("kind", sorte)
            .avec("count", nombre)
            .sur_le_sujet(Sujet::Texte, &["reading-is-right"]);
        signalement.origine = premier.origine.unwrap_or_default();
        signalement
    };
    simplifies.into_iter().map(signaler).collect()
}

fn simplifier_partie(partie: &mut Partie, simplifies: &mut Simplifies) {
    for textes in [
        &mut partie.titre,
        &mut partie.sous_titre,
        &mut partie.titre_notes,
    ] {
        *textes = simplifier_textes(std::mem::take(textes));
    }
    partie.blocs = simplifier_blocs(std::mem::take(&mut partie.blocs), simplifies);
    for note in &mut partie.notes {
        note.blocs = simplifier_blocs(std::mem::take(&mut note.blocs), simplifies);
    }
    for sous_partie in &mut partie.sous_parties {
        simplifier_partie(sous_partie, simplifies);
    }
}

fn simplifier_blocs(blocs: Vec<Bloc>, simplifies: &mut Simplifies) -> Vec<Bloc> {
    let mut simples = Vec::new();
    for mut bloc in blocs {
        match &mut bloc.contenu {
            Contenu::Paragraphe(p) => p.textes = simplifier_textes(std::mem::take(&mut p.textes)),
            Contenu::Intertitre(t) => t.textes = simplifier_textes(std::mem::take(&mut t.textes)),
            Contenu::Image(i) => i.legende = simplifier_textes(std::mem::take(&mut i.legende)),
            Contenu::Separateur(_) => {}
            autre => {
                let sorte = nom(autre);
                let mut paragraphes = Vec::new();
                aplatir(autre, &mut paragraphes);
                simplifies
                    .entry(sorte)
                    .and_modify(|(_, nombre)| *nombre += 1)
                    .or_insert_with(|| (bloc.clone(), 1));
                for textes in paragraphes {
                    let mut simple = Bloc::new(Contenu::Paragraphe(Paragraphe {
                        textes: simplifier_textes(textes),
                        ..Paragraphe::default()
                    }));
                    simple.id.clone_from(&bloc.id);
                    simple.origine.clone_from(&bloc.origine);
                    simples.push(simple);
                }
                continue;
            }
        }
        simples.push(bloc);
    }
    simples
}

/// Rend le nom d'une sorte de bloc, comme dans `book.json`.
fn nom(contenu: &Contenu) -> String {
    let json = serde_json::to_value(contenu).unwrap_or_default();
    json["type"].as_str().unwrap_or("?").to_string()
}

/// Relève les textes d'un bloc, un par paragraphe.
fn aplatir(contenu: &Contenu, paragraphes: &mut Vec<Vec<Texte>>) {
    let mut blocs = |blocs: &[Bloc]| {
        for bloc in blocs {
            aplatir(&bloc.contenu, paragraphes);
        }
    };
    match contenu {
        Contenu::Citation(citation) => blocs(&citation.blocs),
        Contenu::Liste(liste) => liste.elements.iter().for_each(|e| blocs(&e.blocs)),
        Contenu::Paragraphe(p) => paragraphes.push(p.textes.clone()),
        Contenu::Intertitre(t) => paragraphes.push(t.textes.clone()),
        Contenu::Image(i) => {
            // Une image dans une liste : au moins, on sait laquelle c'était.
            let mut textes = vec![Texte::brut(&i.fichier)];
            if !i.legende.is_empty() {
                textes.push(Texte::brut(" : "));
                textes.extend(i.legende.iter().cloned());
            }
            paragraphes.push(textes);
        }
        Contenu::Poeme(poeme) => {
            for strophe in &poeme.strophes {
                let mut textes = Vec::new();
                for (rang, vers) in strophe.vers.iter().enumerate() {
                    if rang > 0 {
                        textes.push(Texte::RetourLigne(RetourLigne::default()));
                    }
                    textes.extend(vers.textes.iter().cloned());
                }
                paragraphes.push(textes);
            }
        }
        Contenu::Tableau(tableau) => {
            if !tableau.legende.is_empty() {
                paragraphes.push(tableau.legende.clone());
            }
            let cellules = |cellules: &[Cellule]| {
                let mut textes = Vec::new();
                for (rang, cellule) in cellules.iter().enumerate() {
                    if rang > 0 {
                        textes.push(Texte::brut(" – "));
                    }
                    textes.extend(cellule.textes.iter().cloned());
                }
                textes
            };
            paragraphes.extend(
                tableau
                    .rangees
                    .iter()
                    .map(|ligne| cellules(&ligne.cellules)),
            );
        }
        Contenu::Separateur(_) => {}
        Contenu::Xhtml(page) => paragraphes.push(vec![Texte::brut(&texte_du_xhtml(&page.source))]),
        Contenu::Inconnu(objet) => relever(&Value::Object(objet.clone()), paragraphes),
    }
}

/// Retire les balises d'un morceau de page. Une page mal formée est gardée telle quelle.
fn texte_du_xhtml(source: &str) -> String {
    let mut lecteur = Reader::from_str(source);
    let mut texte = String::new();
    loop {
        match lecteur.read_event() {
            Ok(Event::Eof) => return texte,
            Ok(Event::Text(morceau)) => texte.push_str(&morceau),
            Ok(Event::GeneralRef(code)) => {
                let connu = quick_xml::escape::resolve_predefined_entity(&code);
                let nom: &str = &code;
                texte.push_str(&connu.map_or_else(|| format!("&{nom};"), str::to_string));
            }
            Ok(_) => {}
            Err(_) => return source.to_string(),
        }
    }
}

/// Cherche les textes d'une sorte inconnue : elle les range toujours dans des champs `inlines`,
/// à n'importe quelle profondeur (LIV-10).
fn relever(valeur: &Value, paragraphes: &mut Vec<Vec<Texte>>) {
    match valeur {
        Value::Array(valeurs) => valeurs.iter().for_each(|v| relever(v, paragraphes)),
        Value::Object(champs) => {
            for (nom, valeur) in champs {
                match serde_json::from_value::<Vec<Texte>>(valeur.clone()) {
                    Ok(textes) if nom == "inlines" => paragraphes.push(textes),
                    _ => relever(valeur, paragraphes),
                }
            }
        }
        _ => {}
    }
}

/// Remplace les sortes de textes inconnues par ce qu'elles contiennent.
fn simplifier_textes(textes: Vec<Texte>) -> Vec<Texte> {
    let mut simples = Vec::new();
    for mut texte in textes {
        match &mut texte {
            Texte::Italique(g) | Texte::Gras(g) | Texte::Exposant(g) | Texte::Indice(g) => {
                g.textes = simplifier_textes(std::mem::take(&mut g.textes));
            }
            Texte::Lien(lien) => {
                lien.textes = simplifier_textes(std::mem::take(&mut lien.textes));
            }
            Texte::Etranger(etranger) => {
                etranger.textes = simplifier_textes(std::mem::take(&mut etranger.textes));
            }
            Texte::Inconnu(objet) => {
                simples.extend(texte_inconnu(objet));
                continue;
            }
            Texte::Brut(Brut { .. }) | Texte::RetourLigne(_) | Texte::AppelNote(_) => {}
        }
        simples.push(texte);
    }
    simples
}

fn texte_inconnu(objet: &Objet) -> Vec<Texte> {
    let mut paragraphes = Vec::new();
    relever(&Value::Object(objet.clone()), &mut paragraphes);
    if let Some(texte) = objet.get("text").and_then(Value::as_str) {
        paragraphes.push(vec![Texte::brut(texte)]);
    }
    simplifier_textes(paragraphes.into_iter().flatten().collect())
}

#[cfg(test)]
mod tests {
    use librifix_contrat::livre::texte_seul;

    use super::*;

    #[test]
    fn liv_10_le_texte_de_chaque_sorte_est_garde_et_signale() {
        let json = include_str!("../../../librifix-contrat/tests/livre_complet.json");
        let mut livre = Livre::depuis_json(json).unwrap();
        let signalements = simplifier(&mut livre);
        let sortes: Vec<&str> = signalements
            .iter()
            .map(|s| s.valeurs["kind"].as_str().unwrap())
            .collect();
        assert_eq!(sortes, ["list", "quote", "table", "verse", "xhtml"]);
        let blocs = &livre.parties[0].sous_parties[0].blocs;
        let textes: Vec<String> = blocs
            .iter()
            .filter_map(|bloc| match &bloc.contenu {
                Contenu::Paragraphe(p) => Some(texte_seul(&p.textes)),
                _ => None,
            })
            .collect();
        for attendu in [
            "Trois",
            "Un détail",
            "Premier vers Second vers",
            "1912 – 1954",
            "R&D",
        ] {
            assert!(
                textes.iter().any(|t| t == attendu),
                "{attendu} : {textes:?}"
            );
        }
    }

    #[test]
    fn liv_10_une_sorte_inconnue_garde_son_texte() {
        let json = r#"{"format": 1, "metadata": {}, "parts": [{
            "id": "chapter", "kind": {"type": "chapter"}, "title": [],
            "blocks": [{"id": "a", "type": "play", "acts": [
                {"inlines": [{"type": "plain", "text": "À moi"}]},
                {"inlines": [{"type": "shiny", "inlines": [{"type": "plain", "text": "comte"}]}]}
            ]}]}]}"#;
        let mut livre = Livre::depuis_json(json).unwrap();
        assert_eq!(simplifier(&mut livre).len(), 1);
        let textes = livre.parties[0]
            .blocs
            .iter()
            .map(|bloc| match &bloc.contenu {
                Contenu::Paragraphe(p) => texte_seul(&p.textes),
                autre => format!("{autre:?}"),
            });
        assert_eq!(textes.collect::<Vec<_>>(), ["À moi", "comte"]);
    }
}
