//! `reader` lancé sur de petits textes, un par règle.

mod commun;

use std::fs;
use std::path::Path;

use commun::{lire, lire_avec, lire_avec_reponses, montrer, montrer_bloc, options, repondre};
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
    let sources = sources(&[]);
    for appel in ["info(\"", "a_verifier(\"", "bloquant(\""] {
        for suite in sources.split(appel).skip(1) {
            let code = suite.split('"').next().unwrap();
            assert!(
                codes[0].iter().any(|c| c == code),
                "phrase absente : {code}"
            );
        }
    }
}

/// Rend tout le code de `reader`, sauf ces fichiers.
fn sources(sauf: &[&str]) -> String {
    fn lire(dossier: &Path, sauf: &[&str], textes: &mut String) {
        for entree in fs::read_dir(dossier).unwrap() {
            let chemin = entree.unwrap().path();
            if chemin.is_dir() {
                lire(&chemin, sauf, textes);
            } else if !sauf.iter().any(|nom| chemin.ends_with(nom)) {
                *textes += &fs::read_to_string(&chemin).unwrap();
            }
        }
    }
    let mut textes = String::new();
    let racine = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    lire(&racine, sauf, &mut textes);
    assert!(textes.len() > 100_000, "{racine:?}");
    textes
}

/// Chaque doute écrit dans le programme est décrit dans `doutes.rs`, et rien de plus.
#[test]
fn sig_8_chaque_doute_a_un_sujet_et_de_quoi_le_regler() {
    let table = include_str!("../src/doutes.rs");
    let decrits: Vec<&str> = table
        .lines()
        .filter(|ligne| ligne.contains("\" => ("))
        .filter_map(|ligne| ligne.split('"').nth(1))
        .collect();
    assert!(decrits.len() > 45, "{decrits:?}");
    // Les défauts d'une convention sont des réglages à corriger, pas des doutes.
    let sources = sources(&["doutes.rs", "convention.rs"]);
    for appel in ["a_verifier(\"", "bloquant(\""] {
        for suite in sources.split(appel).skip(1) {
            let code = suite.split('"').next().unwrap();
            assert!(decrits.contains(&code), "doute sans sujet : {code}");
        }
    }
    for code in &decrits {
        assert!(sources.contains(&format!("\"{code}\"")), "inutile : {code}");
        for (langue, toml) in Reader.phrases() {
            let phrases = Phrases::depuis_toml(toml).unwrap();
            assert!(
                phrases.connait(&format!("fix-{code}")),
                "{langue} : fix-{code}"
            );
        }
    }
    // Chaque réponse écrite dans la table a sa phrase, et chaque phrase sert.
    let phrases = Phrases::depuis_toml(Reader.phrases()[0].1).unwrap();
    for code in phrases.codes() {
        let utile = match (code.strip_prefix("answer-"), code.strip_prefix("fix-")) {
            (Some(reponse), _) => table.contains(&format!("\"{reponse}\"")),
            (_, Some(doute)) => decrits.contains(&doute),
            _ => true,
        };
        assert!(utile, "phrase inutile : {code}");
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
    // Les divisions ne sont pas des fichiers : elles ont leur propre test.
    let mut noms = options["files"].as_object().unwrap().clone();
    noms.remove("division");
    let nombre = noms.values().map(|v| v.as_array().unwrap().len()).max();
    let mut essayes = 0;
    for i in 0..nombre.unwrap() {
        // Un nom de chaque sorte à la fois : deux fichiers pour la même partie bloqueraient.
        let mut fichiers = Vec::new();
        let mut attendues = Vec::new();
        for (sorte, motifs) in &noms {
            let hors_texte = ["notes", "cover", "table-of-contents"].contains(&sorte.as_str());
            if let (false, Some(motif)) = (hors_texte, motifs.get(i)) {
                let nom = motif.as_str().unwrap();
                let nom = nom.replace("{n}", "3").replace("{text}", "Cartes");
                let nom = nom.replace("{roman}", "IV");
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
    assert_eq!(lu.codes(), ["contents-read index.txt"]);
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
fn fic_21_une_page_xhtml_bloque_jusqu_a_ce_que_l_utilisateur_s_en_passe() {
    let fichiers = [
        ("chapitre1.txt", "Un\n\nDu texte."),
        ("chapitre2.xhtml", "<p>Un texte qui manquerait.</p>"),
        ("garde/page_de_garde.xhtml", "<p>Le titre</p>"),
    ];
    let lu = lire(&fichiers);
    let bloquants = lu
        .signalements
        .iter()
        .filter(|s| s.gravite == Gravite::Bloquant)
        .map(|s| (s.code.as_str(), s.origine.fichier.as_deref().unwrap()));
    assert_eq!(
        bloquants.collect::<Vec<_>>(),
        [
            ("xhtml-not-read", "chapitre2.xhtml"),
            ("xhtml-not-read", "garde/page_de_garde.xhtml"),
        ]
    );

    // Une réponse ne vaut que pour sa page.
    let une = commun::repondre(&lu, "xhtml-not-read", "leave-out", None);
    let reste = commun::lire_avec_reponses(&commun::options("librifix", ""), &fichiers, &[une]);
    assert_eq!(reste.codes(), ["xhtml-not-read garde/page_de_garde.xhtml"]);
}

#[test]
fn fic_22_un_document_au_nom_d_une_partie_bloque() {
    let codes = |fichiers: &[(&str, &str)]| lire(fichiers).codes();
    let texte = ("chapitre1.txt", "Un\n\nDu texte.");
    for manquant in [
        "chapitre 2.md",
        "Kapitel 2.HTML",
        "préface.docx",
        "notes chapitre 1.odt",
        "notes.rtf",
        "partie 2.doc",
        // Le même nom, mais dans une autre partie du livre.
        "partie 2/chapitre 1.pdf",
    ] {
        let attendu = format!("document-not-read {manquant}");
        assert_eq!(codes(&[texte, (manquant, "")]), [attendu]);
    }
    for sans_danger in [
        // L'original d'un texte déjà là.
        "Chapitre 01.docx",
        "originaux/chapitre 1.odt",
        "idées.md",
        "index.html",
    ] {
        let attendu = format!("unknown-file {sans_danger}");
        assert_eq!(codes(&[texte, (sans_danger, "")]), [attendu]);
    }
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
fn txt_5_un_exposant_ou_un_indice_se_colle_a_un_mot() {
    let style = "[style]\nsuperscript = [\"^{text}^\"]\nsubscript = [\"~{text}~\"]";
    let options = options("librifix", style);
    for (texte, attendu) in [
        ("x^2^ + y^2^ = 1", "p x^2^ + y^2^ = 1"),
        ("H~2~O, le 1^er^ mai", "p H~2~O, le 1^er^ mai"),
        ("*x^2^*", "p _x^2^_"),
    ] {
        let lu = lire_avec(&options, &[("chapitre1.txt", &format!("Titre\n\n{texte}"))]);
        assert_eq!(lu.blocs(), [attendu], "{texte}");
        // Les signes ont disparu : ce sont ceux du test qu'on voit.
        let blocs = serde_json::to_string(&lu.livre.parties[0].blocs).unwrap();
        assert!(!blocs.contains('^') && !blocs.contains('~'), "{blocs}");
    }
    for texte in ["2^10 et 3^5", "a^ b^", "^^", "2*3*4"] {
        let lu = lire_avec(&options, &[("chapitre1.txt", &format!("Titre\n\n{texte}"))]);
        let blocs = serde_json::to_string(&lu.livre.parties[0].blocs).unwrap();
        assert!(blocs.contains(texte), "{texte} : {blocs}");
    }
    // Un signe isolé n'empêche pas d'en reconnaître un vrai plus loin.
    let lu = lire_avec(&options, &[("chapitre1.txt", "Titre\n\n2^10 et 3^5, x^2^")]);
    assert!(
        serde_json::to_string(&lu.livre)
            .unwrap()
            .contains("superscript")
    );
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
    assert_eq!(
        lu.blocs(),
        ["p R&D, 3 < 5 > 2, a & b <u>c</u><br/>d"],
        "seul le code est remplacé"
    );
    let codes = [
        "html-codes-read chapitre1.txt",
        "html-not-read chapitre1.txt",
    ];
    assert_eq!(lu.codes(), codes);
    assert_eq!(lu.signalements[0].valeurs["count"], 1);
    assert_eq!(lu.signalements[1].valeurs["count"], 3);

    let sans = options("librifix", "[text]\nhtml-codes = false");
    let lu = lire_avec(&sans, &[("chapitre1.txt", &format!("Titre\n\n{texte}"))]);
    assert_eq!(lu.blocs(), [format!("p {texte}")]);
    assert_eq!(lu.codes(), ["html-not-read chapitre1.txt"]);
    assert_eq!(lu.signalements[0].valeurs["count"], 4);

    let options = options("librifix", "[text]\nhtml = true");
    let texte = "Titre\n\nR&D &amp; &#233;&nbsp;! XX<sup>e</sup> H<sub>2</sub>O<br/>d";
    let lu = lire_avec(&options, &[("chapitre1.txt", texte)]);
    assert_eq!(lu.blocs(), ["p R&D & é\u{a0}! XX^e^ H~2~O⏎d"]);
    assert_eq!(lu.codes(), ["html-codes-read chapitre1.txt"]);
}

#[test]
fn txt_6_un_code_devient_du_texte_et_rien_d_autre() {
    for (ecrit, lu) in [
        // Ce qu'il donne n'est ni une balise, ni un appel, ni un style, ni un autre code.
        ("a &lt;b&gt; c", "a <b> c"),
        ("&amp;amp; et &amp;lt;", "&amp; et &lt;"),
        ("&#42;mot&#42; &#91;1&#93;", "*mot* [1]"),
        // Annulé, inconnu, ou dans une balise, il reste tel quel.
        (r"\&amp; et &eacute;", "&amp; et &eacute;"),
        ("<a href='?a&amp;b'>x</a>", "<a href='?a&amp;b'>x</a>"),
        ("AT&T; R&D; &", "AT&T; R&D; &"),
        ("*Dupont &amp; Fils*", "_Dupont & Fils_"),
    ] {
        assert_eq!(chapitre(ecrit).blocs(), [format!("p {lu}")], "{ecrit}");
    }
    let lu = chapitre("a &lt;b&gt; c");
    assert_eq!(lu.codes(), ["html-codes-read chapitre1.txt"]);
}

#[test]
fn sig_12_un_code_n_est_pas_une_perte() {
    // Dans un titre, une note, et une ligne qui n'est faite que d'espaces.
    let texte = "Dupont &amp; Fils\n\n&nbsp;\nUn caf&#233;[1].\n&amp;\n\nNotes\n[1] R&amp;D.";
    let lu = lire_avec(&options("librifix", ""), &[("chapitre1.txt", texte)]);
    let codes = lu.codes();
    assert!(!codes.iter().any(|c| c.starts_with("text-")), "{codes:?}");
    let blocs = lu.blocs();
    assert!(blocs.contains(&"p &".to_string()), "{blocs:?}");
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

// Table des matières

/// Lit deux chapitres et une table des matières.
fn avec_table(table: &str, chapitre1: &str, chapitre2: &str) -> commun::Lu {
    lire(&[
        ("chapitre1.txt", chapitre1),
        ("chapitre2.txt", chapitre2),
        ("sommaire.txt", table),
    ])
}

/// Rend les intertitres d'une partie.
fn intertitres_de(lu: &commun::Lu, partie: usize) -> Vec<String> {
    let blocs = lu.livre.parties[partie].blocs.iter().map(montrer_bloc);
    blocs.filter(|bloc| bloc.starts_with('h')).collect()
}

/// Rend les codes, sauf ceux de l'analyse des retraits.
fn codes_de_table(lu: &commun::Lu) -> Vec<String> {
    let codes = lu.codes().into_iter();
    codes.filter(|code| !code.starts_with("habit-")).collect()
}

#[test]
fn txt_13_les_titres_de_la_table_sont_retrouves_dans_le_texte() {
    let table = "Table des matières\n\n\
                 Chapitre 1 : Enfance ........ 5\n  Les années d'école ........ 7\n    \
                 Que faire\t9\n  Le départ   12\nLA GUERRE  15\n  Bletchley Park ... 16";
    // Sans signe, sans retrait, et même collés au texte : la table suffit.
    let un =
        format!("Enfance\n\n{LONG}\nLes Années d’École\n{LONG}\nQue faire ?\n{LONG}\nLe départ[1]");
    let deux = format!("La guerre\n\n{LONG}\n**Bletchley Park**\n{LONG}");
    let lu = avec_table(table, &un, &deux);
    let attendus = ["h2 Les Années d’École", "h3 Que faire ?", "h2 Le départ[1]"];
    assert_eq!(intertitres_de(&lu, 0), attendus);
    assert_eq!(intertitres_de(&lu, 1), ["h2 **Bletchley Park**"]);
    assert_eq!(lu.livre.parties.len(), 2, "la table n'est pas une partie");
    let codes = [
        "contents-read sommaire.txt",
        "reference-without-note chapitre1.txt",
    ];
    assert_eq!(codes_de_table(&lu), codes);
    assert_eq!(lu.signalements[0].valeurs["found"], 6);
}

#[test]
fn txt_13_une_ligne_introuvable_est_signalee_et_le_texte_reste() {
    let table = "Enfance\n  Un titre\n  Un oubli\nLa guerre\nLa paix 30";
    let lu = avec_table(
        table,
        &format!("Enfance\n\nUn titre\n{LONG}"),
        "La guerre\n\nFin.",
    );
    assert_eq!(intertitres_de(&lu, 0), ["h2 Un titre"]);
    let codes = [
        "contents-title-missing sommaire.txt:3",
        "contents-line-unknown sommaire.txt:5",
        "contents-read sommaire.txt",
    ];
    assert_eq!(codes_de_table(&lu), codes);
    assert_eq!(lu.signalements[0].valeurs["part"], "chapitre1.txt");
}

#[test]
fn txt_13_un_chapitre_oublie_dans_la_table_est_signale() {
    let lu = avec_table("Chapitre 1", "Enfance", "La guerre");
    let codes = [
        "contents-read sommaire.txt",
        "not-in-contents chapitre2.txt",
    ];
    assert_eq!(codes_de_table(&lu), codes);
}

#[test]
fn txt_13_un_titre_de_chapitre_n_est_pas_confondu_avec_une_partie() {
    let lu = lire(&[
        (
            "chapitre1.txt",
            &format!("Enfance\n\n{LONG}\nConclusion\n{LONG}"),
        ),
        ("conclusion.txt", "Conclusion\n\nFin."),
        ("index.txt", "Enfance\n  Conclusion\nConclusion"),
    ]);
    assert_eq!(intertitres_de(&lu, 0), ["h2 Conclusion"]);
    assert_eq!(codes_de_table(&lu), ["contents-read index.txt"]);
}

#[test]
fn txt_13_un_titre_repete_est_pris_dans_l_ordre() {
    let texte = format!("Enfance\n\nAvant\n{LONG}\nLa paix\n{LONG}\nAvant\n{LONG}\nAvant\n{LONG}");
    let lu = avec_table(
        "Enfance\n  La paix\n    Avant\nLa guerre",
        &texte,
        "La guerre",
    );
    let blocs = lu.blocs();
    assert_eq!(blocs[2], "h2 La paix");
    assert_eq!(blocs[4], "h3 Avant");
}

#[test]
fn txt_13_les_dieses_l_emportent_et_un_desaccord_est_signale() {
    let un = format!("Enfance\n\n## Un\n{LONG}\n### Deux\n{LONG}");
    let lu = avec_table("Enfance\n  Un\n  Deux\nLa guerre", &un, "La guerre");
    assert_eq!(intertitres_de(&lu, 0), ["h2 Un", "h3 Deux"]);
    assert_eq!(
        codes_de_table(&lu)[1..],
        ["contents-level-differs chapitre1.txt:5"]
    );
}

#[test]
fn txt_13_une_table_sans_retrait_peut_numeroter_ses_titres() {
    let table = "1 Enfance\n1.1 L'école\n1.1.1 Les maths\n2 La guerre\n2.1 Bletchley";
    let un = format!("Enfance\n\nL'école\n{LONG}\n1.1.1 Les maths\n{LONG}");
    let lu = avec_table(table, &un, &format!("La guerre\n\nBletchley\n{LONG}"));
    assert_eq!(intertitres_de(&lu, 0), ["h2 L'école", "h3 1.1.1 Les maths"]);
    assert_eq!(intertitres_de(&lu, 1), ["h2 Bletchley"]);
    assert_eq!(codes_de_table(&lu), ["contents-read sommaire.txt"]);
}

#[test]
fn txt_13_la_table_leve_les_doutes_sur_les_retraits() {
    // Le retrait de 6 est rare, donc seulement possible. La table dit que c'est un niveau 3,
    // et l'autre titre au même retrait, qu'elle ne cite pas, le devient aussi.
    let un = format!("Enfance\n\n{LONG}\n\n      Un\n\n{LONG}\n\n      Deux\n\n{LONG}\n\nPartir");
    let table = "Enfance\n  Partir\n    Rien\nLa guerre\n    Un";
    let lu = avec_table(table, &un, "La guerre");
    assert_eq!(intertitres_de(&lu, 0), ["h2 Un", "h2 Deux", "h2 Partir"]);
    let table = "Enfance\n    Un\n  Partir\nLa guerre";
    let lu = avec_table(table, &un, "La guerre");
    assert_eq!(intertitres_de(&lu, 0), ["h3 Un", "h3 Deux", "h2 Partir"]);
    assert_eq!(compter(&lu, "guessed-subheading"), 0);
}

#[test]
fn txt_13_une_annexe_est_reconnue_a_sa_lettre() {
    let lu = lire(&[
        ("annexe 1.txt", &format!("Annexe A : Cartes\n\nUn\n{LONG}")),
        ("annexe 2.txt", &format!("Annexe B : Dates\n\nUn\n{LONG}")),
        ("sommaire.txt", "Annexe A\nAnnexe B\n  Un"),
    ]);
    // Rien d'inconnu : la première annexe garde seulement son titre deviné.
    assert_eq!(codes_de_table(&lu)[0], "contents-read sommaire.txt");
    assert_eq!(intertitres_de(&lu, 1), ["h2 Un"]);
}

#[test]
fn txt_13_les_titres_d_une_partie_inconnue_ne_sont_pas_cherches_ailleurs() {
    let un = format!("Enfance\n\nUn\n{LONG}\nDeux\n{LONG}");
    let lu = avec_table(
        "Enfance\n  Un\nÉpilogue\n  Deux\nLa guerre",
        &un,
        "La guerre",
    );
    assert!(lu.blocs().contains(&"p Deux".to_string()));
    let codes = [
        "contents-part-missing sommaire.txt:3",
        "contents-line-unknown sommaire.txt:4",
        "contents-read sommaire.txt",
    ];
    assert_eq!(codes_de_table(&lu)[..3], codes);
}

#[test]
fn txt_13_une_ligne_du_texte_ne_sert_qu_une_fois() {
    let un = format!("Enfance\n\nUn\n{LONG}\nDeux\n{LONG}");
    let lu = avec_table("Enfance\n  Deux\n  Un\n  Un\nLa guerre", &un, "La guerre");
    assert_eq!(intertitres_de(&lu, 0), ["h2 Un", "h2 Deux"]);
    assert_eq!(
        codes_de_table(&lu)[0],
        "contents-title-missing sommaire.txt:4"
    );
}

#[test]
fn txt_13_le_niveau_se_compte_depuis_la_partie() {
    // Les chapitres n'ont pas tous le même retrait dans la table, leurs titres si.
    let un = format!("Enfance\n\nUn\n{LONG}");
    let deux = format!("La guerre\n\nDeux\n{LONG}");
    let lu = avec_table("Enfance\n    Un\n    La guerre\n        Deux", &un, &deux);
    assert_eq!(intertitres_de(&lu, 0), ["h2 Un"]);
    assert_eq!(intertitres_de(&lu, 1), ["h2 Deux"]);
}

#[test]
fn txt_13_deux_parties_au_meme_titre_sont_prises_dans_l_ordre() {
    let suite = format!("Suite\n\nUn\n{LONG}");
    let lu = lire(&[
        ("chapitre1.txt", &suite),
        ("chapitre2.txt", "La guerre"),
        ("chapitre3.txt", &suite),
        ("sommaire.txt", "La guerre\nSuite\n  Un"),
    ]);
    assert_eq!(intertitres_de(&lu, 2), ["h2 Un"]);
    assert_eq!(codes_de_table(&lu)[1], "not-in-contents chapitre1.txt");
}

#[test]
fn txt_13_deux_niveaux_au_meme_retrait_font_douter() {
    let titre = |nom: &str| format!("    {nom}\n\n{LONG}\n\n");
    let un = format!(
        "Enfance\n\n{}{}{}",
        titre("Un"),
        titre("Deux"),
        titre("Trois")
    );
    let lu = avec_table("Enfance\n  Un\n    Deux\nLa guerre", &un, "La guerre");
    assert_eq!(intertitres_de(&lu, 0), ["h2 Un", "h3 Deux", "h2 Trois"]);
    assert_eq!(compter(&lu, "guessed-subheading"), 1);
}

#[test]
fn txt_13_la_table_sert_meme_si_la_devinette_est_coupee() {
    let options = options("librifix", "[structure]\nguess-subheading = false");
    let un = format!("Enfance\n\nL'école\n{LONG}\n\nLe départ\n{LONG}");
    let lu = lire_avec(
        &options,
        &[("chapitre1.txt", &un), ("toc.txt", "Enfance\n  L'école")],
    );
    assert_eq!(intertitres(&lu), ["h2 L'école"]);
}

#[test]
fn txt_13_une_deuxieme_table_est_signalee() {
    let lu = lire(&[
        ("chapitre1.txt", "a"),
        ("index.txt", "a"),
        ("sommaire.txt", "a"),
    ]);
    assert_eq!(codes_de_table(&lu)[0], "duplicate-contents sommaire.txt");
}

// Divisions

/// Montre le plan d'un livre : `preface part-1[Titre: part-1/chapter-1]`.
fn plan(parties: &[librifix_contrat::livre::Partie]) -> String {
    let montrer_partie = |partie: &librifix_contrat::livre::Partie| {
        if partie.sous_parties.is_empty() {
            return partie.id.clone();
        }
        format!(
            "{}[{}: {}]",
            partie.id,
            montrer(&partie.titre),
            plan(&partie.sous_parties)
        )
    };
    parties
        .iter()
        .map(montrer_partie)
        .collect::<Vec<_>>()
        .join(" ")
}

/// Un livre de trois chapitres, avec une préface et un épilogue.
fn livre_en_divisions(table: &str) -> commun::Lu {
    lire(&[
        ("préface.txt", "Préface"),
        ("chapitre1.txt", &format!("Enfance[1]\n\nUn\n{LONG}[1]")),
        ("notes chapitre 1.txt", "[1] Une note."),
        ("chapitre2.txt", "La guerre\n\nphoto.png"),
        ("chapitre3.txt", "La paix"),
        ("épilogue.txt", "Épilogue"),
        ("photo.png", "1"),
        ("sommaire.txt", table),
    ])
}

#[test]
fn fic_11_la_table_cree_les_divisions() {
    let table = "Préface\nPremière partie : Les débuts ... 5\n  Enfance\n    Un\n\
                 Vers la fin\n  La guerre\n  La paix\nÉpilogue";
    let lu = livre_en_divisions(table);
    let attendu = "preface \
                   part-1[Première partie : Les débuts: part-1/chapter-1] \
                   part-2[Vers la fin: part-2/chapter-2 part-2/chapter-3] \
                   epilogue";
    assert_eq!(plan(&lu.livre.parties), attendu);
    assert_eq!(codes_de_table(&lu), ["contents-read sommaire.txt"]);
    assert_eq!(lu.signalements[0].valeurs["found"], 8);

    // Les notes, les titres et les images suivent leur chapitre.
    let chapitre = &lu.livre.parties[1].sous_parties[0];
    assert_eq!(montrer(&chapitre.titre), "Enfance<part-1/chapter-1/note-1>");
    assert_eq!(chapitre.notes[0].id, "part-1/chapter-1/note-1");
    assert_eq!(montrer_bloc(&chapitre.blocs[0]), "h2 Un");
    assert_eq!(librifix_contrat::liens::verifier(&lu.livre).unwrap(), []);
    assert!(lu.sortie.join("media/photo.png").exists());
}

#[test]
fn fic_11_une_division_nommee_n_a_pas_besoin_de_retrait() {
    let table =
        "Préface\nPARTIE I\nEnfance\n  Un\nPartie II - La fin\nLa guerre\nLa paix\nÉpilogue";
    let lu = livre_en_divisions(table);
    let attendu = "preface part-1[PARTIE I: part-1/chapter-1] \
                   part-2[Partie II - La fin: part-2/chapter-2 part-2/chapter-3] epilogue";
    assert_eq!(plan(&lu.livre.parties), attendu);
}

/// Essaie chaque nom de division fourni, dans les 26 langues, sans retrait.
#[test]
fn fic_11_chaque_nom_de_division_est_reconnu() {
    let options = options("librifix", "");
    let noms = options["files"]["division"].as_array().unwrap();
    assert!(noms.len() > 700);
    // Un nom par chapitre : une seule lecture en essaie cent.
    for noms in noms.chunks(100) {
        let mut fichiers = Vec::new();
        let mut table = String::new();
        for (i, nom) in (1..).zip(noms) {
            let nom = nom
                .as_str()
                .unwrap()
                .replace("{n}", "3")
                .replace("{roman}", "IV");
            fichiers.push((format!("chapitre {i}.txt"), format!("Titre numéro {i}")));
            table += &format!("{nom} : Un nom\nTitre numéro {i}\n");
        }
        fichiers.push(("index.txt".to_string(), table));
        let fichiers: Vec<(&str, &str)> = fichiers.iter().map(|(n, t)| (&**n, &**t)).collect();
        let lu = lire_avec(&options, &fichiers);
        assert_eq!(codes_de_table(&lu), ["contents-read index.txt"]);
        assert_eq!(lu.livre.parties.len(), noms.len());
    }
}

#[test]
fn fic_11_sous_un_chapitre_une_section_est_un_titre() {
    let texte = format!("Enfance\n\nSection 1\n{LONG}\nPartie II : Suite\n{LONG}");
    let table = "Enfance\n  Section 1\n  Partie II : Suite\n  Section 3\nLa guerre";
    let lu = avec_table(table, &texte, "La guerre");
    assert_eq!(plan(&lu.livre.parties), "chapter-1 chapter-2");
    assert_eq!(
        intertitres_de(&lu, 0),
        ["h2 Section 1", "h2 Partie II : Suite"]
    );
    assert_eq!(
        codes_de_table(&lu)[0],
        "contents-title-missing sommaire.txt:4"
    );
}

#[test]
fn fic_13_un_doute_sur_la_structure_est_dit_clairement() {
    let table = "Préface\nLes débuts\nEnfance\nLa guerre\nChapitre 9\nLa paix\n\
                 Partie II\nAnnexes\n  Rien\nÉpilogue";
    let lu = livre_en_divisions(table);
    // Rien n'est décidé à la place de l'utilisateur.
    let attendu = "preface chapter-1 chapter-2 chapter-3 epilogue";
    assert_eq!(plan(&lu.livre.parties), attendu);
    let codes = [
        "maybe-division sommaire.txt:2",
        "contents-part-missing sommaire.txt:5",
        "empty-division sommaire.txt:7",
        "contents-line-unknown sommaire.txt:8",
        "contents-line-unknown sommaire.txt:9",
    ];
    assert_eq!(codes_de_table(&lu)[..5], codes);
}

#[test]
fn fic_12_les_parties_suivent_l_ordre_de_la_table() {
    let lu = livre_en_divisions("La paix\nEnfance\n  Un\nLa guerre\nPréface");
    // L'épilogue, oublié, reste après le chapitre qui le précède.
    let attendu = "chapter-3 epilogue chapter-1 chapter-2 preface";
    assert_eq!(plan(&lu.livre.parties), attendu);
    assert_eq!(compter(&lu, "order-from-contents"), 1);
    // Chaque texte est resté avec sa partie.
    assert_eq!(
        montrer(&lu.livre.parties[2].titre),
        "Enfance<chapter-1/note-1>"
    );
    assert_eq!(montrer(&lu.livre.parties[4].titre), "Préface");
}

#[test]
fn fic_12_l_ordre_des_reglages_l_emporte_sur_la_table() {
    let options = options("librifix", "order = [\"chapitre2\", \"chapitre1\"]");
    let fichiers = [
        ("chapitre1.txt", "Enfance"),
        ("chapitre2.txt", "La guerre"),
        ("sommaire.txt", "Partie I\n  Enfance\n  La guerre"),
    ];
    let lu = lire_avec(&options, &fichiers);
    assert_eq!(
        plan(&lu.livre.parties),
        "part-1[Partie I: part-1/chapter-2 part-1/chapter-1]"
    );
    assert_eq!(compter(&lu, "order-from-contents"), 0);
    // L'utilisateur a déjà répondu : il n'y a plus de question.
    assert!(contradictions(&lu).is_empty());
}

// Dossiers

#[test]
fn fic_14_un_dossier_par_partie_donne_les_divisions() {
    let lu = lire(&[
        ("introduction.txt", "Avant tout"),
        ("partie1/partie1.txt", "Les débuts[1]\n\nDeux mots."),
        ("partie1/notes partie 1.txt", "[1] Une note de partie."),
        ("partie1/introduction.txt", "Ouverture"),
        ("partie1/chapitre1.txt", "Enfance"),
        ("partie1/chapitre2.txt", "École[1]"),
        ("partie1/notes chapitre 2.txt", "[1] Une note."),
        ("Partie 2/chapitre1.txt", "Guerre[1]"),
        ("Partie 2/notes chapitre 1.txt", "[1] Une autre."),
        ("annexe1.txt", "Cartes"),
    ]);
    let attendu = "introduction \
                   part-1[Les débuts<part-1/note-1>: part-1/introduction part-1/chapter-1 part-1/chapter-2] \
                   part-2[Partie 2: part-2/chapter-1] \
                   appendix-1";
    assert_eq!(plan(&lu.livre.parties), attendu);
    // La numérotation repart à 1 sans être une anomalie.
    assert_eq!(lu.codes(), ["division-title-from-folder Partie 2"]);

    // Chaque texte et chaque note est resté à sa place.
    let [_, premiere, seconde, _] = &lu.livre.parties[..] else {
        panic!("quatre parties");
    };
    assert_eq!(montrer_bloc(&premiere.blocs[0]), "p Deux mots.");
    assert_eq!(
        montrer_bloc(&premiere.notes[0].blocs[0]),
        "p Une note de partie."
    );
    let ecole = &premiere.sous_parties[2];
    assert_eq!(montrer(&ecole.titre), "École<part-1/chapter-2/note-1>");
    let guerre = &seconde.sous_parties[0];
    assert_eq!(montrer_bloc(&guerre.notes[0].blocs[0]), "p Une autre.");
    assert_eq!(librifix_contrat::liens::verifier(&lu.livre).unwrap(), []);
}

#[test]
fn fic_14_les_divisions_s_emboitent_et_le_rangement_ne_compte_pas() {
    let lu = lire(&[
        ("textes/livre1/partie1/chapitre1.txt", "Un"),
        ("textes/livre1/partie2/suite/chapitre2.txt", "Deux"),
        ("textes/livre1/livre1.txt", "Origines"),
        ("textes/livre2/chapitre3.txt", "Trois[1]"),
        ("notes/livre2/notes chapitre 3.txt", "[1] Ailleurs."),
        ("textes/livre2.txt", "Suites"),
    ]);
    let attendu = "part-1[Origines: part-1/part-1[Partie 1: part-1/part-1/chapter-1] \
                   part-1/part-2[Partie 2: part-1/part-2/chapter-2]] \
                   part-2[Suites: part-2/chapter-3]";
    assert_eq!(plan(&lu.livre.parties), attendu);
    assert_eq!(lu.livre.parties[1].sous_parties[0].notes.len(), 1);
    assert_eq!(compter(&lu, "division-title-from-folder"), 2);
    assert_eq!(lu.signalements.len(), 2, "{:?}", lu.codes());
}

/// Lit des chapitres rangés dans des dossiers, et rend l'ordre obtenu et les anomalies.
fn chapitres(chemins: &[&str], ordre: &str) -> (Vec<String>, Vec<String>) {
    let fichiers: Vec<(String, &str)> = chemins
        .iter()
        .map(|chemin| (format!("{chemin}.txt"), *chemin))
        .collect();
    let fichiers: Vec<(&str, &str)> = fichiers.iter().map(|(n, t)| (n.as_str(), *t)).collect();
    let lu = lire_avec(&options("librifix", ordre), &fichiers);
    let mut titres = Vec::new();
    let mut a_voir: Vec<_> = lu.livre.parties.iter().rev().collect();
    while let Some(partie) = a_voir.pop() {
        if partie.sous_parties.is_empty() {
            titres.push(montrer(&partie.titre));
        }
        a_voir.extend(partie.sous_parties.iter().rev());
    }
    let mut codes = lu.codes();
    codes.retain(|code| !code.starts_with("division-title-from-folder"));
    (titres, codes)
}

#[test]
fn fic_7_la_numerotation_peut_continuer_ou_repartir() {
    let codes = |chemins: &[&str]| chapitres(chemins, "").1;
    let aucun: [&str; 0] = [];
    assert_eq!(
        codes(&[
            "partie1/chapitre1",
            "partie1/chapitre2",
            "partie2/chapitre3"
        ]),
        aucun
    );
    assert_eq!(
        codes(&[
            "partie1/chapitre1",
            "partie1/chapitre2",
            "partie2/chapitre1"
        ]),
        aucun
    );
    let trou = chapitres(&["partie1/chapitre1", "partie2/chapitre4"], "").1;
    assert_eq!(trou, ["missing-number partie2/chapitre4.txt"]);
    let trou = ["partie1/chapitre1", "partie3/chapitre1"];
    assert_eq!(codes(&trou), ["missing-number partie3"]);
    // La partie 2 recommence, mais sans son chapitre 1.
    let trou = [
        "partie1/chapitre1",
        "partie1/chapitre2",
        "partie2/chapitre2",
    ];
    assert_eq!(codes(&trou), ["missing-number partie2/chapitre2.txt"]);
}

#[test]
fn fic_14_l_ordre_des_dossiers_vient_du_numero_ou_des_chapitres() {
    let (titres, codes) = chapitres(&["partie 10/chapitre1", "partie 9/chapitre1"], "");
    assert_eq!(titres, ["partie 9/chapitre1", "partie 10/chapitre1"]);
    assert!(codes.is_empty(), "{codes:?}");

    let (titres, codes) = chapitres(
        &["deuxième partie/chapitre2", "première partie/chapitre1"],
        "",
    );
    let attendus = ["première partie/chapitre1", "deuxième partie/chapitre2"];
    assert_eq!(titres, attendus);
    assert!(codes.is_empty(), "{codes:?}");

    let (_, codes) = chapitres(&["tome 2/chapitre1", "partie 2/chapitre1"], "");
    let douteux = [
        "division-order-unknown partie 2",
        "division-order-unknown tome 2",
    ];
    assert_eq!(codes.len(), 2, "{codes:?}");
    assert!(douteux.iter().all(|d| codes.contains(&d.to_string())));

    // Ici, rien ne dit laquelle est la première.
    let sans_ordre = ["deuxième partie/chapitre1", "première partie/chapitre1"];
    let (_, codes) = chapitres(&sans_ordre, "");
    let douteux = [
        "division-order-unknown deuxième partie",
        "division-order-unknown première partie",
    ];
    assert_eq!(codes, douteux);
    let ordre = "order = [\"première partie\", \"deuxième partie\"]";
    let (titres, codes) = chapitres(&sans_ordre, ordre);
    assert_eq!(titres, [sans_ordre[1], sans_ordre[0]]);
    assert!(codes.is_empty(), "{codes:?}");
}

#[test]
fn fic_14_deux_livres_peuvent_avoir_leur_partie_1() {
    let lu = lire(&[
        ("livre2/partie1/chapitre1.txt", "Un"),
        ("livre3/partie1/chapitre1.txt", "Deux"),
    ]);
    // Le numéro est celui du dossier, pas sa place dans le livre.
    let attendu = "part-2[Livre 2: part-2/part-1[Partie 1: part-2/part-1/chapter-1]] \
                   part-3[Livre 3: part-3/part-1[Partie 1: part-3/part-1/chapter-1]]";
    assert_eq!(plan(&lu.livre.parties), attendu);
}

#[test]
fn fic_15_un_texte_vide_laisse_son_nom_au_dossier() {
    let lu = lire(&[("partie1/partie1.txt", ""), ("partie1/chapitre1.txt", "Un")]);
    assert_eq!(montrer(&lu.livre.parties[0].titre), "Partie 1");
    assert_eq!(lu.codes(), ["empty-text partie1/partie1.txt"]);
}

#[test]
fn fic_3_l_ordre_peut_citer_un_chapitre_dans_son_dossier() {
    let chemins = [
        "partie1/chapitre1",
        "partie1/chapitre2",
        "partie2/chapitre1",
        "partie2/chapitre2",
    ];
    let ordre = "order = [\"partie1\", \"partie2/chapitre2.txt\", \"partie2/chapitre1\"]";
    let (titres, codes) = chapitres(&chemins, ordre);
    assert_eq!(titres, [chemins[0], chemins[1], chemins[3], chemins[2]]);
    assert!(codes.is_empty(), "{codes:?}");
}

#[test]
fn fic_13_un_doute_sur_un_dossier_est_signale() {
    // Un chapitre hors des parties, et un dossier au nom libre.
    let chemins = ["chapitre1", "chapitre2", "partie1/chapitre3"];
    let (titres, codes) = chapitres(&chemins, "");
    assert_eq!(titres, chemins);
    assert_eq!(codes, ["chapters-outside-divisions chapitre1.txt"]);

    let debuts = ["Les débuts/chapitre1", "Les débuts/chapitre2", "chapitre3"];
    let codes = chapitres(&debuts, "").1;
    assert_eq!(codes, ["maybe-division-folder Les débuts"]);

    // Ranger tous les textes ensemble, ou un chapitre par dossier, n'a rien de douteux.
    let rangements = [
        ["textes/chapitre1", "textes/chapitre2", "textes/chapitre3"],
        ["a/chapitre1", "b/chapitre2", "c/chapitre3"],
        [
            "partie1/chapitre1",
            "partie1/chapitre2",
            "partie1/x/chapitre3",
        ],
    ];
    for chemins in rangements {
        let (titres, codes) = chapitres(&chemins, "");
        assert_eq!(titres, chemins);
        assert!(codes.is_empty(), "{codes:?}");
    }
}

#[test]
fn fic_13_ce_qui_ne_peut_pas_etre_range_bloque() {
    let lu = lire(&[
        ("Les débuts/chapitre1.txt", "a"),
        ("La suite/chapitre1.txt", "b"),
        ("partie3.txt", "Sans dossier"),
        ("partie1/chapitre2.txt", "c"),
        ("partie2/chapitre2.txt", "d"),
        ("notes chapitre 2.txt", "[1] À qui ?"),
        ("notes partie 1.txt", "[1] Une partie sans texte."),
    ]);
    let bloquants: Vec<String> = lu
        .signalements
        .iter()
        .zip(lu.codes())
        .filter(|(s, _)| s.gravite == Gravite::Bloquant)
        .map(|(_, code)| code)
        .collect();
    let attendus = [
        "duplicate-part-in-folders La suite/chapitre1.txt",
        "division-without-folder partie3.txt",
        "ambiguous-notes notes chapitre 2.txt",
        "notes-without-text notes partie 1.txt",
    ];
    assert_eq!(bloquants, attendus);

    // Les notes de la partie 1 ne vont pas à la partie 2, même si elle seule a un texte.
    let lu = lire(&[
        ("partie1/chapitre1.txt", "a"),
        ("partie1/notes partie 1.txt", "[1] b"),
        ("partie2/partie2.txt", "c"),
    ]);
    let attendu = "notes-without-text partie1/notes partie 1.txt".to_string();
    assert!(lu.codes().contains(&attendu));
}

#[test]
fn fic_14_la_table_ne_prend_pas_une_division_pour_un_chapitre() {
    let lu = lire(&[
        (
            "partie1/partie1.txt",
            &format!("Les débuts\n\nEnfance\n{LONG}"),
        ),
        ("partie1/chapitre1.txt", "Enfance"),
        ("index.txt", "Les débuts\n  Enfance"),
    ]);
    let bloc = &lu.livre.parties[0].blocs[0];
    // Le « Enfance » de la table est le chapitre : dans la partie, ce n'est qu'un doute.
    assert_eq!(compter(&lu, "guessed-subheading"), 1, "{bloc:?}");
}

#[test]
fn img_3_l_image_la_plus_proche_l_emporte() {
    let lu = lire(&[
        (
            "partie1/chapitre1.txt",
            "a\n\ncarte.png\nplan.png\nseule.png\nimg/x.png",
        ),
        ("partie2/chapitre1.txt", "b\n\ncarte.png\ndeux.png"),
        ("partie1/carte.png", "1"),
        ("partie1/images/carte.png", "1 bis"),
        ("partie2/images/carte.png", "2"),
        ("plan.png", "3"),
        ("ailleurs/seule.png", "4"),
        ("img/x.png", "5"),
        // Le même nom deux fois dans la partie 2 : rien ne dit laquelle.
        ("partie2/a/deux.png", "6"),
        ("partie2/b/deux.png", "7"),
        // La couverture du livre est à la racine.
        ("Partie1/cover.png", "8"),
        ("cover.png", "9"),
    ]);
    let blocs = |partie: usize| -> Vec<String> {
        let chapitre = &lu.livre.parties[partie].sous_parties[0];
        chapitre.blocs.iter().map(montrer_bloc).collect()
    };
    let attendus = [
        "img partie1/carte.png | ",
        "img plan.png | ",
        "img ailleurs/seule.png | ",
        "img img/x.png | ",
    ];
    assert_eq!(blocs(0), attendus);
    assert_eq!(blocs(1), ["img partie2/images/carte.png | ", "p deux.png"]);
    assert_eq!(lu.livre.couverture.as_deref(), Some("cover.png"));
}

// Une partie dans un seul fichier

/// Montre un livre entier, sans les lignes d'origine, qui changent avec les fichiers.
fn contenu(parties: &[librifix_contrat::livre::Partie]) -> Vec<String> {
    let mut lignes = Vec::new();
    for partie in parties {
        lignes.push(format!("{} = {}", partie.id, montrer(&partie.titre)));
        lignes.extend(partie.blocs.iter().map(montrer_bloc));
        for note in &partie.notes {
            lignes.push(note.id.clone());
            lignes.extend(note.blocs.iter().map(montrer_bloc));
        }
        lignes.extend(contenu(&partie.sous_parties));
    }
    lignes
}

#[test]
fn fic_16_un_fichier_coupe_donne_le_meme_livre_que_des_dossiers() {
    let (un, deux) = (
        "Chapitre 1 : Enfance\n\nIl naît[1].\n\nNotes\n[1] En juin.\n",
        "Chapitre 2 : Guerre\n\nBletchley[1].\n\n[1] Au nord.\n",
    );
    let intro = "Les débuts\n\nQuelques mots.\n";
    let trois = "Chapitre 3 : Paix\n\nManchester.\n";
    let coupes = lire(&[
        ("introduction.txt", "Avant"),
        ("partie1.txt", &format!("{intro}\n{un}\n{deux}")),
        ("partie2.txt", trois),
    ]);
    let ranges = lire(&[
        ("introduction.txt", "Avant"),
        ("partie1/partie1.txt", intro),
        ("partie1/chapitre1.txt", un),
        ("partie1/chapitre2.txt", deux),
        ("partie2/chapitre3.txt", trois),
    ]);
    assert_eq!(
        contenu(&coupes.livre.parties),
        contenu(&ranges.livre.parties)
    );
    let attendu = "introduction \
                   part-1[Les débuts: part-1/chapter-1 part-1/chapter-2] \
                   part-2[Partie 2: part-2/chapter-3]";
    assert_eq!(plan(&coupes.livre.parties), attendu);
    // Les signalements donnent la vraie ligne du fichier.
    let codes = [
        "end-notes-found partie1.txt:10",
        "end-notes-guessed partie1.txt:16",
        "division-title-from-folder partie2.txt",
    ];
    assert_eq!(coupes.codes(), codes);
    let ligne = |partie: &librifix_contrat::livre::Partie| {
        let origine = partie.sous_parties[0].blocs[0].origine.clone().unwrap();
        (origine.fichier.unwrap(), origine.ligne.unwrap())
    };
    assert_eq!(
        ligne(&coupes.livre.parties[1]),
        ("partie1.txt".to_string(), 7)
    );
}

/// Lit une partie en un seul fichier, et rend les titres de ses chapitres et les anomalies.
fn partie_coupee(texte: &str) -> (Vec<String>, Vec<String>) {
    let lu = lire(&[("partie1.txt", texte)]);
    let mut titres = Vec::new();
    for partie in &lu.livre.parties {
        titres.extend(partie.sous_parties.iter().map(|c| montrer(&c.titre)));
    }
    let mut codes = lu.codes();
    codes.retain(|code| !code.starts_with("division-title"));
    (titres, codes)
}

#[test]
fn fic_16_les_facons_de_nommer_un_chapitre() {
    for (ligne, titre) in [
        ("Chapitre 1", "Chapitre 1"),
        ("CHAPITRE 1.", "CHAPITRE 1."),
        ("Chapitre 1 :", "Chapitre 1 :"),
        ("Chapitre I", "Chapitre I"),
        ("Chapitre premier", "Chapitre premier"),
        ("Chapitre 1er", "Chapitre 1er"),
        ("*Chapitre 1*", "_Chapitre 1_"),
        ("Chapitre 1 – Que faire ?", "Chapitre 1 – Que faire ?"),
        ("Chapitre 1 Enfance", "Chapitre 1 Enfance"),
        ("1. Kapitel: Kindheit", "1. Kapitel: Kindheit"),
        ("Глава 1. Детство", "Глава 1. Детство"),
        ("# Enfance", "Enfance"),
        ("# Chapitre 1 : Enfance", "Chapitre 1 : Enfance"),
        ("Chapitre 1\nEnfance", "Chapitre 1⏎Enfance"),
        ("Chapitre 1\nOù est Ada ?", "Chapitre 1⏎Où est Ada ?"),
        ("# Autre histoire", "Autre histoire"),
        ("Chapitre 1 : Enfance\nIl pleut", "Chapitre 1 : Enfance"),
    ] {
        let texte = format!("Les débuts\n\n{ligne}\n\n{LONG}\n\nChapitre 2\n\n{LONG}");
        let (titres, codes) = partie_coupee(&texte);
        assert_eq!(titres, [titre, "Chapitre 2"], "{ligne}");
        assert!(codes.is_empty(), "{ligne} : {codes:?}");
    }
}

#[test]
fn fic_16_une_phrase_ne_commence_pas_un_chapitre() {
    for ligne in [
        "Voir le chapitre 2",
        "chapitre 2",
        "Chapitre 2 montre le contraire",
        "Chapitre 2 : il y arrive enfin, et ne repart plus.",
        "Les chapitres 2",
        "#Chapitre",
        "\\Chapitre 2",
        "\\# Titre",
    ] {
        let texte = format!("Chapitre 1\n\n{LONG}\n\n{ligne}\n\n{LONG}");
        let (titres, _) = partie_coupee(&texte);
        assert_eq!(titres, ["Chapitre 1"], "{ligne}");
    }
    // Le signe d'annulation ne reste pas dans le livre.
    let lu = lire(&[("partie1.txt", "# Un\n\na\n\\Chapitre 2\nb")]);
    let blocs = &lu.livre.parties[0].sous_parties[0].blocs;
    assert_eq!(montrer_bloc(&blocs[1]), "p Chapitre 2");
    // Sous « Chapitre 1 », ce qui touche un paragraphe n'est pas un titre.
    let (titres, _) = partie_coupee("Chapitre 1\nIl pleut\nIl vente");
    assert_eq!(titres, ["Chapitre 1"]);
}

#[test]
fn fic_16_des_titres_sans_numero_gardent_l_ordre_du_fichier() {
    let (titres, codes) =
        partie_coupee("# Zoé\n\na\n\n# Ada\n\nb\n\nChapitre 7\n\nc\n\n# Eve\n\nd");
    assert_eq!(titres, ["Zoé", "Ada", "Chapitre 7", "Eve"]);
    assert_eq!(codes, ["missing-number partie1.txt:9"]);
    // « Chapitre premier » compte pour un, dans chaque partie.
    let partie = "Chapitre premier\n\na\n\nChapitre II\n\nb";
    let lu = lire(&[("partie1.txt", partie), ("partie2.txt", partie)]);
    assert_eq!(compter(&lu, "missing-number"), 0);
    // « # Épilogue » est un épilogue, à sa place dans le fichier.
    let lu = lire(&[(
        "partie1.txt",
        "Chapitre 1\n\na\n\n# Épilogue\n\nb\n\nChapitre 2\n\nc",
    )]);
    let attendu = "part-1[Partie 1: part-1/chapter-1 part-1/epilogue part-1/chapter-2]";
    assert_eq!(plan(&lu.livre.parties), attendu);
}

#[test]
fn fic_16_un_chapitre_vide_reste_un_chapitre() {
    for texte in ["Chapitre 1\n\nChapitre 2\n\nb", "# Un\n\n# Deux\n\nb"] {
        assert_eq!(partie_coupee(texte).0.len(), 2, "{texte}");
    }
}

#[test]
fn txt_4_un_titre_peut_suivre_le_nom_du_chapitre() {
    let lu = lire(&[("chapitre1.txt", "Chapitre 1\nEnfance\n\nTexte.")]);
    assert_eq!(montrer(&lu.livre.parties[0].titre), "Chapitre 1⏎Enfance");
    assert_eq!(lu.blocs(), ["p Texte."]);
    // Sans le nom du chapitre, le titre est la première ligne, et elle seule.
    let lu = lire(&[("chapitre1.txt", "Enfance\nLondres\n\nTexte.")]);
    assert_eq!(montrer(&lu.livre.parties[0].titre), "Enfance");
    // Une note n'est pas un titre, même si elle commence par un chiffre.
    let texte = "# A\n\nTexte (1).\n\nChapitre 2\n1) Une note seule";
    let lu = lire_avec(&options("parentheses", ""), &[("partie1.txt", texte)]);
    let chapitre = &lu.livre.parties[0].sous_parties[1];
    assert_eq!(montrer(&chapitre.titre), "Chapitre 2");
}

#[test]
fn fic_16_un_sommaire_dans_la_partie_ne_la_coupe_pas() {
    let suite = format!("Chapitre 1\n\n{LONG}\n\nChapitre 2\n\n{LONG}");
    // Un sommaire, puis de l'introduction, puis les vrais chapitres.
    let texte = format!("Les débuts\n\nChapitre 1\nChapitre 2\nUn mot.\n\n{suite}");
    let lu = lire(&[("partie1.txt", &texte)]);
    assert_eq!(lu.livre.parties[0].blocs.len(), 3);
    assert_eq!(lu.livre.parties[0].sous_parties.len(), 2);
    assert_eq!(lu.codes(), ["chapter-names-kept partie1.txt:3"]);

    // Seulement une liste : rien ne dit où sont les chapitres.
    let (titres, codes) = partie_coupee("Les débuts\n\nChapitre 1\nChapitre 2\nChapitre 3");
    assert!(titres.is_empty());
    let attendus = [
        "chapter-list partie1.txt:3",
        "division-without-folder partie1.txt",
        "no-text -",
    ];
    assert_eq!(codes, attendus);
    // Avec un dossier, c'est l'introduction de la partie, et le texte y reste.
    let lu = lire(&[
        (
            "partie1/partie1.txt",
            "Les débuts\n\nChapitre 1\nChapitre 2",
        ),
        ("partie1/chapitre1.txt", "Un"),
        ("partie1/chapitre2.txt", "Deux"),
    ]);
    assert_eq!(lu.livre.parties[0].blocs.len(), 2);
    assert_eq!(lu.codes(), ["chapter-list partie1/partie1.txt:3"]);
}

#[test]
fn fic_16_un_chapitre_en_double_bloque() {
    let (_, codes) = partie_coupee("Chapitre 1\n\na\n\nChapitre 1\n\nb");
    assert_eq!(codes, ["duplicate-chapter partie1.txt:5"]);
    let lu = lire(&[
        ("partie1/chapitre2.txt", "Deux"),
        ("partie1/partie1.txt", "Chapitre 1\n\na\n\nChapitre 2\n\nb"),
    ]);
    assert!(
        lu.codes()
            .contains(&"duplicate-part partie1/partie1.txt:5".to_string())
    );
}

#[test]
fn fic_16_un_fichier_coupe_se_complete_avec_un_dossier() {
    let lu = lire(&[
        (
            "partie1.txt",
            "Les débuts\n\nChapitre 1\n\na\n\nChapitre 3\n\nc\n\n# Sans numéro\n\nd",
        ),
        ("partie1/chapitre2.txt", "Deux"),
    ]);
    let attendu =
        "part-1[Les débuts: part-1/chapter part-1/chapter-1 part-1/chapter-2 part-1/chapter-3]";
    assert_eq!(plan(&lu.livre.parties), attendu);
    // Rien ne dit où va celui qui n'a pas de numéro.
    assert_eq!(lu.codes(), ["chapter-order-unknown partie1.txt:11"]);
    // Le dossier où est rangé le fichier coupé n'est pas une division possible.
    let lu = lire(&[
        (
            "textes/partie1.txt",
            "Un\n\nChapitre 1\n\na\n\nChapitre 2\n\nb",
        ),
        ("textes/partie1/chapitre3.txt", "Trois"),
    ]);
    assert!(lu.codes().is_empty(), "{:?}", lu.codes());
}

#[test]
fn fic_13_une_autre_partie_dans_le_texte_est_signalee() {
    let texte = format!("Chapitre 1\n\n{LONG}\n\nÉpilogue\n\n{LONG}\n\nPartie 2\n\n{LONG}");
    let (titres, codes) = partie_coupee(&texte);
    assert_eq!(titres, ["Chapitre 1"]);
    let attendus = [
        "part-name-in-text partie1.txt:5",
        "part-name-in-text partie1.txt:9",
    ];
    assert_eq!(codes[..2], attendus);
    // Un fichier de chapitre n'est jamais coupé, mais c'est dit.
    let texte = "Chapitre 1\n\nTexte.\n\nChapitre 1\n\nChapitre 2\nLa guerre\n\nChapitre 3";
    let lu = lire(&[("chapitre1.txt", texte)]);
    assert_eq!(plan(&lu.livre.parties), "chapter-1");
    assert_eq!(lu.blocs().len(), 5);
    assert_eq!(lu.codes()[0], "chapter-in-text chapitre1.txt:7");
    assert_eq!(lu.signalements[0].valeurs["count"], 2);
}

#[test]
fn fic_3_l_ordre_peut_citer_un_fichier_coupe() {
    let fichiers = [
        ("partie1.txt", "# A\n\na\n\n# B\n\nb"),
        ("partie2.txt", "# C\n\nc"),
    ];
    let options = options("librifix", "order = [\"partie2\", \"partie1\"]");
    let lu = lire_avec(&options, &fichiers);
    assert_eq!(
        plan(&lu.livre.parties),
        "part-2[Partie 2: part-2/chapter] part-1[Partie 1: part-1/chapter part-1/chapter#2]"
    );
    assert_eq!(compter(&lu, "not-in-order"), 0);
}

#[test]
fn txt_13_la_table_trouve_les_deux_lignes_d_un_titre() {
    let texte = format!("Chapitre 1\nEnfance\n\nUn\n{LONG}\n\nChapitre 2\nGuerre\n\nb");
    let lu = lire(&[
        ("partie1.txt", &texte),
        ("index.txt", "Enfance\n  Un\nGuerre"),
    ]);
    let enfance = &lu.livre.parties[0].sous_parties[0];
    assert_eq!(montrer_bloc(&enfance.blocs[0]), "h2 Un");
    assert_eq!(compter(&lu, "contents-line-unknown"), 0);
}

// Croiser les dossiers et la table

/// Deux parties dans des dossiers, avec une introduction pour le livre et pour la première.
fn livre_croise(table: &str) -> commun::Lu {
    lire(&[
        ("introduction.txt", "Avant tout"),
        ("partie1/introduction.txt", "Ouverture"),
        ("partie1/chapitre1.txt", "Enfance"),
        ("partie1/chapitre2.txt", "École"),
        ("partie2/chapitre1.txt", "Guerre"),
        ("partie2/chapitre2.txt", "Paix"),
        ("épilogue.txt", "Fin"),
        ("index.txt", table),
    ])
}

/// Rend les anomalies, sauf le bilan de la table et la note sur l'ordre.
fn desaccords(lu: &commun::Lu) -> Vec<String> {
    let mut codes = lu.codes();
    codes.retain(|code| !code.starts_with("contents-read") && !code.starts_with("order-from"));
    codes
}

const PARTIE_1: &str = "part-1/introduction part-1/chapter-1 part-1/chapter-2";
const PARTIE_2: &str = "part-2/chapter-1 part-2/chapter-2";

#[test]
fn fic_17_la_table_donne_leur_titre_aux_dossiers() {
    for (table, titres) in [
        // Le nom du dossier, écrit autrement.
        (
            "Avant tout\nPartie I : Les débuts\n  Introduction\n  Chapitre 1\n  Chapitre 2\n\
             PARTIE 2 - La fin\n  Chapitre 1\n  Chapitre 2\nÉpilogue",
            ["Partie I : Les débuts", "PARTIE 2 - La fin"],
        ),
        // Sans retrait.
        (
            "Introduction\nPartie 1\nIntroduction\nChapitre 1\nChapitre 2\n\
             Partie 2\nChapitre 1\nChapitre 2\nÉpilogue",
            ["Partie 1", "Partie 2"],
        ),
        // Un nom sans numéro, avec et sans retrait : ses chapitres le font reconnaître.
        (
            "Avant tout\nPremière partie\n  Ouverture\n  Enfance\n  École\n\
             Deuxième partie\n  Guerre\n  Paix\nFin",
            ["Première partie", "Deuxième partie"],
        ),
        (
            "Avant tout\nPremière partie\nOuverture\nEnfance\nÉcole\n\
             Deuxième partie\nGuerre\nPaix\nFin",
            ["Première partie", "Deuxième partie"],
        ),
        (
            "Avant tout\nLes débuts\n  Ouverture\n  Enfance\n  École\nLa fin\n  Guerre\n  Paix\nFin",
            ["Les débuts", "La fin"],
        ),
    ] {
        let lu = livre_croise(table);
        let attendu = format!(
            "introduction part-1[{}: {PARTIE_1}] part-2[{}: {PARTIE_2}] epilogue",
            titres[0], titres[1]
        );
        assert_eq!(plan(&lu.livre.parties), attendu, "{table}");
        let aucun: [&str; 0] = [];
        assert_eq!(desaccords(&lu), aucun, "{table}");
    }
}

#[test]
fn fic_17_la_table_donne_l_ordre_des_dossiers() {
    let table = "Partie 2\n  Chapitre 2\n  Chapitre 1\nAvant tout\nPartie 1\n  Ouverture\n  École\n  Enfance";
    let lu = livre_croise(table);
    let attendu = "part-2[Partie 2: part-2/chapter-2 part-2/chapter-1] introduction \
                   part-1[Partie 1: part-1/introduction part-1/chapter-2 part-1/chapter-1] epilogue";
    // L'épilogue oublié reste après la partie 2, qui le précède d'habitude.
    let lu_plan = plan(&lu.livre.parties);
    assert_eq!(
        lu_plan.replace(" epilogue", ""),
        attendu.replace(" epilogue", "")
    );
    assert_eq!(compter(&lu, "order-from-contents"), 1);

    // Elle lève le doute sur des dossiers sans numéro.
    let fichiers = |table| {
        lire(&[
            ("deuxième partie/chapitre1.txt", "B"),
            ("première partie/chapitre1.txt", "A"),
            ("index.txt", table),
        ])
    };
    let lu = fichiers("Première partie\n  A\nDeuxième partie\n  B");
    let attendu =
        "part-1[Première partie: part-1/chapter-1] part-2[Deuxième partie: part-2/chapter-1]";
    assert_eq!(plan(&lu.livre.parties), attendu);
    assert_eq!(compter(&lu, "division-order-unknown"), 0);
    // Une table qui n'en cite qu'un laisse le doute sur l'autre.
    let lu = fichiers("Première partie\n  A");
    assert_eq!(compter(&lu, "division-order-unknown"), 1);

    // L'ordre des réglages l'emporte toujours.
    let options = options("librifix", "order = [\"partie1\", \"partie2\"]");
    let fichiers = [
        ("partie1/chapitre1.txt", "A"),
        ("partie2/chapitre1.txt", "B"),
        ("index.txt", "Partie 2 : Deux\n  B\nPartie 1 : Un\n  A"),
    ];
    let lu = lire_avec(&options, &fichiers);
    let attendu =
        "part-1[Partie 1 : Un: part-1/chapter-1] part-2[Partie 2 : Deux: part-2/chapter-1]";
    assert_eq!(plan(&lu.livre.parties), attendu);
    // Elle répond aussi à la question que pose cette contradiction.
    assert!(contradictions(&lu).is_empty());
}

#[test]
fn fic_17_le_dossier_l_emporte_et_le_desaccord_est_dit() {
    // La table met « École » dans la partie 2, et « Paix » hors des parties.
    let table =
        "Avant tout\nPartie 1\n  Ouverture\n  Enfance\nPartie 2\n  École\n  Guerre\nPaix\nFin";
    let lu = livre_croise(table);
    let attendu =
        format!("introduction part-1[Partie 1: {PARTIE_1}] part-2[Partie 2: {PARTIE_2}] epilogue");
    assert_eq!(plan(&lu.livre.parties), attendu);
    let attendus = [
        "contents-other-folder partie1/chapitre2.txt",
        "contents-outside-division partie2/chapitre2.txt",
    ];
    assert_eq!(desaccords(&lu), attendus);
    assert_eq!(lu.signalements[1].valeurs["text"], "Partie 2");

    // Un chapitre oublié n'est pas un désaccord : c'est un oubli.
    let table = "Avant tout\nPartie 1\n  Ouverture\n  Enfance\nPartie 2\n  Guerre\n  Paix\nFin";
    let lu = livre_croise(table);
    assert_eq!(plan(&lu.livre.parties), attendu);
    assert_eq!(desaccords(&lu), ["not-in-contents partie1/chapitre2.txt"]);
}

#[test]
fn fic_17_la_table_ajoute_des_divisions_autour_des_dossiers() {
    // Un tome autour des deux parties, une section dans la première.
    let table = "Avant tout\nTome I\n  Partie 1\n    Ouverture\n    Section A\n      Enfance\n      École\n  \
                 Partie 2\n    Guerre\n    Paix\nFin";
    let lu = livre_croise(table);
    let attendu = "introduction part-1[Tome I: \
                   part-1/part-1[Partie 1: part-1/part-1/introduction \
                   part-1/part-1/part-1[Section A: part-1/part-1/part-1/chapter-1 part-1/part-1/part-1/chapter-2]] \
                   part-1/part-2[Partie 2: part-1/part-2/chapter-1 part-1/part-2/chapter-2]] epilogue";
    assert_eq!(plan(&lu.livre.parties), attendu);
    let aucun: [&str; 0] = [];
    assert_eq!(desaccords(&lu), aucun);

    // Le même contenu que la partie : le titre est dedans, pas autour.
    let table =
        "Partie 1\n  Les débuts\n    Ouverture\n    Enfance\n    École\nPartie 2\n  Guerre\n  Paix";
    let lu = livre_croise(table);
    assert!(plan(&lu.livre.parties).contains("part-1[Partie 1: part-1/part-1[Les débuts: "));

    // Une division qui mélange deux dossiers ne peut pas exister.
    let table = "Partie 1\n  Ouverture\n  Enfance\nLe milieu\n  École\n  Guerre\nPartie 2\n  Paix";
    let lu = livre_croise(table);
    assert_eq!(compter(&lu, "contents-division-unused"), 1);
    let sans_epilogue = plan(&lu.livre.parties).replace(" epilogue", "");
    assert!(sans_epilogue.contains(PARTIE_1) && sans_epilogue.contains(PARTIE_2));
}

#[test]
fn fic_17_chaque_livre_a_sa_partie_1() {
    let lu = lire(&[
        ("livre1/partie1/chapitre1.txt", "A"),
        ("livre2/partie1/chapitre1.txt", "B"),
        (
            "index.txt",
            "Livre 2 : Fin\n  Partie 1 : Deux\n    Chapitre 1\nLivre 1 : Début\n  Partie 1 : Un\n    Chapitre 1",
        ),
    ]);
    let attendu = "part-2[Livre 2 : Fin: part-2/part-1[Partie 1 : Deux: part-2/part-1/chapter-1]] \
                   part-1[Livre 1 : Début: part-1/part-1[Partie 1 : Un: part-1/part-1/chapter-1]]";
    assert_eq!(plan(&lu.livre.parties), attendu);
    // Le livre 2 avant le livre 1 : la table contredit les numéros.
    assert_eq!(desaccords(&lu), ["contents-order-differs livre1"]);
}

#[test]
fn fic_17_le_titre_ecrit_dans_la_partie_est_garde() {
    let lire_titre = |titre: &str, table: &str| {
        let lu = lire(&[
            ("partie1/partie1.txt", titre),
            ("partie1/chapitre1.txt", "Enfance"),
            ("index.txt", table),
        ]);
        (montrer(&lu.livre.parties[0].titre), desaccords(&lu))
    };
    for (titre, table) in [
        ("Les débuts", "Partie 1 : LES DEBUTS\n  Enfance"),
        ("Les débuts", "Partie 1\n  Enfance"),
        ("Partie 1", "Partie 1 : Les débuts\n  Enfance"),
        ("Les débuts", "Les débuts\nEnfance"),
        ("Partie 1 : Les débuts", "Les débuts\n  Enfance"),
    ] {
        let (lu, codes) = lire_titre(titre, table);
        assert_eq!(lu, titre);
        assert!(codes.is_empty(), "{table} : {codes:?}");
    }
    let (titre, codes) = lire_titre("Les débuts", "Partie 1 : La fin\n  Enfance");
    assert_eq!(titre, "Les débuts");
    assert_eq!(codes, ["contents-title-differs partie1"]);
    // La partie et son chapitre ont le même titre : la ligne est celle du chapitre.
    let (_, codes) = lire_titre("Enfance", "Partie 1\n  Enfance");
    assert!(codes.is_empty(), "{codes:?}");
}

#[test]
fn fic_15_la_table_dit_ce_que_contient_une_partie_sans_dossier() {
    let fichiers = |table| {
        lire(&[
            ("partie1.txt", "Les débuts\n\nQuelques mots."),
            ("partie2.txt", "La fin"),
            ("chapitre1.txt", "Enfance"),
            ("chapitre2.txt", "Guerre"),
            ("épilogue.txt", "Épilogue"),
            ("index.txt", table),
        ])
    };
    for table in [
        "Partie 1\n  Enfance\nPartie 2\n  Guerre\nÉpilogue",
        "Partie 1\nEnfance\nPartie 2\nGuerre\nÉpilogue",
        "Les débuts\nEnfance\nLa fin\nGuerre\nÉpilogue",
    ] {
        let lu = fichiers(table);
        let attendu =
            "part-1[Les débuts: part-1/chapter-1] part-2[La fin: part-2/chapter-2] epilogue";
        assert_eq!(plan(&lu.livre.parties), attendu, "{table}");
        assert_eq!(
            montrer_bloc(&lu.livre.parties[0].blocs[0]),
            "p Quelques mots."
        );
        assert_eq!(lu.codes(), ["contents-read index.txt"], "{table}");
    }
    // Si la table ne la cite pas, son texte n'aurait pas de place : c'est bloquant.
    let lu = fichiers("Partie 1\n  Enfance\nGuerre\nÉpilogue");
    let codes = lu.codes();
    assert!(
        codes.contains(&"division-without-folder partie2.txt".to_string()),
        "{codes:?}"
    );
    let bloquants = lu.signalements.iter();
    assert_eq!(
        bloquants.filter(|s| s.gravite == Gravite::Bloquant).count(),
        1
    );
}

#[test]
fn fic_17_une_table_dans_un_dossier_passe_apres_celle_du_livre() {
    let lu = lire(&[
        ("Partie1/index.txt", "Rien"),
        ("Partie1/chapitre1.txt", &format!("Enfance\n\nUn\n{LONG}")),
        ("index.txt", "Partie 1\n  Enfance\n    Un"),
    ]);
    let un = &lu.livre.parties[0].sous_parties[0].blocs[0];
    assert_eq!(montrer_bloc(un), "h2 Un");
    assert_eq!(lu.codes()[0], "duplicate-contents Partie1/index.txt");
}

#[test]
fn fic_17_la_table_leve_les_doutes_qu_elle_explique() {
    let fichiers = |table| {
        lire(&[
            ("chapitre1.txt", "Seul"),
            ("partie1.txt", "Chapitre 2\n\na\n\n# Zoé\n\nb"),
            ("partie1/chapitre3.txt", "Trois"),
            ("index.txt", table),
        ])
    };
    let lu = fichiers("Seul\nPartie 1\n  Chapitre 2\n  Zoé\n  Trois");
    let aucun: [&str; 0] = [];
    assert_eq!(desaccords(&lu), aucun);
    let attendu = "chapter-1 part-1[Partie 1: part-1/chapter-2 part-1/chapter part-1/chapter-3]";
    assert_eq!(plan(&lu.livre.parties), attendu);
    let lu = fichiers("Partie 1\n  Chapitre 2\n  Trois");
    assert_eq!(compter(&lu, "chapters-outside-divisions"), 1);
    assert_eq!(compter(&lu, "chapter-order-unknown"), 1);
}

/// Des chapitres dans leurs dossiers, avec leur titre, et une table.
fn livre_range(fichiers: &[(&str, &str)], table: &str) -> (String, Vec<String>) {
    let mut fichiers = fichiers.to_vec();
    fichiers.push(("index.txt", table));
    let lu = lire(&fichiers);
    (plan(&lu.livre.parties), desaccords(&lu))
}

#[test]
fn fic_17_un_titre_sans_nom_trouve_le_dossier_le_plus_proche() {
    let aucun: [&str; 0] = [];
    // « Les débuts » a les mêmes chapitres que la partie, et presque ceux du livre.
    let fichiers = [
        ("livre1/partie1/chapitre1.txt", "A"),
        ("livre1/partie1/chapitre2.txt", "B"),
        ("livre1/chapitre3.txt", "C"),
    ];
    let (lu, _) = livre_range(&fichiers, "Les débuts\n  A\n  B\nC");
    assert!(lu.starts_with("part-1[Livre 1: "), "{lu}");
    assert!(lu.contains("part-1/part-1[Les débuts: "), "{lu}");
    // Un chapitre mal placé n'empêche pas de reconnaître les deux parties.
    let table = "Les débuts\n  Ouverture\n  Enfance\nLa fin\n  École\n  Guerre\n  Paix\nFin";
    let lu = livre_croise(table);
    let codes = desaccords(&lu);
    assert_eq!(codes, ["contents-other-folder partie1/chapitre2.txt"]);
    assert_eq!(montrer(&lu.livre.parties[1].titre), "Les débuts");
    assert_eq!(montrer(&lu.livre.parties[2].titre), "La fin");
    // La table peut ne citer que les parties.
    let table = "Partie 1 : Un\nPartie 2 : Deux";
    let lu = livre_croise(table);
    assert_eq!(montrer(&lu.livre.parties[2].titre), "Partie 2 : Deux");
    assert_eq!(desaccords(&lu), aucun);
}

#[test]
fn fic_17_les_divisions_de_la_table_gardent_leur_ordre_et_leur_contenu() {
    let fichiers = [
        ("partie1/chapitre1.txt", "A"),
        ("partie1/chapitre2.txt", "B"),
        ("partie1/chapitre3.txt", "C"),
        ("partie1/chapitre4.txt", "D"),
        ("partie2/partie2.txt", "Sans chapitre"),
    ];
    // Deux divisions de même contenu : la première entoure la seconde. La partie 2, qui n'est
    // pas citée, reste dehors et à la fin.
    let table = "Tome I\n  Époque\n    Partie 1\n      A\n      B\n      C\n      D";
    let (lu, _) = livre_range(&fichiers, table);
    assert!(
        lu.starts_with("part-1[Tome I: part-1/part-1[Époque: "),
        "{lu}"
    );
    assert!(lu.ends_with("]]] part-2"), "{lu}");
    // B, oublié, reste avec A dans sa section.
    let table = "Partie 1\n  Section A\n    A\n    C\n  Section B\n    D";
    let (lu, codes) = livre_range(&fichiers, table);
    let attendu = "part-1[Partie 1: \
                   part-1/part-1[Section A: part-1/part-1/chapter-1 part-1/part-1/chapter-2 part-1/part-1/chapter-3] \
                   part-1/part-2[Section B: part-1/part-2/chapter-4]] part-2";
    assert_eq!(lu, attendu);
    assert_eq!(codes, ["not-in-contents partie1/chapitre2.txt"]);
    // Un chapitre mal placé ne déplace pas toute sa partie.
    let table = "Partie 2\n  École\n  Guerre\n  Paix\nPartie 1\n  Ouverture\n  Enfance";
    let lu = plan(&livre_croise(table).livre.parties);
    assert!(lu.find("part-2[") < lu.find("part-1["), "{lu}");
}

#[test]
fn fic_17_une_partie_est_cherchee_la_ou_la_table_en_est() {
    let aucun: [&str; 0] = [];
    let fichiers = [
        ("introduction.txt", "Avant"),
        ("partie1/introduction.txt", "Ouverture"),
        ("partie1/chapitre1.txt", "A"),
        ("partie1/épilogue.txt", "Sortie"),
        ("épilogue.txt", "Fin"),
    ];
    let dedans = "part-1[Partie 1: part-1/introduction part-1/chapter-1 part-1/epilogue]";
    for (table, attendu) in [
        // Après les chapitres en retrait, on est sorti de la partie.
        (
            "Partie 1\n  A\nIntroduction\nÉpilogue",
            format!("{dedans} introduction epilogue"),
        ),
        // Sans retrait, on y est encore.
        (
            "Partie 1\nIntroduction\nA",
            format!("introduction {dedans} epilogue"),
        ),
    ] {
        let (lu, codes) = livre_range(&fichiers, table);
        assert_eq!(lu, attendu, "{table}");
        assert_eq!(codes, aucun, "{table}");
    }
}

#[test]
fn fic_17_un_titre_de_partie_peut_etre_celui_d_un_chapitre() {
    let aucun: [&str; 0] = [];
    let fichiers = |titre| {
        [
            ("partie1/partie1.txt", titre),
            ("partie1/chapitre1.txt", "Enfance"),
            ("partie1/chapitre2.txt", "École"),
        ]
    };
    let (_, codes) = livre_range(&fichiers("Enfance"), "Enfance\nÉcole");
    assert_eq!(codes, aucun);
    // Le titre sans son numéro, et sans retrait.
    let (_, codes) = livre_range(
        &fichiers("Partie 1 : Les débuts"),
        "Les débuts\nEnfance\nÉcole",
    );
    assert_eq!(codes, aucun);
}

#[test]
fn fic_17_un_doute_a_moitie_explique_reste_un_doute() {
    let fichiers = [
        ("chapitre1.txt", "A"),
        ("chapitre2.txt", "B"),
        ("partie1/chapitre3.txt", "C"),
        ("partie2/notes.txt", "[1] Rien à noter."),
    ];
    let (_, codes) = livre_range(&fichiers, "A\nPartie 1\n  C\nPartie 2");
    assert!(codes.contains(&"chapters-outside-divisions chapitre1.txt".to_string()));
    // Un dossier sans aucun texte ne devient pas une partie vide.
    assert!(
        codes.contains(&"contents-division-unused index.txt".to_string()),
        "{codes:?}"
    );
}

#[test]
fn fic_17_une_partie_et_son_premier_chapitre_ont_le_meme_titre() {
    let aucun: [&str; 0] = [];
    let texte = format!("Enfance\n\nLondres\n{LONG}");
    let fichiers = [
        ("partie1/partie1.txt", "Enfance"),
        ("partie1/chapitre1.txt", texte.as_str()),
        ("partie1/chapitre2.txt", "École"),
    ];
    // Avec ou sans retrait, avec le nom du chapitre, ou citée une seule fois.
    for table in [
        "Enfance\n  Enfance\n    Londres\n  École",
        "Enfance\nEnfance\n  Londres\nÉcole",
        "Enfance\n  Chapitre 1 : Enfance\n    Londres\n  École",
        "Enfance\n  Londres\nÉcole",
    ] {
        let (lu, codes) = livre_range(&fichiers, table);
        assert_eq!(
            lu, "part-1[Enfance: part-1/chapter-1 part-1/chapter-2]",
            "{table}"
        );
        assert_eq!(codes, aucun, "{table}");
    }
    // Sans dossier, la table crée la division.
    let plats = [
        ("chapitre1.txt", texte.as_str()),
        ("chapitre2.txt", "École"),
    ];
    let (lu, codes) = livre_range(&plats, "Enfance\n  Enfance\n    Londres\n  École");
    assert_eq!(lu, "part-1[Enfance: part-1/chapter-1 part-1/chapter-2]");
    assert_eq!(codes, aucun);
    // Deux chapitres du même nom, dans deux parties.
    let deux = [
        ("partie1/partie1.txt", "Enfance"),
        ("partie1/chapitre1.txt", "Enfance"),
        ("partie2/partie2.txt", "La suite"),
        ("partie2/chapitre1.txt", "Enfance"),
    ];
    for table in [
        "Enfance\nEnfance\nLa suite\nEnfance",
        "Enfance\n  Enfance\nLa suite\n  Enfance",
    ] {
        assert_eq!(livre_range(&deux, table).1, aucun, "{table}");
    }
    // Sans ligne pour chacun, c'est le chapitre qui est cité, et lui seul est oublié ailleurs.
    assert_eq!(livre_range(&deux, "Enfance\nLa suite\nEnfance").1, aucun);
    let codes = livre_range(&deux, "Enfance\n  Enfance\nLa suite").1;
    assert_eq!(codes, ["not-in-contents partie2/chapitre1.txt"]);
    // La deuxième partie a le titre d'un chapitre déjà cité.
    let deux = [
        ("partie1/partie1.txt", "Le début"),
        ("partie1/chapitre1.txt", "Enfance"),
        ("partie2/partie2.txt", "Enfance"),
        ("partie2/chapitre1.txt", "Enfance"),
    ];
    for table in [
        "Le début\nEnfance\nEnfance\nEnfance",
        "Le début\n  Enfance\nEnfance\n  Enfance",
    ] {
        assert_eq!(livre_range(&deux, table).1, aucun, "{table}");
    }
}

#[test]
fn fic_17_un_intertitre_du_meme_nom_ne_cree_pas_de_division() {
    let texte = format!("Enfance\n\nEnfance\n{LONG}");
    let fichiers = [
        ("chapitre1.txt", texte.as_str()),
        ("chapitre2.txt", "École"),
    ];
    let (lu, _) = livre_range(&fichiers, "Enfance\n  Enfance\nÉcole");
    assert_eq!(lu, "chapter-1 chapter-2");
    // « Chapitre 1 : Enfance » ne peut pas être une division.
    let fichiers = [("chapitre1.txt", "Enfance"), ("chapitre2.txt", "École")];
    let (lu, _) = livre_range(&fichiers, "Chapitre 1 : Enfance\n  Enfance\nÉcole");
    assert_eq!(lu, "chapter-1 chapter-2");
}

/// Rend les contradictions entre la table et les fichiers. Aucune ne doit bloquer.
fn contradictions(lu: &commun::Lu) -> Vec<String> {
    let structure = [
        "contents-other-folder",
        "contents-outside-division",
        "contents-division-unused",
        "contents-order-differs",
    ];
    let codes = lu.signalements.iter().zip(lu.codes());
    let codes = codes.filter(|(s, _)| structure.contains(&s.code.as_str()));
    codes
        .map(|(signalement, code)| {
            assert_eq!(signalement.gravite, Gravite::AVerifier, "{code}");
            code
        })
        .collect()
}

#[test]
fn fic_18_une_contradiction_est_a_verifier() {
    // Un chapitre dans deux parties.
    let table = "Partie 1\n  Enfance\nPartie 2\n  École\n  Guerre\nPaix";
    let attendus = [
        "contents-other-folder partie1/chapitre2.txt",
        "contents-outside-division partie2/chapitre2.txt",
    ];
    assert_eq!(contradictions(&livre_croise(table)), attendus);
    // Un ordre contraire aux numéros, pour des chapitres et pour des parties.
    let table = "Partie 2\n  Paix\n  Guerre\nPartie 1\n  Enfance\n  École";
    let attendus = [
        "contents-order-differs partie2/chapitre1.txt",
        "contents-order-differs partie1",
    ];
    assert_eq!(contradictions(&livre_croise(table)), attendus);
    // Sans dossiers non plus.
    let lu = livre_en_divisions("La paix\nEnfance\n  Un\nLa guerre");
    assert_eq!(
        contradictions(&lu),
        ["contents-order-differs chapitre1.txt"]
    );
    // Un oubli, ou une introduction déplacée, ne contredit rien.
    for table in [
        "Partie 1\n  Enfance",
        "Partie 1\n  Enfance\nAvant tout\nPartie 2\n  Guerre",
    ] {
        assert!(contradictions(&livre_croise(table)).is_empty(), "{table}");
    }
}

#[test]
fn fic_17_dans_un_fichier_coupe_l_ordre_du_texte_compte() {
    let texte = "# Zoé\n\na\n\n# Ada\n\nb";
    let lire_table = |table| lire(&[("partie1.txt", texte), ("index.txt", table)]);
    assert!(contradictions(&lire_table("Partie 1\n  Zoé\n  Ada")).is_empty());
    let lu = lire_table("Partie 1\n  Ada\n  Zoé");
    assert_eq!(
        contradictions(&lu),
        ["contents-order-differs partie1.txt:1"]
    );
    // Le texte et la table sont d'accord : les numéros ne les contredisent pas.
    let texte = "Chapitre 2\n\na\n\nChapitre 1\n\nb";
    let lu = lire(&[
        ("partie1.txt", texte),
        ("index.txt", "Partie 1\n  Chapitre 2\n  Chapitre 1"),
    ]);
    assert!(contradictions(&lu).is_empty());
}

// Réponses de l'utilisateur

/// Une réponse, le livre qui pose la question, et le plan obtenu avant et après.
struct Essai {
    doute: &'static str,
    reponse: &'static str,
    texte: Option<&'static str>,
    fichiers: &'static [(&'static str, &'static str)],
    avant: &'static str,
    apres: &'static str,
}

const fn essai(
    doute: &'static str,
    reponse: &'static str,
    fichiers: &'static [(&'static str, &'static str)],
    avant: &'static str,
    apres: &'static str,
) -> Essai {
    Essai {
        doute,
        reponse,
        texte: None,
        fichiers,
        avant,
        apres,
    }
}

const DEUX_UN: &[(&str, &str)] = &[("Chapter 1.txt", "A"), ("chapitre1.txt", "B")];
const DEUX_LIVRES: &[(&str, &str)] = &[
    ("La fin/chapitre1.txt", "B"),
    ("Les débuts/chapitre1.txt", "A"),
];
const DEUX_NOTES: &[(&str, &str)] = &[
    ("chapitre1.txt", "A[1]"),
    ("chapitre1 notes.txt", "[1] Une."),
    ("notes chapitre1.txt", "[1] Deux."),
];
const MAL_PLACE: &[(&str, &str)] = &[
    ("partie1/chapitre1.txt", "A"),
    ("partie1/chapitre2.txt", "B"),
    ("partie2/chapitre1.txt", "C"),
    ("index.txt", "Partie 1\n  A\nPartie 2\n  C\n  B"),
];
const MAL_RANGE: &str = "part-1[Partie 1: part-1/chapter-1 part-1/chapter-2] \
                         part-2[Partie 2: part-2/chapter-1]";

/// Toutes les réponses que `reader` sait appliquer, avec ce qu'elles changent.
const ESSAIS: &[Essai] = &[
    essai(
        "empty-text",
        "leave-out",
        &[("chapitre1.txt", "A"), ("chapitre2.txt", "")],
        "chapter-1=A chapter-2=",
        "chapter-1=A",
    ),
    Essai {
        texte: Some("Épilogue"),
        ..essai(
            "unknown-text",
            "choose-part",
            &[("chapitre1.txt", "A"), ("brouillon.txt", "Fin")],
            "chapter-1=A",
            "chapter-1=A epilogue=Fin",
        )
    },
    essai(
        "unknown-text",
        "leave-out",
        &[("chapitre1.txt", "A"), ("brouillon.txt", "Fin")],
        "chapter-1=A",
        "chapter-1=A",
    ),
    essai(
        "duplicate-part",
        "use-this",
        DEUX_UN,
        "chapter-1=A",
        "chapter-1=B",
    ),
    essai(
        "duplicate-part",
        "use-other",
        DEUX_UN,
        "chapter-1=A",
        "chapter-1=A",
    ),
    essai(
        "duplicate-part-in-folders",
        "are-divisions",
        DEUX_LIVRES,
        "chapter-1=B",
        "part-1=La fin[part-1/chapter-1=B] part-2=Les débuts[part-2/chapter-1=A]",
    ),
    essai(
        "duplicate-part-in-folders",
        "use-this",
        DEUX_LIVRES,
        "chapter-1=B",
        "chapter-1=A",
    ),
    essai(
        "duplicate-part-in-folders",
        "use-other",
        DEUX_LIVRES,
        "chapter-1=B",
        "chapter-1=B",
    ),
    essai(
        "duplicate-chapter",
        "two-chapters",
        &[("partie1.txt", "Chapitre 1\n\na\n\nChapitre 1 : Bis\n\nb")],
        "part-1=Partie 1[part-1/chapter-1=Chapitre 1]",
        "part-1=Partie 1[part-1/chapter-1=Chapitre 1 part-1/chapter-1#2=Chapitre 1 : Bis]",
    ),
    essai(
        "duplicate-contents",
        "use-this",
        &[
            ("chapitre1.txt", "A"),
            ("chapitre2.txt", "B"),
            ("index.txt", "Tome I\n  A\n  B"),
            ("sommaire.txt", "Tome II\n  A\n  B"),
        ],
        "part-1=Tome I[part-1/chapter-1=A part-1/chapter-2=B]",
        "part-1=Tome II[part-1/chapter-1=A part-1/chapter-2=B]",
    ),
    essai(
        "division-without-folder",
        "leave-out",
        &[("chapitre1.txt", "A"), ("partie2.txt", "Seule")],
        "chapter-1=A",
        "chapter-1=A",
    ),
    essai(
        "part-name-in-text",
        "is-part",
        &[("partie1.txt", "Chapitre 1\n\na\n\nÉpilogue\n\nb")],
        "part-1=Partie 1[part-1/chapter-1=Chapitre 1{p a|p Épilogue|p b}]",
        "part-1=Partie 1[part-1/chapter-1=Chapitre 1 part-1/epilogue=Épilogue]",
    ),
    essai(
        "maybe-division",
        "is-division",
        &[
            ("chapitre1.txt", "A"),
            ("chapitre2.txt", "B"),
            ("index.txt", "Les débuts\nA\nB"),
        ],
        "chapter-1=A chapter-2=B",
        "part-1=Les débuts[part-1/chapter-1=A part-1/chapter-2=B]",
    ),
    essai(
        "maybe-division-folder",
        "is-division",
        &[
            ("chapitre1.txt", "A"),
            ("suite/chapitre2.txt", "B"),
            ("suite/chapitre3.txt", "C"),
        ],
        "chapter-1=A chapter-2=B chapter-3=C",
        "chapter-1=A part-1=Suite[part-1/chapter-2=B part-1/chapter-3=C]",
    ),
    essai(
        "contents-other-folder",
        "follow-contents",
        MAL_PLACE,
        "part-1=Partie 1[part-1/chapter-1=A part-1/chapter-2=B] \
         part-2=Partie 2[part-2/chapter-1=C]",
        "part-1=Partie 1[part-1/chapter-1=A] \
         part-2=Partie 2[part-2/chapter-1=C part-2/chapter-2=B]",
    ),
    essai(
        "contents-outside-division",
        "follow-contents",
        &[
            ("partie1/chapitre1.txt", "A"),
            ("partie1/chapitre2.txt", "B"),
            ("index.txt", "Partie 1\n  A\nB"),
        ],
        "part-1=Partie 1[part-1/chapter-1=A part-1/chapter-2=B]",
        "part-1=Partie 1[part-1/chapter-1=A] chapter-2=B",
    ),
    essai(
        "contents-order-differs",
        "follow-files",
        &[
            ("chapitre1.txt", "A"),
            ("chapitre2.txt", "B"),
            ("index.txt", "Tome I\n  B\n  A"),
        ],
        "part-1=Tome I[part-1/chapter-2=B part-1/chapter-1=A]",
        "part-1=Tome I[part-1/chapter-1=A part-1/chapter-2=B]",
    ),
    essai(
        "contents-title-differs",
        "title-from-contents",
        &[
            ("partie1/partie1.txt", "Les débuts\n\nTexte."),
            ("partie1/chapitre1.txt", "A"),
            ("index.txt", "Partie 1 : La fin\n  A"),
        ],
        "part-1=Les débuts[part-1/chapter-1=A]",
        "part-1=Partie 1 : La fin[part-1/chapter-1=A]",
    ),
    essai(
        "missing-image",
        "remove-line",
        &[("chapitre1.txt", "A\n\nun\na.png: Légende\ndeux")],
        "chapter-1=A{p un|p a.png: Légende|p deux}",
        "chapter-1=A{p un|p deux}",
    ),
    essai(
        "guessed-subheading",
        "is-paragraph",
        &[(
            "chapitre1.txt",
            "A\n\nLondres\nUn paragraphe assez long pour ne pas être pris pour un titre, avec \
             plusieurs mots.",
        )],
        "chapter-1=A{h2 Londres|p Un paragraphe assez long pour ne pas être pris pour un titre, \
         avec plusieurs mots.}",
        "chapter-1=A{p Londres|p Un paragraphe assez long pour ne pas être pris pour un titre, \
         avec plusieurs mots.}",
    ),
    essai(
        "ambiguous-notes",
        "leave-out",
        &[
            ("partie1/chapitre1.txt", "A"),
            ("partie2/chapitre1.txt", "B"),
            ("notes chapitre 1.txt", "[1] a"),
        ],
        "part-1=Partie 1[part-1/chapter-1=A] part-2=Partie 2[part-2/chapter-1=B]",
        "part-1=Partie 1[part-1/chapter-1=A] part-2=Partie 2[part-2/chapter-1=B]",
    ),
    essai(
        "notes-without-text",
        "leave-out",
        &[("chapitre1.txt", "A"), ("notes chapitre 2.txt", "[1] a")],
        "chapter-1=A",
        "chapter-1=A",
    ),
    essai(
        "no-note-found",
        "leave-out",
        &[("chapitre1.txt", "A"), ("notes chapitre 1.txt", "Rien.")],
        "chapter-1=A",
        "chapter-1=A",
    ),
    essai(
        "duplicate-notes",
        "use-this",
        DEUX_NOTES,
        "chapter-1=A<1 Une.>",
        "chapter-1=A<1 Deux.>",
    ),
    essai(
        "duplicate-notes",
        "use-other",
        DEUX_NOTES,
        "chapter-1=A<1 Une.>",
        "chapter-1=A<1 Une.>",
    ),
    essai(
        "misspelled-image",
        "use-suggestion",
        &[
            ("chapitre1.txt", "A\nB\ncartes.png: Le port"),
            ("carte.png", ""),
        ],
        "chapter-1=A{p B|p cartes.png: Le port}",
        "chapter-1=A{p B|img carte.png | Le port}",
    ),
    essai(
        "misspelled-image",
        "remove-line",
        &[("chapitre1.txt", "A\nB\nC\ncartes.png"), ("carte.png", "")],
        "chapter-1=A{p B|p C|p cartes.png}",
        "chapter-1=A{p B|p C}",
    ),
    essai(
        "misspelled-text",
        "use-suggestion",
        &[("chapitre1.txt", "A"), ("chaptire 2.txt", "B")],
        "chapter-1=A",
        "chapter-1=A chapter-2=B",
    ),
    Essai {
        texte: Some("annexe 1"),
        ..essai(
            "misspelled-text",
            "choose-part",
            &[("chapitre1.txt", "A"), ("chaptire 2.txt", "B")],
            "chapter-1=A",
            "chapter-1=A appendix-1=B",
        )
    },
    essai(
        "misspelled-text",
        "leave-out",
        &[("chapitre1.txt", "A"), ("chaptire 2.txt", "B")],
        "chapter-1=A",
        "chapter-1=A",
    ),
    essai(
        "xhtml-not-read",
        "leave-out",
        &[("chapitre1.txt", "A"), ("chapitre2.xhtml", "<p>B</p>")],
        "chapter-1=A",
        "chapter-1=A",
    ),
    essai(
        "document-not-read",
        "leave-out",
        &[("chapitre1.txt", "A"), ("chapitre2.docx", "")],
        "chapter-1=A",
        "chapter-1=A",
    ),
    essai(
        "maybe-note",
        "is-note",
        &[
            ("chapitre1.txt", "A"),
            ("notes chapitre 1.txt", "[1] Une.\n2] Deux."),
        ],
        "chapter-1=A<1 Une.>",
        "chapter-1=A<1 Une.><2 Deux.>",
    ),
    essai(
        "maybe-reference",
        "is-reference",
        &[
            ("chapitre1.txt", "A[1"),
            ("notes chapitre 1.txt", "[1] Une."),
        ],
        "chapter-1=A[1<1 Une.>",
        "chapter-1=A<1 Une.>",
    ),
    essai(
        "title-looks-like-text",
        "is-paragraph",
        &[(
            "chapitre1.txt",
            "Il pleuvait depuis trois jours, et personne n'osait plus sortir.\nB",
        )],
        "chapter-1=Il pleuvait depuis trois jours, et personne n'osait plus sortir.",
        "chapter-1={p Il pleuvait depuis trois jours, et personne n'osait plus sortir.|p B}",
    ),
];

/// Montre un livre : `part-1=Titre[chapter-1=A{p Texte.}<1 Note.>]`. Le texte n'est montré que
/// s'il y en a.
fn plan_complet(parties: &[librifix_contrat::livre::Partie]) -> String {
    let montrer_partie = |partie: &librifix_contrat::livre::Partie| {
        let titre = montrer(&partie.titre).replace(&format!("<{}/note-1>", partie.id), "");
        let mut texte = format!("{}={titre}", partie.id);
        let blocs: Vec<String> = partie.blocs.iter().map(montrer_bloc).collect();
        // Les textes d'une lettre ou d'un mot ne sont là que pour remplir.
        if blocs.len() > 1 {
            texte += &format!("{{{}}}", blocs.join("|"));
        }
        for note in &partie.notes {
            let bloc = montrer_bloc(&note.blocs[0]);
            texte += &format!("<{} {}>", note.marque, bloc.trim_start_matches("p "));
        }
        if !partie.sous_parties.is_empty() {
            texte += &format!("[{}]", plan_complet(&partie.sous_parties));
        }
        texte
    };
    let parties: Vec<String> = parties.iter().map(montrer_partie).collect();
    parties.join(" ")
}

#[test]
fn sig_10_chaque_reponse_change_le_livre_comme_prevu() {
    let options = options("librifix", "");
    for essai in ESSAIS {
        let nom = format!("{} {}", essai.doute, essai.reponse);
        let avant = lire(essai.fichiers);
        assert!(
            plan_complet(&avant.livre.parties).starts_with(essai.avant),
            "{nom} : {}",
            plan_complet(&avant.livre.parties)
        );
        let reponse = repondre(&avant, essai.doute, essai.reponse, essai.texte);
        let apres = lire_avec_reponses(&options, essai.fichiers, std::slice::from_ref(&reponse));
        assert_eq!(plan_complet(&apres.livre.parties), essai.apres, "{nom}");
        // La question n'est plus posée.
        let encore = apres.signalements.iter().any(|s| s.est_le_meme(&reponse));
        assert!(!encore, "{nom} : {:?}", apres.codes());
    }
}

#[test]
fn sig_10_chaque_reponse_annoncee_est_essayee() {
    let table = include_str!("../src/doutes.rs");
    // Ligne par ligne : sous Windows, git écrit les fins de ligne autrement.
    let fonction = table
        .lines()
        .skip_while(|ligne| !ligne.starts_with("fn sait_appliquer"))
        .take_while(|ligne| *ligne != "}");
    let mut annoncees = 0;
    for ligne in fonction {
        let mut mots = ligne.split('"').skip(1).step_by(2);
        let Some(doute) = mots.next() else {
            continue;
        };
        // « _ » : toutes les réponses de ce doute.
        let toutes = ["are-divisions", "use-this", "use-other"];
        let reponses: Vec<&str> = mots.collect();
        let reponses = if reponses.is_empty() {
            toutes.to_vec()
        } else {
            reponses
        };
        for reponse in reponses {
            let essaye = |e: &Essai| e.doute == doute && e.reponse == reponse;
            assert!(ESSAIS.iter().any(essaye), "sans essai : {doute} {reponse}");
            annoncees += 1;
        }
    }
    assert_eq!(annoncees, ESSAIS.len());
}

#[test]
fn sig_10_une_reponse_ne_touche_que_son_doute() {
    let options = options("librifix", "");
    // La même image absente, deux fois et dans deux fichiers.
    let fichiers = [
        ("chapitre1.txt", "A\n\na.png\nx\na.png"),
        ("chapitre2.txt", "B\n\na.png\ny"),
    ];
    let lu = lire(&fichiers);
    let reponse = repondre(&lu, "missing-image", "remove-line", None);
    let lu = lire_avec_reponses(&options, &fichiers, &[reponse]);
    let images: Vec<String> = lu.codes();
    assert_eq!(
        images,
        [
            "missing-image chapitre1.txt:5",
            "missing-image chapitre2.txt:3"
        ]
    );

    // Suivre les fichiers dans une partie laisse l'autre à la table.
    let fichiers = [
        ("partie1/chapitre1.txt", "A"),
        ("partie1/chapitre2.txt", "B"),
        ("partie2/chapitre1.txt", "C"),
        ("partie2/chapitre2.txt", "D"),
        ("index.txt", "Partie 1\n  B\n  A\nPartie 2\n  D\n  C"),
    ];
    let reponse = repondre(
        &lire(&fichiers),
        "contents-order-differs",
        "follow-files",
        None,
    );
    let lu = lire_avec_reponses(&options, &fichiers, &[reponse]);
    let attendu = "part-1[Partie 1: part-1/chapter-1 part-1/chapter-2] \
                   part-2[Partie 2: part-2/chapter-2 part-2/chapter-1]";
    assert_eq!(plan(&lu.livre.parties), attendu);
    // Et pour deux parties entières.
    let fichiers = [
        ("partie1/chapitre1.txt", "A"),
        ("partie2/chapitre1.txt", "C"),
        ("index.txt", "Partie 2\n  C\nPartie 1\n  A"),
    ];
    let reponse = repondre(
        &lire(&fichiers),
        "contents-order-differs",
        "follow-files",
        None,
    );
    let lu = lire_avec_reponses(&options, &fichiers, &[reponse]);
    let attendu = "part-1[Partie 1: part-1/chapter-1] part-2[Partie 2: part-2/chapter-1]";
    assert_eq!(plan(&lu.livre.parties), attendu);
}

/// Lit un livre, répond à un doute, et montre le plan obtenu.
fn plan_apres(fichiers: &[(&str, &str)], doute: &str, reponse: &str) -> String {
    let reponse = repondre(&lire(fichiers), doute, reponse, None);
    let lu = lire_avec_reponses(&options("librifix", ""), fichiers, &[reponse]);
    plan(&lu.livre.parties)
}

#[test]
fn sig_10_garder_le_texte_ne_retire_ni_ne_coupe_rien() {
    let options = options("librifix", "");
    let fichiers = [("partie1.txt", "Chapitre 1\n\na.png\n\nÉpilogue\n\nb")];
    let lu = lire(&fichiers);
    let reponses = ["missing-image", "part-name-in-text"];
    let reponses = reponses.map(|code| repondre(&lu, code, "keep-as-text", None));
    let lu = lire_avec_reponses(&options, &fichiers, &reponses);
    assert_eq!(lu.livre.parties[0].sous_parties.len(), 1);
    assert_eq!(lu.livre.parties[0].sous_parties[0].blocs.len(), 3);
}

#[test]
fn sig_10_dans_un_fichier_coupe_la_ligne_compte() {
    // La table met A et B dans la partie 2. L'utilisateur ne répond que pour A.
    let fichiers = [
        ("partie1.txt", "# A\n\na\n\n# B\n\nb\n\n# C\n\nc"),
        ("partie2/chapitre1.txt", "D"),
        ("index.txt", "Partie 1\n  C\nPartie 2\n  A\n  B\n  D"),
    ];
    let attendu = "part-1[Partie 1: part-1/chapter part-1/chapter#2] \
                   part-2[Partie 2: part-2/chapter part-2/chapter-1]";
    let lu = plan_apres(&fichiers, "contents-other-folder", "follow-contents");
    assert_eq!(lu, attendu);
}

#[test]
fn sig_10_une_reponse_reste_dans_sa_division() {
    // Utiliser ce fichier-ci n'écarte pas le chapitre 1 de l'autre partie.
    let fichiers = [
        ("partie1/chapitre1.txt", "A"),
        ("partie2/Chapter 1.txt", "B"),
        ("partie2/chapitre1.txt", "C"),
    ];
    let attendu = "part-1[Partie 1: part-1/chapter-1] part-2[Partie 2: part-2/chapter-1]";
    assert_eq!(plan_apres(&fichiers, "duplicate-part", "use-this"), attendu);

    // Le chapitre va dans la partie la plus proche, pas dans le livre qui la contient.
    let fichiers = [
        ("livre1/partie1/chapitre1.txt", "A"),
        ("livre1/partie2/chapitre2.txt", "B"),
        ("livre1/partie2/chapitre3.txt", "C"),
        (
            "index.txt",
            "Livre 1\n  Partie 1\n    A\n    B\n  Partie 2\n    C",
        ),
    ];
    let attendu = "part-1[Livre 1: \
                   part-1/part-1[Partie 1: part-1/part-1/chapter-1 part-1/part-1/chapter-2] \
                   part-1/part-2[Partie 2: part-1/part-2/chapter-3]]";
    let lu = plan_apres(&fichiers, "contents-other-folder", "follow-contents");
    assert_eq!(lu, attendu);
}

#[test]
fn sig_10_l_ordre_des_fichiers_vaut_a_l_endroit_de_la_question() {
    // Une section que seule la table connaît suit la partie où elle est.
    let fichiers = [
        ("partie1/chapitre1.txt", "A"),
        ("partie1/chapitre2.txt", "B"),
        ("partie1/chapitre3.txt", "C"),
        ("index.txt", "Partie 1\n  Section A\n    B\n    A\n  C"),
    ];
    let lu = plan_apres(&fichiers, "contents-order-differs", "follow-files");
    assert!(
        lu.contains("part-1/part-1/chapter-1 part-1/part-1/chapter-2]"),
        "{lu}"
    );
    // Les parties d'un livre, sans changer l'ordre des livres.
    let fichiers = [
        ("livre1/partie1/chapitre1.txt", "A"),
        ("livre1/partie2/chapitre1.txt", "B"),
        ("introduction.txt", "I"),
        (
            "index.txt",
            "Livre 1\n  Partie 2\n    B\n  Partie 1\n    A\nI",
        ),
    ];
    let lu = plan_apres(&fichiers, "contents-order-differs", "follow-files");
    assert!(lu.starts_with("part-1[Livre 1: part-1/part-1["), "{lu}");
    assert!(lu.ends_with("introduction"), "{lu}");
}

#[test]
fn sig_10_ce_qui_bloque_n_a_pas_de_lecture_a_confirmer() {
    let fichiers = [
        ("partie1.txt", &*deux_chapitres("[1]", "[1]")),
        ("notes.txt", "[1] a\n[1] b\n[1] c"),
    ];
    let lu = lire(&fichiers);
    let doute = lu
        .signalements
        .iter()
        .find(|s| s.code == "notes-not-shared");
    assert!(
        doute
            .unwrap()
            .reponses
            .iter()
            .all(|reponse| reponse.a_venir)
    );
}

#[test]
fn sig_10_suivre_la_table_ne_perd_rien() {
    let options = options("librifix", "");
    assert_eq!(plan(&lire(MAL_PLACE).livre.parties), MAL_RANGE);
    // Le seul chapitre d'une partie s'en va : la partie vide disparaît, pas son texte.
    let index = ("index.txt", "Partie 1\n  A\n  B");
    let sans = [
        ("partie1/chapitre1.txt", "A"),
        ("partie2/chapitre1.txt", "B"),
        index,
    ];
    let reponse = repondre(
        &lire(&sans),
        "contents-other-folder",
        "follow-contents",
        None,
    );
    let lu = lire_avec_reponses(&options, &sans, std::slice::from_ref(&reponse));
    let attendu = "part-1[Partie 1: part-1/chapter-1 part-1/chapter-1#2]";
    assert_eq!(plan(&lu.livre.parties), attendu);
    let avec = [
        sans[0],
        sans[1],
        index,
        ("partie2/partie2.txt", "La fin\n\nMots."),
    ];
    let lu = lire_avec_reponses(&options, &avec, &[reponse]);
    assert_eq!(lu.livre.parties.len(), 2);
    assert_eq!(montrer(&lu.livre.parties[1].titre), "La fin");
}

// Notes à répartir

/// Rend les notes de chaque partie qui en a : `chapter-1: 1 p Une. | 2 p Deux.`.
fn notes_par_partie(lu: &commun::Lu) -> Vec<String> {
    let mut trouvees = Vec::new();
    let mut a_voir: Vec<_> = lu.livre.parties.iter().rev().collect();
    while let Some(partie) = a_voir.pop() {
        let notes = partie.notes.iter().map(|note| {
            let blocs: Vec<String> = note.blocs.iter().map(montrer_bloc).collect();
            format!("{} {}", note.marque, blocs.join(" / "))
        });
        let notes: Vec<String> = notes.collect();
        if !notes.is_empty() {
            trouvees.push(format!("{}: {}", partie.id, notes.join(" | ")));
        }
        a_voir.extend(partie.sous_parties.iter().rev());
    }
    trouvees
}

/// Une partie de deux chapitres, qui appellent chacun ces numéros.
fn deux_chapitres(un: &str, deux: &str) -> String {
    format!("Les débuts\n\nChapitre 1\n\nAlpha{un}.\n\nChapitre 2\n\nBêta{deux}.\n\n")
}

/// Donne les mêmes notes de quatre façons : `notes partie 1.txt`, `notes.txt`, la fin du
/// fichier, et un dossier. Toutes doivent donner les mêmes notes par partie.
fn notes_partagees(un: &str, deux: &str, notes: &str) -> (Vec<String>, Vec<String>) {
    let texte = deux_chapitres(un, deux);
    let chapitres = (
        format!("Chapitre 1\n\nAlpha{un}."),
        format!("Chapitre 2\n\nBêta{deux}."),
    );
    let lus = [
        lire(&[("partie1.txt", &texte), ("notes partie 1.txt", notes)]),
        lire(&[("partie1.txt", &texte), ("notes.txt", notes)]),
        lire(&[
            ("partie1/partie1.txt", "Les débuts"),
            ("partie1/chapitre1.txt", &chapitres.0),
            ("partie1/chapitre2.txt", &chapitres.1),
            ("partie1/notes.txt", notes),
        ]),
        lire(&[("partie1.txt", &format!("{texte}NOTES\n\n{notes}"))]),
    ];
    let codes = |lu: &commun::Lu| {
        let codes = lu.signalements.iter().map(|s| s.code.clone());
        codes.collect::<Vec<String>>()
    };
    for lu in &lus[1..] {
        assert_eq!(notes_par_partie(lu), notes_par_partie(&lus[0]));
        assert_eq!(codes(lu), codes(&lus[0]));
        assert_eq!(librifix_contrat::liens::verifier(&lu.livre).unwrap(), []);
    }
    (notes_par_partie(&lus[0]), codes(&lus[0]))
}

#[test]
fn not_12_chaque_note_va_dans_le_chapitre_qui_l_appelle() {
    let (notes, codes) =
        notes_partagees("[1], [2]", "[3]", "[1] Un.\n[2] Deux.\nSuite.\n[3] Trois.");
    let attendues = [
        "part-1/chapter-1: 1 p Un. | 2 p Deux. / p Suite.",
        "part-1/chapter-2: 3 p Trois.",
    ];
    assert_eq!(notes, attendues);
    assert_eq!(codes, ["notes-shared"]);
}

#[test]
fn not_12_une_note_appelee_deux_fois_est_copiee() {
    let (notes, codes) = notes_partagees("[1], [2]", "[3], [1]", "[1] Un.\n[2] Deux.\n[3] Trois.");
    let attendues = [
        "part-1/chapter-1: 1 p Un. | 2 p Deux.",
        "part-1/chapter-2: 1 p Un. | 3 p Trois.",
    ];
    assert_eq!(notes, attendues);
    assert_eq!(codes, ["shared-note-copied", "notes-shared"]);
    // Une seule note pour tous n'a pas d'ordre à respecter.
    let texte = deux_chapitres("[1]", "[1]");
    let lu = lire(&[("partie1.txt", &texte), ("notes.txt", "[1] Un.")]);
    assert_eq!(notes_par_partie(&lu).len(), 2);
    // Dans le même chapitre, elle n'est écrite qu'une fois (NOT-4).
    let (notes, codes) = notes_partagees("[1], [1]", "[2]", "[1] Un.\n[2] Deux.");
    assert_eq!(
        notes,
        ["part-1/chapter-1: 1 p Un.", "part-1/chapter-2: 2 p Deux."]
    );
    assert_eq!(codes, ["notes-shared"]);
}

#[test]
fn not_12_le_titre_des_notes_et_leur_texte_restent_entiers() {
    // « Introduction » est ici une ligne de la note, pas l'annonce d'une partie.
    let notes = "Notes de la partie 1\n---\n[1] Un.\nIntroduction\nDe Turing.\n[2] Deux.";
    let texte = deux_chapitres("[1]", "[2]");
    let lu = lire(&[("partie1.txt", &texte), ("notes partie 1.txt", notes)]);
    let attendues = [
        "part-1/chapter-1: 1 p Un. / p Introduction / p De Turing.",
        "part-1/chapter-2: 2 p Deux.",
    ];
    assert_eq!(notes_par_partie(&lu), attendues);
    let titre = &lu.livre.parties[0].sous_parties[1].titre_notes;
    assert_eq!(montrer(titre), "Notes de la partie 1");
}

#[test]
fn not_12_des_notes_sans_appel_vont_au_texte_de_leur_partie() {
    let lu = lire(&[
        ("partie1/partie1.txt", "Les débuts"),
        ("partie1/chapitre1.txt", "Un"),
        ("partie1/notes partie 1.txt", "[1] Jamais appelée."),
    ]);
    assert_eq!(notes_par_partie(&lu), ["part-1: 1 p Jamais appelée."]);
    assert_eq!(compter(&lu, "unreferenced-note"), 1);
}

#[test]
fn not_12_une_note_jamais_appelee_reste_dans_le_livre() {
    let (notes, codes) = notes_partagees("[1]", "[3]", "[1] Un.\n[2] Deux.\n[3] Trois.\n[4] Fin.");
    let attendues = [
        "part-1/chapter-1: 1 p Un. | 2 p Deux.",
        "part-1/chapter-2: 3 p Trois. | 4 p Fin.",
    ];
    assert_eq!(notes, attendues);
    let codes_attendus = ["notes-shared", "unreferenced-note", "unreferenced-note"];
    assert_eq!(codes, codes_attendus);
}

#[test]
fn not_12_des_titres_disent_a_qui_sont_les_notes() {
    for (premier, second) in [
        ("Chapitre 1", "Chapitre 2"),
        ("Chapitre 1 :", "CHAPITRE II"),
        ("Notes du chapitre 1", "Notes du chapitre 2"),
        ("## Chapitre 1", "Chapitre 2 : La guerre"),
        ("## Chapitre 1 : Enfance", "**Chapitre 2**"),
        ("Chapitre 1\n---", "Chapitre 2\n* * *"),
    ] {
        let texte = format!("{premier}\n[1] Un.\n[2] Deux.\n\n{second}\n\n[1] Autre.");
        // Le chapitre 1 n'appelle pas sa note 2 : les titres suffisent.
        let (notes, codes) = notes_partagees("[1]", "[1]", &texte);
        let attendues = [
            "part-1/chapter-1: 1 p Un. | 2 p Deux.",
            "part-1/chapter-2: 1 p Autre.",
        ];
        assert_eq!(notes, attendues, "{premier}");
        // Retirer « Chapitre 1 » des notes se dit (SIG-12).
        let codes: Vec<&String> = codes
            .iter()
            .filter(|c| *c != "notes-headings-used")
            .collect();
        assert_eq!(codes, ["notes-shared", "unreferenced-note"], "{premier}");
    }
}

#[test]
fn not_12_un_titre_ecrit_au_dessus_des_notes_reste_dans_le_livre() {
    let titres = |notes: &str| {
        let texte = deux_chapitres("[1]", "[1]");
        let lu = lire(&[("partie1.txt", &texte), ("notes.txt", notes)]);
        assert_eq!(notes_par_partie(&lu).len(), 2, "{notes}");
        let chapitres = lu.livre.parties[0].sous_parties.iter();
        let titres = chapitres.map(|c| montrer(&c.titre_notes)).collect();
        (titres, compter(&lu, "notes-headings-used"))
    };
    let (trouves, reperes): (Vec<String>, _) =
        titres("Notes\nChapitre 1 : Souvenirs de Londres\n[1] Un.\nChapitre 2\n[1] Deux.");
    assert_eq!(
        trouves,
        ["Notes⏎Chapitre 1 : Souvenirs de Londres", "Notes"]
    );
    assert_eq!(reperes, 1);
    // Le titre de la partie, déjà dans le livre, ou un autre.
    let (trouves, _) = titres("Partie 1 : Les débuts\nChapitre 1\n[1] Un.\nChapitre 2\n[1] Deux.");
    assert_eq!(trouves, ["", ""]);
    let (trouves, _) = titres("Partie 1 : À Londres\nChapitre 1\n[1] Un.\nChapitre 2\n[1] Deux.");
    assert_eq!(trouves, ["Partie 1 : À Londres", ""]);
}

#[test]
fn sig_12_deux_titres_de_notes_a_la_suite_sont_gardes() {
    let texte = deux_chapitres("[1]", "[2]");
    let fin = "Notes de l'auteur\n\nNotes\n[1] Un.\n[2] Deux.";
    let lu = lire(&[("partie1.txt", &format!("{texte}{fin}"))]);
    let titre = &lu.livre.parties[0].sous_parties[0].titre_notes;
    assert_eq!(montrer(titre), "Notes de l'auteur⏎Notes");
}

#[test]
fn sig_12_les_notes_retirees_ne_collent_pas_deux_paragraphes() {
    let options = options("librifix", "[structure]\nparagraph = \"blank-line\"");
    let texte = "Titre\n\nAlpha[1].\n[1] Un.\n## Sources\nBêta.";
    let lu = lire_avec(&options, &[("chapitre1.txt", texte)]);
    assert_eq!(lu.blocs()[0], "p Alpha<chapter-1/note-1>.");
    assert_eq!(compter(&lu, "text-put-back"), 0);
}

#[test]
fn not_12_un_retour_a_1_est_accepte_si_tout_correspond() {
    let texte = "[1] Un.\n[2] Deux.\n[1] Autre.";
    let (notes, codes) = notes_partagees("[1], [2]", "[1]", texte);
    let attendues = [
        "part-1/chapter-1: 1 p Un. | 2 p Deux.",
        "part-1/chapter-2: 1 p Autre.",
    ];
    assert_eq!(notes, attendues);
    assert_eq!(codes, ["notes-shared-by-order", "notes-shared"]);
    // Une note par chapitre, donc deux fois la note 1.
    let (notes, _) = notes_partagees("[1]", "[1]", "[1] Un.\n[1] Autre.");
    assert_eq!(notes.len(), 2);
}

#[test]
fn not_12_dans_le_doute_rien_n_est_reparti() {
    for (un, deux, notes) in [
        // Le chapitre 2 appelle une note 2 qui n'existe pas dans son groupe.
        ("[1], [2]", "[1], [2]", "[1] Un.\n[2] Deux.\n[1] Autre."),
        // Trois groupes pour deux chapitres.
        ("[1]", "[1]", "[1] Un.\n[1] Deux.\n[1] Trois."),
        // Une seule suite, mais le chapitre 2 recommence à 1 : où sont ses notes ?
        ("[1], [2]", "[1], [2]", "[1] Un.\n[2] Deux."),
        // Des notes sans chapitre avant celles qui en ont un.
        ("[1]", "[1]", "[1] Un.\n\nChapitre 2\n[1] Deux."),
    ] {
        let texte = deux_chapitres(un, deux);
        let lu = lire(&[("partie1.txt", &texte), ("notes partie 1.txt", notes)]);
        assert!(notes_par_partie(&lu).is_empty(), "{notes}");
        let bloquants = lu.signalements.iter();
        let bloquants: Vec<&str> = bloquants
            .filter(|s| s.gravite == Gravite::Bloquant)
            .map(|s| s.code.as_str())
            .collect();
        assert_eq!(bloquants, ["notes-not-shared"], "{notes}");
    }
    // Un chapitre qui n'existe pas.
    let notes = "Chapitre 1\n[1] Un.\nChapitre 7\n[1] Sept.";
    let texte = deux_chapitres("[1]", "[1]");
    let lu = lire(&[("partie1.txt", &texte), ("notes.txt", notes)]);
    assert_eq!(lu.codes()[0], "notes-section-unknown notes.txt:3");
    assert!(notes_par_partie(&lu).is_empty());
}

#[test]
fn not_12_les_notes_du_livre_suivent_les_parties() {
    let partie = deux_chapitres("[1]", "[1]");
    let fichiers = |notes: &'static str| {
        let fichiers = [
            ("introduction.txt", "Avant[1]"),
            ("partie1.txt", partie.as_str()),
            ("partie2.txt", partie.as_str()),
            ("notes.txt", notes),
        ];
        lire(&fichiers)
    };
    let attendues = [
        "introduction: 1 p a",
        "part-1/chapter-1: 1 p b",
        "part-1/chapter-2: 1 p c",
        "part-2/chapter-1: 1 p d",
        "part-2/chapter-2: 1 p e",
    ];
    // Les parties sont nommées, ou les chapitres y sont tous, dans l'ordre.
    for notes in [
        "Notes\n\nIntroduction\n[1] a\nPartie 1\nChapitre 1\n[1] b\nChapitre 2\n[1] c\n\
         Partie II : La fin\nChapitre 1\n[1] d\nChapitre 2\n[1] e",
        "Notes\n\nIntroduction\n[1] a\nChapitre 1\n[1] b\nChapitre 2\n[1] c\n\
         Chapitre 1\n[1] d\nChapitre 2\n[1] e",
        "[1] a\n[1] b\n[1] c\n[1] d\n[1] e",
    ] {
        let lu = fichiers(notes);
        assert_eq!(notes_par_partie(&lu), attendues, "{notes}");
    }
    // Une partie que deux livres ont, ou que le livre n'a pas.
    for titre in ["Partie 1", "Partie 9"] {
        let lu = lire(&[
            ("livre1/partie1/chapitre1.txt", "a[1]"),
            ("livre2/partie1/chapitre1.txt", "b[1]"),
            ("notes.txt", &format!("{titre}\n[1] a")),
        ]);
        let codes = lu.codes();
        assert!(codes.contains(&"notes-section-unknown notes.txt:1".to_string()));
    }
    // Un seul « Chapitre 2 » pour deux parties : on ne sait pas lequel.
    let lu = fichiers("Introduction\n[1] a\nChapitre 2\n[1] b");
    assert_eq!(lu.codes()[0], "notes-section-unknown notes.txt:3");
}

#[test]
fn not_12_un_titre_sans_numero_designe_aussi_son_chapitre() {
    let texte = "# Enfance\n\nAlpha[1].\n\n# La guerre\n\nBêta[1].\n\n";
    let notes = "Enfance\n[1] Un.\n\n# La guerre\n[1] Deux.";
    let attendues = ["part-1/chapter: 1 p Un.", "part-1/chapter#2: 1 p Deux."];
    let lu = lire(&[("partie1.txt", texte), ("notes.txt", notes)]);
    assert_eq!(notes_par_partie(&lu), attendues);
    let lu = lire(&[("partie1.txt", &format!("{texte}Notes\n\n{notes}"))]);
    assert_eq!(notes_par_partie(&lu), attendues);
    assert_eq!(lu.livre.parties[0].sous_parties.len(), 2);
}

#[test]
fn not_12_la_fin_d_un_fichier_coupe_est_lue_avec_prudence() {
    // Le dernier chapitre appelle toutes ses notes : elles sont à lui.
    let texte = deux_chapitres("[1]", "[1], [2]");
    let lu = lire(&[("partie1.txt", &format!("{texte}Notes\n[1] Un.\n[2] Deux."))]);
    assert_eq!(
        notes_par_partie(&lu),
        ["part-1/chapter-2: 1 p Un. | 2 p Deux."]
    );
    // Sans titre au-dessus, toutes doivent être appelées quelque part.
    let texte = deux_chapitres("[1]", "[2]");
    let lu = lire(&[("partie1.txt", &format!("{texte}[1] Un.\n[2] Deux."))]);
    assert_eq!(notes_par_partie(&lu).len(), 2);
    let lu = lire(&[(
        "partie1.txt",
        &format!("{texte}[1] Un.\n[2] Deux.\n[3] Trois."),
    )]);
    assert!(notes_par_partie(&lu).is_empty());
    // Un dernier chapitre encore vide ne garde pas les notes des autres.
    let vide = "Chapitre 1\n\nAlpha[1], bêta[2].\n\nChapitre 2\n\n[1] Un.\n[2] Deux.";
    let lu = lire(&[("partie1.txt", vide)]);
    assert_eq!(
        notes_par_partie(&lu),
        ["part-1/chapter-1: 1 p Un. | 2 p Deux."]
    );
    // Si un chapitre finit par ses notes, le dernier aussi : le deuxième n'en a pas.
    let trois = "Chapitre 1\n\na[1]\n\nNotes\n[1] Un.\n\nChapitre 2\n\nb[1]\n\n\
                 Chapitre 3\n\nc[1]\n\nNotes\n[1] Trois.\n[2] Fin.";
    let lu = lire(&[("partie1.txt", trois)]);
    let attendues = [
        "part-1/chapter-1: 1 p Un.",
        "part-1/chapter-3: 1 p Trois. | 2 p Fin.",
    ];
    assert_eq!(notes_par_partie(&lu), attendues);
    // Ce qui ressemble à des notes au-dessus des vraies reste dans le texte.
    let lu = lire(&[(
        "partie1.txt",
        &format!("{texte}[2] Liste.\n\nNotes\n[1] Un.\n[2] Deux."),
    )]);
    let attendues = ["part-1/chapter-1: 1 p Un.", "part-1/chapter-2: 2 p Deux."];
    assert_eq!(notes_par_partie(&lu), attendues);
    // Une bibliographie numérotée reste dans le dernier chapitre.
    let fin = "Notes\n[1] Un.\n[2] Deux.\n\nBibliographie\n[1] Turing.";
    let lu = lire(&[("partie1.txt", &format!("{texte}{fin}"))]);
    let attendues = ["part-1/chapter-1: 1 p Un.", "part-1/chapter-2: 2 p Deux."];
    assert_eq!(notes_par_partie(&lu), attendues);
    assert_eq!(lu.livre.parties[0].sous_parties[1].blocs.len(), 3);
    // Imposées dans leur fichier, elles ne sont pas cherchées à la fin.
    let options = options("librifix", "[notes]\nplacement = \"file\"");
    let lu = lire_avec(&options, &[("partie1.txt", &format!("{texte}{fin}"))]);
    assert!(notes_par_partie(&lu).is_empty());
}

#[test]
fn not_12_un_chapitre_qui_a_ses_notes_n_en_recoit_pas() {
    let lu = lire(&[
        ("chapitre1.txt", "Un\n\na[1]"),
        ("chapitre2.txt", "Deux\n\nb[1]\n\nNotes\n[1] À moi."),
        ("chapitre3.txt", "Trois\n\nc[2]"),
        ("notes.txt", "Notes de fin\n\n[1] Une.\n[2] Deux."),
    ]);
    let attendues = [
        "chapter-1: 1 p Une.",
        "chapter-2: 1 p À moi.",
        "chapter-3: 2 p Deux.",
    ];
    assert_eq!(notes_par_partie(&lu), attendues);
    assert_eq!(montrer(&lu.livre.parties[0].titre_notes), "Notes de fin");
    // Les notes d'une partie passent avant celles du livre.
    let lu = lire(&[
        ("Notes.txt", "[1] Du livre."),
        ("introduction.txt", "Avant[1]"),
        ("partie1/chapitre1.txt", "Un[1]"),
        ("partie1/notes.txt", "[1] De la partie."),
    ]);
    let attendues = [
        "introduction: 1 p Du livre.",
        "part-1/chapter-1: 1 p De la partie.",
    ];
    assert_eq!(notes_par_partie(&lu), attendues);
    // Un seul fichier de notes par partie et pour le livre.
    let lu = lire(&[
        ("chapitre1.txt", "Un[1]"),
        ("Notes.txt", "[1] a"),
        ("footnotes.txt", "[1] b"),
    ]);
    assert!(
        lu.codes()
            .contains(&"duplicate-notes footnotes.txt".to_string())
    );
    let lu = lire(&[("chapitre1.txt", "Un[1]"), ("notes.txt", "Rien.")]);
    assert_eq!(lu.codes()[0], "no-note-found notes.txt");
}

#[test]
fn not_12_un_nombre_entre_parentheses_ne_prend_pas_une_note() {
    // Avec cette convention, « (1) » peut être autre chose : les appels se suivent (NOT-8).
    let texte = "Chapitre 1\n\nEn (1954), alpha (1).\n\nChapitre 2\n\nLes 5 (1) et bêta (2).";
    let fichiers = [("partie1.txt", texte), ("notes.txt", "1) Un.\n2) Deux.")];
    let lu = lire_avec(&options("parentheses", ""), &fichiers);
    let attendues = ["part-1/chapter-1: 1 p Un.", "part-1/chapter-2: 2 p Deux."];
    assert_eq!(notes_par_partie(&lu), attendues);
}

#[test]
fn txt_6_le_html_des_notes_est_signale_dans_toutes_les_conventions() {
    let notes = |convention: &str, note: &str| {
        let fichiers = [
            ("chapitre1.txt", "Titre\n\nA."),
            ("notes chapitre 1.txt", note),
        ];
        lire_avec(&options(convention, ""), &fichiers).codes()
    };
    let attendus = [
        "unreferenced-note notes chapitre 1.txt:1",
        "html-not-read notes chapitre 1.txt",
    ];
    assert_eq!(notes("librifix", "[1] Un <u>mot</u>."), attendus);
    assert_eq!(
        notes("parentheses", "1) Un <u>mot</u>, voir (2)."),
        attendus
    );
}

#[test]
fn not_2_un_nombre_demesure_ne_cache_pas_les_notes() {
    let texte = "Titre\n\nAlpha[1].\n\n[99999999999999999999999999] Texte.\n\nNotes\n[1] Un.";
    let lu = lire(&[("chapitre1.txt", texte)]);
    assert_eq!(lu.livre.parties[0].notes.len(), 1);
}

#[test]
fn not_14_un_signe_oublie_est_un_doute_si_la_note_manque_en_face() {
    let texte = "Titre\n\nUn[1], deux[2 trois3], quatre(4], cinq[5], [1978 et 9].";
    let notes =
        "[1] Un.\n[2] Deux.\n[3] Trois.\n[4] Quatre.\n[5 Cinq.\n6] Six.\n[7] Sept.\nEn 8] rien.";
    let fichiers = [("chapitre1.txt", texte), ("notes chapitre 1.txt", notes)];
    let lu = lire(&fichiers);
    let doutes = |lu: &commun::Lu| {
        let doutes = lu
            .signalements
            .iter()
            .filter(|s| s.code.starts_with("maybe-"));
        let montrer = |s: &librifix_contrat::signalement::Signalement| {
            let ligne = s.origine.ligne.unwrap();
            format!(
                "{} {ligne} {} {}",
                s.code, s.valeurs["note"], s.valeurs["text"]
            )
        };
        doutes.map(montrer).collect::<Vec<String>>()
    };
    let attendus = [
        r#"maybe-note 5 "5" "[5 Cinq.""#,
        r#"maybe-note 6 "6" "6] Six.""#,
        r#"maybe-reference 3 "2" "[2""#,
        r#"maybe-reference 3 "3" "3]""#,
        r#"maybe-reference 3 "4" "(4]""#,
    ];
    assert_eq!(doutes(&lu), attendus);
    // La question de l'appel remplace « note jamais appelée ».
    assert_eq!(compter(&lu, "unreferenced-note"), 1);
    // Sans réponse, le texte est intact.
    assert!(
        lu.blocs()[0].contains("deux[2 trois3], quatre(4],"),
        "{:?}",
        lu.blocs()
    );

    // Tout corrigé, sauf un appel que l'utilisateur laisse.
    let choix = lu
        .signalements
        .iter()
        .filter(|s| s.code.starts_with("maybe-"));
    let reponses = choix.cloned().map(|mut doute| {
        let code = match doute.code.as_str() {
            "maybe-note" => "is-note",
            _ if doute.valeurs["note"] == "3" => "keep-as-text",
            _ => "is-reference",
        };
        doute.reponse = Some(librifix_contrat::signalement::Choix {
            code: code.to_string(),
            texte: None,
        });
        doute
    });
    let reponses: Vec<_> = reponses.collect();
    let lu = lire_avec_reponses(&options("librifix", ""), &fichiers, &reponses);
    let attendu = "p Un<chapter-1/note-1>, deux<chapter-1/note-2> trois3], quatre<chapter-1/note-4>, \
                   cinq<chapter-1/note-5>, [1978 et 9].";
    assert_eq!(lu.blocs(), [attendu]);
    assert_eq!(lu.livre.parties[0].notes.len(), 7);
    assert!(doutes(&lu).is_empty(), "{:?}", doutes(&lu));
}

#[test]
fn not_14_les_notes_de_fin_mal_ecrites_sont_trouvees() {
    let codes = |fin: &str| {
        let lu = lire(&[(
            "chapitre1.txt",
            &format!("Titre\n\nA[1], b[2], c[3].\n\n{fin}"),
        )]);
        let codes = lu.codes().into_iter();
        codes
            .filter(|c| c.starts_with("maybe-"))
            .collect::<Vec<String>>()
    };
    assert_eq!(
        codes("Notes\n[1] Un.\n[2 Deux.\n[3] Trois."),
        ["maybe-note chapitre1.txt:7"]
    );
    assert_eq!(
        codes("Notes\n[1 Un.\n[2] Deux.\n[3] Trois."),
        ["maybe-note chapitre1.txt:6"]
    );
    assert_eq!(
        codes("Notes\n[1] Un.\n[2] Deux.\n3] Trois."),
        ["maybe-note chapitre1.txt:8"]
    );
    // Rien ne manque : « 2) » est une liste dans la note.
    assert!(codes("Notes\n[1] Un.\n[2] Deux :\n[1 et 3]\n[3] Trois.").is_empty());
}

#[test]
fn not_14_les_autres_conventions_ont_les_memes_fautes() {
    let lu = lire_avec(
        &options("braces", ""),
        &[
            ("chapitre1.txt", "Titre\n\nUn{1, deux{2}."),
            ("notes chapitre 1.txt", "{1} Un.\n{2 Deux."),
        ],
    );
    let codes = lu.codes();
    assert!(
        codes.contains(&"maybe-reference chapitre1.txt:3".to_string()),
        "{codes:?}"
    );
    assert!(
        codes.contains(&"maybe-note notes chapitre 1.txt:2".to_string()),
        "{codes:?}"
    );
}

// Noms presque justes

#[test]
fn fic_20_un_nom_de_fichier_mal_ecrit_est_propose() {
    let propose = |nom: &str| {
        let lu = lire(&[("chapitre1.txt", "A[1]"), (nom, "[1] B")]);
        let doute = lu
            .signalements
            .iter()
            .find(|s| s.code == "misspelled-text")?;
        Some(doute.valeurs["suggestion"].as_str().unwrap().to_string())
    };
    for (nom, attendu) in [
        ("chaptire 3.txt", "chapitre 3"),
        ("Chapite_03.txt", "chapitre 3"),
        ("prolgue.txt", "prologue"),
        ("textes/remerciments.txt", "remerciements"),
        ("notes chaptire 1.txt", "notes chapitre 1"),
        ("tables des matieres.txt", "table des matières"),
    ] {
        assert_eq!(propose(nom).as_deref(), Some(attendu), "{nom}");
    }
    for nom in ["brouillon.txt", "idées 3.txt", "à relire.txt"] {
        assert_eq!(propose(nom), None, "{nom}");
    }
}

#[test]
fn img_5_un_nom_d_image_mal_ecrit_est_propose() {
    let propose = |cite: &str, images: &[&str]| {
        let texte = format!("Titre\n\n{cite}");
        let mut fichiers = vec![("chapitre1.txt", texte.as_str())];
        fichiers.extend(images.iter().map(|image| (*image, "")));
        let lu = lire(&fichiers);
        let doute = lu
            .signalements
            .iter()
            .find(|s| s.code == "misspelled-image")?;
        Some(doute.valeurs["suggestion"].as_str().unwrap().to_string())
    };
    let images = ["photos/carte.png", "volet 1.jpg"];
    assert_eq!(
        propose("cartes.png", &images).as_deref(),
        Some("photos/carte.png")
    );
    assert_eq!(
        propose("carte.jpg: Le port", &images).as_deref(),
        Some("photos/carte.png")
    );
    assert_eq!(
        propose("Volet 1.JPG", &images).as_deref(),
        Some("volet 1.jpg")
    );
    assert_eq!(propose("volet 2.jpg", &images), None);
    assert_eq!(propose("cartes.png", &["a/carte.png", "b/carte.png"]), None);
}

// Titres

/// Lit un fichier et rend le titre de sa partie, ses blocs et ses doutes.
fn titre_et_blocs(nom: &str, texte: &str) -> (String, Vec<String>, Vec<String>) {
    let lu = lire(&[(nom, texte), ("carte.png", "")]);
    let codes = lu.codes().into_iter().filter(|c| !c.starts_with("unused"));
    let codes = codes.collect();
    (montrer(&lu.livre.parties[0].titre), lu.blocs(), codes)
}

#[test]
fn txt_4_une_image_au_dessus_du_titre_reste_une_image() {
    for texte in ["carte.png\nTitre\nTexte.", "\ncarte.png\n\nTitre\n\nTexte."] {
        let (titre, blocs, codes) = titre_et_blocs("chapitre1.txt", texte);
        assert_eq!(titre, "Titre");
        assert_eq!(blocs, ["img carte.png | ", "p Texte."]);
        assert!(codes.is_empty(), "{codes:?}");
    }
    let (titre, blocs, codes) = titre_et_blocs("chapitre1.txt", "carte.png: Le port");
    assert_eq!(titre, "");
    assert_eq!(blocs, ["img carte.png | Le port"]);
    assert!(codes.is_empty(), "{codes:?}");
    // Une image absente n'est pas un titre non plus.
    let (titre, _, codes) = titre_et_blocs("chapitre1.txt", "absente.jpg\nTitre");
    assert_eq!(titre, "Titre");
    assert_eq!(codes, ["missing-image chapitre1.txt:1"]);
}

#[test]
fn txt_4_un_titre_qui_ressemble_a_un_paragraphe_est_un_doute() {
    let douteux = |texte: &str| {
        let (titre, _, codes) = titre_et_blocs("chapitre1.txt", texte);
        // Dans le doute, la lecture ne change pas.
        assert_eq!(titre, texte);
        codes == ["title-looks-like-text chapitre1.txt:1"]
    };
    assert!(douteux(LONG));
    let phrase = "Il pleuvait depuis trois jours, et le facteur est enfin arrivé hier.";
    assert!(douteux(phrase));
    assert!(douteux("Ce matin-là,"));
    for titre in [
        "Il pleut.",
        "Où il est question d'un chat",
        "Chapitre 1.",
        "Qui ?",
    ] {
        assert!(!douteux(titre), "{titre}");
    }
    // Un titre écrit avec un signe, ou qui nomme sa partie, est sûr.
    let (_, _, codes) = titre_et_blocs("chapitre1.txt", &format!("# {LONG}"));
    assert!(codes.is_empty(), "{codes:?}");
}

#[test]
fn txt_14_une_dedicace_n_a_pas_de_titre() {
    let (titre, blocs, codes) = titre_et_blocs("dédicace.txt", "À ma mère");
    assert_eq!(
        (titre.as_str(), blocs),
        ("", vec!["p À ma mère".to_string()])
    );
    assert!(codes.is_empty(), "{codes:?}");
    for texte in ["Dédicace\nÀ ma mère", "# Dédicace\nÀ ma mère"] {
        let (titre, blocs, _) = titre_et_blocs("dédicace.txt", texte);
        assert_eq!(
            (titre.as_str(), blocs),
            ("Dédicace", vec!["p À ma mère".to_string()])
        );
    }
    // La liste se change, et un nom inconnu est refusé.
    let options =
        |sortes: &str| options("librifix", &format!("[structure]\nuntitled = [{sortes}]"));
    let lu = lire_avec(
        &options("\"chapter\""),
        &[("chapitre1.txt", "Il était une fois.")],
    );
    assert_eq!(lu.blocs(), ["p Il était une fois."]);
    let lu = lire_avec(&options(""), &[("dédicace.txt", "À ma mère")]);
    assert_eq!(montrer(&lu.livre.parties[0].titre), "À ma mère");
    let defauts = Reader.verifier(&options("\"chapitre\""));
    assert_eq!(defauts[0].code, "unknown-part-kind");
}

#[test]
fn fic_16_les_separateurs_de_titre_viennent_de_la_convention() {
    let texte = "Chapitre 1 | Enfance\n\nAlpha.\n\nChapitre 2 |\n\nBêta.";
    let fichiers = [("partie1.txt", texte)];
    let signes = "[structure]\ntitle-separator = [\"|\"]";
    let lu = lire_avec(&options("librifix", signes), &fichiers);
    assert_eq!(lu.livre.parties[0].sous_parties.len(), 2);
    let codes = lire(&fichiers).codes();
    assert!(codes.contains(&"division-without-folder partie1.txt".to_string()));
    // Ceux de la convention par défaut n'y sont plus : une liste remplace l'autre (CFG-4).
    let texte = [("partie1.txt", "Chapitre 1 : Enfance\n\nAlpha.")];
    let codes = lire_avec(&options("librifix", signes), &texte).codes();
    assert!(codes.contains(&"division-without-folder partie1.txt".to_string()));
    let vide = options("librifix", "[structure]\ntitle-separator = [\"\"]");
    assert_eq!(Reader.verifier(&vide)[0].code, "pattern-empty");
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

/// Lit un chapitre qui finit par `fin`, et rend ses blocs, ses notes et les anomalies.
fn avec_fin(convention: &str, fin: &str) -> (Vec<String>, Vec<String>, Vec<String>) {
    let texte = format!("Titre\n\nAlpha[1], bêta[2].\n\n{fin}");
    let lu = lire_avec(
        &options("librifix", convention),
        &[("chapitre1.txt", &texte)],
    );
    let partie = &lu.livre.parties[0];
    let notes = partie.notes.iter().map(|note| {
        let blocs: Vec<String> = note.blocs.iter().map(montrer_bloc).collect();
        format!("{} {}", note.marque, blocs.join(" / "))
    });
    let titre = Some(montrer(&partie.titre_notes)).filter(|titre| !titre.is_empty());
    let notes = titre.into_iter().chain(notes).collect();
    (lu.blocs(), notes, lu.codes())
}

const LIEES: &str = "p Alpha<chapter-1/note-1>, bêta<chapter-1/note-2>.";

#[test]
fn not_2_des_notes_annoncees_sont_lues_a_la_fin_du_texte() {
    for (annonce, titre) in [
        ("NOTES\n\n", Some("NOTES")),
        ("## Notes :\n", Some("Notes :")),
        ("Notes du chapitre 1\n", Some("Notes du chapitre 1")),
        ("------------\nFußnoten\n---\n", Some("Fußnoten")),
        ("* * *\n", None),
        ("---\n\n", None),
        ("⁂\n", None),
    ] {
        let (blocs, notes, codes) = avec_fin("", &format!("{annonce}[1] Un.\n[2] Deux.\n"));
        assert_eq!(blocs, [LIEES], "{annonce}");
        let attendues: Vec<&str> = titre.into_iter().chain(["1 p Un.", "2 p Deux."]).collect();
        assert_eq!(notes, attendues, "{annonce}");
        let ligne = 5 + annonce.matches('\n').count();
        assert_eq!(codes, [format!("end-notes-found chapitre1.txt:{ligne}")]);
    }
    // Une seule note appelée suffit. L'autre est signalée, comme d'habitude.
    let (_, notes, codes) = avec_fin("", "Notes\n[1] Un.\n[7] Sept.");
    assert_eq!(notes.len(), 3);
    assert!(codes.contains(&"unreferenced-note chapitre1.txt:7".to_string()));
}

#[test]
fn not_2_sans_annonce_toutes_les_notes_doivent_etre_appelees() {
    let (blocs, notes, codes) = avec_fin("", "[1] Un.\n[2] Deux.");
    assert_eq!(blocs, [LIEES]);
    assert_eq!(notes, ["1 p Un.", "2 p Deux."]);
    assert_eq!(codes, ["end-notes-guessed chapitre1.txt:5"]);

    let (blocs, notes, codes) = avec_fin("", "[1] Un.\n[2] Deux.\n[3] Trois.");
    assert_eq!(blocs.len(), 4);
    assert!(notes.is_empty());
    assert_eq!(codes[0], "maybe-end-notes chapitre1.txt:5");
}

#[test]
fn not_2_une_liste_numerotee_n_est_pas_une_suite_de_notes() {
    let liste = "[1] il lit beaucoup\n[2] il court beaucoup";
    let lu = chapitre(&format!("Trois choses :\n{liste}"));
    assert_eq!(lu.blocs().len(), 3);
    assert_eq!(lu.codes(), ["reference-without-note chapitre1.txt"]);
    // La même liste écrite deux fois ne s'appelle pas elle-même.
    let lu = chapitre(&format!("{liste}\nEt encore :\n{liste}"));
    assert_eq!(lu.livre.parties[0].notes.len(), 0);
    // Même sous une coupure entre deux scènes, mais là, on le dit.
    let lu = chapitre(&format!("Trois choses :\n***\n{liste}"));
    assert_eq!(lu.blocs().len(), 4);
    assert_eq!(lu.codes()[0], "maybe-end-notes chapitre1.txt:5");
}

#[test]
fn not_2_une_ligne_du_texte_peut_commencer_par_un_appel() {
    let texte = "Alpha[1].\n[1] aussi, bêta[2].\n\n[1] Un.\n[2] Deux.";
    let lu = chapitre(texte);
    assert_eq!(lu.livre.parties[0].notes.len(), 2);
    assert_eq!(lu.blocs().len(), 2);
    // Une note en double reste une note si un titre les annonce (NOT-6).
    let (_, notes, codes) = avec_fin("", "Notes\n[1] Un.\n[2] Deux.\n[2] Bis.");
    assert_eq!(notes, ["Notes", "1 p Un.", "2 p Deux.", "2 p Bis."]);
    assert!(codes.contains(&"duplicate-note chapitre1.txt:8".to_string()));
}

#[test]
fn not_11_un_titre_arrete_les_notes() {
    // Une bibliographie, numérotée ou non, reste dans le texte.
    for suite in ["Turing, 1936.", "[1] Turing, 1936.\n[2] Church, 1936."] {
        for titre in ["Bibliographie", "## À lire"] {
            let fin = format!("Notes\n[1] Un.\n[2] Deux.\n\n{titre}\n{suite}");
            let (blocs, notes, codes) = avec_fin("", &fin);
            assert_eq!(notes, ["Notes", "1 p Un.", "2 p Deux."], "{fin}");
            assert_eq!(blocs.len(), 2 + suite.lines().count(), "{blocs:?}");
            assert_eq!(codes[0], "end-notes-found chapitre1.txt:6");
            // « [1] Turing » n'appelle pas la note 1.
            assert!(
                !blocs[2].contains('<') && !blocs[2].contains('\\'),
                "{blocs:?}"
            );
        }
    }
    // Sans titre connu, la suite est gardée dans la note, et c'est à vérifier.
    let (_, notes, codes) = avec_fin("", "Notes\n[1] Un.\n[2] Deux.\n\nÀ suivre.");
    assert_eq!(notes[2], "2 p Deux. / p À suivre.");
    assert!(codes.contains(&"text-after-notes chapitre1.txt:9".to_string()));
    // Si d'autres notes ont plusieurs paragraphes, c'est l'habitude de l'auteur.
    let (_, _, codes) = avec_fin("", "Notes\n[1] Un.\nSuite.\n[2] Deux.\nSuite.");
    assert_eq!(codes, ["end-notes-found chapitre1.txt:6"]);
}

#[test]
fn not_2_un_fichier_de_notes_l_emporte() {
    let texte = "Titre\n\nAlpha[1].\n\nNotes\n[1] Dans le texte.";
    let lu = lire(&[
        ("chapitre1.txt", texte),
        ("notes chapitre 1.txt", "[1] À part."),
    ]);
    let note = &lu.livre.parties[0].notes[0];
    assert_eq!(montrer_bloc(&note.blocs[0]), "p À part.");
    assert_eq!(lu.blocs().len(), 3);
    assert_eq!(lu.codes()[0], "end-notes-ignored chapitre1.txt:6");
}

#[test]
fn not_2_le_placement_peut_etre_impose() {
    let fin = "Notes\n[1] Un.\n[2] Deux.";
    let (blocs, notes, _) = avec_fin("[notes]\nplacement = \"file\"", fin);
    assert_eq!((blocs.len(), notes.len()), (4, 0));
    // Imposé, le placement se passe de preuve, et le titre ne reste pas dans le texte.
    let fin = "Notes\n[8] Huit.\n[9] Neuf.";
    let (blocs, notes, _) = avec_fin("[notes]\nplacement = \"end\"", fin);
    assert_eq!((blocs.len(), notes.len()), (1, 3));
    // Un fichier qui n'a que des lignes numérotées garde son titre et son texte.
    let options = options("librifix", "[notes]\nplacement = \"end\"");
    let lu = lire_avec(&options, &[("chapitre1.txt", "[1] Un.\n[2] Deux.")]);
    assert_eq!(montrer(&lu.livre.parties[0].titre), "[1] Un.");
}

#[test]
fn not_2_ce_qui_ressemble_a_une_annonce_reste_du_texte() {
    // Ces lignes ne sont ni un trait, ni un titre : les notes ne sont que devinées.
    for ligne in ["—", "a - b - c - d", "Notes", "Notre époque"] {
        let suite = if ligne == "Notes" {
            "Notes de cours\n"
        } else {
            ""
        };
        let fin = format!("{ligne}\n{suite}[1] Un.\n[2] Deux.");
        let (blocs, notes, _) = avec_fin("", &fin);
        assert_eq!(blocs, [LIEES.to_string(), format!("p {ligne}")]);
        assert!(notes.ends_with(&["1 p Un.".to_string(), "2 p Deux.".to_string()]));
    }
}

#[test]
fn not_11_la_suite_d_une_note_n_est_pas_un_titre() {
    let (_, notes, _) = avec_fin("", "Notes\n[1] Un.\n[2] Deux.\nAutre hypothèse.");
    assert_eq!(notes[2], "2 p Deux. / p Autre hypothèse.");
    // Une seule note de deux paragraphes n'a rien d'étonnant.
    let lu = chapitre("Alpha[1].\n\nNotes\n[1] Un.\nSuite.");
    assert_eq!(lu.codes(), ["end-notes-found chapitre1.txt:6"]);
}

#[test]
fn not_2_les_autres_conventions_trouvent_aussi_leurs_notes() {
    let texte = "Titre\n\nEn (1954), alpha (1), 5 (2) fois bêta (2).\n\n1) Un.\n2) Deux.";
    let lu = lire_avec(&options("parentheses", ""), &[("chapitre1.txt", texte)]);
    assert_eq!(lu.livre.parties[0].notes.len(), 2);
    assert_eq!(lu.codes()[0], "end-notes-guessed chapitre1.txt:5");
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
