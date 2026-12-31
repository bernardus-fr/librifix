//! L'ordre du livre, avant toute table des matières : les parties, dans leurs dossiers.
//!
//! Dans chaque division, les parties suivent l'ordre habituel d'un livre, puis leur numéro.
//! Ce qui ne se déduit pas est signalé.

use std::collections::BTreeSet;

use librifix_contrat::livre::SortePartie;
use librifix_contrat::signalement::Signalement;
use librifix_motifs::noms::Nom;
use librifix_outils::chemins::{dernier, dossier};

use crate::convention::Convention;
use crate::structure::divisions::{Division, Noeud};
use crate::structure::dossiers::{Dossiers, en_titre, sans_txt};
use crate::structure::fichiers::PartieTrouvee;

/// Range les parties, et rend le plan du livre. Les numéros du plan sont les places dans la
/// liste, qui est triée.
pub fn ranger<'a>(
    parties: &mut Vec<PartieTrouvee<'a>>,
    dossiers: &Dossiers,
    convention: &Convention,
) -> (Vec<Noeud>, Vec<Signalement>, Vec<Doute>) {
    let voulus = Voulus(convention.ordre.iter().map(|n| voulu(n)).collect());
    let mut signalements = voulus.verifier(parties, dossiers, &convention.ordre);
    let mut rangement = Rangement {
        apercus: apercevoir(parties, dossiers, &voulus),
        a_ranger: parties.drain(..).map(Some).collect(),
        rangees: Vec::new(),
        dossiers,
        rang_des_chapitres: convention
            .parties
            .iter()
            .position(|(sorte, _)| *sorte == SortePartie::Chapitre)
            .unwrap_or_default(),
        voulus,
        doutes: Vec::new(),
    };
    let plan = rangement.contenu(None);
    // Les textes sans contenu n'ont pas de place : la table leur en donnera peut-être une.
    for i in 0..rangement.a_ranger.len() {
        rangement.prendre(i);
    }
    *parties = rangement.rangees;
    signalements.extend(chercher_trous(parties));
    signalements.extend(chercher_dossiers_libres(parties, dossiers));
    (plan, signalements, rangement.doutes)
}

/// Un doute sur la structure, que la table des matières peut lever.
pub struct Doute {
    pub sujet: Sujet,
    pub signalement: Signalement,
}

/// Ce qui est douteux.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Sujet {
    /// L'ordre d'une division parmi ses voisines.
    Ordre(usize),
    /// Le titre d'une division, pris dans son nom.
    Titre(usize),
    /// Les chapitres à côté des divisions, dans celle-ci ou à la racine.
    HorsDivision(Option<usize>),
    /// Un chapitre sans numéro d'une division, par sa première ligne dans son fichier.
    Chapitre(Option<usize>, usize),
    /// Un numéro qui manque : la table n'y change rien.
    Trou,
}

/// Ce qu'on sait d'une division avant de la ranger.
#[derive(Default, Clone)]
struct Apercu {
    /// Vrai si elle contient au moins un texte.
    pleine: bool,
    /// Le plus petit et le plus grand numéro de ses chapitres.
    chapitres: Option<(u32, u32)>,
    a_des_chapitres: bool,
    /// Sa place dans la liste `order`.
    place: Option<usize>,
}

fn apercevoir(parties: &[PartieTrouvee], dossiers: &Dossiers, voulus: &Voulus) -> Vec<Apercu> {
    let mut apercus = vec![Apercu::default(); dossiers.divisions.len()];
    for partie in parties {
        let chapitre = partie.genre.sorte == SortePartie::Chapitre;
        for division in dossiers.remonter(partie.division) {
            let apercu = &mut apercus[division];
            apercu.pleine = true;
            apercu.a_des_chapitres |= chapitre;
            if let (true, Some(n)) = (chapitre, partie.genre.numero) {
                let (min, max) = apercu.chapitres.unwrap_or((n, n));
                apercu.chapitres = Some((min.min(n), max.max(n)));
            }
            // Un chapitre choisi place aussi sa division.
            let place = voulus.place(&partie.texte.chemin);
            apercu.place = [apercu.place, place].into_iter().flatten().min();
        }
    }
    for (apercu, dossier) in apercus.iter_mut().zip(&dossiers.divisions) {
        apercu.place = voulus.place(&dossier.chemin).or(apercu.place);
    }
    apercus
}

struct Rangement<'a, 'd> {
    a_ranger: Vec<Option<PartieTrouvee<'a>>>,
    rangees: Vec<PartieTrouvee<'a>>,
    apercus: Vec<Apercu>,
    dossiers: &'d Dossiers,
    rang_des_chapitres: usize,
    voulus: Voulus,
    doutes: Vec<Doute>,
}

/// Ce qu'une division contient directement.
enum Element {
    Partie(usize),
    Division(usize),
}

impl Rangement<'_, '_> {
    /// Range ce que contient une division, ou la racine du livre.
    fn contenu(&mut self, division: Option<usize>) -> Vec<Noeud> {
        let mut elements = Vec::new();
        let mut chapitres = Vec::new();
        let en_ordre = self.dans_un_seul_fichier(division);
        for (i, partie) in self.a_ranger.iter().enumerate() {
            let Some(partie) = partie.as_ref().filter(|p| p.division == division) else {
                continue;
            };
            if partie.genre.sorte == SortePartie::Chapitre {
                chapitres.push(partie.texte.chemin.as_str());
            }
            let chemin = partie.texte.chemin.as_str();
            let place = self.voulus.place(chemin).unwrap_or(usize::MAX);
            let ligne = partie.etendue.as_ref().map_or(0, |etendue| etendue.start);
            let numero = partie.genre.numero;
            if ligne > 0 && numero.is_none() && !en_ordre {
                let signalement = Signalement::a_verifier("chapter-order-unknown");
                self.doutes.push(Doute {
                    sujet: Sujet::Chapitre(division, ligne),
                    signalement: signalement.dans(chemin, ligne as u32 + 1),
                });
            }
            // `false` : à numéro égal, un chapitre passe avant une division.
            let cle = if en_ordre {
                // L'ordre écrit par l'auteur vaut mieux que les numéros.
                (place, self.rang_des_chapitres, false, None, chemin, ligne)
            } else {
                (place, partie.rang, false, numero, chemin, ligne)
            };
            elements.push((cle, Element::Partie(i)));
        }
        let divisions = &self.dossiers.divisions;
        let dedans: Vec<usize> = (0..divisions.len())
            .filter(|d| divisions[*d].parent == division)
            .filter(|d| self.apercus[*d].pleine && !divisions[*d].sans_contenu)
            .collect();
        if let [premier, ..] = chapitres[..]
            && dedans.iter().any(|d| self.apercus[*d].a_des_chapitres)
        {
            let signalement = Signalement::a_verifier("chapters-outside-divisions")
                .avec("count", chapitres.len());
            self.doutes.push(Doute {
                sujet: Sujet::HorsDivision(division),
                signalement: signalement.dans_fichier(premier),
            });
        }
        let numerotees = dedans.iter().map(|d| &divisions[*d]);
        let mut numerotees: Vec<Numero> = numerotees
            .filter_map(|d| Some((d.numero?, d.chemin.as_str(), None)))
            .collect();
        // Deux divisions de même numéro sont un doute sur l'ordre, pas un trou.
        numerotees.sort_unstable();
        numerotees.dedup_by_key(|(numero, _, _)| *numero);
        let trous = trous_dans(numerotees, 0, &mut None);
        self.doutes
            .extend(trous.into_iter().map(|signalement| Doute {
                sujet: Sujet::Trou,
                signalement,
            }));
        let (numeros, sur) = self.ordre_des_divisions(&dedans);
        for (d, numero) in dedans.into_iter().zip(numeros) {
            let chemin = divisions[d].chemin.as_str();
            if !sur {
                let signalement = Signalement::a_verifier("division-order-unknown");
                self.doutes.push(Doute {
                    sujet: Sujet::Ordre(d),
                    signalement: signalement.dans_fichier(chemin),
                });
            }
            let place = self.apercus[d].place.unwrap_or(usize::MAX);
            let numero = Some(numero);
            let cle = (place, self.rang_des_chapitres, true, numero, chemin, 0);
            elements.push((cle, Element::Division(d)));
        }
        elements.sort_by_key(|(cle, _)| *cle);
        let elements: Vec<Element> = elements.into_iter().map(|(_, element)| element).collect();
        let en_noeud = |element| match element {
            Element::Partie(i) => self.prendre(i).map(Noeud::Partie),
            Element::Division(d) => Some(self.division(d)),
        };
        elements.into_iter().filter_map(en_noeud).collect()
    }

    /// Dit si tout ce qu'une division contient directement vient d'un même fichier coupé.
    fn dans_un_seul_fichier(&self, division: Option<usize>) -> bool {
        let mut dedans = self.a_ranger.iter().flatten().filter(|partie| {
            partie.division == division && partie.genre.sorte != SortePartie::Division
        });
        let Some(premiere) = dedans.next() else {
            return false;
        };
        let chemin = premiere.texte.chemin.as_str();
        premiere.etendue.is_some()
            && dedans.all(|p| p.etendue.is_some() && p.texte.chemin == chemin)
    }

    fn division(&mut self, d: usize) -> Noeud {
        let est_son_texte = |partie: &Option<PartieTrouvee>| {
            let partie = partie.as_ref();
            partie.is_some_and(|p| p.division == Some(d) && p.genre.sorte == SortePartie::Division)
        };
        // Pris en premier : le texte d'une division se lit avant ses chapitres.
        let texte = self.a_ranger.iter().position(est_son_texte);
        let texte = texte.and_then(|i| self.prendre(i));
        let dossier = &self.dossiers.divisions[d];
        let titre = en_titre(&dossier.chemin);
        if texte.is_none() {
            let signalement =
                Signalement::info("division-title-from-folder").avec("title", titre.as_str());
            self.doutes.push(Doute {
                sujet: Sujet::Titre(d),
                signalement: signalement.dans_fichier(&dossier.chemin),
            });
        }
        let division = Division {
            titre,
            numero: dossier.numero,
            texte,
            dossier: Some(d),
        };
        Noeud::Division(division, self.contenu(Some(d)))
    }

    /// Met une partie à la suite de celles déjà rangées, et rend sa place.
    fn prendre(&mut self, i: usize) -> Option<usize> {
        self.rangees.push(self.a_ranger[i].take()?);
        Some(self.rangees.len() - 1)
    }

    fn montrer_ordre(&self, divisions: &[usize], critere: &str) {
        // Une seule division n'a pas d'ordre à choisir.
        if let [premiere, _, ..] = divisions {
            let premiere = self.dossiers.divisions[*premiere].chemin.as_str();
            tracing::debug!(
                premiere,
                nombre = divisions.len(),
                critere,
                "ordre des divisions"
            );
        }
    }

    /// Donne à des divisions voisines de quoi les trier, et dit si leur ordre est sûr.
    fn ordre_des_divisions(&self, divisions: &[usize]) -> (Vec<u32>, bool) {
        let distincts =
            |numeros: &[u32]| numeros.iter().collect::<BTreeSet<_>>().len() == numeros.len();
        let numeros = divisions.iter().map(|d| self.dossiers.divisions[*d].numero);
        let numeros: Vec<Option<u32>> = numeros.collect();
        if let Some(numeros) = numeros.iter().copied().collect::<Option<Vec<u32>>>()
            && distincts(&numeros)
        {
            self.montrer_ordre(divisions, "numéros");
            return (numeros, true);
        }
        // « Première partie » n'a pas de numéro, mais les chapitres 1 à 3 passent avant 4 à 6.
        let chapitres = divisions.iter().map(|d| self.apercus[*d].chapitres);
        if let Some(chapitres) = chapitres.collect::<Option<Vec<(u32, u32)>>>() {
            let mut tries = chapitres.clone();
            tries.sort_unstable();
            if tries.windows(2).all(|deux| deux[0].1 < deux[1].0) {
                self.montrer_ordre(divisions, "chapitres");
                return (chapitres.iter().map(|(min, _)| *min).collect(), true);
            }
        }
        let choisi = divisions.iter().all(|d| self.apercus[*d].place.is_some());
        let raison = if choisi { "réglage order" } else { "aucun" };
        self.montrer_ordre(divisions, raison);
        let numeros = numeros.into_iter().map(|n| n.unwrap_or(u32::MAX));
        (numeros.collect(), choisi || divisions.len() < 2)
    }
}

/// La liste `order` des réglages : des noms simplifiés de fichiers ou de dossiers.
struct Voulus(Vec<String>);

impl Voulus {
    /// Rend la place choisie pour un fichier ou un dossier. `partie1/chapitre1` désigne ce
    /// chapitre-là, et `chapitre1` tous ceux qui ont ce nom.
    fn place(&self, chemin: &str) -> Option<usize> {
        if self.0.is_empty() {
            return None;
        }
        let nom = voulu(dernier(chemin));
        let entier = voulu(chemin);
        let mut voulus = self.0.iter();
        voulus.position(|voulu| *voulu == nom || *voulu == entier)
    }

    /// Compare la liste et les fichiers (FIC-3).
    fn verifier(
        &self,
        parties: &[PartieTrouvee],
        dossiers: &Dossiers,
        ordre: &[String],
    ) -> Vec<Signalement> {
        if ordre.is_empty() {
            return Vec::new();
        }
        let divisions = &dossiers.divisions;
        let division_placee = |d: usize| {
            dossiers
                .remonter(Some(d))
                .any(|d| self.place(&divisions[d].chemin).is_some())
        };
        let mut signalements = Vec::new();
        for partie in parties {
            let placee = self.place(&partie.texte.chemin).is_some()
                || partie.genre.sorte == SortePartie::Division
                || partie.division.is_some_and(division_placee);
            if !placee {
                let signalement = Signalement::a_verifier("not-in-order").sur_reglage("order");
                signalements.push(signalement.dans_fichier(&partie.texte.chemin));
            }
        }
        let chemins = parties.iter().map(|p| p.texte.chemin.as_str());
        let chemins = chemins.chain(divisions.iter().map(|d| d.chemin.as_str()));
        let places: BTreeSet<usize> = chemins.filter_map(|chemin| self.place(chemin)).collect();
        for (rang, nom) in ordre.iter().enumerate() {
            if !places.contains(&rang) {
                let signalement = Signalement::a_verifier("unknown-in-order");
                signalements.push(signalement.avec("name", nom.as_str()).sur_reglage("order"));
            }
        }
        signalements
    }
}

/// Simplifie un nom, avec ou sans dossiers. L'extension est facultative.
fn voulu(nom: &str) -> String {
    Nom::new(sans_txt(nom)).simple().to_string()
}

/// Un numéro, avec son fichier ou son dossier, et sa ligne dans un fichier coupé.
type Numero<'a> = (u32, &'a str, Option<u32>);

/// Les numéros des parties d'une même division.
#[derive(Default)]
struct Suite<'a> {
    division: Option<usize>,
    numeros: Vec<Numero<'a>>,
    /// Combien de parties sans numéro passent avant la première qui en a un, comme
    /// « Chapitre premier ».
    sans_numero: u32,
}

/// Cherche les numéros qui manquent, comme 3 dans les chapitres 1, 2, 4 (FIC-7).
///
/// D'une division à la suivante, la numérotation peut continuer ou repartir à 1.
fn chercher_trous(parties: &[PartieTrouvee]) -> Vec<Signalement> {
    let rangs: BTreeSet<usize> = parties.iter().map(|p| p.rang).collect();
    let mut signalements = Vec::new();
    for rang in rangs {
        // Les numéros de chaque division, dans l'ordre du livre.
        let mut suites: Vec<Suite> = Vec::new();
        for partie in parties.iter().filter(|p| p.rang == rang) {
            let connue = suites.iter().position(|s| s.division == partie.division);
            let place = connue.unwrap_or_else(|| {
                suites.push(Suite {
                    division: partie.division,
                    ..Suite::default()
                });
                suites.len() - 1
            });
            let suite = &mut suites[place];
            let chemin = partie.texte.chemin.as_str();
            let morceau = partie.etendue.as_ref().and(partie.lignes().first());
            match partie.genre.numero {
                Some(numero) => {
                    let ligne = morceau.map(|ligne| ligne.numero);
                    suite.numeros.push((numero, chemin, ligne));
                }
                None if suite.numeros.is_empty() => suite.sans_numero += 1,
                None => {}
            }
        }
        // Dans un fichier coupé, un premier chapitre absent est sans doute mal reconnu.
        let premiere = parties.iter().find(|p| p.rang == rang);
        let coupee = premiere.is_some_and(|partie| partie.etendue.is_some());
        let mut dernier = coupee.then_some(0);
        for suite in suites {
            signalements.extend(trous_dans(suite.numeros, suite.sans_numero, &mut dernier));
        }
    }
    signalements
}

/// Cherche les trous dans une suite de numéros. `dernier` est celui qui la précède dans le
/// livre, et `sans_numero` compte les parties qui la commencent sans en avoir.
fn trous_dans(
    mut suite: Vec<Numero>,
    sans_numero: u32,
    dernier: &mut Option<u32>,
) -> Vec<Signalement> {
    suite.sort_unstable();
    let mut signalements = Vec::new();
    for (i, (numero, chemin, ligne)) in suite.into_iter().enumerate() {
        let attendu = match *dernier {
            // Le tout premier numéro du livre est libre.
            None => numero,
            Some(dernier) if numero > dernier => dernier + 1,
            // La numérotation repart.
            Some(_) => 1,
        };
        let attendu = if i == 0 {
            attendu + sans_numero
        } else {
            attendu
        };
        *dernier = Some(numero);
        let manquants = match numero.checked_sub(attendu) {
            None | Some(0) => continue,
            Some(1) => attendu.to_string(),
            Some(_) => format!("{attendu}-{}", numero - 1),
        };
        let signalement = Signalement::a_verifier("missing-number").avec("numbers", manquants);
        signalements.push(match ligne {
            Some(ligne) => signalement.dans(chemin, ligne),
            None => signalement.dans_fichier(chemin),
        });
    }
    signalements
}

/// Un dossier au nom libre qui contient une partie des chapitres seulement est peut-être une
/// division : on le dit, sans décider (FIC-13).
fn chercher_dossiers_libres(parties: &[PartieTrouvee], dossiers: &Dossiers) -> Vec<Signalement> {
    let chapitres = || {
        parties
            .iter()
            .filter(|p| p.genre.sorte == SortePartie::Chapitre && p.etendue.is_none())
            .map(|p| (p.division, dossier(&p.texte.chemin)))
    };
    let mut vus = BTreeSet::new();
    let mut signalements = Vec::new();
    for (division, chemin) in chapitres() {
        let Some(libre) = chemin.filter(|c| dossiers.est_libre(c) && vus.insert(*c)) else {
            continue;
        };
        let voisins = || chapitres().filter(|(d, _)| *d == division);
        let dedans = voisins().filter(|(_, c)| *c == chemin).count();
        // Un dossier par chapitre, avec ses images, est un rangement courant.
        if dedans > 1 && dedans < voisins().count() {
            let signalement = Signalement::a_verifier("maybe-division-folder");
            signalements.push(signalement.dans_fichier(libre));
        }
    }
    signalements
}
