//! Dérouler le plan, une étape après l'autre.

use std::path::{Path, PathBuf};
use std::time::Instant;

use librifix_contrat::livre::{Livre, Metadonnees};
use librifix_contrat::matiere::{self, Matiere};
use librifix_contrat::module::{Demande, ErreurModule};
use librifix_contrat::signalement::{Gravite, Signalement};
use librifix_contrat::{identifiants, liens};

use super::atelier::Atelier;
use super::plan::Etape;
use crate::doutes;
use crate::erreur::Erreur;
use crate::metadonnees;
use crate::reperes;

/// Ce que la chaîne a rendu.
#[derive(Debug, Default)]
pub struct Resultat {
    /// Le livre, si la chaîne est arrivée jusque-là.
    pub livre: Option<Livre>,
    /// Ce que tous les modules ont signalé, dans l'ordre.
    pub signalements: Vec<Signalement>,
    /// Le livre fini, si la chaîne va jusque-là. Il est dans l'atelier, donc effacé avec lui :
    /// `Lecture::construire` le pose avant.
    pub publication: Option<PathBuf>,
}

/// Lance chaque étape. Un signalement bloquant arrête la chaîne à la fin de l'étape, pour
/// montrer tous les problèmes d'un coup (SIG-3).
pub fn derouler(
    etapes: &[Etape],
    sources: &Path,
    metadonnees: &Metadonnees,
    threads: usize,
    atelier: &Atelier,
    reponses: &[Signalement],
) -> Result<Resultat, Erreur> {
    let mut resultat = Resultat::default();
    let mut entree = sources.to_path_buf();
    // Le premier texte est celui des sources : les corrections suivantes n'y changent rien.
    let mut texte = None;
    for (numero, etape) in (1..).zip(etapes) {
        let module = &etape.disponible.fiche.module;
        let echec = |cause| Erreur::Module {
            nom: module.nom.clone(),
            cause,
        };
        let sortie = atelier.etape(numero, &module.nom)?;
        let livre = choisir(metadonnees, &module.metadonnees)
            .map_err(|cause| echec(ErreurModule::Autre(format!("métadonnées : {cause}"))))?;
        if module.entree == Matiere::Livre && module.sortie == Matiere::Publication {
            // MET-7 : ce module trouve tout au même endroit, dans le livre.
            let complet = joindre_metadonnees(&entree, metadonnees).map_err(echec)?;
            resultat.livre = Some(complet);
        }
        tracing::info!(module = %module.nom, "étape commencée");
        let debut = Instant::now();

        let demande = Demande {
            entree: &entree,
            sortie: &sortie,
            options: &etape.options,
            livre: &livre,
            reponses,
            threads,
        };
        // Chaque log écrit par le module portera son nom, à tous les niveaux.
        let nom = tracing::error_span!("module", nom = %module.nom);
        let travail = || etape.disponible.module.travailler(&demande);
        let mut signalements = nom.in_scope(travail).map_err(echec)?;
        let mut contenu = None;
        if module.sortie == Matiere::Texte && texte.is_none() {
            let lu = matiere::lire_texte(&sortie);
            texte = Some(lu.map_err(|cause| echec(cause.into()))?);
        }
        if module.sortie == Matiere::Livre {
            let livre = ranger_livre(&sortie, &mut signalements).map_err(echec)?;
            contenu = Some(compter(&livre));
            resultat.livre = Some(livre);
        }

        if module.sortie == Matiere::Publication
            && signalements.iter().all(|s| s.gravite < Gravite::Bloquant)
        {
            let fini = matiere::lire_publication(&sortie).map_err(|c| echec(c.into()))?;
            resultat.publication = Some(fini);
        }

        tracing::info!(
            module = %module.nom,
            duree = ?debut.elapsed(),
            parties = contenu.map(|(parties, _)| parties),
            notes = contenu.map(|(_, notes)| notes),
            signalements = signalements.len(),
            "étape terminée"
        );
        let bloque = signalements.iter().any(|s| s.gravite == Gravite::Bloquant);
        resultat.signalements.extend(signalements);
        if bloque {
            tracing::debug!(module = %module.nom, "chaîne arrêtée par un signalement bloquant");
            break;
        }
        if module.sortie != Matiere::Aucune {
            entree = sortie;
        }
    }
    doutes::regler(&mut resultat.signalements, reponses);
    reperes::identifier(&mut resultat.signalements, texte.as_ref());
    Ok(resultat)
}

/// Compte les parties d'un livre, divisions comprises, et ses notes.
fn compter(livre: &Livre) -> (usize, usize) {
    let mut a_voir: Vec<_> = livre.parties.iter().collect();
    let (mut parties, mut notes) = (0, 0);
    while let Some(partie) = a_voir.pop() {
        parties += 1;
        notes += partie.notes.len();
        a_voir.extend(&partie.sous_parties);
    }
    (parties, notes)
}

/// Complète le livre qu'un module vient d'écrire : ses identifiants, et ses liens cassés.
fn ranger_livre(
    dossier: &Path,
    signalements: &mut Vec<Signalement>,
) -> Result<Livre, ErreurModule> {
    let mut livre = matiere::lire_livre(dossier)?;
    identifiants::completer(&mut livre).map_err(|c| ErreurModule::Autre(c.to_string()))?;
    let casses = liens::verifier(&livre).map_err(|c| ErreurModule::Autre(c.to_string()))?;
    signalements.extend(casses);
    matiere::ecrire_livre(dossier, &livre)?;
    Ok(livre)
}

/// Écrit les métadonnées dans le livre d'une étape. Celles des sources sont complétées (LIV-12).
fn joindre_metadonnees(dossier: &Path, livre: &Metadonnees) -> Result<Livre, ErreurModule> {
    let mut lu = matiere::lire_livre(dossier)?;
    lu.metadonnees = metadonnees::completer(&lu.metadonnees, livre)
        .map_err(|cause| ErreurModule::Autre(format!("métadonnées : {cause}")))?;
    matiere::ecrire_livre(dossier, &lu)?;
    Ok(lu)
}

/// Garde seulement les métadonnées qu'un module a demandées (MOD-15).
fn choisir(
    metadonnees: &Metadonnees,
    voulues: &[String],
) -> Result<Metadonnees, serde_json::Error> {
    let mut valeur = serde_json::to_value(metadonnees)?;
    if let Some(champs) = valeur.as_object_mut() {
        champs.retain(|nom, _| voulues.contains(nom));
    }
    serde_json::from_value(valeur)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mod_15_un_module_ne_recoit_que_ce_qu_il_demande() {
        let tout = Metadonnees {
            titre: Some("Turing".to_string()),
            langue: Some("fr".to_string()),
            ..Metadonnees::default()
        };
        let choisies = choisir(&tout, &["language".to_string()]).unwrap();
        assert_eq!(choisies.langue.as_deref(), Some("fr"));
        assert_eq!(choisies.titre, None);
    }
}
