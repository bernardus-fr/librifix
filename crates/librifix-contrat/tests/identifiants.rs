//! Les identifiants donnés à un livre.

use librifix_contrat::identifiants::{ErreurIdentifiants, completer};
use librifix_contrat::livre::{Bloc, Contenu, Livre};
use serde_json::{Value, json};

/// Un chapitre sans aucun identifiant, sauf celui de la note, dont l'appel a besoin.
fn chapitre(numero: u32, blocs: Vec<Value>) -> Value {
    let note = format!("chapter-{numero}/note-1");
    json!({
        "kind": {"type": "chapter", "number": numero}, "blocks": blocs,
        "notes": [{"id": note, "mark": "1", "blocks": [paragraphe("À Londres.")]}]
    })
}

fn paragraphe(texte: &str) -> Value {
    json!({"type": "paragraph", "inlines": [{"type": "plain", "text": texte}]})
}

fn livre(parties: Vec<Value>) -> Livre {
    Livre::depuis_json(&json!({"format": 1, "parts": parties}).to_string()).unwrap()
}

/// Rend les identifiants des blocs du premier chapitre, une fois complétés.
fn blocs_du_chapitre(numero: u32, blocs: Vec<Value>) -> Vec<String> {
    let mut livre = livre(vec![chapitre(numero, blocs)]);
    completer(&mut livre).unwrap();
    livre.parties[0]
        .blocs
        .iter()
        .map(|b| b.id.clone())
        .collect()
}

#[test]
fn liv_2_les_parties_et_les_notes_portent_un_nom_lisible() {
    let mut livre = livre(vec![
        json!({"kind": {"type": "preface"}, "notes": [{"mark": "*"}]}),
        json!({"kind": {"type": "part", "number": 1}, "subparts": [
            {"kind": {"type": "chapter", "number": 1}, "notes": [{"mark": "12"}, {"mark": "12"}]}
        ]}),
        json!({"kind": {"type": "other", "name": "Table des Cartes"}}),
        json!({"kind": {"type": "epigraph"}}),
        json!({"kind": {"type": "epigraph"}}),
    ]);
    completer(&mut livre).unwrap();

    let ids: Vec<&str> = livre.parties.iter().map(|p| p.id.as_str()).collect();
    let attendus = [
        "preface",
        "part-1",
        "other-table-des-cartes",
        "epigraph",
        "epigraph#2",
    ];
    assert_eq!(ids, attendus);
    assert_eq!(livre.parties[0].notes[0].id, "preface/note-*");

    let chapitre = &livre.parties[1].sous_parties[0];
    assert_eq!(chapitre.id, "part-1/chapter-1");
    assert_eq!(chapitre.notes[0].id, "part-1/chapter-1/note-12");
    assert_eq!(chapitre.notes[1].id, "part-1/chapter-1/note-12#2");
}

/// Ces valeurs sont figées : si ce test échoue, les livres existants perdraient leurs
/// repères. Elles ont été calculées à part, avec `sha256sum`.
#[test]
fn liv_7_l_empreinte_ne_change_pas_d_une_version_a_l_autre() {
    let ids = blocs_du_chapitre(1, vec![paragraphe("Turing"), json!({"type": "separator"})]);
    assert_eq!(ids, ["b-f8588cbe92", "b-3e76c82aa1"]);
}

#[test]
fn liv_7_ajouter_ou_deplacer_un_paragraphe_ne_change_pas_les_autres() {
    let (a, b, nouveau) = (paragraphe("Un"), paragraphe("Deux"), paragraphe("Zéro"));
    let avant = blocs_du_chapitre(1, vec![a.clone(), b.clone()]);
    let ajout = blocs_du_chapitre(1, vec![nouveau, a.clone(), b.clone()]);
    let echange = blocs_du_chapitre(1, vec![b, a]);

    assert_eq!(avant, ajout[1..]);
    assert_eq!(avant, [echange[1].clone(), echange[0].clone()]);
    assert_ne!(ajout[0], ajout[1]);
}

#[test]
fn liv_2_un_texte_repete_recoit_un_numero() {
    let ids = blocs_du_chapitre(1, vec![paragraphe("— Oui."); 3]);
    assert_eq!(ids[1], format!("{}#2", ids[0]));
    assert_eq!(ids[2], format!("{}#3", ids[0]));
}

#[test]
fn liv_2_changer_le_numero_du_chapitre_ne_change_pas_ses_blocs() {
    let avec_note = |numero: u32| {
        let note = format!("chapter-{numero}/note-1");
        let bloc = json!({"type": "paragraph", "inlines": [
            {"type": "plain", "text": "Turing"}, {"type": "note_ref", "note": note}
        ]});
        blocs_du_chapitre(numero, vec![bloc])
    };
    assert_eq!(avec_note(1), avec_note(2));
    // L'appel compte quand même : sans lui, ce n'est plus le même paragraphe.
    assert_ne!(
        avec_note(1),
        blocs_du_chapitre(1, vec![paragraphe("Turing")])
    );
}

#[test]
fn liv_2_ce_qui_entoure_le_texte_ne_compte_pas() {
    let image = json!({"type": "image", "file": "a.png"});
    let mut decrite = image.clone();
    decrite["alt"] = json!("Un portrait");
    decrite["origin"] = json!({"file": "a.txt", "line": 8});
    decrite["extensions"] = json!({"ocr": {"confidence": 0.5}});
    assert_eq!(
        blocs_du_chapitre(1, vec![image]),
        blocs_du_chapitre(1, vec![decrite])
    );
}

#[test]
fn liv_2_la_mise_en_valeur_et_la_sorte_comptent() {
    let italique = json!({"type": "paragraph", "inlines": [
        {"type": "italic", "inlines": [{"type": "plain", "text": "Un"}]}
    ]});
    let titre =
        json!({"type": "heading", "level": 2, "inlines": [{"type": "plain", "text": "Un"}]});
    let ids = blocs_du_chapitre(1, vec![paragraphe("Un"), italique, titre]);
    assert!(ids.iter().all(|id| !id.contains('#')), "{ids:?}");
}

#[test]
fn liv_2_un_identifiant_existant_ne_change_pas() {
    let libre = blocs_du_chapitre(1, vec![paragraphe("Un")]).remove(0);
    let mut dernier = paragraphe("Deux");
    dernier["id"] = json!(libre);

    // Le dernier bloc porte déjà l'identifiant qui revenait au premier.
    let ids = blocs_du_chapitre(1, vec![paragraphe("Un"), dernier]);
    assert_eq!(ids, [format!("{libre}#2"), libre]);
}

#[test]
fn liv_2_completer_deux_fois_ne_change_rien() {
    let mut livre = livre(vec![chapitre(1, vec![paragraphe("Un"); 2])]);
    completer(&mut livre).unwrap();
    let avant = livre.clone();
    completer(&mut livre).unwrap();
    assert_eq!(livre, avant);
}

#[test]
fn liv_2_deux_identifiants_egaux_sont_refuses_sans_toucher_au_livre() {
    let mut bloc = paragraphe("Un");
    bloc["id"] = json!("chapter-1/note-1");
    // Rangé dans une liste, le bloc doit être vu quand même.
    let liste = json!({"type": "list", "items": [{"blocks": [bloc]}]});
    let mut livre = livre(vec![chapitre(1, vec![liste])]);
    let avant = livre.clone();

    let erreur = completer(&mut livre).unwrap_err();

    assert!(matches!(erreur, ErreurIdentifiants::EnDouble(id) if id == "chapter-1/note-1"));
    assert_eq!(livre, avant);
}

#[test]
fn liv_2_les_blocs_contenus_dans_d_autres_et_dans_les_notes_sont_nommes() {
    let citation = json!({"type": "quote", "blocks": [paragraphe("Un")]});
    let liste = json!({"type": "list", "items": [{"blocks": [citation]}]});
    let mut livre = livre(vec![chapitre(1, vec![liste])]);
    completer(&mut livre).unwrap();

    assert!(!livre.parties[0].notes[0].blocs[0].id.is_empty());
    assert_eq!(profondeur_nommee(&mut livre.parties[0].blocs), 3);
}

/// Compte les niveaux de blocs, en vérifiant que chaque bloc a un identifiant.
fn profondeur_nommee(blocs: &mut [Bloc]) -> usize {
    let mut profondeur = 0;
    for bloc in blocs {
        assert!(!bloc.id.is_empty());
        assert!(!matches!(bloc.contenu, Contenu::Inconnu(_)));
        let dedans = bloc.contenu.suites_de_blocs().into_iter();
        let dedans = dedans.map(|suite| profondeur_nommee(suite)).max();
        profondeur = profondeur.max(1 + dedans.unwrap_or(0));
    }
    profondeur
}
