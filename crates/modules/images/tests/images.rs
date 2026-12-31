//! Le module entier : un livre entre, le même ressort avec d'autres images.

use std::fs;
use std::path::PathBuf;

use image::{ImageFormat, Rgb, RgbImage};
use librifix_contrat::livre::{Livre, Metadonnees, Partie, SortePartie};
use librifix_contrat::matiere;
use librifix_contrat::module::{Demande, Module};
use librifix_contrat::signalement::Signalement;
use librifix_images::Images;
use serde_json::{Value, json};

/// Lance le module sur un livre qui a ces fichiers. Rend le dossier de sortie.
fn lancer(nom: &str, fichiers: &[(&str, Vec<u8>)], threads: usize) -> (PathBuf, Vec<Signalement>) {
    let dossier = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("images-{nom}"));
    let _ = fs::remove_dir_all(&dossier);
    let (entree, sortie) = (dossier.join("entree"), dossier.join("sortie"));
    fs::create_dir_all(&entree).unwrap();
    fs::create_dir_all(&sortie).unwrap();
    for (chemin, contenu) in fichiers {
        let chemin = entree.join(chemin);
        fs::create_dir_all(chemin.parent().unwrap()).unwrap();
        fs::write(chemin, contenu).unwrap();
    }
    let mut livre = Livre::new(vec![Partie::new(SortePartie::Chapitre)]);
    livre.couverture = Some("cover.png".to_string());
    matiere::ecrire_livre(&entree, &livre).unwrap();
    let options = json!({
        "resize": true, "max-width": 100, "max-height": 100,
        "convert": true, "jpeg-quality": 85, "auto-rotate": true,
    });
    let demande = Demande {
        entree: &entree,
        sortie: &sortie,
        options: options.as_object().unwrap(),
        livre: &Metadonnees::default(),
        reponses: &[],
        threads,
    };
    let signalements = Images.travailler(&demande).unwrap();
    assert_eq!(matiere::lire_livre(&sortie).unwrap(), livre);
    // Ce que le module a reçu n'a pas bougé.
    for (chemin, contenu) in fichiers {
        assert_eq!(&fs::read(entree.join(chemin)).unwrap(), contenu);
    }
    (sortie, signalements)
}

fn photo(cote: u32) -> Vec<u8> {
    let pixels = RgbImage::from_fn(cote, cote, |x, y| {
        let octet = |n: u32| u8::try_from(n % 256).unwrap();
        Rgb([octet(x), octet(y), octet(x * y / 90)])
    });
    let mut ecrit = std::io::Cursor::new(Vec::new());
    pixels.write_to(&mut ecrit, ImageFormat::Png).unwrap();
    ecrit.into_inner()
}

#[test]
fn img_6_a_10_chaque_image_garde_son_nom_et_le_reste_est_transmis() {
    let fichiers = [
        ("media/cover.png", photo(200)),
        ("media/photos/a b.png", photo(300)),
        ("media/abimee.png", photo(50)[..99].to_vec()),
        ("fonts/a.otf", b"une police".to_vec()),
    ];
    let (sortie, signalements) = lancer("tout", &fichiers, 4);
    let taille = |nom: &str| {
        let contenu = fs::read(sortie.join(nom)).unwrap();
        let image = image::load_from_memory(&contenu).unwrap();
        (image.width(), image.height())
    };
    assert_eq!(taille("media/cover.png"), (100, 100));
    assert_eq!(taille("media/photos/a b.png"), (100, 100));
    for (chemin, contenu) in &fichiers[2..] {
        assert_eq!(&fs::read(sortie.join(chemin)).unwrap(), contenu);
    }
    let dits: Vec<(&str, Option<&str>)> = signalements
        .iter()
        .map(|s| (s.code.as_str(), s.origine.fichier.as_deref()))
        .collect();
    let attendus = [
        ("damaged-image", Some("abimee.png")),
        ("small-cover", Some("cover.png")),
        ("images-lightened", None),
    ];
    assert_eq!(dits, attendus);
    assert_eq!(signalements[2].valeurs["count"], 2);
}

#[test]
fn qua_4_le_nombre_de_threads_ne_change_rien() {
    let noms: Vec<String> = (0..12).map(|n| format!("media/{n}.png")).collect();
    let fichiers: Vec<(&str, Vec<u8>)> = (100..)
        .zip(&noms)
        .map(|(cote, nom)| (nom.as_str(), photo(cote)))
        .collect();
    let (un, dits) = lancer("un-thread", &fichiers, 1);
    let (huit, encore) = lancer("huit-threads", &fichiers, 8);
    assert_eq!(dits, encore);
    for (nom, _) in &fichiers {
        let lire = |dossier: &PathBuf| fs::read(dossier.join(nom)).unwrap();
        assert_eq!(lire(&un), lire(&huit), "{nom}");
    }
}

#[test]
fn cfg_3_un_reglage_hors_limite_est_refuse() {
    let defauts = |nom: &str, valeur: Value| {
        let mut options = json!({"max-width": 0, "max-height": 65535, "jpeg-quality": 1});
        options[nom] = valeur;
        let defauts = Images.verifier(options.as_object().unwrap());
        defauts.into_iter().map(|d| d.code).collect::<Vec<_>>()
    };
    assert_eq!(defauts("max-width", json!(0)), Vec::<String>::new());
    assert_eq!(defauts("max-width", json!(-1)), ["wrong-image-limit"]);
    assert_eq!(defauts("max-height", json!(65536)), ["wrong-image-limit"]);
    assert_eq!(defauts("jpeg-quality", json!(0)), ["wrong-jpeg-quality"]);
    assert_eq!(defauts("jpeg-quality", json!(101)), ["wrong-jpeg-quality"]);
}
