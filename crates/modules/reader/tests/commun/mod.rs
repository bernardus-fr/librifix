//! De quoi lancer `reader` sur quelques lignes de texte.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};

use librifix_contrat::livre::{Bloc, Contenu, Livre, Metadonnees, Objet, Texte};
use librifix_contrat::matiere;
use librifix_contrat::module::{Demande, Module};
use librifix_contrat::signalement::Signalement;
use librifix_contrat::texte_brut::{Fichier, Ligne, TexteBrut};
use librifix_reader::Reader;
use serde_json::{Value, json};

/// Ce que `reader` a rendu.
pub struct Lu {
    pub livre: Livre,
    pub signalements: Vec<Signalement>,
    pub sortie: PathBuf,
}

/// Rend les réglages d'une convention fournie, après `changements`, écrits en TOML.
pub fn options(convention: &str, changements: &str) -> Objet {
    let mut options = json!({"convention": convention, "order": []});
    let fournis = Reader.reglages_fournis();
    let couches = ["file-names", "librifix", convention]
        .into_iter()
        .map(|nom| fournis.iter().find(|(n, _)| *n == nom).unwrap().1);
    for couche in couches.chain([changements]) {
        let table: toml::Table = toml::from_str(couche).unwrap();
        for (nom, valeur) in table {
            match serde_json::to_value(&valeur).unwrap() {
                Value::Object(rubrique) => {
                    for (cle, valeur) in rubrique {
                        options[&nom][&cle] = valeur;
                    }
                }
                valeur => options[&nom] = valeur,
            }
        }
    }
    options.as_object().unwrap().clone()
}

/// Lit des fichiers donnés par leur nom et leur texte. Un nom sans `.txt` est une image.
pub fn lire_avec(options: &Objet, fichiers: &[(&str, &str)]) -> Lu {
    static NUMERO: AtomicU32 = AtomicU32::new(0);
    let numero = NUMERO.fetch_add(1, Ordering::Relaxed);
    let nom = format!("reader-{}-{numero}", std::process::id());
    let dossier = Path::new(env!("CARGO_TARGET_TMPDIR")).join(nom);
    let (entree, sortie) = (dossier.join("entree"), dossier.join("sortie"));
    fs::create_dir_all(&entree).unwrap();
    fs::create_dir_all(&sortie).unwrap();

    let mut textes = Vec::new();
    for (chemin, texte) in fichiers {
        if chemin.ends_with(".txt") {
            let lignes = (1..).zip(texte.lines()).map(|(n, l)| Ligne::new(n, l));
            textes.push(Fichier::new(chemin, lignes.collect()));
        } else {
            let image = entree.join("files").join(chemin);
            fs::create_dir_all(image.parent().unwrap()).unwrap();
            fs::write(image, texte).unwrap();
        }
    }
    matiere::ecrire_texte(&entree, &TexteBrut::new(textes)).unwrap();

    assert_eq!(Reader.verifier(options), []);
    let demande = Demande {
        entree: &entree,
        sortie: &sortie,
        options,
        livre: &Metadonnees::default(),
        threads: 1,
    };
    let signalements = Reader.travailler(&demande).unwrap();
    let livre = matiere::lire_livre(&sortie).unwrap();
    Lu {
        livre,
        signalements,
        sortie,
    }
}

/// Lit des fichiers avec la convention par défaut.
pub fn lire(fichiers: &[(&str, &str)]) -> Lu {
    lire_avec(&options("librifix", ""), fichiers)
}

impl Lu {
    /// Rend les signalements sous la forme `code fichier:ligne`.
    pub fn codes(&self) -> Vec<String> {
        let montrer = |s: &Signalement| {
            let fichier = s.origine.fichier.as_deref().unwrap_or("-");
            match s.origine.ligne {
                Some(ligne) => format!("{} {fichier}:{ligne}", s.code),
                None => format!("{} {fichier}", s.code),
            }
        };
        self.signalements.iter().map(montrer).collect()
    }

    /// Rend les blocs de la première partie, chacun sur une ligne lisible.
    pub fn blocs(&self) -> Vec<String> {
        self.livre.parties[0]
            .blocs
            .iter()
            .map(montrer_bloc)
            .collect()
    }
}

/// Montre un bloc : `h2 Titre`, `p Du _texte_`.
pub fn montrer_bloc(bloc: &Bloc) -> String {
    match &bloc.contenu {
        Contenu::Paragraphe(p) => format!("p {}", montrer(&p.textes)),
        Contenu::Intertitre(t) => format!("h{} {}", t.niveau, montrer(&t.textes)),
        Contenu::Separateur(_) => "---".to_string(),
        Contenu::Image(i) => format!("img {} | {}", i.fichier, montrer(&i.legende)),
        autre => format!("{autre:?}"),
    }
}

/// Montre un texte : `_italique_`, `**gras**`, `^exposant^`, `<note>`, `⏎`.
pub fn montrer(textes: &[Texte]) -> String {
    textes
        .iter()
        .map(|texte| match texte {
            Texte::Brut(t) => t.texte.clone(),
            Texte::Italique(g) => format!("_{}_", montrer(&g.textes)),
            Texte::Gras(g) => format!("**{}**", montrer(&g.textes)),
            Texte::Exposant(g) => format!("^{}^", montrer(&g.textes)),
            Texte::Indice(g) => format!("~{}~", montrer(&g.textes)),
            Texte::RetourLigne(_) => "⏎".to_string(),
            Texte::AppelNote(a) => format!("<{}>", a.note),
            autre => format!("{autre:?}"),
        })
        .collect()
}
