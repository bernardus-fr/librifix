//! Couper un fichier comme `partie1.txt` en chapitres (FIC-16).
//!
//! Un chapitre y commence à son nom, seul sur sa ligne, ou à un titre écrit avec un signe.
//! Ce fichier dit seulement où couper : chaque morceau est ensuite lu comme un fichier.

use std::collections::BTreeSet;
use std::ops::Range;

use librifix_contrat::livre::{Genre, Partie, SortePartie};
use librifix_contrat::signalement::Signalement;
use librifix_motifs::Case;
use librifix_motifs::noms::Nom;

use crate::convention::Convention;
use crate::dossiers::numero_de_division;
use crate::fichiers::reconnaitre;
use crate::fin_de_texte::est_un_trait;
use crate::lignes::Ligne;
use crate::notes;
use crate::sommaire::SEPARATEURS;
use crate::texte::{analyser, extrait, visible};

/// Au-delà, une ligne est une phrase, pas un titre.
const TITRE_MAX: usize = 100;

/// Un chapitre trouvé dans un fichier.
#[derive(Debug, Clone, PartialEq)]
pub struct Debut {
    /// Sa place parmi les sortes de parties.
    pub rang: usize,
    pub genre: Genre,
    /// Vrai si la ligne ne donne que le nom, comme « Chapitre 2 » : le titre peut suivre.
    pub nu: bool,
}

/// Un morceau du fichier.
#[derive(Debug, Clone, PartialEq)]
pub struct Morceau {
    /// Le chapitre, ou `None` pour ce qui précède le premier.
    pub debut: Option<Debut>,
    /// Ses lignes, comptées à partir de zéro.
    pub etendue: Range<usize>,
}

/// Coupe un fichier en chapitres. Rend `None` s'il n'en contient pas, ou s'ils sont douteux.
pub fn couper(
    fichier: &str,
    lignes: &[Ligne],
    convention: &Convention,
) -> (Option<Vec<Morceau>>, Vec<Signalement>) {
    let mut signalements = Vec::new();
    let trouves = lignes.iter().enumerate();
    // « Épilogue » ne coupe la partie que si l'utilisateur l'a confirmé.
    let confirmees = convention
        .reponses
        .lignes("part-name-in-text", fichier, "is-part");
    let debut = |ligne: &Ligne| {
        let confirmee = || confirmees.contains(&ligne.numero);
        debut_de_chapitre(&ligne.texte, convention)
            .or_else(|| confirmee().then(|| nommer(&ligne.texte, convention))?)
    };
    let trouves: Vec<(usize, Debut)> = trouves
        .filter_map(|(i, ligne)| Some((i, debut(ligne)?)))
        .collect();
    let nombre = trouves.len();
    let (gardes, cites) = ecarter_listes(trouves, lignes, convention);

    // Deux noms à la suite, sans rien entre eux : une liste, dont on ne sait que faire.
    let vides: Vec<bool> = (0..gardes.len())
        .map(|k| est_vide(&gardes, k, lignes, convention))
        .collect();
    let liste = vides.windows(2).position(|deux| deux[0] && deux[1]);
    tracing::debug!(
        fichier,
        noms = nombre,
        chapitres = gardes.len(),
        coupe = liste.is_none() && !gardes.is_empty(),
        "chapitres cherchés dans une partie"
    );
    if let Some(k) = liste {
        let signalement = Signalement::a_verifier("chapter-list").avec("count", gardes.len());
        signalements.push(signalement.dans(fichier, lignes[gardes[k].0].numero));
        return (None, signalements);
    }
    let Some((premier, _)) = gardes.first() else {
        return (None, signalements);
    };
    if let Some(cite) = cites.first() {
        let signalement = Signalement::info("chapter-names-kept").avec("count", cites.len());
        signalements.push(signalement.dans(fichier, lignes[*cite].numero));
    }
    let coupees: BTreeSet<u32> = gardes.iter().map(|(i, _)| lignes[*i].numero).collect();
    let autres = chercher_autres(fichier, &lignes[*premier..], convention);
    let restent = |s: &Signalement| s.origine.ligne.is_none_or(|n| !coupees.contains(&n));
    signalements.extend(autres.into_iter().filter(restent));

    let mut morceaux = Vec::new();
    if lignes[..*premier].iter().any(|ligne| !ligne.est_vide()) {
        morceaux.push(Morceau {
            debut: None,
            etendue: 0..*premier,
        });
    }
    let fins = gardes.iter().skip(1).map(|(i, _)| *i);
    let fins: Vec<usize> = fins.chain([lignes.len()]).collect();
    for ((i, debut), fin) in gardes.into_iter().zip(fins) {
        morceaux.push(Morceau {
            debut: Some(debut),
            etendue: i..fin,
        });
    }
    (Some(morceaux), signalements)
}

/// Reconnaît la ligne qui commence un chapitre : « Chapitre 2 », « Chapitre 2 : La guerre »,
/// ou un titre écrit avec le signe de la convention, comme `# La guerre`.
pub fn debut_de_chapitre(texte: &str, convention: &Convention) -> Option<Debut> {
    if let Some(titre) = sans_signe(texte, convention) {
        let nomme = nommer(titre, convention);
        return Some(nomme.unwrap_or_else(|| {
            let chapitre = |(sorte, _): &(SortePartie, _)| *sorte == SortePartie::Chapitre;
            Debut {
                rang: convention.parties.iter().position(chapitre).unwrap_or(0),
                genre: Partie::new(SortePartie::Chapitre).genre,
                nu: false,
            }
        }));
    }
    nommer(texte, convention).filter(|debut| debut.genre.sorte == SortePartie::Chapitre)
}

/// Rend le titre d'une ligne qui porte le signe des chapitres.
pub fn sans_signe<'a>(texte: &'a str, convention: &Convention) -> Option<&'a str> {
    let mut motifs = convention.chapitres.iter();
    let place = motifs.find_map(|motif| motif.ligne(texte)?.place(Case::Texte))?;
    Some(texte[place].trim())
}

/// Reconnaît le nom d'une partie, avec ou sans titre après lui.
pub fn nommer(texte: &str, convention: &Convention) -> Option<Debut> {
    // Écarte les paragraphes sans les analyser. La marge est pour les signes de style.
    if texte.chars().count() > 2 * TITRE_MAX {
        return None;
    }
    let texte = visible(&analyser(texte, convention, 0));
    let texte = texte.trim();
    let debut = |nom: &str, nu| {
        let (rang, genre) = reconnaitre(&Nom::new(nom.trim()), convention)?;
        // « Autre {texte} » reconnaîtrait des phrases ordinaires.
        (genre.sorte != SortePartie::Autre).then_some(Debut { rang, genre, nu })
    };
    // Une minuscule est la suite d'une phrase.
    if texte.starts_with(char::is_lowercase) {
        return None;
    }
    if let Some(debut) = debut(texte.trim_end_matches([':', ' ', '\u{a0}']), true) {
        return Some(debut);
    }
    if !a_la_forme(texte) {
        return None;
    }
    let mut separateurs = SEPARATEURS.iter();
    let avec_signe = separateurs.find_map(|signe| debut(texte.split_once(signe)?.0, false));
    avec_signe.or_else(|| {
        // « Chapitre 1 Enfance », mais pas « Chapitre 1 montre que ».
        let (premier, suite) = texte.split_once(char::is_whitespace)?;
        let (second, titre) = suite.trim_start().split_once(char::is_whitespace)?;
        let titre = titre.trim_start().starts_with(char::is_uppercase);
        debut(&format!("{premier} {second}"), false).filter(|_| titre)
    })
}

/// Dit si un texte est assez court pour un titre, et ne finit pas comme une phrase.
fn a_la_forme(texte: &str) -> bool {
    texte.chars().count() <= TITRE_MAX && !texte.ends_with(['.', ',', ';', ':'])
}

/// Dit si la ligne qui suit un nom seul est son titre : « Chapitre 2 », puis « La guerre ».
pub fn a_un_titre_dessous(lignes: &[Ligne], i: usize, convention: &Convention) -> bool {
    let nu = debut_de_chapitre(&lignes[i].texte, convention).is_some_and(|debut| debut.nu);
    let suivante = lignes.get(i + 1).filter(|ligne| !ligne.est_vide());
    let seule = lignes.get(i + 2).is_none_or(Ligne::est_vide);
    nu && seule
        && suivante.is_some_and(|ligne| {
            a_la_forme(&ligne.texte)
                && ligne
                    .texte
                    .starts_with(|c: char| c.is_uppercase() || c.is_ascii_digit())
                && notes::debut(ligne, convention).is_none()
        })
}

/// Dit si un chapitre n'a rien d'autre que son titre.
fn est_vide(
    debuts: &[(usize, Debut)],
    k: usize,
    lignes: &[Ligne],
    convention: &Convention,
) -> bool {
    let i = debuts[k].0;
    let fin = debuts
        .get(k + 1)
        .map_or(lignes.len(), |(suivant, _)| *suivant);
    let texte = i + 1 + usize::from(a_un_titre_dessous(&lignes[..fin], i, convention));
    lignes[texte.min(fin)..fin].iter().all(Ligne::est_vide)
}

/// Écarte les noms de chapitres cités une fois de plus : dans un sommaire au début de la
/// partie, ou au-dessus de leurs notes à la fin. Rend ce qui reste, et les lignes de la liste.
fn ecarter_listes(
    trouves: Vec<(usize, Debut)>,
    lignes: &[Ligne],
    convention: &Convention,
) -> (Vec<(usize, Debut)>, Vec<usize>) {
    let mut gardes: Vec<(usize, Debut)> = Vec::new();
    let mut ecartes = Vec::new();
    let mut dans_une_liste = false;
    for (k, (i, debut)) in trouves.iter().enumerate() {
        // Sans numéro, deux chapitres ne sont le même que si leur titre l'est aussi.
        let titre = |i: usize| Nom::new(&lignes[i].texte).simple().to_string();
        let meme = |(j, autre): &(usize, Debut)| {
            autre.genre == debut.genre && (debut.genre.numero.is_some() || titre(*j) == titre(*i))
        };
        let plus_loin = trouves[k + 1..].iter().any(meme);
        let mut suite = lignes[i + 1..].iter();
        let des_notes = suite
            .find(|ligne| !ligne.est_vide() && !est_un_trait(&ligne.texte, convention))
            .is_some_and(|ligne| notes::debut(ligne, convention).is_some());
        // Le dernier nom d'une liste peut être suivi de texte : la liste l'emporte.
        dans_une_liste = plus_loin && (dans_une_liste || est_vide(&trouves, k, lignes, convention));
        if dans_une_liste {
            ecartes.push(*i);
        } else if !(des_notes && gardes.iter().any(meme)) {
            gardes.push((*i, debut.clone()));
        }
    }
    (gardes, ecartes)
}

/// Cherche les autres parties et divisions nommées après le premier chapitre : « Épilogue »
/// peut finir la partie, ou n'être qu'un intertitre (FIC-13).
fn chercher_autres(fichier: &str, lignes: &[Ligne], convention: &Convention) -> Vec<Signalement> {
    let douteuse = |ligne: &&Ligne| {
        let chapitre = debut_de_chapitre(&ligne.texte, convention).is_some();
        let partie = || nommer(&ligne.texte, convention).is_some_and(|debut| debut.nu);
        let division = || {
            ligne.texte.chars().count() <= TITRE_MAX
                && numero_de_division(&Nom::new(&ligne.texte), convention).is_some()
        };
        !chapitre && (partie() || division())
    };
    let douteuses = lignes.iter().filter(douteuse).map(|ligne| {
        Signalement::a_verifier("part-name-in-text")
            .avec("text", extrait(&ligne.texte))
            .dans(fichier, ligne.numero)
    });
    douteuses.collect()
}

/// Cherche des chapitres dans un fichier qui n'est pas coupé : `chapitre1.txt` contient
/// peut-être aussi le chapitre 2.
pub fn chercher_ailleurs(
    fichier: &str,
    genre: &Genre,
    lignes: &[Ligne],
    convention: &Convention,
) -> Option<Signalement> {
    let titre = lignes.iter().position(|ligne| !ligne.est_vide())?;
    let autre = |ligne: &&Ligne| {
        debut_de_chapitre(&ligne.texte, convention).is_some_and(|debut| debut.genre != *genre)
    };
    let mut autres = lignes[titre + 1..].iter().filter(autre);
    let premier = autres.next()?;
    let signalement = Signalement::a_verifier("chapter-in-text")
        .avec("text", extrait(&premier.texte))
        .avec("count", 1 + autres.count());
    Some(signalement.dans(fichier, premier.numero))
}
