//! Répartir des notes entre plusieurs parties (NOT-12) : celles de `notes partie 1.txt`, de
//! `notes.txt`, ou de la fin d'une partie coupée en chapitres.
//!
//! Chaque note va dans le texte qui l'appelle. Si les numéros repartent à 1, il faut savoir de
//! quel chapitre on parle : dans le doute, rien n'est réparti, car un lien vers la mauvaise
//! note ne se verrait pas.

use std::collections::{BTreeMap, BTreeSet, HashSet};

use librifix_contrat::livre::{Genre, SortePartie};
use librifix_contrat::signalement::Signalement;
use librifix_motifs::noms::Nom;

use crate::convention::Convention;
use crate::decoupe::{Debut, debut_de_chapitre, nommer};
use crate::dossiers::{Dossiers, numero_de_division};
use crate::fichiers::reconnaitre;
use crate::fin_de_texte::{est_un_titre_de_notes, est_un_trait};
use crate::lignes::Ligne;
use crate::notes::{self, Decision, Note, Notes};
use crate::sommaire::{SEPARATEURS, texte_du_titre};
use crate::texte::{Appel, analyser, extrait, relever};

/// Une partie qui peut recevoir des notes.
pub struct Membre<'a> {
    /// Sa place parmi toutes les parties.
    pub place: usize,
    pub genre: &'a Genre,
    pub division: Option<usize>,
    pub titre: &'a [Ligne],
    pub corps: &'a [Ligne],
}

/// Des notes à répartir.
pub struct Source<'a> {
    pub fichier: &'a str,
    pub lignes: Vec<Ligne>,
    /// La division à qui sont ces notes, ou `None` pour tout le livre.
    pub division: Option<usize>,
}

/// Des notes réparties, et ce qu'il faut en dire.
pub struct Partagees {
    /// Les notes de chaque partie, par place.
    pub notes: BTreeMap<usize, Notes>,
    pub signalements: Vec<Signalement>,
}

/// Les notes de chaque partie, sans leur titre.
type Reparties = BTreeMap<usize, Vec<Note>>;

/// Répartit des notes. Échoue avec ce qui l'empêche : rien n'est alors réparti.
pub fn repartir(
    source: &Source,
    membres: &[Membre],
    dossiers: &Dossiers,
    convention: &Convention,
) -> Result<Partagees, Vec<Signalement>> {
    let partage = Partage {
        source,
        dossiers,
        convention,
    };
    let (titre, sections) = partage.decouper(membres);
    let nombre: usize = sections.iter().map(|section| section.notes.len()).sum();
    if nombre == 0 {
        let signalement = Signalement::bloquant("no-note-found");
        return Err(vec![signalement.dans_fichier(source.fichier)]);
    }

    let mut signalements = Vec::new();
    if titre.len() > 1 {
        let signalement = Signalement::a_verifier("text-before-notes");
        signalements.push(signalement.dans(source.fichier, titre[0].numero));
    }
    let mut reparties = Reparties::new();
    // Une division nommée dans les notes, comme « Partie 2 », y sépare des livres distincts.
    let divisions: BTreeSet<Option<usize>> = sections.iter().map(|s| s.division).collect();
    for division in divisions {
        let sections: Vec<&Section> = sections
            .iter()
            .filter(|section| section.division == division && !section.notes.is_empty())
            .collect();
        let dedans = |membre: &&Membre| {
            division.is_none_or(|d| dossiers.remonter(membre.division).any(|m| m == d))
        };
        let membres: Vec<&Membre> = membres.iter().filter(dedans).collect();
        let (methode, trouvees) = if sections.iter().any(|section| section.cible.is_some()) {
            ("titres", partage.par_titres(&sections, &membres)?)
        } else {
            let notes: Vec<&Note> = sections.iter().flat_map(|section| &section.notes).collect();
            let mut vus = HashSet::new();
            if notes.iter().all(|note| vus.insert(note.marque.as_str())) {
                let trouvees = partage.par_numeros(&notes, &membres, &mut signalements)?;
                ("numéros", trouvees)
            } else {
                let trouvees = partage.par_retours(&notes, &membres, &mut signalements)?;
                ("retours à 1", trouvees)
            }
        };
        tracing::debug!(
            fichier = source.fichier,
            methode,
            parties = trouvees.len(),
            "notes réparties"
        );
        reparties.extend(trouvees);
    }
    if reparties.len() > 1 {
        let signalement = Signalement::info("notes-shared")
            .avec("count", nombre)
            .avec("parts", reparties.len());
        signalements.push(signalement.dans_fichier(source.fichier));
    }
    let avec_titre = |(place, notes)| {
        let titre = titre.clone();
        (place, Notes { titre, notes })
    };
    Ok(Partagees {
        notes: reparties.into_iter().map(avec_titre).collect(),
        signalements,
    })
}

/// Ce qu'une ligne annonce au-dessus de notes.
#[derive(Debug, Clone, PartialEq)]
pub enum Entete {
    /// « Partie 2 », avec son nom simplifié et son numéro.
    Division(String, Option<u32>),
    /// « Chapitre 2 », ou le titre d'un chapitre sans numéro.
    Partie(Genre),
}

/// Reconnaît « Chapitre 2 », « Partie II » ou « Notes du chapitre 2 ».
pub fn entete(ligne: &Ligne, convention: &Convention) -> Option<Entete> {
    if let Some(debut) = debut_de_chapitre(&ligne.texte, convention) {
        return Some(Entete::Partie(debut.genre));
    }
    let texte = texte_du_titre(ligne, convention);
    let chapitre = |debut: &Debut| debut.nu || debut.genre.sorte == SortePartie::Chapitre;
    if let Some(debut) = nommer(&texte, convention).filter(chapitre) {
        return Some(Entete::Partie(debut.genre));
    }
    let division = |nom: &str| {
        let nom = Nom::new(nom.trim());
        let numero = numero_de_division(&nom, convention)?;
        Some(Entete::Division(nom.simple().to_string(), numero))
    };
    let mut separateurs = SEPARATEURS.iter();
    let trouvee =
        division(&texte).or_else(|| separateurs.find_map(|s| division(texte.split_once(s)?.0)));
    if trouvee.is_some() || !est_un_titre_de_notes(ligne, convention) {
        return trouvee;
    }
    // Après « Notes », un ou deux petits mots : « du », « de la ».
    let mots: Vec<&str> = texte.split_whitespace().collect();
    (1..mots.len().min(4)).find_map(|debut| {
        let nom = mots[debut..].join(" ");
        let partie = reconnaitre(&Nom::new(&nom), convention)
            .filter(|(_, genre)| genre.sorte != SortePartie::Autre)
            .map(|(_, genre)| Entete::Partie(genre));
        partie.or_else(|| division(&nom))
    })
}

/// Rend un titre sans signe, majuscules, accents ni espaces, pour le comparer.
pub fn titre_simple(ligne: &Ligne, convention: &Convention) -> String {
    let texte = texte_du_titre(ligne, convention);
    Nom::new(&texte).simple().to_string()
}

/// Des notes qui se suivent, sous le même titre.
struct Section {
    division: Option<usize>,
    /// Le chapitre nommé au-dessus, et la ligne qui le nomme.
    cible: Option<(Cible, Ligne)>,
    notes: Vec<Note>,
}

#[derive(Clone)]
enum Cible {
    Genre(Genre),
    /// Un titre de chapitre, simplifié.
    Titre(String),
    /// Une division que le livre n'a pas, ou qu'il a plusieurs fois.
    Inconnue,
}

struct Partage<'a> {
    source: &'a Source<'a>,
    dossiers: &'a Dossiers,
    convention: &'a Convention,
}

impl Partage<'_> {
    /// Sépare le titre des notes, puis leurs sections.
    fn decouper(&self, membres: &[Membre]) -> (Vec<Ligne>, Vec<Section>) {
        let lignes = &self.source.lignes;
        let premier = lignes.iter().position(|ligne| !ligne.est_vide());
        let mut titre = Vec::new();
        let mut sections = Vec::new();
        let mut division = None;
        let mut cible = None;
        let mut en_cours: Vec<Ligne> = Vec::new();
        let mut finir = |en_cours: &mut Vec<Ligne>, division, cible| {
            let lues = notes::lire(en_cours, self.convention);
            en_cours.clear();
            let sans_trait = |ligne: &Ligne| !est_un_trait(&ligne.texte, self.convention);
            titre.extend(lues.titre.into_iter().filter(sans_trait));
            sections.push(Section {
                division,
                cible,
                notes: lues.notes,
            });
        };
        for (i, ligne) in lignes.iter().enumerate() {
            let trouvee = self.annonce(i, membres);
            // « Notes de la partie 1 », tout en haut des notes de cette partie, est leur titre.
            let est_le_titre = Some(i) == premier
                && est_un_titre_de_notes(ligne, self.convention)
                && match &trouvee {
                    Some(Annonce::Division(d)) => *d == self.source.division,
                    Some(Annonce::Cible(_)) => false,
                    None => true,
                };
            match trouvee {
                Some(annonce) if !est_le_titre => {
                    finir(&mut en_cours, division, cible.take());
                    match annonce {
                        Annonce::Division(nouvelle) => division = nouvelle,
                        Annonce::Cible(nouvelle) => cible = Some((nouvelle, ligne.clone())),
                    }
                }
                _ => en_cours.push(ligne.clone()),
            }
        }
        finir(&mut en_cours, division, cible);
        (titre, sections)
    }

    /// Dit si une ligne annonce les notes d'une partie : une note ou une autre annonce la suit.
    fn annonce(&self, i: usize, membres: &[Membre]) -> Option<Annonce> {
        let lignes = &self.source.lignes;
        let ligne = &lignes[i];
        if ligne.est_vide() || notes::debut(ligne, self.convention).is_some() {
            return None;
        }
        let texte = |ligne: &Ligne| titre_simple(ligne, self.convention);
        let annonce = match entete(ligne, self.convention) {
            Some(Entete::Partie(genre)) if est_precis(&genre) => {
                Annonce::Cible(Cible::Genre(genre))
            }
            Some(Entete::Division(nom, numero)) => {
                let trouvee = self.dossiers.chercher(&nom, numero, self.source.division);
                match trouvee {
                    Some(_) => Annonce::Division(trouvee),
                    None => Annonce::Cible(Cible::Inconnue),
                }
            }
            // « Enfance », le titre d'un chapitre.
            _ => {
                let titre = texte(ligne);
                let mut titres = membres.iter().flat_map(|membre| membre.titre);
                if titre.is_empty() || !titres.any(|t| texte(t) == titre) {
                    return None;
                }
                Annonce::Cible(Cible::Titre(titre))
            }
        };
        let mut suite = lignes[i + 1..].iter();
        let ecrite = |l: &Ligne| !l.est_vide() && !est_un_trait(&l.texte, self.convention);
        let suivante = suite.position(ecrite)? + i + 1;
        let mene_aux_notes = notes::debut(&lignes[suivante], self.convention).is_some()
            || self.annonce(suivante, membres).is_some();
        mene_aux_notes.then_some(annonce)
    }

    /// Chaque section nomme son chapitre.
    fn par_titres(
        &self,
        sections: &[&Section],
        membres: &[&Membre],
    ) -> Result<Reparties, Vec<Signalement>> {
        let texte = |ligne: &Ligne| titre_simple(ligne, self.convention);
        let convient = |membre: &Membre, cible: &Cible| match cible {
            Cible::Genre(genre) => membre.genre == genre,
            Cible::Titre(titre) => membre.titre.iter().any(|ligne| texte(ligne) == *titre),
            Cible::Inconnue => false,
        };
        let mut reparties = Reparties::new();
        let mut defauts = Vec::new();
        for section in sections {
            let Some((cible, ligne)) = &section.cible else {
                // Des notes sans chapitre, avant celles qui en ont un.
                defauts.push(self.refus(&section.notes[0]));
                continue;
            };
            let possibles = membres.iter().filter(|membre| convient(membre, cible));
            let possibles: Vec<&&Membre> = possibles.collect();
            // « Chapitre 1 » peut désigner celui de chaque partie : ils sont pris dans l'ordre,
            // s'il y a autant de sections que de chapitres.
            let memes = sections.iter().filter(|autre| {
                let cible = autre.cible.as_ref().map(|(cible, _)| cible);
                cible.is_some_and(|cible| possibles.iter().any(|m| convient(m, cible)))
            });
            let rang = memes
                .clone()
                .take_while(|autre| !std::ptr::eq(**autre, *section));
            let (nombre, rang) = (memes.clone().count(), rang.count());
            let trouve = possibles.get(rang).filter(|_| nombre == possibles.len());
            match trouve {
                Some(membre) => {
                    reparties.insert(membre.place, section.notes.clone());
                }
                None => {
                    let signalement = Signalement::bloquant("notes-section-unknown")
                        .avec("text", extrait(&ligne.texte))
                        .avec("parts", possibles.len());
                    defauts.push(signalement.dans(self.source.fichier, ligne.numero));
                }
            }
        }
        if defauts.is_empty() {
            Ok(reparties)
        } else {
            Err(defauts)
        }
    }

    /// Chaque numéro n'existe qu'une fois : la note va dans le texte qui l'appelle.
    fn par_numeros(
        &self,
        notes: &[&Note],
        membres: &[&Membre],
        signalements: &mut Vec<Signalement>,
    ) -> Result<Reparties, Vec<Signalement>> {
        let appels: Vec<Vec<Appel>> = membres.iter().map(|m| self.appels(m)).collect();
        let places = (0..notes.len()).map(|n| n.to_string());
        let marques = notes.iter().map(|note| note.marque.clone());
        let ids: Vec<(String, String)> = marques.zip(places).collect();
        let tous: Vec<&Appel> = appels.iter().flatten().collect();
        let mut decisions =
            notes::decider(&tous, &ids, self.convention.appels_en_ordre).into_iter();

        // Pour chaque note, les membres qui l'appellent, dans l'ordre du livre.
        let mut appelants: Vec<Vec<usize>> = vec![Vec::new(); notes.len()];
        for (membre, appels) in appels.iter().enumerate() {
            let liees = decisions.by_ref().take(appels.len());
            let liees = liees.filter_map(|decision| match decision {
                Decision::Lier(place) => place.parse::<usize>().ok(),
                Decision::Repete(_) | Decision::TropTot | Decision::SansNote => None,
            });
            for (rang, note) in liees.enumerate() {
                // Un chapitre qui recommence à la première note a sans doute les siennes.
                let recommence = rang == 0 && note == 0 && !appelants[0].is_empty();
                if recommence && notes.len() > 1 {
                    return Err(vec![self.refus(notes[0])]);
                }
                if appelants[note].last() != Some(&membre) {
                    appelants[note].push(membre);
                }
            }
        }

        let texte_a_elle = membres.iter().position(|membre| {
            membre.genre.sorte == SortePartie::Division && membre.division == self.source.division
        });
        let Some(premier) = appelants.iter().flatten().next().copied().or(texte_a_elle) else {
            let signalement = Signalement::bloquant("notes-without-text");
            return Err(vec![signalement.dans_fichier(self.source.fichier)]);
        };
        let mut reparties = Reparties::new();
        // Une note jamais appelée reste avec celle qui la précède (NOT-5).
        let mut courant = premier;
        for (note, appelants) in notes.iter().zip(&appelants) {
            if let Some(dernier) = appelants.last() {
                courant = *dernier;
            }
            if appelants.len() > 1 {
                let signalement = Signalement::a_verifier("shared-note-copied")
                    .avec("note", note.marque.as_str())
                    .avec("parts", appelants.len());
                signalements.push(signalement.dans(self.source.fichier, note.numero_ligne));
            }
            let seul = [courant];
            let vers = if appelants.is_empty() {
                &seul[..]
            } else {
                appelants
            };
            for membre in vers {
                let place = membres[*membre].place;
                reparties.entry(place).or_default().push((*note).clone());
            }
        }
        Ok(reparties)
    }

    /// Les numéros repartent sans que rien ne dise où : chaque retour est le chapitre suivant,
    /// si toutes les notes et tous les appels correspondent.
    fn par_retours(
        &self,
        notes: &[&Note],
        membres: &[&Membre],
        signalements: &mut Vec<Signalement>,
    ) -> Result<Reparties, Vec<Signalement>> {
        let mut groupes: Vec<Vec<&Note>> = Vec::new();
        let mut dernier = None;
        for note in notes {
            let numero = note.marque.parse::<u64>().ok();
            // Le même numéro deux fois de suite est une note en double, sauf 1 (NOT-6).
            let repart = numero < dernier || numero == dernier && numero == Some(1);
            match groupes.last_mut() {
                Some(groupe) if !repart => groupe.push(note),
                _ => groupes.push(vec![note]),
            }
            dernier = numero;
        }
        let marques: HashSet<&str> = notes.iter().map(|note| note.marque.as_str()).collect();
        let appelees = membres.iter().filter_map(|membre| {
            let appels = self.appels(membre).into_iter().map(|appel| appel.marque);
            let appels: BTreeSet<String> =
                appels.filter(|m| marques.contains(m.as_str())).collect();
            (!appels.is_empty()).then_some((membre.place, appels))
        });
        let appelees: Vec<(usize, BTreeSet<String>)> = appelees.collect();
        let mut paires = groupes.iter().zip(&appelees);
        let correspond = paires.all(|(groupe, (_, appels))| {
            let notes: BTreeSet<String> = groupe.iter().map(|note| note.marque.clone()).collect();
            notes == *appels
        });
        if groupes.len() != appelees.len() || !correspond {
            return Err(vec![self.refus(notes[0])]);
        }
        let signalement =
            Signalement::a_verifier("notes-shared-by-order").avec("parts", groupes.len());
        signalements.push(signalement.dans(self.source.fichier, notes[0].numero_ligne));
        let par_place = appelees.iter().zip(groupes);
        let par_place =
            par_place.map(|((place, _), groupe)| (*place, groupe.into_iter().cloned().collect()));
        Ok(par_place.collect())
    }

    fn refus(&self, note: &Note) -> Signalement {
        let signalement = Signalement::bloquant("notes-not-shared");
        signalement.dans(self.source.fichier, note.numero_ligne)
    }

    /// Relève ce qui ressemble à un appel dans une partie, dans l'ordre du texte.
    fn appels(&self, membre: &Membre) -> Vec<Appel> {
        let mut appels = Vec::new();
        for ligne in membre.titre.iter().chain(membre.corps) {
            let morceaux = analyser(&ligne.texte, self.convention, ligne.numero);
            let mut trouves = Vec::new();
            relever(&morceaux, &mut trouves);
            appels.extend(trouves.into_iter().cloned());
        }
        appels
    }
}

/// Ce qu'une ligne annonce, une fois comparée au livre.
enum Annonce {
    Division(Option<usize>),
    Cible(Cible),
}

/// Un chapitre sans numéro ne se reconnaît qu'à son titre.
fn est_precis(genre: &Genre) -> bool {
    genre.sorte != SortePartie::Chapitre || genre.numero.is_some()
}
