//! Les mots que ce module ajoute au livre, dans la langue du livre (EPB-21).

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};

use librifix_contrat::livre::{Genre, SortePartie};
use librifix_contrat::signalement::{Signalement, Sujet};

/// Réunit les fichiers de `words/`, un par langue.
macro_rules! langues {
    ($($code:literal),*) => {
        [$(($code, include_str!(concat!("../words/", $code, ".toml")))),*]
    };
}

const LANGUES: [(&str, &str); 26] = langues![
    "ca", "co", "cs", "da", "de", "el", "en", "eo", "es", "fi", "fr", "ga", "hr", "hu", "is", "it",
    "la", "nl", "no", "pl", "pt", "ro", "ru", "sv", "tr", "uk"
];

/// Les mots d'une langue.
pub struct Mots {
    langue: String,
    connus: BTreeMap<String, String>,
    anglais: BTreeMap<String, String>,
    /// Ceux qui ont été demandés, et manquaient.
    absents: RefCell<BTreeSet<String>>,
}

impl Mots {
    /// Prépare les mots d'une langue, comme `fr` ou `pt-BR`.
    ///
    /// Échoue si un fichier de mots est mal écrit, ce que les tests excluent.
    pub fn pour(langue: &str) -> Result<Self, toml::de::Error> {
        let courte = langue.split('-').next().unwrap_or_default().to_lowercase();
        let courte = match courte.as_str() {
            // Les deux façons d'écrire le norvégien.
            "nb" | "nn" => "no",
            courte => courte,
        };
        let lire = |voulue: &str| {
            let fichier = LANGUES.iter().find(|(connue, _)| *connue == voulue);
            fichier.map_or_else(|| Ok(BTreeMap::new()), |(_, mots)| toml::from_str(mots))
        };
        Ok(Self {
            langue: langue.to_string(),
            connus: lire(courte)?,
            anglais: lire("en")?,
            absents: RefCell::default(),
        })
    }

    /// Rend un mot, en anglais s'il manque dans cette langue.
    pub fn dire(&self, mot: &str) -> String {
        if let Some(connu) = self.connus.get(mot) {
            return connu.clone();
        }
        let anglais = self.anglais.get(mot).cloned().unwrap_or_default();
        self.absents.borrow_mut().insert(anglais.clone());
        anglais
    }

    /// Nomme une partie sans titre, comme « Dédicace » ou « Chapitre 5 » (EPB-24).
    pub fn nommer(&self, genre: &Genre) -> String {
        if let Some(nom) = &genre.nom {
            return nom.clone();
        }
        let sorte = match &genre.sorte {
            // Elle a toujours un nom. Sans lui, un mot vague vaut mieux que rien.
            SortePartie::Autre => "part",
            SortePartie::Inconnue(nom) => return nom.clone(),
            sorte => slug(sorte),
        };
        let nom = self.dire(sorte);
        match genre.numero {
            Some(numero) if nom.contains("{n}") => nom.replace("{n}", &numero.to_string()),
            Some(numero) => format!("{nom} {numero}"),
            // « {n}. fejezet » : le point va avec le numéro.
            None => {
                let nom = nom.replace("{n}.", "").replace("{n}", "");
                let mut lettres = nom.trim().chars();
                let premiere = lettres.next().into_iter().flat_map(char::to_uppercase);
                premiere.chain(lettres).collect()
            }
        }
    }

    /// Signale les mots qui manquaient, en une fois.
    pub fn absents(&self) -> Option<Signalement> {
        let absents = self.absents.borrow();
        let mots: Vec<&str> = absents.iter().map(String::as_str).collect();
        let signalement = Signalement::a_verifier("words-not-translated")
            .avec("language", self.langue.as_str())
            .avec("words", mots.join(", "))
            .sur_le_sujet(Sujet::Texte, &["reading-is-right"]);
        (!mots.is_empty()).then_some(signalement)
    }
}

/// Rend le nom d'une sorte de partie, pour les fichiers de l'epub et ceux de `words/`.
pub fn slug(sorte: &SortePartie) -> &'static str {
    match sorte {
        SortePartie::PageDeGarde => "title-page",
        SortePartie::DuMemeAuteur => "also-by",
        SortePartie::MentionsLegales => "copyright",
        SortePartie::Dedicace => "dedication",
        SortePartie::Epigraphe => "epigraph",
        SortePartie::Preface => "preface",
        SortePartie::AvantPropos => "foreword",
        SortePartie::Introduction => "introduction",
        SortePartie::Prologue => "prologue",
        SortePartie::Division => "part",
        SortePartie::Chapitre => "chapter",
        SortePartie::Epilogue => "epilogue",
        SortePartie::Conclusion => "conclusion",
        SortePartie::Postface => "afterword",
        SortePartie::Annexe => "appendix",
        SortePartie::Chronologie => "chronology",
        SortePartie::Glossaire => "glossary",
        SortePartie::Abreviations => "abbreviations",
        SortePartie::Bibliographie => "bibliography",
        SortePartie::Index => "index",
        SortePartie::Remerciements => "acknowledgments",
        SortePartie::AProposDeLAuteur => "about-author",
        SortePartie::AcheveDImprimer => "colophon",
        SortePartie::QuatriemeDeCouverture => "back-cover",
        SortePartie::Autre | SortePartie::Inconnue(_) => "other",
    }
}

#[cfg(test)]
mod tests {
    use librifix_contrat::livre::Partie;

    use super::*;

    #[test]
    fn epb_21_chaque_langue_a_les_mots_indispensables() {
        let anglais = Mots::pour("en").unwrap();
        for (langue, _) in LANGUES {
            let mots = Mots::pour(langue).unwrap();
            for mot in [
                "cover",
                "title-page",
                "table-of-contents",
                "notes",
                "part",
                "chapter",
            ] {
                assert!(mots.connus.contains_key(mot), "{langue} : {mot}");
            }
            for (mot, texte) in &mots.connus {
                assert!(anglais.connus.contains_key(mot), "{langue} : {mot}");
                assert!(!texte.trim().is_empty(), "{langue} : {mot}");
            }
        }
        assert_eq!(anglais.connus.len(), 27);
    }

    #[test]
    fn epb_24_une_partie_sans_titre_porte_le_nom_de_sa_sorte() {
        let nommer = |langue: &str, sorte: SortePartie, numero: Option<u32>| {
            let mut partie = Partie::new(sorte);
            partie.genre.numero = numero;
            Mots::pour(langue).unwrap().nommer(&partie.genre)
        };
        assert_eq!(nommer("fr", SortePartie::Dedicace, None), "Dédicace");
        assert_eq!(
            nommer("fr-CA", SortePartie::Chapitre, Some(5)),
            "Chapitre 5"
        );
        assert_eq!(nommer("de", SortePartie::Chapitre, None), "Kapitel");
        assert_eq!(nommer("hu", SortePartie::Chapitre, Some(2)), "2. fejezet");
        assert_eq!(nommer("hu", SortePartie::Chapitre, None), "Fejezet");
        assert_eq!(nommer("fr", SortePartie::Preface, Some(2)), "Préface 2");
    }

    #[test]
    fn epb_21_une_langue_inconnue_utilise_l_anglais_et_le_dit() {
        let mots = Mots::pour("ja").unwrap();
        assert!(mots.absents().is_none());
        assert_eq!(mots.dire("table-of-contents"), "Table of contents");
        let signalement = mots.absents().unwrap();
        assert_eq!(signalement.valeurs["words"], "Table of contents");
        assert_eq!(Mots::pour("nb").unwrap().dire("cover"), "Omslag");
    }
}
