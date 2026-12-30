//! Ce que change chaque réponse, avant de la choisir : `inspect --preview 4` (CMD-20).

use librifix_contrat::livre::{Livre, Partie, texte_seul};
use librifix_core::chaine::execution::Resultat;
use librifix_core::comparaison::{Changement, Consequences, comparer};

use crate::affichage::{EXEMPLES, montrer_reponses, montrer_signalement, montrer_tout, raccourcir};
use crate::arguments::Communes;
use crate::bilan::Bilan;
use crate::doutes::{montrer_question, nommer};
use crate::langue::Langue;
use crate::reponses::Apercu;

/// Compose la question, avec les conséquences sous chaque réponse.
pub fn montrer(apercu: &Apercu, avant: &Resultat, langue: &Langue, communes: Communes) -> String {
    let suite = |rang: usize| {
        let Some(Some(essai)) = apercu.essais.get(rang) else {
            return Vec::new();
        };
        let consequences = comparer(avant, &essai.resultat, &essai.repondus);
        let comptes = comparer_comptes(avant, &essai.resultat, langue);
        montrer_consequences(&consequences, comptes, langue, communes)
    };
    let question = montrer_question(&apercu.question, langue, communes, suite);
    let titre = nommer(&apercu.question.sujet, langue);
    let mut sections: Vec<String> = montrer_reponses(avant, langue, communes)
        .into_iter()
        .collect();
    sections.push(format!("{titre}\n{question}"));
    let exemple = [("question", apercu.numero.as_str().into())];
    sections.push(langue.dire_avec("preview-how", &exemple));
    sections.join("\n\n")
}

fn montrer_consequences(
    consequences: &Consequences,
    comptes: Vec<String>,
    langue: &Langue,
    communes: Communes,
) -> Vec<String> {
    let changements = consequences.parties.iter();
    let mut lignes: Vec<String> = changements
        .map(|changement| montrer_changement(changement, langue, communes))
        .collect();
    if !comptes.is_empty() {
        lignes.push(comptes.join(", "));
    }
    if lignes.is_empty() {
        lignes.push(langue.dire("preview-same"));
    }
    if consequences.debloque {
        lignes.push(langue.dire("preview-unblocked"));
    }
    if !consequences.disparus.is_empty() {
        lignes.push(langue.compter("preview-gone", consequences.disparus.len()));
    }
    let apparus = &consequences.apparus;
    if !apparus.is_empty() {
        lignes.push(langue.compter("preview-new", apparus.len()));
        let montres = combien(apparus.len(), communes);
        for doute in &apparus[..montres] {
            lignes.push(format!("  {}", montrer_signalement(doute, langue)));
        }
        if montres < apparus.len() {
            let reste = apparus.len() - montres;
            let autres = langue.dire_avec("and-others", &[("count", reste.into())]);
            lignes.push(format!("  {autres}"));
        }
    }
    lignes.push(match consequences.restent {
        0 => langue.dire("preview-none-left"),
        reste => langue.compter("preview-left", reste),
    });
    // Le détail d'une ligne est décalé, sans point devant.
    let marquer = |ligne: &String| match ligne.strip_prefix("  ") {
        Some(detail) => format!("    {detail}"),
        None => format!("· {ligne}"),
    };
    lignes.iter().map(marquer).collect()
}

/// Dit combien d'éléments montrer : remplacer le dernier par « et 1 autre » ne sert à rien.
fn combien(nombre: usize, communes: Communes) -> usize {
    if montrer_tout(communes) || nombre <= EXEMPLES + 1 {
        nombre
    } else {
        EXEMPLES
    }
}

fn montrer_changement(changement: &Changement, langue: &Langue, communes: Communes) -> String {
    let liste = |parties: &[&Partie]| {
        let montres = combien(parties.len(), communes);
        let titres = parties[..montres]
            .iter()
            .map(|partie| titrer(partie, langue));
        let mut texte = titres.collect::<Vec<_>>().join(", ");
        if montres < parties.len() {
            let reste = parties.len() - montres;
            texte.push(' ');
            texte.push_str(&langue.dire_avec("preview-more", &[("count", reste.into())]));
        }
        texte
    };
    let lieu = |partie: Option<&Partie>| match partie {
        Some(partie) => titrer(partie, langue),
        None => langue.dire("preview-outside"),
    };
    match changement {
        Changement::Ajoutees(parties) => {
            langue.dire_avec("preview-added", &[("parts", liste(parties).into())])
        }
        Changement::Retirees(parties) => {
            langue.dire_avec("preview-removed", &[("parts", liste(parties).into())])
        }
        Changement::Deplacees {
            parties,
            depuis,
            vers,
        } => {
            let valeurs = [
                ("parts", liste(parties).into()),
                ("from", lieu(*depuis).into()),
                ("to", lieu(*vers).into()),
            ];
            let code = match (depuis, vers) {
                (None, _) => "preview-moved-in",
                (_, None) => "preview-moved-out",
                _ => "preview-moved",
            };
            let phrase = langue.dire_avec(code, &valeurs);
            // Les notes d'un chapitre le suivent toujours : autant le dire.
            match parties.iter().map(|partie| partie.notes.len()).sum() {
                0 => phrase,
                notes => format!("{phrase}, {}", langue.compter("preview-notes", notes)),
            }
        }
        Changement::Modifiees(parties) => {
            langue.dire_avec("preview-changed", &[("parts", liste(parties).into())])
        }
        Changement::Renommee { avant, apres } => {
            let valeurs = [
                ("before", titrer(avant, langue).into()),
                ("after", titrer(apres, langue).into()),
            ];
            langue.dire_avec("preview-renamed", &valeurs)
        }
        Changement::Ordre { dans, parties } => {
            let valeurs = [("parts", liste(parties).into()), ("in", lieu(*dans).into())];
            let code = if dans.is_some() {
                "preview-order-in"
            } else {
                "preview-order"
            };
            langue.dire_avec(code, &valeurs)
        }
    }
}

/// Rend le titre d'une partie entre guillemets, ou son identifiant si elle n'en a pas.
fn titrer(partie: &Partie, langue: &Langue) -> String {
    let titre = raccourcir(&texte_seul(&partie.titre));
    let titre = if titre.is_empty() {
        partie.id.clone()
    } else {
        titre
    };
    langue.dire_avec("quoted", &[("text", titre.into())])
}

/// Rend ce qui change dans le texte : `+1 paragraphe`, `-1 intertitre`.
fn comparer_comptes(avant: &Resultat, apres: &Resultat, langue: &Langue) -> Vec<String> {
    let bilan = |livre: Option<&Livre>| {
        let mut total = Bilan::default();
        let mut a_voir: Vec<&Partie> = livre.map_or(Vec::new(), |l| l.parties.iter().collect());
        while let Some(partie) = a_voir.pop() {
            total.ajouter(Bilan::new(partie));
            a_voir.extend(&partie.sous_parties);
        }
        total
    };
    let (avant, apres) = (bilan(avant.livre.as_ref()), bilan(apres.livre.as_ref()));
    let comptes = [
        ("paragraph", avant.paragraphes, apres.paragraphes),
        ("heading", avant.intertitres, apres.intertitres),
        ("image", avant.images, apres.images),
        ("note", avant.notes, apres.notes),
    ];
    let comptes = comptes
        .into_iter()
        .filter(|(_, avant, apres)| avant != apres);
    comptes
        .map(|(chose, avant, apres)| {
            let signe = if apres > avant { '+' } else { '-' };
            format!("{signe}{}", langue.compter(chose, apres.abs_diff(avant)))
        })
        .collect()
}
