//! Le livre lu et réécrit en JSON, comme le fera un module.
//!
//! `livre_complet.json` contient chaque sorte de bloc et de texte au moins une fois.

use librifix_contrat::livre::{Contenu, Livre, SortePartie, Texte};
use librifix_contrat::versions::ErreurLecture;
use serde_json::{Value, json};

const LIVRE_COMPLET: &str = include_str!("livre_complet.json");

/// Lit puis réécrit un livre, et compare le contenu sans tenir compte de la mise en page.
fn verifier_aller_retour(avant: &Value) -> Livre {
    let livre = Livre::depuis_json(&avant.to_string()).unwrap();
    let apres: Value = serde_json::from_str(&livre.vers_json().unwrap()).unwrap();
    assert_eq!(avant, &apres);
    livre
}

/// Un livre d'un seul chapitre, qui contient ce bloc.
fn livre_avec(bloc: Value) -> Value {
    json!({"format": 1, "metadata": {}, "parts": [{
        "id": "chapter-1", "kind": {"type": "chapter"}, "title": [],
        "blocks": [bloc], "notes": [], "subparts": []
    }]})
}

/// Un paragraphe qui contient ce morceau de texte.
fn paragraphe_avec(texte: Value) -> Value {
    json!({"id": "b-1", "type": "paragraph", "inlines": [texte]})
}

fn erreur_de(livre: &Value) -> String {
    Livre::depuis_json(&livre.to_string())
        .unwrap_err()
        .to_string()
}

#[test]
fn liv_6_un_livre_complet_est_reecrit_sans_perte() {
    let livre = verifier_aller_retour(&serde_json::from_str(LIVRE_COMPLET).unwrap());
    assert_eq!(livre.parties[1].genre.sorte, SortePartie::Autre);
}

#[test]
fn liv_13_a_23_chaque_sorte_du_livre_complet_est_reconnue() {
    let livre = Livre::depuis_json(LIVRE_COMPLET).unwrap();
    let chapitre = &livre.parties[0].sous_parties[0];

    // Reconnue, une sorte n'est pas rangée dans `Inconnu`, et rien n'y reste de côté.
    let sortes: Vec<&str> = chapitre
        .blocs
        .iter()
        .map(|bloc| match &bloc.contenu {
            Contenu::Paragraphe(c) if c.inconnus.is_empty() => "paragraph",
            Contenu::Intertitre(c) if c.inconnus.is_empty() => "heading",
            Contenu::Liste(c) if c.inconnus.is_empty() => "list",
            Contenu::Citation(c) if c.inconnus.is_empty() => "quote",
            Contenu::Poeme(c) if c.inconnus.is_empty() => "verse",
            Contenu::Tableau(c) if c.inconnus.is_empty() => "table",
            Contenu::Image(c) if c.inconnus.is_empty() => "image",
            Contenu::Separateur(c) if c.inconnus.is_empty() => "separator",
            Contenu::Xhtml(c) if c.inconnus.is_empty() => "xhtml",
            _ => "inconnu",
        })
        .collect();
    let attendues = [
        "paragraph",
        "heading",
        "list",
        "quote",
        "verse",
        "table",
        "image",
        "separator",
        "xhtml",
    ];
    assert_eq!(sortes, attendues);

    let Contenu::Paragraphe(paragraphe) = &chapitre.blocs[0].contenu else {
        panic!("le premier bloc doit être un paragraphe");
    };
    for texte in &paragraphe.textes {
        assert!(!matches!(texte, Texte::Inconnu(_)), "{texte:?}");
    }
    assert!(!chapitre.sous_titre.is_empty());
    assert!(!chapitre.titre_notes.is_empty());
}

#[test]
fn toutes_les_sortes_de_parties_sont_reconnues() {
    let sortes = [
        "title_page",
        "also_by",
        "copyright",
        "dedication",
        "epigraph",
        "preface",
        "foreword",
        "introduction",
        "prologue",
        "part",
        "chapter",
        "epilogue",
        "conclusion",
        "afterword",
        "appendix",
        "chronology",
        "glossary",
        "abbreviations",
        "bibliography",
        "index",
        "acknowledgments",
        "about_author",
        "other",
        "colophon",
        "back_cover",
    ];
    for sorte in sortes {
        let lue: SortePartie = serde_json::from_value(json!(sorte)).unwrap();
        assert!(!matches!(lue, SortePartie::Inconnue(_)), "{sorte}");
        assert_eq!(serde_json::to_value(&lue).unwrap(), json!(sorte));
    }
}

#[test]
fn liv_10_une_sorte_inconnue_est_gardee() {
    let formule =
        json!({"id": "b-1", "type": "formula", "inlines": [{"type": "plain", "text": "E"}]});
    let livre = verifier_aller_retour(&livre_avec(formule));
    assert!(matches!(
        livre.parties[0].blocs[0].contenu,
        Contenu::Inconnu(_)
    ));

    let petites_capitales = json!({"type": "small_caps", "inlines": []});
    verifier_aller_retour(&livre_avec(paragraphe_avec(petites_capitales)));

    let mut errata = livre_avec(json!({"id": "b-1", "type": "separator"}));
    errata["parts"][0]["kind"]["type"] = json!("errata");
    verifier_aller_retour(&errata);
}

#[test]
fn liv_9_un_champ_inconnu_est_garde_partout() {
    let mut livre: Value = serde_json::from_str(LIVRE_COMPLET).unwrap();
    let objets = ajouter_champ_partout(&mut livre);
    assert!(objets > 60, "seulement {objets} objets");
    verifier_aller_retour(&livre);
}

/// Ajoute un champ `future` à chaque objet du JSON, et rend le nombre d'objets.
fn ajouter_champ_partout(valeur: &mut Value) -> usize {
    match valeur {
        Value::Object(champs) => {
            let dedans: usize = champs.values_mut().map(ajouter_champ_partout).sum();
            champs.insert("future".to_string(), json!({"a": [1, null, 0.82]}));
            dedans + 1
        }
        Value::Array(valeurs) => valeurs.iter_mut().map(ajouter_champ_partout).sum(),
        _ => 0,
    }
}

#[test]
fn liv_11_les_extensions_sont_gardees() {
    let extensions = json!({"ocr-tesseract": {"confidence": 0.82}});
    let mut livre = livre_avec(json!({"id": "b-1", "type": "separator", "extensions": extensions}));
    livre["extensions"] = extensions.clone();
    livre["parts"][0]["extensions"] = extensions.clone();
    livre["parts"][0]["notes"] =
        json!([{"id": "n", "mark": "*", "blocks": [], "extensions": extensions}]);

    let livre = verifier_aller_retour(&livre);

    let partie = &livre.parties[0];
    for trouvees in [
        &livre.extensions,
        &partie.extensions,
        &partie.blocs[0].extensions,
        &partie.notes[0].extensions,
    ] {
        assert_eq!(trouvees["ocr-tesseract"]["confidence"], 0.82);
    }
}

#[test]
fn liv_14_une_description_vide_n_est_pas_une_description_inconnue() {
    let sans = json!({"id": "b-1", "type": "image", "file": "a.png"});
    let mut decorative = sans.clone();
    decorative["alt"] = json!("");

    for (image, attendue) in [(sans, None), (decorative, Some(String::new()))] {
        let livre = verifier_aller_retour(&livre_avec(image));
        let Contenu::Image(image) = &livre.parties[0].blocs[0].contenu else {
            panic!("le bloc doit être une image");
        };
        assert_eq!(image.description, attendue);
    }
}

#[test]
fn liv_2_un_module_peut_laisser_un_identifiant_vide() {
    let json = r#"{"format": 1, "parts": [{"kind": {"type": "chapter"},
        "blocks": [{"type": "separator"}]}]}"#;
    let livre = Livre::depuis_json(json).unwrap();
    assert_eq!(livre.parties[0].id, "");
    assert_eq!(livre.parties[0].blocs[0].id, "");
}

#[test]
fn liv_1_un_format_plus_recent_est_refuse() {
    let erreur = Livre::depuis_json(r#"{"format": 2, "chapters": {}}"#).unwrap_err();
    assert!(matches!(
        erreur,
        ErreurLecture::Format { lu: 2, attendu: 1 }
    ));
}

/// Le niveau 1 est le titre de la partie : l'accepter ici le ferait écrire deux fois.
#[test]
fn liv_13_un_intertitre_commence_au_niveau_2() {
    let intertitre = |niveau: u8| {
        livre_avec(json!({"id": "b-1", "type": "heading", "level": niveau, "inlines": []}))
    };
    verifier_aller_retour(&intertitre(2));
    for niveau in [0, 1] {
        assert!(erreur_de(&intertitre(niveau)).contains("`level`"));
    }
}

/// Sans ce refus, un paragraphe mal formé passerait pour une sorte inconnue.
#[test]
fn une_sorte_connue_mais_mal_formee_est_une_erreur() {
    let sans_texte = livre_avec(json!({"id": "b-1", "type": "paragraph"}));
    assert!(erreur_de(&sans_texte).contains("`inlines`"));

    let sans_type = livre_avec(json!({"id": "b-1", "inlines": []}));
    assert!(erreur_de(&sans_type).contains("`type`"));

    let lien_sans_cible = json!({"type": "link", "inlines": []});
    let lien_sans_cible = livre_avec(paragraphe_avec(lien_sans_cible));
    assert!(erreur_de(&lien_sans_cible).contains("Cible"));
}
