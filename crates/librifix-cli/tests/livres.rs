//! Les livres de `tests/livres` : un par cas, chacun avec le résultat attendu.
//!
//! Le résultat est écrit pour être relu : chaque morceau du livre avec son niveau et sa ligne
//! dans les sources, ce que dit `inspect`, chaque question avec ses réponses, et ce que chaque
//! réponse changerait. Quand une différence est voulue :
//!
//! ```sh
//! LIBRIFIX_ACCEPT=1 cargo test --test livres
//! ```
//!
//! récrit les fichiers. Relis alors les différences avec `git diff` avant de les garder.

use std::fmt::Write;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use librifix_contrat::livre::{Bloc, Contenu, Livre, Partie, Texte};
use serde_json::Value;

fn dossier_des_livres() -> PathBuf {
    let depot = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    depot.join("tests").join("livres")
}

/// Lance `librifix inspect` depuis le dossier des livres. Rend le code de sortie et le texte.
fn inspecter(livre: &str, options: &[&str]) -> (i32, String) {
    let preferences = Path::new(env!("CARGO_TARGET_TMPDIR")).join("livres-sans-preferences");
    fs::create_dir_all(&preferences).unwrap();
    let reponse = Command::new(env!("CARGO_BIN_EXE_librifix"))
        .args(["--ui-lang", "fr", "inspect", livre])
        .args(options)
        .current_dir(dossier_des_livres())
        .env("LIBRIFIX_CONFIG_DIR", preferences)
        .output()
        .unwrap();
    let sortie = String::from_utf8(reponse.stdout).unwrap();
    (reponse.status.code().unwrap(), sortie)
}

/// Écrit tout ce que Librifix comprend d'un livre.
fn decrire(nom: &str) -> String {
    let mut texte = format!("# {nom}\n\n## Le livre, morceau par morceau\n\n");
    let (_, json) = inspecter(nom, &["--json"]);
    let messages = json.lines().map(|l| serde_json::from_str(l).unwrap());
    let livre = messages.into_iter().find_map(|mut message: Value| {
        (message["type"] == "book").then(|| message["book"].take().to_string())
    });
    match livre {
        Some(livre) => {
            let livre = Livre::depuis_json(&livre).unwrap();
            if let Some(couverture) = &livre.couverture {
                writeln!(texte, "couverture : {couverture}\n").unwrap();
            }
            for partie in &livre.parties {
                decrire_partie(partie, 0, &mut texte);
            }
        }
        None => texte.push_str("(aucun)\n"),
    }
    for (titre, options) in [
        ("Ce que dit `inspect -v`", &["-v"][..]),
        ("Les questions, avec `--issues`", &["--issues"][..]),
    ] {
        let (code, sortie) = inspecter(nom, options);
        writeln!(texte, "\n## {titre} (code {code})\n\n{}", sortie.trim_end()).unwrap();
    }
    for numero in 1.. {
        let numero = numero.to_string();
        let (code, sortie) = inspecter(nom, &["--preview", &numero]);
        // 2 : cette question n'existe pas, il n'y en a plus.
        if code == 2 {
            break;
        }
        writeln!(
            texte,
            "\n## Aperçu de la question {numero}\n\n{}",
            sortie.trim_end()
        )
        .unwrap();
    }
    // Un éditeur retire souvent les espaces à la fin des lignes.
    let lignes: Vec<&str> = texte.lines().map(str::trim_end).collect();
    lignes.join("\n") + "\n"
}

fn decrire_partie(partie: &Partie, niveau: usize, sortie: &mut String) {
    let marge = "  ".repeat(niveau);
    let titre = match montrer(&partie.titre) {
        titre if titre.is_empty() => "(sans titre)".to_string(),
        titre => format!("« {titre} »"),
    };
    writeln!(sortie, "{marge}{} {titre}", partie.id).unwrap();
    for bloc in &partie.blocs {
        decrire_bloc(bloc, niveau + 1, sortie);
    }
    if !partie.titre_notes.is_empty() {
        writeln!(
            sortie,
            "{marge}  titre des notes : {}",
            montrer(&partie.titre_notes)
        )
        .unwrap();
    }
    for note in &partie.notes {
        writeln!(sortie, "{marge}  note {}", note.marque).unwrap();
        for bloc in &note.blocs {
            decrire_bloc(bloc, niveau + 2, sortie);
        }
    }
    for sous_partie in &partie.sous_parties {
        decrire_partie(sous_partie, niveau + 1, sortie);
    }
}

fn decrire_bloc(bloc: &Bloc, niveau: usize, sortie: &mut String) {
    let origine = bloc.origine.as_ref();
    let ligne = origine.and_then(|o| o.ligne).unwrap_or(0);
    let contenu = match &bloc.contenu {
        Contenu::Paragraphe(p) => format!("paragraphe    {}", montrer(&p.textes)),
        Contenu::Intertitre(t) => format!("intertitre {}  {}", t.niveau, montrer(&t.textes)),
        Contenu::Image(i) => format!("image         {} | {}", i.fichier, montrer(&i.legende)),
        Contenu::Separateur(_) => "séparation".to_string(),
        autre => format!("{autre:?}"),
    };
    writeln!(sortie, "{}{ligne:>3}  {contenu}", "  ".repeat(niveau)).unwrap();
}

/// Montre un texte : `_italique_`, `**gras**`, `⏎` pour un retour, `→` pour un appel de note.
fn montrer(textes: &[Texte]) -> String {
    let en_texte = |texte: &Texte| match texte {
        Texte::Brut(t) => t.texte.clone(),
        Texte::Italique(g) => format!("_{}_", montrer(&g.textes)),
        Texte::Gras(g) => format!("**{}**", montrer(&g.textes)),
        Texte::Exposant(g) => format!("^{}^", montrer(&g.textes)),
        Texte::Indice(g) => format!("~{}~", montrer(&g.textes)),
        Texte::RetourLigne(_) => "⏎".to_string(),
        Texte::AppelNote(appel) => format!("[→{}]", appel.note),
        autre => format!("{autre:?}"),
    };
    textes.iter().map(en_texte).collect()
}

#[test]
fn chaque_livre_de_test_donne_le_resultat_attendu() {
    let racine = dossier_des_livres();
    let attendus = racine.join("attendus");
    let accepter = std::env::var_os("LIBRIFIX_ACCEPT").is_some();
    let mut noms: Vec<String> = fs::read_dir(&racine)
        .unwrap()
        .map(|entree| entree.unwrap())
        .filter(|entree| entree.path().is_dir() && entree.path() != attendus)
        .map(|entree| entree.file_name().into_string().unwrap())
        .collect();
    noms.sort();
    assert!(noms.len() > 20, "{noms:?}");
    let mut differents = Vec::new();
    for nom in &noms {
        let obtenu = decrire(nom);
        // Une remise de texte serait un défaut de `reader` (SIG-12).
        for code in ["cette ligne manquait", "cette ligne manque"] {
            assert!(!obtenu.contains(code), "{nom} :\n{obtenu}");
        }
        let fichier = attendus.join(format!("{nom}.txt"));
        if accepter {
            fs::create_dir_all(&attendus).unwrap();
            fs::write(&fichier, obtenu).unwrap();
            continue;
        }
        let attendu = fs::read_to_string(&fichier).unwrap_or_default();
        if attendu != obtenu {
            let mut lignes = attendu.lines().zip(obtenu.lines()).enumerate();
            let premiere = lignes.find(|(_, (avant, apres))| avant != apres);
            differents.push(format!("{nom} : {premiere:#?}"));
        }
    }
    assert!(
        differents.is_empty(),
        "{}\n\nSi c'est voulu : LIBRIFIX_ACCEPT=1 cargo test --test livres",
        differents.join("\n")
    );
}
