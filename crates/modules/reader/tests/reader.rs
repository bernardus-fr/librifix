//! `reader` lancé sur de petits textes, un par règle.

mod commun;

use std::fs;

use commun::{lire, lire_avec, montrer, montrer_bloc, options};
use librifix_contrat::fiche::Fiche;
use librifix_contrat::livre::SortePartie;
use librifix_contrat::module::Module;
use librifix_contrat::signalement::{Gravite, Phrases};
use librifix_reader::Reader;

const LONG: &str = "Un vrai paragraphe est assez long pour qu'on ne le confonde pas avec un vers, \
                    ni avec une adresse écrite sur plusieurs lignes.";

/// Lit un seul chapitre, dont le titre est « Titre ».
fn chapitre(texte: &str) -> commun::Lu {
    lire(&[("chapitre1.txt", &format!("Titre\n\n{texte}"))])
}

#[test]
fn la_fiche_et_les_phrases_sont_justes() {
    let fiche = Fiche::depuis_toml(Reader.fiche()).unwrap();
    assert_eq!(fiche.module.nom, "reader");
    let codes: Vec<Vec<String>> = Reader
        .phrases()
        .iter()
        .map(|(_, toml)| Phrases::depuis_toml(toml).unwrap())
        .map(|phrases| phrases.codes().map(str::to_string).collect())
        .collect();
    assert_eq!(codes[0], codes[1], "les langues n'ont pas les mêmes codes");
    // Chaque code écrit dans le programme a une phrase.
    for source in [
        "analyse",
        "fichiers",
        "partie",
        "structure",
        "convention",
        "lib",
    ] {
        let chemin = format!("{}/src/{source}.rs", env!("CARGO_MANIFEST_DIR"));
        let source = fs::read_to_string(chemin).unwrap();
        for appel in ["info(\"", "a_verifier(\"", "bloquant(\""] {
            for suite in source.split(appel).skip(1) {
                let code = suite.split('"').next().unwrap();
                assert!(
                    codes[0].iter().any(|c| c == code),
                    "phrase absente : {code}"
                );
            }
        }
    }
}

// Fichiers

#[test]
fn fic_1_a_3_les_parties_sont_reconnues_et_rangees() {
    let lu = lire(&[
        ("Annexe 2.txt", "b"),
        ("Chapitre_10.txt", "dix"),
        ("textes/CHAPITRE 02.txt", "deux"),
        ("Postface.txt", "fin"),
        ("complement1.txt", "a"),
        ("Préface.txt", "avant"),
        ("autre Table des Cartes.txt", "cartes"),
    ]);
    let parties: Vec<&str> = lu.livre.parties.iter().map(|p| p.id.as_str()).collect();
    let attendues = [
        "preface",
        "chapter-2",
        "chapter-10",
        "afterword",
        "appendix-1",
        "appendix-2",
        "other-table-des-cartes",
    ];
    assert_eq!(parties, attendues);
    assert_eq!(lu.codes(), ["missing-number Chapitre_10.txt"]);
    assert_eq!(lu.signalements[0].valeurs["numbers"], "3-9");
}

/// Essaie chaque nom de `file-names.toml`, dans les 26 langues.
#[test]
fn fic_2_chaque_nom_fourni_designe_la_bonne_partie() {
    let options = options("librifix", "");
    let noms = options["files"].as_object().unwrap();
    let nombre = noms.values().map(|v| v.as_array().unwrap().len()).max();
    let mut essayes = 0;
    for i in 0..nombre.unwrap() {
        // Un nom de chaque sorte à la fois : deux fichiers pour la même partie bloqueraient.
        let mut fichiers = Vec::new();
        let mut attendues = Vec::new();
        for (sorte, motifs) in noms {
            let hors_texte = ["notes", "cover", "table-of-contents"].contains(&sorte.as_str());
            if let (false, Some(motif)) = (hors_texte, motifs.get(i)) {
                let nom = motif.as_str().unwrap();
                let nom = nom.replace("{n}", "3").replace("{text}", "Cartes");
                // En majuscules et sans espaces, le nom doit être reconnu aussi.
                let nom = [nom.clone(), nom.to_uppercase().replace(' ', "_")][i % 2].clone();
                fichiers.push((format!("{nom}.txt"), "Titre"));
                attendues.push(sorte.replace('-', "_"));
            }
        }
        let fichiers: Vec<(&str, &str)> = fichiers.iter().map(|(n, t)| (n.as_str(), *t)).collect();
        let lu = lire_avec(&options, &fichiers);
        let sortes = lu.livre.parties.iter();
        let sortes = sortes.map(|p| serde_json::to_value(&p.genre.sorte).unwrap());
        let mut sortes: Vec<String> = sortes.map(|s| s.as_str().unwrap().to_string()).collect();
        sortes.sort();
        attendues.sort();
        assert_eq!(sortes, attendues, "{fichiers:?}");
        essayes += fichiers.len();
    }
    assert!(essayes > 800, "seulement {essayes} noms");
}

#[test]
fn fic_9_un_nom_ne_designe_qu_une_sorte_de_partie() {
    let options = options(
        "librifix",
        "[files]\nchapter = [\"PREFACE\"]\npreface = [\"préface\"]",
    );
    let defauts = Reader.verifier(&options);
    assert_eq!(defauts.len(), 1, "{defauts:?}");
    assert_eq!(defauts[0].code, "name-used-twice");
    assert_eq!(defauts[0].reglage.as_deref(), Some("files.chapter"));
}

#[test]
fn fic_10_index_est_la_table_des_matieres() {
    let lu = lire(&[
        ("chapitre1.txt", "a"),
        ("index.txt", "Sommaire"),
        ("Index alphabétique.txt", "Turing, 12"),
    ]);
    let sortes: Vec<&SortePartie> = lu.livre.parties.iter().map(|p| &p.genre.sorte).collect();
    assert_eq!(sortes, [&SortePartie::Chapitre, &SortePartie::Index]);
    assert_eq!(lu.codes(), ["contents-not-read index.txt"]);
}

#[test]
fn fic_3_l_ordre_du_projet_remplace_celui_du_livre() {
    let options = options(
        "librifix",
        "order = [\"postface\", \"Chapitre 1.txt\", \"absent\"]",
    );
    let fichiers = [
        ("chapitre1.txt", "a"),
        ("postface.txt", "b"),
        ("preface.txt", "c"),
    ];
    let lu = lire_avec(&options, &fichiers);
    let parties: Vec<&str> = lu.livre.parties.iter().map(|p| p.id.as_str()).collect();
    assert_eq!(parties, ["afterword", "chapter-1", "preface"]);
    assert_eq!(
        lu.codes(),
        ["not-in-order preface.txt", "unknown-in-order -"]
    );
}

#[test]
fn fic_5_et_6_un_doute_sur_un_fichier_bloque() {
    let lu = lire(&[
        ("chapitre1.txt", "a"),
        ("Chapter 01.txt", "b"),
        ("brouillon.txt", "c"),
        ("notes chapitre 3.txt", "[1] d"),
        ("notes_chapitre1.txt", "[1] e"),
        ("chapitre 1 notes.txt", "[1] f"),
    ]);
    let codes = lu.codes();
    for attendu in [
        "duplicate-part Chapter 01.txt",
        "unknown-text brouillon.txt",
        "notes-without-text notes chapitre 3.txt",
        "duplicate-notes chapitre 1 notes.txt",
    ] {
        assert!(
            codes.iter().any(|code| code == attendu),
            "{attendu} : {codes:?}"
        );
    }
    let bloquants = lu
        .signalements
        .iter()
        .filter(|s| s.gravite == Gravite::Bloquant);
    assert_eq!(bloquants.count(), 4);
}

#[test]
fn un_dossier_sans_texte_bloque() {
    assert_eq!(lire(&[]).codes(), ["no-text -"]);
}

// Texte

#[test]
fn txt_4_le_titre_est_la_premiere_ligne_ecrite() {
    let lu = lire(&[("chapitre1.txt", "\n  \n  *Mon* titre \n\nUn.\nDeux.\n")]);
    assert_eq!(montrer(&lu.livre.parties[0].titre), "_Mon_ titre");
    assert_eq!(lu.blocs(), ["p Un.", "p Deux."]);
    let origine = lu.livre.parties[0].blocs[1].origine.clone().unwrap();
    assert_eq!(
        (origine.fichier.as_deref(), origine.ligne),
        (Some("chapitre1.txt"), Some(6))
    );

    let vide = lire(&[("chapitre1.txt", "\n\n")]);
    assert_eq!(vide.codes(), ["empty-text chapitre1.txt"]);
}

#[test]
fn txt_5_l_italique_et_le_gras_sont_reconnus() {
    let cas = [
        ("Un *mot* et **deux mots**.", "p Un _mot_ et **deux mots**."),
        ("L'*Odyssée*, *a **b** c*", "p L'_Odyssée_, _a **b** c_"),
        ("***tout***", "p **_tout_**"),
        ("**a *b***", "p **a _b_**"),
        ("<em>a</em> <strong>b</strong>", "p _a_ **b**"),
        ("XX<i>e</i>", "p XX_e_"),
        // Rien de tout cela n'est du style.
        ("3 * 4 * 5 = 60, 2*3*4", "p 3 * 4 * 5 = 60, 2*3*4"),
        (
            "Une étoile * seule, *ouverte",
            "p Une étoile * seule, *ouverte",
        ),
        ("**jamais fermé", "p **jamais fermé"),
        ("****", "p ****"),
        ("é*é* *é*", "p é*é* _é_"),
    ];
    for (texte, attendu) in cas {
        assert_eq!(chapitre(texte).blocs(), [attendu], "{texte}");
    }
}

#[test]
fn mot_6_le_signe_le_plus_long_l_emporte() {
    // Les signes de Wikipédia : deux apostrophes pour l'italique, trois pour le gras.
    let options = options(
        "librifix",
        "[style]\nitalic = [\"''{text}''\"]\nbold = [\"'''{text}'''\"]",
    );
    let lu = lire_avec(&options, &[("chapitre1.txt", "Titre\n\n'''a''' ''b''")]);
    assert_eq!(lu.blocs(), ["p **a** _b_"]);
}

#[test]
fn mot_7_le_signe_d_annulation_garde_le_texte() {
    let fichiers = [
        (
            "chapitre1.txt",
            "Titre\n\n\\[1] \\*a* [1] C:\\dossier\n\\* * *\n\\## b",
        ),
        ("notes chapitre 1.txt", "[1] Une note."),
    ];
    let attendus = [
        r"p [1] *a* <chapter-1/note-1> C:\dossier",
        "p * * *",
        "p ## b",
    ];
    assert_eq!(lire(&fichiers).blocs(), attendus);

    // Vide, il est désactivé.
    let options = options("librifix", "[text]\nescape = \"\"");
    let lu = lire_avec(&options, &fichiers);
    assert_eq!(
        lu.blocs()[0],
        r"p \<chapter-1/note-1> \_a_ <chapter-1/note-1> C:\dossier"
    );
}

#[test]
fn txt_6_le_html_reste_du_texte_et_il_est_signale() {
    let texte = "R&D, 3 < 5 > 2, a &amp; b <u>c</u><br/>d";
    let lu = chapitre(texte);
    assert_eq!(lu.blocs(), [format!("p {texte}")]);
    assert_eq!(lu.codes(), ["html-not-read chapitre1.txt"]);
    assert_eq!(lu.signalements[0].valeurs["count"], 4);

    let options = options("librifix", "[text]\nhtml = true");
    let texte = "Titre\n\nR&D &amp; &#233;&nbsp;! XX<sup>e</sup> H<sub>2</sub>O<br/>d";
    let lu = lire_avec(&options, &[("chapitre1.txt", texte)]);
    assert_eq!(lu.blocs(), ["p R&D & é\u{a0}! XX^e^ H~2~O⏎d"]);
    assert_eq!(lu.codes(), Vec::<String>::new());
}

#[test]
fn txt_7_la_typographie_n_est_pas_touchee() {
    let texte = "« L’été… » — dit-il\u{a0}! \"x\"  y";
    assert_eq!(chapitre(texte).blocs(), [format!("p {texte}")]);
}

#[test]
fn txt_8_une_coupure_entre_deux_scenes() {
    let lu = chapitre("Un.\n***\nDeux.\n* * *\nTrois.");
    assert_eq!(lu.blocs(), ["p Un.", "---", "p Deux.", "---", "p Trois."]);
}

#[test]
fn txt_10_les_caracteres_de_controle_sont_retires() {
    let lu = chapitre("Un\u{1} mot\u{c}.\u{8}\tEt un autre.");
    assert_eq!(lu.blocs(), ["p Un mot.\tEt un autre."]);
    assert_eq!(lu.codes(), ["control-characters chapitre1.txt"]);
    // Le saut de page n'est pas compté : ce n'est pas du texte.
    assert_eq!(lu.signalements[0].valeurs["count"], 2);
}

#[test]
fn les_paragraphes_peuvent_etre_separes_par_une_ligne_vide() {
    let options = options("librifix", "[structure]\nparagraph = \"blank-line\"");
    let texte = "Titre\n\nUne ligne\ncoupée *en\ndeux*.\n\nUne autre.\n## Suite\nFin.";
    let lu = lire_avec(&options, &[("chapitre1.txt", texte)]);
    let attendus = [
        "p Une ligne coupée _en deux_.",
        "p Une autre.",
        "h2 Suite",
        "p Fin.",
    ];
    assert_eq!(lu.blocs(), attendus);
}

#[test]
fn txt_9_les_intertitres_sont_ecrits_ou_devines() {
    let lu = chapitre(&format!("## Un\n### Deux\n\nLes rovers martiens\n{LONG}"));
    let blocs = lu.blocs();
    assert_eq!(blocs[..3], ["h2 Un", "h3 Deux", "h2 Les rovers martiens"]);
    assert_eq!(lu.codes(), ["guessed-subheading chapitre1.txt:6"]);

    let options = options("librifix", "[structure]\nguess-subheading = false");
    let texte = format!("Titre\n\nLes rovers\n{LONG}");
    let lu = lire_avec(&options, &[("chapitre1.txt", &texte)]);
    assert_eq!(lu.blocs()[0], "p Les rovers");
}

#[test]
fn txt_9_ce_qui_ressemble_a_un_intertitre_n_en_est_pas_un() {
    let textes = [
        format!("Il se tut.\n{LONG}"),
        format!("— Oui\n{LONG}"),
        format!("{LONG}\nUne ligne\n{LONG}"),
        "Mignonne, allons voir si la rose\nQui ce matin avait déclose".to_string(),
        "Jean Dupont\n12 rue de la Paix\n75002 Paris".to_string(),
        format!("Seule\n\n{LONG}"),
    ];
    for texte in textes {
        let blocs = chapitre(&texte).blocs();
        assert!(blocs.iter().all(|b| b.starts_with("p ")), "{blocs:?}");
    }
}

// Habitudes du livre

/// Lit des chapitres et rend ce que l'analyse du livre a observé, sous une forme courte.
fn habitudes(chapitres: &[String]) -> Vec<String> {
    let fichiers: Vec<(String, String)> = (1..)
        .zip(chapitres)
        .map(|(n, texte)| (format!("chapitre{n}.txt"), format!("Titre\n\n{texte}")))
        .collect();
    let fichiers: Vec<(&str, &str)> = fichiers.iter().map(|(n, t)| (&**n, &**t)).collect();
    let lu = lire(&fichiers);
    let habitudes = lu
        .signalements
        .iter()
        .filter(|s| s.code.starts_with("habit-"));
    habitudes
        .map(|s| {
            let valeur = |nom| {
                s.valeurs
                    .get(nom)
                    .map_or(String::new(), |v| format!(" {nom}={v}"))
            };
            let valeurs: String = ["level", "width", "count", "total"].map(valeur).concat();
            format!("{}{valeurs}", &s.code["habit-".len()..])
        })
        .collect()
}

/// Écrit des titres, chacun entre deux paragraphes. Chaque ligne reçoit son retrait.
fn chapitre_en_retrait(paragraphe: &str, titres: &[&str]) -> String {
    let morceaux = titres.iter().map(|retrait| {
        format!("{retrait}Un titre\n\n{paragraphe}{LONG}\n{paragraphe}— Oui, dit-il.\n\n")
    });
    morceaux.collect()
}

#[test]
fn txt_11_les_niveaux_de_titres_ressortent_des_retraits() {
    let quatre = "    ";
    let livre = chapitre_en_retrait("", &[quatre, "\t\t", "\t", quatre, "\t\t", "        "]);
    let attendus = [
        "heading level=2 width=4 count=3",
        "heading level=3 width=8 count=3",
    ];
    assert_eq!(habitudes(&[livre]), attendus);

    // Un seul espace de différence suffit, si l'auteur s'y tient.
    let livre = chapitre_en_retrait("", &[" ", "  ", " ", "  ", " ", "  ", "  "]);
    let attendus = [
        "heading level=2 width=1 count=3",
        "heading level=3 width=2 count=4",
    ];
    assert_eq!(habitudes(&[livre]), attendus);
}

#[test]
fn txt_11_un_alinea_a_chaque_paragraphe_n_est_pas_un_titre() {
    let livre = chapitre_en_retrait("    ", &["    ", "        ", "        ", "        "]);
    let attendus = [
        "indent width=4 count=8 total=8",
        "heading level=2 width=8 count=3",
    ];
    assert_eq!(habitudes(&[livre]), attendus);
}

#[test]
fn txt_11_une_ligne_courte_a_l_alinea_reste_un_paragraphe() {
    // Quatre lignes courtes et trois paragraphes, tous au même retrait.
    let texte = format!("    Un titre\n\n    {LONG}\n\n").repeat(3) + "    Un titre";
    assert_eq!(habitudes(&[texte]), ["indent width=4 count=3 total=3"]);
}

#[test]
fn txt_11_un_paragraphe_au_meme_retrait_fait_douter() {
    let titres = chapitre_en_retrait("", &["    ", "    ", "    "]);
    let livre = format!("{titres}    {LONG}");
    assert_eq!(
        habitudes(&[livre]),
        ["heading-possible level=2 width=4 count=3"]
    );
}

#[test]
fn txt_11_les_lignes_coupees_ne_comptent_pas() {
    let options = options("librifix", "[structure]\nparagraph = \"blank-line\"");
    // Seule la première ligne de chaque paragraphe a un alinéa.
    let paragraphe = "   Une ligne coupée,\nune autre ligne,\net une dernière.\n\n";
    let texte = format!("Titre\n\n{}", paragraphe.repeat(3));
    let lu = lire_avec(&options, &[("chapitre1.txt", &texte)]);
    assert_eq!(lu.codes(), ["habit-indent -"]);
    assert_eq!(lu.signalements[0].valeurs["total"], 3);
}

#[test]
fn txt_11_le_livre_entier_est_observe() {
    let chapitre = chapitre_en_retrait("", &["  "]);
    assert_eq!(
        habitudes(std::slice::from_ref(&chapitre)),
        ["heading-possible level=2 width=2 count=1"]
    );
    let livre = vec![chapitre; 3];
    assert_eq!(habitudes(&livre), ["heading level=2 width=2 count=3"]);
}

#[test]
fn txt_11_un_retrait_mal_compte_rejoint_son_voisin() {
    let mut titres = vec!["    "; 10];
    titres.push("   ");
    let livre = chapitre_en_retrait("", &titres);
    assert_eq!(habitudes(&[livre]), ["heading level=2 width=4 count=11"]);
}

#[test]
fn txt_11_ce_qui_est_en_retrait_n_est_pas_toujours_un_titre() {
    let vers = "    Mignonne, allons voir si la rose\n    Qui ce matin avait déclose\n".repeat(3);
    let citation = format!("    {LONG}\n\n    Un titre\n\n    {LONG}\n\n{LONG}\n{LONG}\n{LONG}");
    let signes = "    ## Un\n\n    * * *\n\n    Photo.png: Une image\n\n".repeat(3);
    for texte in [
        vers,
        citation,
        signes,
        format!("{LONG}\n\nUn titre\n\n{LONG}"),
    ] {
        assert_eq!(
            habitudes(std::slice::from_ref(&texte)),
            Vec::<String>::new(),
            "{texte}"
        );
    }
}

#[test]
fn txt_11_des_titres_centres_ne_donnent_qu_un_niveau() {
    let titres = [
        "Un",
        "Un titre plus long",
        "Le tout dernier titre du livre",
        "Trois mots ici",
    ];
    let centrer = |titre: &&str| {
        let marge = " ".repeat((60 - titre.chars().count()) / 2);
        format!("{marge}{titre}\n\n{LONG}\n\n")
    };
    let livre: String = titres.iter().map(centrer).collect();
    assert_eq!(habitudes(&[livre]), ["centered count=4"]);
}

#[test]
fn txt_11_trop_de_retraits_differents_ne_donnent_aucun_niveau() {
    let retraits: Vec<String> = (1..=6).map(|n| " ".repeat(n * 3)).collect();
    let retraits: Vec<&str> = retraits.iter().map(String::as_str).collect();
    let livre = chapitre_en_retrait("", &retraits);
    assert_eq!(habitudes(&[livre]), ["irregular count=6"]);
}

// Titres reconnus à leur retrait

/// Garde seulement les intertitres d'un chapitre.
fn intertitres(lu: &commun::Lu) -> Vec<String> {
    let blocs = lu.blocs().into_iter();
    blocs.filter(|bloc| bloc.starts_with('h')).collect()
}

/// Compte les signalements qui portent ce code.
fn compter(lu: &commun::Lu, code: &str) -> usize {
    lu.signalements.iter().filter(|s| s.code == code).count()
}

#[test]
fn txt_12_un_retrait_ou_des_dieses_donnent_le_meme_livre() {
    let livre = |deux: &str, trois: &str| {
        let partie = format!("{deux}Un *titre*[1]\n\n{LONG}\n\n{trois}Un détail\n\n{LONG}\n\n");
        let texte = format!("Titre\n\n{}", partie.repeat(3));
        lire(&[
            ("chapitre1.txt", &texte),
            ("notes chapitre 1.txt", "[1] Une note."),
        ])
    };
    let dieses = livre("## ", "### ");
    let titre = "h2 Un _titre_<chapter-1/note-1>";
    assert_eq!(intertitres(&dieses), [titre, "h3 Un détail"].repeat(3));
    for (deux, trois) in [("\t", "\t\t"), ("   ", "      "), (" ", "  ")] {
        let retraits = livre(deux, trois);
        assert_eq!(retraits.livre, dieses.livre, "{deux:?}");
        // Le niveau est sûr : rien n'est à vérifier.
        assert_eq!(compter(&retraits, "indented-subheading"), 6);
        assert!(
            retraits
                .signalements
                .iter()
                .all(|s| s.gravite == Gravite::Info)
        );
    }
}

#[test]
fn txt_12_un_niveau_possible_est_a_verifier() {
    let lu = chapitre(&format!("{LONG}\n\n    Un titre\n\n{LONG}"));
    assert_eq!(intertitres(&lu), ["h2 Un titre"]);
    let doute = lu
        .signalements
        .iter()
        .find(|s| s.code == "guessed-subheading")
        .unwrap();
    assert_eq!(doute.gravite, Gravite::AVerifier);
    assert_eq!(
        (doute.origine.ligne, &doute.valeurs["level"]),
        (Some(5), &2.into())
    );
}

#[test]
fn txt_12_les_dieses_l_emportent_sur_le_retrait() {
    let titres = chapitre_en_retrait("", &["    ", "    ", "    "]);
    let lu = chapitre(&format!(
        "{titres}    #### Quatre\n##### Cinq\n\t###### Six"
    ));
    let attendus = [
        "h2 Un titre",
        "h2 Un titre",
        "h2 Un titre",
        "h4 Quatre",
        "h5 Cinq",
        "h6 Six",
    ];
    assert_eq!(intertitres(&lu), attendus);
}

#[test]
fn txt_12_les_cinq_niveaux_sont_reconnus() {
    let retraits: Vec<String> = (1..=5).map(|n| " ".repeat(n * 2)).collect();
    let retraits: Vec<&str> = retraits.iter().map(String::as_str).collect();
    let lu = chapitre(&chapitre_en_retrait("", &retraits));
    let niveaux: Vec<String> = (2..=6).map(|n| format!("h{n} Un titre")).collect();
    assert_eq!(intertitres(&lu), niveaux);
}

#[test]
fn txt_12_un_alinea_ou_un_vers_ne_devient_pas_un_titre() {
    let alinea = format!("    {LONG}\n    Il se tut\n    {LONG}\n\n    Seul\n\n    {LONG}");
    // Trois vrais titres rendent le retrait sûr, puis des vers ont le même.
    let titres = chapitre_en_retrait("", &["    ", "    ", "    ", "    ", "    "]);
    let vers =
        format!("{titres}    Mignonne, allons voir si la rose\n    Qui ce matin avait déclose");
    assert_eq!(intertitres(&chapitre(&alinea)), Vec::<String>::new());
    assert_eq!(intertitres(&chapitre(&vers)).len(), 5);
}

#[test]
fn txt_12_un_retrait_mal_compte_reste_un_titre() {
    let mut titres = vec!["    "; 10];
    titres.push("   ");
    assert_eq!(
        intertitres(&chapitre(&chapitre_en_retrait("", &titres))).len(),
        11
    );
}

#[test]
fn txt_12_des_titres_centres_sont_au_niveau_2_et_a_verifier() {
    let titres = ["Un", "Un titre plus long", "Le tout dernier titre du livre"];
    let centrer = |titre: &&str| {
        let marge = " ".repeat((60 - titre.chars().count()) / 2);
        format!("{marge}{titre}\n\n{LONG}\n\n")
    };
    let lu = chapitre(&titres.iter().map(centrer).collect::<String>());
    let attendus = titres.map(|titre| format!("h2 {titre}"));
    assert_eq!(intertitres(&lu), attendus);
    assert_eq!(compter(&lu, "guessed-subheading"), 3);
}

#[test]
fn txt_12_avec_une_habitude_sure_une_ligne_sans_retrait_reste_un_paragraphe() {
    let titres = chapitre_en_retrait("", &["    ", "    ", "    "]);
    let lu = chapitre(&format!("{titres}Les rovers martiens\n{LONG}"));
    assert_eq!(intertitres(&lu).len(), 3);
    assert!(lu.blocs().contains(&"p Les rovers martiens".to_string()));
    assert_eq!(compter(&lu, "short-line-kept"), 1);

    // Un seul titre en retrait ne prouve rien : la ligne collée est encore devinée.
    let lu = chapitre(&format!(
        "    Un titre\n\n{LONG}\n\nLes rovers martiens\n{LONG}"
    ));
    assert_eq!(intertitres(&lu), ["h2 Un titre", "h2 Les rovers martiens"]);
}

#[test]
fn txt_12_l_alinea_l_emporte_partout() {
    // Une ligne courte à l'alinéa, collée à un paragraphe, commence un dialogue ou une scène.
    let alinea = format!("    {LONG}\n").repeat(4);
    let lu = chapitre(&format!("{alinea}\n    Il se tut\n    {LONG}"));
    assert_eq!(intertitres(&lu), Vec::<String>::new());

    // Même avec des titres centrés.
    let titres = ["Un", "Un titre plus long", "Le tout dernier titre du livre"];
    let centrer = |titre: &&str| {
        let marge = " ".repeat((60 - titre.chars().count()) / 2);
        format!("{marge}{titre}\n\n{alinea}\n")
    };
    let centres: String = titres.iter().map(centrer).collect();
    let lu = chapitre(&format!("{centres}    Il se tut\n\n{alinea}"));
    assert_eq!(intertitres(&lu).len(), 3);
}

#[test]
fn txt_12_les_notes_n_ont_pas_de_titre() {
    let titres = chapitre_en_retrait("", &["    ", "    ", "    "]);
    let texte = format!("Titre[1]\n\n{titres}");
    let notes = format!("[1] Une note.\n\n    Un titre\n\nLes rovers martiens\n{LONG}");
    let lu = lire(&[("chapitre1.txt", &texte), ("notes chapitre 1.txt", &notes)]);
    let blocs = &lu.livre.parties[0].notes[0].blocs;
    assert!(
        blocs
            .iter()
            .all(|bloc| montrer_bloc(bloc).starts_with("p "))
    );
}

#[test]
fn txt_12_la_reconnaissance_peut_etre_coupee() {
    let options = options("librifix", "[structure]\nguess-subheading = false");
    let texte = format!(
        "Titre\n\n{}",
        chapitre_en_retrait("", &["    ", "    ", "    "])
    );
    let lu = lire_avec(&options, &[("chapitre1.txt", &texte)]);
    assert_eq!(intertitres(&lu), Vec::<String>::new());
    assert_eq!(lu.codes(), Vec::<String>::new());
}

#[test]
fn txt_12_un_titre_est_reconnu_entre_des_paragraphes_coupes() {
    let options = options("librifix", "[structure]\nparagraph = \"blank-line\"");
    let partie = "    Un titre\n\nUne ligne coupée\n    Et sa suite\nen trois lignes.\n\n";
    let texte = format!("Titre\n\n{}", partie.repeat(3));
    let lu = lire_avec(&options, &[("chapitre1.txt", &texte)]);
    let attendus = [
        "h2 Un titre",
        "p Une ligne coupée Et sa suite en trois lignes.",
    ];
    assert_eq!(lu.blocs(), attendus.repeat(3));
}

// Notes

#[test]
fn not_1_un_appel_n_est_lie_que_si_la_note_existe() {
    let lu = lire(&[
        (
            "chapitre1.txt",
            "Titre[1]\n\nEn [1954][2], (1978) [1978] [1954] et 5 m².",
        ),
        (
            "notes_chapitre1.txt",
            "Notes du Chapitre 1\n\n[1] Un.\n[2] Deux.",
        ),
        ("chapitre2.txt", "Titre\n\nPas de note ici [1]."),
    ]);
    let partie = &lu.livre.parties[0];
    assert_eq!(montrer(&partie.titre), "Titre<chapter-1/note-1>");
    let attendu = "p En [1954]<chapter-1/note-2>, (1978) [1978] [1954] et 5 m².";
    assert_eq!(lu.blocs(), [attendu]);
    assert_eq!(montrer(&partie.titre_notes), "Notes du Chapitre 1");
    // NOT-7 : un signalement par fichier.
    let codes = [
        "reference-without-note chapitre1.txt",
        "reference-without-note chapitre2.txt",
    ];
    assert_eq!(lu.codes(), codes);
    assert_eq!(lu.signalements[0].valeurs["count"], 3);
    assert_eq!(lu.signalements[0].valeurs["examples"], "[1954], [1978]");
}

#[test]
fn not_3_une_note_peut_avoir_plusieurs_paragraphes() {
    let notes =
        "[1] La question\nAlan Turing, voir [2].\n\nSuite 12) ici.\n[2]Collée\n[3]\nDessous.";
    let fichiers = [
        ("chapitre1.txt", "Titre\n\na[1][2][3]"),
        ("notes chapitre 1.txt", notes),
    ];
    let lu = lire(&fichiers);
    let notes: Vec<Vec<String>> = lu.livre.parties[0]
        .notes
        .iter()
        .map(|note| note.blocs.iter().map(montrer_bloc).collect())
        .collect();
    let premiere = [
        "p La question",
        "p Alan Turing, voir <chapter-1/note-2>.",
        "p Suite 12) ici.",
    ];
    assert_eq!(notes[0], premiere);
    assert_eq!(notes[1], ["p Collée"]);
    assert_eq!(notes[2], ["p Dessous."]);
    assert_eq!(lu.codes(), Vec::<String>::new());
}

#[test]
fn not_4_5_et_6_notes_repetees_jamais_appelees_ou_en_double() {
    let lu = lire(&[
        ("chapitre1.txt", "Titre\n\na[1] b[1] c[1]"),
        ("notes_chapitre1.txt", "[1] Un.\n[2] Deux.\n[1] Encore."),
    ]);
    let note = "<chapter-1/note-1>";
    assert_eq!(lu.blocs(), [format!("p a{note} b{note} c{note}")]);
    assert_eq!(lu.livre.parties[0].notes.len(), 3);
    let codes = [
        "duplicate-note notes_chapitre1.txt:3",
        "unreferenced-note notes_chapitre1.txt:2",
        "unreferenced-note notes_chapitre1.txt:3",
    ];
    assert_eq!(lu.codes(), codes);
}

#[test]
fn not_2_les_notes_peuvent_etre_a_la_fin_du_texte() {
    let options = options("librifix", "[notes]\nplacement = \"end\"");
    let texte = "Titre\n\n[3] choses à dire[1].\nSuite[2].\n\n[1] Un.\n[2] Deux.\nEncore.";
    let lu = lire_avec(&options, &[("chapitre1.txt", texte)]);
    let attendus = [
        "p [3] choses à dire<chapter-1/note-1>.",
        "p Suite<chapter-1/note-2>.",
    ];
    assert_eq!(lu.blocs(), attendus);
    assert_eq!(lu.livre.parties[0].notes[1].blocs.len(), 2);
}

#[test]
fn not_8_avec_des_parentheses_les_appels_suivent_la_numerotation() {
    let options = options("parentheses", "");
    let texte = "Titre\n\nD'abord (2) choses.\nNote (1), en (1978).\nPuis (2), et (1).";
    let fichiers = [
        ("chapitre1.txt", texte),
        ("notes_chapitre1.txt", "1) Un.\n2) Deux (1)."),
    ];
    let lu = lire_avec(&options, &fichiers);
    let (un, deux) = ("<chapter-1/note-1>", "<chapter-1/note-2>");
    let attendus = [
        "p D'abord (2) choses.".to_string(),
        format!("p Note {un}, en (1978)."),
        format!("p Puis {deux}, et {un}."),
    ];
    assert_eq!(lu.blocs(), attendus);
    let codes = [
        "early-reference chapitre1.txt:3",
        "repeated-reference chapitre1.txt:5",
        "reference-without-note chapitre1.txt",
    ];
    assert_eq!(lu.codes(), codes);
}

#[test]
fn not_8_un_metre_carre_avant_la_note_1_reste_du_texte() {
    let changements = "[notes]\nreference = [\"{superscript}\"]\nreference-order = \"sequential\"";
    let options = options("librifix", changements);
    let fichiers = [
        ("chapitre1.txt", "Titre\n\nUn jardin de 5 m² ici¹ et là²."),
        ("notes_chapitre1.txt", "[1] Un.\n[2] Deux."),
    ];
    let attendu = "p Un jardin de 5 m² ici<chapter-1/note-1> et là<chapter-1/note-2>.";
    assert_eq!(lire_avec(&options, &fichiers).blocs(), [attendu]);
}

#[test]
fn not_10_ce_qui_precede_les_notes_devient_leur_titre() {
    let notes = "Notes\nDu *chapitre* 1\n\n[1] Une.";
    let fichiers = [("chapitre1.txt", "a[1]"), ("notes chapitre 1.txt", notes)];
    let lu = lire(&fichiers);
    assert_eq!(
        montrer(&lu.livre.parties[0].titre_notes),
        "Notes⏎Du _chapitre_ 1"
    );
    assert_eq!(lu.codes(), ["text-before-notes notes chapitre 1.txt:1"]);
}

#[test]
fn not_10_un_fichier_de_notes_sans_note_bloque() {
    let lu = lire(&[
        ("chapitre1.txt", "a"),
        ("notes_chapitre1.txt", "Titre\nRien."),
    ]);
    let bloquants = lu
        .signalements
        .iter()
        .filter(|s| s.gravite == Gravite::Bloquant);
    let codes: Vec<&str> = bloquants.map(|s| s.code.as_str()).collect();
    assert_eq!(codes, ["no-note-found"]);
}

// Images

#[test]
fn img_1_a_3_une_image_existe_ou_reste_du_texte() {
    let texte = "Titre\n\nphoto.png: Une *photo*\nimages/b.JPG\nb.JPG\nabsente.png: Rien\n\
                 Ouvrez photo.png\nc.png\nmon image.png : Un nom avec un espace";
    let lu = lire(&[
        ("chapitre1.txt", texte),
        ("photo.png", "1"),
        ("images/b.JPG", "2"),
        ("x/c.png", "3"),
        ("y/c.png", "4"),
        ("mon image.png", "5"),
        ("cover.png", "6"),
        ("4cover.png", "7"),
    ]);
    let attendus = [
        "img photo.png | Une _photo_",
        "img images/b.JPG | ",
        "img images/b.JPG | ",
        "p absente.png: Rien",
        "p Ouvrez photo.png",
        "p c.png",
        "img mon image.png | Un nom avec un espace",
    ];
    assert_eq!(lu.blocs(), attendus);
    assert_eq!(lu.livre.couverture.as_deref(), Some("cover.png"));
    let derniere = lu.livre.parties.last().unwrap();
    assert_eq!(derniere.genre.sorte, SortePartie::QuatriemeDeCouverture);
    assert_eq!(
        fs::read(lu.sortie.join("media/images/b.JPG")).unwrap(),
        b"2"
    );
    let codes = [
        "missing-image chapitre1.txt:6",
        "missing-image chapitre1.txt:7",
        "missing-image chapitre1.txt:8",
        "unused-image x/c.png",
        "unused-image y/c.png",
    ];
    assert_eq!(lu.codes(), codes);
}

// Conventions

#[test]
fn cnv_5_trois_conventions_donnent_le_meme_livre() {
    let texte = |a: &str, b: &str| {
        format!(
            "Titre\n\nTuring{a}1{b} naît en (1912), {a}2{b} puis{a}1{b}.\n* * *\n*Fin*{a}150{b}"
        )
    };
    let notes = |a: &str, b: &str| {
        let lignes: Vec<String> = (1..=150)
            .map(|n| format!("{a}{n}{b} Note *{n}*."))
            .collect();
        lignes.join("\n")
    };
    let livre = |convention: &str, texte: String, notes: String| {
        let fichiers = [
            ("chapitre1.txt", texte.as_str()),
            ("notes_chapitre1.txt", &notes),
        ];
        lire_avec(&options(convention, ""), &fichiers).livre
    };
    let crochets = livre("librifix", texte("[", "]"), notes("[", "]"));
    assert_eq!(crochets.parties[0].notes.len(), 150);
    assert!(
        crochets
            .vers_json()
            .unwrap()
            .contains("chapter-1/note-150\"")
    );
    assert_eq!(crochets, livre("braces", texte("{", "}"), notes("{", "}")));
    assert_eq!(
        crochets,
        livre("parentheses", texte("(", ")"), notes("", ")"))
    );
}

#[test]
fn cnv_3_une_liste_vide_coupe_une_rubrique() {
    let options = options("librifix", "[style]\nitalic = []");
    let lu = lire_avec(&options, &[("chapitre1.txt", "Titre\n\n*a* **b**")]);
    assert_eq!(lu.blocs(), ["p *a* **b**"]);
}

#[test]
fn mod_11_un_motif_sans_sens_est_refuse_avec_son_reglage() {
    let refus = |changements: &str| {
        let defauts = Reader.verifier(&options("librifix", changements));
        assert_eq!(defauts.len(), 1, "{changements} : {defauts:?}");
        let reglage = defauts[0].reglage.clone().unwrap();
        format!("{} {reglage}", defauts[0].code)
    };
    assert_eq!(
        refus("[notes]\nreference = [\"[{nun}]\"]"),
        "pattern-unknown-slot notes.reference"
    );
    assert_eq!(
        refus("[notes]\nstart = [\"* {text}\"]"),
        "pattern-without-slot notes.start"
    );
    assert_eq!(
        refus("[style]\nbold = [\"{text}\"]"),
        "pattern-without-slot style.bold"
    );
    assert_eq!(
        refus("[files]\nnotes = [\"notes\"]"),
        "pattern-without-slot files.notes"
    );
    assert_eq!(
        refus("[structure]\ntitle = [\"I. {text}\"]"),
        "not-yet-supported structure.title"
    );
    assert_eq!(
        refus("[notes]\nplacement = \"page-bottom\""),
        "not-yet-supported notes.placement"
    );
}

#[test]
fn qua_2_un_texte_piege_ne_fait_ni_planter_ni_attendre() {
    let textes = [
        "*a **b ".repeat(20_000),
        "<em><strong>".repeat(20_000),
        format!(
            "{}x{}",
            "<em><strong>".repeat(5_000),
            "</strong></em>".repeat(5_000)
        ),
        "*".repeat(100_000),
        "\\*".repeat(50_000),
        "[1".repeat(50_000),
        "&#x1;&#99999999999;<<<>>>".repeat(5_000),
    ];
    let debut = std::time::Instant::now();
    for texte in &textes {
        chapitre(texte);
    }
    assert!(debut.elapsed().as_secs() < 20, "{:?}", debut.elapsed());
}
