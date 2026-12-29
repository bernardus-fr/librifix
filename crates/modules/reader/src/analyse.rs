//! Les habitudes de l'auteur, observées sur le livre entier avant de le lire.
//!
//! Un retrait n'a pas de sens tout seul : quatre espaces peuvent commencer chaque
//! paragraphe, ou annoncer un titre. En regardant tout le livre, on voit lequel des deux.
//! Ce fichier observe et conclut, mais ne transforme aucune ligne : c'est `structure.rs`.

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
    pub niveau: u8,
    pub retrait: usize,
    /// Les retraits voisins, sans doute mal comptés, qui rejoignent celui-ci.
    voisins: Vec<usize>,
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
        let niveaux: Vec<(usize, Groupe, usize)> = retraits
            .into_iter()
            .map(|(retrait, groupe)| {
                let memes = paragraphes.get(&retrait).copied().unwrap_or(0);
                (retrait, groupe, memes)
            })
            // Plus de paragraphes que de titres : c'est une citation ou une lettre.
            .filter(|(_, groupe, memes)| groupe.nombre >= *memes)
            .collect();
        if niveaux.len() > NIVEAUX {
            habitudes.irreguliers = Some(niveaux.len());
            return habitudes;
        }
        habitudes.niveaux = (2_u8..)
            .zip(niveaux)
            .map(|(niveau, (retrait, groupe, memes))| Niveau {
                niveau,
                retrait,
                nombre: groupe.nombre,
                voisins: groupe.voisins,
                certitude: if groupe.nombre >= HABITUDE && memes == 0 {
                    Certitude::Sure
                } else {
                    Certitude::Possible
                },
            })
            .collect();
        habitudes
    }

    /// Apprend le niveau de titres connus par la table des matières, donnés avec leur retrait
    /// dans le texte. Les autres titres au même retrait auront alors le même niveau.
    pub fn apprendre(&mut self, titres: impl Iterator<Item = (usize, u8)>) {
        if self.centres.is_some() {
            return;
        }
        let mut appris: BTreeMap<usize, BTreeSet<u8>> = BTreeMap::new();
        for (retrait, niveau) in titres {
            // Sans retrait ou à l'alinéa, une ligne n'apprend rien sur les autres.
            if retrait > 0 && !self.est_l_alinea(retrait) {
                appris.entry(retrait).or_default().insert(niveau);
            }
        }
        for (retrait, niveaux) in appris {
            // Si la table donne deux niveaux au même retrait, il n'en indique aucun à coup sûr.
            let certitude = if niveaux.len() == 1 {
                Certitude::Sure
            } else {
                Certitude::Possible
            };
            let Some(niveau) = niveaux.first().copied() else {
                continue;
            };
            self.irreguliers = None;
            let mut connus = self.niveaux.iter_mut();
            match connus.find(|n| n.retrait == retrait || n.voisins.contains(&retrait)) {
                Some(connu) => {
                    connu.niveau = niveau;
                    connu.certitude = certitude;
                }
                None => self.niveaux.push(Niveau {
                    niveau,
                    retrait,
                    nombre: 1,
                    voisins: Vec::new(),
                    certitude,
                }),
            }
        }
    }

    /// Rend le niveau de titre qu'annonce un retrait, et la confiance qu'on peut y mettre.
    pub fn niveau(&self, retrait: usize) -> Option<(u8, Certitude)> {
        if self.centres.is_some() {
            let decale = retrait > 0 && !self.est_l_alinea(retrait);
            return decale.then_some((2, Certitude::Possible));
        }
        let mut niveaux = self.niveaux.iter();
        let trouve = niveaux.find(|n| n.retrait == retrait || n.voisins.contains(&retrait));
        trouve.map(|niveau| (niveau.niveau, niveau.certitude))
    }

    /// Dit si ce retrait est celui qui commence les paragraphes.
    pub fn est_l_alinea(&self, retrait: usize) -> bool {
        self.alinea.as_ref().is_some_and(|a| a.retrait == retrait)
    }

    /// Dit si l'auteur a une façon sûre de marquer ses titres par un retrait.
    pub fn est_sur(&self) -> bool {
        let mut niveaux = self.niveaux.iter();
        niveaux.any(|niveau| niveau.certitude == Certitude::Sure)
    }

    /// Écrit dans les logs ce qui servira à reconnaître les titres.
    pub fn montrer(&self) {
        let niveaux: Vec<String> = self
            .niveaux
            .iter()
            .map(|n| {
                format!(
                    "h{}={} ({} fois, {:?})",
                    n.niveau, n.retrait, n.nombre, n.certitude
                )
            })
            .collect();
        tracing::debug!(
            alinea = self.alinea.as_ref().map(|alinea| alinea.retrait),
            niveaux = niveaux.join(", "),
            centres = self.centres,
            irreguliers = self.irreguliers,
            "habitudes du livre"
        );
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
            signalements.push(Signalement::a_verifier("habit-irregular").avec("count", nombre));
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
    for (i, ligne) in lignes.iter().enumerate() {
        if ligne.est_vide() || est_deja_claire(&ligne.texte, convention) {
            continue;
        }
        // Quand une ligne vide sépare les paragraphes, leurs autres lignes ne disent rien.
        if convention.ligne_vide && voisines(lignes, i).0.is_some() {
            continue;
        }
        if !a_la_forme_d_un_titre(&ligne.texte, convention) {
            *paragraphes.entry(ligne.retrait).or_default() += 1;
            continue;
        }
        if est_isolee(lignes, i, convention) {
            titres.push((ligne.retrait, ligne.texte.chars().count()));
        }
    }
}

/// Rend les lignes juste avant et juste après, si elles ne sont pas vides.
fn voisines(lignes: &[Ligne], i: usize) -> (Option<&Ligne>, Option<&Ligne>) {
    let ecrite = |i: Option<usize>| i.and_then(|i| lignes.get(i)).filter(|l| !l.est_vide());
    (ecrite(i.checked_sub(1)), ecrite(i.checked_add(1)))
}

/// Dit si une ligne courte est seule. Des lignes courtes qui se suivent sont des vers, une
/// adresse ou une liste.
pub fn est_isolee(lignes: &[Ligne], i: usize, convention: &Convention) -> bool {
    let (avant, apres) = voisines(lignes, i);
    if convention.ligne_vide {
        // Une ligne qui en touche une autre fait partie du même paragraphe.
        return avant.is_none() && apres.is_none();
    }
    let mut voisines = [avant, apres].into_iter().flatten();
    !voisines.any(|voisine| a_la_forme_d_un_titre(&voisine.texte, convention))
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

/// Des titres au même retrait.
#[derive(Default)]
struct Groupe {
    nombre: usize,
    voisins: Vec<usize>,
}

/// Compte les titres par retrait. Un retrait rare rejoint son voisin s'il est bien plus
/// fréquent, mais des niveaux séparés d'un seul espace restent distincts.
fn regrouper(titres: &Titres) -> BTreeMap<usize, Groupe> {
    let mut comptes: BTreeMap<usize, usize> = BTreeMap::new();
    for (retrait, _) in titres {
        *comptes.entry(*retrait).or_default() += 1;
    }
    let mut groupes: BTreeMap<usize, Groupe> = BTreeMap::new();
    for (retrait, nombre) in &comptes {
        let voisins = [retrait.checked_sub(1), retrait.checked_add(1)];
        let voisin = voisins
            .into_iter()
            .flatten()
            .filter(|voisin| comptes.get(voisin).is_some_and(|n| *n >= nombre * RARETE))
            .max_by_key(|voisin| comptes[voisin]);
        let groupe = groupes.entry(voisin.unwrap_or(*retrait)).or_default();
        groupe.nombre += nombre;
        if voisin.is_some() {
            groupe.voisins.push(*retrait);
        }
    }
    groupes
}
