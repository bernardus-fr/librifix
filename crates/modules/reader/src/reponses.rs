//! Ce que l'utilisateur a déjà répondu, retrouvé là où la réponse s'applique (SIG-10).
//!
//! Une réponse change la lecture, jamais les sources. Ce fichier ne lit rien : il dit
//! seulement quelle réponse concerne quel fichier, quel dossier ou quelle ligne.

use std::collections::BTreeSet;

use librifix_contrat::signalement::Signalement;
use librifix_outils::chemins::dossier;

/// Les réponses de l'utilisateur, chacune avec son doute.
#[derive(Default)]
pub struct Reponses(Vec<Signalement>);

impl Reponses {
    pub fn new(reponses: &[Signalement]) -> Self {
        Self(reponses.to_vec())
    }

    /// Rend la réponse donnée à ce doute.
    pub fn a(&self, doute: &Signalement) -> Option<&str> {
        self.pour(
            &doute.code,
            doute.origine.fichier.as_deref()?,
            doute.origine.ligne,
        )
    }

    /// Rend la réponse donnée à un doute, situé par son fichier et sa ligne.
    pub fn pour(&self, code: &str, fichier: &str, ligne: Option<u32>) -> Option<&str> {
        let mut reponses = self.sur(code);
        let ici = |r: &&Signalement| {
            r.origine.fichier.as_deref() == Some(fichier) && r.origine.ligne == ligne
        };
        choix(reponses.find(ici)?)
    }

    /// Rend les lignes d'un fichier qui ont reçu cette réponse.
    pub fn lignes(&self, code: &str, fichier: &str, reponse: &str) -> BTreeSet<u32> {
        let ici = self
            .sur(code)
            .filter(|r| r.origine.fichier.as_deref() == Some(fichier))
            .filter(|r| choix(r) == Some(reponse));
        ici.filter_map(|r| r.origine.ligne).collect()
    }

    /// Dit si l'utilisateur a répondu à ce doute, quelle que soit sa réponse. Deux doutes de la
    /// même ligne se distinguent à leurs valeurs.
    pub fn connait(&self, doute: &Signalement) -> bool {
        self.sur(&doute.code).any(|r| r.est_le_meme(doute))
    }

    /// Rend les lignes d'un fichier qui ont reçu cette réponse, avec le texte en cause.
    pub fn valeurs(&self, code: &str, fichier: &str, reponse: &str) -> Vec<(u32, &str)> {
        let ici = self
            .sur(code)
            .filter(|r| r.origine.fichier.as_deref() == Some(fichier))
            .filter(|r| choix(r) == Some(reponse));
        ici.filter_map(|r| Some((r.origine.ligne?, r.valeurs.get("text")?.as_str()?)))
            .collect()
    }

    /// Rend les lignes d'images absentes que l'utilisateur retire de ce fichier.
    pub fn images_retirees(&self, fichier: &str) -> BTreeSet<u32> {
        let codes = ["missing-image", "misspelled-image"].into_iter();
        codes
            .flat_map(|code| self.lignes(code, fichier, "remove-line"))
            .collect()
    }

    /// Rend le nom que l'utilisateur donne à un fichier que rien ne permet de reconnaître.
    pub fn nom_donne(&self, chemin: &str) -> Option<&str> {
        let mut reponses = self.sur("unknown-text").chain(self.sur("misspelled-text"));
        let ici = |r: &&Signalement| r.origine.fichier.as_deref() == Some(chemin);
        let doute = reponses.find(ici)?;
        let reponse = doute.reponse.as_ref()?;
        if reponse.code == "use-suggestion" {
            return doute.valeurs.get("suggestion")?.as_str();
        }
        reponse.texte.as_deref()
    }

    /// Dit si l'utilisateur a fait d'un dossier une division du livre.
    pub fn est_une_division(&self, chemin: &str) -> bool {
        let seul = self.pour("maybe-division-folder", chemin, None) == Some("is-division");
        let mut deux = self.sur("duplicate-part-in-folders");
        seul || deux.any(|r| {
            let fichiers = [r.origine.fichier.as_deref(), autre(r)];
            let mut dossiers = fichiers.into_iter().flatten().filter_map(dossier);
            choix(r) == Some("are-divisions") && dossiers.any(|d| d == chemin)
        })
    }

    /// Rend les fichiers à laisser hors du livre.
    pub fn fichiers_ecartes(&self) -> BTreeSet<String> {
        let ecarte = |r: &Signalement| {
            let ici = r.origine.fichier.as_deref();
            let concerne = match (r.code.as_str(), choix(r)?) {
                // Un doublon dans un fichier coupé ne concerne qu'un de ses chapitres : il est
                // écarté plus tard.
                ("duplicate-contents" | "duplicate-notes", "use-this") => autre(r),
                ("duplicate-contents" | "duplicate-notes", "use-other") => ici,
                (_, "leave-out") => ici,
                _ => None,
            };
            concerne.map(str::to_string)
        };
        self.0.iter().filter_map(ecarte).collect()
    }

    fn sur(&self, code: &str) -> impl Iterator<Item = &Signalement> {
        self.0.iter().filter(move |r| r.code == code)
    }
}

fn choix(reponse: &Signalement) -> Option<&str> {
    Some(reponse.reponse.as_ref()?.code.as_str())
}

/// Rend l'autre fichier en cause dans un doublon.
fn autre(reponse: &Signalement) -> Option<&str> {
    reponse.valeurs.get("other")?.as_str()
}
