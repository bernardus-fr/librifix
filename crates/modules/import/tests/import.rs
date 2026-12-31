//! `import` lancé sur un vrai dossier, comme le fait le core.

use std::fs;
use std::path::{Path, PathBuf};

use librifix_contrat::fiche::Fiche;
use librifix_contrat::livre::Metadonnees;
use librifix_contrat::matiere;
use librifix_contrat::module::{Demande, Module};
use librifix_contrat::signalement::{Gravite, Phrases};
use librifix_import::Import;
use serde_json::json;

/// Un dossier vide, propre à un test.
fn dossier(nom: &str) -> PathBuf {
    let dossier = Path::new(env!("CARGO_TARGET_TMPDIR")).join(nom);
    let _ = fs::remove_dir_all(&dossier);
    fs::create_dir_all(dossier.join("source/images")).unwrap();
    fs::create_dir_all(dossier.join("sortie")).unwrap();
    dossier
}

/// Lance `import` et rend les signalements sous la forme `code fichier`.
fn importer(dossier: &Path, ignore: &[&str]) -> Vec<String> {
    let options = json!({"ignore": ignore});
    let demande = Demande {
        entree: &dossier.join("source"),
        sortie: &dossier.join("sortie"),
        options: options.as_object().unwrap(),
        livre: &Metadonnees::default(),
        reponses: &[],
        threads: 1,
    };
    let signalements = Import.travailler(&demande).unwrap();
    signalements
        .iter()
        .map(|s| format!("{} {}", s.code, s.origine.fichier.as_deref().unwrap_or("-")))
        .collect()
}

#[test]
fn la_fiche_et_les_phrases_sont_justes() {
    let fiche = Fiche::depuis_toml(Import.fiche()).unwrap();
    assert_eq!(fiche.module.nom, "import");
    let codes: Vec<Vec<String>> = Import
        .phrases()
        .iter()
        .map(|(_, toml)| Phrases::depuis_toml(toml).unwrap())
        .map(|phrases| phrases.codes().map(str::to_string).collect())
        .collect();
    assert_eq!(codes[0], codes[1], "les langues n'ont pas les mêmes codes");
}

#[test]
fn sig_8_chaque_doute_a_un_sujet_et_de_quoi_le_regler() {
    let source = include_str!("../src/lib.rs");
    let phrases = Phrases::depuis_toml(Import.phrases()[0].1).unwrap();
    let mut doutes = 0;
    for appel in ["a_verifier(\"", "bloquant(\""] {
        for suite in source.split(appel).skip(1) {
            let (code, suite) = suite.split_once('"').unwrap();
            assert!(phrases.connait(&format!("fix-{code}")), "fix-{code}");
            // Le sujet est donné à la création, avant la fin de l'instruction.
            let instruction = suite.split(';').next().unwrap();
            let (_, sujet) = instruction.split_once("sur_le_sujet(").expect(code);
            for reponse in sujet.split('"').skip(1).step_by(2).take(1) {
                assert!(phrases.connait(&format!("answer-{reponse}")), "{reponse}");
            }
            doutes += 1;
        }
    }
    assert_eq!(doutes, 4);
}

#[test]
fn bru_1_2_5_et_fic_8_les_textes_sont_lus_et_les_images_transmises() {
    let dossier = dossier("bru");
    let source = dossier.join("source");
    fs::write(source.join("chapitre1.txt"), "Enfance\r\n\r\n  « R&D »[1] ").unwrap();
    fs::write(source.join("Annexe.TXT"), "Fin\n").unwrap();
    fs::write(source.join("images/turing.JPG"), [1, 0, 255]).unwrap();
    fs::write(source.join("notes.odt"), "x").unwrap();
    fs::write(source.join("style.css"), "x").unwrap();

    let signalements = importer(&dossier, &[]);

    assert_eq!(signalements, ["unknown-file style.css"]);
    let sortie = dossier.join("sortie");
    let texte = matiere::lire_texte(&sortie).unwrap();
    let chemins: Vec<&str> = texte.fichiers.iter().map(|f| f.chemin.as_str()).collect();
    assert_eq!(chemins, ["Annexe.TXT", "chapitre1.txt"]);
    let lignes: Vec<&str> = texte.fichiers[1]
        .lignes
        .iter()
        .map(|l| l.texte.as_str())
        .collect();
    assert_eq!(lignes, ["Enfance", "", "  « R&D »[1] "]);
    let image = fs::read(sortie.join("files/images/turing.JPG")).unwrap();
    assert_eq!(image, [1, 0, 255]);
    // FIC-22 : `reader` dira si ce document est une partie du livre.
    assert!(sortie.join("files/notes.odt").exists());
}

#[test]
fn fic_6_un_fichier_ignore_n_est_pas_lu_du_tout() {
    let dossier = dossier("fic_6");
    fs::write(dossier.join("source/brouillon.txt"), b"abc\0").unwrap();
    assert_eq!(importer(&dossier, &[]), ["unreadable-file brouillon.txt"]);
    assert_eq!(
        importer(&dossier, &["brouillon.txt", "absent.txt"]),
        ["ignored-file brouillon.txt", "ignored-file-missing -"]
    );
}

#[test]
fn txt_2_un_fichier_illisible_bloque() {
    let dossier = dossier("txt_2");
    fs::write(dossier.join("source/a.txt"), b"abc\0").unwrap();
    let options = json!({"ignore": []});
    let demande = Demande {
        entree: &dossier.join("source"),
        sortie: &dossier.join("sortie"),
        options: options.as_object().unwrap(),
        livre: &Metadonnees::default(),
        reponses: &[],
        threads: 1,
    };
    let signalements = Import.travailler(&demande).unwrap();
    assert_eq!(signalements[0].gravite, Gravite::Bloquant);
}

#[test]
fn txt_15_et_fic_19_les_reparations_et_les_dossiers_caches_sont_dits() {
    let dossier = dossier("caches");
    let source = dossier.join("source");
    fs::create_dir_all(source.join(".git/objects")).unwrap();
    fs::write(source.join(".git/objects/chapitre1.txt"), "x").unwrap();
    fs::write(source.join("a.txt"), "l\u{92}été").unwrap();
    assert_eq!(
        importer(&dossier, &[]),
        ["hidden-folder .git", "repaired-characters a.txt"]
    );
    let texte = matiere::lire_texte(&dossier.join("sortie")).unwrap();
    assert_eq!(texte.fichiers.len(), 1);
    assert_eq!(texte.fichiers[0].lignes[0].texte, "l’été");
}

#[test]
fn prj_2_les_sources_ne_sont_pas_modifiees() {
    let dossier = dossier("prj_2");
    let fichier = dossier.join("source/a.txt");
    fs::write(&fichier, b"caf\xe9\r\n").unwrap();
    let avant = fs::metadata(&fichier).unwrap().modified().unwrap();
    assert_eq!(importer(&dossier, &[]), ["guessed-encoding a.txt"]);
    assert_eq!(fs::read(&fichier).unwrap(), b"caf\xe9\r\n");
    assert_eq!(fs::metadata(&fichier).unwrap().modified().unwrap(), avant);
    assert_eq!(fs::read_dir(dossier.join("source")).unwrap().count(), 2);
}
