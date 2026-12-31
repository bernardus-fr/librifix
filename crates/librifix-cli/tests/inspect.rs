//! Lance la vraie commande `librifix`, comme le ferait un utilisateur.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use librifix_contrat::livre::{Contenu, Livre, Partie, Texte};
use librifix_contrat::signalement::Signalement;
use librifix_core::reperes::retrouver;
use serde_json::Value;

/// Ce que la commande a répondu.
struct Reponse {
    code: i32,
    sortie: String,
    erreurs: String,
}

/// Lance `librifix` en français, sans les préférences de la machine.
fn librifix(arguments: &[&str]) -> Reponse {
    librifix_avec(&dossier_vide("sans-preferences"), arguments)
}

fn librifix_avec(preferences: &Path, arguments: &[&str]) -> Reponse {
    let reponse = Command::new(env!("CARGO_BIN_EXE_librifix"))
        .args(["--ui-lang", "fr"])
        .args(arguments)
        .env("LIBRIFIX_CONFIG_DIR", preferences)
        .output()
        .unwrap();
    let texte = |octets| String::from_utf8(octets).unwrap();
    Reponse {
        code: reponse.status.code().unwrap(),
        sortie: texte(reponse.stdout),
        erreurs: texte(reponse.stderr),
    }
}

fn dossier_vide(nom: &str) -> PathBuf {
    let dossier = Path::new(env!("CARGO_TARGET_TMPDIR")).join(nom);
    fs::create_dir_all(&dossier).unwrap();
    dossier
}

/// Crée un dossier qui contient ces fichiers.
fn dossier(nom: &str, fichiers: &[(&str, &[u8])]) -> String {
    let dossier = Path::new(env!("CARGO_TARGET_TMPDIR")).join(nom);
    let _ = fs::remove_dir_all(&dossier);
    for (fichier, contenu) in fichiers {
        let fichier = dossier.join(fichier);
        fs::create_dir_all(fichier.parent().unwrap()).unwrap();
        fs::write(fichier, contenu).unwrap();
    }
    dossier.to_str().unwrap().to_string()
}

/// Rend le chemin d'un livre de test du dépôt.
fn livre_de_test(nom: &str) -> String {
    let depot = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let dossier = depot.join("tests").join("livres").join(nom);
    dossier.to_str().unwrap().to_string()
}

fn messages(reponse: &Reponse) -> Vec<Value> {
    let lignes = reponse.sortie.lines();
    lignes.map(|l| serde_json::from_str(l).unwrap()).collect()
}

fn lire_livre(dossier: &str) -> Livre {
    let reponse = librifix(&["inspect", dossier, "--json"]);
    assert_eq!(reponse.code, 0, "{}{}", reponse.sortie, reponse.erreurs);
    let messages = messages(&reponse);
    let livre = messages.iter().find(|m| m["type"] == "book").unwrap();
    serde_json::from_value(livre["book"].clone()).unwrap()
}

#[test]
fn la_commande_affiche_sa_version_et_son_aide() {
    let version = librifix(&["--version"]);
    assert_eq!(
        (version.code, version.sortie.as_str()),
        (0, concat!("librifix ", env!("CARGO_PKG_VERSION"), "\n"))
    );
    for arguments in [&[][..], &["--help"]] {
        let aide = librifix(arguments);
        assert_eq!(aide.code, 0);
        assert!(
            aide.sortie.contains("Utilisation : librifix"),
            "{}",
            aide.sortie
        );
    }
    let aide = librifix(&["inspect", "--help"]);
    assert!(aide.sortie.contains("--set"), "{}", aide.sortie);
    // `help` répond exactement comme `--help` (CMD-17).
    assert_eq!(librifix(&["help", "inspect"]).sortie, aide.sortie);
    assert_eq!(librifix(&["help"]).sortie, librifix(&["--help"]).sortie);
    let inconnue = librifix(&["help", "rien"]);
    assert_eq!(inconnue.code, 2);
    assert!(inconnue.erreurs.contains("« rien » n'est pas reconnu"));
}

/// Le critère de fin de l'étape 1.
#[test]
fn cnv_5_le_meme_livre_ecrit_dans_trois_conventions() {
    let livres =
        ["crochets", "accolades", "parentheses"].map(|nom| lire_livre(&livre_de_test(nom)));
    assert_eq!(livres[0].parties[1].notes.len(), 150);
    assert_eq!(livres[0], livres[1]);
    assert_eq!(livres[0], livres[2]);
    // Et les notes sont bien appelées : 1, 2, 1 à nouveau, puis 150.
    let blocs = format!("{:?}", livres[0].parties[1].blocs);
    assert_eq!(blocs.matches("AppelNote(").count(), 4);
}

/// Rend les mots d'un texte du livre, comme ils étaient écrits dans les sources.
fn mots(partie: &Partie, textes: &[Texte], mots: &mut String) {
    for texte in textes {
        match texte {
            Texte::Brut(t) => mots.push_str(&t.texte),
            Texte::Italique(g) | Texte::Gras(g) => self::mots(partie, &g.textes, mots),
            Texte::AppelNote(appel) => {
                let note = partie.notes.iter().find(|n| n.id == appel.note).unwrap();
                mots.push_str(&format!("[{}]", note.marque));
            }
            autre => panic!("texte inattendu : {autre:?}"),
        }
    }
}

#[test]
fn sig_2_aucun_mot_n_est_perdu() {
    let dossier = livre_de_test("crochets");
    let livre = lire_livre(&dossier);
    let partie = &livre.parties[1];
    let blocs = |blocs: &[librifix_contrat::livre::Bloc], lus: &mut String| {
        for bloc in blocs {
            match &bloc.contenu {
                Contenu::Paragraphe(p) => mots(partie, &p.textes, lus),
                Contenu::Intertitre(t) => mots(partie, &t.textes, lus),
                Contenu::Separateur(_) => {}
                autre => panic!("bloc inattendu : {autre:?}"),
            }
            lus.push('\n');
        }
    };
    let mut texte = String::new();
    mots(partie, &partie.titre, &mut texte);
    texte.push('\n');
    blocs(&partie.blocs, &mut texte);
    let mut notes = String::new();
    mots(partie, &partie.titre_notes, &mut notes);
    for note in &partie.notes {
        notes.push_str(&format!("\n[{}] ", note.marque));
        blocs(&note.blocs, &mut notes);
    }
    for (fichier, lus) in [("chapitre1.txt", texte), ("notes_chapitre1.txt", notes)] {
        // Les signes de la convention ne sont pas des mots.
        let source = fs::read_to_string(Path::new(&dossier).join(fichier)).unwrap();
        let source = source.replace('*', "");
        // Dans l'ordre et avec les répétitions : un « de » perdu parmi mille se voit.
        let source: Vec<&str> = source.split_whitespace().collect();
        let lus: Vec<&str> = lus.split_whitespace().collect();
        assert_eq!(source, lus, "{fichier}");
    }
}

#[test]
fn cmd_10_inspect_montre_ce_qui_est_compris() {
    let reponse = librifix(&["inspect", &livre_de_test("crochets")]);
    assert_eq!(reponse.code, 0);
    let attendus = [
        "Livre compris : 2 parties, 4 paragraphes, 1 intertitre, 150 notes",
        "À vérifier (148)",
        "chapitre1.txt:5  intertitre deviné, niveau 2 : « Les années d'école »",
        "… et 144 de plus",
    ];
    for attendu in attendus {
        assert!(
            reponse.sortie.contains(attendu),
            "{attendu}\n{}",
            reponse.sortie
        );
    }
    assert_eq!(reponse.erreurs, "", "CMD-2 : rien d'autre que le résultat");
}

#[test]
fn sig_5_verbose_montre_tout_et_quiet_presque_rien() {
    let livre = livre_de_test("crochets");
    let complet = librifix(&["inspect", &livre, "--verbose"]);
    assert_eq!(complet.sortie.matches("jamais appelée").count(), 147);
    assert!(
        complet.erreurs.contains("étape terminée module=reader"),
        "{}",
        complet.erreurs
    );
    for quiet in ["--quiet", "-q"] {
        assert_eq!(librifix(&["inspect", &livre, quiet]).sortie.trim(), "");
    }
    assert_eq!(librifix(&["inspect", &livre, "-v"]).sortie, complet.sortie);
}

/// Un livre dont la structure vient de dossiers, avec une décision de chaque sorte.
fn livre_a_decisions(nom: &str) -> String {
    let long = "Un paragraphe assez long pour ne pas être pris pour un titre, avec un secret[1].";
    let chapitre = format!("Enfance\n\n## Un\n\nDeux\n{long}\n\ncarte.png\n\nNotes\n[1] Une.\n");
    dossier(
        nom,
        &[
            ("textes/partie1/chapitre1.txt", chapitre.as_bytes()),
            ("textes/partie1/carte.png", b"1"),
            ("textes/partie2/chapitre1.txt", b"Guerre[1]\n\nTexte."),
            ("textes/partie2/notes chapitre 1.txt", b"[1] Autre."),
            (
                "index.txt",
                "Partie 1\n  Enfance\n    Deux\n  Rien".as_bytes(),
            ),
        ],
    )
}

#[test]
fn qua_7_debug_montre_chaque_decision_et_sa_raison() {
    let livre = livre_a_decisions("logs-decisions");
    let reponse = librifix(&["inspect", &livre, "-d"]);
    assert_eq!(reponse.code, 0, "{}", reponse.erreurs);
    // Chaque ligne attendue : son niveau, sa phrase, puis des valeurs.
    let attendus: [(&str, &str, &[&str]); 19] = [
        (
            "DEBUG",
            "librifix lancé",
            &["version=", "systeme=", "langue=\"fr\""],
        ),
        ("INFO", "dossier ouvert", &["etapes=2"]),
        (
            "DEBUG",
            "fichier lu",
            &["chapitre1.txt", "encodage=\"unicode\""],
        ),
        ("DEBUG", "fichier transmis ou laissé", &["carte.png"]),
        ("INFO", "textes lus", &["fichiers=4", "nom=import"]),
        (
            "DEBUG",
            "dossier lu",
            &["dossier=\"textes\"", "effet=\"rangement\""],
        ),
        (
            "DEBUG",
            "dossier lu",
            &["textes/partie1", "effet=\"division\"", "numero=1"],
        ),
        (
            "DEBUG",
            "fichier reconnu",
            &["index.txt", "role=\"table des matières\""],
        ),
        (
            "DEBUG",
            "fichier reconnu",
            &[
                "role=\"texte\"",
                "partie=Chapitre",
                "division=\"textes/partie2\"",
            ],
        ),
        (
            "DEBUG",
            "notes jointes",
            &[
                "partie2/notes chapitre 1.txt",
                "texte=\"textes/partie2/chapitre1.txt\"",
            ],
        ),
        (
            "DEBUG",
            "ordre des divisions",
            &["nombre=2", "critere=\"numéros\""],
        ),
        (
            "DEBUG",
            "notes cherchées à la fin du texte",
            &["ligne=11", "appelees=1", "lues=true"],
        ),
        (
            "DEBUG",
            "ligne de la table lue",
            &["texte=\"Rien\"", "effet=\"introuvable\""],
        ),
        ("DEBUG", "habitudes du livre", &["niveaux="]),
        (
            "DEBUG",
            "structure choisie",
            &["source=\"dossiers et table des matières\""],
        ),
        (
            "DEBUG",
            "division trouvée dans la table",
            &["dossier=\"textes/partie1\"", "titre=\"Partie 1\""],
        ),
        (
            "DEBUG",
            "titres trouvés",
            &["3:h2 (signe)", "5:h2 (table des matières)"],
        ),
        (
            "DEBUG",
            "images trouvées",
            &["8:textes/partie1/carte.png", "nom=reader"],
        ),
        (
            "DEBUG",
            "partie lue",
            &["partie1/chapitre1.txt", "notes=1", "appelees=1"],
        ),
    ];
    for (niveau, phrase, valeurs) in attendus {
        let trouve = reponse.erreurs.lines().any(|ligne| {
            ligne.trim_start().starts_with(niveau)
                && ligne.contains(phrase)
                && valeurs.iter().all(|valeur| ligne.contains(valeur))
        });
        assert!(trouve, "{phrase} {valeurs:?} :\n{}", reponse.erreurs);
    }
    let fin = "étape terminée module=reader";
    let fin = reponse.erreurs.lines().find(|l| l.contains(fin)).unwrap();
    assert!(fin.contains("parties=4 notes=2"), "{fin}");
}

#[test]
fn qua_7_un_log_ne_dit_pas_lues_pour_des_notes_laissees_dans_le_texte() {
    let fichiers: [(&str, &[u8]); 2] = [
        ("chapitre1.txt", b"Un\n\nTexte[1].\n\nNotes\n[1] Ici."),
        ("notes chapitre 1.txt", b"[1] Ailleurs."),
    ];
    let reponse = librifix(&["inspect", &dossier("logs-notes", &fichiers), "-d"]);
    let mut logs = reponse.erreurs.lines();
    let log = logs
        .find(|ligne| ligne.contains("notes cherchées"))
        .unwrap();
    assert!(log.contains("fichier_a_part=true lues=false"), "{log}");
}

#[test]
fn qua_7_les_logs_disent_si_une_partie_est_coupee() {
    let coupee = "Un\n\nChapitre 1\n\na[1]\n\nChapitre 2\n\nb[2]\n\nNotes\n[1] c\n[2] d";
    let liste = "Deux\n\nChapitre 3\nChapitre 4";
    let fichiers: [(&str, &[u8]); 2] = [
        ("partie1.txt", coupee.as_bytes()),
        ("partie2.txt", liste.as_bytes()),
    ];
    let reponse = librifix(&["inspect", &dossier("logs-coupe", &fichiers), "-d"]);
    // Et de quelle façon ses notes sont réparties (NOT-12).
    let mut logs = reponse.erreurs.lines();
    let log = logs
        .find(|ligne| ligne.contains("notes réparties"))
        .unwrap();
    assert!(log.contains("methode=\"numéros\" parties=2"), "{log}");
    for (fichier, coupe) in [
        ("partie1.txt", "coupe=true"),
        ("partie2.txt", "coupe=false"),
    ] {
        let mut logs = reponse.erreurs.lines();
        let log = logs.find(|l| l.contains("chapitres cherchés") && l.contains(fichier));
        assert!(log.unwrap().contains(coupe), "{}", reponse.erreurs);
    }
}

#[test]
fn qua_7_les_logs_restent_a_leur_place() {
    let livre = livre_a_decisions("logs-a-leur-place");
    let logs = |option: &str| {
        let reponse = librifix(&["inspect", &livre, option]);
        // Les logs ne se mélangent jamais au résultat (CMD-2).
        assert!(!reponse.sortie.contains("DEBUG") && !reponse.sortie.contains("INFO "));
        reponse.erreurs
    };
    assert!(!logs("-v").contains("DEBUG"));
    assert!(logs("-v").contains("INFO"));
    assert!(!logs("-q").contains("INFO"));
    // Le texte du livre n'y est jamais, même avec `--debug`.
    assert!(!logs("--debug").contains("secret"));
    let json = librifix(&["inspect", &livre, "--json", "-d"]);
    assert!(json.erreurs.contains("DEBUG"));
    messages(&json);
}

/// Un livre avec un doute de chaque sujet, dans le désordre.
fn livre_douteux(nom: &str) -> String {
    let long = "Un paragraphe assez long pour ne pas être pris pour un titre, avec plusieurs mots.";
    let notes = "Notes\n[1] Un.\n[2] Deux.\n[3] Trois.\n[4] Quatre.\n[5] Cinq.\n[6] Six.";
    let texte = format!("Enfance[1]\n\nLondres\n{long}\n\ncarte.png: Londres\n\n{notes}");
    let table = "Partie 1\n  Enfance\nPartie 2\n  École\n  Guerre";
    dossier(
        nom,
        &[
            ("partie1/chapitre1.txt", texte.as_bytes()),
            ("partie1/chapitre2.txt", "École".as_bytes()),
            ("partie2/chapitre1.txt", b"Guerre"),
            ("brouillon.txt", b"x"),
            ("index.txt", table.as_bytes()),
        ],
    )
}

#[test]
fn cmd_19_issues_liste_les_doutes_et_leurs_reponses() {
    let livre = livre_douteux("doutes");
    let reponse = librifix(&["inspect", &livre, "--issues"]);
    assert_eq!(reponse.code, 1);
    let attendu = "\
5 questions sur ce livre, dont 1 qui bloque

Ce qui manque
  1. partie1/chapitre1.txt:6  image « carte.png » introuvable, la ligne est restée dans le texte
       a) laisser dans le texte
       b) retirer cette ligne du livre
       Ou, dans tes fichiers : ajoute l'image à côté du texte, ou corrige son nom dans cette ligne

La structure du livre
  2. [bloque] brouillon.txt  nom de fichier non reconnu
       a) choisir la partie du livre qui convient : à écrire après deux points, comme a:chapitre 3
       b) laisser hors du livre
       Ou, dans tes fichiers : renomme-le, par exemple « chapitre 3.txt », ou ajoute-le à la liste \
« ignore » du module import
  3. partie1/chapitre2.txt  index.txt place ce texte sous « Partie 2 », mais il est rangé ailleurs
       a) suivre les fichiers
       b) suivre index.txt
       Ou, dans tes fichiers : déplace le texte, ou corrige index.txt

Les notes
  4. 5 cas semblables
     4.1  partie1/chapitre1.txt:10  note 2 jamais appelée
     4.2  partie1/chapitre1.txt:11  note 3 jamais appelée
     4.3  partie1/chapitre1.txt:12  note 4 jamais appelée
     … et 2 de plus (--verbose pour les voir)
       a) garder la note
       b) retirer la note du livre (bientôt possible)
       Ou, dans tes fichiers : ajoute son appel dans le texte, ou retire la note

Le texte
  5. partie1/chapitre1.txt:3  intertitre deviné, niveau 2 : « Londres »
       a) c'est un titre
       b) c'est un paragraphe ordinaire
       Ou, dans tes fichiers : mets « ## » devant un titre. Pour un paragraphe, sépare-le du suivant \
par une ligne vide
";
    let (liste, fin) = reponse.sortie.split_once("\nPour répondre").unwrap();
    assert_eq!(liste, attendu);
    // Rien n'est promis qui ne marche pas.
    assert!(fin.contains("Rien n'est enregistré"));

    let complet = librifix(&["inspect", &livre, "--issues", "-v"]).sortie;
    assert_eq!(complet.matches("jamais appelée").count(), 5);
    let bloquants = librifix(&["inspect", &livre, "--issues", "-q"]).sortie;
    assert!(bloquants.starts_with("1 question sur ce livre, dont 1 qui bloque"));
    assert!(!bloquants.contains("carte.png"));
    // L'affichage ordinaire dit comment régler ce qui bloque, et où voir le reste.
    let ordinaire = librifix(&["inspect", &livre]).sortie;
    assert!(
        ordinaire.contains("non reconnu\n    → renomme-le"),
        "{ordinaire}"
    );
    assert!(ordinaire.contains("Ajoute --issues"));
}

#[test]
fn cmd_21_des_reponses_changent_la_lecture_sans_toucher_aux_sources() {
    let livre = livre_douteux("repondre");
    let index = Path::new(&livre).join("index.txt");
    let avant = fs::read(&index).unwrap();
    // Chaque réponse porte sur la liste obtenue avec les précédentes : une fois l'image
    // réglée, le brouillon est la première question.
    let reponse = librifix(&[
        "inspect",
        &livre,
        "--answer",
        "1=b",
        "--answer",
        "1=a:épilogue",
        "--answer",
        "1=b",
    ]);
    assert_eq!(reponse.code, 0, "{}{}", reponse.sortie, reponse.erreurs);
    for attendu in [
        "epilogue",
        "part-2/chapter-2",
        "Tes réponses (3)",
        "introuvable, la ligne est restée dans le texte\n    → retirer cette ligne du livre",
        "→ choisir la partie du livre qui convient : épilogue",
        "→ suivre index.txt",
    ] {
        assert!(
            reponse.sortie.contains(attendu),
            "{attendu} :\n{}",
            reponse.sortie
        );
    }
    assert!(!reponse.sortie.contains("À régler"));
    assert_eq!(fs::read(&index).unwrap(), avant);
    assert_eq!(fs::read_dir(&livre).unwrap().count(), 4);

    // Le livre sans doute garde la trace des réponses, même dans la liste et en JSON.
    let seule = dossier("repondre-seule", &[("chapitre1.txt", b"Un\n\na.png")]);
    let liste = librifix(&["inspect", &seule, "--issues", "--answer", "1=a"]).sortie;
    assert!(liste.starts_with("Tes réponses (1)"), "{liste}");
    assert!(liste.contains("Aucune question"));
    let json = librifix(&["inspect", &seule, "--issues", "--json", "--answer", "1=b"]);
    let messages = messages(&json);
    assert_eq!(messages[0]["type"], "report");
    assert_eq!(messages[0]["answer"]["code"], "remove-line");
    assert_eq!(messages.len(), 2);
}

#[test]
fn cmd_20_les_consequences_sont_montrees_avant_de_choisir() {
    let livre = livre_douteux("apercu");
    let reponse = librifix(&["inspect", &livre, "--preview", "3"]);
    assert_eq!(reponse.code, 1);
    let attendu = "\
La structure du livre
  3. partie1/chapitre2.txt  index.txt place ce texte sous « Partie 2 », mais il est rangé ailleurs
       a) suivre les fichiers
            · le livre ne change pas
            · reste 4 questions
       b) suivre index.txt
            · « École » : de « Partie 1 » à « Partie 2 »
            · reste 4 questions
       Ou, dans tes fichiers : déplace le texte, ou corrige index.txt

Rien n'est encore choisi. Pour répondre, remplace --preview par --answer, comme --answer 3=b.
";
    assert_eq!(reponse.sortie, attendu);
    // Ce qui est annoncé est bien ce qui arrive.
    let choisi = librifix(&["inspect", &livre, "--answer", "3=b"]).sortie;
    assert!(choisi.contains("part-2/chapter-2  École"), "{choisi}");
    let reste = librifix(&["inspect", &livre, "--answer", "3=b", "--issues"]).sortie;
    assert!(reste.contains("4 questions"), "{reste}");

    // Un bloquant réglé, avec le texte qu'une réponse demande.
    let reponse = librifix(&["inspect", &livre, "--preview", "2=a:épilogue"]).sortie;
    for attendu in ["· entre dans le livre : « x »", "· plus rien ne bloque"] {
        assert_eq!(
            reponse.matches(attendu).count(),
            1,
            "{attendu} :\n{reponse}"
        );
    }
    // Un seul cas d'un groupe, après une autre réponse.
    let reponse = librifix(&["inspect", &livre, "--answer", "1=b", "--preview", "3.2"]).sortie;
    assert!(reponse.starts_with("Tes réponses (1)"), "{reponse}");
    assert!(reponse.contains("note 3 jamais") && !reponse.contains("note 2 jamais"));
    assert!(reponse.ends_with("comme --answer 3.2=b.\n"), "{reponse}");
    let ligne = librifix(&["inspect", &livre, "--preview", "1"]).sortie;
    assert!(
        ligne.contains(
            "· le texte ou les notes changent : « Enfance »\n            · -1 paragraphe"
        ),
        "{ligne}"
    );
}

#[test]
fn cmd_20_l_apercu_tient_compte_des_reponses_deja_donnees() {
    let livre = livre_douteux("apercu-suite");
    let voir = |arguments: &[&str]| {
        let mut commande = vec!["inspect", livre.as_str(), "--json"];
        commande.extend(arguments);
        messages(&librifix(&commande)).remove(0)
    };
    assert_eq!(voir(&["--preview", "3=b"])["left"], 4);
    let suite = voir(&["--answer", "1=b", "--preview", "2=b"]);
    assert_eq!(
        (&suite["left"], &suite["new"]),
        (&3.into(), &Value::Array(vec![]))
    );
}

#[test]
fn cmd_20_une_liste_courte_est_montree_en_entier() {
    // Quatre chapitres, dont un a une note.
    let livre = dossier(
        "apercu-liste",
        &[
            ("chapitre1.txt", b"A[1]\n\nNotes\n[1] Une."),
            ("chapitre2.txt", b"B"),
            ("chapitre3.txt", b"C"),
            ("chapitre4.txt", b"D"),
            ("index.txt", "Les débuts\nA\nB\nC\nD".as_bytes()),
        ],
    );
    let reponse = librifix(&["inspect", &livre, "--preview", "1"]).sortie;
    let attendu = "· « A », « B », « C », « D » : dans « Les débuts », avec 1 note\n";
    assert!(reponse.contains(attendu), "{reponse}");
}

#[test]
fn cmd_20_un_doute_qui_apparait_est_annonce() {
    let fichiers: Vec<(String, String)> = ["La fin", "Les débuts"]
        .iter()
        .flat_map(|dossier| (1..=6).map(move |n| (dossier, n)))
        .map(|(dossier, n)| {
            (
                format!("{dossier}/chapitre{n}.txt"),
                format!("{dossier} {n}"),
            )
        })
        .collect();
    let fichiers: Vec<(&str, &[u8])> = fichiers
        .iter()
        .map(|(nom, texte)| (nom.as_str(), texte.as_bytes()))
        .collect();
    let livre = dossier("apercu-dossiers", &fichiers);
    let reponse = librifix(&["inspect", &livre, "--preview", "1=a"]).sortie;
    for attendu in [
        "· entre dans le livre : « La fin », « Les débuts », « Les débuts 1 » et 5 de plus",
        "· « La fin 1 », « La fin 2 », « La fin 3 » et 3 de plus : dans « La fin »",
        "· 5 autres doutes disparaissent",
        "· 2 doutes apparaissent :\n                La fin  rien ne dit où placer ce dossier",
    ] {
        assert!(reponse.contains(attendu), "{attendu} :\n{reponse}");
    }
    let tout = librifix(&["inspect", &livre, "--preview", "1=a", "-v"]).sortie;
    assert!(tout.contains("« La fin 6 » : dans"), "{tout}");
}

#[test]
fn cmd_20_l_apercu_en_json_et_ses_erreurs() {
    let livre = livre_douteux("apercu-json");
    let messages = messages(&librifix(&["inspect", &livre, "--preview", "3", "--json"]));
    assert_eq!(messages.len(), 3);
    assert_eq!(messages[1]["answer"], "follow-contents");
    let changement = &messages[1]["changes"][0];
    assert_eq!(changement["change"], "moved");
    assert_eq!(changement["parts"][0], "part-2/chapter-2");
    assert_eq!(
        (&changement["from"], &changement["to"]),
        (&"part-1".into(), &"part-2".into())
    );
    assert_eq!(messages[1]["left"], 4);
    for (voulue, attendu) in [
        ("9", "n'existe pas"),
        ("3=", "mal écrit"),
        ("3=z", "n'a pas cette réponse"),
        ("4=b", "ne sait pas encore"),
    ] {
        let reponse = librifix(&["inspect", &livre, "--preview", voulue]);
        assert_eq!(reponse.code, 2);
        assert!(reponse.erreurs.contains(attendu), "{}", reponse.erreurs);
    }
    assert_eq!(
        librifix(&["inspect", &livre, "--preview", "3", "--issues"]).code,
        2
    );
}

#[test]
fn cmd_21_un_fichier_illisible_peut_etre_laisse_de_cote() {
    let fichiers: [(&str, &[u8]); 2] = [("chapitre1.txt", b"Un"), ("vieux.txt", b"\x81\x00\x9d")];
    let livre = dossier("repondre-illisible", &fichiers);
    assert_eq!(librifix(&["inspect", &livre]).code, 1);
    let reponse = librifix(&["inspect", &livre, "--answer", "1=a"]);
    assert_eq!(reponse.code, 0, "{}", reponse.sortie);
    assert!(
        reponse.sortie.contains("chapter-1  Un"),
        "{}",
        reponse.sortie
    );
    assert!(reponse.sortie.contains("→ laisser hors du livre"));
    // Une réponse donnée est montrée une fois, pas aussi dans les informations.
    assert!(!reponse.sortie.contains("Info ("), "{}", reponse.sortie);
    // Un deuxième fichier illisible garde sa question.
    fs::write(Path::new(&livre).join("vieux2.txt"), b"\x81\x00\x9d").unwrap();
    let reponse = librifix(&["inspect", &livre, "--answer", "1.1=a"]);
    assert_eq!(reponse.code, 1);
    assert!(
        reponse.sortie.contains("À régler (1)"),
        "{}",
        reponse.sortie
    );
}

#[test]
fn prj_2_un_projet_sans_sources_dit_ou_mettre_les_textes() {
    let projet = dossier(
        "sans-sources",
        &[("librifix.toml", b"[book]\ntitle = \"a\"")],
    );
    let reponse = librifix(&["inspect", &projet]);
    assert_eq!(reponse.code, 1);
    let attendu = "les textes sont dans le dossier « sources »";
    assert!(reponse.erreurs.contains(attendu), "{}", reponse.erreurs);
}

#[test]
fn cmd_21_une_mauvaise_reponse_est_expliquee() {
    let livre = livre_douteux("repondre-mal");
    for (ecrite, attendu) in [
        ("zut", "« zut » est mal écrit"),
        ("9=a", "n'existe pas. Il y en a 5"),
        ("1=z", "n'a pas cette réponse"),
        ("2=a", "demande un texte"),
        ("1=a:x", "ne prend pas de texte"),
        ("4=b", "ne sait pas encore"),
    ] {
        let reponse = librifix(&["inspect", &livre, "--answer", ecrite]);
        assert_eq!((reponse.code, reponse.sortie.as_str()), (2, ""), "{ecrite}");
        assert!(reponse.erreurs.contains(attendu), "{}", reponse.erreurs);
    }
    // Un nom que Librifix ne connaît pas ne règle rien, et c'est dit.
    let reponse = librifix(&["inspect", &livre, "--answer", "2=a:n'importe quoi"]);
    assert_eq!(reponse.code, 1);
    assert!(reponse.sortie.contains("ta réponse n'a rien changé"));
    let json = librifix(&["inspect", &livre, "--answer", "9=a", "--json"]);
    assert_eq!(messages(&json)[0]["code"], "reply-no-question");
}

// Conventions

/// Un dossier de configuration à part, avec ces conventions.
fn configuration(nom: &str, conventions: &[(&str, &str)]) -> PathBuf {
    let fichiers: Vec<(String, &str)> = conventions
        .iter()
        .map(|(nom, toml)| (format!("conventions/{nom}.toml"), *toml))
        .collect();
    let fichiers: Vec<(&str, &[u8])> = fichiers
        .iter()
        .map(|(nom, toml)| (nom.as_str(), toml.as_bytes()))
        .collect();
    PathBuf::from(dossier(nom, &fichiers))
}

#[test]
fn cmd_22_les_conventions_sont_listees() {
    let vide = configuration("convention-vide", &[]);
    let liste = librifix_avec(&vide, &["convention", "list"]);
    assert_eq!(liste.code, 0);
    for attendu in [
        "  braces       reprend librifix\n",
        "  file-names\n",
        "  librifix     reprend file-names, utilisée si tu n'en choisis pas\n",
        "  parentheses  reprend librifix\n",
        "Tu n'as pas encore de convention",
    ] {
        assert!(
            liste.sortie.contains(attendu),
            "{attendu} :\n{}",
            liste.sortie
        );
    }
    let tiennes = configuration(
        "convention-liste",
        &[
            ("à-moi", "base = \"braces\""),
            ("cassee", "base ="),
            ("braces", "base = \"librifix\""),
        ],
    );
    fs::write(tiennes.join("conventions/lisez-moi.txt"), "x").unwrap();
    let preferences = "[options.reader]\nconvention = \"à-moi\"";
    fs::write(tiennes.join("config.toml"), preferences).unwrap();
    let liste = librifix_avec(&tiennes, &["convention", "list"]).sortie;
    let (_, siennes) = liste.split_once("Tes conventions, dans ").unwrap();
    let lignes: Vec<&str> = siennes.lines().skip(1).collect();
    assert_eq!(lignes.len(), 3, "{siennes}");
    assert!(lignes[0].contains("remplace celle de Librifix"));
    assert!(lignes[1].contains("cassee.toml:1  fichier de réglages mal écrit"));
    assert!(
        lignes[2].ends_with("à-moi        reprend braces, utilisée si tu n'en choisis pas"),
        "{}",
        lignes[2]
    );
    let messages = messages(&librifix_avec(&tiennes, &["convention", "list", "--json"]));
    assert_eq!(messages.len(), 8);
    assert_eq!(messages[4]["replaces"], true);
}

#[test]
fn cmd_22_show_dit_d_ou_vient_chaque_reglage() {
    let toml =
        "base = \"braces\"\n[notes]\nreference = [\"<{n}>\"]\n[files]\nchapter = [\"épisode {n}\"]";
    let dossier = configuration("convention-montrer", &[("sienne", toml)]);
    let montre = librifix_avec(&dossier, &["convention", "show", "sienne"]).sortie;
    let titres: Vec<&str> = montre
        .lines()
        .filter(|l| !l.starts_with(' ') && l.contains("ar ") || l.starts_with("Repris"))
        .collect();
    let attendus = [
        "Défini par sienne",
        "Repris de braces",
        "Repris de librifix",
        "Repris de file-names",
    ];
    assert_eq!(titres, attendus);
    let (sienne, reste) = montre.split_once("\n\n").unwrap();
    assert!(
        sienne.contains("  [notes]\n  reference = [\"<{n}>\"]"),
        "{sienne}"
    );
    assert!(
        sienne.contains("[\"épisode {n}\", \"chapitre {n}\""),
        "{sienne}"
    );
    assert!(
        sienne.ends_with("  reference = [\"<{n}>\"]")
            && sienne.contains("(en plus de ceux de sa base)")
    );
    // Ce qu'elle remplace n'est plus montré ailleurs, le reste l'est.
    assert_eq!(montre.matches("  reference = ").count(), 1);
    assert!(
        reste.starts_with("Repris de braces\n  [notes]\n  start = [\"{{n}} {text}\""),
        "{reste}"
    );
    assert!(montre.ends_with("Ajoute -v pour voir les listes en entier.\n"));
    assert_eq!(montre.matches("(en plus de ceux de sa base)").count(), 1);
    // Celle de l'utilisateur passe avant celle de Librifix qui a le même nom.
    let toml = "base = \"parentheses\"\n[text]\nhtml = true";
    let remplacee = configuration("convention-remplacee", &[("braces", toml)]);
    let remplacee = librifix_avec(&remplacee, &["convention", "show", "braces"]).sortie;
    assert!(
        remplacee
            .starts_with("Défini par braces\n  [text]\n  html = true\n\nRepris de parentheses"),
        "{remplacee}"
    );
    // Sans base, tout le reste vient quand même de celle par défaut.
    let seule = configuration("convention-seule", &[("seule", "base = \"file-names\"")]);
    let seule = librifix_avec(&seule, &["convention", "show", "seule"]).sortie;
    assert!(
        seule.find("Repris de file-names") < seule.find("Repris de librifix"),
        "{seule}"
    );
    let entier = librifix_avec(&dossier, &["convention", "show", "sienne", "-v"]).sortie;
    assert!(entier.contains("\"глава {n}\"") && !entier.contains("de plus"));

    let messages = messages(&librifix_avec(
        &dossier,
        &["convention", "show", "sienne", "--json"],
    ));
    let reference = messages
        .iter()
        .find(|m| m["name"] == "notes.reference")
        .unwrap();
    assert_eq!(
        (&reference["from"], &reference["line"]),
        (&"sienne".into(), &3.into())
    );
}

#[test]
fn cmd_22_new_cree_un_fichier_court_et_n_ecrase_rien() {
    let dossier = configuration("convention-creer", &[]);
    let creer = |arguments: &[&str]| {
        let mut commande = vec!["convention", "new"];
        commande.extend(arguments);
        librifix_avec(&dossier, &commande)
    };
    let creee = creer(&["ma-convention", "--base", "braces"]);
    assert_eq!(creee.code, 0, "{}", creee.erreurs);
    let chemin = dossier.join("conventions").join("ma-convention.toml");
    assert!(creee.sortie.contains(&chemin.display().to_string()));
    assert!(
        creee
            .sortie
            .contains("--set reader.convention=ma-convention")
    );
    let ecrite = fs::read_to_string(&chemin).unwrap();
    assert!(ecrite.contains("name = \"ma-convention\"") && ecrite.contains("base = \"braces\""));
    assert!(ecrite.lines().count() < 40);
    // Telle quelle, elle est bien écrite et ne change rien.
    assert_eq!(
        librifix_avec(&dossier, &["convention", "check", "ma-convention"]).code,
        0
    );
    let montre = librifix_avec(&dossier, &["convention", "show", "ma-convention"]).sortie;
    assert!(
        montre.starts_with("Défini par ma-convention\n  rien"),
        "{montre}"
    );

    for (arguments, attendu) in [
        (&["ma-convention"][..], "« ma-convention » existe déjà"),
        (&["Ma-Convention"], "« ma-convention » existe déjà"),
        (&["braces"], "nom d'une convention fournie"),
        (&["LIBRIFIX"], "nom d'une convention fournie"),
        (&["../dehors"], "ne peut pas être un nom"),
        (&["deux mots"], "ne peut pas être un nom"),
        (&[""], "ne peut pas être un nom"),
        (&["autre", "--base", "brace"], "voulais-tu « braces » ?"),
    ] {
        let refus = creer(arguments);
        assert_eq!(
            (refus.code, refus.sortie.as_str()),
            (2, ""),
            "{arguments:?}"
        );
        assert!(
            refus.erreurs.contains(attendu),
            "{arguments:?} : {}",
            refus.erreurs
        );
    }
    assert_eq!(fs::read_to_string(&chemin).unwrap(), ecrite);
    assert_eq!(
        fs::read_dir(dossier.join("conventions")).unwrap().count(),
        1
    );
}

/// Les exemples du fichier créé doivent marcher une fois leur `#` retiré, dans chaque langue.
#[test]
fn cmd_22_les_exemples_du_fichier_cree_sont_justes() {
    for langue in ["fr", "en"] {
        let dossier = configuration(&format!("convention-exemples-{langue}"), &[]);
        let creee = Command::new(env!("CARGO_BIN_EXE_librifix"))
            .args(["--ui-lang", langue, "convention", "new", "essai"])
            .env("LIBRIFIX_CONFIG_DIR", &dossier)
            .output()
            .unwrap();
        assert!(creee.status.success());
        let chemin = dossier.join("conventions").join("essai.toml");
        let ecrite = fs::read_to_string(&chemin).unwrap();
        let active = |ligne: &str| match ligne.strip_prefix("# ") {
            Some(suite) if suite.starts_with('[') || suite.contains(" = [") => suite.to_string(),
            _ => ligne.to_string(),
        };
        let actives: Vec<String> = ecrite.lines().map(active).collect();
        fs::write(&chemin, actives.join("\n")).unwrap();
        let montre = librifix_avec(&dossier, &["convention", "show", "essai"]);
        assert_eq!(montre.code, 0, "{langue} : {}", montre.erreurs);
        let (definis, _) = montre.sortie.split_once("\n\n").unwrap();
        assert_eq!(definis.matches(" = [").count(), 7, "{langue} : {definis}");
    }
}

#[test]
fn cmd_22_check_explique_ce_qui_ne_va_pas() {
    let dossier = configuration(
        "convention-verifier",
        &[
            (
                "faute",
                "base = \"librifix\"\n[notes]\nrefrence = [\"<{n}>\"]",
            ),
            (
                "vide-de-sens",
                "base = \"librifix\"\n[notes]\n\nstart = [\"{nun}\"]",
            ),
            ("boucle", "base = \"boucle\""),
            ("orpheline", "base = \"absente\""),
            ("parentheses", "base = \"librifix\""),
        ],
    );
    let verifier = |nom: &str| librifix_avec(&dossier, &["convention", "check", nom]);
    for (nom, attendu) in [
        (
            "faute",
            "faute.toml:3  réglage « notes.refrence » inconnu, voulais-tu",
        ),
        ("vide-de-sens", "vide-de-sens.toml:4  motif « {nun} »"),
        ("boucle", "se reprennent l'un l'autre"),
        ("orpheline", "orpheline.toml:1  « absente » n'existe pas"),
        ("inconnue", "aucune convention ne s'appelle « inconnue »"),
    ] {
        let reponse = verifier(nom);
        assert_eq!(reponse.code, 2, "{nom} : {}", reponse.sortie);
        assert!(
            reponse.erreurs.contains(attendu),
            "{nom} : {}",
            reponse.erreurs
        );
    }
    // Une convention qui en cache une de Librifix est juste, mais c'est dit.
    let cachee = verifier("parentheses");
    assert_eq!(cachee.code, 0);
    assert!(cachee.sortie.contains("est bien écrite") && cachee.sortie.contains("la remplace"));
    assert_eq!(
        verifier("braces").sortie.trim(),
        "« braces » est bien écrite."
    );
}

#[test]
fn cmd_22_une_convention_se_verifie_sans_les_preferences() {
    // Des préférences mal choisies ne rendent pas une convention mauvaise.
    let dossier = configuration("convention-preferences", &[]);
    fs::create_dir_all(&dossier).unwrap();
    let preferences = "[options.reader.notes]\nplacement = \"nulle-part\"";
    fs::write(dossier.join("config.toml"), preferences).unwrap();
    assert_eq!(
        librifix_avec(&dossier, &["convention", "check", "braces"]).code,
        0
    );
}

#[test]
fn cmd_17_l_aide_des_conventions() {
    let aide = librifix(&["convention"]);
    assert_eq!(aide.code, 0);
    assert_eq!(aide.sortie, librifix(&["help", "convention"]).sortie);
    let nouvelle = librifix(&["help", "convention", "new"]).sortie;
    assert_eq!(nouvelle, librifix(&["convention", "new", "--help"]).sortie);
    assert!(nouvelle.contains("--base <NAME>"));
}

#[test]
fn cmd_19_un_livre_sans_doute_le_dit() {
    let livre = dossier("sans-doute", &[("chapitre1.txt", b"Un\n\nTexte.")]);
    let reponse = librifix(&["inspect", &livre, "--issues"]);
    assert_eq!(
        (reponse.code, reponse.sortie.trim()),
        (0, "Aucune question sur ce livre.")
    );
    assert_eq!(
        librifix(&["inspect", &livre, "--issues", "-q"])
            .sortie
            .trim(),
        ""
    );
    assert!(!librifix(&["inspect", &livre]).sortie.contains("--issues"));
}

#[test]
fn cmd_19_issues_en_json_donne_un_message_par_question() {
    let livre = livre_douteux("doutes-json");
    let messages = messages(&librifix(&["inspect", &livre, "--issues", "--json"]));
    let types: Vec<&Value> = messages.iter().map(|m| &m["type"]).collect();
    assert_eq!(types, ["issue", "issue", "issue", "issue", "issue", "end"]);
    let sujets: Vec<&Value> = messages[..5].iter().map(|m| &m["topic"]).collect();
    assert_eq!(
        sujets,
        ["missing", "structure", "structure", "notes", "text"]
    );
    assert_eq!(messages[1]["blocking"], true);
    assert_eq!(messages[1]["number"], 2);
    assert_eq!(messages[3]["reports"].as_array().unwrap().len(), 5);
    assert_eq!(
        messages[2]["reports"][0]["answers"][1]["code"],
        "follow-contents"
    );
}

/// Un livre entier relu après des changements : les vrais doutes de `reader` sont retrouvés.
#[test]
fn sig_11_les_questions_d_un_livre_sont_retrouvees() {
    let long = "Un paragraphe assez long pour ne pas être pris pour un titre, avec plusieurs mots.";
    let livre = |nom: &str, ajout: &str| {
        let texte = format!(
            "Titre\n\n{ajout}carte.png\n\nLondres\n{long}\n\ncarte.png\n\nParis\n{long}\n\n\
             Chapitre 4\n\nTexte."
        );
        let dossier = dossier(nom, &[("chapitre1.txt", texte.as_bytes())]);
        let reponse = librifix(&["inspect", &dossier, "--json"]);
        let mut doutes: Vec<Signalement> = Vec::new();
        for message in messages(&reponse) {
            if message["type"] == "report" && message["severity"] != "info" {
                doutes.push(serde_json::from_value(message).unwrap());
            }
        }
        assert_eq!(doutes.len(), 5);
        doutes
    };
    let avant = livre("retrouver-avant", "");
    let apres = livre("retrouver-apres", &format!("{long}\n\nEncore.\n\n"));
    let lignes = |doute: &Signalement| {
        let trouve = retrouver(&doute.id, &apres)?;
        assert_eq!(trouve.code, doute.code);
        Some(trouve.origine.ligne? - doute.origine.ligne?)
    };
    // Quatre lignes ajoutées. La première image a changé de voisine, et elle a une jumelle :
    // elle seule sera redemandée.
    let trouves: Vec<Option<u32>> = avant.iter().map(lignes).collect();
    assert_eq!(
        trouves.iter().filter(|t| **t == Some(4)).count(),
        4,
        "{trouves:?}"
    );
    let perdu = trouves.iter().position(Option::is_none).unwrap();
    assert_eq!(avant[perdu].code, "missing-image");
    // L'identifiant n'est montré à personne.
    let dossier = dossier("retrouver-montrer", &[("chapitre1.txt", b"T\n\na.png")]);
    let montre = librifix(&["inspect", &dossier, "--issues", "-v"]);
    assert!(!montre.sortie.contains("-1-1-1"));
}

#[test]
fn cmd_3_json_donne_un_message_par_ligne() {
    let reponse = librifix(&["--json", "inspect", &livre_de_test("crochets")]);
    let messages = messages(&reponse);
    assert_eq!(messages[0]["type"], "report");
    assert_eq!(messages[0]["code"], "guessed-subheading");
    assert_eq!(messages[0]["line"], 5);
    let fin = messages.last().unwrap();
    assert_eq!((&fin["type"], &fin["exit"]), (&"end".into(), &0.into()));
}

#[test]
fn cmd_4_un_probleme_bloquant_donne_le_code_1() {
    let livre = dossier(
        "bloquant",
        &[("chapitre1.txt", b"a\0b"), ("brouillon.txt", b"a")],
    );
    let reponse = librifix(&["inspect", &livre]);
    assert_eq!(reponse.code, 1);
    assert!(
        reponse.sortie.contains("À régler (1)"),
        "{}",
        reponse.sortie
    );
    assert!(
        reponse.sortie.contains("chapitre1.txt  illisible"),
        "{}",
        reponse.sortie
    );

    let absent = librifix(&["inspect", "absent"]);
    assert_eq!(absent.code, 1);
    assert_eq!(absent.erreurs, "Erreur : « absent » n'existe pas\n");
}

#[test]
fn cmd_4_et_7_une_commande_mal_ecrite_donne_le_code_2() {
    let cas = [
        (&["inspecter"][..], "« inspecter » n'est pas reconnu"),
        (&["inspect"], "il manque : <FOLDER>"),
        (
            &["inspect", "a", "--rapide"],
            "« --rapide » n'est pas reconnu",
        ),
        (
            &["inspect", "a", "--threads", "0"],
            "« 0 » n'est pas possible",
        ),
    ];
    for (arguments, attendu) in cas {
        let reponse = librifix(arguments);
        assert_eq!(reponse.code, 2, "{arguments:?}");
        assert!(reponse.erreurs.contains(attendu), "{}", reponse.erreurs);
        assert_eq!(reponse.sortie, "");
    }
}

#[test]
fn cfg_3_une_faute_de_frappe_dans_un_projet_donne_sa_ligne() {
    let toml = b"[book]\ntitle = \"a\"\n\n[options.reader.notes]\nrefrence = [\"({n})\"]\n";
    let livre = dossier(
        "faute",
        &[("librifix.toml", toml), ("sources/chapitre1.txt", b"a")],
    );
    let reponse = librifix(&["inspect", &livre]);
    assert_eq!(reponse.code, 2);
    let attendu =
        "librifix.toml:5  réglage « notes.refrence » inconnu, voulais-tu « notes.reference » ?";
    assert!(reponse.erreurs.contains(attendu), "{}", reponse.erreurs);

    let choix = "reader.notes.reference=[\"[{nun}]\"]";
    let reponse = librifix(&["inspect", &livre_de_test("crochets"), "--set", choix]);
    assert_eq!(reponse.code, 2);
    assert!(
        reponse
            .erreurs
            .contains("motif « [{nun}] » : {nun} n'existe pas"),
        "{}",
        reponse.erreurs
    );
}

#[test]
fn cfg_2_les_preferences_et_les_conventions_personnelles_servent() {
    let preferences = dossier(
        "preferences",
        &[
            (
                "config.toml",
                b"language = \"en\"\n[options.reader]\nconvention = \"diese\"",
            ),
            (
                "conventions/diese.toml",
                b"base = \"librifix\"\n[notes]\nreference = [\"#{n}\"]",
            ),
        ],
    );
    let texte: &[u8] = b"Titre\n\nUn mot#1.";
    let livre = dossier(
        "diese",
        &[("chapitre1.txt", texte), ("notes chapitre 1.txt", b"[1] a")],
    );
    let reponse = librifix_avec(Path::new(&preferences), &["inspect", &livre]);
    assert!(
        !reponse.sortie.contains("jamais"),
        "{}{}",
        reponse.sortie,
        reponse.erreurs
    );
    // `--ui-lang fr`, donné par le test, passe avant `language = "en"`.
    assert!(
        reponse.sortie.starts_with("Livre compris"),
        "{}",
        reponse.sortie
    );
}

#[test]
fn cfg_4_un_nom_de_fichier_s_ajoute_a_ceux_qui_sont_connus() {
    let toml = "[options.reader.files]\nchapter = [\"épisode {n}\"]\n".as_bytes();
    let fichiers: [(&str, &[u8]); 4] = [
        ("librifix.toml", toml),
        ("sources/Épisode 2.txt", b"b"),
        ("sources/chapitre 1.txt", b"a"),
        ("sources/notes épisode 2.txt", b"[1] c"),
    ];
    let livre = lire_livre(&dossier("ajout", &fichiers));
    let ids: Vec<&str> = livre.parties.iter().map(|p| p.id.as_str()).collect();
    assert_eq!(ids, ["chapter-1", "chapter-2"]);
    assert_eq!(livre.parties[1].notes.len(), 1);
}

#[test]
fn txt_1_un_vieux_fichier_garde_ses_accents() {
    let texte = b"\xc9t\xe9\r\n\r\nUn c\x9cur \xe0 prendre.\r\n";
    let livre = dossier("vieux", &[("chapitre1.txt", texte)]);
    let lu = lire_livre(&livre);
    assert_eq!(lu.parties[0].titre, [Texte::brut("Été")]);
    let json = lu.vers_json().unwrap();
    assert!(json.contains("Un cœur à prendre."), "{json}");
}

#[test]
fn prj_2_inspect_n_ecrit_rien_dans_le_dossier() {
    let livre = dossier("intact", &[("chapitre1.txt", b"a"), ("photo.png", b"1")]);
    librifix(&["inspect", &livre]);
    assert_eq!(fs::read_dir(&livre).unwrap().count(), 2);
    assert_eq!(
        fs::read(Path::new(&livre).join("chapitre1.txt")).unwrap(),
        b"a"
    );
}
