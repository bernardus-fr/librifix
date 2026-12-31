//! Le manuel, écrit dans `docs/guide/` et intégré au programme (CMD-18).
//!
//! Un seul texte sert deux fois : lu sur GitHub, et affiché par `librifix help start`. Les
//! tests lancent les commandes qu'il montre (`tests/guide.rs`).

/// Une page du manuel, dans chaque langue.
pub struct Page {
    /// Son nom dans la commande.
    pub nom: &'static str,
    /// Son texte, par langue.
    pub textes: [(&'static str, &'static str); 2],
}

/// Inclut une page dans les deux langues.
macro_rules! page {
    ($nom:literal) => {
        Page {
            nom: $nom,
            textes: [
                (
                    "en",
                    include_str!(concat!("../../../docs/guide/en/", $nom, ".md")),
                ),
                (
                    "fr",
                    include_str!(concat!("../../../docs/guide/fr/", $nom, ".md")),
                ),
            ],
        }
    };
}

/// Les pages, dans l'ordre où les lire.
pub const PAGES: [Page; 13] = [
    page!("start"),
    page!("prepare"),
    page!("doubts"),
    page!("files"),
    page!("text"),
    page!("notes"),
    page!("contents"),
    page!("epub"),
    page!("images"),
    page!("conventions"),
    page!("commands"),
    page!("problems"),
    page!("how"),
];

impl Page {
    /// Trouve une page à son nom.
    pub fn trouver(nom: &str) -> Option<&'static Self> {
        PAGES.iter().find(|page| page.nom == nom)
    }

    /// Rend son texte dans cette langue, ou en anglais.
    pub fn texte(&self, langue: &str) -> &'static str {
        let voulu = self.textes.iter().find(|(nom, _)| *nom == langue);
        voulu.unwrap_or(&self.textes[0]).1
    }

    /// Rend son titre, écrit sur la première ligne.
    pub fn titre(&self, langue: &str) -> &'static str {
        let premiere = self.texte(langue).lines().next().unwrap_or_default();
        premiere.trim_start_matches('#').trim()
    }
}

/// Prépare une page pour le terminal : les signes de mise en forme disparaissent, et les
/// exemples sont décalés.
pub fn pour_le_terminal(texte: &str) -> String {
    let mut lignes: Vec<String> = Vec::new();
    let mut exemple = false;
    for ligne in texte.lines() {
        if ligne.starts_with("```") {
            // Un livre montré en plusieurs fichiers : le nom de chacun est utile.
            if let Some((_, fichier)) = ligne.split_once(' ') {
                lignes.push(format!("    ({fichier})"));
            }
            exemple = !exemple;
        } else if exemple {
            lignes.push(format!("    {ligne}").trim_end().to_string());
        } else if ligne.starts_with("<!--") {
            // Une indication pour les tests.
        } else if let Some(titre) = ligne.strip_prefix("# ") {
            lignes.push(titre.to_uppercase());
        } else if ligne.starts_with("##") {
            let titre = sans_signes(ligne.trim_start_matches('#').trim());
            lignes.push(titre.clone());
            lignes.push("-".repeat(titre.chars().count()));
        } else {
            lignes.push(sans_signes(ligne));
        }
    }
    // Une indication retirée peut laisser deux lignes vides.
    lignes.dedup_by(|a, b| a.is_empty() && b.is_empty());
    lignes.join("\n")
}

/// Retire `**`, les accents graves et les liens d'une ligne. Ce qui est entre accents graves
/// est gardé tel quel : `**mot**` y est un exemple.
fn sans_signes(ligne: &str) -> String {
    let morceaux = ligne.split('`').enumerate();
    let morceaux = morceaux.map(|(i, morceau)| {
        if i % 2 == 1 {
            morceau.to_string()
        } else {
            sans_liens(&morceau.replace("**", ""))
        }
    });
    morceaux.collect()
}

/// Remplace `[Préparer son livre](prepare.md)` par « Préparer son livre (librifix help
/// prepare) ». Un lien vers un site garde son adresse.
fn sans_liens(texte: &str) -> String {
    let mut rendu = String::new();
    let mut reste = texte;
    while let Some((avant, suite)) = reste.split_once('[') {
        let lien = suite
            .split_once("](")
            .and_then(|(nom, suite)| Some((nom, suite.split_once(')')?)));
        let Some((nom, (cible, apres))) = lien else {
            break;
        };
        let cible = match cible.strip_suffix(".md") {
            Some(page) => format!("librifix help {page}"),
            None => cible.to_string(),
        };
        rendu.push_str(&format!("{avant}{nom} ({cible})"));
        reste = apres;
    }
    rendu.push_str(reste);
    rendu
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cmd_18_une_page_est_lisible_dans_le_terminal() {
        let texte = "# Un titre\n\n<!-- use: start -->\n\n## Les `notes`\n\nUn **mot** et `**gras**`, \
                     voir [la suite](prepare.md) ou [le site](https://a.b).\n\n\
                     ```text livre/a.txt\n# Pas un titre\n\n  `x`\n```\n\n```console\n$ a\n```\nFin [sic].";
        let attendu = "UN TITRE\n\nLes notes\n---------\n\nUn mot et **gras**, \
                       voir la suite (librifix help prepare) ou le site (https://a.b).\n\n    \
                       (livre/a.txt)\n    # Pas un titre\n\n      `x`\n\n    $ a\nFin [sic].";
        assert_eq!(pour_le_terminal(texte), attendu);
    }

    #[test]
    fn cmd_18_chaque_page_a_un_titre_dans_chaque_langue() {
        for page in &PAGES {
            for langue in ["fr", "en"] {
                assert!(
                    page.texte(langue).starts_with("# "),
                    "{} {langue}",
                    page.nom
                );
                assert!(!page.titre(langue).is_empty());
            }
            assert_eq!(page.texte("xx"), page.texte("en"));
        }
        assert!(Page::trouver("start").is_some() && Page::trouver("rien").is_none());
    }
}
