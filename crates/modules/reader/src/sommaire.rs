//! La table des matières de l'auteur : elle dit où sont les titres, et leur niveau.
//!
//! Chaque ligne est comparée aux titres des parties, puis aux lignes du texte. Rien n'est
//! inventé : une ligne introuvable est signalée, et le texte reste tel quel. La table
//! elle-même n'entre pas dans le livre, `epub` en fabrique une.

use std::collections::{BTreeMap, BTreeSet};

use librifix_contrat::livre::{Genre, SortePartie};
use librifix_contrat::signalement::Signalement;
use librifix_motifs::Case;
use librifix_motifs::noms::Nom;

use crate::convention::Convention;
use crate::decoupe;
use crate::divisions::{self, Noeud};
use crate::dossiers::{Dossiers, dernier, sans_txt};
use crate::fichiers::reconnaitre;
use crate::lignes::Ligne;
use crate::texte::{analyser, extrait, visible};

/// Le niveau le plus bas d'un titre, comme en HTML.
const NIVEAU_MAX: u8 = 6;

/// Ce qui sépare le nom d'une partie de son titre : « Chapitre 3 : Enfance ».
pub const SEPARATEURS: [&str; 5] = [":", "—", "–", " - ", ". "];

/// Le début d'une clé qui nomme une partie. Aucun texte simplifié ne garde ce signe.
const GENRE: char = '#';

/// Une partie du livre, telle que la table peut la citer.
pub struct Partie<'a> {
    pub fichier: &'a str,
    pub genre: &'a Genre,
    pub titre: &'a [Ligne],
    pub corps: &'a [Ligne],
    /// Le dossier où elle se trouve, s'il est une division.
    pub division: Option<usize>,
}

/// Ce que la table annonce : pour chaque partie, le niveau des lignes qui sont des titres,
/// par numéro de ligne.
pub type Annonces = Vec<BTreeMap<u32, u8>>;

/// Ce que la table des matières apprend.
pub struct Table {
    pub annonces: Annonces,
    /// Les divisions et les parties citées, dans l'ordre de la table.
    pub plan: Vec<Noeud>,
    /// Les titres que l'utilisateur a choisi de prendre dans la table, par partie.
    pub titres: Vec<(usize, String)>,
}

/// Une division des dossiers, telle que la table peut la citer.
struct Connue {
    parent: Option<usize>,
    /// Son nom : « partie 1 » pour `partie1/`.
    nom: Option<String>,
    /// Les façons d'écrire son titre, s'il est dans `partie1.txt`.
    titres: BTreeSet<String>,
    citee: bool,
}

/// Où l'on se trouve dans la table.
struct Portee {
    retrait: usize,
    /// Vrai si les parties de cette division ne sont pas en retrait sous elle.
    plate: bool,
    /// Le dossier qui lui correspond, si on le connaît déjà.
    division: Option<usize>,
}

/// Une ligne de la table.
struct Entree<'a> {
    ligne: &'a Ligne,
    /// Son texte, sans le numéro de page.
    texte: String,
    /// Les façons de l'écrire, pour la comparer.
    cles: BTreeSet<String>,
    /// La profondeur de sa numérotation : 2 pour « 1.3 », 0 sans numéro.
    profondeur: usize,
}

/// Un titre de la table retrouvé dans un texte.
struct Trouve {
    partie: usize,
    /// Le numéro de la ligne du texte.
    numero: u32,
    /// Le retrait par rapport à la ligne de sa partie, dans la table.
    decalage: usize,
    profondeur: usize,
}

/// Lit la table des matières et retrouve ses titres dans le livre.
pub fn lire(
    fichier: &str,
    lignes: &[Ligne],
    parties: &[Partie],
    dossiers: &Dossiers,
    convention: &Convention,
) -> (Table, Vec<Signalement>) {
    let mut recherche = Recherche {
        convention,
        parties,
        cles_des_parties: parties
            .iter()
            .map(|partie| cles_de_partie(partie, convention))
            .collect(),
        citees: vec![false; parties.len()],
        courante: None,
        suivante: 0,
        trouves: Vec::new(),
        retrait: 0,
        dossiers,
        connues: relever_divisions(parties, dossiers, convention),
        portees: Vec::new(),
    };
    let entrees = lire_entrees(lignes, convention);
    let confirmees = convention
        .reponses
        .lignes("maybe-division", fichier, "is-division");
    let confirmee = |entree: &Entree| confirmees.contains(&entree.ligne.numero);
    let mut comprises: Vec<(usize, divisions::Ligne)> = Vec::new();
    // Une ligne inconnue est peut-être une division : on ne le sait qu'en lisant la suite.
    let mut inconnues = Vec::new();
    for (i, entree) in entrees.iter().enumerate() {
        let retrait = entree.ligne.retrait;
        // Sous un chapitre, « Section 1 » est un de ses titres. Ailleurs, c'est une division,
        // même si le chapitre d'avant contient les mêmes mots.
        let dans_une_partie = recherche.courante.is_some() && retrait > recherche.retrait;
        let dessous = entrees
            .get(i + 1)
            .map_or(0, |suivante| suivante.ligne.retrait);
        if !dans_une_partie {
            recherche.sortir(retrait);
            let homonyme = recherche.a_un_homonyme(&entrees, i);
            let connue = recherche.placer_division(entree, homonyme);
            let nommee = est_une_division(&entree.texte, convention) || confirmee(entree);
            if connue.is_some() || nommee || homonyme && dessous > retrait {
                recherche.entrer(retrait, dessous <= retrait, connue);
                let signalement = Signalement::a_verifier("empty-division");
                inconnues.push((i, signalement, connue));
                comprises.push((retrait, divisions::Ligne::Autre));
                continue;
            }
        }
        if let Some(ligne) = recherche.placer(entree) {
            comprises.push((retrait, ligne));
            continue;
        }
        comprises.push((retrait, divisions::Ligne::Autre));
        let signalement = match recherche.courante {
            Some(partie) if retrait > recherche.retrait => {
                Signalement::a_verifier("contents-title-missing")
                    .avec("part", parties[partie].fichier)
            }
            _ if cite_une_partie(entree) => Signalement::a_verifier("contents-part-missing"),
            _ => Signalement::a_verifier("contents-line-unknown"),
        };
        inconnues.push((i, signalement, None));
        // Ce qui est en retrait sous une ligne inconnue lui appartient : le chercher dans la
        // partie d'avant serait une erreur.
        if dessous > retrait && retrait <= recherche.retrait {
            recherche.entrer(retrait, false, None);
        }
    }

    let mut signalements = Vec::new();
    let mut introuvables = BTreeSet::new();
    for (i, signalement, connue) in inconnues {
        let entree = &entrees[i];
        let nommee = est_une_division(&entree.texte, convention) || confirmee(entree);
        let (dessous, chapitre_apres) = regarder_dessous(&comprises, i, parties);
        // Un dossier dit déjà ce que contient sa division, même si la table l'oublie.
        let avec_contenu = connue.is_some_and(|d| !dossiers.divisions[d].sans_contenu);
        if avec_contenu || dessous || (nommee || connue.is_some()) && chapitre_apres {
            comprises[i].1 = divisions::Ligne::Division(entree.texte.clone(), connue);
            continue;
        }
        introuvables.insert(i);
        // Sans nom connu ni retrait, un chapitre juste après ne suffit pas pour décider.
        let signalement = if signalement.code == "contents-line-unknown" && chapitre_apres {
            Signalement::a_verifier("maybe-division")
        } else {
            signalement
        };
        let signalement = signalement.avec("text", entree.texte.as_str());
        signalements.push(signalement.dans(fichier, entree.ligne.numero));
    }
    for (i, (entree, (_, comprise))) in entrees.iter().zip(&comprises).enumerate() {
        let (effet, partie) = match comprise {
            divisions::Ligne::Partie(partie) => ("partie", Some(parties[*partie].fichier)),
            divisions::Ligne::Division(_, dossier) => {
                let dossier = dossier.map(|d| dossiers.divisions[d].chemin.as_str());
                ("division", dossier)
            }
            divisions::Ligne::Autre if introuvables.contains(&i) => ("introuvable", None),
            divisions::Ligne::Autre => ("titre", None),
        };
        let (ligne, texte) = (entree.ligne.numero, extrait(&entree.texte));
        tracing::debug!(
            fichier,
            ligne,
            texte,
            effet,
            partie,
            "ligne de la table lue"
        );
    }
    let retrouvees = entrees.len() - signalements.len();
    let appartient = |partie: usize, dossier: Option<usize>, premiere: Option<usize>| {
        // Sans dossier, seuls les chapitres suivent une division : un épilogue ou une annexe
        // vient après elle.
        let chapitre = parties[partie].genre.sorte == SortePartie::Chapitre;
        let division = parties[partie].division;
        match dossier.filter(|d| !dossiers.divisions[*d].sans_contenu) {
            Some(d) => dossiers.remonter(division).any(|m| m == d),
            None => {
                let meme = premiere.is_none_or(|p| parties[p].division == division);
                chapitre || division.is_some() && meme
            }
        }
    };
    let plan = divisions::ranger(&comprises, appartient);

    let bilan = Signalement::info("contents-read")
        .avec("found", retrouvees)
        .avec("total", entrees.len());
    signalements.push(bilan.dans_fichier(fichier));
    signalements.extend(recherche.chapitres_oublies(fichier));
    let annonces = recherche.annoncer();
    let table = Table {
        annonces,
        plan,
        titres: Vec::new(),
    };
    (table, signalements)
}

struct Recherche<'a> {
    convention: &'a Convention,
    parties: &'a [Partie<'a>],
    cles_des_parties: Vec<BTreeSet<String>>,
    /// Les parties déjà trouvées dans la table.
    citees: Vec<bool>,
    /// La dernière partie trouvée, et le retrait de sa ligne dans la table.
    courante: Option<usize>,
    retrait: usize,
    /// La partie qu'on attend ensuite.
    suivante: usize,
    trouves: Vec<Trouve>,
    dossiers: &'a Dossiers,
    connues: Vec<Connue>,
    /// Les divisions ouvertes, de la plus grande à la plus petite.
    portees: Vec<Portee>,
}

impl Recherche<'_> {
    /// Entre dans une division ou une partie inconnue : aucune partie n'est en cours.
    fn entrer(&mut self, retrait: usize, plate: bool, division: Option<usize>) {
        self.courante = None;
        self.retrait = retrait;
        self.portees.push(Portee {
            retrait,
            plate,
            division,
        });
    }

    /// Sort des divisions qui sont finies à ce retrait.
    fn sortir(&mut self, retrait: usize) {
        let finie = |p: &mut Portee| retrait < p.retrait || retrait == p.retrait && !p.plate;
        while self.portees.pop_if(finie).is_some() {}
    }

    /// Dit si le titre de cette ligne revient plus bas pour un chapitre : elle est alors celle
    /// de la division qui le contient, et qui porte le même titre.
    fn a_un_homonyme(&self, entrees: &[Entree], i: usize) -> bool {
        let entree = &entrees[i];
        let meme = |cles: &BTreeSet<String>| !cles.is_disjoint(&entree.cles);
        // « Chapitre 1 : Enfance » dit déjà ce qu'elle est.
        if cite_une_partie(entree) {
            return false;
        }
        let homonymes: Vec<usize> = (0..self.parties.len())
            .filter(|p| !self.citees[*p] && meme(&self.cles_des_parties[*p]))
            .collect();
        // Le chapitre peut avoir un intertitre du même nom : ce serait lui, plus bas.
        let intertitre = homonymes.iter().any(|p| {
            let mut corps = self.parties[*p].corps.iter();
            corps.any(|ligne| meme(&cles(&texte_du_titre(ligne, self.convention))))
        });
        if homonymes.is_empty() || intertitre {
            return false;
        }
        let retrait = entree.ligne.retrait;
        let suite = &entrees[i + 1..];
        let dessous = suite.iter().take_while(|e| e.ligne.retrait > retrait);
        if dessous.clone().next().is_some() {
            return dessous.into_iter().any(|e| meme(&e.cles));
        }
        // La division où la table en est attend encore ce chapitre : c'est lui.
        let ici = self.portees.last().and_then(|portee| portee.division);
        let mut divisions = homonymes.iter().map(|p| self.parties[*p].division);
        if ici.is_some() && divisions.any(|division| division == ici) {
            return false;
        }
        // Sans retrait, chaque chapitre de ce nom doit garder une ligne pour lui.
        suite.iter().filter(|e| meme(&e.cles)).count() >= homonymes.len()
    }

    /// Cherche le dossier que nomme une ligne : par son nom, « Partie I » pour `partie1/`, ou
    /// par le titre écrit dans `partie1.txt`.
    fn placer_division(&mut self, entree: &Entree, homonyme: bool) -> Option<usize> {
        let nom = nom_de_division(&entree.texte, self.convention);
        // « La guerre » peut être une partie et son premier chapitre. Citée une seule fois,
        // c'est le chapitre.
        let citee_ailleurs = || {
            let cles = self.cles_des_parties.iter().zip(&self.citees);
            cles.filter(|(_, citee)| !**citee)
                .any(|(cles, _)| !cles.is_disjoint(&entree.cles))
        };
        let par_titre = nom.is_some() || homonyme || !citee_ailleurs();
        let convient = |connue: &Connue| {
            let meme_nom = nom.is_some() && connue.nom == nom;
            !connue.citee && (meme_nom || par_titre && !connue.titres.is_disjoint(&entree.cles))
        };
        let ici = self.portees.last().and_then(|portee| portee.division);
        let mut trouvees = (0..self.connues.len()).filter(|d| convient(&self.connues[*d]));
        // `partie1` de ce livre avant celle d'un autre.
        let trouvee = trouvees
            .clone()
            .find(|d| self.connues[*d].parent == ici)
            .or_else(|| trouvees.next())?;
        self.connues[trouvee].citee = true;
        Some(trouvee)
    }

    /// Dit si une partie n'est pas là où la table en est : « Introduction », sous « Partie 1 »,
    /// est celle de cette partie, pas celle du livre.
    fn est_hors_portee(&self, partie: usize) -> bool {
        let division = self.parties[partie].division;
        match self.portees.last() {
            None => division.is_some(),
            Some(portee) => portee
                .division
                .is_some_and(|d| !self.dossiers.remonter(division).any(|m| m == d)),
        }
    }

    /// Cherche à quoi correspond une ligne de la table. Rend `None` si elle est introuvable.
    fn placer(&mut self, entree: &Entree) -> Option<divisions::Ligne> {
        // Une ligne plus en retrait que sa partie est d'abord un titre de cette partie : une
        // « Conclusion » à la fin du chapitre 3 n'est pas la conclusion du livre.
        let en_retrait = entree.ligne.retrait > self.retrait;
        if en_retrait && self.placer_dans_le_texte(entree) {
            return Some(divisions::Ligne::Autre);
        }
        if let Some(partie) = self.placer_partie(entree) {
            return Some(divisions::Ligne::Partie(partie));
        }
        let trouve = self.placer_dans_le_texte(entree);
        trouve.then_some(divisions::Ligne::Autre)
    }

    fn placer_partie(&mut self, entree: &Entree) -> Option<usize> {
        let depuis = self.suivante.min(self.parties.len());
        // Deux parties peuvent avoir le même titre : celle qui suit passe d'abord.
        let ordre = (depuis..self.parties.len()).chain(0..depuis);
        let mut possibles = ordre
            .filter(|partie| !self.citees[*partie])
            .filter(|partie| !self.cles_des_parties[*partie].is_disjoint(&entree.cles));
        let partie = possibles
            .clone()
            .find(|partie| !self.est_hors_portee(*partie))
            .or_else(|| possibles.next())?;
        self.citees[partie] = true;
        self.courante = Some(partie);
        self.suivante = partie + 1;
        self.retrait = entree.ligne.retrait;
        Some(partie)
    }

    fn placer_dans_le_texte(&mut self, entree: &Entree) -> bool {
        let Some(partie) = self.courante else {
            return false;
        };
        let deja: BTreeSet<u32> = self
            .trouves
            .iter()
            .filter(|trouve| trouve.partie == partie)
            .map(|trouve| trouve.numero)
            .collect();
        let derniere = deja.last().copied().unwrap_or(0);
        let corps = self.parties[partie].corps;
        let correspond = |ligne: &&Ligne| {
            !ligne.est_vide()
                && !deja.contains(&ligne.numero)
                && !cles(&texte_du_titre(ligne, self.convention)).is_disjoint(&entree.cles)
        };
        // Les titres se suivent dans la table comme dans le texte.
        let apres = corps.iter().filter(|ligne| ligne.numero > derniere);
        let avant = corps.iter().filter(|ligne| ligne.numero < derniere);
        let Some(ligne) = apres.chain(avant).find(correspond) else {
            return false;
        };
        self.trouves.push(Trouve {
            partie,
            numero: ligne.numero,
            decalage: entree.ligne.retrait.saturating_sub(self.retrait),
            profondeur: entree.profondeur,
        });
        true
    }

    /// Un chapitre absent de la table est sans doute un oubli. Une dédicace, non.
    fn chapitres_oublies(&self, table: &str) -> Vec<Signalement> {
        let est_un_chapitre = |partie: &Partie| partie.genre.sorte == SortePartie::Chapitre;
        let chapitres = || self.parties.iter().zip(&self.citees);
        if !chapitres().any(|(partie, citee)| *citee && est_un_chapitre(partie)) {
            return Vec::new();
        }
        chapitres()
            .filter(|(partie, citee)| !**citee && est_un_chapitre(partie))
            .map(|(partie, _)| {
                Signalement::a_verifier("not-in-contents")
                    .avec("contents", table)
                    .dans_fichier(partie.fichier)
            })
            .collect()
    }

    /// Donne un niveau à chaque titre trouvé.
    fn annoncer(self) -> Annonces {
        // Le retrait compte à partir de la partie. Comme dans le texte, le nombre d'espaces
        // est libre : seul l'ordre des retraits donne le niveau.
        let decalages: BTreeSet<usize> = self
            .trouves
            .iter()
            .map(|trouve| trouve.decalage)
            .filter(|decalage| *decalage > 0)
            .collect();
        let mut annonces = vec![BTreeMap::new(); self.parties.len()];
        for trouve in self.trouves {
            let niveau = if decalages.is_empty() {
                // Une table sans aucun retrait peut encore numéroter : « 1.2.1 ».
                trouve.profondeur.max(2)
            } else {
                2 + decalages.range(1..trouve.decalage.max(1)).count()
            };
            let niveau = u8::try_from(niveau).unwrap_or(NIVEAU_MAX).min(NIVEAU_MAX);
            annonces[trouve.partie].insert(trouve.numero, niveau);
        }
        annonces
    }
}

/// Prépare les divisions des dossiers, pour les retrouver dans la table.
fn relever_divisions(
    parties: &[Partie],
    dossiers: &Dossiers,
    convention: &Convention,
) -> Vec<Connue> {
    let mut connues: Vec<Connue> = dossiers
        .divisions
        .iter()
        .map(|division| Connue {
            parent: division.parent,
            nom: nom_de_division(sans_txt(dernier(&division.chemin)), convention),
            titres: BTreeSet::new(),
            citee: false,
        })
        .collect();
    let textes = parties
        .iter()
        .filter(|p| p.genre.sorte == SortePartie::Division);
    for (texte, d) in textes.filter_map(|texte| Some((texte, texte.division?))) {
        for ligne in texte.titre {
            let titre = texte_du_titre(ligne, convention);
            connues[d].titres.extend(cles_de_titre(&titre, convention));
        }
    }
    connues
}

/// Rend le nom d'une division sous une forme unique : « Partie I : La guerre » et `partie_01`
/// donnent `partie 1`. Rend `None` si ce n'en est pas une.
fn nom_de_division(texte: &str, convention: &Convention) -> Option<String> {
    let nommer = |texte: &str| {
        let nom = Nom::new(texte.trim());
        let mut motifs = convention.divisions.iter();
        let trouve = motifs.find_map(|motif| motif.nom(&nom))?;
        let Some(numero) = trouve.nombre(nom.simple()) else {
            return Some(nom.simple().to_string());
        };
        let mut mot = nom.simple().to_string();
        for (_, place) in trouve.cases.iter().rev() {
            mot.replace_range(place.clone(), "");
        }
        Some(format!("{mot} {numero}"))
    };
    let mut separateurs = SEPARATEURS.into_iter();
    nommer(texte).or_else(|| separateurs.find_map(|s| nommer(texte.split_once(s)?.0)))
}

/// Dit si la table et le texte d'une division donnent deux titres différents. « Partie 1 » n'en
/// est pas un : ce n'est qu'un nom.
pub fn titres_differents(table: &str, texte: &str, convention: &Convention) -> bool {
    let titre = |texte: &str| {
        if est_une_division(texte, convention) {
            let mut separateurs = SEPARATEURS.into_iter();
            separateurs.find_map(|s| Some(texte.split_once(s)?.1.to_string()))
        } else {
            Some(texte.to_string())
        }
    };
    match (titre(table), titre(texte)) {
        (Some(table), Some(texte)) => cles(&table).is_disjoint(&cles(&texte)),
        _ => false,
    }
}

/// Dit si une ligne porte un nom de division, comme « Partie II : La guerre ».
fn est_une_division(texte: &str, convention: &Convention) -> bool {
    let tete = SEPARATEURS
        .into_iter()
        .find_map(|separateur| texte.split_once(separateur));
    let porte = |texte: &str| {
        let nom = Nom::new(texte.trim());
        let mut motifs = convention.divisions.iter();
        motifs.any(|motif| motif.nom(&nom).is_some())
    };
    porte(texte) || tete.is_some_and(|(tete, _)| porte(tete))
}

/// Dit si une ligne nomme une partie, comme « Chapitre 5 ».
fn cite_une_partie(entree: &Entree) -> bool {
    entree.cles.iter().any(|cle| cle.starts_with(GENRE))
}

/// Regarde ce qui suit une ligne de la table : des parties en retrait dessous, et un chapitre
/// juste après, au même retrait.
fn regarder_dessous(
    lignes: &[(usize, divisions::Ligne)],
    i: usize,
    parties: &[Partie],
) -> (bool, bool) {
    let retrait = lignes[i].0;
    for (suivant, ligne) in &lignes[i + 1..] {
        let partie = match ligne {
            divisions::Ligne::Partie(partie) => Some(*partie),
            divisions::Ligne::Division(..) | divisions::Ligne::Autre => None,
        };
        if *suivant <= retrait {
            // L'introduction d'une partie, dans son dossier, compte comme un chapitre.
            let chapitre = partie.is_some_and(|p| {
                parties[p].genre.sorte == SortePartie::Chapitre || parties[p].division.is_some()
            });
            return (false, *suivant == retrait && chapitre);
        }
        if partie.is_some() {
            return (true, false);
        }
    }
    (false, false)
}

/// Lit les lignes de la table, sauf son propre titre.
fn lire_entrees<'a>(lignes: &'a [Ligne], convention: &Convention) -> Vec<Entree<'a>> {
    let mut ecrites = lignes.iter().filter(|ligne| !ligne.est_vide()).peekable();
    let est_son_titre = |ligne: &&Ligne| {
        let nom = Nom::new(&visible(&analyser(&ligne.texte, convention, 0)));
        let mut motifs = convention.table_des_matieres.iter();
        motifs.any(|motif| motif.nom(&nom).is_some())
    };
    ecrites.next_if(est_son_titre);
    ecrites
        .map(|ligne| {
            let texte = texte_du_titre(ligne, convention);
            let (sans_page, certain) = sans_page(&texte);
            let mut formes = cles_de_titre(sans_page, convention);
            if !certain {
                formes.extend(cles_de_titre(&texte, convention));
            }
            Entree {
                ligne,
                profondeur: numerotation(sans_page).map_or(0, |(profondeur, _)| profondeur),
                texte: if certain {
                    sans_page.to_string()
                } else {
                    texte.clone()
                },
                cles: formes,
            }
        })
        .collect()
}

/// Rend ce que verra le lecteur dans une ligne de titre, sans les `#`.
pub fn texte_du_titre(ligne: &Ligne, convention: &Convention) -> String {
    let texte = ligne.texte.as_str();
    let mut motifs = convention.intertitres.iter();
    let sans_signe = motifs.find_map(|(_, motif)| motif.ligne(texte)?.place(Case::Texte));
    let texte = match sans_signe {
        Some(place) => &texte[place],
        None => decoupe::sans_signe(texte, convention).unwrap_or(texte),
    };
    visible(&analyser(texte, convention, 0)).trim().to_string()
}

/// Rend les façons d'écrire une partie : son titre, et « Chapitre 3 » si elle a un numéro.
fn cles_de_partie(partie: &Partie, convention: &Convention) -> BTreeSet<String> {
    if partie.genre.sorte == SortePartie::Division {
        // Une division n'est pas un chapitre : la table la cite autrement.
        return BTreeSet::new();
    }
    let mut formes = BTreeSet::from([cle_du_genre(partie.genre)]);
    for titre in partie.titre {
        formes.extend(cles_de_titre(
            &texte_du_titre(titre, convention),
            convention,
        ));
    }
    formes
}

/// Rend les façons d'écrire un titre : « Chapitre 3 : Enfance » peut être cité par
/// « Chapitre 3 » ou par « Enfance ».
fn cles_de_titre(texte: &str, convention: &Convention) -> BTreeSet<String> {
    let mut formes = cles(texte);
    let genre = |texte: &str| reconnaitre(&Nom::new(texte.trim()), convention);
    if let Some((_, genre)) = genre(texte) {
        formes.insert(cle_du_genre(&genre));
    }
    for separateur in SEPARATEURS {
        let Some((nom, titre)) = texte.split_once(separateur) else {
            continue;
        };
        if let Some((_, genre)) = genre(nom) {
            formes.insert(cle_du_genre(&genre));
            formes.extend(cles(titre));
        } else if finit_par_une_lettre(nom) || est_une_division(nom, convention) {
            // « Annexe B » : la lettre distingue cette partie des autres.
            formes.extend(cles(nom));
            formes.extend(cles(titre));
        }
    }
    formes
}

/// Dit si un nom finit par une lettre seule, comme « Annexe B ».
fn finit_par_une_lettre(nom: &str) -> bool {
    let mut mots = nom.split_whitespace().rev();
    let seule = mots.next().is_some_and(|mot| {
        let mut lettres = mot.chars();
        lettres.next().is_some_and(char::is_uppercase) && lettres.next().is_none()
    });
    seule && mots.next().is_some()
}

/// Une clé pour « le chapitre 3 », dans n'importe quelle langue. Son premier signe évite de
/// la confondre avec un titre.
fn cle_du_genre(genre: &Genre) -> String {
    format!(
        "{GENRE}{:?} {:?} {:?}",
        genre.sorte, genre.numero, genre.nom
    )
}

/// Rend un texte simplifié, avec et sans sa numérotation : sans majuscules, accents, espaces
/// ni ponctuation, qui changent souvent entre la table et le texte.
fn cles(texte: &str) -> BTreeSet<String> {
    let sans_numero = numerotation(texte).map(|(_, suite)| suite);
    [Some(texte), sans_numero]
        .into_iter()
        .flatten()
        .map(|texte| {
            let nom = Nom::new(texte);
            let lettres = nom.simple().chars().filter(|c| c.is_alphanumeric());
            lettres.collect::<String>()
        })
        .filter(|cle| !cle.is_empty())
        .collect()
}

/// Sépare « 1.2 Les années » en sa profondeur, 2, et son texte.
fn numerotation(texte: &str) -> Option<(usize, &str)> {
    let (numero, suite) = texte.trim().split_once([' ', '\t', '\u{a0}'])?;
    let numero = numero.trim_end_matches(['.', ')', '-']);
    let nombres = numero.split('.');
    let juste = nombres
        .clone()
        .all(|n| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()));
    juste.then(|| (nombres.count(), suite))
}

/// Retire le numéro de page à la fin d'une ligne. Rend aussi si c'est certain : dans
/// « Chapitre 1 », le nombre n'est pas une page.
fn sans_page(texte: &str) -> (&str, bool) {
    let est_un_blanc = |c: char| c.is_whitespace() || matches!(c, '.' | '…' | '·' | '_');
    let texte = texte.trim_end_matches(est_un_blanc);
    let titre = texte.trim_end_matches(|c: char| c.is_ascii_digit());
    let titre = if titre.len() == texte.len() {
        // Les premières pages d'un livre sont souvent en chiffres romains : « xii ».
        texte.trim_end_matches(|c| "ivxlcdmIVXLCDM".contains(c))
    } else {
        titre
    };
    let court = titre.trim_end_matches(est_un_blanc);
    let blanc = &titre[court.len()..];
    // Des points de suite, une tabulation ou plusieurs espaces ne servent qu'à ça.
    let certain = ["\t", "…", "  ", "..", " .", "·", "_"]
        .iter()
        .any(|signe| blanc.contains(signe));
    let chiffres = texte[titre.len()..].starts_with(|c: char| c.is_ascii_digit());
    if court.is_empty() || !(certain || chiffres && !blanc.is_empty()) {
        return (texte, true);
    }
    (court, certain)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn txt_13_le_numero_de_page_est_retire() {
        for (texte, attendu) in [
            ("Enfance ........ 12", ("Enfance", true)),
            ("Enfance\t12", ("Enfance", true)),
            ("Enfance … 12", ("Enfance", true)),
            ("Préface   xii", ("Préface", true)),
            ("Enfance .....", ("Enfance", true)),
            ("Chapitre 1", ("Chapitre", false)),
            ("Le palais", ("Le palais", true)),
            ("Fini", ("Fini", true)),
            ("1984", ("1984", true)),
        ] {
            assert_eq!(sans_page(texte), attendu, "{texte}");
        }
    }

    #[test]
    fn txt_13_la_numerotation_est_separee() {
        assert_eq!(numerotation("1.2 Les années"), Some((2, "Les années")));
        assert_eq!(numerotation("3) Fin"), Some((1, "Fin")));
        assert_eq!(numerotation("1.2.10. Fin"), Some((3, "Fin")));
        assert_eq!(numerotation("L'année 1.2"), None);
    }

    #[test]
    fn txt_13_la_ponctuation_et_les_accents_ne_comptent_pas() {
        let memes = |a, b| !cles(a).is_disjoint(&cles(b));
        assert!(memes("Les années d’école", "LES ANNEES D'ECOLE"));
        assert!(memes("1.2 Que faire ?", "Que faire"));
        assert!(!memes("Que faire", "Que faire demain"));
        assert!(!memes("…", "—"));
    }
}
