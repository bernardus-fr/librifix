//! Reconnaître les fichiers à leur nom : quelle partie du livre, ou les notes de laquelle.

use librifix_contrat::livre::{Genre, Objet, Partie, SortePartie};
use librifix_contrat::signalement::Signalement;
use librifix_contrat::texte_brut::Fichier;
use librifix_motifs::noms::Nom;
use librifix_motifs::{Case, Motif};

use crate::convention::Convention;
use crate::divisions::Noeud;
use crate::dossiers::{Dossiers, dossier, numero_de_division};
use crate::ordre;

/// Une partie du livre et les fichiers qui la contiennent.
pub struct PartieTrouvee<'a> {
    pub genre: Genre,
    pub texte: &'a Fichier,
    pub notes: Option<&'a Fichier>,
    /// La division où elle se trouve, d'après les dossiers. Pour une division, elle-même.
    pub division: Option<usize>,
    /// Sa place parmi les sortes de parties.
    pub rang: usize,
}

/// Les fichiers d'un livre, rangés selon leur rôle.
pub struct Classement<'a> {
    /// Les parties, dans l'ordre du livre.
    pub parties: Vec<PartieTrouvee<'a>>,
    /// Les divisions trouvées dans les dossiers, et l'ordre des parties.
    pub plan: Vec<Noeud>,
    /// La table des matières écrite par l'auteur, s'il y en a une.
    pub table: Option<&'a Fichier>,
}

/// Classe les fichiers et les met dans l'ordre du livre.
pub fn classer<'a>(
    fichiers: &'a [Fichier],
    convention: &Convention,
) -> (Classement<'a>, Vec<Signalement>) {
    let mut signalements = Vec::new();
    let mut parties: Vec<PartieTrouvee> = Vec::new();
    let mut notes = Vec::new();
    let mut table: Option<&Fichier> = None;
    let dossiers = Dossiers::relever(fichiers, convention);
    for fichier in fichiers {
        let chemin = fichier.chemin.as_str();
        let nom = Nom::new(sans_extension(chemin));
        let identifier = |nom: &Nom| identifier(nom, chemin, &dossiers, convention);
        let motifs = convention.fichiers_notes.iter();
        let de_la_partie = motifs.filter_map(|motif| {
            let trouve = motif.nom(&nom)?;
            identifier(&Nom::new(nom.case(&trouve, Case::Fichier)?))
        });
        // Les notes d'abord : « notes chapitre 1 » ne doit pas être pris pour autre chose.
        if let Some(identite) = de_la_partie.into_iter().next() {
            montrer_role(chemin, "notes", Some(&identite), &dossiers);
            notes.push((fichier, identite));
        } else if porte_un_nom(chemin, &convention.table_des_matieres) {
            montrer_role(chemin, "table des matières", None, &dossiers);
            // Celle du livre est à la racine, avant celle d'un dossier.
            let profondeur = |fichier: &Fichier| fichier.chemin.matches('/').count();
            let laissee = match table {
                Some(autre) if profondeur(autre) <= profondeur(fichier) => Some(fichier),
                _ => table.replace(fichier),
            };
            if let (Some(laissee), Some(table)) = (laissee, table) {
                let signalement = Signalement::a_verifier("duplicate-contents")
                    .avec("other", table.chemin.as_str());
                signalements.push(signalement.dans_fichier(&laissee.chemin));
            }
        } else if let Some(identite) = identifier(&nom) {
            montrer_role(chemin, "texte", Some(&identite), &dossiers);
            let Identite {
                rang,
                genre,
                division,
            } = identite;
            let meme = |p: &&PartieTrouvee| p.genre == genre && p.division == division;
            if let Some(autre) = parties.iter().find(meme) {
                // FIC-5 : choisir l'un des deux ferait disparaître l'autre.
                let signalement = doublon(chemin, &autre.texte.chemin);
                signalements.push(signalement.dans_fichier(chemin));
                continue;
            }
            parties.push(PartieTrouvee {
                genre,
                texte: fichier,
                notes: None,
                division,
                rang,
            });
        } else {
            montrer_role(chemin, "inconnu", None, &dossiers);
            let code = match numero_de_division(&nom, convention) {
                // FIC-13 : rien ne dit quels chapitres vont dans cette partie.
                Some(_) => Signalement::bloquant("division-without-folder"),
                None => Signalement::bloquant("unknown-text"),
            };
            signalements.push(code.dans_fichier(chemin));
        }
    }
    for (fichier, identite) in notes {
        if let Some(signalement) = placer_notes(fichier, &identite, &mut parties) {
            signalements.push(signalement.dans_fichier(&fichier.chemin));
        }
    }
    let (plan, doutes) = ordre::ranger(&mut parties, &dossiers, convention);
    signalements.extend(doutes);
    let classement = Classement {
        parties,
        plan,
        table,
    };
    (classement, signalements)
}

/// Ce que le nom et le dossier d'un fichier disent de lui.
struct Identite {
    /// Sa place parmi les sortes de parties.
    rang: usize,
    genre: Genre,
    division: Option<usize>,
}

/// Écrit dans les logs ce qu'un nom de fichier a voulu dire.
fn montrer_role(fichier: &str, role: &str, identite: Option<&Identite>, dossiers: &Dossiers) {
    let division = identite.and_then(|identite| identite.division);
    tracing::debug!(
        fichier,
        role,
        partie = identite.map(|identite| tracing::field::debug(&identite.genre.sorte)),
        numero = identite.and_then(|identite| identite.genre.numero),
        division = division.map(|d| dossiers.divisions[d].chemin.as_str()),
        "fichier reconnu"
    );
}

/// Reconnaît une partie, ou le texte d'une division comme `partie1.txt`.
fn identifier(
    nom: &Nom,
    chemin: &str,
    dossiers: &Dossiers,
    convention: &Convention,
) -> Option<Identite> {
    if let Some((rang, genre)) = reconnaitre(nom, convention) {
        let division = dossiers.de(chemin);
        return Some(Identite {
            rang,
            genre,
            division,
        });
    }
    Some(Identite {
        rang: usize::MAX,
        // Son numéro est celui de son dossier.
        genre: Partie::new(SortePartie::Division).genre,
        division: Some(dossiers.nommee(nom, chemin)?),
    })
}

/// Dit que deux fichiers sont la même partie. Dans deux dossiers aux noms libres, ce sont
/// peut-être deux divisions que leur nom ne montre pas.
fn doublon(chemin: &str, autre: &str) -> Signalement {
    let code = match (dossier(chemin), dossier(autre)) {
        (Some(ici), Some(ailleurs)) if ici != ailleurs => "duplicate-part-in-folders",
        _ => "duplicate-part",
    };
    Signalement::bloquant(code).avec("other", autre)
}

/// Joint des notes à leur texte : celui de la même division, sinon le seul de ce nom. Rend ce
/// qui l'empêche.
fn placer_notes<'a>(
    fichier: &'a Fichier,
    identite: &Identite,
    parties: &mut [PartieTrouvee<'a>],
) -> Option<Signalement> {
    let memes: Vec<usize> = (0..parties.len())
        .filter(|i| parties[*i].genre == identite.genre)
        .collect();
    let ici = memes
        .iter()
        .find(|i| parties[**i].division == identite.division);
    let partie = match (ici, &memes[..]) {
        (Some(partie), _) => *partie,
        // Le texte d'une division ne se confond avec aucun autre.
        (None, [seule]) if identite.genre.sorte != SortePartie::Division => *seule,
        (None, [_, _, ..]) => return Some(Signalement::bloquant("ambiguous-notes")),
        _ => return Some(Signalement::bloquant("notes-without-text")),
    };
    match parties[partie].notes {
        None => {
            let texte = parties[partie].texte.chemin.as_str();
            tracing::debug!(notes = fichier.chemin.as_str(), texte, "notes jointes");
            parties[partie].notes = Some(fichier);
            None
        }
        Some(autre) => {
            Some(Signalement::bloquant("duplicate-notes").avec("other", autre.chemin.as_str()))
        }
    }
}

/// Reconnaît une partie à son nom, et rend aussi sa place dans l'ordre du livre.
pub fn reconnaitre(nom: &Nom, convention: &Convention) -> Option<(usize, Genre)> {
    let mut parties = convention.parties.iter().enumerate();
    parties.find_map(|(rang, (sorte, motifs))| {
        motifs.iter().find_map(|motif| {
            let trouve = motif.nom(nom)?;
            let numero = match trouve.nombre(nom.simple()) {
                Some(numero) => Some(numero.parse().ok()?),
                None => None,
            };
            let genre = Genre {
                sorte: sorte.clone(),
                numero,
                nom: nom.case(&trouve, Case::Texte).map(str::to_string),
                inconnus: Objet::new(),
            };
            Some((rang, genre))
        })
    })
}

/// Dit si un fichier porte un de ces noms.
pub fn porte_un_nom(chemin: &str, motifs: &[Motif]) -> bool {
    let nom = Nom::new(sans_extension(chemin));
    motifs.iter().any(|motif| motif.nom(&nom).is_some())
}

/// Rend `chapitre1` pour `textes/chapitre1.txt`.
fn sans_extension(chemin: &str) -> &str {
    let nom = chemin.rsplit('/').next().unwrap_or(chemin);
    nom.rsplit_once('.').map_or(nom, |(avant, _)| avant)
}

impl PartieTrouvee<'_> {
    /// Crée la partie du livre, encore vide.
    pub fn creer(&self) -> Partie {
        let mut partie = Partie::new(SortePartie::Autre);
        partie.genre = self.genre.clone();
        partie
    }
}
