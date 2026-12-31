//! Vérifie le manuel : les livres qu'il montre sont fabriqués, ses commandes sont lancées, et
//! leur résultat est comparé mot à mot à ce qui est écrit (CMD-18).
//!
//! Dans une page :
//! - un bloc ` ```text livre/a.txt ` est un fichier, ainsi qu'un bloc `toml` avec un chemin ;
//! - un bloc ` ```console ` contient des commandes, après `$ `, et leur résultat ;
//! - `[…]` y remplace des lignes qu'on ne montre pas ;
//! - un bloc ` ```sh ` contient des commandes qui ne sont pas lancées, mais doivent exister ;
//! - `<!-- file: a.png -->` crée un fichier que la page ne montre pas, et `<!-- use: start -->`
//!   reprend les fichiers d'une autre page.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const PAGES: [&str; 13] = [
    "start",
    "prepare",
    "doubts",
    "files",
    "text",
    "notes",
    "contents",
    "epub",
    "images",
    "conventions",
    "commands",
    "problems",
    "how",
];
const LANGUES: [&str; 2] = ["fr", "en"];
/// Le dossier de configuration, tel que le manuel l'écrit.
const CONFIGURATION: &str = "~/.config/librifix";

/// Un morceau de page qui compte pour les tests.
#[derive(Debug, PartialEq)]
enum Bloc {
    Reprendre(String),
    Fichier(String, String),
    /// Une commande et le résultat annoncé.
    Lancee(String, Vec<String>),
    /// Une commande seulement citée.
    Citee(String),
}

fn lire(langue: &str, page: &str) -> String {
    let guide = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/guide");
    let chemin = guide.join(langue).join(format!("{page}.md"));
    fs::read_to_string(chemin).unwrap()
}

fn relever(texte: &str) -> Vec<Bloc> {
    let mut blocs = Vec::new();
    let mut lignes = texte.lines();
    while let Some(ligne) = lignes.next() {
        let indication = ligne
            .strip_prefix("<!-- ")
            .and_then(|l| l.strip_suffix(" -->"));
        match indication.and_then(|indication| indication.split_once(": ")) {
            Some(("use", page)) => blocs.push(Bloc::Reprendre(page.to_string())),
            Some(("file", nom)) => blocs.push(Bloc::Fichier(nom.to_string(), "x".to_string())),
            Some(autre) => panic!("indication inconnue : {autre:?}"),
            None => {}
        }
        let Some(genre) = ligne.strip_prefix("```") else {
            continue;
        };
        let contenu: Vec<&str> = lignes
            .by_ref()
            .take_while(|ligne| *ligne != "```")
            .collect();
        match genre.split_once(' ') {
            Some((_, nom)) => {
                blocs.push(Bloc::Fichier(nom.to_string(), contenu.join("\n") + "\n"));
            }
            None if genre == "console" => {
                for ligne in contenu {
                    match (ligne.strip_prefix("$ "), blocs.last_mut()) {
                        (Some(commande), _) => {
                            blocs.push(Bloc::Lancee(commande.to_string(), Vec::new()));
                        }
                        (None, Some(Bloc::Lancee(_, resultat))) => resultat.push(ligne.to_string()),
                        _ => panic!("résultat sans commande : {ligne}"),
                    }
                }
            }
            None if genre == "sh" => {
                blocs.extend(contenu.iter().map(|l| Bloc::Citee(l.to_string())));
            }
            // Un schéma, comme l'arbre d'un dossier.
            None => assert_eq!(genre, "text"),
        }
    }
    blocs
}

/// Coupe une commande en arguments, comme le fait un terminal. Rend `None` si ce n'est pas
/// `librifix`.
fn arguments(commande: &str) -> Option<Vec<String>> {
    let commande = commande.split(" 2> ").next()?.strip_prefix("librifix ")?;
    let mut arguments = vec![String::new()];
    let mut entre_guillemets = false;
    for c in commande.chars() {
        match (c, arguments.last_mut()) {
            ('"', _) => entre_guillemets = !entre_guillemets,
            (' ', _) if !entre_guillemets => arguments.push(String::new()),
            (c, Some(dernier)) => dernier.push(c),
            _ => {}
        }
    }
    Some(arguments)
}

/// Un endroit à part pour essayer une page.
struct Lieu {
    langue: String,
    travail: PathBuf,
    configuration: PathBuf,
}

impl Lieu {
    fn new(langue: &str, page: &str, essai: &str) -> Self {
        let nom = format!("guide-{essai}-{langue}-{page}");
        let dossier = Path::new(env!("CARGO_TARGET_TMPDIR")).join(nom);
        let _ = fs::remove_dir_all(&dossier);
        let travail = dossier.join("travail");
        fs::create_dir_all(&travail).unwrap();
        Self {
            langue: langue.to_string(),
            travail,
            configuration: dossier.join("configuration"),
        }
    }

    fn ecrire(&self, nom: &str, texte: &str) {
        let chemin = match nom.strip_prefix(CONFIGURATION) {
            Some(suite) => self.configuration.join(suite.trim_start_matches('/')),
            None => self.travail.join(nom),
        };
        fs::create_dir_all(chemin.parent().unwrap()).unwrap();
        fs::write(chemin, texte).unwrap();
    }

    /// Lance une commande, et rend ce que verrait l'utilisateur.
    fn lancer(&self, arguments: &[String]) -> String {
        self.lancer_avec_code(arguments).1
    }

    fn lancer_avec_code(&self, arguments: &[String]) -> (i32, String) {
        let reponse = Command::new(env!("CARGO_BIN_EXE_librifix"))
            .args(["--ui-lang", &self.langue])
            .args(arguments)
            .current_dir(&self.travail)
            .env("LIBRIFIX_CONFIG_DIR", &self.configuration)
            .output()
            .unwrap();
        // Les logs et les erreurs sont écrits avant le résultat.
        let code = reponse.status.code().unwrap();
        let mut texte = String::from_utf8(reponse.stderr).unwrap();
        texte += &String::from_utf8(reponse.stdout).unwrap();
        let ici = self.configuration.display().to_string();
        let lignes = texte.lines().map(|ligne| {
            let montree = ligne.replace(&ici, CONFIGURATION);
            // Windows sépare les dossiers autrement.
            if cfg!(windows) && montree != ligne {
                montree.replace('\\', "/")
            } else {
                montree
            }
        });
        (code, lignes.collect::<Vec<_>>().join("\n"))
    }
}

/// Compare un résultat à ce que la page annonce. `[…]` y vaut n'importe quelles lignes.
fn correspond(annonce: &[String], obtenu: &[&str]) -> bool {
    match annonce.split_first() {
        None => obtenu.is_empty(),
        Some((ligne, suite)) if ligne == "[…]" => {
            (0..=obtenu.len()).any(|passees| correspond(suite, &obtenu[passees..]))
        }
        Some((ligne, suite)) => {
            obtenu.first() == Some(&ligne.as_str()) && correspond(suite, &obtenu[1..])
        }
    }
}

#[test]
fn cmd_18_les_exemples_du_manuel_donnent_le_resultat_annonce() {
    let mut lancees = 0;
    for langue in LANGUES {
        for page in PAGES {
            let lieu = Lieu::new(langue, page, "exemples");
            for bloc in relever(&lire(langue, page)) {
                match bloc {
                    Bloc::Reprendre(autre) => {
                        for bloc in relever(&lire(langue, &autre)) {
                            if let Bloc::Fichier(nom, texte) = bloc {
                                lieu.ecrire(&nom, &texte);
                            }
                        }
                    }
                    Bloc::Fichier(nom, texte) => lieu.ecrire(&nom, &texte),
                    Bloc::Lancee(commande, annonce) => {
                        let obtenu = lieu.lancer(&arguments(&commande).expect(&commande));
                        let lignes: Vec<&str> = obtenu.trim_end().lines().collect();
                        assert!(
                            correspond(&annonce, &lignes),
                            "{langue}/{page}.md, « {commande} » donne :\n{obtenu}\n\n\
                             mais la page annonce :\n{}",
                            annonce.join("\n")
                        );
                        lancees += 1;
                    }
                    Bloc::Citee(_) => {}
                }
            }
        }
    }
    assert!(lancees >= 54, "seulement {lancees}");
}

#[test]
fn cmd_18_les_commandes_citees_existent() {
    let mut citees = 0;
    for langue in LANGUES {
        for page in PAGES {
            let lieu = Lieu::new(langue, page, "citees");
            for bloc in relever(&lire(langue, page)) {
                let commande = match bloc {
                    Bloc::Citee(commande) => commande,
                    Bloc::Fichier(nom, texte) => {
                        lieu.ecrire(&nom, &texte);
                        continue;
                    }
                    _ => continue,
                };
                let Some(mut arguments) = arguments(&commande) else {
                    let connue = ["git ", "cd ", "cargo "]
                        .iter()
                        .any(|c| commande.starts_with(c));
                    assert!(connue, "{langue}/{page}.md : {commande}");
                    continue;
                };
                // Le livre cité est parfois celui d'une autre page : un petit le remplace.
                if let [action, livre, ..] = &arguments[..]
                    && ["inspect", "build"].contains(&action.as_str())
                    && !lieu.travail.join(livre).exists()
                {
                    lieu.ecrire(&format!("{livre}/chapitre 1.txt"), "Un titre\n\nTexte.");
                }
                // La page a déjà donné le titre et la langue plus haut, ou dans une autre.
                for (option, valeur) in [("--title", "T"), ("--lang", "fr")] {
                    if arguments[0] == "build" && !arguments.iter().any(|a| a == option) {
                        arguments.extend([option.to_string(), valeur.to_string()]);
                    }
                }
                // Le code 2 est celui d'une commande ou d'un réglage mal écrit.
                let (code, reponse) = lieu.lancer_avec_code(&arguments);
                assert_ne!(code, 2, "{langue}/{page}.md, « {commande} » :\n{reponse}");
                citees += 1;
            }
        }
    }
    assert!(citees >= 14, "seulement {citees}");
}

#[test]
fn cmd_18_les_langues_disent_la_meme_chose() {
    for page in PAGES {
        let formes = LANGUES.map(|langue| {
            let texte = lire(langue, page);
            let titres = texte
                .lines()
                .filter(|ligne| ligne.starts_with("##"))
                .count();
            let blocs = relever(&texte).into_iter().map(|bloc| match bloc {
                Bloc::Reprendre(page) => page,
                Bloc::Fichier(..) => "fichier".to_string(),
                Bloc::Lancee(commande, _) | Bloc::Citee(commande) => {
                    let options = commande.split(' ').filter(|mot| mot.starts_with('-'));
                    options.collect::<Vec<_>>().join(" ")
                }
            });
            (titres, blocs.collect::<Vec<String>>())
        });
        assert_eq!(formes[0], formes[1], "{page}");
    }
}

#[test]
fn cmd_18_les_liens_et_la_forme_des_pages() {
    for langue in LANGUES {
        for page in PAGES {
            let texte = lire(langue, page);
            for lien in texte.split("](").skip(1) {
                let cible = lien.split(')').next().unwrap();
                let connue = PAGES.iter().any(|page| cible == format!("{page}.md"));
                assert!(
                    connue || cible.starts_with("https://"),
                    "{langue}/{page} : {cible}"
                );
            }
            // Un tableau est illisible dans un terminal.
            assert!(
                !texte.lines().any(|ligne| ligne.starts_with('|')),
                "{langue}/{page}"
            );
        }
    }
}

/// Chaque nom de la liste des fichiers donne la partie annoncée à sa gauche.
#[test]
fn cmd_18_les_noms_de_fichiers_du_manuel_sont_justes() {
    for langue in LANGUES {
        let texte = lire(langue, "files");
        let mut essayes = 0;
        for ligne in texte.lines().filter_map(|ligne| ligne.strip_prefix("- `")) {
            let Some((sorte, noms)) = ligne.split_once('`') else {
                continue;
            };
            let noms = noms.trim_start_matches([' ', ':']);
            let ailleurs = ["notes", "table-of-contents", "cover"].contains(&sorte);
            if ailleurs || !sorte.chars().all(|c| c.is_ascii_lowercase() || c == '-') {
                continue;
            }
            // « autre, suivi du nom que tu veux, comme « autre cartes » » : un seul exemple.
            let noms = match (sorte, langue) {
                ("other", "fr") => "autre cartes",
                ("other", _) => "other maps",
                _ => noms,
            };
            for nom in noms.split(", ") {
                let lieu = Lieu::new(langue, "files", "noms");
                lieu.ecrire(&format!("livre/{nom}.txt"), "Un titre\n\nTexte.");
                let montre = lieu.lancer(&["inspect".to_string(), "livre".to_string()]);
                let attendu = format!("\n  {sorte}").replace('-', "_");
                let montre = montre.replace('-', "_");
                assert!(montre.contains(&attendu), "{langue} : {nom}\n{montre}");
                essayes += 1;
            }
        }
        assert!(essayes >= 27, "{langue} : {essayes}");
    }
}

#[test]
fn cmd_18_help_affiche_une_page() {
    let lieu = Lieu::new("fr", "aide", "aide");
    let lancer = |mots: &str| {
        let arguments: Vec<String> = mots.split(' ').map(str::to_string).collect();
        lieu.lancer(&arguments)
    };
    let page = lancer("help doubts");
    assert!(page.starts_with("RÉGLER LES DOUTES\n"), "{page}");
    assert!(!page.contains("```") && !page.contains("**") && !page.contains("<!--"));
    let aide = lancer("help");
    for page in PAGES {
        assert!(aide.contains(&format!("\n  {page} ")), "{aide}");
    }
    assert!(aide.contains("doubts       Régler les doutes"), "{aide}");
    let anglais = Lieu::new("en", "aide", "aide");
    let page = anglais.lancer(&["help".to_string(), "start".to_string()]);
    assert!(page.starts_with("GETTING STARTED\n"), "{page}");
}
