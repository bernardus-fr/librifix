//! `librifix build`, du dossier de textes à l'epub.
//!
//! Avec la variable `LIBRIFIX_EPUBCHECK`, qui donne le chemin de `epubcheck.jar`, chaque epub
//! est aussi vérifié par epubcheck. GitHub Actions le fait à chaque envoi. Sans elle, le test
//! écrit qu'il n'a rien vérifié.

use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, File};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::Command;

use librifix_contrat::livre::{Contenu, Livre, Partie, Texte};
use serde_json::Value;
use zip::{CompressionMethod, ZipArchive};

struct Reponse {
    code: i32,
    sortie: String,
    erreurs: String,
}

/// Un dossier vide, avec ses propres préférences et ses propres données.
struct Lieu(PathBuf);

impl Lieu {
    fn new(nom: &str) -> Self {
        let dossier = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("epub-{nom}"));
        let _ = fs::remove_dir_all(&dossier);
        fs::create_dir_all(dossier.join("ici")).unwrap();
        Self(dossier)
    }

    fn ecrire(&self, nom: &str, texte: &str) {
        let chemin = self.0.join("ici").join(nom);
        fs::create_dir_all(chemin.parent().unwrap()).unwrap();
        fs::write(chemin, texte).unwrap();
    }

    fn lancer(&self, arguments: &[&str]) -> Reponse {
        let reponse = Command::new(env!("CARGO_BIN_EXE_librifix"))
            .args(["--ui-lang", "fr"])
            .args(arguments)
            .current_dir(self.0.join("ici"))
            .env("LIBRIFIX_CONFIG_DIR", self.0.join("configuration"))
            .env("SOURCE_DATE_EPOCH", "1798718401")
            .output()
            .unwrap();
        Reponse {
            code: reponse.status.code().unwrap(),
            sortie: String::from_utf8(reponse.stdout).unwrap(),
            erreurs: String::from_utf8(reponse.stderr).unwrap(),
        }
    }

    fn ici(&self, nom: &str) -> PathBuf {
        self.0.join("ici").join(nom)
    }
}

/// Lit un epub : chaque fichier et son contenu.
fn ouvrir(epub: &Path) -> BTreeMap<String, Vec<u8>> {
    let mut archive = ZipArchive::new(File::open(epub).unwrap()).unwrap();
    let premier = archive.by_index(0).unwrap();
    assert_eq!(premier.name().unwrap(), "mimetype");
    assert_eq!(premier.compression(), CompressionMethod::Stored);
    drop(premier);
    let mut fichiers = BTreeMap::new();
    for i in 0..archive.len() {
        let mut fichier = archive.by_index(i).unwrap();
        let mut contenu = Vec::new();
        fichier.read_to_end(&mut contenu).unwrap();
        fichiers.insert(fichier.name().unwrap().to_string(), contenu);
    }
    fichiers
}

fn page(fichiers: &BTreeMap<String, Vec<u8>>, nom: &str) -> String {
    let chemin = format!("OEBPS/{nom}");
    let contenu = fichiers.get(&chemin).unwrap_or_else(|| {
        panic!("{chemin} absent : {:?}", fichiers.keys());
    });
    String::from_utf8(contenu.clone()).unwrap()
}

/// Retire les balises d'une page, sans rien savoir de ce qu'elles veulent dire.
fn sans_balises(page: &str) -> String {
    let morceaux = page
        .split('<')
        .map(|m| m.split_once('>').map_or(m, |(_, texte)| texte));
    let texte: String = morceaux.collect();
    let texte = texte.replace("&lt;", "<").replace("&gt;", ">");
    texte.replace("&amp;", "&")
}

fn copier(depuis: &Path, vers: &Path) {
    fs::create_dir_all(vers).unwrap();
    for entree in fs::read_dir(depuis).unwrap() {
        let entree = entree.unwrap();
        let vers = vers.join(entree.file_name());
        if entree.path().is_dir() {
            copier(&entree.path(), &vers);
        } else {
            fs::copy(entree.path(), vers).unwrap();
        }
    }
}

/// Rend un texte où `|` remplace chaque appel de note.
fn texte(textes: &[Texte]) -> String {
    let montrer = |morceau: &Texte| match morceau {
        Texte::Brut(brut) => brut.texte.replace('|', " "),
        Texte::Italique(g) | Texte::Gras(g) | Texte::Exposant(g) | Texte::Indice(g) => {
            texte(&g.textes)
        }
        Texte::RetourLigne(_) => "\n".to_string(),
        Texte::AppelNote(_) => "|".to_string(),
        autre => panic!("{autre:?}"),
    };
    textes.iter().map(montrer).collect()
}

/// Rend tous les textes d'un livre compris, un par paragraphe, titre ou légende.
fn textes(partie: &Partie, textes_lus: &mut Vec<String>) {
    textes_lus.push(texte(&partie.titre));
    textes_lus.push(texte(&partie.titre_notes));
    let des_notes = partie.notes.iter().flat_map(|note| &note.blocs);
    for bloc in partie.blocs.iter().chain(des_notes) {
        match &bloc.contenu {
            Contenu::Paragraphe(p) => textes_lus.push(texte(&p.textes)),
            Contenu::Intertitre(t) => textes_lus.push(texte(&t.textes)),
            Contenu::Image(i) => textes_lus.push(texte(&i.legende)),
            _ => {}
        }
    }
    for sous_partie in &partie.sous_parties {
        textes(sous_partie, textes_lus);
    }
}

/// Rend toutes les classes nommées par une feuille de style.
fn classes_du_css(css: &str) -> BTreeSet<String> {
    // Les sélecteurs sont devant les accolades, les commentaires n'en sont pas.
    let sans_commentaires: String = css
        .split("/*")
        .map(|m| m.split_once("*/").map_or(m, |(_, suite)| suite))
        .collect();
    let regles = sans_commentaires.split('}');
    let selecteurs = regles.filter_map(|regle| regle.split_once('{').map(|(avant, _)| avant));
    let mut classes = BTreeSet::new();
    for selecteur in selecteurs {
        for suite in selecteur.split('.').skip(1) {
            let fin = suite.find(|c: char| !c.is_alphanumeric() && c != '-');
            classes.insert(suite[..fin.unwrap_or(suite.len())].to_string());
        }
    }
    classes
}

/// EPB-30 : une page n'a que des balises et des attributs prévus ici. En ajouter un oblige à
/// se demander s'il est utile. `style` n'y sera jamais, ni en balise ni en attribut.
fn est_minimal(page: &str, ou: &str) {
    const BALISES: &str = "html head title link body section nav aside figure figcaption img \
                           h1 h2 h3 h4 h5 h6 p br hr ol li a em strong sup sub span";
    const ATTRIBUTS: &str = "xmlns xmlns:epub lang xml:lang rel type href src alt class id \
                             epub:type role aria-label hidden";
    let connu = |liste: &str, nom: &str| liste.split_whitespace().any(|n| n == nom);
    // Après `<?xml ... ?>` et `<!DOCTYPE html>`.
    let (_, page) = page.split_once("<html").unwrap();
    for balise in format!("<html{page}").split('<').skip(1) {
        let (balise, _) = balise.split_once('>').unwrap();
        if balise.starts_with('/') {
            continue;
        }
        let (nom, attributs) = balise.split_once(' ').unwrap_or((balise, ""));
        let nom = nom.trim_end_matches('/');
        assert!(connu(BALISES, nom), "{ou} : <{nom}>");
        // Hors des guillemets, il ne reste que des noms suivis de `=`.
        let noms = attributs.split('"').step_by(2);
        for attribut in noms.map(|n| n.trim_matches([' ', '=', '/'])) {
            assert!(
                attribut.is_empty() || connu(ATTRIBUTS, attribut),
                "{ou} : {attribut}"
            );
        }
        // Un `span` ne dit rien par lui-même : sans classe, il ne sert à rien.
        assert!(
            nom != "span" || attributs.contains("class="),
            "{ou} : {balise}"
        );
        assert!(!attributs.contains("class=\"\""), "{ou} : {balise}");
    }
}

/// Vérifie ce qui doit être vrai de tout epub, sans se servir du code du module.
fn verifier(nom: &str, fichiers: &BTreeMap<String, Vec<u8>>, livre: &Livre) {
    let css = page(fichiers, "Styles/book.css");
    let classes_du_css = classes_du_css(&css);
    let mut tout = String::new();
    for (chemin, contenu) in fichiers.iter().filter(|(c, _)| c.ends_with(".xhtml")) {
        let page = String::from_utf8(contenu.clone()).unwrap();
        // EPB-9 : aucune trace du travail.
        for trace in ["data-", "<!--", "Librifix"] {
            let voulu = trace == "Librifix" && nom.starts_with("sample");
            assert!(voulu || !page.contains(trace), "{nom} {chemin} : {trace}");
        }
        assert!(!page.contains("id=\"b-"), "{nom} {chemin}");
        est_minimal(&page, &format!("{nom} {chemin}"));
        // EPB-14 : chaque classe est dans la feuille de style.
        for classes in page.split("class=\"").skip(1) {
            for classe in classes.split('"').next().unwrap().split(' ') {
                assert!(classes_du_css.contains(classe), "{nom} : .{classe}");
            }
        }
        // EPB-10 : un `id` n'existe que si un lien s'en sert.
        for id in page.split(" id=\"").skip(1) {
            let id = id.split('"').next().unwrap();
            let lien = format!("#{id}\"");
            let servi = fichiers
                .values()
                .any(|f| String::from_utf8_lossy(f).contains(&lien));
            assert!(servi, "{nom} {chemin} : {id}");
        }
        tout += &sans_balises(&page);
    }
    // Les retours à la ligne et les appels coupent un texte : ses mots suffisent.
    let mots = |texte: &str| -> String { texte.chars().filter(|c| c.is_alphanumeric()).collect() };
    let mut attendus = Vec::new();
    livre
        .parties
        .iter()
        .for_each(|partie| textes(partie, &mut attendus));
    let tout = mots(&tout);
    for attendu in attendus {
        // Entre deux appels, le texte est entier.
        for morceau in attendu.split('|').map(mots) {
            assert!(tout.contains(&morceau), "{nom} : « {morceau} » absent");
        }
    }
}

/// Lance epubcheck sur tous ces epub. Rend faux s'il n'est pas là.
fn epubcheck(epubs: &[PathBuf]) -> bool {
    let Some(jar) = std::env::var_os("LIBRIFIX_EPUBCHECK") else {
        println!("NON VÉRIFIÉ : LIBRIFIX_EPUBCHECK ne donne pas le chemin de epubcheck.jar");
        return false;
    };
    let jar = &jar;
    let verifier = move |epub: &PathBuf| {
        let reponse = Command::new("java")
            .arg("-jar")
            .arg(jar)
            .args(["--failonwarnings", "--locale", "en"])
            .arg(epub)
            .output()
            .expect("java");
        let dit = String::from_utf8_lossy(&reponse.stdout).into_owned()
            + &String::from_utf8_lossy(&reponse.stderr);
        assert!(reponse.status.success(), "{} :\n{dit}", epub.display());
    };
    // Java met plusieurs secondes à démarrer : autant de vérifications à la fois que possible.
    let taches = std::thread::available_parallelism()
        .map_or(1, usize::from)
        .min(4);
    std::thread::scope(|tous| {
        for lot in epubs.chunks(epubs.len().div_ceil(taches).max(1)) {
            tous.spawn(move || lot.iter().for_each(verifier));
        }
    });
    true
}

#[test]
fn epb_2_chaque_livre_de_test_donne_un_epub_juste() {
    let livres = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/livres");
    let lieu = Lieu::new("livres");
    let mut noms: Vec<String> = fs::read_dir(&livres)
        .unwrap()
        .map(|entree| entree.unwrap())
        .filter(|entree| entree.path().is_dir() && entree.file_name() != "attendus")
        .map(|entree| entree.file_name().into_string().unwrap())
        .collect();
    noms.sort();
    let reglages: [&[&str]; 3] = [
        &[],
        &[
            "--set",
            "epub.repeated-notes=copies",
            "--set",
            "epub.toc-depth=3",
            "--set",
            "epub.image-layout=center",
            "--set",
            "images.max-width=40",
            "--set",
            "images.jpeg-quality=60",
        ],
        &[
            "--set",
            "epub.note-numbering=source",
            "--set",
            "epub.default-alt=none",
            "--set",
            "images.convert=false",
            "--meta",
            "series=Vies & œuvres",
            "--meta",
            "series.volume=2",
            "--meta",
            "contributors=Anne Martin (translator)",
            "--meta",
            "isbn=978-0-00-000000-2",
            "--meta",
            "date=2026-12",
            "--meta",
            "subtitle=Un <essai>",
        ],
    ];
    let mut epubs = Vec::new();
    let mut bloques = Vec::new();
    for nom in &noms {
        // `build` garde le titre dans le projet : il travaille sur une copie.
        copier(&livres.join(nom), &lieu.ici(nom));
        let langue = if nom == "en-allemand" { "de" } else { "fr" };
        let inspecte = lieu.lancer(&["inspect", nom, "--json", "--lang", langue]);
        let messages = inspecte
            .sortie
            .lines()
            .map(|l| serde_json::from_str::<Value>(l).unwrap());
        let livre = messages.into_iter().find_map(|mut message| {
            (message["type"] == "book").then(|| message["book"].take().to_string())
        });
        // Tous les réglages partout prendraient des minutes de plus : ces livres-là ont ce que
        // les réglages changent.
        let riche = [
            "crochets",
            "images",
            "intertitres",
            "une-partie-en-un-fichier",
        ];
        let nombre = if riche.contains(&nom.as_str()) {
            reglages.len()
        } else {
            1
        };
        for (rang, reglage) in reglages[..nombre].iter().enumerate() {
            let sortie = format!("{nom}-{rang}.epub");
            let mut arguments = vec!["build", nom, "--title", "Un « livre » & demi"];
            arguments.extend([
                "--author",
                "Jean Dupont",
                "--lang",
                langue,
                "--output",
                &sortie,
            ]);
            arguments.extend(*reglage);
            let reponse = lieu.lancer(&arguments);
            assert_eq!(
                reponse.code, inspecte.code,
                "{nom} : {}{}",
                reponse.sortie, reponse.erreurs
            );
            if reponse.code != 0 {
                assert!(!lieu.ici(&sortie).exists());
                bloques.push(nom.as_str());
                break;
            }
            let fichiers = ouvrir(&lieu.ici(&sortie));
            verifier(
                nom,
                &fichiers,
                &Livre::depuis_json(livre.as_ref().unwrap()).unwrap(),
            );
            epubs.push(lieu.ici(&sortie));
        }
    }
    let attendus = [
        "fichiers-douteux",
        "illisible",
        "noms-presque-justes",
        "notes-impossibles-a-repartir",
        "page-xhtml",
    ];
    assert_eq!(bloques, attendus);
    epubcheck(&epubs);
}

const CHAPITRE: &str = "Le départ\n\nUn mot[1], un autre[2][1].\n\n## Plus loin\nLa suite de ce \
                        chapitre est un paragraphe ordinaire.\n\nNotes\n[1] Une.\n[2] Deux, voir [1].\n";

#[test]
fn epb_3_et_4_chaque_appel_et_chaque_retour_se_repondent() {
    let lieu = Lieu::new("notes");
    lieu.ecrire("livre/chapitre 1.txt", CHAPITRE);
    let construire = |reglage: &str| {
        let arguments = [
            "build", "livre", "--title", "T", "--lang", "fr", "--force", "--set", reglage,
        ];
        let reponse = lieu.lancer(&arguments);
        assert_eq!(reponse.code, 0, "{}", reponse.erreurs);
        epubcheck(&[lieu.ici("T.epub")]);
        let fichiers = ouvrir(&lieu.ici("T.epub"));
        let texte = page(&fichiers, "Text/chapter-01.xhtml");
        (texte, page(&fichiers, "Text/notes-chapter-01.xhtml"))
    };
    let compter = |texte: &str, motif: &str| texte.matches(motif).count();
    let (texte, notes) = construire("epub.repeated-notes=once");
    assert_eq!(compter(&texte, "notes-chapter-01.xhtml#note-1\""), 2);
    for id in ["ref-1", "ref-1-2", "ref-2"] {
        assert_eq!(compter(&texte, &format!("id=\"{id}\"")), 1, "{texte}");
        assert_eq!(
            compter(&notes, &format!("chapter-01.xhtml#{id}\"")),
            1,
            "{notes}"
        );
    }
    // La note 2 appelle la note 1, qui y revient aussi.
    assert!(notes.contains("href=\"#note-1\" id=\"ref-1\""), "{notes}");
    assert!(
        notes.contains("a</a>") && notes.contains("c</a>"),
        "{notes}"
    );
    // Deux appels collés ne se lisent pas « 21 ».
    assert!(
        texte.contains("<sup class=\"note-separator\">, </sup>"),
        "{texte}"
    );

    let (texte, notes) = construire("epub.repeated-notes=copies");
    assert!(
        texte.contains("#note-1\"") && texte.contains("#note-1-2\""),
        "{texte}"
    );
    assert_eq!(compter(&notes, "<aside"), 3);
    assert_eq!(compter(&notes, "Une."), 2);
}

#[test]
fn epb_29_un_appel_reste_avec_son_mot() {
    let lieu = Lieu::new("appel");
    let image = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/livres/images/carte.png");
    lieu.ecrire(
        "livre/chapitre 1.txt",
        "Un\n\nUne voiture [1]. *Puis [2]* rien.\ncarte.png: Le plan [1]\n\nNotes\n[1] A.\n[2] B.",
    );
    fs::copy(image, lieu.ici("livre/carte.png")).unwrap();
    let reponse = lieu.lancer(&["build", "livre", "--title", "T", "--lang", "fr"]);
    assert_eq!(reponse.code, 0, "{}{}", reponse.sortie, reponse.erreurs);
    let texte = page(&ouvrir(&lieu.ici("T.epub")), "Text/chapter-01.xhtml");
    for attendu in ["voiture\u{a0}<sup>", "Puis\u{a0}<sup>", "plan\u{a0}<sup>"] {
        assert!(texte.contains(attendu), "{attendu} : {texte}");
    }
    assert!(texte.contains("alt=\"Le plan\""), "{texte}");
}

#[test]
fn img_6_les_images_sont_reduites_sans_toucher_a_celles_de_l_utilisateur() {
    let lieu = Lieu::new("images");
    let images = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/livres/images");
    copier(&images, &lieu.ici("livre"));
    let largeur = |reglages: &[&str]| {
        let dire = ["build", "livre", "--title", "T", "--lang", "fr", "--force"];
        let reponse = lieu.lancer(&[&dire, reglages].concat());
        assert_eq!(reponse.code, 0, "{}{}", reponse.sortie, reponse.erreurs);
        let carte = &ouvrir(&lieu.ici("T.epub"))["OEBPS/Images/carte.png"];
        // La largeur d'un PNG est toujours au même endroit.
        u32::from_be_bytes(carte[16..20].try_into().unwrap())
    };
    let entiere = largeur(&[]);
    assert_eq!(largeur(&["--set", "images.max-width=5"]), 5);
    let sans = [
        "--set",
        "images.max-width=5",
        "--set",
        "images.resize=false",
    ];
    assert_eq!(largeur(&sans), entiere);
    let avant = fs::read(images.join("carte.png")).unwrap();
    assert_eq!(fs::read(lieu.ici("livre/carte.png")).unwrap(), avant);
    let faux = lieu.lancer(&["build", "livre", "--set", "images.jpeg-quality=0"]);
    assert_eq!(faux.code, 2, "{}", faux.erreurs);
}

#[test]
fn epb_22_et_25_l_ordre_des_pages_et_les_deux_tables() {
    let lieu = Lieu::new("ordre");
    for (nom, texte) in [
        ("dédicace.txt", "À ma mère"),
        ("partie 1/chapitre 1.txt", CHAPITRE),
        ("partie 2/chapitre 1.txt", "Le retour\n\nTexte."),
        ("quatrième de couverture.txt", "Un résumé"),
    ] {
        lieu.ecrire(&format!("livre/{nom}"), texte);
    }
    let construire = |reglage: &str| {
        let arguments = [
            "build", "livre", "--title", "T", "--lang", "fr", "--force", "--set", reglage,
        ];
        let reponse = lieu.lancer(&arguments);
        assert_eq!(reponse.code, 0, "{}{}", reponse.sortie, reponse.erreurs);
        ouvrir(&lieu.ici("T.epub"))
    };
    let fichiers = construire("epub.toc-depth=2");
    let opf = page(&fichiers, "content.opf");
    let ordre: Vec<&str> = opf
        .split("idref=\"")
        .skip(1)
        .map(|suite| suite.split('"').next().unwrap())
        .collect();
    let attendu = [
        "back-cover",
        "title-page",
        "nav",
        "dedication",
        "part-01",
        "part-01-chapter-01",
        "part-02",
        "part-02-chapter-01",
        "notes-part-01-chapter-01",
    ];
    assert_eq!(ordre, attendu);
    let entrees = [
        "Quatrième de couverture",
        "Dédicace",
        "Partie 1",
        "Le départ",
        "Plus loin",
        "Partie 2",
        "Le retour",
        "Notes",
    ];
    for table in [
        page(&fichiers, "Text/nav.xhtml"),
        page(&fichiers, "toc.ncx"),
    ] {
        let places: Vec<usize> = entrees
            .iter()
            .map(|entree| table.find(&format!(">{entree}<")).expect(entree))
            .collect();
        assert!(places.is_sorted(), "{table}");
        assert!(
            table.contains("part-01-chapter-01.xhtml#section-1\""),
            "{table}"
        );
        // Une seule ligne pour toutes les notes, et rien pour la page de garde.
        assert_eq!(table.matches("notes-part").count(), 1, "{table}");
        let visible = table.split("landmarks").next().unwrap();
        assert!(!visible.contains("title-page"), "{table}");
    }
    let sans = page(&construire("epub.toc-depth=1"), "Text/nav.xhtml");
    assert!(!sans.contains("Plus loin"), "{sans}");
    let refuse = lieu.lancer(&["build", "livre", "--set", "epub.toc-depth=9"]);
    assert_eq!(refuse.code, 2, "{}", refuse.erreurs);
}

#[test]
fn qua_7_les_decisions_du_module_sont_dans_les_logs() {
    let lieu = Lieu::new("logs");
    lieu.ecrire("livre/chapitre 1.txt", CHAPITRE);
    let reponse = lieu.lancer(&["build", "livre", "--title", "T", "--lang", "fr", "-d"]);
    for attendu in [
        "rang=1 fichier=\"title-page.xhtml\"",
        "fichier=\"notes-chapter-01.xhtml\" notes=2",
        "epub fabriqué",
        "livre posé",
    ] {
        assert!(
            reponse.erreurs.contains(attendu),
            "{attendu} :\n{}",
            reponse.erreurs
        );
    }
}

#[test]
fn epb_7_et_8_le_meme_livre_donne_le_meme_fichier() {
    let lieu = Lieu::new("meme");
    lieu.ecrire("livre/chapitre 1.txt", CHAPITRE);
    let mut lus = Vec::new();
    for sortie in ["un.epub", "deux.epub"] {
        let arguments = [
            "build", "livre", "--title", "T", "--lang", "fr", "--output", sortie,
        ];
        assert_eq!(lieu.lancer(&arguments).code, 0);
        lus.push(fs::read(lieu.ici(sortie)).unwrap());
    }
    assert_eq!(lus[0], lus[1]);
}

#[test]
fn met_2_et_3_ce_qu_on_dit_du_livre_est_garde_sans_projet() {
    let lieu = Lieu::new("garde");
    lieu.ecrire("livre/chapitre 1.txt", "Un\n\nTexte.");
    let manque = lieu.lancer(&["build", "livre", "--title", "Turing"]);
    assert_eq!(manque.code, 2);
    assert!(manque.erreurs.contains("--lang fr"), "{}", manque.erreurs);

    let complet = [
        "build", "livre", "--title", "Turing", "--lang", "fr", "--author", "A",
    ];
    let premier = lieu.lancer(&complet);
    assert_eq!(premier.code, 0, "{}", premier.erreurs);
    assert!(premier.sortie.contains("NON VÉRIFIÉ"), "{}", premier.sortie);
    assert!(
        premier.sortie.contains("est gardé dans"),
        "{}",
        premier.sortie
    );
    // Rien n'est écrit au milieu des textes (PRJ-2).
    assert_eq!(fs::read_dir(lieu.ici("livre")).unwrap().count(), 1);

    let deja = lieu.lancer(&["build", "livre"]);
    assert_eq!(deja.code, 1);
    assert!(deja.erreurs.contains("--force"), "{}", deja.erreurs);
    let encore = lieu.lancer(&["build", "livre", "--force", "--json"]);
    assert_eq!(encore.code, 0, "{}", encore.erreurs);
    assert!(
        encore.sortie.contains(r#""checked":false"#),
        "{}",
        encore.sortie
    );
    let opf = page(&ouvrir(&lieu.ici("Turing.epub")), "content.opf");
    assert!(
        opf.contains(">Turing</dc:title>") && opf.contains(">A</dc:creator>"),
        "{opf}"
    );
}

#[test]
fn met_2_dans_un_projet_c_est_librifix_toml_qui_les_garde() {
    let lieu = Lieu::new("projet");
    lieu.ecrire("livre/librifix.toml", "# À moi\n[book]\ntitle = \"Un\"\n");
    lieu.ecrire("livre/sources/chapitre 1.txt", "Un\n\nTexte.");
    let reponse = lieu.lancer(&["build", "livre", "--lang", "fr", "--meta", "publisher=Moi"]);
    assert_eq!(reponse.code, 0, "{}", reponse.erreurs);
    assert!(lieu.ici("livre/output/Un.epub").is_file());
    let projet = fs::read_to_string(lieu.ici("livre/librifix.toml")).unwrap();
    assert!(
        projet.starts_with("# À moi\n[book]\ntitle = \"Un\"\n"),
        "{projet}"
    );
    assert!(projet.contains("publisher = \"Moi\""), "{projet}");
    // Refaire le livre d'un projet ne demande rien.
    assert_eq!(lieu.lancer(&["build", "livre"]).code, 0);
}

#[test]
fn prj_2_le_livre_ne_se_pose_pas_au_milieu_des_textes() {
    let lieu = Lieu::new("milieu");
    lieu.ecrire("chapitre 1.txt", "Un\n\nTexte.");
    let reponse = lieu.lancer(&["build", ".", "--title", "T", "--lang", "fr"]);
    assert_eq!(reponse.code, 1);
    assert!(reponse.erreurs.contains("--output"), "{}", reponse.erreurs);
    assert_eq!(fs::read_dir(lieu.ici("")).unwrap().count(), 1);
}

#[test]
fn cmd_23_une_reponse_debloque_un_livre() {
    let lieu = Lieu::new("reponse");
    lieu.ecrire("livre/chapitre 1.txt", "Un\n\nTexte.");
    lieu.ecrire("livre/brouillon.txt", "À revoir");
    let dire = ["build", "livre", "--title", "T", "--lang", "fr"];
    let bloque = lieu.lancer(&dire);
    assert_eq!(bloque.code, 1);
    assert!(
        bloque.sortie.starts_with("Livre non créé"),
        "{}",
        bloque.sortie
    );
    assert!(!lieu.ici("T.epub").exists());
    // Le titre est déjà gardé : seule la réponse manque.
    let regle = lieu.lancer(&["build", "livre", "--answer", "1=b"]);
    assert_eq!(regle.code, 0, "{}{}", regle.sortie, regle.erreurs);
    assert!(lieu.ici("T.epub").is_file());
    let faux = lieu.lancer(&["build", "livre", "--meta", "publisher"]);
    assert_eq!(faux.code, 2, "{}", faux.erreurs);
}

#[test]
fn epb_30_la_feuille_de_style_n_a_rien_de_superflu() {
    let module = Path::new(env!("CARGO_MANIFEST_DIR")).join("../modules/epub");
    let lire = |nom: &str| fs::read_to_string(module.join(nom)).unwrap();
    let css = lire("styles/book.css");
    let code = lire("src/pages.rs") + &lire("src/paquet.rs");
    let classes = classes_du_css(&css);
    assert!(classes.len() > 15, "{classes:?}");
    for classe in classes {
        assert!(
            code.contains(&format!("\"{classe}\"")),
            "inutile : .{classe}"
        );
    }
    // La même liste de sélecteurs deux fois serait une règle à réunir.
    let mut vues = BTreeSet::new();
    let regles = css.lines().filter(|ligne| ligne.ends_with('{'));
    for regle in regles {
        assert!(vues.insert(regle), "en double : {regle}");
    }
}
