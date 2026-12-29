//! Les noms de fichiers, comparés sans tenir compte de ce qui varie d'une personne à
//! l'autre : majuscules, accents, espaces, tirets, points, `_`, apostrophes et zéros (FIC-1).

use std::ops::Range;

use unicode_normalization::UnicodeNormalization;
use unicode_normalization::char::is_combining_mark;

use crate::{Case, ErreurMotif, Morceau, Motif, Trouve, couper};

/// Un nom simplifié, qui sait retrouver le texte d'origine.
#[derive(Debug, Clone, PartialEq)]
pub struct Nom {
    origine: String,
    simple: String,
    /// Pour chaque octet de `simple`, l'endroit du caractère d'origine.
    places: Vec<Range<usize>>,
}

impl Nom {
    /// Simplifie un nom, donné sans son extension.
    ///
    /// ```
    /// use librifix_motifs::noms::Nom;
    ///
    /// assert_eq!(Nom::new("Chapitre_01").simple(), "chapitre1");
    /// assert_eq!(Nom::new("Avant-Propos").simple(), "avantpropos");
    /// ```
    pub fn new(nom: &str) -> Self {
        let mut simple = String::new();
        let mut places: Vec<Range<usize>> = Vec::new();
        for (debut, c) in nom.char_indices() {
            let place = debut..debut + c.len_utf8();
            for c in simplifier(c) {
                simple.push(c);
                places.resize(simple.len(), place.clone());
            }
        }
        let mut nom = Self {
            origine: nom.to_string(),
            simple,
            places,
        };
        nom.retirer_zeros();
        nom
    }

    /// Rend le nom simplifié.
    pub fn simple(&self) -> &str {
        &self.simple
    }

    /// Rend le texte d'origine d'un morceau du nom simplifié.
    pub fn d_origine(&self, morceau: Range<usize>) -> &str {
        let places = self.places.get(morceau).unwrap_or_default();
        match (places.first(), places.last()) {
            (Some(premiere), Some(derniere)) => &self.origine[premiere.start..derniere.end],
            _ => "",
        }
    }

    /// Dit si un mot du texte d'origine commence ou finit à cet endroit du nom simplifié.
    fn est_une_limite(&self, place: usize) -> bool {
        let (Some(avant), Some(apres)) = (
            place
                .checked_sub(1)
                .and_then(|avant| self.places.get(avant)),
            self.places.get(place),
        ) else {
            // Le début et la fin du nom.
            return true;
        };
        // Un signe ignoré, comme une espace, laisse un vide entre les deux caractères.
        avant.end < apres.start
    }

    /// `chapitre01` et `chapitre1` sont le même nom, mais pas `chapitre10`.
    fn retirer_zeros(&mut self) {
        let octets = self.simple.as_bytes();
        let garder: Vec<bool> = (0..octets.len())
            .map(|i| {
                let dans_un_nombre = octets[..i]
                    .iter()
                    .rev()
                    .take_while(|o| o.is_ascii_digit())
                    .any(|o| *o != b'0');
                let suivi = octets.get(i + 1).is_some_and(u8::is_ascii_digit);
                octets[i] != b'0' || dans_un_nombre || !suivi
            })
            .collect();
        let mut garde = garder.iter();
        self.places.retain(|_| *garde.next().unwrap_or(&true));
        let mut i = 0;
        self.simple.retain(|c| {
            let garde = garder[i];
            i += c.len_utf8();
            garde
        });
    }
}

/// Écrit chaque lettre accentuée en un seul caractère. Un Mac en utilise deux dans les noms de
/// fichiers : sans cela, « été.jpg » cité dans un texte ne serait pas retrouvé.
pub fn composer(nom: &str) -> String {
    nom.nfc().collect()
}

/// Rend ce qui reste d'un caractère : une lettre minuscule sans accent, deux, ou rien.
fn simplifier(c: char) -> impl Iterator<Item = char> {
    let lettres = match c {
        'œ' | 'Œ' => "oe".to_string(),
        'æ' | 'Æ' => "ae".to_string(),
        'ł' | 'Ł' => "l".to_string(),
        'ø' | 'Ø' => "o".to_string(),
        'đ' | 'Đ' | 'ð' | 'Ð' => "d".to_string(),
        'ß' | 'ẞ' => "ss".to_string(),
        // Le i sans point du turc, et le sigma de fin de mot du grec.
        'ı' => "i".to_string(),
        'ς' => "σ".to_string(),
        c => c.to_lowercase().nfkd().collect(),
    };
    lettres
        .chars()
        .filter(|c| !is_combining_mark(*c) && !c.is_whitespace())
        .filter(|c| !matches!(c, '-' | '_' | '.' | '\'' | '’' | '‐' | '‑' | '–' | '—'))
        .collect::<Vec<char>>()
        .into_iter()
}

impl Motif {
    /// Lit un motif de nom de fichier, comme `chapitre {n}`.
    pub fn lire_nom(motif: &str) -> Result<Self, ErreurMotif> {
        let simplifies = couper(motif)?
            .into_iter()
            .map(|morceau| match morceau {
                Morceau::Lettres(lettres) => Morceau::Lettres(Nom::new(&lettres).simple),
                case => case,
            })
            .filter(|morceau| *morceau != Morceau::Lettres(String::new()))
            .collect();
        Self::depuis_morceaux(simplifies)
    }

    /// Dit si ce motif, lu avec [`Motif::lire_nom`], reconnaît un nom entier.
    pub fn nom(&self, nom: &Nom) -> Option<Trouve> {
        // Écarte presque tous les motifs sans préparer leur expression régulière.
        if let Some(Morceau::Lettres(debut)) = self.morceaux.first()
            && !nom.simple.starts_with(debut.as_str())
        {
            return None;
        }
        if let Some(Morceau::Lettres(fin)) = self.morceaux.last()
            && !nom.simple.ends_with(fin.as_str())
        {
            return None;
        }
        let trouve = self.ligne(&nom.simple)?;
        // « autrefois » n'est pas « autre » suivi de « fois », ni « parti » « part I » : un
        // texte libre et un nombre romain sont des mots à part.
        let separee = trouve.cases.iter().all(|(case, place)| match case {
            Case::Texte => nom.est_une_limite(place.start),
            Case::Romain => nom.est_une_limite(place.start) && nom.est_une_limite(place.end),
            Case::Nombre | Case::Exposant | Case::Legende | Case::Fichier => true,
        });
        separee.then_some(trouve)
    }

    /// Rend ce motif sous une forme unique : deux motifs de noms qui ont la même
    /// reconnaissent les mêmes fichiers.
    pub fn forme(&self) -> &str {
        &self.expression
    }
}

impl Nom {
    /// Rend le texte d'origine d'une case trouvée dans ce nom.
    pub fn case(&self, trouve: &Trouve, case: Case) -> Option<&str> {
        Some(self.d_origine(trouve.place(case)?))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fic_1_ces_ecritures_sont_le_meme_nom() {
        let simple = |nom| Nom::new(nom).simple().to_string();
        for nom in ["chapitre1", "Chapitre 01", "CHAPITRE_001", "cha-pi-tre 1"] {
            assert_eq!(simple(nom), "chapitre1", "{nom}");
        }
        assert_eq!(simple("Préface"), "preface");
        // Le « é » d'un Mac est écrit en deux caractères.
        assert_eq!(simple("Pre\u{301}face"), "preface");
        assert_eq!(simple("À propos de l’auteur"), "aproposdelauteur");
        assert_eq!(simple("Cœur"), "coeur");
        assert_eq!(simple("1. fejezet"), "1fejezet");
        assert_eq!(simple("FUSSNOTEN"), simple("Fußnoten"));
        assert_eq!(simple("ΠΡΌΛΟΓΟΣ"), simple("πρόλογος"));
        assert_eq!(simple("İÇİNDEKİLER"), simple("içindekiler"));
        assert_eq!(simple("chapitre 100"), "chapitre100");
        assert_eq!(simple("chapitre 0"), "chapitre0");
        assert_eq!(simple("a 0010 b 020"), "a10b20");
    }

    #[test]
    fn un_motif_reconnait_un_nom_et_rend_le_texte_d_origine() {
        let motif = Motif::lire_nom("Autre {text}").unwrap();
        let nom = Nom::new("autre - Table des Cartes 007");
        let trouve = motif.nom(&nom).unwrap();
        assert_eq!(nom.case(&trouve, Case::Texte), Some("Table des Cartes 007"));

        let motif = Motif::lire_nom("chapitre {n}").unwrap();
        let nom = Nom::new("Chapitre-07");
        let trouve = motif.nom(&nom).unwrap();
        assert_eq!(trouve.nombre(nom.simple()).as_deref(), Some("7"));
        assert!(motif.nom(&Nom::new("chapitre")).is_none());
        assert!(motif.nom(&Nom::new("mon chapitre 7")).is_none());

        let motif = Motif::lire_nom("autre {text}").unwrap();
        assert!(motif.nom(&Nom::new("autrefois")).is_none());
        assert!(motif.nom(&Nom::new("autre_fois")).is_some());

        let motif = Motif::lire_nom("part {roman}").unwrap();
        assert!(motif.nom(&Nom::new("PART II")).is_some());
        assert!(motif.nom(&Nom::new("Parti")).is_none());
        let motif = Motif::lire_nom("{roman} teil").unwrap();
        assert!(motif.nom(&Nom::new("II. Teil")).is_some());
        assert!(motif.nom(&Nom::new("Iteil")).is_none());
    }
}
