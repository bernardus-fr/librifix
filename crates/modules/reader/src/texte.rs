//! Le texte à l'intérieur d'une ligne : appels de note, italique, gras.
//!
//! Un signe ouvert et jamais fermé reste du texte (TXT-5). Un appel n'est ici qu'un
//! candidat : `notes.rs` décide ensuite s'il mène à une note.

use std::cell::RefCell;

use crate::convention::{Convention, SorteStyle, Style};

/// Au-delà, des signes emboîtés restent du texte : aucun livre n'en a besoin, et un texte
/// piégé ne doit pas épuiser la mémoire (QUA-2).
const PROFONDEUR: usize = 20;

/// Un morceau de texte lu.
#[derive(Debug, Clone, PartialEq)]
pub enum Morceau {
    Texte(String),
    Style(SorteStyle, Vec<Morceau>),
    Retour,
    /// Ce qui ressemble à un appel de note.
    Appel(Appel),
}

/// Ce qui ressemble à un appel de note.
#[derive(Debug, Clone, PartialEq)]
pub struct Appel {
    /// Le numéro de la note.
    pub marque: String,
    /// Ce qui était écrit, pour le remettre si ce n'est pas un appel.
    pub ecrit: String,
    pub ligne: u32,
}

/// Relève les appels dans l'ordre du texte, styles compris.
pub fn relever<'t>(morceaux: &'t [Morceau], appels: &mut Vec<&'t Appel>) {
    for morceau in morceaux {
        match morceau {
            Morceau::Appel(appel) => appels.push(appel),
            Morceau::Style(_, dedans) => relever(dedans, appels),
            Morceau::Texte(_) | Morceau::Retour => {}
        }
    }
}

/// Rend le début d'un texte, pour les logs : ils ne contiennent jamais le livre lui-même.
pub fn extrait(texte: &str) -> String {
    const LONGUEUR: usize = 40;
    let mut court: String = texte.chars().take(LONGUEUR).collect();
    if court.len() < texte.len() {
        court.push('…');
    }
    court
}

/// Lit une ligne de texte.
pub fn analyser(texte: &str, convention: &Convention, ligne: u32) -> Vec<Morceau> {
    analyser_dans(texte, convention, ligne, 0)
}

fn analyser_dans(
    texte: &str,
    convention: &Convention,
    ligne: u32,
    profondeur: usize,
) -> Vec<Morceau> {
    let recherche = Recherche::new(texte, convention);
    let mut morceaux = Vec::new();
    let mut courant = String::new();
    let mut i = 0;
    'texte: while let Some(c) = texte[i..].chars().next() {
        let reste = &texte[i..];
        if let Some(longueur) = recherche.signe_annule(i) {
            // `\[3]` devient `[3]`, sans être un appel (MOT-7).
            let debut = i + convention.echappement.len();
            courant.push_str(&texte[debut..debut + longueur]);
            i = debut + longueur;
            continue;
        }
        if let Some((marque, longueur)) = recherche.appel(i) {
            vider(&mut courant, &mut morceaux);
            morceaux.push(Morceau::Appel(Appel {
                marque,
                ecrit: reste[..longueur].to_string(),
                ligne,
            }));
            i += longueur;
            continue;
        }
        if profondeur < PROFONDEUR {
            for (rang, style) in convention.styles.iter().enumerate() {
                if let Some(fin) = recherche.fin(i, rang, style) {
                    vider(&mut courant, &mut morceaux);
                    let dedans = &texte[i + style.ouvre.len()..fin];
                    let dedans = analyser_dans(dedans, convention, ligne, profondeur + 1);
                    morceaux.push(Morceau::Style(style.sorte, dedans));
                    i = fin + style.ferme.len();
                    continue 'texte;
                }
            }
        }
        if convention.html {
            if let Some(longueur) = retour_html(reste) {
                vider(&mut courant, &mut morceaux);
                morceaux.push(Morceau::Retour);
                i += longueur;
                continue;
            }
            if let Some((caractere, longueur)) = caractere_html(reste) {
                courant.push(caractere);
                i += longueur;
                continue;
            }
        }
        courant.push(c);
        i += c.len_utf8();
    }
    vider(&mut courant, &mut morceaux);
    morceaux
}

/// Rend le texte que verra le lecteur : sans signe de style ni appel de note.
pub fn visible(morceaux: &[Morceau]) -> String {
    let en_texte = |morceau: &Morceau| match morceau {
        Morceau::Texte(texte) => texte.clone(),
        Morceau::Style(_, dedans) => visible(dedans),
        Morceau::Retour => " ".to_string(),
        Morceau::Appel(_) => String::new(),
    };
    morceaux.iter().map(en_texte).collect()
}

fn vider(courant: &mut String, morceaux: &mut Vec<Morceau>) {
    if !courant.is_empty() {
        morceaux.push(Morceau::Texte(std::mem::take(courant)));
    }
}

/// La recherche des signes dans un texte.
struct Recherche<'a> {
    texte: &'a str,
    convention: &'a Convention,
    /// Pour chaque style, l'endroit à partir duquel aucun signe de fin n'existe. Sans cette
    /// mémoire, une ligne pleine d'étoiles serait relue des milliers de fois.
    sans_fin: RefCell<Vec<usize>>,
}

impl<'a> Recherche<'a> {
    fn new(texte: &'a str, convention: &'a Convention) -> Self {
        Self {
            texte,
            convention,
            sans_fin: RefCell::new(vec![usize::MAX; convention.styles.len()]),
        }
    }

    /// Reconnaît un appel à cet endroit : son numéro, et sa longueur.
    fn appel(&self, i: usize) -> Option<(String, usize)> {
        let reste = &self.texte[i..];
        self.convention.appels.iter().find_map(|motif| {
            let trouve = motif.au_debut(reste)?;
            Some((trouve.nombre(reste)?, trouve.longueur))
        })
    }

    /// Si un signe est annulé à cet endroit, rend sa longueur.
    fn signe_annule(&self, i: usize) -> Option<usize> {
        let echappement = self.convention.echappement.as_str();
        if echappement.is_empty() || !self.texte[i..].starts_with(echappement) {
            return None;
        }
        let i = i + echappement.len();
        if let Some((_, longueur)) = self.appel(i) {
            return Some(longueur);
        }
        let reste = &self.texte[i..];
        self.convention
            .styles
            .iter()
            .flat_map(|style| [&style.ouvre, &style.ferme])
            .filter(|signe| reste.starts_with(signe.as_str()))
            .map(String::len)
            .max()
    }

    /// Si ce style s'ouvre ici et se ferme plus loin, rend la place de son signe de fin.
    fn fin(&self, i: usize, rang: usize, style: &Style) -> Option<usize> {
        let debut = i + style.ouvre.len();
        if !self.texte[i..].starts_with(&style.ouvre) || !self.peut_ouvrir(i, debut, style) {
            return None;
        }
        if self.sans_fin.borrow()[rang] <= debut {
            return None;
        }
        let trouve = self.chercher_fin(debut, style);
        if trouve.is_none() {
            self.sans_fin.borrow_mut()[rang] = debut;
        }
        // « 2^10 et 3^5 » n'a pas d'exposant : le sien tient en un mot.
        trouve.filter(|fin| {
            !touche_un_mot(style) || !self.texte[debut..*fin].contains(char::is_whitespace)
        })
    }

    fn chercher_fin(&self, debut: usize, style: &Style) -> Option<usize> {
        let mut k = debut;
        while let Some(c) = self.texte[k..].chars().next() {
            if let Some(longueur) = self.signe_annule(k) {
                k += self.convention.echappement.len() + longueur;
                continue;
            }
            // Dans `*un **mot** ici*`, les étoiles du gras ne ferment pas l'italique.
            let dedans = self
                .convention
                .styles
                .iter()
                .enumerate()
                .find_map(|(rang, autre)| {
                    let plus_long = autre.ouvre.len() > style.ferme.len();
                    let fin = plus_long.then(|| self.fin(k, rang, autre))??;
                    Some(fin + autre.ferme.len())
                });
            if let Some(suite) = dedans {
                k = suite;
                continue;
            }
            if k > debut && self.texte[k..].starts_with(&style.ferme) {
                let mut fin = k;
                // Dans `***mot***`, le gras se ferme avec les deux dernières étoiles.
                while style.ouvre == style.ferme
                    && self.texte[fin + c.len_utf8()..].starts_with(&style.ferme)
                {
                    fin += c.len_utf8();
                }
                if self.peut_fermer(fin, style) {
                    return Some(fin);
                }
            }
            k += c.len_utf8();
        }
        None
    }

    /// Un signe d'ouverture touche le mot qui suit : `3 * 4 * 5` n'est pas de l'italique.
    fn peut_ouvrir(&self, i: usize, debut: usize, style: &Style) -> bool {
        let apres = self.texte[debut..].chars().next();
        let avant = self.texte[..i].chars().next_back();
        if !apres.is_some_and(|c| !c.is_whitespace()) {
            return false;
        }
        // Si le même signe ouvre et ferme, `2*3*4` n'est pas du style, ni `****`.
        style.ouvre != style.ferme
            || (touche_un_mot(style) || !avant.is_some_and(char::is_alphanumeric))
                && !self.texte[debut..].starts_with(&style.ouvre)
    }

    fn peut_fermer(&self, fin: usize, style: &Style) -> bool {
        let avant = self.texte[..fin].chars().next_back();
        let apres = self.texte[fin + style.ferme.len()..].chars().next();
        avant.is_some_and(|c| !c.is_whitespace())
            && (style.ouvre != style.ferme
                || touche_un_mot(style)
                || !apres.is_some_and(char::is_alphanumeric))
    }
}

/// Dit si un style se colle à un mot, comme dans `x^2^` ou `H~2~O`. L'italique et le gras
/// entourent des mots entiers.
fn touche_un_mot(style: &Style) -> bool {
    style.ouvre == style.ferme && matches!(style.sorte, SorteStyle::Exposant | SorteStyle::Indice)
}

/// Reconnaît `<br>`, `<br/>` et `<br />`.
fn retour_html(texte: &str) -> Option<usize> {
    ["<br>", "<br/>", "<br />"]
        .into_iter()
        .find(|balise| texte.starts_with(balise))
        .map(str::len)
}

/// Lit un code comme `&amp;` ou `&#233;`.
fn caractere_html(texte: &str) -> Option<(char, usize)> {
    let longueur = code_html(texte)?;
    let code = &texte[1..longueur - 1];
    let caractere = match code {
        "amp" => '&',
        "lt" => '<',
        "gt" => '>',
        "quot" => '"',
        "apos" => '\'',
        "nbsp" => '\u{a0}',
        _ => {
            let numero = code.strip_prefix('#')?;
            let numero = match numero.strip_prefix(['x', 'X']) {
                Some(hexa) => u32::from_str_radix(hexa, 16).ok()?,
                None => numero.parse().ok()?,
            };
            char::from_u32(numero).filter(|c| !c.is_control())?
        }
    };
    Some((caractere, longueur))
}

/// Si le texte commence par un code HTML, rend sa longueur.
fn code_html(texte: &str) -> Option<usize> {
    let suite = texte.strip_prefix('&')?;
    let fin = suite.find(|c: char| !c.is_ascii_alphanumeric() && c != '#')?;
    // Le plus long code du HTML a 31 lettres. « R&D; » n'en est pas un, mais y ressemble :
    // un code a au moins deux signes.
    ((2..=31).contains(&fin) && suite[fin..].starts_with(';')).then_some(fin + 2)
}

/// Si le texte commence par une balise HTML, rend sa longueur.
fn balise_html(texte: &str) -> Option<usize> {
    let suite = texte.strip_prefix('<')?;
    let nom = suite.strip_prefix('/').unwrap_or(suite);
    if !nom.starts_with(|c: char| c.is_ascii_alphabetic()) {
        return None;
    }
    let fin = suite.find(['<', '>'])?;
    suite[fin..].starts_with('>').then_some(fin + 2)
}

/// Rend les balises et les codes HTML restés dans un texte (TXT-6).
pub fn restes_html(texte: &str) -> Vec<&str> {
    let mut restes = Vec::new();
    let mut i = 0;
    while let Some(saut) = texte[i..].find(['<', '&']) {
        i += saut;
        let reste = &texte[i..];
        match balise_html(reste).or_else(|| code_html(reste)) {
            Some(longueur) => {
                restes.push(&reste[..longueur]);
                i += longueur;
            }
            None => i += 1,
        }
    }
    restes
}
