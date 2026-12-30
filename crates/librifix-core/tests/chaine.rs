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
use librifix_core::erreur::Erreur;
use librifix_core::preferences::Preferences;
use librifix_core::reglages::fichiers::FichierReglages;
use librifix_core::{Inspection, inspecter};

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
        langue: None,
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

#[test]
fn un_dossier_absent_est_une_erreur() {
    static DOSSIERS: Mutex<Vec<PathBuf>> = Mutex::new(vec![]);
    let demande = inspection(PathBuf::from("/absent/vraiment"));
    let erreur = inspecter(demande, &catalogue(None, &DOSSIERS)).unwrap_err();
    assert!(matches!(erreur, Erreur::Fichier { .. }));
}
