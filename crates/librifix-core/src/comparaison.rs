//! Ce qui change entre deux lectures du même livre (CMD-20).
//!
//! Une réponse est essayée, puis les deux livres sont comparés : les parties d'abord, puis les
//! doutes. Le core ne sait pas ce que la réponse voulait dire, il regarde seulement l'effet.

use std::collections::BTreeSet;

use librifix_contrat::livre::{Bloc, Livre, Partie, SortePartie, texte_seul};
use librifix_contrat::signalement::{Gravite, Signalement};

use crate::chaine::execution::Resultat;
use crate::doutes::questions;

/// Ce que change une réponse.
#[derive(Debug, Default)]
pub struct Consequences<'a> {
    /// Ce qui change dans les parties du livre.
    pub parties: Vec<Changement<'a>>,
    /// Les doutes qui disparaissent, en plus de celui auquel on répond.
    pub disparus: Vec<&'a Signalement>,
    /// Les doutes qui apparaissent.
    pub apparus: Vec<&'a Signalement>,
    /// Vrai si plus rien ne bloque, alors qu'un doute bloquait.
    pub debloque: bool,
    /// Combien de questions restent.
    pub restent: usize,
}

/// Un changement dans les parties du livre.
#[derive(Debug, PartialEq)]
pub enum Changement<'a> {
    /// Ces parties n'étaient pas dans le livre.
    Ajoutees(Vec<&'a Partie>),
    /// Ces parties n'y sont plus.
    Retirees(Vec<&'a Partie>),
    /// Ces parties changent de division. `None` : hors des divisions.
    Deplacees {
        /// Les parties, telles qu'elles seront.
        parties: Vec<&'a Partie>,
        /// La division qu'elles quittent.
        depuis: Option<&'a Partie>,
        /// Celle où elles vont.
        vers: Option<&'a Partie>,
    },
    /// Cette partie change de titre.
    Renommee {
        /// Avant la réponse.
        avant: &'a Partie,
        /// Après.
        apres: &'a Partie,
    },
    /// Le texte ou les notes de ces parties changent.
    Modifiees(Vec<&'a Partie>),
    /// Les parties d'une division, ou du livre, changent d'ordre.
    Ordre {
        /// La division, ou `None` pour le livre.
        dans: Option<&'a Partie>,
        /// Ses parties, dans leur nouvel ordre.
        parties: Vec<&'a Partie>,
    },
}

/// Compare deux lectures. `repondus` sont les doutes auxquels la réponse essayée répond.
pub fn comparer<'a>(
    avant: &'a Resultat,
    apres: &'a Resultat,
    repondus: &[Signalement],
) -> Consequences<'a> {
    let doutes = |resultat: &'a Resultat| {
        let signalements = resultat.signalements.iter();
        signalements.filter(|s| s.gravite > Gravite::Info)
    };
    let absents = |de: &'a Resultat, dans: &'a Resultat| -> Vec<&'a Signalement> {
        let absent = |s: &&Signalement| !doutes(dans).any(|autre| autre.est_le_meme(s));
        doutes(de).filter(absent).collect()
    };
    let mut disparus = absents(avant, apres);
    disparus.retain(|s| !repondus.iter().any(|repondu| repondu.est_le_meme(s)));
    Consequences {
        parties: comparer_livres(avant.livre.as_ref(), apres.livre.as_ref()),
        disparus,
        apparus: absents(apres, avant),
        debloque: bloque(avant) && !bloque(apres),
        restent: questions(&apres.signalements).len(),
    }
}

fn bloque(resultat: &Resultat) -> bool {
    let mut signalements = resultat.signalements.iter();
    signalements.any(|s| s.gravite == Gravite::Bloquant)
}

/// Résume le contenu d'une partie. L'identifiant d'un bloc est calculé à partir de ce qu'il
/// contient (LIV-7) : deux blocs différents n'ont pas le même.
fn contenu(partie: &Partie) -> Vec<&str> {
    let mut contenu: Vec<&str> = partie.blocs.iter().map(empreinte).collect();
    for note in &partie.notes {
        contenu.push(&note.marque);
        contenu.extend(note.blocs.iter().map(empreinte));
    }
    contenu
}

/// Rend l'identifiant d'un bloc, sans le numéro qui distingue les textes répétés.
fn empreinte(bloc: &Bloc) -> &str {
    bloc.id.split('#').next().unwrap_or_default()
}

/// Une partie, vue avec ce qui permet de la reconnaître dans l'autre livre.
struct Vue<'a> {
    partie: &'a Partie,
    /// La place de la division qui la contient.
    parent: Option<usize>,
    titre: String,
    /// Les lignes des sources d'où vient son texte.
    lignes: BTreeSet<(&'a str, u32)>,
}

fn relever<'a>(parties: &'a [Partie], parent: Option<usize>, vues: &mut Vec<Vue<'a>>) {
    for partie in parties {
        let origines = partie.blocs.iter().filter_map(|bloc| bloc.origine.as_ref());
        let lignes = origines.filter_map(|o| Some((o.fichier.as_deref()?, o.ligne?)));
        vues.push(Vue {
            partie,
            parent,
            titre: texte_seul(&partie.titre),
            lignes: lignes.collect(),
        });
        let ici = Some(vues.len() - 1);
        relever(&partie.sous_parties, ici, vues);
    }
}

fn comparer_livres<'a>(avant: Option<&'a Livre>, apres: Option<&'a Livre>) -> Vec<Changement<'a>> {
    let vues = |livre: Option<&'a Livre>| {
        let mut vues = Vec::new();
        relever(livre.map_or(&[], |livre| &livre.parties), None, &mut vues);
        vues
    };
    let (avant, apres) = (vues(avant), vues(apres));
    let anciennes = associer(&avant, &apres);
    let mut changements = Vec::new();

    let ajoutees = apres.iter().zip(&anciennes);
    let ajoutees = ajoutees.filter(|(_, ancienne)| ancienne.is_none());
    let ajoutees: Vec<&Partie> = ajoutees.map(|(vue, _)| vue.partie).collect();
    if !ajoutees.is_empty() {
        changements.push(Changement::Ajoutees(ajoutees));
    }
    let retirees = (0..avant.len()).filter(|i| !anciennes.contains(&Some(*i)));
    let retirees: Vec<&Partie> = retirees.map(|i| avant[i].partie).collect();
    if !retirees.is_empty() {
        changements.push(Changement::Retirees(retirees));
    }

    let modifiees = apres.iter().zip(&anciennes).filter(|(vue, ancienne)| {
        ancienne.is_some_and(|i| contenu(avant[i].partie) != contenu(vue.partie))
    });
    let modifiees: Vec<&Partie> = modifiees.map(|(vue, _)| vue.partie).collect();
    if !modifiees.is_empty() {
        changements.push(Changement::Modifiees(modifiees));
    }

    let mut deplacees: Vec<(Option<usize>, Option<usize>, Vec<&Partie>)> = Vec::new();
    let mut restees: Vec<Option<usize>> = vec![None; apres.len()];
    for (i, vue) in apres.iter().enumerate() {
        let Some(ancienne) = anciennes[i] else {
            continue;
        };
        if avant[ancienne].titre != vue.titre {
            changements.push(Changement::Renommee {
                avant: avant[ancienne].partie,
                apres: vue.partie,
            });
        }
        let depuis = avant[ancienne].parent;
        // Une division nouvelle n'a pas d'ancienne place : aller dedans est un déplacement.
        let meme = match (depuis, vue.parent) {
            (None, None) => true,
            (Some(depuis), Some(vers)) => anciennes[vers] == Some(depuis),
            _ => false,
        };
        if meme {
            restees[i] = Some(ancienne);
            continue;
        }
        let groupe = deplacees
            .iter_mut()
            .find(|(de, vers, _)| (*de, *vers) == (depuis, vue.parent));
        match groupe {
            Some((_, _, parties)) => parties.push(vue.partie),
            None => deplacees.push((depuis, vue.parent, vec![vue.partie])),
        }
    }
    for (depuis, vers, parties) in deplacees {
        changements.push(Changement::Deplacees {
            parties,
            depuis: depuis.map(|i| avant[i].partie),
            vers: vers.map(|i| apres[i].partie),
        });
    }

    let divisions = (0..apres.len()).map(Some);
    for dans in std::iter::once(None).chain(divisions) {
        let ici = (0..apres.len()).filter(|i| apres[*i].parent == dans);
        let restees: Vec<usize> = ici.clone().filter_map(|i| restees[i]).collect();
        if !restees.is_sorted() {
            changements.push(Changement::Ordre {
                dans: dans.map(|i| apres[i].partie),
                parties: ici.map(|i| apres[i].partie).collect(),
            });
        }
    }
    changements
}

/// Retrouve chaque partie du second livre dans le premier.
fn associer(avant: &[Vue], apres: &[Vue]) -> Vec<Option<usize>> {
    type Convient = fn(&Vue, &Vue) -> bool;
    // De la preuve la plus sûre à la moins sûre. Un identifiant ne suffit pas : le chapitre 1
    // d'une partie peut devenir un autre texte.
    let preuves: [Convient; 4] = [
        |a, b| !a.lignes.is_disjoint(&b.lignes),
        |a, b| a.titre == b.titre && a.partie.id == b.partie.id,
        |a, b| a.titre == b.titre && a.partie.genre.sorte == b.partie.genre.sorte,
        |a, b| a.partie.id == b.partie.id && a.partie.genre.sorte == SortePartie::Division,
    ];
    let mut anciennes = vec![None; apres.len()];
    let mut prises = vec![false; avant.len()];
    for convient in preuves {
        for (vue, ancienne) in apres.iter().zip(&mut anciennes) {
            if ancienne.is_some() {
                continue;
            }
            let mut libres = (0..avant.len()).filter(|i| !prises[*i]);
            if let Some(trouvee) = libres.find(|i| convient(&avant[*i], vue)) {
                prises[trouvee] = true;
                *ancienne = Some(trouvee);
            }
        }
    }
    anciennes
}

#[cfg(test)]
mod tests {
    use librifix_contrat::livre::{Contenu, Note, Objet, Origine, Paragraphe, Texte};

    use super::*;

    /// Écrit une partie : son identifiant, son titre, la première ligne de son texte (0 :
    /// aucun texte) et ce qu'elle contient.
    fn partie(id: &str, titre: &str, ligne: u32, dedans: Vec<Partie>) -> Partie {
        let nom = id.rsplit('/').next().unwrap_or(id);
        let sorte = if !nom.starts_with("part") {
            SortePartie::Chapitre
        } else {
            SortePartie::Division
        };
        let mut partie = Partie::new(sorte);
        partie.id = id.to_string();
        partie.titre = vec![Texte::brut(titre)];
        partie.sous_parties = dedans;
        if ligne > 0 {
            let mut bloc = Bloc::new(Contenu::Paragraphe(Paragraphe::default()));
            bloc.origine = Some(Origine {
                fichier: Some("a.txt".to_string()),
                ligne: Some(ligne),
                ..Origine::default()
            });
            partie.blocs.push(bloc);
        }
        partie
    }

    fn chapitre(id: &str, titre: &str, ligne: u32) -> Partie {
        partie(id, titre, ligne, Vec::new())
    }

    /// Montre les changements : `+A`, `-A`, `A : I > II`, `A = B`, `I : B A`.
    fn changements(avant: Vec<Partie>, apres: Vec<Partie>) -> Vec<String> {
        let (avant, apres) = (Livre::new(avant), Livre::new(apres));
        let titre = |partie: &Partie| texte_seul(&partie.titre);
        let titres = |parties: &[&Partie]| {
            let titres = parties.iter().map(|partie| titre(partie));
            titres.collect::<Vec<_>>().join(" ")
        };
        let lieu = |partie: Option<&Partie>| partie.map_or("livre".to_string(), titre);
        let montrer = |changement: Changement| match changement {
            Changement::Ajoutees(parties) => format!("+{}", titres(&parties)),
            Changement::Retirees(parties) => format!("-{}", titres(&parties)),
            Changement::Deplacees {
                parties,
                depuis,
                vers,
            } => format!("{} : {} > {}", titres(&parties), lieu(depuis), lieu(vers)),
            Changement::Renommee { avant, apres } => {
                format!("{} = {}", titre(avant), titre(apres))
            }
            Changement::Modifiees(parties) => format!("~{}", titres(&parties)),
            Changement::Ordre { dans, parties } => {
                format!("{} : {}", lieu(dans), titres(&parties))
            }
        };
        let changements = comparer_livres(Some(&avant), Some(&apres));
        changements.into_iter().map(montrer).collect()
    }

    #[test]
    fn cmd_20_deux_livres_pareils_n_ont_aucun_changement() {
        let livre = || {
            let dedans = vec![chapitre("part-1/chapter-1", "A", 3)];
            vec![partie("part-1", "I", 0, dedans), chapitre("x", "B", 0)]
        };
        assert!(changements(livre(), livre()).is_empty());
    }

    #[test]
    fn cmd_20_les_parties_ajoutees_retirees_et_renommees() {
        let avant = vec![chapitre("chapter-1", "A", 3), chapitre("chapter-2", "B", 0)];
        let apres = vec![
            chapitre("chapter-1", "A2", 3),
            chapitre("chapter-3", "C", 9),
        ];
        assert_eq!(changements(avant, apres), ["+C", "-B", "A = A2"]);
        // Le même identifiant peut cacher un autre texte.
        let avant = vec![chapitre("chapter-1", "A", 3)];
        let apres = vec![chapitre("chapter-1", "B", 9)];
        assert_eq!(changements(avant, apres), ["+B", "-A"]);
        // Mais une division sans texte se reconnaît à son identifiant.
        let division = |titre| vec![partie("part-1", titre, 0, vec![chapitre("c", "A", 3)])];
        assert_eq!(changements(division("I"), division("II")), ["I = II"]);
    }

    #[test]
    fn cmd_20_les_parties_deplacees_sont_groupees() {
        let avant = vec![
            chapitre("chapter-1", "A", 3),
            chapitre("chapter-2", "B", 0),
            chapitre("chapter-3", "C", 9),
        ];
        let dedans = vec![
            chapitre("part-1/chapter-1", "A", 3),
            chapitre("part-1/chapter-2", "B", 0),
        ];
        let apres = vec![
            partie("part-1", "I", 0, dedans),
            chapitre("chapter-3", "C", 9),
        ];
        assert_eq!(changements(avant, apres), ["+I", "A B : livre > I"]);

        // Deux chapitres du même titre : leur texte les distingue.
        let deux = |un, deux| {
            vec![
                partie(
                    "part-1",
                    "I",
                    0,
                    vec![chapitre("part-1/chapter-1", "A", un)],
                ),
                partie(
                    "part-2",
                    "II",
                    0,
                    vec![chapitre("part-2/chapter-1", "A", deux)],
                ),
            ]
        };
        let attendu = ["A : II > I", "A : I > II"];
        assert_eq!(changements(deux(3, 9), deux(9, 3)), attendu);
    }

    #[test]
    fn cmd_20_une_partie_n_est_pas_prise_pour_une_autre() {
        // Deux chapitres sans texte, au même titre : seul leur identifiant les distingue.
        let division = |id: &str, titre| {
            let dedans = vec![chapitre(&format!("{id}/chapter-1"), "A", 0)];
            partie(id, titre, 0, dedans)
        };
        let avant = vec![division("part-1", "I"), division("part-2", "II")];
        let apres = vec![division("part-2", "II"), division("part-1", "I")];
        assert_eq!(changements(avant, apres), ["livre : II I"]);
        // Une partie qui arrive dans une division n'en change pas l'ordre.
        let avant = vec![
            chapitre("b", "B", 0),
            partie("part-1", "I", 0, vec![chapitre("a", "A", 0)]),
        ];
        let dedans = vec![chapitre("a", "A", 0), chapitre("c", "B", 0)];
        let apres = vec![partie("part-1", "I", 0, dedans)];
        assert_eq!(changements(avant, apres), ["B : livre > I"]);
    }

    #[test]
    fn cmd_20_un_nouvel_ordre_est_dit_la_ou_il_change() {
        let livre = |un, deux| {
            let dedans = vec![chapitre("x", un, 0), chapitre("y", deux, 0)];
            vec![partie("part-1", "I", 0, dedans), chapitre("z", "C", 0)]
        };
        assert_eq!(changements(livre("A", "B"), livre("B", "A")), ["I : B A"]);
        // Une partie ajoutée entre deux autres ne change pas leur ordre.
        let avant = vec![chapitre("a", "A", 0), chapitre("b", "B", 0)];
        let apres = vec![
            chapitre("a", "A", 0),
            chapitre("n", "N", 0),
            chapitre("b", "B", 0),
        ];
        assert_eq!(changements(avant, apres), ["+N"]);
    }

    #[test]
    fn cmd_20_un_texte_change_meme_si_rien_n_est_ajoute() {
        let livre = |bloc: &str, note: &str| {
            let mut partie = chapitre("chapter-1", "A", 3);
            partie.blocs[0].id = bloc.to_string();
            let mut dedans = Bloc::new(Contenu::Paragraphe(Paragraphe::default()));
            dedans.id = note.to_string();
            partie.notes.push(Note {
                id: "chapter-1/note-1".to_string(),
                marque: "1".to_string(),
                blocs: vec![dedans],
                extensions: Objet::new(),
                inconnus: Objet::new(),
            });
            vec![partie, chapitre("chapter-2", "B", 0)]
        };
        assert_eq!(
            changements(livre("b-1", "b-2"), livre("b-9", "b-2")),
            ["~A"]
        );
        assert_eq!(
            changements(livre("b-1", "b-2"), livre("b-1", "b-9")),
            ["~A"]
        );
        // Un texte répété peut changer de numéro sans changer.
        assert!(changements(livre("b-1", "b-2"), livre("b-1#2", "b-2")).is_empty());
    }

    #[test]
    fn cmd_20_les_doutes_qui_changent() {
        let doute = |code: &str| Signalement::a_verifier(code).dans("a.txt", 1);
        let resultat = |codes: &[&str]| Resultat {
            livre: None,
            signalements: codes.iter().map(|code| doute(code)).collect(),
            ..Resultat::default()
        };
        let avant = resultat(&["repondu", "reste", "disparu"]);
        let mut apres = resultat(&["reste", "nouveau"]);
        apres.signalements.push(Signalement::info("information"));
        let consequences = comparer(&avant, &apres, &[doute("repondu")]);
        let codes = |doutes: &[&Signalement]| -> Vec<String> {
            doutes.iter().map(|doute| doute.code.clone()).collect()
        };
        assert_eq!(codes(&consequences.disparus), ["disparu"]);
        assert_eq!(codes(&consequences.apparus), ["nouveau"]);
        assert_eq!(consequences.restent, 2);
        assert!(!consequences.debloque);
        let mut bloque = resultat(&["reste"]);
        bloque.signalements.push(Signalement::bloquant("bloquant"));
        assert!(comparer(&bloque, &apres, &[]).debloque);
        assert!(!comparer(&bloque, &bloque, &[]).debloque);
    }
}
