//! Le plan du livre : ses divisions, comme « Première partie », et l'ordre des parties.
//!
//! Il vient des dossiers, de la table des matières de l'auteur, ou des deux. Ce fichier range
//! les parties, il ne regarde pas ce qu'elles contiennent. Aucune ne peut disparaître : celles que la table ne cite pas
//! gardent leur place à côté de leurs voisines.

use librifix_contrat::livre::{self, SortePartie, Texte};

/// Une ligne de la table des matières, une fois comprise.
#[derive(Debug, Clone, PartialEq)]
pub enum Ligne {
    /// Une partie du livre, par sa place dans l'ordre ordinaire.
    Partie(usize),
    /// Une division, avec son titre et le dossier qui porte ce nom.
    Division(String, Option<usize>),
    /// Un titre à l'intérieur d'une partie, ou une ligne inconnue.
    Autre,
}

/// Un élément du plan.
#[derive(Debug, Clone, PartialEq)]
pub enum Noeud {
    Partie(usize),
    Division(Division, Vec<Noeud>),
}

/// Une division du plan, sans son contenu.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Division {
    /// Son titre, si elle n'a pas de texte pour lui en donner un.
    pub titre: String,
    /// Son numéro. Sans lui, elle prend celui de sa place.
    pub numero: Option<u32>,
    /// Le texte qui lui donne son titre et son introduction, comme `partie1.txt`.
    pub texte: Option<usize>,
    /// Le dossier d'où elle vient, par sa place parmi les divisions trouvées.
    pub dossier: Option<usize>,
}

/// Une division dont on lit encore le contenu.
struct Ouverte {
    retrait: usize,
    /// Vrai si ses chapitres ne sont pas en retrait sous elle.
    plate: bool,
    titre: String,
    dossier: Option<usize>,
    contenu: Vec<Noeud>,
}

/// Construit le plan, avec les parties citées. `lignes` donne le retrait de chaque ligne de la
/// table. Quand les retraits ne disent rien, `appartient` dit si une partie suit une division,
/// d'après le dossier de celle-ci et la première partie qu'elle contient.
pub fn ranger(
    lignes: &[(usize, Ligne)],
    appartient: impl Fn(usize, Option<usize>, Option<usize>) -> bool,
) -> Vec<Noeud> {
    let mut plan = Vec::new();
    let mut ouvertes: Vec<Ouverte> = Vec::new();
    for (i, (retrait, ligne)) in lignes.iter().enumerate() {
        match ligne {
            Ligne::Autre => {}
            Ligne::Division(titre, dossier) => {
                fermer(&mut plan, &mut ouvertes, |ouverte| {
                    *retrait > ouverte.retrait
                });
                let mut suite = lignes[i + 1..].iter();
                let premiere = suite.find(|(_, ligne)| matches!(ligne, Ligne::Partie(_)));
                ouvertes.push(Ouverte {
                    retrait: *retrait,
                    plate: premiere.is_some_and(|(dessous, _)| dessous <= retrait),
                    titre: titre.clone(),
                    dossier: *dossier,
                    contenu: Vec::new(),
                });
            }
            Ligne::Partie(partie) => {
                fermer(&mut plan, &mut ouvertes, |ouverte| {
                    let premiere = feuilles(&ouverte.contenu).first().copied();
                    let meme = ouverte.plate
                        && *retrait == ouverte.retrait
                        && appartient(*partie, ouverte.dossier, premiere);
                    *retrait > ouverte.retrait || meme
                });
                let contenu = ouvertes.last_mut().map_or(&mut plan, |o| &mut o.contenu);
                contenu.push(Noeud::Partie(*partie));
            }
        }
    }
    fermer(&mut plan, &mut ouvertes, |_| false);
    plan
}

/// Ferme les divisions, de la plus profonde à la plus haute, jusqu'à une qu'il faut garder.
fn fermer(plan: &mut Vec<Noeud>, ouvertes: &mut Vec<Ouverte>, garder: impl Fn(&Ouverte) -> bool) {
    while let Some(ouverte) = ouvertes.pop_if(|ouverte| !garder(ouverte)) {
        let contenu = ouvertes.last_mut().map_or(&mut *plan, |o| &mut o.contenu);
        let division = Division {
            titre: ouverte.titre,
            dossier: ouverte.dossier,
            ..Division::default()
        };
        contenu.push(Noeud::Division(division, ouverte.contenu));
    }
}

/// Ajoute les parties que la table ne cite pas, chacune après celle qui la précède dans
/// l'ordre ordinaire, que donne `parties`.
pub fn ajouter_oubliees(plan: &mut Vec<Noeud>, parties: &[usize], sortes: &[&SortePartie]) {
    for (i, partie) in parties.iter().copied().enumerate() {
        if feuilles(plan).contains(&partie) {
            continue;
        }
        let precedente = i.checked_sub(1).map(|i| parties[i]);
        let Some(precedente) = precedente else {
            plan.insert(0, Noeud::Partie(partie));
            continue;
        };
        // Un chapitre oublié reste dans la division du chapitre d'avant. Une annexe, non.
        let chapitre = SortePartie::Chapitre;
        let suite = *sortes[partie] == chapitre && *sortes[precedente] == chapitre;
        inserer(plan, precedente, partie, suite);
    }
}

/// Insère une partie juste après une autre, dans sa division si `dedans` est vrai.
fn inserer(noeuds: &mut Vec<Noeud>, precedente: usize, partie: usize, dedans: bool) -> bool {
    if dedans {
        for noeud in noeuds.iter_mut() {
            if let Noeud::Division(_, contenu) = noeud
                && inserer(contenu, precedente, partie, dedans)
            {
                return true;
            }
        }
    }
    let contient = |noeud: &Noeud| feuilles(std::slice::from_ref(noeud)).contains(&precedente);
    let place = noeuds.iter().position(contient);
    if let Some(place) = place {
        noeuds.insert(place + 1, Noeud::Partie(partie));
    }
    place.is_some()
}

/// Rend les parties dans l'ordre du plan.
pub fn feuilles(noeuds: &[Noeud]) -> Vec<usize> {
    let de_noeud = |noeud: &Noeud| match noeud {
        Noeud::Partie(partie) => vec![*partie],
        Noeud::Division(_, contenu) => feuilles(contenu),
    };
    noeuds.iter().flat_map(de_noeud).collect()
}

/// Rend le texte de chaque élément du plan, division comprise, dans l'ordre de lecture.
/// `None` : une division sans texte à elle.
pub fn textes(noeuds: &[Noeud]) -> Vec<Option<usize>> {
    let de_noeud = |noeud: &Noeud| match noeud {
        Noeud::Partie(partie) => vec![Some(*partie)],
        Noeud::Division(division, contenu) => {
            let mut textes_du_contenu = textes(contenu);
            textes_du_contenu.insert(0, division.texte);
            textes_du_contenu
        }
    };
    noeuds.iter().flat_map(de_noeud).collect()
}

/// Remet le plan dans l'ordre ordinaire, sans défaire les divisions.
pub fn trier(noeuds: &mut [Noeud]) {
    for noeud in noeuds.iter_mut() {
        if let Noeud::Division(_, contenu) = noeud {
            trier(contenu);
        }
    }
    noeuds.sort_by_key(|noeud| feuilles(std::slice::from_ref(noeud)).into_iter().min());
}

/// Range les parties du livre selon le plan. Chaque partie est prise une seule fois.
pub fn appliquer(plan: Vec<Noeud>, parties: &mut [Option<livre::Partie>]) -> Vec<livre::Partie> {
    let mut rangees = Vec::new();
    let mut numero = 0;
    for noeud in plan {
        match noeud {
            Noeud::Partie(partie) => rangees.extend(parties[partie].take()),
            Noeud::Division(division, contenu) => {
                numero += 1;
                let mut partie = livre::Partie::new(SortePartie::Division);
                // Ses notes sont déjà dans la partie créée pour son texte.
                if let Some(texte) = division.texte.and_then(|texte| parties[texte].take()) {
                    partie = texte;
                }
                partie.genre.numero = division.numero.or(Some(numero));
                partie.titre = vec![Texte::brut(&division.titre)];
                partie.sous_parties = appliquer(contenu, parties);
                rangees.push(partie);
            }
        }
    }
    rangees
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Range des chapitres, sauf la dernière partie, un épilogue, et montre le plan :
    /// `0 [A 1 2] 3`.
    fn plan(lignes: &[(usize, &str)], nombre: usize) -> String {
        let lignes: Vec<(usize, Ligne)> = lignes
            .iter()
            .map(|(retrait, texte)| {
                let ligne = match texte.parse() {
                    Ok(partie) => Ligne::Partie(partie),
                    Err(_) if *texte == "-" => Ligne::Autre,
                    Err(_) => Ligne::Division(texte.to_string(), None),
                };
                (*retrait, ligne)
            })
            .collect();
        let mut sortes = vec![&SortePartie::Chapitre; nombre];
        sortes[nombre - 1] = &SortePartie::Epilogue;
        let chapitre = |p: usize, _, _| *sortes[p] == SortePartie::Chapitre;
        let mut plan = ranger(&lignes, chapitre);
        let parties: Vec<usize> = (0..nombre).collect();
        ajouter_oubliees(&mut plan, &parties, &sortes);
        montrer(&plan)
    }

    fn montrer(noeuds: &[Noeud]) -> String {
        let montrer_noeud = |noeud: &Noeud| match noeud {
            Noeud::Partie(partie) => partie.to_string(),
            Noeud::Division(d, contenu) => format!("[{} {}]", d.titre, montrer(contenu)),
        };
        noeuds
            .iter()
            .map(montrer_noeud)
            .collect::<Vec<_>>()
            .join(" ")
    }

    #[test]
    fn fic_11_les_retraits_donnent_les_divisions() {
        let table = [
            (0, "A"),
            (2, "0"),
            (4, "-"),
            (2, "1"),
            (0, "B"),
            (2, "2"),
            (0, "3"),
        ];
        assert_eq!(plan(&table, 4), "[A 0 1] [B 2] 3");
        let table = [(0, "A"), (2, "B"), (4, "0"), (2, "C"), (4, "1"), (0, "2")];
        assert_eq!(plan(&table, 3), "[A [B 0] [C 1]] 2");
    }

    #[test]
    fn fic_11_sans_retrait_une_division_prend_les_chapitres_qui_suivent() {
        let table = [
            (0, "A"),
            (0, "0"),
            (2, "-"),
            (0, "1"),
            (0, "B"),
            (0, "2"),
            (0, "3"),
        ];
        assert_eq!(plan(&table, 4), "[A 0 1] [B 2] 3");
    }

    #[test]
    fn fic_12_l_ordre_est_celui_de_la_table_et_rien_ne_disparait() {
        assert_eq!(plan(&[(0, "2"), (0, "0")], 4), "2 3 0 1");
        assert_eq!(plan(&[], 3), "0 1 2");
        // Le chapitre 1 oublié reste avec le 0, l'épilogue oublié sort de la division.
        let table = [(0, "A"), (2, "0"), (0, "B"), (2, "2")];
        assert_eq!(plan(&table, 4), "[A 0 1] [B 2] 3");
        assert_eq!(plan(&[(0, "1"), (0, "2")], 3), "0 1 2");
    }

    #[test]
    fn fic_12_l_ordre_ordinaire_peut_etre_remis() {
        let division = |titre: &str, contenu| {
            let titre = titre.to_string();
            Noeud::Division(
                Division {
                    titre,
                    ..Division::default()
                },
                contenu,
            )
        };
        let mut plan = vec![
            Noeud::Partie(3),
            division("A", vec![Noeud::Partie(2), Noeud::Partie(1)]),
            Noeud::Partie(0),
        ];
        trier(&mut plan);
        assert_eq!(montrer(&plan), "0 [A 1 2] 3");
    }
}
