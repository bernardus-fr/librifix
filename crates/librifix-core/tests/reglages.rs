//! Les réglages empilés, avec un module d'essai qui a une convention par défaut.

use std::fs;
use std::path::{Path, PathBuf};

use librifix_contrat::fiche::Fiche;
use librifix_contrat::signalement::Signalement;
use librifix_core::reglages::fichiers::FichierReglages;
use librifix_core::reglages::fusion::{Couches, PourModule, Reglages, assembler};
use serde_json::{Value, json};

const FICHE: &str = r#"
    [module]
    name = "lecteur"
    version = "1"
    contract = 1
    input = "text"
    output = "book"
    actions = ["run"]

    [options.convention]
    type = "text"
    default = "defaut"
    folder = "conventions"

    [options."notes.reference"]
    type = "list"

    [options."notes.placement"]
    type = "choice"
    values = ["file", "end"]

    [options."notes.max"]
    type = "integer"
    default = 10

    [options."files.chapter"]
    type = "list"
    merge = "add"

    [options.alt]
    type = "table"
    default = {}
"#;

const FOURNIS: [(&str, &str); 4] = [
    (
        "defaut",
        "name = \"defaut\"\nversion = 1\n[files]\nchapter = [\"chapitre\"]\n[notes]\nreference = [\"[{n}]\"]\nplacement = \"file\"",
    ),
    (
        "accolades",
        "base = \"defaut\"\n[notes]\nreference = [\"{{n}}\"]",
    ),
    ("fin", "base = \"accolades\"\n[notes]\nplacement = \"end\""),
    ("fautive", "base = \"defaut\"\n\n[notes]\nrefrence = []"),
];

fn fichier(nom: &str, toml: &str) -> Option<FichierReglages> {
    Some(FichierReglages::depuis_toml(nom, toml).unwrap())
}

fn assembler_avec(couches: &Couches) -> Result<Reglages, Vec<Signalement>> {
    let fiche = Fiche::depuis_toml(FICHE).unwrap();
    let module = PourModule {
        fiche: &fiche,
        fournis: &FOURNIS,
        etape: None,
    };
    assembler(couches, &module)
}

fn valeurs(couches: &Couches) -> Value {
    assembler_avec(couches).unwrap().en_objet().unwrap().into()
}

/// Rend les défauts sous la forme `code nom fichier:ligne`.
fn defauts(couches: &Couches) -> Vec<String> {
    let montrer = |d: &Signalement| {
        let valeur = d.valeurs.get("name").or(d.valeurs.get("loop"));
        let nom = valeur.and_then(Value::as_str).unwrap_or("-");
        let fichier = d.origine.fichier.as_deref().unwrap_or("-");
        format!(
            "{} {nom} {fichier}:{}",
            d.code,
            d.origine.ligne.unwrap_or(0)
        )
    };
    assembler_avec(couches)
        .unwrap_err()
        .iter()
        .map(montrer)
        .collect()
}

fn projet(toml: &str) -> Couches {
    Couches {
        projet: fichier("librifix.toml", toml),
        ..Couches::default()
    }
}

#[test]
fn cfg_6_et_cnv_1_sans_aucun_fichier_la_convention_fournie_s_applique() {
    let attendu = json!({
        "convention": "defaut", "alt": {}, "files": {"chapter": ["chapitre"]},
        "notes": {"reference": ["[{n}]"], "placement": "file", "max": 10}
    });
    assert_eq!(valeurs(&Couches::default()), attendu);
}

#[test]
fn cfg_2_chaque_niveau_l_emporte_sur_le_precedent() {
    let max = |couches: &Couches| valeurs(couches)["notes"]["max"].clone();
    let mut couches = Couches::default();
    assert_eq!(max(&couches), 10);
    couches.preferences = fichier("config.toml", "[options.lecteur.notes]\nmax = 20");
    assert_eq!(max(&couches), 20);
    couches.projet = fichier("librifix.toml", "[options.lecteur.notes]\nmax = 40");
    assert_eq!(max(&couches), 40);
    couches.commande = vec!["lecteur.notes.max=50".to_string()];
    assert_eq!(max(&couches), 50);
}

#[test]
fn cfg_2_la_convention_par_defaut_ne_masque_pas_les_preferences() {
    let mut couches = projet("[options.lecteur]\nconvention = \"accolades\"");
    couches.preferences = fichier(
        "config.toml",
        "[options.lecteur.notes]\nplacement = \"end\"\nreference = [\"<{n}>\"]",
    );
    let valeurs = valeurs(&couches);
    // `accolades` reprend `defaut`, qui dit `file` : la préférence passe quand même.
    assert_eq!(valeurs["notes"]["placement"], "end");
    // Ce que `accolades` dit elle-même passe avant la préférence.
    assert_eq!(valeurs["notes"]["reference"], json!(["{{n}}"]));
}

#[test]
fn cfg_4_une_liste_remplace_la_precedente() {
    let valeurs = valeurs(&projet("[options.lecteur]\nconvention = \"fin\""));
    assert_eq!(valeurs["notes"]["reference"], json!(["{{n}}"]));
    assert_eq!(valeurs["notes"]["placement"], "end");
}

#[test]
fn cfg_4_les_noms_de_fichiers_s_ajoutent() {
    let mut couches = projet("[options.lecteur.files]\nchapter = [\"partie\", \"chapitre\"]");
    let chapitres = |couches: &Couches| valeurs(couches)["files"]["chapter"].clone();
    assert_eq!(chapitres(&couches), json!(["partie", "chapitre"]));
    couches.preferences = fichier(
        "config.toml",
        "[options.lecteur.files]\nchapter = [\"kap\"]",
    );
    assert_eq!(chapitres(&couches), json!(["partie", "chapitre", "kap"]));

    // Une liste vide repart de zéro, et les niveaux suivants s'ajoutent à nouveau.
    couches.preferences = fichier("config.toml", "[options.lecteur.files]\nchapter = []");
    assert_eq!(chapitres(&couches), json!(["partie", "chapitre"]));
    couches.projet = None;
    assert_eq!(chapitres(&couches), json!([]));
}

#[test]
fn cfg_3_une_faute_de_frappe_donne_sa_ligne_et_le_bon_nom() {
    let couches =
        projet("[options.lecteur.notes]\n\nrefrence = []\nplacement = \"fin\"\nmax = \"3\"");
    assert_eq!(
        defauts(&couches),
        [
            "wrong-type notes.max librifix.toml:5",
            "wrong-choice notes.placement librifix.toml:4",
            "unknown-setting-suggestion notes.refrence librifix.toml:3",
        ]
    );
    let couches = projet("[options.lecteur]\nconvention = \"fautive\"");
    assert_eq!(
        defauts(&couches),
        ["unknown-setting-suggestion notes.refrence fautive.toml:4"]
    );
    let couches = projet("[options.lecteur]\nnotes = 3\n[options.lecteur.note]\nmax = 1");
    assert_eq!(
        defauts(&couches),
        [
            "unknown-setting-suggestion note librifix.toml:3",
            "wrong-type notes librifix.toml:2",
        ]
    );
}

#[test]
fn cfg_10_une_convention_absente_est_signalee_la_ou_elle_est_nommee() {
    for nom in ["absente", "../defaut"] {
        let couches = projet(&format!("[options.lecteur]\nconvention = \"{nom}\""));
        assert_eq!(
            defauts(&couches),
            [format!("missing-settings-file {nom} librifix.toml:2")]
        );
    }
}

#[test]
fn cfg_11_la_commande_change_un_reglage_de_n_importe_quelle_forme() {
    let choix = [
        "lecteur.convention=accolades",
        "lecteur.notes.max=3",
        "lecteur.notes.reference=[\"({n})\"]",
        "autre.reglage=1",
    ];
    let mut couches = Couches {
        commande: choix.map(str::to_string).to_vec(),
        ..Couches::default()
    };
    let lues = valeurs(&couches);
    assert_eq!(lues["convention"], "accolades");
    assert_eq!(lues["notes"]["max"], 3);
    assert_eq!(lues["notes"]["reference"], json!(["({n})"]));

    couches.commande = vec!["lecteur.notes.maxi=3".to_string()];
    assert_eq!(
        defauts(&couches),
        ["unknown-setting-suggestion notes.maxi --set:0"]
    );
}

#[test]
fn img_4_une_table_accepte_des_noms_libres() {
    let couches = projet("[options.lecteur.alt]\n\"turing.jpg\" = \"Un portrait\"");
    assert_eq!(valeurs(&couches)["alt"]["turing.jpg"], "Un portrait");
}

fn dossier(nom: &str) -> PathBuf {
    let dossier = Path::new(env!("CARGO_TARGET_TMPDIR")).join(nom);
    let _ = fs::remove_dir_all(&dossier);
    fs::create_dir_all(dossier.join("conventions")).unwrap();
    dossier
}

#[test]
fn cnv_2_une_boucle_est_une_erreur_claire() {
    let dossier = dossier("boucle");
    fs::write(dossier.join("conventions/a.toml"), "base = \"b\"").unwrap();
    fs::write(dossier.join("conventions/b.toml"), "\nbase = \"a\"").unwrap();
    let mut couches = projet("[options.lecteur]\nconvention = \"a\"");
    couches.dossiers = vec![dossier.clone()];
    let trouves = defauts(&couches);
    assert_eq!(trouves.len(), 1);
    assert!(
        trouves[0].starts_with("settings-loop a → b → a "),
        "{trouves:?}"
    );
    assert!(trouves[0].ends_with("b.toml:2"), "{trouves:?}");
}

#[test]
fn prj_14_la_copie_du_projet_passe_avant_celle_fournie() {
    let dossier = dossier("copie");
    let copie = "[notes]\nreference = [\"#{n}\"]\nplacement = \"file\"";
    fs::write(dossier.join("conventions/defaut.toml"), copie).unwrap();
    let mut couches = projet("[options.lecteur]\nconvention = \"fin\"");
    couches.dossiers = vec![dossier];
    // Elle reste au niveau du programme : `accolades`, reprise par `fin`, passe devant.
    assert_eq!(valeurs(&couches)["notes"]["reference"], json!(["{{n}}"]));
    couches.projet = None;
    assert_eq!(valeurs(&couches)["notes"]["reference"], json!(["#{n}"]));
}
