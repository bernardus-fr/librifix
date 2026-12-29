//! Des lignes aux blocs : paragraphes, intertitres, séparations, images.

use librifix_contrat::signalement::Signalement;
use librifix_motifs::Case;

use crate::convention::Convention;
use crate::images::Images;
use crate::lignes::Ligne;
use crate::texte::{Morceau, analyser};

/// Un intertitre deviné est court, et collé à un vrai paragraphe. Ces longueurs écartent les
/// vers et les adresses, dont les lignes se ressemblent.
const INTERTITRE_MAX: usize = 80;
const PARAGRAPHE_MIN: usize = 80;

/// Un bloc lu, dont les appels de note ne sont pas encore décidés.
#[derive(Debug, Clone, PartialEq)]
pub struct Bloc {
    pub ligne: u32,
    pub page: Option<u32>,
    pub contenu: Contenu,
}

/// Ce que contient un bloc.
#[derive(Debug, Clone, PartialEq)]
pub enum Contenu {
    Paragraphe(Vec<Morceau>),
    Intertitre(u8, Vec<Morceau>),
    Separateur,
    /// Le chemin de l'image, et sa légende.
    Image(String, Vec<Morceau>),
}

/// Ce qu'il faut pour lire la structure d'un fichier.
pub struct Lecture<'a> {
    pub convention: &'a Convention,
    pub images: &'a Images,
    /// Le fichier lu, pour les signalements.
    pub fichier: &'a str,
    /// Faux dans les notes, où une ligne courte est souvent le début de la note.
    pub deviner: bool,
}

/// Lit les blocs d'une suite de lignes.
pub fn lire(lignes: &[Ligne], lecture: &Lecture) -> (Vec<Bloc>, Vec<Signalement>) {
    let convention = lecture.convention;
    let mut blocs = Vec::new();
    let mut signalements = Vec::new();
    // Les lignes du paragraphe en cours, quand une ligne vide les sépare.
    let mut en_cours: Vec<&Ligne> = Vec::new();
    for (i, ligne) in lignes.iter().enumerate() {
        if ligne.est_vide() {
            finir_paragraphe(&mut en_cours, &mut blocs, convention);
            continue;
        }
        let mut contenu = reconnaitre(ligne, lecture, &mut signalements);
        if contenu.is_none() && lecture.deviner && semble_un_intertitre(lignes, i, convention) {
            let signalement = Signalement::a_verifier("guessed-subheading")
                .avec("text", ligne.texte.as_str())
                .dans(lecture.fichier, ligne.numero);
            signalements.push(signalement);
            let texte = analyser(&ligne.texte, convention, ligne.numero);
            contenu = Some(Contenu::Intertitre(2, texte));
        }
        match contenu {
            Some(contenu) => {
                finir_paragraphe(&mut en_cours, &mut blocs, convention);
                blocs.push(Bloc {
                    ligne: ligne.numero,
                    page: ligne.page,
                    contenu,
                });
            }
            None => {
                en_cours.push(ligne);
                if !convention.ligne_vide {
                    finir_paragraphe(&mut en_cours, &mut blocs, convention);
                }
            }
        }
    }
    finir_paragraphe(&mut en_cours, &mut blocs, convention);
    (blocs, signalements)
}

/// Reconnaît ce qui n'est pas un paragraphe. Les séparations passent avant le style : `***`
/// seul n'est ni du gras ni de l'italique (TXT-8).
fn reconnaitre(
    ligne: &Ligne,
    lecture: &Lecture,
    signalements: &mut Vec<Signalement>,
) -> Option<Contenu> {
    let convention = lecture.convention;
    let texte = ligne.texte.as_str();
    if convention
        .separateurs
        .iter()
        .any(|m| m.ligne(texte).is_some())
    {
        return Some(Contenu::Separateur);
    }
    for (niveau, motif) in &convention.intertitres {
        if let Some(place) = motif.ligne(texte).and_then(|t| t.place(Case::Texte)) {
            let titre = analyser(texte[place].trim(), convention, ligne.numero);
            return Some(Contenu::Intertitre(*niveau, titre));
        }
    }
    let mut introuvable = None;
    for motif in &convention.images {
        let Some(trouve) = motif.ligne(texte) else {
            continue;
        };
        let nom = trouve.place(Case::Fichier).map_or("", |p| &texte[p]).trim();
        // IMG-1 : il faut aussi que le fichier existe.
        if let Some(image) = lecture.images.trouver(nom) {
            let legende = trouve.place(Case::Legende).map_or("", |p| &texte[p]);
            let legende = analyser(legende.trim(), convention, ligne.numero);
            return Some(Contenu::Image(image.to_string(), legende));
        }
        if Images::est_un_nom(nom) {
            introuvable = introuvable.or(Some(nom));
        }
    }
    if let Some(nom) = introuvable {
        let signalement = Signalement::a_verifier("missing-image").avec("name", nom);
        signalements.push(signalement.dans(lecture.fichier, ligne.numero));
    }
    None
}

fn finir_paragraphe(en_cours: &mut Vec<&Ligne>, blocs: &mut Vec<Bloc>, convention: &Convention) {
    let Some(premiere) = en_cours.first() else {
        return;
    };
    let (ligne, page) = (premiere.numero, premiere.page);
    let textes: Vec<&str> = en_cours.iter().map(|l| l.texte.as_str()).collect();
    let texte = textes.join(" ");
    let texte = sans_echappement_de_ligne(&texte, convention);
    let contenu = Contenu::Paragraphe(analyser(texte, convention, ligne));
    blocs.push(Bloc {
        ligne,
        page,
        contenu,
    });
    en_cours.clear();
}

/// `\## Texte` et `\* * *` sont des paragraphes : le signe d'annulation est retiré.
fn sans_echappement_de_ligne<'a>(texte: &'a str, convention: &Convention) -> &'a str {
    let echappement = convention.echappement.as_str();
    match texte.strip_prefix(echappement) {
        Some(suite) if !echappement.is_empty() => {
            let separateur = convention
                .separateurs
                .iter()
                .any(|m| m.ligne(suite).is_some());
            let mut intertitres = convention.intertitres.iter();
            let intertitre = intertitres.any(|(_, m)| m.ligne(suite).is_some());
            if separateur || intertitre {
                suite
            } else {
                texte
            }
        }
        _ => texte,
    }
}

/// Devine un intertitre : une ligne qui a la forme d'un titre, après une ligne vide, et
/// collée à un paragraphe.
fn semble_un_intertitre(lignes: &[Ligne], i: usize, convention: &Convention) -> bool {
    if !convention.deviner_intertitres || convention.ligne_vide {
        return false;
    }
    let texte = lignes[i].texte.as_str();
    let apres_un_vide = i == 0 || lignes[i - 1].est_vide();
    let paragraphe = lignes.get(i + 1).map_or(0, |l| l.texte.chars().count());
    apres_un_vide
        && a_la_forme_d_un_titre(texte)
        && paragraphe >= PARAGRAPHE_MIN
        && paragraphe > texte.chars().count()
}

/// Dit si un texte est court, commence comme un titre et n'a pas de ponctuation à la fin.
pub fn a_la_forme_d_un_titre(texte: &str) -> bool {
    let debut = texte.chars().next();
    let fin = texte.chars().next_back();
    texte.chars().count() <= INTERTITRE_MAX
        // Une minuscule ou un tiret commence une phrase coupée ou un dialogue.
        && debut.is_some_and(|c| c.is_uppercase() || c.is_ascii_digit())
        && fin.is_some_and(|c| c.is_alphanumeric() || matches!(c, ')' | '»' | '"' | '\'' | '’'))
}
