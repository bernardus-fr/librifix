//! Croiser les dossiers et la table des matières (FIC-17).
//!
//! Le dossier décide de ce que contient une division. La table donne les titres, l'ordre, et
//! les divisions que les dossiers ne montrent pas. Chaque désaccord est rendu : ce fichier ne
//! tranche rien en silence.

use std::collections::{BTreeMap, BTreeSet};

use crate::structure::divisions::{self, Division, Noeud, feuilles};

/// Ce que les dossiers savent, et que le plan ne dit pas.
pub struct Dossiers<'a> {
    /// Dit si une partie est dans une division, ou dans une de celles qu'elle contient.
    pub contient: &'a dyn Fn(usize, usize) -> bool,
    /// Rend une division qui n'a qu'un texte, comme `partie1.txt` sans chapitres : la table
    /// doit dire ce qu'elle contient.
    pub sans_contenu: &'a dyn Fn(usize) -> Option<Division>,
    /// Dit si une partie est le texte d'une division.
    pub est_un_texte: &'a dyn Fn(usize) -> bool,
}

/// Ce que l'utilisateur a déjà choisi.
pub struct Choix<'a> {
    /// Dit si une partie va là où la table la met, plutôt que dans son dossier.
    pub suit_la_table: &'a dyn Fn(usize) -> bool,
    /// Dit si une division, ou la racine du livre, prend l'ordre de la table plutôt que celui
    /// des fichiers.
    pub ordonner: &'a dyn Fn(Option<usize>) -> bool,
}

/// Le résultat du croisement.
#[derive(Debug, Default)]
pub struct Croisement {
    pub plan: Vec<Noeud>,
    /// Le titre que la table donne à chaque division des dossiers.
    pub titres: BTreeMap<usize, String>,
    pub desaccords: Vec<Desaccord>,
}

/// Un désaccord entre les dossiers et la table. Le plan garde le dossier en attendant la
/// réponse de l'utilisateur.
#[derive(Debug, PartialEq)]
pub enum Desaccord {
    /// La table met cette partie sous ce titre, mais elle est dans un autre dossier.
    AutreDossier(usize, String),
    /// La table met cette partie hors de ce titre, mais elle est dans son dossier.
    HorsDuTitre(usize, String),
    /// Cette division de la table coupe un dossier en deux, ou en mélange plusieurs.
    Division(String),
}

/// Une division de la table.
struct Titre {
    texte: String,
    /// La division des dossiers qui lui correspond.
    dossier: Option<usize>,
    /// Sa place dans la liste : celle qui la contient vient avant elle.
    parent: Option<usize>,
    citees: BTreeSet<usize>,
    /// Les mêmes, et les chapitres que la table a oubliés à côté d'elles.
    completes: BTreeSet<usize>,
}

/// Croise le plan des dossiers et celui de la table, qui ne contient que les parties citées.
pub fn croiser(
    mut plan: Vec<Noeud>,
    table: &[Noeud],
    complete: &[Noeud],
    dossiers: &Dossiers,
    choix: &Choix,
) -> Croisement {
    let mut titres = Vec::new();
    relever(table, complete, None, &mut titres);
    let citees: BTreeSet<usize> = feuilles(table).into_iter().collect();
    let mut connues = Vec::new();
    relever_dossiers(&plan, &citees, &mut connues);
    associer(&mut titres, &connues);
    let suivies: BTreeSet<usize> = citees
        .iter()
        .copied()
        .filter(|partie| (choix.suit_la_table)(*partie))
        .collect();
    for partie in &suivies {
        // Le titre le plus proche : une division vient après celle qui la contient.
        let connue = |titre: &&Titre| {
            let connue = |d| connues.iter().any(|(c, _)| *c == d);
            titre.citees.contains(partie) && titre.dossier.is_some_and(connue)
        };
        let dossier = titres.iter().rfind(connue).and_then(|titre| titre.dossier);
        retirer(&mut plan, *partie);
        let vers = match dossier {
            Some(d) => contenu_de(&mut plan, d),
            None => Some(&mut plan),
        };
        if let Some(vers) = vers {
            vers.push(Noeud::Partie(*partie));
        }
    }
    connues.clear();
    relever_dossiers(&plan, &citees, &mut connues);

    let mut croisement = Croisement::default();
    let mut deplacees = BTreeSet::new();
    for titre in &titres {
        let Some(d) = titre
            .dossier
            .filter(|d| connues.iter().any(|(c, _)| c == d))
        else {
            continue;
        };
        croisement.titres.insert(d, titre.texte.clone());
        let ailleurs = |p: &&usize| !(dossiers.contient)(**p, d) && !suivies.contains(p);
        for partie in titre.citees.iter().filter(ailleurs) {
            if deplacees.insert(*partie) {
                let desaccord = Desaccord::AutreDossier(*partie, titre.texte.clone());
                croisement.desaccords.push(desaccord);
            }
        }
    }
    for titre in &titres {
        let connue = titre
            .dossier
            .and_then(|d| connues.iter().find(|(c, _)| *c == d));
        let Some((_, contenu)) = connue else {
            continue;
        };
        for partie in contenu.difference(&titre.citees) {
            if deplacees.insert(*partie) {
                let desaccord = Desaccord::HorsDuTitre(*partie, titre.texte.clone());
                croisement.desaccords.push(desaccord);
            }
        }
    }

    // De la plus petite à la plus grande : une division entoure celles qu'elle contient.
    for titre in titres.iter().rev() {
        if titre
            .dossier
            .is_some_and(|d| connues.iter().any(|(c, _)| *c == d))
        {
            continue;
        }
        let nue = titre.dossier.and_then(|d| (dossiers.sans_contenu)(d));
        let division = Division {
            titre: titre.texte.clone(),
            ..nue.unwrap_or_default()
        };
        let mut parents = std::iter::successors(titre.parent, |p| titres[*p].parent);
        let dans = parents.find_map(|p| {
            let dossier = titres[p].dossier?;
            connues
                .iter()
                .any(|(c, _)| *c == dossier)
                .then_some(dossier)
        });
        let place = match dans {
            Some(d) => contenu_de(&mut plan, d),
            None => Some(&mut plan),
        };
        let entouree = place.is_some_and(|noeuds| {
            entourer(noeuds, &titre.completes, &division)
                || entourer(noeuds, &titre.citees, &division)
        });
        if !entouree {
            let desaccord = Desaccord::Division(titre.texte.clone());
            croisement.desaccords.push(desaccord);
        }
    }

    let places = feuilles(table).into_iter().enumerate();
    let places: BTreeMap<usize, usize> = places.map(|(place, p)| (p, place)).collect();
    trier(&mut plan, None, &places, &deplacees, choix);
    croisement.plan = plan;
    croisement
}

/// Relève les divisions de la table. Les deux plans ont les mêmes, dans le même ordre.
fn relever(table: &[Noeud], complete: &[Noeud], parent: Option<usize>, titres: &mut Vec<Titre>) {
    let divisions = |noeuds: &[Noeud]| {
        let divisions = noeuds.iter().filter_map(|noeud| match noeud {
            Noeud::Division(division, contenu) => Some((division.clone(), contenu.clone())),
            Noeud::Partie(_) => None,
        });
        divisions.collect::<Vec<_>>()
    };
    for ((division, citees), (_, completes)) in divisions(table).iter().zip(&divisions(complete)) {
        titres.push(Titre {
            texte: division.titre.clone(),
            dossier: division.dossier,
            parent,
            citees: feuilles(citees).into_iter().collect(),
            completes: feuilles(completes).into_iter().collect(),
        });
        let ici = Some(titres.len() - 1);
        relever(citees, completes, ici, titres);
    }
}

/// Relève les divisions des dossiers, avec les parties que la table cite.
fn relever_dossiers(
    noeuds: &[Noeud],
    citees: &BTreeSet<usize>,
    connues: &mut Vec<(usize, BTreeSet<usize>)>,
) {
    for noeud in noeuds {
        if let Noeud::Division(division, contenu) = noeud {
            if let Some(d) = division.dossier {
                let contenu = feuilles(contenu).into_iter();
                connues.push((d, contenu.filter(|p| citees.contains(p)).collect()));
            }
            relever_dossiers(contenu, citees, connues);
        }
    }
}

/// Associe à un dossier les titres que leur nom n'a pas suffi à reconnaître : « Première
/// partie » et `partie1` ont les mêmes chapitres, ou presque.
fn associer(titres: &mut [Titre], connues: &[(usize, BTreeSet<usize>)]) {
    type Convient = fn(&BTreeSet<usize>, &BTreeSet<usize>) -> bool;
    let egaux: Convient = |a, b| a == b;
    // Plus de la moitié en commun : un seul titre et un seul dossier peuvent convenir.
    let proches: Convient = |a, b| 2 * a.intersection(b).count() > a.union(b).count();
    let mut pris: BTreeSet<usize> = titres.iter().filter_map(|titre| titre.dossier).collect();
    for convient in [egaux, proches] {
        for titre in titres.iter_mut() {
            if titre.dossier.is_some() {
                continue;
            }
            let mut libres = connues.iter().filter(|(d, _)| !pris.contains(d));
            if let Some((d, _)) = libres.find(|(_, contenu)| convient(&titre.citees, contenu)) {
                titre.dossier = Some(*d);
                pris.insert(*d);
            }
        }
    }
}

fn contenu_de(noeuds: &mut [Noeud], d: usize) -> Option<&mut Vec<Noeud>> {
    noeuds.iter_mut().find_map(|noeud| match noeud {
        Noeud::Division(division, contenu) => {
            if division.dossier == Some(d) {
                Some(contenu)
            } else {
                contenu_de(contenu, d)
            }
        }
        Noeud::Partie(_) => None,
    })
}

/// Retire une partie du plan. Une division qui n'a plus rien disparaît avec elle.
fn retirer(noeuds: &mut Vec<Noeud>, partie: usize) -> bool {
    if let Some(place) = noeuds.iter().position(|n| *n == Noeud::Partie(partie)) {
        noeuds.remove(place);
        return true;
    }
    let place = noeuds.iter_mut().position(|noeud| match noeud {
        Noeud::Division(_, contenu) => retirer(contenu, partie),
        Noeud::Partie(_) => false,
    });
    let Some(place) = place else {
        return false;
    };
    if let Noeud::Division(division, contenu) = &noeuds[place]
        && contenu.is_empty()
        && division.texte.is_none()
    {
        noeuds.remove(place);
    }
    true
}

/// Réunit des parties dans une nouvelle division, sans couper celles qui existent. Rend faux
/// si c'est impossible.
fn entourer(noeuds: &mut Vec<Noeud>, voulues: &BTreeSet<usize>, division: &Division) -> bool {
    if voulues.is_empty() {
        return false;
    }
    let contenu = |noeud: &Noeud| -> BTreeSet<usize> {
        feuilles(std::slice::from_ref(noeud)).into_iter().collect()
    };
    let dedans = |noeud: &Noeud| {
        let contenu = contenu(noeud);
        !contenu.is_empty() && contenu.is_subset(voulues)
    };
    let reunies: BTreeSet<usize> = noeuds
        .iter()
        .filter(|n| dedans(n))
        .flat_map(contenu)
        .collect();
    if reunies == *voulues {
        let premier = noeuds.iter().position(dedans).unwrap_or(0);
        let prises: Vec<Noeud> = noeuds.extract_if(.., |noeud| dedans(noeud)).collect();
        noeuds.insert(premier, Noeud::Division(division.clone(), prises));
        return true;
    }
    noeuds.iter_mut().any(|noeud| match noeud {
        Noeud::Division(_, contenu) => entourer(contenu, voulues, division),
        Noeud::Partie(_) => false,
    })
}

/// Met le plan dans l'ordre de la table. Une partie qu'elle ne cite pas reste après sa voisine
/// du même dossier (FIC-12), et une partie déplacée ne dit rien de l'ordre de sa division.
fn trier(
    noeuds: &mut Vec<Noeud>,
    dans: Option<usize>,
    places: &BTreeMap<usize, usize>,
    deplacees: &BTreeSet<usize>,
    choix: &Choix,
) {
    let mut avant = None;
    let mut avec_place = Vec::new();
    for mut noeud in noeuds.drain(..) {
        if let Noeud::Division(division, contenu) = &mut noeud {
            // Une division que seule la table connaît suit le dossier où elle est.
            trier(contenu, division.dossier.or(dans), places, deplacees, choix);
        }
        let parties = feuilles(std::slice::from_ref(&noeud));
        let place = |sauf: bool| {
            let parties = parties.iter().filter(|p| !sauf || !deplacees.contains(p));
            parties.filter_map(|p| places.get(p)).min().copied()
        };
        avant = place(true).or_else(|| place(false)).or(avant);
        avec_place.push((avant, noeud));
    }
    if (choix.ordonner)(dans) {
        avec_place.sort_by_key(|(place, _)| *place);
    }
    noeuds.extend(avec_place.into_iter().map(|(_, noeud)| noeud));
}

/// Donne aux divisions des dossiers le titre de la table. Celles qui ont un texte prendront le
/// sien.
pub fn nommer(plan: &mut [Noeud], titres: &BTreeMap<usize, String>) {
    for noeud in plan {
        if let Noeud::Division(division, contenu) = noeud {
            if let Some(titre) = division.dossier.and_then(|d| titres.get(&d)) {
                division.titre.clone_from(titre);
            }
            nommer(contenu, titres);
        }
    }
}

/// Rend les divisions qui viennent d'un dossier, dans l'ordre du plan.
pub fn dossiers_de(plan: &[Noeud]) -> Vec<usize> {
    let de_noeud = |noeud: &Noeud| match noeud {
        Noeud::Partie(_) => Vec::new(),
        Noeud::Division(division, contenu) => {
            let ici = division.dossier.into_iter();
            ici.chain(dossiers_de(contenu)).collect()
        }
    };
    plan.iter().flat_map(de_noeud).collect()
}

/// Complète le plan de la table avec les parties qu'elle oublie, sauf les textes de divisions.
pub fn completer(
    table: &[Noeud],
    sortes: &[&librifix_contrat::livre::SortePartie],
    dossiers: &Dossiers,
) -> Vec<Noeud> {
    let mut complete = table.to_vec();
    let parties: Vec<usize> = (0..sortes.len())
        .filter(|p| !(dossiers.est_un_texte)(*p))
        .collect();
    divisions::ajouter_oubliees(&mut complete, &parties, sortes);
    complete
}
