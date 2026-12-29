//! Assembler une partie : son titre, son contenu et ses notes.

use std::collections::HashSet;

use librifix_contrat::identifiants;
use librifix_contrat::livre::{
    self, AppelNote, Bloc, Groupe, Image, Intertitre, Livre, Objet, Origine, Paragraphe, Partie,
    RetourLigne, Separateur, Texte,
};
use librifix_contrat::module::ErreurModule;
use librifix_contrat::signalement::Signalement;

use crate::analyse::Habitudes;
use crate::convention::{Convention, SorteStyle};
use crate::fichiers::PartieTrouvee;
use crate::images::Images;
use crate::lignes::{self, Ligne};
use crate::notes::{self, Decision, Notes};
use crate::structure::{self, Contenu, Lecture};
use crate::texte::{Appel, Morceau, analyser, restes_html};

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
    titre: Option<Ligne>,
    corps: Vec<Ligne>,
    notes: Notes,
}

/// Construit le livre à partir des fichiers classés.
pub fn assembler(
    trouvees: &[PartieTrouvee],
    convention: &Convention,
    images: &Images,
    signalements: &mut Vec<Signalement>,
) -> Result<Livre, ErreurModule> {
    let mut livre = Livre::new(trouvees.iter().map(PartieTrouvee::creer).collect());
    let separees: Vec<Separee> = trouvees
        .iter()
        .map(|trouvee| separer(trouvee, convention, signalements))
        .collect();
    // Une seule partie ne montre pas toujours les habitudes de l'auteur : on regarde tout.
    let habitudes = convention.deviner_intertitres.then(|| {
        let corps: Vec<&[Ligne]> = separees.iter().map(|s| s.corps.as_slice()).collect();
        Habitudes::observer(&corps, convention)
    });
    signalements.extend(habitudes.iter().flat_map(Habitudes::signalements));

    let mut lues = Vec::new();
    for (partie, separee) in livre.parties.iter_mut().zip(separees) {
        let lue = lire(
            separee,
            convention,
            images,
            habitudes.as_ref(),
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
    // Un appel a besoin de l'identifiant de sa note : ils sont donnés maintenant, alors que
    // le livre n'a encore que ses parties et ses notes. Le core fera ceux des blocs.
    identifiants::completer(&mut livre).map_err(|c| ErreurModule::Autre(c.to_string()))?;
    for (partie, lue) in livre.parties.iter_mut().zip(lues) {
        remplir(partie, &lue, convention, signalements);
    }
    Ok(livre)
}

/// Lit les fichiers d'une partie, et sépare le titre, le texte et les notes.
fn separer<'a>(
    trouvee: &PartieTrouvee<'a>,
    convention: &Convention,
    signalements: &mut Vec<Signalement>,
) -> Separee<'a> {
    let fichier = trouvee.texte.chemin.as_str();
    let mut lignes = lire_lignes(trouvee.texte, signalements);
    let mut fichier_notes = fichier;
    let mut notes = Notes::default();
    if let Some(texte_notes) = trouvee.notes {
        fichier_notes = texte_notes.chemin.as_str();
        notes = notes::lire(&lire_lignes(texte_notes, signalements), convention);
        if notes.notes.is_empty() {
            // Sans notes reconnues, ce texte n'aurait pas de place dans le livre.
            let signalement = Signalement::bloquant("no-note-found");
            signalements.push(signalement.dans_fichier(fichier_notes));
        }
        if notes.titre.len() > 1 {
            let signalement = Signalement::a_verifier("text-before-notes");
            signalements.push(signalement.dans(fichier_notes, notes.titre[0].numero));
        }
    } else if convention.notes_a_la_fin
        && let Some(debut) = notes::debut_a_la_fin(&lignes, convention)
    {
        notes = notes::lire(&lignes.split_off(debut), convention);
    }

    // TXT-4 : les lignes vides avant le titre ne comptent pas.
    let debut = lignes.iter().position(|ligne| !ligne.est_vide());
    let titre = debut.map(|debut| lignes.drain(..=debut).next_back());
    let titre = titre.flatten();
    if titre.is_none() {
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
    signalements: &mut Vec<Signalement>,
) -> Lue<'a> {
    let Separee {
        fichier,
        fichier_notes,
        titre,
        corps,
        notes,
    } = separee;
    let titre = titre.map_or_else(Vec::new, |ligne| {
        analyser(&ligne.texte, convention, ligne.numero)
    });
    let mut lire_blocs = |lignes: &[Ligne], fichier: &str, habitudes: Option<&Habitudes>| {
        let lecture = Lecture {
            convention,
            images,
            fichier,
            habitudes,
        };
        let (blocs, trouves) = structure::lire(lignes, &lecture);
        signalements.extend(trouves);
        blocs
    };
    let blocs = lire_blocs(&corps, fichier, habitudes);
    let en_blocs = |note: notes::Note| {
        let blocs = lire_blocs(&note.lignes, fichier_notes, None);
        (note, blocs)
    };
    let mut titre_notes = Vec::new();
    for ligne in &notes.titre {
        if !titre_notes.is_empty() {
            titre_notes.push(Morceau::Retour);
        }
        titre_notes.extend(analyser(&ligne.texte, convention, ligne.numero));
    }
    Lue {
        fichier,
        fichier_notes,
        titre,
        blocs,
        titre_notes,
        notes: notes.notes.into_iter().map(en_blocs).collect(),
    }
}

fn lire_lignes(
    fichier: &librifix_contrat::texte_brut::Fichier,
    signalements: &mut Vec<Signalement>,
) -> Vec<Ligne> {
    let (lignes, retires) = lignes::lire(fichier);
    if retires > 0 {
        let signalement = Signalement::info("control-characters").avec("count", retires);
        signalements.push(signalement.dans_fichier(&fichier.chemin));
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
    partie.titre = texte.convertir(&lue.titre);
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

/// Relève les appels dans l'ordre du texte, comme [`Conversion::convertir`] les reprendra.
fn relever<'t>(morceaux: &'t [Morceau], appels: &mut Vec<&'t Appel>) {
    for morceau in morceaux {
        match morceau {
            Morceau::Appel(appel) => appels.push(appel),
            Morceau::Style(_, dedans) => relever(dedans, appels),
            Morceau::Texte(_) | Morceau::Retour => {}
        }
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
