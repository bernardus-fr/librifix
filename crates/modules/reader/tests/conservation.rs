//! Aucun texte ne disparaît (SIG-12) : des livres fabriqués au hasard, toujours les mêmes.
//!
//! Chaque ligne écrite porte un mot qui n'existe nulle part ailleurs. Il suffit de chercher ces
//! mots dans le livre obtenu : ce contrôle ne dépend pas de celui de `reader`.

mod commun;

use commun::{lire_avec, lire_avec_reponses, options};
use librifix_contrat::signalement::{Choix, Gravite, Signalement};

/// Un hasard qui donne toujours la même suite, pour qu'un échec se reproduise.
struct Hasard(u64);

impl Hasard {
    fn jusqu_a(&mut self, fin: usize) -> usize {
        // Le générateur congruentiel linéaire de Knuth. Ses bits hauts sont les meilleurs.
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 33) as usize % fin
    }

    fn choisir<'a>(&mut self, choix: &[&'a str]) -> &'a str {
        choix[self.jusqu_a(choix.len())]
    }
}

/// Des lignes ordinaires, et des lignes faites pour tromper. `@` devient le mot unique, `#n`
/// un petit nombre.
const LIGNES: &[&str] = &[
    "",
    "",
    "",
    "@ est un paragraphe assez long pour qu'on ne le confonde pas avec un titre, ni avec un vers[%].",
    "@ est un autre paragraphe, assez long lui aussi, qui appelle une note [%] au milieu de sa phrase.",
    "Une ligne courte @",
    "    Un titre en retrait @",
    "## Un intertitre @",
    "### Plus bas @[%]",
    "# Un chapitre @",
    "Chapitre % : @",
    "Chapitre % @",
    "Chapitre %",
    "Partie % : @",
    "Partie %",
    "Épilogue",
    "Épilogue : @",
    "[%] La note @.",
    "[%] La note @ et un renvoi [%].",
    "[%]",
    "[% La note mal ouverte @",
    "%] Une autre @",
    "Notes",
    "Notes du chapitre %",
    "Notes sur @",
    "Bibliographie",
    "* * *",
    "----",
    "…",
    "— Vraiment ? dit @.",
    "*Un @ en italique* et **du gras**",
    "*Un signe @ jamais fermé",
    "\\# Un signe annulé @",
    "\\[%] annulé @",
    "carte.png",
    "carte.png: Une légende @",
    "absente.png",
    "cartes.png: Une légende @",
    "absente.png: Une légende @",
    "&amp; <br> <em>@</em>",
    "  \u{a0}@ décalé",
    "1. @",
    "@ ......... 12",
];

const NOMS: &[&str] = &[
    "chapitre1.txt",
    "chapitre2.txt",
    "chapitre3.txt",
    "partie1.txt",
    "partie2.txt",
    "partie1/chapitre1.txt",
    "partie1/chapitre2.txt",
    "partie2/chapitre1.txt",
    "preface.txt",
    "introduction.txt",
    "épilogue.txt",
    "chaptire 4.txt",
    "notes.txt",
    "notes chapitre 1.txt",
    "notes partie 1.txt",
    "partie1/notes.txt",
    "table des matières.txt",
];

fn fabriquer(hasard: &mut Hasard) -> Vec<(&'static str, String)> {
    let mut noms: Vec<&str> = Vec::new();
    for _ in 0..1 + hasard.jusqu_a(4) {
        let nom = hasard.choisir(NOMS);
        if !noms.contains(&nom) {
            noms.push(nom);
        }
    }
    let mut mot = 0;
    let mut fichiers = Vec::new();
    for nom in noms {
        let mut texte = String::new();
        let modele = nom.contains("notes") && hasard.jusqu_a(4) > 0;
        for rang in 0..2 + hasard.jusqu_a(12) {
            let ligne = if modele {
                // Des notes qui se suivent, parfois sous un titre.
                let titre =
                    hasard.choisir(&["Chapitre % : @", "Chapitre %", "Notes sur @", "Suite @"]);
                if hasard.jusqu_a(5) == 0 {
                    titre
                } else {
                    "[!] La note @."
                }
            } else {
                hasard.choisir(LIGNES)
            };
            let mut ligne = ligne.replace('!', &(rang + 1).to_string());
            while ligne.contains('%') {
                let nombre = (1 + hasard.jusqu_a(4)).to_string();
                ligne = ligne.replacen('%', &nombre, 1);
            }
            mot += 1;
            texte += &ligne.replace('@', &format!("zq{mot}zq"));
            texte.push('\n');
        }
        fichiers.push((nom, texte));
    }
    fichiers.push(("carte.png", String::new()));
    fichiers
}

/// Répond au hasard aux doutes qui acceptent une réponse.
fn repondre(hasard: &mut Hasard, signalements: &[Signalement]) -> Vec<Signalement> {
    let mut reponses = Vec::new();
    for doute in signalements {
        let possibles = doute.reponses.iter().filter(|r| !r.a_venir);
        let possibles: Vec<_> = possibles.collect();
        if possibles.is_empty() || hasard.jusqu_a(2) == 0 {
            continue;
        }
        let choisie = possibles[hasard.jusqu_a(possibles.len())];
        let mut doute = doute.clone();
        doute.reponse = Some(Choix {
            code: choisie.code.clone(),
            texte: choisie.avec_texte.then(|| "chapitre 9".to_string()),
        });
        reponses.push(doute);
    }
    reponses
}

fn verifier(lu: &commun::Lu, fichiers: &[(&str, &str)], reponses: &[Signalement]) -> bool {
    let bloque = lu
        .signalements
        .iter()
        .any(|s| s.gravite == Gravite::Bloquant);
    let montrer = || format!("{fichiers:#?}\n{reponses:#?}\n{:#?}", lu.codes());
    for code in ["text-put-back", "text-lost"] {
        // Une remise serait un défaut de `reader`, même si l'utilisateur ne perd rien.
        assert!(
            lu.signalements.iter().all(|s| s.code != code),
            "{}",
            montrer()
        );
    }
    if bloque {
        return false;
    }
    // Une réponse peut retirer du texte : c'est ce que l'utilisateur a demandé.
    let retire = |s: &Signalement| {
        let choix = s.reponse.as_ref().map_or("", |choix| choix.code.as_str());
        matches!(
            choix,
            "leave-out" | "use-this" | "use-other" | "remove-line" | "title-from-contents"
        )
    };
    if reponses.iter().any(retire) {
        return true;
    }
    let livre = lu.livre.vers_json().unwrap();
    for (nom, texte) in fichiers {
        // La table des matières n'entre pas dans le livre.
        if nom.contains("table") {
            continue;
        }
        for mot in texte
            .split_whitespace()
            .filter_map(|m| m.split("zq").nth(1))
        {
            assert!(
                livre.contains(&format!("zq{mot}zq")),
                "zq{mot}zq dans {}",
                montrer()
            );
        }
    }
    true
}

#[test]
fn sig_12_des_livres_au_hasard_ne_perdent_rien() {
    let mut hasard = Hasard(2026);
    let conventions = [
        options("librifix", ""),
        options(
            "librifix",
            "[text]\nhtml = true\n[structure]\nparagraph = \"blank-line\"",
        ),
        options("librifix", "[notes]\nplacement = \"end\""),
    ];
    let nombre = std::env::var("LIBRIFIX_LIVRES").map_or(80, |n| n.parse().unwrap());
    let mut entiers = 0;
    for tour in 0..nombre {
        let fichiers = fabriquer(&mut hasard);
        let fichiers: Vec<(&str, &str)> = fichiers.iter().map(|(n, t)| (*n, t.as_str())).collect();
        let options = &conventions[tour % conventions.len()];
        let lu = lire_avec(options, &fichiers);
        entiers += usize::from(verifier(&lu, &fichiers, &[]));
        let reponses = repondre(&mut hasard, &lu.signalements);
        let lu = lire_avec_reponses(options, &fichiers, &reponses);
        entiers += usize::from(verifier(&lu, &fichiers, &reponses));
    }
    // Un livre bloqué n'apprend rien : il en faut assez d'autres.
    println!("{entiers} livres entiers sur {}", 2 * nombre);
    assert!(
        entiers > nombre / 4,
        "{entiers} livres entiers sur {}",
        2 * nombre
    );
}
