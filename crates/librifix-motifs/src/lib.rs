//! Les motifs des conventions : `[{n}]` veut dire « un nombre entre crochets ».
//!
//! Un motif s'écrit comme un exemple, avec des cases à remplir. Ce crate le transforme en
//! recherche dans un texte. Il ne sait pas à quoi sert le motif : note, titre ou fichier.

// Une erreur remonte par `Result`, elle n'arrête jamais le programme (QUA-2).
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
// Seule l'interface parle à l'utilisateur.
#![deny(clippy::print_stdout, clippy::print_stderr)]

pub mod fautes;
pub mod noms;

use std::error::Error;
use std::fmt;
use std::ops::Range;
use std::sync::OnceLock;

use librifix_outils::espaces::ESPACES;
use regex::Regex;

/// Une case à remplir (MOT-1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Case {
    /// `{n}`, un nombre.
    Nombre,
    /// `{roman}`, un nombre romain.
    Romain,
    /// `{superscript}`, un nombre en petits chiffres, comme ².
    Exposant,
    /// `{text}`, du texte.
    Texte,
    /// `{caption}`, une légende.
    Legende,
    /// `{file}`, le nom d'un fichier.
    Fichier,
}

impl Case {
    fn depuis_nom(nom: &str) -> Option<Self> {
        Some(match nom {
            "n" => Self::Nombre,
            "roman" => Self::Romain,
            "superscript" => Self::Exposant,
            "text" => Self::Texte,
            "caption" => Self::Legende,
            "file" => Self::Fichier,
            _ => return None,
        })
    }

    /// Rend l'expression régulière qui reconnaît cette case. `.+?` prend le moins possible.
    fn expression(self) -> &'static str {
        match self {
            Self::Nombre => "([0-9]+)",
            Self::Romain => "([IVXLCDMivxlcdm]+)",
            Self::Exposant => "([⁰¹²³⁴⁵⁶⁷⁸⁹]+)",
            Self::Texte | Self::Legende | Self::Fichier => "(.+?)",
        }
    }
}

/// Ce qui rend un motif inutilisable.
#[derive(Debug, Clone, PartialEq)]
pub enum ErreurMotif {
    /// Le motif est vide.
    Vide,
    /// Un mot inconnu entre accolades, sans doute une faute de frappe (MOT-4).
    CaseInconnue(String),
    /// La même case revient deux fois.
    CaseRepetee(String),
    /// Le motif est démesuré.
    TropLong,
}

impl fmt::Display for ErreurMotif {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Vide => write!(f, "motif vide"),
            Self::CaseInconnue(nom) => write!(f, "case inconnue : {{{nom}}}"),
            Self::CaseRepetee(nom) => write!(f, "case répétée : {{{nom}}}"),
            Self::TropLong => write!(f, "motif trop long"),
        }
    }
}

impl Error for ErreurMotif {}

/// La taille maximale d'un motif, une fois transformé. Aucun vrai motif n'en approche.
const TAILLE_MAX: usize = 10_000;

/// Un morceau de motif.
#[derive(Debug, Clone, PartialEq)]
enum Morceau {
    /// Des caractères pris au pied de la lettre (MOT-2).
    Lettres(String),
    Case(Case),
}

/// Un motif, prêt à chercher.
#[derive(Debug, Clone)]
pub struct Motif {
    morceaux: Vec<Morceau>,
    cases: Vec<Case>,
    expression: String,
    /// Cherche au début d'un texte. Préparée à la première recherche : une convention a un
    /// millier de noms de fichiers, et presque aucun ne sert.
    debut: OnceLock<Option<Regex>>,
    /// Cherche une ligne entière, préparée de la même façon.
    ligne: OnceLock<Option<Regex>>,
}

/// Ce qu'un motif a trouvé.
#[derive(Debug, Clone, PartialEq)]
pub struct Trouve {
    /// Le nombre d'octets reconnus.
    pub longueur: usize,
    /// L'endroit de chaque case dans le texte, en octets.
    pub cases: Vec<(Case, Range<usize>)>,
}

impl Trouve {
    /// Rend l'endroit d'une case.
    pub fn place(&self, voulue: Case) -> Option<Range<usize>> {
        self.cases
            .iter()
            .find(|(case, _)| *case == voulue)
            .map(|(_, place)| place.clone())
    }

    /// Rend le nombre trouvé, écrit en chiffres ordinaires : `{n}`, `{superscript}` ou
    /// `{roman}`. Un nombre romain mal formé, comme « IIII », ne donne rien.
    pub fn nombre(&self, texte: &str) -> Option<String> {
        self.cases.iter().find_map(|(case, place)| {
            let ecrit = &texte[place.clone()];
            match case {
                Case::Nombre => Some(sans_zeros(ecrit)),
                Case::Exposant => Some(sans_zeros(&petits_en_chiffres(ecrit))),
                Case::Romain => romain(ecrit).map(|n| n.to_string()),
                Case::Texte | Case::Legende | Case::Fichier => None,
            }
        })
    }
}

impl Motif {
    /// Lit un motif.
    ///
    /// Un espace du motif accepte un ou plusieurs blancs, insécables compris : on ne les
    /// distingue pas à l'œil.
    ///
    /// ```
    /// use librifix_motifs::Motif;
    ///
    /// let motif = Motif::lire("[{n}] {text}")?;
    /// let trouve = motif.ligne("[12] Une note.").unwrap();
    /// assert_eq!(trouve.nombre("[12] Une note."), Some("12".to_string()));
    /// # Ok::<(), librifix_motifs::ErreurMotif>(())
    /// ```
    pub fn lire(motif: &str) -> Result<Self, ErreurMotif> {
        Self::depuis_morceaux(couper(motif)?)
    }

    fn depuis_morceaux(morceaux: Vec<Morceau>) -> Result<Self, ErreurMotif> {
        if morceaux.is_empty() {
            return Err(ErreurMotif::Vide);
        }
        let mut cases = Vec::new();
        let mut expression = String::new();
        for morceau in &morceaux {
            match morceau {
                Morceau::Case(case) => {
                    cases.push(*case);
                    expression.push_str(case.expression());
                }
                Morceau::Lettres(lettres) => {
                    let mots: Vec<String> = lettres.split(' ').map(regex::escape).collect();
                    expression.push_str(&mots.join(ESPACES));
                }
            }
        }
        // Les lettres sont protégées et les cases sont fixes : seule la taille peut encore
        // faire refuser l'expression. La vérifier ici évite un motif qui ne trouve rien.
        if expression.len() > TAILLE_MAX {
            return Err(ErreurMotif::TropLong);
        }
        Ok(Self {
            morceaux,
            cases,
            expression,
            debut: OnceLock::new(),
            ligne: OnceLock::new(),
        })
    }

    /// Dit si le motif reconnaît le début d'un texte.
    pub fn au_debut(&self, texte: &str) -> Option<Trouve> {
        let preparer = || Regex::new(&format!("^(?:{})", self.expression)).ok();
        self.chercher(self.debut.get_or_init(preparer).as_ref()?, texte)
    }

    /// Dit si le motif reconnaît une ligne entière (MOT-5).
    pub fn ligne(&self, ligne: &str) -> Option<Trouve> {
        let preparer = || Regex::new(&format!("^(?:{})$", self.expression)).ok();
        self.chercher(self.ligne.get_or_init(preparer).as_ref()?, ligne)
    }

    fn chercher(&self, expression: &Regex, texte: &str) -> Option<Trouve> {
        let trouve = expression.captures(texte)?;
        // La place 0 est le tout, les suivantes sont les cases, dans l'ordre du motif.
        let places = trouve.iter().skip(1).flatten().map(|t| t.range());
        Some(Trouve {
            longueur: trouve.get(0)?.end(),
            cases: self.cases.iter().copied().zip(places).collect(),
        })
    }

    /// Rend les cases du motif.
    pub fn cases(&self) -> &[Case] {
        &self.cases
    }

    /// Rend ce qui entoure le texte, si le motif est de la forme `**{text}**`.
    pub fn encadrement(&self) -> Option<(&str, &str)> {
        match self.morceaux.as_slice() {
            [
                Morceau::Lettres(avant),
                Morceau::Case(Case::Texte),
                Morceau::Lettres(apres),
            ] => Some((avant, apres)),
            _ => None,
        }
    }
}

/// Coupe un motif en lettres et en cases.
fn couper(motif: &str) -> Result<Vec<Morceau>, ErreurMotif> {
    let mut morceaux = Vec::new();
    let mut lettres = String::new();
    let mut vues = Vec::new();
    let mut reste = motif;
    while let Some(premier) = reste.chars().next() {
        if let Some(suite) = reste.strip_prefix('\\')
            && let Some(protege @ ('{' | '\\')) = suite.chars().next()
        {
            // `\{nun}` veut dire « {nun} » tel quel (MOT-4).
            lettres.push(protege);
            reste = &suite[protege.len_utf8()..];
            continue;
        }
        // `{{n}}` : la première accolade n'est pas suivie d'un mot, elle compte telle quelle
        // (MOT-3).
        if let Some(nom) = mot_entre_accolades(reste) {
            let case =
                Case::depuis_nom(nom).ok_or_else(|| ErreurMotif::CaseInconnue(nom.to_string()))?;
            if vues.contains(&case) {
                return Err(ErreurMotif::CaseRepetee(nom.to_string()));
            }
            vues.push(case);
            if !lettres.is_empty() {
                morceaux.push(Morceau::Lettres(std::mem::take(&mut lettres)));
            }
            morceaux.push(Morceau::Case(case));
            reste = &reste[nom.len() + 2..];
            continue;
        }
        lettres.push(premier);
        reste = &reste[premier.len_utf8()..];
    }
    if !lettres.is_empty() {
        morceaux.push(Morceau::Lettres(lettres));
    }
    Ok(morceaux)
}

/// Rend `nun` si le texte commence par `{nun}`.
fn mot_entre_accolades(texte: &str) -> Option<&str> {
    let (mot, _) = texte.strip_prefix('{')?.split_once('}')?;
    let est_mot = !mot.is_empty() && mot.chars().all(char::is_alphanumeric);
    est_mot.then_some(mot)
}

fn sans_zeros(nombre: &str) -> String {
    let court = nombre.trim_start_matches('0');
    if court.is_empty() { "0" } else { court }.to_string()
}

fn petits_en_chiffres(petits: &str) -> String {
    let chiffre = |petit| "⁰¹²³⁴⁵⁶⁷⁸⁹".chars().position(|c| c == petit);
    petits
        .chars()
        .filter_map(chiffre)
        .map(|n| n.to_string())
        .collect()
}

/// Lit un nombre romain bien formé.
fn romain(ecrit: &str) -> Option<u32> {
    const VALEURS: [(u32, &str); 13] = [
        (1000, "M"),
        (900, "CM"),
        (500, "D"),
        (400, "CD"),
        (100, "C"),
        (90, "XC"),
        (50, "L"),
        (40, "XL"),
        (10, "X"),
        (9, "IX"),
        (5, "V"),
        (4, "IV"),
        (1, "I"),
    ];
    let majuscules = ecrit.to_uppercase();
    let mut reste = majuscules.as_str();
    let mut total = 0;
    for (valeur, signe) in VALEURS {
        while let Some(suite) = reste.strip_prefix(signe) {
            total += valeur;
            reste = suite;
        }
    }
    // Réécrire le nombre et comparer refuse « IIII » ou « VX » sans règle de plus.
    let mut n = total;
    let mut juste = String::new();
    for (valeur, signe) in VALEURS {
        while n >= valeur {
            juste.push_str(signe);
            n -= valeur;
        }
    }
    (juste == majuscules).then_some(total)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn nombre(motif: &str, texte: &str) -> Option<String> {
        Motif::lire(motif).unwrap().ligne(texte)?.nombre(texte)
    }

    #[test]
    fn mot_1_chaque_case_reconnait_ce_qu_elle_annonce() {
        assert_eq!(nombre("[{n}]", "[150]").as_deref(), Some("150"));
        assert_eq!(nombre("{n})", "007)").as_deref(), Some("7"));
        assert_eq!(nombre("{superscript}", "¹²").as_deref(), Some("12"));
        assert_eq!(
            nombre("CHAPITRE {roman}", "CHAPITRE XIV").as_deref(),
            Some("14")
        );
        assert_eq!(nombre("{roman}", "IIII"), None);
        assert_eq!(nombre("[{n}]", "[12a]"), None);
        assert_eq!(nombre("[{n}]", "[]"), None);

        let texte = "photo.png: Une : légende";
        let trouve = Motif::lire("{file}: {caption}")
            .unwrap()
            .ligne(texte)
            .unwrap();
        assert_eq!(&texte[trouve.place(Case::Fichier).unwrap()], "photo.png");
        assert_eq!(
            &texte[trouve.place(Case::Legende).unwrap()],
            "Une : légende"
        );
    }

    #[test]
    fn mot_2_les_signes_sont_pris_au_pied_de_la_lettre() {
        assert_eq!(nombre("({n}).*", "(3).*").as_deref(), Some("3"));
        assert_eq!(nombre("({n}).*", "(3)abc"), None);
    }

    #[test]
    fn mot_3_des_accolades_doublees_sont_un_nombre_entre_accolades() {
        assert_eq!(nombre("{{n}}", "{74}").as_deref(), Some("74"));
        assert_eq!(nombre("{{n}} {text}", "{74} Texte").as_deref(), Some("74"));
        assert_eq!(nombre("{{n}}", "74"), None);
    }

    #[test]
    fn mot_4_un_mot_inconnu_est_une_erreur_sauf_protege() {
        let erreur = Motif::lire("[{nun}]").unwrap_err();
        assert_eq!(erreur, ErreurMotif::CaseInconnue("nun".to_string()));
        assert!(Motif::lire(r"\{nun}").unwrap().ligne("{nun}").is_some());
        assert!(Motif::lire(r"a\\b\c").unwrap().ligne(r"a\b\c").is_some());
        assert_eq!(Motif::lire("").unwrap_err(), ErreurMotif::Vide);
        let demesure = "a".repeat(TAILLE_MAX + 1);
        assert_eq!(Motif::lire(&demesure).unwrap_err(), ErreurMotif::TropLong);
        assert!(
            Motif::lire(&"(".repeat(TAILLE_MAX / 2))
                .unwrap()
                .ligne("a")
                .is_none()
        );
        let erreur = Motif::lire("{n}-{n}").unwrap_err();
        assert_eq!(erreur, ErreurMotif::CaseRepetee("n".to_string()));
    }

    #[test]
    fn mot_5_un_motif_ne_depasse_pas_une_ligne() {
        assert!(
            Motif::lire("*{text}*")
                .unwrap()
                .au_debut("*a\nb*")
                .is_none()
        );
    }

    #[test]
    fn un_espace_accepte_plusieurs_blancs() {
        let motif = Motif::lire("[{n}] {text}").unwrap();
        for texte in ["[1] a", "[1]  a", "[1]\ta", "[1]\u{a0}a"] {
            assert!(motif.ligne(texte).is_some(), "{texte:?}");
        }
        assert!(motif.ligne("[1]a").is_none());
    }

    #[test]
    fn un_motif_de_style_donne_ses_deux_signes() {
        let motif = Motif::lire("**{text}**").unwrap();
        assert_eq!(motif.encadrement(), Some(("**", "**")));
        assert_eq!(Motif::lire("{text}*").unwrap().encadrement(), None);
        assert_eq!(Motif::lire("[{n}]").unwrap().encadrement(), None);
    }
}
