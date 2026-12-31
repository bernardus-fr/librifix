//! Assembler le livre, une fois ses fichiers classés.
//!
//! - `separation` : le titre, le texte et les notes de chaque partie ;
//! - `table` : ce que dit la table des matières de l'auteur ;
//! - `conversion` : du texte lu au livre, avec les appels de note.

mod conversion;
mod separation;
mod table;

use librifix_contrat::identifiants;
use librifix_contrat::livre::{self, Livre, Objet, Partie};
use librifix_contrat::module::ErreurModule;
use librifix_contrat::signalement::Signalement;

use self::conversion::{Lue, lire, remplir};
use self::separation::{Separee, chercher_notes_finales, partager_notes, separer};
use self::table::{chercher_ordres_contraires, lire_table};
use crate::conservation::Justifiees;
use crate::convention::Convention;
use crate::notes::fautes;
use crate::structure::analyse::Habitudes;
use crate::structure::divisions::{self};
use crate::structure::fichiers::{Classement, PartieTrouvee};
use crate::structure::sommaire::Table;
use crate::texte::images::Images;
use crate::texte::lignes::Ligne;

/// Construit le livre à partir des fichiers classés.
pub fn assembler(
    classement: &Classement,
    convention: &Convention,
    images: &Images,
    justifiees: &mut Justifiees,
    signalements: &mut Vec<Signalement>,
) -> Result<Livre, ErreurModule> {
    let trouvees = &classement.parties;
    let mut parties: Vec<Partie> = trouvees.iter().map(PartieTrouvee::creer).collect();
    let finales = chercher_notes_finales(classement, convention);
    let mut separees: Vec<Separee> = trouvees
        .iter()
        .enumerate()
        .map(|(i, trouvee)| {
            let retirer = finales.iter().find(|finales| finales.dernier == i);
            let retirer = retirer.map(|finales| finales.retirer.clone());
            separer(trouvee, retirer, convention, images, signalements)
        })
        .collect();
    partager_notes(
        classement,
        &finales,
        &mut separees,
        convention,
        justifiees,
        signalements,
    );
    let mut fautes = fautes::Trouvees::default();
    for separee in &separees {
        let partie = fautes::Partie {
            fichier: separee.fichier,
            fichier_notes: separee.fichier_notes,
            titre: &separee.titre,
            corps: &separee.corps,
            notes: &separee.notes,
        };
        fautes::chercher(&partie, convention, &mut fautes);
    }
    // Une seule partie ne montre pas toujours les habitudes de l'auteur : on regarde tout.
    let mut habitudes = convention.deviner_intertitres.then(|| {
        let corps: Vec<&[Ligne]> = separees.iter().map(|s| s.corps.as_slice()).collect();
        Habitudes::observer(&corps, convention)
    });
    let Table {
        annonces,
        plan,
        titres,
    } = lire_table(classement, &separees, convention, signalements);
    for (partie, titre) in titres {
        let titre_ecrit = &mut separees[partie].titre;
        if let Some(ligne) = titre_ecrit.first() {
            // L'utilisateur a choisi celui de la table.
            let fichier = &trouvees[partie].texte.chemin;
            justifiees.ajouter(fichier, titre_ecrit.iter().map(|ligne| ligne.numero));
            *titre_ecrit = vec![ligne.avec_texte(&titre)];
        }
    }
    if let Some(habitudes) = &mut habitudes {
        // Ce que l'auteur annonce lève les doutes sur ce qu'on avait deviné.
        let titres = separees
            .iter()
            .zip(&annonces)
            .flat_map(|(separee, annonces)| {
                let annonce = |ligne: &Ligne| Some((ligne.retrait, *annonces.get(&ligne.numero)?));
                separee.corps.iter().filter_map(annonce)
            });
        habitudes.apprendre(titres);
        habitudes.montrer();
        signalements.extend(habitudes.signalements());
    }

    let par_dossiers = !classement.dossiers.divisions.is_empty();
    let source = match classement.table {
        Some(_) if par_dossiers => "dossiers et table des matières",
        Some(_) => "table des matières",
        None if par_dossiers => "dossiers",
        None => "noms de fichiers",
    };
    let ordre_choisi = !convention.ordre.is_empty();
    tracing::debug!(source, ordre_choisi, "structure choisie");

    let mut lues = Vec::new();
    let a_lire = parties.iter_mut().zip(separees).zip(&annonces);
    for ((partie, separee), annonces) in a_lire {
        let lue = lire(
            separee,
            convention,
            images,
            habitudes.as_ref(),
            annonces,
            signalements,
        );
        for (note, _) in &lue.notes {
            partie.notes.push(livre::Note {
                id: String::new(),
                marque: note.marque.clone(),
                blocs: Vec::new(),
                extensions: Objet::new(),
                inconnus: Objet::new(),
            });
        }
        lues.push(lue);
    }
    if let Some(table) = classement.table
        && !divisions::feuilles(&plan).is_sorted()
    {
        let signalement = Signalement::info("order-from-contents");
        signalements.push(signalement.dans_fichier(&table.chemin));
    }
    if convention.ordre.is_empty() {
        signalements.extend(chercher_ordres_contraires(&plan, classement));
    }
    let textes = divisions::textes(&plan);
    let mut parties: Vec<Option<Partie>> = parties.into_iter().map(Some).collect();
    let mut livre = Livre::new(divisions::appliquer(plan, &mut parties));

    // Un appel a besoin de l'identifiant de sa note : ils sont donnés maintenant, alors que
    // le livre n'a encore que ses parties et ses notes. Le core fera ceux des blocs.
    identifiants::completer(&mut livre).map_err(|c| ErreurModule::Autre(c.to_string()))?;
    let mut lues = textes.into_iter().map(|texte| Some(&lues[texte?]));
    remplir_tout(&mut livre.parties, &mut lues, convention, signalements);
    let deja_dit = |s: &Signalement| {
        let place = s.origine.fichier.clone().zip(s.origine.ligne);
        s.code == "unreferenced-note" && place.is_some_and(|p| fautes.soupconnees.contains(&p))
    };
    signalements.retain(|signalement| !deja_dit(signalement));
    signalements.extend(fautes.signalements);
    Ok(livre)
}

/// Remplit toutes les parties, dans l'ordre du livre. Une division a rarement un texte à elle.
fn remplir_tout<'l>(
    parties: &mut [Partie],
    lues: &mut impl Iterator<Item = Option<&'l Lue<'l>>>,
    convention: &Convention,
    signalements: &mut Vec<Signalement>,
) {
    for partie in parties {
        if let Some(Some(lue)) = lues.next() {
            remplir(partie, lue, convention, signalements);
        }
        remplir_tout(&mut partie.sous_parties, lues, convention, signalements);
    }
}
