//! Assembler une partie : son titre, son contenu et ses notes.

use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::ops::Range;

use librifix_contrat::identifiants;
use librifix_contrat::livre::{
    self, AppelNote, Bloc, Groupe, Image, Intertitre, Livre, Objet, Origine, Paragraphe, Partie,
    RetourLigne, Separateur, SortePartie, Texte,
};
use librifix_contrat::module::ErreurModule;
use librifix_contrat::signalement::Signalement;
use librifix_contrat::texte_brut;

use crate::analyse::Habitudes;
use crate::convention::{Convention, SorteStyle};
use crate::croisement::{self, Desaccord};
use crate::decoupe;
use crate::divisions::{self, Division, Noeud};
use crate::fichiers::{Classement, PartieTrouvee};
use crate::fin_de_texte;
use crate::images::Images;
use crate::lignes::{self, Ligne};
use crate::notes::{self, Decision, Notes};
use crate::ordre::Sujet;
use crate::partage::{self, Membre, Source, titre_simple};
use crate::sommaire::{self, Table};
use crate::structure::{self, Contenu, Lecture};
use crate::texte::{Appel, Morceau, analyser, extrait, relever, restes_html};

/// Combien d'exemples donner dans un signalement regroupé.
const EXEMPLES: usize = 5;

/// Ce qui a été lu d'une partie, avant de décider où mènent les appels.
struct Lue<'a> {
    fichier: &'a str,
    fichier_notes: &'a str,
    titre: Vec<Morceau>,
    blocs: Vec<structure::Bloc>,
    titre_notes: Vec<Morceau>,
    notes: Vec<(notes::Note, Vec<structure::Bloc>)>,
}

/// Le texte d'une partie, dont le titre et les notes ont été séparés.
struct Separee<'a> {
    fichier: &'a str,
    fichier_notes: &'a str,
    titre: Vec<Ligne>,
    corps: Vec<Ligne>,
    notes: Notes,
}

/// Construit le livre à partir des fichiers classés.
pub fn assembler(
    classement: &Classement,
    convention: &Convention,
    images: &Images,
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
            separer(trouvee, retirer, convention, signalements)
        })
        .collect();
    partager_notes(
        classement,
        &finales,
        &mut separees,
        convention,
        signalements,
    );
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

/// Lit la table des matières de l'auteur, s'il y en a une.
fn lire_table(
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
fn chercher_ordres_contraires(plan: &[Noeud], classement: &Classement) -> Vec<Signalement> {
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

/// Des notes écrites à la fin d'un fichier coupé, pour tous ses chapitres.
struct Finales<'a> {
    /// Le chapitre où elles sont.
    dernier: usize,
    retirer: Range<usize>,
    /// Toutes les parties qui viennent de ce fichier.
    membres: Vec<usize>,
    source: Source<'a>,
}

/// Cherche les notes à la fin de chaque fichier coupé (NOT-12).
fn chercher_notes_finales<'a>(
    classement: &Classement<'a>,
    convention: &Convention,
) -> Vec<Finales<'a>> {
    let mut par_fichier: BTreeMap<&'a str, Vec<usize>> = BTreeMap::new();
    for (i, partie) in classement.parties.iter().enumerate() {
        if partie.etendue.is_some() {
            let membres = par_fichier.entry(&partie.texte.chemin).or_default();
            membres.push(i);
        }
    }
    let mut finales = Vec::new();
    for (fichier, membres) in par_fichier {
        let debut = |i: &usize| classement.parties[*i].etendue.as_ref().map(|e| e.start);
        let Some(dernier) = membres.iter().copied().max_by_key(debut) else {
            continue;
        };
        let partie = &classement.parties[dernier];
        // Un fichier de notes l'emporte, celui du chapitre ou de sa partie.
        let dans = |d: &Option<usize>| *d == partie.division;
        if partie.notes.is_some() || classement.notes_partagees.iter().any(|(d, _)| dans(d)) {
            continue;
        }
        let lignes_de = |i: usize| lignes::lire(classement.parties[i].lignes()).0;
        let autres = membres.iter().copied().filter(|i| *i != dernier);
        let autres: Vec<Vec<Ligne>> = autres.map(lignes_de).collect();
        if autres
            .iter()
            .any(|texte| fin_de_texte::a_ses_notes(texte, convention))
        {
            continue;
        }
        let lignes = lignes_de(dernier);
        let titres = autres.iter().chain([&lignes]).flat_map(|texte| {
            let ecrites = texte.iter().filter(|ligne| !ligne.est_vide());
            ecrites.take(1).map(|ligne| titre_simple(ligne, convention))
        });
        let titres: BTreeSet<String> = titres.collect();
        let autres: Vec<&[Ligne]> = autres.iter().map(Vec::as_slice).collect();
        if let Some((retirer, premiere)) =
            fin_de_texte::partagees(&lignes, &autres, &titres, convention)
        {
            finales.push(Finales {
                dernier,
                source: Source {
                    fichier,
                    lignes: lignes[premiere..retirer.end].to_vec(),
                    division: partie.division,
                },
                retirer,
                membres,
            });
        }
    }
    finales
}

/// Répartit les notes qui servent à plusieurs parties. Celles qui ont les leurs n'en
/// reçoivent pas.
fn partager_notes<'a>(
    classement: &Classement<'a>,
    finales: &[Finales<'a>],
    separees: &mut [Separee<'a>],
    convention: &Convention,
    signalements: &mut Vec<Signalement>,
) {
    let dossiers = &classement.dossiers;
    let mut fichiers = Vec::new();
    for (division, fichier) in &classement.notes_partagees {
        fichiers.push(Source {
            fichier: &fichier.chemin,
            lignes: lire_lignes(&fichier.lignes, &fichier.chemin, signalements),
            division: *division,
        });
    }
    let finales = finales.iter().map(|f| (&f.source, Some(&f.membres)));
    for (source, voulus) in finales.chain(fichiers.iter().map(|source| (source, None))) {
        let parties = classement.parties.iter().zip(separees.iter()).enumerate();
        let membres = parties.filter(|(i, (partie, separee))| {
            let dedans = match (voulus, source.division) {
                (Some(voulus), _) => voulus.contains(i),
                (None, Some(d)) => dossiers.remonter(partie.division).any(|m| m == d),
                (None, None) => true,
            };
            dedans && separee.notes.notes.is_empty()
        });
        let membres: Vec<Membre> = membres
            .map(|(place, (partie, separee))| Membre {
                place,
                genre: &partie.genre,
                division: partie.division,
                titre: &separee.titre,
                corps: &separee.corps,
            })
            .collect();
        match partage::repartir(source, &membres, dossiers, convention) {
            Ok(partagees) => {
                signalements.extend(partagees.signalements);
                for (place, notes) in partagees.notes {
                    separees[place].notes = notes;
                    separees[place].fichier_notes = source.fichier;
                }
            }
            Err(defauts) => signalements.extend(defauts),
        }
    }
}

/// Lit les fichiers d'une partie, et sépare le titre, le texte et les notes. `retirer` donne
/// les lignes de notes qui servent aussi à d'autres parties.
fn separer<'a>(
    trouvee: &PartieTrouvee<'a>,
    retirer: Option<Range<usize>>,
    convention: &Convention,
    signalements: &mut Vec<Signalement>,
) -> Separee<'a> {
    let fichier = trouvee.texte.chemin.as_str();
    let texte = trouvee.lignes();
    let mut lignes = lire_lignes(texte, fichier, signalements);
    let retirees = retirer.is_some();
    if let Some(retirer) = retirer {
        fin_de_texte::retirer(&mut lignes, retirer, convention);
    }
    let mut fichier_notes = fichier;
    let mut notes = Notes::default();
    if let Some(texte_notes) = trouvee.notes {
        fichier_notes = texte_notes.chemin.as_str();
        notes = notes::lire(
            &lire_lignes(&texte_notes.lignes, fichier_notes, signalements),
            convention,
        );
        if notes.notes.is_empty() {
            // Sans notes reconnues, ce texte n'aurait pas de place dans le livre.
            let signalement = Signalement::bloquant("no-note-found");
            signalements.push(signalement.dans_fichier(fichier_notes));
        }
        if notes.titre.len() > 1 {
            let signalement = Signalement::a_verifier("text-before-notes");
            signalements.push(signalement.dans(fichier_notes, notes.titre[0].numero));
        }
    }
    let ailleurs = trouvee.notes.is_some() || retirees;
    let (a_la_fin, trouves) = fin_de_texte::separer(&mut lignes, ailleurs, convention, fichier);
    signalements.extend(trouves);
    if !ailleurs {
        notes = a_la_fin;
    }

    // TXT-4 : les lignes vides avant le titre ne comptent pas.
    let debut = lignes.iter().position(|ligne| !ligne.est_vide());
    let titre: Vec<Ligne> = debut.map_or_else(Vec::new, |debut| {
        // Le titre peut être sous « Chapitre 2 ».
        let deux = decoupe::a_un_titre_dessous(&lignes, debut, convention);
        let titre = lignes.drain(..=debut + usize::from(deux));
        titre.skip(debut).collect()
    });
    if titre.is_empty() {
        signalements.push(Signalement::a_verifier("empty-text").dans_fichier(fichier));
    }
    Separee {
        fichier,
        fichier_notes,
        titre,
        corps: lignes,
        notes,
    }
}

/// Lit le contenu d'une partie : ses blocs, et ceux de ses notes.
fn lire<'a>(
    separee: Separee<'a>,
    convention: &Convention,
    images: &Images,
    habitudes: Option<&Habitudes>,
    annonces: &BTreeMap<u32, u8>,
    signalements: &mut Vec<Signalement>,
) -> Lue<'a> {
    let Separee {
        fichier,
        fichier_notes,
        titre,
        corps,
        notes,
    } = separee;
    let titre = en_une_ligne(&titre, convention);
    // La table des matières ne cite pas les notes.
    let aucune = BTreeMap::new();
    let mut lire_blocs = |lignes: &[Ligne], notes: bool| {
        let lecture = Lecture {
            convention,
            images,
            fichier: if notes { fichier_notes } else { fichier },
            habitudes: habitudes.filter(|_| !notes),
            annonces: if notes { &aucune } else { annonces },
        };
        let (blocs, trouves) = structure::lire(lignes, &lecture);
        signalements.extend(trouves);
        blocs
    };
    let blocs = lire_blocs(&corps, false);
    let en_blocs = |note: notes::Note| {
        let blocs = lire_blocs(&note.lignes, true);
        (note, blocs)
    };
    let titre_notes = en_une_ligne(&notes.titre, convention);
    Lue {
        fichier,
        fichier_notes,
        titre,
        blocs,
        titre_notes,
        notes: notes.notes.into_iter().map(en_blocs).collect(),
    }
}

/// Lit les lignes d'un titre, séparées par un retour à la ligne.
fn en_une_ligne(lignes: &[Ligne], convention: &Convention) -> Vec<Morceau> {
    let mut titre = Vec::new();
    for ligne in lignes {
        if !titre.is_empty() {
            titre.push(Morceau::Retour);
        }
        let texte = decoupe::sans_signe(&ligne.texte, convention).unwrap_or(&ligne.texte);
        titre.extend(analyser(texte, convention, ligne.numero));
    }
    titre
}

fn lire_lignes(
    lignes: &[texte_brut::Ligne],
    fichier: &str,
    signalements: &mut Vec<Signalement>,
) -> Vec<Ligne> {
    let (lignes, retires) = lignes::lire(lignes);
    if retires > 0 {
        let signalement = Signalement::info("control-characters").avec("count", retires);
        signalements.push(signalement.dans_fichier(fichier));
    }
    lignes
}

/// Remplit une partie dont les notes ont déjà leur identifiant.
fn remplir(
    partie: &mut Partie,
    lue: &Lue,
    convention: &Convention,
    signalements: &mut Vec<Signalement>,
) {
    let ids: Vec<(String, String)> = partie
        .notes
        .iter()
        .map(|note| (note.marque.clone(), note.id.clone()))
        .collect();
    let mut vues = HashSet::new();
    for (note, _) in &lue.notes {
        if !vues.insert(note.marque.as_str()) {
            let signalement =
                Signalement::a_verifier("duplicate-note").avec("note", note.marque.as_str());
            signalements.push(signalement.dans(lue.fichier_notes, note.numero_ligne));
        }
    }

    let mut texte = Conversion::new(lue.fichier, &ids, convention.appels_en_ordre);
    texte.decider(
        std::iter::once(lue.titre.as_slice()).chain(lue.blocs.iter().filter_map(morceaux)),
    );
    if !lue.titre.is_empty() {
        // Sinon, une division garde le nom de son dossier.
        partie.titre = texte.convertir(&lue.titre);
    }
    partie.blocs = texte.blocs(&lue.blocs);

    // Dans les notes, un numéro entre parenthèses est trop douteux : si la convention demande
    // un ordre, aucun appel n'y est cherché.
    let ids_des_notes = if convention.appels_en_ordre {
        &[]
    } else {
        ids.as_slice()
    };
    let mut dans_notes = Conversion::new(lue.fichier_notes, ids_des_notes, false);
    let blocs_des_notes = lue.notes.iter().flat_map(|(_, blocs)| blocs);
    dans_notes.decider(
        std::iter::once(lue.titre_notes.as_slice()).chain(blocs_des_notes.filter_map(morceaux)),
    );
    partie.titre_notes = dans_notes.convertir(&lue.titre_notes);
    for (note, (_, blocs)) in partie.notes.iter_mut().zip(&lue.notes) {
        note.blocs = dans_notes.blocs(blocs);
    }

    for (id, (note, _)) in ids.iter().map(|(_, id)| id).zip(&lue.notes) {
        if !texte.appelees.contains(id) && !dans_notes.appelees.contains(id) {
            let signalement =
                Signalement::a_verifier("unreferenced-note").avec("note", note.marque.as_str());
            signalements.push(signalement.dans(lue.fichier_notes, note.numero_ligne));
        }
    }
    tracing::debug!(
        fichier = lue.fichier,
        partie = partie.id,
        blocs = partie.blocs.len(),
        notes = partie.notes.len(),
        appelees = texte.appelees.len(),
        sans_note = texte.sans_note.len(),
        "partie lue"
    );
    signalements.extend(texte.signalements());
    if !convention.appels_en_ordre {
        signalements.extend(dans_notes.signalements());
    }
}

/// Rend le texte d'un bloc, s'il en a.
fn morceaux(bloc: &structure::Bloc) -> Option<&[Morceau]> {
    match &bloc.contenu {
        Contenu::Paragraphe(texte) | Contenu::Intertitre(_, texte) | Contenu::Image(_, texte) => {
            Some(texte)
        }
        Contenu::Separateur => None,
    }
}

/// La conversion des textes lus en textes du livre.
struct Conversion<'a> {
    fichier: &'a str,
    ids: &'a [(String, String)],
    en_ordre: bool,
    /// Ce qu'on fait de chaque candidat, dans l'ordre du texte.
    decisions: std::vec::IntoIter<Decision>,
    /// Les notes appelées.
    appelees: HashSet<String>,
    douteux: Vec<Signalement>,
    sans_note: Vec<String>,
    html: Vec<String>,
}

impl<'a> Conversion<'a> {
    fn new(fichier: &'a str, ids: &'a [(String, String)], en_ordre: bool) -> Self {
        Self {
            fichier,
            ids,
            en_ordre,
            decisions: Vec::new().into_iter(),
            appelees: HashSet::new(),
            douteux: Vec::new(),
            sans_note: Vec::new(),
            html: Vec::new(),
        }
    }

    /// Décide du sort de tous les appels. La conversion les reprendra dans le même ordre.
    fn decider<'t>(&mut self, textes: impl Iterator<Item = &'t [Morceau]>) {
        let mut appels = Vec::new();
        for texte in textes {
            relever(texte, &mut appels);
        }
        self.decisions = notes::decider(&appels, self.ids, self.en_ordre).into_iter();
    }

    fn blocs(&mut self, blocs: &[structure::Bloc]) -> Vec<Bloc> {
        blocs.iter().map(|bloc| self.bloc(bloc)).collect()
    }

    fn bloc(&mut self, bloc: &structure::Bloc) -> Bloc {
        let inconnus = Objet::new();
        let contenu = match &bloc.contenu {
            Contenu::Paragraphe(texte) => livre::Contenu::Paragraphe(Paragraphe {
                textes: self.convertir(texte),
                inconnus,
            }),
            Contenu::Intertitre(niveau, texte) => livre::Contenu::Intertitre(Intertitre {
                niveau: *niveau,
                textes: self.convertir(texte),
                inconnus,
            }),
            Contenu::Separateur => livre::Contenu::Separateur(Separateur::default()),
            Contenu::Image(fichier, legende) => livre::Contenu::Image(Image {
                fichier: fichier.clone(),
                description: None,
                legende: self.convertir(legende),
                inconnus,
            }),
        };
        let mut converti = Bloc::new(contenu);
        converti.origine = Some(Origine {
            fichier: Some(self.fichier.to_string()),
            ligne: Some(bloc.ligne),
            page: bloc.page,
            ..Origine::default()
        });
        converti
    }

    fn convertir(&mut self, morceaux: &[Morceau]) -> Vec<Texte> {
        let mut textes = Vec::new();
        for morceau in morceaux {
            match morceau {
                Morceau::Texte(texte) => {
                    let restes = restes_html(texte).into_iter().map(str::to_string);
                    self.html.extend(restes);
                    ajouter(&mut textes, texte);
                }
                Morceau::Retour => textes.push(Texte::RetourLigne(RetourLigne::default())),
                Morceau::Style(sorte, dedans) => {
                    let groupe = Groupe {
                        textes: self.convertir(dedans),
                        inconnus: Objet::new(),
                    };
                    textes.push(match sorte {
                        SorteStyle::Italique => Texte::Italique(groupe),
                        SorteStyle::Gras => Texte::Gras(groupe),
                        SorteStyle::Exposant => Texte::Exposant(groupe),
                        SorteStyle::Indice => Texte::Indice(groupe),
                    });
                }
                Morceau::Appel(appel) => match self.appel(appel) {
                    Some(note) => textes.push(Texte::AppelNote(AppelNote {
                        note,
                        inconnus: Objet::new(),
                    })),
                    None => ajouter(&mut textes, &appel.ecrit),
                },
            }
        }
        textes
    }

    /// Applique la décision prise pour cet appel. Rend l'identifiant de sa note.
    fn appel(&mut self, appel: &Appel) -> Option<String> {
        // Il y a une décision par appel. S'il en manquait une, le texte resterait intact.
        match self.decisions.next()? {
            Decision::Lier(id) => {
                self.appelees.insert(id.clone());
                Some(id)
            }
            Decision::Repete(id) => {
                let signalement = Signalement::a_verifier("repeated-reference")
                    .avec("note", appel.marque.as_str());
                self.douteux
                    .push(signalement.dans(self.fichier, appel.ligne));
                Some(id)
            }
            Decision::TropTot => {
                let signalement =
                    Signalement::a_verifier("early-reference").avec("text", appel.ecrit.as_str());
                self.douteux
                    .push(signalement.dans(self.fichier, appel.ligne));
                None
            }
            Decision::SansNote => {
                self.sans_note.push(appel.ecrit.clone());
                None
            }
        }
    }

    /// Rend ce qu'il y a à dire sur ce fichier. Les cas nombreux sont regroupés (NOT-7).
    fn signalements(self) -> Vec<Signalement> {
        let mut signalements = self.douteux;
        if !self.sans_note.is_empty() {
            let mut exemples: Vec<&str> = Vec::new();
            for ecrit in &self.sans_note {
                if !exemples.contains(&ecrit.as_str()) && exemples.len() < EXEMPLES {
                    exemples.push(ecrit);
                }
            }
            let signalement = Signalement::info("reference-without-note")
                .avec("count", self.sans_note.len())
                .avec("examples", exemples.join(", "));
            signalements.push(signalement.dans_fichier(self.fichier));
        }
        if let Some(exemple) = self.html.first() {
            let signalement = Signalement::info("html-not-read")
                .avec("count", self.html.len())
                .avec("example", exemple.as_str());
            signalements.push(signalement.dans_fichier(self.fichier));
        }
        signalements
    }
}

/// Ajoute du texte à la suite, sans couper en deux ce qui se touche.
fn ajouter(textes: &mut Vec<Texte>, texte: &str) {
    if let Some(Texte::Brut(dernier)) = textes.last_mut() {
        dernier.texte.push_str(texte);
    } else {
        textes.push(Texte::brut(texte));
    }
}
