//! La chaîne entière, avec des modules d'essai.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use librifix_contrat::livre::{Livre, Objet, Partie, SortePartie};
use librifix_contrat::matiere;
use librifix_contrat::module::{Demande, ErreurModule, Module};
use librifix_contrat::signalement::Signalement;
use librifix_contrat::texte_brut::TexteBrut;
use librifix_core::chaine::catalogue::Catalogue;
use librifix_core::ecriture::Destination;
use librifix_core::erreur::Erreur;
use librifix_core::preferences::Preferences;
use librifix_core::reglages::fichiers::FichierReglages;
use librifix_core::{Construit, Inspection, Lecture, inspecter};

/// Un module d'essai : `source` → `text`, ou `text` → `book`.
struct Essai {
    fiche: String,
    signalement: Option<Signalement>,
    dossiers: &'static Mutex<Vec<PathBuf>>,
}

impl Module for Essai {
    fn fiche(&self) -> &str {
        &self.fiche
    }
    fn phrases(&self) -> &[(&str, &str)] {
        &[]
    }
    fn verifier(&self, options: &Objet) -> Vec<Signalement> {
        let refuse = options["mot"] == "interdit";
        let defaut = Signalement::bloquant("bad-word").sur_reglage("mot");
        refuse.then_some(defaut).into_iter().collect()
    }
    fn travailler(&self, demande: &Demande) -> Result<Vec<Signalement>, ErreurModule> {
        self.dossiers
            .lock()
            .unwrap()
            .push(demande.sortie.to_path_buf());
        if self.fiche.contains("output = \"text\"") {
            matiere::ecrire_texte(demande.sortie, &TexteBrut::new(vec![]))?;
        } else if self.fiche.contains("output = \"publication\"") {
            // Le livre fini est ici son titre et sa langue : les métadonnées y sont arrivées.
            let livre = matiere::lire_livre(demande.entree)?.metadonnees;
            let texte = format!("{:?} {:?}", livre.titre, livre.langue);
            fs::write(demande.sortie.join("livre.epub"), texte).unwrap();
        } else {
            // Prouve que la matière de l'étape précédente est bien arrivée.
            matiere::lire_texte(demande.entree)?;
            let livre = Livre::new(vec![Partie::new(SortePartie::Preface)]);
            matiere::ecrire_livre(demande.sortie, &livre)?;
        }
        Ok(self.signalement.clone().into_iter().collect())
    }
}

fn module(
    nom: &str,
    entree: &str,
    sortie: &str,
    signalement: Option<Signalement>,
    dossiers: &'static Mutex<Vec<PathBuf>>,
) -> Box<dyn Module> {
    let fiche = format!(
        "[module]\nname = \"{nom}\"\nversion = \"1\"\ncontract = 1\ninput = \"{entree}\"\n\
         output = \"{sortie}\"\nactions = [\"run\", \"check\"]\n\
         [options.mot]\ntype = \"text\"\ndefault = \"permis\""
    );
    Box::new(Essai {
        fiche,
        signalement,
        dossiers,
    })
}

fn dossier(nom: &str, projet: Option<&str>) -> PathBuf {
    let dossier = Path::new(env!("CARGO_TARGET_TMPDIR")).join(nom);
    let _ = fs::remove_dir_all(&dossier);
    fs::create_dir_all(dossier.join("sources")).unwrap();
    if let Some(toml) = projet {
        fs::write(dossier.join("librifix.toml"), toml).unwrap();
    }
    dossier
}

fn inspection(dossier: PathBuf) -> Inspection {
    let defaut = "[pipeline]\nsteps = [\"lire\", \"comprendre\", \"absent\"]";
    Inspection {
        dossier,
        livre: vec![],
        choix: vec![],
        threads: None,
        preferences: Preferences::default(),
        defaut: FichierReglages::depuis_toml("defaults.toml", defaut).unwrap(),
    }
}

fn catalogue(premier: Option<Signalement>, dossiers: &'static Mutex<Vec<PathBuf>>) -> Catalogue {
    Catalogue::new(vec![
        module("lire", "source", "text", premier, dossiers),
        module("comprendre", "text", "book", None, dossiers),
    ])
    .unwrap()
}

/// Rend les codes des défauts de configuration.
fn defauts(projet: &str, choix: &[&str], nom: &str) -> Vec<String> {
    static DOSSIERS: Mutex<Vec<PathBuf>> = Mutex::new(vec![]);
    let mut demande = inspection(dossier(nom, Some(projet)));
    demande.choix = choix.iter().map(|c| c.to_string()).collect();
    match inspecter(demande, &catalogue(None, &DOSSIERS)) {
        Err(Erreur::Configuration(defauts)) => defauts
            .iter()
            .map(|d| format!("{}:{}", d.code, d.origine.ligne.unwrap_or(0)))
            .collect(),
        autre => panic!("une erreur de configuration était attendue : {autre:?}"),
    }
}

#[test]
fn cmd_10_la_chaine_s_arrete_au_premier_livre_et_n_ecrit_rien_dans_le_dossier() {
    static DOSSIERS: Mutex<Vec<PathBuf>> = Mutex::new(vec![]);
    let dossier = dossier("cmd_10", None);
    let resultat = inspecter(inspection(dossier.clone()), &catalogue(None, &DOSSIERS)).unwrap();

    // Le module `absent` n'est pas nécessaire pour inspecter.
    assert_eq!(resultat.livre.unwrap().parties[0].id, "preface");
    assert_eq!(fs::read_dir(&dossier).unwrap().count(), 1);
    let dossiers = DOSSIERS.lock().unwrap();
    assert!(dossiers[0].ends_with("1-lire") && dossiers[1].ends_with("2-comprendre"));
    assert!(!dossiers[0].exists(), "l'atelier temporaire est resté");
}

#[test]
fn sig_3_un_bloquant_arrete_la_chaine_a_la_fin_de_l_etape() {
    static DOSSIERS: Mutex<Vec<PathBuf>> = Mutex::new(vec![]);
    let bloquant = Signalement::bloquant("unreadable-file");
    let catalogue = catalogue(Some(bloquant), &DOSSIERS);
    let resultat = inspecter(inspection(dossier("sig_3", None)), &catalogue).unwrap();
    let codes: Vec<&str> = resultat
        .signalements
        .iter()
        .map(|s| s.code.as_str())
        .collect();
    assert_eq!(codes, ["unreadable-file"]);
    // Même arrêtée, la chaîne rend des questions qu'on pourra retrouver (SIG-11).
    assert!(!resultat.signalements[0].id.is_empty());
    assert!(resultat.livre.is_none());
    assert_eq!(DOSSIERS.lock().unwrap().len(), 1);
}

#[test]
fn mod_3_une_chaine_impossible_est_refusee_avant_de_commencer() {
    let defauts =
        |steps: &str, nom: &str| defauts(&format!("[pipeline]\nsteps = {steps}"), &[], nom);
    assert_eq!(defauts(r#"["comprendre"]"#, "ordre"), ["wrong-order:2"]);
    assert_eq!(
        defauts(r#"["lire", "comprendr"]"#, "nom"),
        ["unknown-module-suggestion:2"]
    );
    assert_eq!(defauts(r#"["lire"]"#, "sans"), ["no-reader:2"]);
    assert_eq!(defauts(r#""lire""#, "forme"), ["wrong-type:2"]);
}

#[test]
fn mod_9_un_livre_ne_peut_pas_apporter_de_commande() {
    let etape = r#"[pipeline]
        steps = [{ module = "lire", command = ["rm"] }]"#;
    assert_eq!(defauts(etape, &[], "mod_9_a"), ["unknown-setting:2"]);
    let option = "[options.lire]\ncommand = [\"rm\"]";
    assert_eq!(defauts(option, &[], "mod_9_b"), ["unknown-setting:2"]);
}

#[test]
fn mod_11_un_reglage_refuse_par_le_module_donne_sa_ligne() {
    let toml = "[options.lire]\nmot = \"interdit\"";
    assert_eq!(defauts(toml, &[], "mod_11"), ["bad-word:2"]);
}

#[test]
fn cfg_3_les_rubriques_et_les_modules_sont_controles() {
    let toml = "[options.lirre]\nmot = \"a\"\n[bok]\ntitle = \"a\"";
    let trouves = defauts(toml, &["lire", "absent.mot=a"], "cfg_3");
    assert_eq!(
        trouves,
        [
            "unknown-setting-suggestion:3",
            "unknown-module-suggestion:1",
            "wrong-set:0",
            "unknown-module:0"
        ]
    );
}

#[test]
fn les_reglages_d_une_etape_ne_valent_que_pour_elle() {
    let toml = r#"[pipeline]
        steps = ["lire", { module = "comprendre", options = { mot = "interdit" } }]"#;
    assert_eq!(defauts(toml, &[], "etape"), ["bad-word:2"]);
}

/// Fabrique un livre avec un faux module `epub`. Rend aussi le dossier de l'essai.
fn construire(
    nom: &str,
    projet: Option<&str>,
    champs: &[(&str, &str)],
    regler: impl Fn(&mut Destination, &Path),
) -> (Result<Construit, Erreur>, PathBuf) {
    static DOSSIERS: Mutex<Vec<PathBuf>> = Mutex::new(vec![]);
    let dossier = dossier(nom, projet);
    let mut demande = inspection(dossier.clone());
    let defaut = "[pipeline]\nsteps = [\"lire\", \"comprendre\", \"finir\", \"epubcheck\"]";
    demande.defaut = FichierReglages::depuis_toml("defaults.toml", defaut).unwrap();
    let champs = champs.iter().map(|(n, v)| (n.to_string(), v.to_string()));
    demande.livre = champs.collect();
    let bloque = nom
        .contains("bloque")
        .then(|| Signalement::bloquant("bloque"));
    let catalogue = Catalogue::new(vec![
        module("lire", "source", "text", None, &DOSSIERS),
        module("comprendre", "text", "book", bloque, &DOSSIERS),
        module("finir", "book", "publication", None, &DOSSIERS),
    ])
    .unwrap();
    let mut destination = Destination {
        choisie: Some(dossier.join("fini")),
        courant: dossier.join("ici"),
        remplacer: false,
    };
    regler(&mut destination, &dossier);
    let construit = Lecture::pour_construire(demande, &catalogue)
        .and_then(|lecture| lecture.construire(&[], &destination));
    (construit, dossier)
}

const LIVRE: &[(&str, &str)] = &[("title", "Un : deux"), ("language", "fr")];
const PROJET: &str = "[book]\ntitle = \"Projet\"\nlanguage = \"en\"";

#[test]
fn mod_3_et_met_7_un_livre_est_pose_et_dit_non_verifie() {
    let (construit, dossier) = construire("poser", Some(PROJET), LIVRE, |_, _| {});
    let construit = construit.unwrap();
    let fichier = construit.fichier.unwrap();
    assert_eq!(fichier, dossier.join("fini.epub"));
    let attendu = r#"Some("Un : deux") Some("fr")"#;
    assert_eq!(fs::read_to_string(&fichier).unwrap(), attendu);
    assert_eq!(construit.absents, ["epubcheck"]);
    let codes: Vec<&str> = construit
        .resultat
        .signalements
        .iter()
        .map(|s| s.code.as_str())
        .collect();
    assert_eq!(codes, ["missing-author"]);
    // Rien n'est écrit dans les sources (PRJ-2).
    assert_eq!(fs::read_dir(dossier.join("sources")).unwrap().count(), 0);
}

#[test]
fn prj_7_un_projet_refait_ses_livres_dans_output() {
    let sans_choix = |destination: &mut Destination, dossier: &Path| {
        destination.choisie = None;
        fs::create_dir_all(dossier.join("output")).unwrap();
        fs::write(dossier.join("output/Projet.epub"), "ancien").unwrap();
    };
    let (construit, dossier) = construire("refaire", Some(PROJET), &[], sans_choix);
    assert_eq!(
        construit.unwrap().fichier,
        Some(dossier.join("output/Projet.epub"))
    );
    let lu = fs::read_to_string(dossier.join("output/Projet.epub")).unwrap();
    assert!(lu.contains("Projet"), "{lu}");
    // Ailleurs, il faut le demander.
    let ancien = |remplacer: bool| {
        move |destination: &mut Destination, dossier: &Path| {
            fs::write(dossier.join("fini.epub"), "ancien").unwrap();
            destination.remplacer = remplacer;
        }
    };
    let (construit, dossier) = construire("garder", Some(PROJET), &[], ancien(false));
    assert!(matches!(construit, Err(Erreur::DejaLa(_))));
    assert_eq!(
        fs::read_to_string(dossier.join("fini.epub")).unwrap(),
        "ancien"
    );
    let (construit, _) = construire("forcer", Some(PROJET), &[], ancien(true));
    assert!(construit.unwrap().fichier.is_some());
}

#[test]
fn prj_2_un_livre_ne_va_jamais_dans_les_sources() {
    let (construit, dossier) = construire("sources", None, LIVRE, |destination, _| {
        destination.choisie = None;
    });
    // Sans projet, le dossier entier est celui des sources.
    assert!(matches!(construit, Err(Erreur::DansLesSources(_))));
    assert!(!dossier.join("ici").exists());
}

#[test]
fn met_1_sans_titre_ni_langue_rien_n_est_lance() {
    let (construit, _) = construire("sans-titre", Some("[book]"), &[], |_, _| {});
    let Err(Erreur::Configuration(manques)) = construit else {
        panic!("{construit:?}");
    };
    let codes: Vec<&str> = manques.iter().map(|m| m.code.as_str()).collect();
    assert_eq!(codes, ["missing-title", "missing-language"]);
}

#[test]
fn sig_3_un_livre_bloque_n_est_pas_pose() {
    let (construit, dossier) = construire("bloque", Some(PROJET), &[], |_, _| {});
    assert_eq!(construit.unwrap().fichier, None);
    assert!(!dossier.join("fini.epub").exists());
}

#[test]
fn mod_3_un_module_absent_avant_le_livre_arrete_tout() {
    let projet = format!("{PROJET}\n[pipeline]\nsteps = [\"lire\", \"absent\", \"finir\"]");
    let (construit, _) = construire("absent", Some(&projet), &[], |_, _| {});
    assert!(matches!(construit, Err(Erreur::Configuration(_))));
    let projet = format!("{PROJET}\n[pipeline]\nsteps = [\"lire\", \"comprendre\"]");
    let (construit, _) = construire("sans-fin", Some(&projet), &[], |_, _| {});
    let Err(Erreur::Configuration(defauts)) = construit else {
        panic!("{construit:?}");
    };
    assert_eq!(defauts[0].code, "no-output");
}

#[test]
fn un_dossier_absent_est_une_erreur() {
    static DOSSIERS: Mutex<Vec<PathBuf>> = Mutex::new(vec![]);
    let demande = inspection(PathBuf::from("/absent/vraiment"));
    let erreur = inspecter(demande, &catalogue(None, &DOSSIERS)).unwrap_err();
    assert!(matches!(erreur, Erreur::Fichier { .. }));
}
