//! Du texte lu au livre : les blocs, les styles et les appels de note.

use std::collections::{BTreeMap, HashSet};

use librifix_contrat::livre::{
    self, AppelNote, Bloc, Groupe, Image, Intertitre, Objet, Origine, Paragraphe, Partie,
    RetourLigne, Separateur, Texte,
};
use librifix_contrat::signalement::Signalement;

use super::separation::Separee;
use crate::convention::{Convention, SorteStyle};
use crate::notes::{self, Decision};
use crate::structure::analyse::Habitudes;
use crate::structure::blocs::{self, Contenu, Lecture};
use crate::structure::decoupe;
use crate::texte::html::restes_html;
use crate::texte::images::Images;
use crate::texte::lignes::Ligne;
use crate::texte::{Appel, Morceau, analyser, relever};

/// Combien d'exemples donner dans un signalement regroupé.
const EXEMPLES: usize = 5;

/// Ce qui a été lu d'une partie, avant de décider où mènent les appels.
pub struct Lue<'a> {
    pub fichier: &'a str,
    pub fichier_notes: &'a str,
    pub titre: Vec<Morceau>,
    pub blocs: Vec<blocs::Bloc>,
    pub titre_notes: Vec<Morceau>,
    pub notes: Vec<(notes::Note, Vec<blocs::Bloc>)>,
}

/// Lit le contenu d'une partie : ses blocs, et ceux de ses notes.
pub fn lire<'a>(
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
        let (blocs, trouves) = blocs::lire(lignes, &lecture);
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

/// Remplit une partie dont les notes ont déjà leur identifiant.
pub fn remplir(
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
    if convention.appels_en_ordre {
        // Aucun appel n'y est cherché : dire qu'ils n'ont pas de note serait faux.
        dans_notes.sans_note.clear();
    }
    signalements.extend(dans_notes.signalements());
}

/// Rend le texte d'un bloc, s'il en a.
fn morceaux(bloc: &blocs::Bloc) -> Option<&[Morceau]> {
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
    /// Les balises et les codes laissés dans le texte.
    html: Vec<String>,
    /// Les codes remplacés par leur caractère.
    codes: Vec<String>,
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
            codes: Vec::new(),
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

    fn blocs(&mut self, blocs: &[blocs::Bloc]) -> Vec<Bloc> {
        blocs.iter().map(|bloc| self.bloc(bloc)).collect()
    }

    fn bloc(&mut self, bloc: &blocs::Bloc) -> Bloc {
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
                Morceau::Code { caractere, ecrit } => {
                    self.codes.push(ecrit.clone());
                    ajouter(&mut textes, &caractere.to_string());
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
        for (code, trouves) in [
            ("html-codes-read", &self.codes),
            ("html-not-read", &self.html),
        ] {
            if let Some(exemple) = trouves.first() {
                let signalement = Signalement::info(code)
                    .avec("count", trouves.len())
                    .avec("example", exemple.as_str());
                signalements.push(signalement.dans_fichier(self.fichier));
            }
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
