//! Des lignes aux blocs : paragraphes, intertitres, séparations, images.

use std::collections::BTreeMap;

use librifix_contrat::signalement::Signalement;
use librifix_motifs::Case;
use librifix_outils::chemins::est_une_image;

use crate::convention::Convention;
use crate::structure::analyse::{Certitude, Habitudes, est_isolee};
use crate::structure::decoupe::debut_de_chapitre;
use crate::texte::images::Images;
use crate::texte::lignes::Ligne;
use crate::texte::{Morceau, analyser, lire_visible};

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
    /// Les habitudes de l'auteur, pour deviner les intertitres. Aucune dans les notes, où
    /// une ligne courte est souvent le début de la note.
    pub habitudes: Option<&'a Habitudes>,
    /// Le niveau des lignes que la table des matières annonce comme des titres.
    pub annonces: &'a BTreeMap<u32, u8>,
}

/// Lit les blocs d'une suite de lignes.
pub fn lire(lignes: &[Ligne], lecture: &Lecture) -> (Vec<Bloc>, Vec<Signalement>) {
    let convention = lecture.convention;
    let mut blocs = Vec::new();
    let mut signalements = Vec::new();
    // Les lignes du paragraphe en cours, quand une ligne vide les sépare.
    let mut en_cours: Vec<&Ligne> = Vec::new();
    // Pour les logs : ce qui a fait lire chaque ligne comme un titre ou une image.
    let mut titres: Vec<String> = Vec::new();
    let mut images: Vec<String> = Vec::new();
    // Ce que l'utilisateur a déjà décidé, ligne par ligne.
    let reponses = &convention.reponses;
    let retirees = reponses.images_retirees(lecture.fichier);
    let paragraphes = reponses.lignes("guessed-subheading", lecture.fichier, "is-paragraph");
    for (i, ligne) in lignes.iter().enumerate() {
        if ligne.est_vide() {
            finir_paragraphe(&mut en_cours, &mut blocs, convention);
            continue;
        }
        if retirees.contains(&ligne.numero) {
            finir_paragraphe(&mut en_cours, &mut blocs, convention);
            continue;
        }
        let mut contenu = reconnaitre(ligne, lecture, &mut signalements);
        let mut raison = "signe";
        if let Some(annonce) = lecture.annonces.get(&ligne.numero) {
            match &contenu {
                None => {
                    let texte = analyser(&ligne.texte, convention, ligne.numero);
                    contenu = Some(Contenu::Intertitre(*annonce, texte));
                    raison = "table des matières";
                }
                // Le signe écrit dans le texte l'emporte, mais les deux devraient s'accorder.
                Some(Contenu::Intertitre(niveau, _)) if niveau != annonce => {
                    let signalement = Signalement::a_verifier("contents-level-differs")
                        .avec("level", *niveau)
                        .avec("contents", *annonce)
                        .avec("text", ligne.texte.as_str());
                    signalements.push(signalement.dans(lecture.fichier, ligne.numero));
                }
                Some(_) => {}
            }
        }
        if contenu.is_none()
            && !paragraphes.contains(&ligne.numero)
            && let Some(habitudes) = lecture.habitudes
            && let Some((niveau, signalement)) = deviner(lignes, i, habitudes, convention)
        {
            let signalement = signalement.avec("text", ligne.texte.as_str());
            signalements.push(signalement.dans(lecture.fichier, ligne.numero));
            raison = "retrait ou place";
            contenu = niveau.map(|niveau| {
                let texte = analyser(&ligne.texte, convention, ligne.numero);
                Contenu::Intertitre(niveau, texte)
            });
        }
        match &contenu {
            Some(Contenu::Intertitre(niveau, _)) => {
                titres.push(format!("{}:h{niveau} ({raison})", ligne.numero));
            }
            Some(Contenu::Image(image, _)) => images.push(format!("{}:{image}", ligne.numero)),
            _ => {}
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
    if !titres.is_empty() {
        tracing::debug!(
            fichier = lecture.fichier,
            lignes = titres.join(", "),
            "titres trouvés"
        );
    }
    if !images.is_empty() {
        tracing::debug!(
            fichier = lecture.fichier,
            lignes = images.join(", "),
            "images trouvées"
        );
    }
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
    if convention.est_un_separateur(texte) {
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
        let legende = trouve.place(Case::Legende).map_or("", |p| &texte[p]);
        // IMG-1 : il faut aussi que le fichier existe.
        if let Some(image) = lecture.images.trouver(nom, lecture.fichier) {
            let legende = analyser(legende.trim(), convention, ligne.numero);
            return Some(Contenu::Image(image.to_string(), legende));
        }
        if est_une_image(nom) {
            introuvable = introuvable.or(Some((nom, legende)));
        }
    }
    let (nom, legende) = introuvable?;
    let Some(proche) = lecture.images.proche(nom) else {
        let signalement = Signalement::a_verifier("missing-image").avec("name", nom);
        signalements.push(signalement.dans(lecture.fichier, ligne.numero));
        return None;
    };
    let signalement = Signalement::a_verifier("misspelled-image")
        .avec("name", nom)
        .avec("suggestion", proche)
        .dans(lecture.fichier, ligne.numero);
    if convention.reponses.a(&signalement) == Some("use-suggestion") {
        let legende = analyser(legende.trim(), convention, ligne.numero);
        return Some(Contenu::Image(proche.to_string(), legende));
    }
    signalements.push(signalement);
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

/// `\## Texte`, `\* * *` et `\Chapitre 2` sont des paragraphes : le signe d'annulation est retiré.
fn sans_echappement_de_ligne<'a>(texte: &'a str, convention: &Convention) -> &'a str {
    let echappement = convention.echappement.as_str();
    match texte.strip_prefix(echappement) {
        Some(suite) if !echappement.is_empty() => {
            if convention.est_un_separateur(suite)
                || convention.est_un_intertitre(suite)
                || debut_de_chapitre(suite, convention).is_some()
            {
                suite
            } else {
                texte
            }
        }
        _ => texte,
    }
}

/// Cherche un intertitre écrit sans signe : à son retrait, d'après les habitudes de l'auteur,
/// ou collé à un paragraphe.
///
/// Rend son niveau, et ce qu'il faut en dire. Sans niveau, la ligne reste un paragraphe.
fn deviner(
    lignes: &[Ligne],
    i: usize,
    habitudes: &Habitudes,
    convention: &Convention,
) -> Option<(Option<u8>, Signalement)> {
    let ligne = &lignes[i];
    if !a_la_forme_d_un_titre(&ligne.texte, convention) {
        return None;
    }
    if let Some((niveau, certitude)) = habitudes.niveau(ligne.retrait)
        && est_isolee(lignes, i, convention)
    {
        let signalement = match certitude {
            Certitude::Sure => Signalement::info("indented-subheading"),
            Certitude::Possible => Signalement::a_verifier("guessed-subheading"),
        };
        return Some((Some(niveau), signalement.avec("level", niveau)));
    }
    if habitudes.est_l_alinea(ligne.retrait) || !est_collee(lignes, i, convention) {
        return None;
    }
    // Un auteur qui décale ses titres à coup sûr n'en écrit pas sans retrait.
    if habitudes.est_sur() {
        return Some((None, Signalement::info("short-line-kept")));
    }
    let signalement = Signalement::a_verifier("guessed-subheading").avec("level", 2);
    Some((Some(2), signalement))
}

/// Dit si une ligne courte vient après une ligne vide et touche un vrai paragraphe.
fn est_collee(lignes: &[Ligne], i: usize, convention: &Convention) -> bool {
    let apres_un_vide = i == 0 || lignes[i - 1].est_vide();
    let paragraphe = lignes.get(i + 1).map_or(0, |l| l.texte.chars().count());
    // Quand une ligne vide sépare les paragraphes, elle est le début de celui-ci.
    !convention.ligne_vide
        && apres_un_vide
        && paragraphe >= PARAGRAPHE_MIN
        && paragraphe > lignes[i].texte.chars().count()
}

/// Dit si un texte est court, commence comme un titre et n'a pas de ponctuation à la fin.
///
/// Seul compte ce que le lecteur verra : `*Un* titre[1]` commence par « U » et finit par « e ».
pub fn a_la_forme_d_un_titre(texte: &str, convention: &Convention) -> bool {
    // Écarte les vrais paragraphes sans les analyser. La marge est pour les signes de style.
    if texte.chars().count() > 3 * INTERTITRE_MAX {
        return false;
    }
    let vu = lire_visible(texte, convention);
    let debut = vu.chars().next();
    let fin = vu.chars().next_back();
    vu.chars().count() <= INTERTITRE_MAX
        // Une minuscule ou un tiret commence une phrase coupée ou un dialogue.
        && debut.is_some_and(|c| c.is_uppercase() || c.is_ascii_digit())
        && fin.is_some_and(|c| c.is_alphanumeric() || matches!(c, ')' | '»' | '"' | '\'' | '’'))
}
