//! Les dossiers qui sont des divisions du livre, comme `partie1/chapitre1.txt`.
//!
//! Un dossier est une division si son nom en est un, d'après la convention. Les autres,
//! comme `textes/`, ne servent qu'à ranger : ils ne changent rien au livre (FIC-14).

use std::collections::HashMap;

use librifix_contrat::texte_brut::Fichier;
use librifix_motifs::noms::Nom;

use crate::convention::Convention;

/// Un dossier qui est une division du livre.
pub struct Dossier {
    /// Son chemin, tel que l'utilisateur l'a écrit.
    pub chemin: String,
    /// Son nom simplifié, pour le comparer.
    nom: String,
    pub numero: Option<u32>,
    /// La division qui le contient.
    pub parent: Option<usize>,
    /// Vrai pour `partie1.txt` sans dossier ni chapitres : seule la table des matières peut
    /// dire ce que cette division contient.
    pub sans_contenu: bool,
}

/// Toutes les divisions trouvées dans les dossiers d'un livre.
#[derive(Default)]
pub struct Dossiers {
    pub divisions: Vec<Dossier>,
    /// La division de chaque dossier rencontré, y compris ceux qui ne font que ranger.
    connus: HashMap<String, Option<usize>>,
}

impl Dossiers {
    /// Relève les divisions dans les chemins des fichiers.
    pub fn relever(fichiers: &[Fichier], convention: &Convention) -> Self {
        let mut dossiers = Self::default();
        for fichier in fichiers {
            let mut parent = None;
            for (fin, _) in fichier.chemin.match_indices('/') {
                parent = dossiers.entrer(&fichier.chemin[..fin], parent, convention);
            }
        }
        dossiers
    }

    /// Rend la division d'un dossier, dont le dossier parent est dans `parent`.
    fn entrer(
        &mut self,
        chemin: &str,
        parent: Option<usize>,
        convention: &Convention,
    ) -> Option<usize> {
        if let Some(connue) = self.connus.get(chemin) {
            return *connue;
        }
        let nom = Nom::new(dernier(chemin));
        let numero = numero_de_division(&nom, convention).or_else(|| {
            // L'utilisateur a dit que ce dossier en est une, quel que soit son nom.
            convention.reponses.est_une_division(chemin).then_some(None)
        });
        let effet = numero.map_or("rangement", |_| "division");
        tracing::debug!(
            dossier = chemin,
            effet,
            numero = numero.flatten(),
            "dossier lu"
        );
        let division = match numero {
            None => parent,
            // `textes/partie1` et `notes/partie1` sont la même division.
            Some(numero) => self.enfant(parent, &nom).or_else(|| {
                self.divisions.push(Dossier {
                    chemin: chemin.to_string(),
                    nom: nom.simple().to_string(),
                    numero,
                    parent,
                    sans_contenu: false,
                });
                Some(self.divisions.len() - 1)
            }),
        };
        self.connus.insert(chemin.to_string(), division);
        division
    }

    fn enfant(&self, parent: Option<usize>, nom: &Nom) -> Option<usize> {
        let mut divisions = self.divisions.iter();
        divisions.position(|d| d.parent == parent && d.nom == nom.simple())
    }

    /// Ajoute une division qui n'a pas de dossier : un fichier contient tous ses chapitres, ou
    /// seulement son titre et son introduction si `sans_contenu` est vrai.
    pub fn ajouter(&mut self, nom: &Nom, chemin: &str, numero: Option<u32>, sans_contenu: bool) {
        self.divisions.push(Dossier {
            chemin: chemin.to_string(),
            nom: nom.simple().to_string(),
            numero,
            parent: self.de(chemin),
            sans_contenu,
        });
    }

    /// Rend la division où se trouve un fichier.
    pub fn de(&self, chemin: &str) -> Option<usize> {
        *self.connus.get(dossier(chemin)?)?
    }

    /// Rend la division que nomme un fichier : `partie1.txt` peut être dans `partie1/` ou
    /// juste à côté.
    pub fn nommee(&self, nom: &Nom, chemin: &str) -> Option<usize> {
        let ici = self.de(chemin);
        ici.filter(|d| self.divisions[*d].nom == nom.simple())
            .or_else(|| self.enfant(ici, nom))
    }

    /// Dit si un dossier ne fait que ranger, sans être une division.
    pub fn est_libre(&self, chemin: &str) -> bool {
        self.connus.get(chemin).copied().flatten() == self.de(chemin)
    }

    /// Cherche une division à son nom simplifié ou à son numéro, dans une autre ou dans tout le
    /// livre. Rend `None` si plusieurs conviennent.
    pub fn chercher(&self, nom: &str, numero: Option<u32>, dans: Option<usize>) -> Option<usize> {
        let dedans = |d: &usize| dans.is_none_or(|dans| self.remonter(Some(*d)).any(|m| m == dans));
        let seule = |convient: &dyn Fn(&Dossier) -> bool| {
            let toutes = (0..self.divisions.len()).filter(dedans);
            let mut trouvees = toutes.filter(|d| convient(&self.divisions[*d]));
            trouvees.next().filter(|_| trouvees.next().is_none())
        };
        // « Partie II » et `partie2` n'ont que leur numéro en commun.
        seule(&|d| d.nom == nom).or_else(|| seule(&|d| numero.is_some() && d.numero == numero))
    }

    /// Rend une division et toutes celles qui la contiennent.
    pub fn remonter(&self, division: Option<usize>) -> impl Iterator<Item = usize> {
        std::iter::successors(division, |d| self.divisions[*d].parent)
    }
}

/// Dit si un nom est celui d'une division, et rend son numéro s'il en a un.
pub fn numero_de_division(nom: &Nom, convention: &Convention) -> Option<Option<u32>> {
    let mut motifs = convention.divisions.iter();
    let trouve = motifs.find_map(|motif| motif.nom(nom))?;
    Some(trouve.nombre(nom.simple()).and_then(|n| n.parse().ok()))
}

/// Rend `textes/partie1` pour `textes/partie1/chapitre1.txt`, et rien à la racine.
pub fn dossier(chemin: &str) -> Option<&str> {
    chemin.rsplit_once('/').map(|(dossier, _)| dossier)
}

/// Rend le nom d'un fichier ou d'un dossier, sans son chemin.
pub fn dernier(chemin: &str) -> &str {
    chemin.rsplit('/').next().unwrap_or(chemin)
}

/// Fait un titre avec le nom d'un dossier ou d'un `.txt` : `partie_01` donne « Partie 1 ».
pub fn en_titre(chemin: &str) -> String {
    let chemin = sans_txt(chemin);
    let mut mots: Vec<String> = Vec::new();
    let mut avant = ' ';
    for c in dernier(chemin).chars() {
        let blanc = |c: char| c.is_whitespace() || matches!(c, '_' | '-');
        let nouveau = blanc(avant) || avant.is_ascii_digit() != c.is_ascii_digit();
        avant = c;
        match mots.last_mut() {
            _ if blanc(c) => {}
            // « 2e partie » : la fin de l'ordinal reste collée à son nombre.
            Some(mot) if !nouveau || mot.ends_with(|c: char| c.is_ascii_digit()) => mot.push(c),
            _ => mots.push(c.to_string()),
        }
    }
    let sans_zeros = |mot: &String| {
        let court = mot.trim_start_matches('0');
        let nombre = court.starts_with(|c: char| c.is_ascii_digit());
        if nombre {
            court.to_string()
        } else {
            mot.clone()
        }
    };
    let titre = mots.iter().map(sans_zeros).collect::<Vec<_>>().join(" ");
    let mut lettres = titre.chars();
    let premiere = lettres.next().into_iter().flat_map(char::to_uppercase);
    premiere.chain(lettres).collect()
}

/// Rend un nom sans son extension `.txt`, s'il l'a. « 1. Teil » reste entier.
pub fn sans_txt(nom: &str) -> &str {
    let court = nom
        .len()
        .checked_sub(4)
        .and_then(|fin| nom.split_at_checked(fin));
    match court {
        Some((avant, fin)) if fin.eq_ignore_ascii_case(".txt") => avant,
        _ => nom,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fic_15_le_nom_d_un_dossier_fait_un_titre() {
        for (nom, attendu) in [
            ("partie1", "Partie 1"),
            ("textes/partie_01", "Partie 1"),
            ("Partie II", "Partie II"),
            ("deuxième-partie", "Deuxième partie"),
            ("2e partie", "2e partie"),
            ("1. Teil", "1. Teil"),
            ("tome 10", "Tome 10"),
            ("textes/partie1.txt", "Partie 1"),
            ("часть 2", "Часть 2"),
        ] {
            assert_eq!(en_titre(nom), attendu, "{nom}");
        }
    }
}
