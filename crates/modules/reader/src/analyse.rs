//! Les habitudes de l'auteur, observées sur le livre entier avant de le lire.
//!
//! Un retrait n'a pas de sens tout seul : quatre espaces peuvent commencer chaque
//! paragraphe, ou annoncer un titre. En regardant tout le livre, on voit lequel des deux.
//! Ce fichier observe et ne décide rien : il ne transforme aucune ligne.

use std::collections::{BTreeMap, BTreeSet};

use librifix_contrat::signalement::Signalement;
use librifix_motifs::Case;

use crate::convention::Convention;
use crate::images::Images;
use crate::lignes::Ligne;
use crate::structure::a_la_forme_d_un_titre;

/// En dessous, on ne peut pas parler d'habitude.
const HABITUDE: usize = 3;
/// Le niveau 1 est le titre de la partie, et le HTML s'arrête à 6.
const NIVEAUX: usize = 5;
/// Un retrait voisin et dix fois plus rare est une faute de frappe : 3 espaces au lieu de 4.
const RARETE: usize = 10;

/// À quel point on peut se fier à une observation.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Certitude {
    /// Plusieurs titres ont ce retrait, et aucun paragraphe.
    Sure,
    /// Trop peu de cas, ou des paragraphes ont aussi ce retrait.
    Possible,
}

/// Un niveau de titre, reconnu à son retrait.
#[derive(Debug, Clone, PartialEq)]
pub struct Niveau {
    /// 2 pour le plus petit retrait, puis 3, 4...
    pub niveau: usize,
    pub retrait: usize,
    /// Le nombre de lignes qui ont ce retrait.
    pub nombre: usize,
    pub certitude: Certitude,
}

/// Ce que les retraits du livre veulent dire.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Habitudes {
    /// Le retrait qui commence la plupart des paragraphes, s'il y en a un.
    pub alinea: Option<Alinea>,
    /// Les niveaux de titres, du plus haut au plus bas.
    pub niveaux: Vec<Niveau>,
    /// Le nombre de titres centrés, si c'est l'habitude. Leur retrait change avec leur
    /// longueur : il n'indique pas un niveau.
    pub centres: Option<usize>,
    /// Le nombre de retraits différents, s'ils sont trop nombreux pour être des niveaux.
    pub irreguliers: Option<usize>,
}

/// L'alinéa des paragraphes.
#[derive(Debug, Clone, PartialEq)]
pub struct Alinea {
    pub retrait: usize,
    /// Combien de paragraphes ont un retrait, et combien il y en a en tout.
    pub nombre: usize,
    pub total: usize,
}

/// Les lignes courtes qui peuvent être des titres : leur retrait et leur longueur.
type Titres = Vec<(usize, usize)>;

impl Habitudes {
    /// Observe toutes les parties d'un livre, sans leur titre ni leurs notes.
    pub fn observer(parties: &[&[Ligne]], convention: &Convention) -> Self {
        let mut titres: Titres = Vec::new();
        let mut paragraphes: BTreeMap<usize, usize> = BTreeMap::new();
        for lignes in parties {
            relever(lignes, convention, &mut titres, &mut paragraphes);
        }
        let alinea = chercher_alinea(&paragraphes);
        // Avec un alinéa, une ligne courte au même retrait est un paragraphe comme un autre.
        let habituel = alinea.as_ref().map_or(0, |alinea| alinea.retrait);
        titres.retain(|(retrait, _)| *retrait > 0 && *retrait != habituel);

        let mut habitudes = Self {
            alinea,
            ..Self::default()
        };
        if sont_centres(&titres) {
            habitudes.centres = Some(titres.len());
            return habitudes;
        }
        let retraits = regrouper(&titres);
        let niveaux: Vec<(usize, usize, usize)> = retraits
            .into_iter()
            .map(|(retrait, nombre)| {
                let memes = paragraphes.get(&retrait).copied().unwrap_or(0);
                (retrait, nombre, memes)
            })
            // Plus de paragraphes que de titres : c'est une citation ou une lettre.
            .filter(|(_, nombre, memes)| nombre >= memes)
            .collect();
        if niveaux.len() > NIVEAUX {
            habitudes.irreguliers = Some(niveaux.len());
            return habitudes;
        }
        habitudes.niveaux = (2..)
            .zip(niveaux)
            .map(|(niveau, (retrait, nombre, memes))| Niveau {
                niveau,
                retrait,
                nombre,
                certitude: if nombre >= HABITUDE && memes == 0 {
                    Certitude::Sure
                } else {
                    Certitude::Possible
                },
            })
            .collect();
        habitudes
    }

    /// Dit à l'utilisateur ce qui a été observé.
    pub fn signalements(&self) -> Vec<Signalement> {
        let mut signalements = Vec::new();
        if let Some(alinea) = &self.alinea {
            let signalement = Signalement::info("habit-indent")
                .avec("width", alinea.retrait)
                .avec("count", alinea.nombre)
                .avec("total", alinea.total);
            signalements.push(signalement);
        }
        for niveau in &self.niveaux {
            let signalement = match niveau.certitude {
                Certitude::Sure => Signalement::info("habit-heading"),
                Certitude::Possible => Signalement::info("habit-heading-possible"),
            };
            let signalement = signalement
                .avec("level", niveau.niveau)
                .avec("width", niveau.retrait)
                .avec("count", niveau.nombre);
            signalements.push(signalement);
        }
        if let Some(nombre) = self.centres {
            signalements.push(Signalement::info("habit-centered").avec("count", nombre));
        }
        if let Some(nombre) = self.irreguliers {
            signalements.push(Signalement::info("habit-irregular").avec("count", nombre));
        }
        signalements
    }
}

/// Trie les lignes d'une partie entre titres possibles et paragraphes.
fn relever(
    lignes: &[Ligne],
    convention: &Convention,
    titres: &mut Titres,
    paragraphes: &mut BTreeMap<usize, usize>,
) {
    let voisine = |i: Option<usize>| i.and_then(|i| lignes.get(i)).filter(|l| !l.est_vide());
    for (i, ligne) in lignes.iter().enumerate() {
        if ligne.est_vide() || est_deja_claire(&ligne.texte, convention) {
            continue;
        }
        let (avant, apres) = (voisine(i.checked_sub(1)), voisine(Some(i + 1)));
        // Quand une ligne vide sépare les paragraphes, leurs autres lignes ne disent rien.
        if convention.ligne_vide && avant.is_some() {
            continue;
        }
        if !a_la_forme_d_un_titre(&ligne.texte) {
            *paragraphes.entry(ligne.retrait).or_default() += 1;
            continue;
        }
        // Des lignes courtes qui se suivent sont des vers, une adresse ou une liste.
        let suite = [avant, apres]
            .into_iter()
            .flatten()
            .any(|voisine| a_la_forme_d_un_titre(&voisine.texte));
        let coupee = convention.ligne_vide && apres.is_some();
        if !suite && !coupee {
            titres.push((ligne.retrait, ligne.texte.chars().count()));
        }
    }
}

/// Dit si une ligne est déjà reconnue à ses signes : son retrait n'apprend rien.
fn est_deja_claire(texte: &str, convention: &Convention) -> bool {
    let image = |motif: &librifix_motifs::Motif| {
        let place = motif.ligne(texte).and_then(|t| t.place(Case::Fichier));
        place.is_some_and(|place| Images::est_un_nom(texte[place].trim()))
    };
    let mut separateurs = convention.separateurs.iter();
    let mut intertitres = convention.intertitres.iter();
    separateurs.any(|motif| motif.ligne(texte).is_some())
        || intertitres.any(|(_, motif)| motif.ligne(texte).is_some())
        || convention.images.iter().any(image)
}

/// Cherche le retrait qui commence au moins un paragraphe sur deux.
fn chercher_alinea(paragraphes: &BTreeMap<usize, usize>) -> Option<Alinea> {
    let total: usize = paragraphes.values().sum();
    let en_retrait = paragraphes.iter().filter(|(retrait, _)| **retrait > 0);
    let nombre: usize = en_retrait.clone().map(|(_, nombre)| nombre).sum();
    let (retrait, _) = en_retrait.max_by_key(|(_, nombre)| **nombre)?;
    (nombre >= HABITUDE && nombre * 2 >= total).then_some(Alinea {
        retrait: *retrait,
        nombre,
        total,
    })
}

/// Dit si des titres sont centrés : leur milieu est au même endroit, pas leur début.
fn sont_centres(titres: &Titres) -> bool {
    let retraits: BTreeSet<usize> = titres.iter().map(|(retrait, _)| *retrait).collect();
    // Le double du milieu, pour rester en nombres entiers.
    let milieux = titres
        .iter()
        .map(|(retrait, longueur)| 2 * retrait + longueur);
    let ecart = milieux.clone().max().unwrap_or(0) - milieux.min().unwrap_or(0);
    // Centrer à la main tombe à un ou deux espaces près.
    retraits.len() >= HABITUDE && ecart <= 4
}

/// Compte les titres par retrait. Un retrait rare rejoint son voisin s'il est bien plus
/// fréquent, mais des niveaux séparés d'un seul espace restent distincts.
fn regrouper(titres: &Titres) -> BTreeMap<usize, usize> {
    let mut comptes: BTreeMap<usize, usize> = BTreeMap::new();
    for (retrait, _) in titres {
        *comptes.entry(*retrait).or_default() += 1;
    }
    let mut regroupes = BTreeMap::new();
    for (retrait, nombre) in &comptes {
        let voisins = [retrait.checked_sub(1), retrait.checked_add(1)];
        let voisin = voisins
            .into_iter()
            .flatten()
            .filter(|voisin| comptes.get(voisin).is_some_and(|n| *n >= nombre * RARETE))
            .max_by_key(|voisin| comptes[voisin]);
        *regroupes.entry(voisin.unwrap_or(*retrait)).or_default() += nombre;
    }
    regroupes
}
