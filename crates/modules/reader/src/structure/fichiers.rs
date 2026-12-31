//! Reconnaître les fichiers à leur nom : quelle partie du livre, ou les notes de laquelle.

use std::collections::HashMap;
use std::ops::Range;

use librifix_contrat::livre::{Genre, Objet, Partie, SortePartie};
use librifix_contrat::signalement::Signalement;
use librifix_contrat::texte_brut::{Fichier, Ligne};
use librifix_motifs::noms::Nom;
use librifix_motifs::{Case, Motif};
use librifix_outils::chemins::{dernier, dossier, sans_extension};
use librifix_outils::proche::faute_probable;

use crate::conservation::Justifiees;
use crate::convention::Convention;
use crate::structure::decoupe::{self, Morceau};
use crate::structure::divisions::Noeud;
use crate::structure::dossiers::{Dossiers, numero_de_division};
use crate::structure::noms::correspond;
use crate::structure::ordre::{self, Doute};
use crate::texte::lignes;

/// Une partie du livre et les fichiers qui la contiennent.
pub struct PartieTrouvee<'a> {
    pub genre: Genre,
    pub texte: &'a Fichier,
    pub notes: Option<&'a Fichier>,
    /// La division où elle se trouve, d'après les dossiers. Pour une division, elle-même.
    pub division: Option<usize>,
    /// Sa place parmi les sortes de parties.
    pub rang: usize,
    /// Ses lignes, si le fichier est coupé en plusieurs parties (FIC-16).
    pub etendue: Option<Range<usize>>,
}

/// Les fichiers d'un livre, rangés selon leur rôle.
pub struct Classement<'a> {
    /// Les parties, dans l'ordre du livre.
    pub parties: Vec<PartieTrouvee<'a>>,
    /// Les divisions trouvées dans les dossiers, et l'ordre des parties.
    pub plan: Vec<Noeud>,
    /// La table des matières écrite par l'auteur, s'il y en a une.
    pub table: Option<&'a Fichier>,
    /// Les notes à répartir entre les parties d'une division, ou de tout le livre.
    pub notes_partagees: Vec<(Option<usize>, &'a Fichier)>,
    /// Ce qui est douteux, mais que la table des matières peut encore expliquer.
    pub doutes: Vec<Doute>,
    pub dossiers: Dossiers,
    /// Ce qui n'a pas à être dans le livre.
    pub justifiees: Justifiees,
}

/// Classe les fichiers et les met dans l'ordre du livre.
pub fn classer<'a>(
    fichiers: &'a [Fichier],
    convention: &Convention,
) -> (Classement<'a>, Vec<Signalement>) {
    let mut signalements = Vec::new();
    let mut justifiees = Justifiees::default();
    let mut parties: Vec<PartieTrouvee> = Vec::new();
    let mut notes = Vec::new();
    let mut table: Option<&Fichier> = None;
    let mut dossiers = Dossiers::relever(fichiers, convention);
    let mut coupes = couper_les_divisions(fichiers, convention, &mut dossiers, &mut signalements);
    let dossiers = dossiers;
    let mut notes_partagees: Vec<(Option<usize>, &Fichier)> = Vec::new();
    for fichier in fichiers {
        let chemin = fichier.chemin.as_str();
        let nom = nom_de(chemin, convention);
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
        } else if est_le_nom_des_notes(&nom, convention) {
            montrer_role(chemin, "notes à répartir", None, &dossiers);
            notes_partagees.push((dossiers.de(chemin), fichier));
        } else if correspond(&nom, &convention.table_des_matieres) {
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
                justifiees.fichiers.insert(laissee.chemin.clone());
            }
        } else if let Some(identite) = identifier(&nom) {
            montrer_role(chemin, "texte", Some(&identite), &dossiers);
            let division = identite.division;
            let mut nouvelles = vec![identite.en_partie(fichier)];
            if let Some(morceaux) = coupes.remove(chemin) {
                nouvelles = en_parties(fichier, division, morceaux);
            } else if nouvelles[0].genre.sorte != SortePartie::Division {
                let lignes = lignes::lire(&fichier.lignes).0;
                let genre = &nouvelles[0].genre;
                signalements.extend(decoupe::chercher_ailleurs(
                    chemin, genre, &lignes, convention,
                ));
            }
            let mut ecarter = |partie: &PartieTrouvee| {
                let numeros = partie.lignes().iter().map(|ligne| ligne.numero);
                justifiees.ajouter(&partie.texte.chemin, numeros);
            };
            for nouvelle in nouvelles {
                let doublon = chercher_doublon(&parties, &nouvelle);
                let reponse = doublon.as_ref().map(|d| convention.reponses.a(d));
                match (doublon, reponse.flatten()) {
                    (None, _) | (_, Some("two-chapters")) => parties.push(nouvelle),
                    (_, Some("use-other")) => ecarter(&nouvelle),
                    (_, Some("use-this")) => {
                        let meme = |p: &PartieTrouvee| {
                            p.genre == nouvelle.genre && p.division == nouvelle.division
                        };
                        parties.iter().filter(|p| meme(p)).for_each(&mut ecarter);
                        parties.retain(|partie| !meme(partie));
                        parties.push(nouvelle);
                    }
                    (Some(doublon), _) => signalements.push(doublon),
                }
            }
        } else {
            montrer_role(chemin, "inconnu", None, &dossiers);
            let code = match numero_de_division(&nom, convention) {
                // FIC-13 : rien ne dit quels chapitres vont dans cette partie.
                Some(_) => Signalement::bloquant("division-without-folder"),
                None => match proposer(&nom, convention) {
                    Some(propose) => {
                        Signalement::bloquant("misspelled-text").avec("suggestion", propose)
                    }
                    None => Signalement::bloquant("unknown-text"),
                },
            };
            signalements.push(code.dans_fichier(chemin));
        }
    }
    for (fichier, identite) in notes {
        if identite.genre.sorte == SortePartie::Division {
            notes_partagees.push((identite.division, fichier));
            continue;
        }
        if let Some(signalement) = placer_notes(fichier, &identite, &mut parties) {
            signalements.push(signalement.dans_fichier(&fichier.chemin));
        }
    }
    // Les notes d'une petite division passent avant celles du livre, qui les compléteraient.
    let profondeur = |division: Option<usize>| dossiers.remonter(division).count();
    notes_partagees.sort_by_key(|(division, _)| std::cmp::Reverse(profondeur(*division)));
    let mut vues: HashMap<Option<usize>, &Fichier> = HashMap::new();
    notes_partagees.retain(
        |(division, fichier)| match vues.insert(*division, fichier) {
            None => true,
            Some(autre) => {
                vues.insert(*division, autre);
                let signalement = Signalement::bloquant("duplicate-notes");
                let signalement = signalement.avec("other", autre.chemin.as_str());
                signalements.push(signalement.dans_fichier(&fichier.chemin));
                false
            }
        },
    );
    // La table dit où sont les titres, elle n'est pas dans le livre.
    let table_lue = table.map(|table| table.chemin.clone());
    justifiees.fichiers.extend(table_lue);
    let (plan, trouves, doutes) = ordre::ranger(&mut parties, &dossiers, convention);
    signalements.extend(trouves);
    let classement = Classement {
        parties,
        plan,
        table,
        notes_partagees,
        doutes,
        dossiers,
        justifiees,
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

impl Identite {
    fn en_partie(self, texte: &Fichier) -> PartieTrouvee<'_> {
        PartieTrouvee {
            genre: self.genre,
            texte,
            notes: None,
            division: self.division,
            rang: self.rang,
            etendue: None,
        }
    }
}

/// Coupe les fichiers au nom de division qui contiennent des chapitres. Celle qui n'a pas de
/// dossier est ajoutée aux divisions du livre.
fn couper_les_divisions<'a>(
    fichiers: &'a [Fichier],
    convention: &Convention,
    dossiers: &mut Dossiers,
    signalements: &mut Vec<Signalement>,
) -> HashMap<&'a str, Vec<Morceau>> {
    let mut coupes = HashMap::new();
    let table = &convention.table_des_matieres;
    let avec_table = fichiers.iter().any(|f| porte_un_nom(&f.chemin, table));
    for fichier in fichiers {
        let chemin = fichier.chemin.as_str();
        let nom = nom_de(chemin, convention);
        if reconnaitre(&nom, convention).is_some() {
            continue;
        }
        let Some(numero) = numero_de_division(&nom, convention) else {
            continue;
        };
        let lignes = lignes::lire(&fichier.lignes).0;
        let (morceaux, doutes) = decoupe::couper(chemin, &lignes, convention);
        signalements.extend(doutes);
        let nouvelle = dossiers.nommee(&nom, chemin).is_none();
        if nouvelle && (morceaux.is_some() || avec_table) {
            dossiers.ajouter(&nom, chemin, numero, morceaux.is_none());
        }
        if let Some(morceaux) = morceaux {
            coupes.insert(chemin, morceaux);
        }
    }
    coupes
}

/// Fait une partie de chaque morceau d'un fichier. Le premier est le texte de la division, s'il
/// n'est pas déjà un chapitre.
fn en_parties(
    fichier: &Fichier,
    division: Option<usize>,
    morceaux: Vec<Morceau>,
) -> Vec<PartieTrouvee<'_>> {
    let en_partie = |morceau: Morceau| {
        let (rang, genre) = match morceau.debut {
            Some(debut) => (debut.rang, debut.genre),
            None => (usize::MAX, Partie::new(SortePartie::Division).genre),
        };
        PartieTrouvee {
            genre,
            texte: fichier,
            notes: None,
            division,
            rang,
            etendue: Some(morceau.etendue),
        }
    };
    morceaux.into_iter().map(en_partie).collect()
}

/// Cherche une partie déjà connue qui serait la même : choisir l'une des deux ferait
/// disparaître l'autre (FIC-5).
fn chercher_doublon(parties: &[PartieTrouvee], nouvelle: &PartieTrouvee) -> Option<Signalement> {
    let chemin = nouvelle.texte.chemin.as_str();
    let autre = parties.iter().find(|p| {
        // Dans un même fichier, des chapitres sans numéro sont différents.
        let distincts = p.texte.chemin == chemin && p.genre.numero.is_none();
        p.genre == nouvelle.genre && p.division == nouvelle.division && !distincts
    })?;
    let ligne = |partie: &PartieTrouvee| {
        let premiere = partie.lignes().first();
        premiere.map_or(1, |ligne| ligne.numero)
    };
    if autre.texte.chemin == chemin {
        let signalement = Signalement::bloquant("duplicate-chapter").avec("other", ligne(autre));
        return Some(signalement.dans(chemin, ligne(nouvelle)));
    }
    let signalement = doublon(chemin, &autre.texte.chemin);
    Some(match nouvelle.etendue {
        Some(_) => signalement.dans(chemin, ligne(nouvelle)),
        None => signalement.dans_fichier(chemin),
    })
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
        (None, [seule]) => *seule,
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

/// Propose le nom dont celui-ci est sans doute une faute de frappe : « chapitre 3 » pour
/// `chaptire 3.txt`.
fn proposer(nom: &Nom, convention: &Convention) -> Option<String> {
    // « notes chaptire 3 » : la faute est dans le nom du chapitre.
    let motifs = convention.fichiers_notes.iter();
    let des_notes = motifs.filter_map(|motif| Some((motif, motif.nom(nom)?)));
    for (motif, trouve) in des_notes {
        let partie = Nom::new(nom.case(&trouve, Case::Fichier)?);
        if let Some(propose) = proposer_partie(&partie, convention) {
            // Le motif d'un nom a perdu ses espaces : « notes » et « chapitre 3 » se touchent.
            let colle = motif.ecrire("", &format!(" {propose} "));
            return Some(colle.trim().to_string());
        }
    }
    proposer_partie(nom, convention)
}

fn proposer_partie(nom: &Nom, convention: &Convention) -> Option<String> {
    let simple = nom.simple();
    let chiffres = |c: char| c.is_ascii_digit();
    let nombre = simple.trim_matches(|c| !chiffres(c));
    // Un nom connu avec ce numéro à la place de `{n}`. Deux langues peuvent avoir le même.
    let mut ecrits: HashMap<String, String> = HashMap::new();
    for connu in &convention.noms_ecrits {
        let ecrit = if nombre.is_empty() {
            connu.clone()
        } else {
            connu.replace("{n}", nombre)
        };
        if !ecrit.contains('{') {
            let simple = Nom::new(&ecrit).simple().to_string();
            ecrits.entry(simple).or_insert(ecrit);
        }
    }
    let trouve = faute_probable(simple, ecrits.keys().map(String::as_str))?;
    ecrits.get(trouve).cloned()
}

/// Dit si un fichier s'appelle seulement « notes » : elles sont pour toutes les parties.
fn est_le_nom_des_notes(nom: &Nom, convention: &Convention) -> bool {
    let mut motifs = convention.titres_notes.iter();
    motifs.any(|motif| motif.cases().is_empty() && motif.nom(nom).is_some())
}

/// Dit si un fichier porte un de ces noms.
pub fn porte_un_nom(chemin: &str, motifs: &[Motif]) -> bool {
    correspond(&Nom::new(sans_extension(chemin)), motifs)
}

/// Dit si un document que Librifix ne sait pas lire est une partie du livre, ou ses notes,
/// sans qu'un `.txt` du même nom le remplace (FIC-22).
pub fn manquerait(document: &str, textes: &[Fichier], convention: &Convention) -> bool {
    let nom = Nom::new(sans_extension(document));
    let connu = |nom: &Nom| {
        reconnaitre(nom, convention).is_some() || numero_de_division(nom, convention).is_some()
    };
    let mut motifs = convention.fichiers_notes.iter();
    let des_notes = motifs.any(|motif| {
        let trouve = motif.nom(&nom);
        let partie = trouve.and_then(|trouve| nom.case(&trouve, Case::Fichier).map(Nom::new));
        partie.is_some_and(|partie| connu(&partie))
    });
    if !des_notes && !est_le_nom_des_notes(&nom, convention) && !connu(&nom) {
        return false;
    }
    // `originaux/chapitre 1.docx` est l'original de `chapitre1.txt`. `partie 2/chapitre 1.docx`
    // est un autre chapitre : seuls les dossiers qui sont des divisions comptent.
    let divisions = |chemin: &str| -> Vec<String> {
        let dossiers = std::iter::successors(dossier(chemin), |chemin| dossier(chemin));
        let noms = dossiers.map(|chemin| Nom::new(dernier(chemin)));
        noms.filter(|nom| numero_de_division(nom, convention).is_some())
            .map(|nom| nom.simple().to_string())
            .collect()
    };
    !textes.iter().any(|texte| {
        let autre = Nom::new(sans_extension(&texte.chemin));
        autre.simple() == nom.simple() && divisions(&texte.chemin) == divisions(document)
    })
}

/// Rend le nom d'un fichier, ou celui que l'utilisateur lui a donné.
fn nom_de(chemin: &str, convention: &Convention) -> Nom {
    let donne = convention.reponses.nom_donne(chemin);
    Nom::new(donne.unwrap_or_else(|| sans_extension(chemin)))
}

impl PartieTrouvee<'_> {
    /// Rend ses lignes : tout le fichier, ou un morceau.
    pub fn lignes(&self) -> &[Ligne] {
        let lignes = &self.texte.lignes;
        let morceau = self.etendue.clone().and_then(|etendue| lignes.get(etendue));
        morceau.unwrap_or(lignes)
    }

    /// Crée la partie du livre, encore vide.
    pub fn creer(&self) -> Partie {
        let mut partie = Partie::new(SortePartie::Autre);
        partie.genre = self.genre.clone();
        partie
    }
}
