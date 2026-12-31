//! La table des matières de l'auteur, croisée avec les fichiers (FIC-17).

use std::collections::{BTreeMap, BTreeSet};

use librifix_contrat::livre::SortePartie;
use librifix_contrat::signalement::Signalement;

use super::separation::{Separee, lire_lignes};
use crate::convention::Convention;
use crate::structure::croisement::{self, Desaccord};
use crate::structure::divisions::{self, Division, Noeud};
use crate::structure::fichiers::{Classement, PartieTrouvee};
use crate::structure::ordre::Sujet;
use crate::structure::sommaire::{self, Table};
use crate::texte::extrait;

/// Lit la table des matières de l'auteur, s'il y en a une.
pub fn lire_table(
    classement: &Classement,
    separees: &[Separee],
    convention: &Convention,
    signalements: &mut Vec<Signalement>,
) -> Table {
    let Some(table) = classement.table else {
        let doutes = classement.doutes.iter();
        signalements.extend(doutes.map(|doute| doute.signalement.clone()));
        return Table {
            annonces: vec![BTreeMap::new(); separees.len()],
            plan: classement.plan.clone(),
            titres: Vec::new(),
        };
    };
    let parties: Vec<sommaire::Partie> = classement
        .parties
        .iter()
        .zip(separees)
        .map(|(trouvee, separee)| sommaire::Partie {
            fichier: separee.fichier,
            genre: &trouvee.genre,
            titre: &separee.titre,
            corps: &separee.corps,
            division: trouvee.division,
        })
        .collect();
    let lignes = lire_lignes(&table.lignes, &table.chemin, signalements);
    let dossiers = &classement.dossiers;
    let (mut lue, trouves) = sommaire::lire(&table.chemin, &lignes, &parties, dossiers, convention);
    signalements.extend(trouves);
    (lue.plan, lue.titres) = croiser(&lue.plan, classement, separees, convention, signalements);
    lue
}

/// Croise la table et les dossiers, et dit ce qui ne s'accorde pas (FIC-17). Rend le plan, et
/// les titres que l'utilisateur a choisi de prendre dans la table.
fn croiser(
    table: &[Noeud],
    classement: &Classement,
    separees: &[Separee],
    convention: &Convention,
    signalements: &mut Vec<Signalement>,
) -> (Vec<Noeud>, Vec<(usize, String)>) {
    let dossiers = &classement.dossiers;
    let trouvees = &classement.parties;
    let est_un_texte = |p: usize| trouvees[p].genre.sorte == SortePartie::Division;
    let texte_de = |d: usize| {
        (0..trouvees.len()).find(|p| est_un_texte(*p) && trouvees[*p].division == Some(d))
    };
    let regles = croisement::Dossiers {
        contient: &|p, d| dossiers.remonter(trouvees[p].division).any(|m| m == d),
        sans_contenu: &|d| {
            Some(Division {
                titre: String::new(),
                numero: dossiers.divisions[d].numero,
                texte: texte_de(d),
                dossier: Some(d),
            })
        },
        est_un_texte: &est_un_texte,
    };
    let sortes: Vec<&SortePartie> = trouvees.iter().map(|p| &p.genre.sorte).collect();
    let mut complete = croisement::completer(table, &sortes, &regles);
    let reponses = &convention.reponses;
    let repondu = |code: &str, p: usize| {
        let place = situer(&trouvees[p], Signalement::a_verifier(code));
        reponses.a(&place).map(str::to_string)
    };
    let suit = |code: &str, p: usize| repondu(code, p).as_deref() == Some("follow-contents");
    // Les divisions où l'utilisateur préfère l'ordre des fichiers.
    let garde = |choix: Option<&str>| choix == Some("follow-files");
    let des_parties = (0..trouvees.len())
        .filter(|p| garde(repondu("contents-order-differs", *p).as_deref()))
        .map(|p| trouvees[p].division);
    let des_dossiers = dossiers
        .divisions
        .iter()
        .filter(|division| garde(reponses.pour("contents-order-differs", &division.chemin, None)));
    let des_dossiers = des_dossiers.map(|division| division.parent);
    let comme_les_fichiers: BTreeSet<Option<usize>> = des_parties.chain(des_dossiers).collect();
    let choix = croisement::Choix {
        suit_la_table: &|p| {
            suit("contents-other-folder", p) || suit("contents-outside-division", p)
        },
        // L'ordre choisi dans les réglages l'emporte aussi sur celui de la table.
        ordonner: &|d| convention.ordre.is_empty() && !comme_les_fichiers.contains(&d),
    };
    if dossiers.divisions.is_empty() {
        if !(choix.ordonner)(None) {
            divisions::trier(&mut complete);
        }
        return (complete, Vec::new());
    }
    let plan = classement.plan.clone();
    let mut croise = croisement::croiser(plan, table, &complete, &regles, &choix);
    let mut titres_choisis = Vec::new();

    let nom_table = classement.table.map_or("", |table| table.chemin.as_str());
    for desaccord in &croise.desaccords {
        let (code, partie, titre) = match desaccord {
            Desaccord::AutreDossier(p, titre) => ("contents-other-folder", Some(*p), titre),
            Desaccord::HorsDuTitre(p, titre) => ("contents-outside-division", Some(*p), titre),
            Desaccord::Division(titre) => ("contents-division-unused", None, titre),
        };
        // Deux réponses contraires : c'est à l'utilisateur de choisir. La lecture provisoire ne
        // perd rien, donc rien ne bloque (FIC-18).
        let signalement = Signalement::a_verifier(code)
            .avec("text", titre.as_str())
            .avec("contents", nom_table);
        signalements.push(match partie {
            Some(p) => situer(&trouvees[p], signalement),
            None => signalement.dans_fichier(nom_table),
        });
    }
    for (d, titre) in &croise.titres {
        let dossier = dossiers.divisions[*d].chemin.as_str();
        tracing::debug!(
            dossier,
            titre = extrait(titre),
            "division trouvée dans la table"
        );
        let texte = texte_de(*d);
        if let Some(texte) = texte
            && reponses.pour("contents-title-differs", dossier, None) == Some("title-from-contents")
        {
            titres_choisis.push((texte, titre.clone()));
            continue;
        }
        let ecrit = texte.and_then(|texte| separees[texte].titre.first());
        let ecrit = ecrit.map(|ligne| sommaire::texte_du_titre(ligne, convention));
        if let Some(ecrit) = ecrit
            && sommaire::titres_differents(titre, &ecrit, convention)
        {
            let signalement = Signalement::a_verifier("contents-title-differs")
                .avec("text", titre.as_str())
                .avec("title", ecrit)
                .avec("contents", nom_table);
            signalements.push(signalement.dans_fichier(&dossiers.divisions[*d].chemin));
        }
    }
    croisement::nommer(&mut croise.plan, &croise.titres);

    // La table lève une partie des doutes.
    let citees: BTreeSet<usize> = divisions::feuilles(table).into_iter().collect();
    let citee = |sujet: &Sujet| match sujet {
        Sujet::Ordre(d) => citees.iter().any(|p| (regles.contient)(*p, *d)),
        Sujet::Titre(d) => croise.titres.contains_key(d),
        Sujet::HorsDivision(division) => {
            let mut dehors = (0..trouvees.len()).filter(|p| {
                sortes[*p] == &SortePartie::Chapitre && trouvees[*p].division == *division
            });
            dehors.all(|p| citees.contains(&p))
        }
        Sujet::Chapitre(division, ligne) => citees.iter().any(|p| {
            let debut = trouvees[*p].etendue.as_ref().map(|etendue| etendue.start);
            trouvees[*p].division == *division && debut == Some(*ligne)
        }),
        Sujet::Trou => false,
    };
    let restants = classement
        .doutes
        .iter()
        .filter(|doute| !citee(&doute.sujet));
    signalements.extend(restants.map(|doute| doute.signalement.clone()));
    for (d, division) in dossiers.divisions.iter().enumerate() {
        if division.sans_contenu && !croisement::dossiers_de(&croise.plan).contains(&d) {
            // FIC-15 : ni la table ni un dossier ne dit ce qu'elle contient.
            let signalement = Signalement::bloquant("division-without-folder");
            signalements.push(signalement.dans_fichier(&division.chemin));
        }
    }
    (croise.plan, titres_choisis)
}

/// Cherche les parties que la table met dans un autre ordre que leurs numéros, ou que le
/// fichier où elles se suivent (FIC-17).
pub fn chercher_ordres_contraires(plan: &[Noeud], classement: &Classement) -> Vec<Signalement> {
    let Some(table) = classement.table else {
        return Vec::new();
    };
    let trouvees = &classement.parties;
    let contraire = |ici: Signalement, avant: &str| {
        ici.avec("other", avant)
            .avec("contents", table.chemin.as_str())
    };
    let mut signalements = Vec::new();
    let mut dernieres: BTreeMap<(Option<usize>, usize), usize> = BTreeMap::new();
    for p in divisions::feuilles(plan) {
        let partie = &trouvees[p];
        let Some(avant) = dernieres.insert((partie.division, partie.rang), p) else {
            continue;
        };
        let avant = &trouvees[avant];
        let recule = match (&avant.etendue, &partie.etendue) {
            (Some(a), Some(b)) if avant.texte.chemin == partie.texte.chemin => a.start > b.start,
            _ => partie.genre.numero.is_some() && avant.genre.numero > partie.genre.numero,
        };
        if recule {
            let titre = avant.etendue.as_ref().and(avant.lignes().first());
            let avant = titre.map_or(avant.texte.chemin.as_str(), |ligne| ligne.texte.as_str());
            let signalement = Signalement::a_verifier("contents-order-differs");
            signalements.push(situer(partie, contraire(signalement, avant)));
        }
    }
    let dossiers = &classement.dossiers.divisions;
    let mut dernieres: BTreeMap<Option<usize>, usize> = BTreeMap::new();
    for d in croisement::dossiers_de(plan) {
        let Some(avant) = dernieres.insert(dossiers[d].parent, d) else {
            continue;
        };
        if dossiers[d].numero.is_some() && dossiers[avant].numero > dossiers[d].numero {
            let signalement = Signalement::a_verifier("contents-order-differs");
            let signalement = contraire(signalement, &dossiers[avant].chemin);
            signalements.push(signalement.dans_fichier(&dossiers[d].chemin));
        }
    }
    signalements
}

/// Situe un signalement au début d'une partie : son fichier, et sa ligne s'il est coupé.
fn situer(partie: &PartieTrouvee, signalement: Signalement) -> Signalement {
    let chemin = partie.texte.chemin.as_str();
    match partie.etendue.as_ref().and(partie.lignes().first()) {
        Some(ligne) => signalement.dans(chemin, ligne.numero),
        None => signalement.dans_fichier(chemin),
    }
}
