//! Tout décider avant d'écrire (EPB-27) : les pages et leur ordre, leurs noms, les numéros des
//! notes, et l'endroit où mène chaque lien.
//!
//! Les pages sont ensuite écrites dans n'importe quel ordre, sans jamais revenir en arrière.

use std::cell::RefCell;
use std::collections::{HashMap, HashSet, VecDeque};

use librifix_contrat::livre::{Bloc, Cible, Contenu, Livre, Note, Partie, SortePartie, Texte};

use crate::Options;
use crate::images::Images;
use crate::mots::{Mots, slug};

/// Ce que montre une page.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Genre<'a> {
    Couverture(&'a str),
    /// La page de garde fabriquée, si l'utilisateur n'a pas la sienne.
    Garde,
    Table,
    Partie(&'a Partie),
    Notes(&'a Partie),
}

/// Une page de l'epub.
#[derive(Debug, Clone)]
pub struct Page<'a> {
    /// Son nom, comme `chapter-01.xhtml`.
    pub fichier: String,
    pub genre: Genre<'a>,
    /// Son titre, sans style ni appel de note.
    pub titre: String,
}

/// Une ligne de la table des matières.
#[derive(Debug, Clone, PartialEq)]
pub struct Entree {
    pub titre: String,
    /// La page, et l'endroit de cette page pour un intertitre.
    pub cible: String,
    pub dedans: Vec<Entree>,
}

/// Un endroit d'une page, comme `notes-chapter-01.xhtml#note-3`.
#[derive(Debug, Clone, PartialEq)]
pub struct Endroit {
    pub page: String,
    pub ancre: String,
}

impl Endroit {
    /// Rend l'adresse de cet endroit, vu d'une page.
    pub fn depuis(&self, page: &str) -> String {
        if self.page == page {
            format!("#{}", self.ancre)
        } else {
            format!("{}#{}", self.page, self.ancre)
        }
    }
}

/// Une note à écrire, ou l'une de ses copies.
#[derive(Debug, Clone)]
pub struct NoteEcrite<'a> {
    pub note: &'a Note,
    /// Le numéro montré au lecteur.
    pub numero: String,
    pub ancre: String,
    /// Vrai si quelque chose y mène : sans cela, elle n'a pas besoin d'`id` (EPB-10).
    pub citee: bool,
    /// Les appels qui y mènent, pour revenir au texte.
    pub retours: Vec<Endroit>,
}

/// Un appel à écrire.
#[derive(Debug, Clone)]
pub struct AppelEcrit {
    pub numero: String,
    pub vers: Endroit,
    /// Son propre nom, si la note y revient.
    pub ancre: Option<String>,
}

/// Tout ce qui est décidé.
pub struct Plan<'a> {
    pub livre: &'a Livre,
    pub options: &'a Options,
    pub mots: &'a Mots,
    pub images: &'a Images,
    pub langue: &'a str,
    /// Les pages, dans l'ordre de lecture (EPB-22).
    pub pages: Vec<Page<'a>>,
    pub table: Vec<Entree>,
    /// Les notes de chaque page de notes, par fichier.
    pub notes: HashMap<String, Vec<NoteEcrite<'a>>>,
    /// Les ancres des blocs où mène un lien ou la table, par identifiant du livre.
    pub ancres: HashMap<&'a str, String>,
    /// Les appels de chaque page, dans l'ordre où ils seront écrits.
    appels: RefCell<HashMap<String, VecDeque<Option<AppelEcrit>>>>,
    /// Les identifiants du livre où mène un lien écrit par l'auteur.
    cibles: HashSet<&'a str>,
    /// L'endroit de chaque identifiant du livre où un lien peut mener.
    endroits: HashMap<&'a str, String>,
}

impl<'a> Plan<'a> {
    pub fn new(livre: &'a Livre, options: &'a Options, mots: &'a Mots, images: &'a Images) -> Self {
        let parties = Self::nommer(livre);
        let pages = Self::ordonner(livre, &parties, mots);
        let mut plan = Self {
            livre,
            options,
            mots,
            images,
            langue: livre.metadonnees.langue.as_deref().unwrap_or("en"),
            pages,
            table: Vec::new(),
            notes: HashMap::new(),
            ancres: HashMap::new(),
            appels: RefCell::default(),
            cibles: HashSet::new(),
            endroits: HashMap::new(),
        };
        plan.placer_ancres(&parties);
        plan.placer_notes(&parties);
        plan.table = plan.faire_table(&parties);
        for (rang, page) in plan.pages.iter().enumerate() {
            let notes = plan.notes.get(&page.fichier).map(Vec::len);
            let fichier = page.fichier.as_str();
            tracing::debug!(rang = rang + 1, fichier, notes, "page prévue");
        }
        plan
    }

    /// Donne un nom de fichier à chaque partie, par identifiant (EPB-11).
    fn nommer(livre: &'a Livre) -> HashMap<&'a str, String> {
        fn relever<'a>(
            parties: &'a [Partie],
            parent: Option<&str>,
            noms: &mut Vec<(&'a str, String, Option<String>)>,
            largeur: usize,
        ) {
            for partie in parties {
                let nom = nom_simple(partie, largeur);
                relever(&partie.sous_parties, Some(&nom), noms, largeur);
                noms.push((&partie.id, nom, parent.map(str::to_string)));
            }
        }
        let largeur = plus_grand_numero(&livre.parties).to_string().len().max(2);
        let mut noms = Vec::new();
        relever(&livre.parties, None, &mut noms, largeur);
        // Si la numérotation repart à chaque partie, « chapitre 1 » ne suffit plus. Le numéro
        // de la partie est alors dans tous les noms, pas seulement dans ceux qui se répètent.
        let mut vus = HashSet::new();
        let repart = noms.iter().any(|(_, nom, _)| !vus.insert(nom.clone()));
        let mut pris: HashSet<String> = ["cover", "nav", "title-page"].map(String::from).into();
        // Dans l'ordre du livre, pour qu'un nom répété garde un numéro prévisible.
        let mut par_id: HashMap<&str, (String, Option<String>)> = noms
            .into_iter()
            .map(|(id, nom, parent)| (id, (nom, parent)))
            .collect();
        let mut fichiers = HashMap::new();
        for partie in toutes(&livre.parties) {
            let Some((nom, parent)) = par_id.remove(partie.id.as_str()) else {
                continue;
            };
            let base = match parent {
                Some(parent) if repart => format!("{parent}-{nom}"),
                _ => nom,
            };
            // La page de garde de l'utilisateur prend la place de celle qu'on fabrique.
            let garde = partie.genre.sorte == SortePartie::PageDeGarde;
            let mut nom = base.clone();
            let mut numero = 2;
            while !(garde && nom == "title-page" || pris.insert(nom.clone())) {
                nom = format!("{base}-{numero}");
                numero += 1;
            }
            fichiers.insert(partie.id.as_str(), nom);
        }
        fichiers
    }

    /// Met les pages dans l'ordre de lecture (EPB-22) : la couverture, la quatrième de
    /// couverture, la page de garde, la table, le livre, et ses notes.
    ///
    /// La quatrième est au début : c'est le résumé, et personne ne la verrait après les notes.
    fn ordonner(livre: &'a Livre, fichiers: &HashMap<&str, String>, mots: &Mots) -> Vec<Page<'a>> {
        let page = |fichier: &str, genre, titre| Page {
            fichier: format!("{fichier}.xhtml"),
            genre,
            titre,
        };
        let titre_du_livre = livre.metadonnees.titre.clone().unwrap_or_default();
        let (mut garde, mut corps, mut notes, mut quatrieme) = (vec![], vec![], vec![], vec![]);
        for partie in toutes(&livre.parties) {
            let fichier = &fichiers[partie.id.as_str()];
            let titre = titre_de(partie, mots);
            if !partie.notes.is_empty() {
                let des_notes = match sans_appels(&partie.titre_notes) {
                    ecrit if ecrit.trim().is_empty() => mots.dire("notes"),
                    ecrit => ecrit,
                };
                let des_notes = format!("{des_notes} – {titre}");
                let fichier = format!("notes-{fichier}");
                notes.push(page(&fichier, Genre::Notes(partie), des_notes));
            }
            let vers = match partie.genre.sorte {
                SortePartie::PageDeGarde => &mut garde,
                SortePartie::QuatriemeDeCouverture => &mut quatrieme,
                _ => &mut corps,
            };
            vers.push(page(fichier, Genre::Partie(partie), titre));
        }
        if garde.is_empty() {
            garde.push(page("title-page", Genre::Garde, titre_du_livre));
        }
        let mut pages = Vec::new();
        if let Some(image) = &livre.couverture {
            pages.push(page("cover", Genre::Couverture(image), mots.dire("cover")));
        }
        pages.append(&mut quatrieme);
        pages.append(&mut garde);
        pages.push(page("nav", Genre::Table, mots.dire("table-of-contents")));
        pages.append(&mut corps);
        pages.append(&mut notes);
        pages
    }

    /// Nomme les blocs où quelque chose mène : les intertitres de la table, et la cible des
    /// liens. Les autres n'ont pas d'`id` (EPB-10).
    fn placer_ancres(&mut self, fichiers: &HashMap<&'a str, String>) {
        let mut cibles: HashSet<&'a str> = HashSet::new();
        for partie in toutes(&self.livre.parties) {
            parcourir(partie, &mut |texte| {
                if let Texte::Lien(lien) = texte
                    && let Cible::Endroit(id) = &lien.cible
                {
                    cibles.insert(id.as_str());
                }
            });
        }
        for partie in toutes(&self.livre.parties) {
            let page = format!("{}.xhtml", fichiers[partie.id.as_str()]);
            self.endroits.insert(&partie.id, page.clone());
            let (mut sections, mut autres) = (0, 0);
            for bloc in &partie.blocs {
                let niveau = match &bloc.contenu {
                    Contenu::Intertitre(titre) => Some(i64::from(titre.niveau)),
                    _ => None,
                };
                let dans_la_table = niveau.is_some_and(|n| n <= self.options.toc_depth);
                let ancre = if dans_la_table {
                    sections += 1;
                    format!("section-{sections}")
                } else if cibles.contains(bloc.id.as_str()) {
                    autres += 1;
                    format!("target-{autres}")
                } else {
                    continue;
                };
                self.endroits.insert(&bloc.id, format!("{page}#{ancre}"));
                self.ancres.insert(&bloc.id, ancre);
            }
        }
        self.cibles = cibles;
    }

    /// Numérote les notes, et relie chaque appel à la sienne (EPB-3, EPB-4, EPB-19).
    fn placer_notes(&mut self, fichiers: &HashMap<&'a str, String>) {
        let copies = self.options.repeated_notes == "copies";
        // Pour chaque note, sa page et ses exemplaires.
        let mut ecrites: HashMap<&'a str, (String, Vec<NoteEcrite<'a>>)> = HashMap::new();
        let parties: Vec<&Partie> = toutes(&self.livre.parties).collect();
        for partie in &parties {
            let page = format!("notes-{}.xhtml", fichiers[partie.id.as_str()]);
            let mut pris = HashSet::new();
            for (rang, note) in partie.notes.iter().enumerate() {
                let numero = if self.options.note_numbering == "source" {
                    note.marque.clone()
                } else {
                    (rang + 1).to_string()
                };
                let nombre = if copies {
                    parties.iter().map(|p| compter_appels(p, &note.id)).sum()
                } else {
                    1
                };
                let exemplaires = (0..nombre.max(1)).map(|_| NoteEcrite {
                    note,
                    numero: numero.clone(),
                    citee: self.cibles.contains(note.id.as_str()),
                    ancre: libre("note", &numero, &mut pris),
                    retours: Vec::new(),
                });
                ecrites.insert(&note.id, (page.clone(), exemplaires.collect()));
            }
        }
        // Les appels, dans l'ordre où les pages les écriront.
        let mut servis: HashMap<&str, usize> = HashMap::new();
        let mut par_page = HashMap::new();
        for partie in &parties {
            let page = format!("{}.xhtml", fichiers[partie.id.as_str()]);
            let mut pris = HashSet::new();
            let mut appels = VecDeque::new();
            parcourir_corps(partie, &mut |texte| {
                let Texte::AppelNote(appel) = texte else {
                    return;
                };
                let Some((page_notes, exemplaires)) = ecrites.get_mut(appel.note.as_str()) else {
                    appels.push_back(None);
                    return;
                };
                let servi = servis.entry(&appel.note).or_default();
                let rang = if copies { *servi } else { 0 };
                *servi += 1;
                let Some(note) = exemplaires.get_mut(rang) else {
                    appels.push_back(None);
                    return;
                };
                let ancre = libre("ref", &note.numero, &mut pris);
                note.citee = true;
                note.retours.push(Endroit {
                    page: page.clone(),
                    ancre: ancre.clone(),
                });
                appels.push_back(Some(AppelEcrit {
                    numero: note.numero.clone(),
                    vers: Endroit {
                        page: page_notes.clone(),
                        ancre: note.ancre.clone(),
                    },
                    ancre: Some(ancre),
                }));
            });
            par_page.insert(page, appels);
        }
        // Une note peut en appeler une autre. Une note recopiée écrit le même appel plusieurs
        // fois : il n'a alors pas de nom, et la note appelée n'y revient pas.
        for partie in parties.iter().filter(|p| !p.notes.is_empty()) {
            let page = format!("notes-{}.xhtml", fichiers[partie.id.as_str()]);
            let mut pris = HashSet::new();
            let mut appels = VecDeque::new();
            let mut a_placer: Vec<(&'a str, bool)> = Vec::new();
            for texte in &partie.titre_notes {
                visiter(texte, &mut |texte| {
                    if let Texte::AppelNote(appel) = texte {
                        a_placer.push((&appel.note, true));
                    }
                });
            }
            for note in &partie.notes {
                let nombre = ecrites.get(note.id.as_str()).map_or(1, |(_, e)| e.len());
                for _ in 0..nombre {
                    parcourir_blocs(&note.blocs, &mut |texte| {
                        if let Texte::AppelNote(appel) = texte {
                            a_placer.push((&appel.note, nombre == 1));
                        }
                    });
                }
            }
            for (id, revient) in a_placer {
                let Some((page_notes, exemplaires)) = ecrites.get_mut(id) else {
                    appels.push_back(None);
                    continue;
                };
                let note = &mut exemplaires[0];
                note.citee = true;
                let ancre = revient.then(|| libre("ref", &note.numero, &mut pris));
                if let Some(ancre) = &ancre {
                    note.retours.push(Endroit {
                        page: page.clone(),
                        ancre: ancre.clone(),
                    });
                }
                appels.push_back(Some(AppelEcrit {
                    numero: note.numero.clone(),
                    vers: Endroit {
                        page: page_notes.clone(),
                        ancre: note.ancre.clone(),
                    },
                    ancre,
                }));
            }
            par_page.insert(page, appels);
        }
        for partie in &parties {
            for note in &partie.notes {
                if let Some((page, exemplaires)) = ecrites.remove(note.id.as_str()) {
                    if let Some(premiere) = exemplaires.first() {
                        let endroit = format!("{page}#{}", premiere.ancre);
                        self.endroits.insert(&note.id, endroit);
                    }
                    self.notes.entry(page).or_default().extend(exemplaires);
                }
            }
        }
        self.appels = RefCell::new(par_page);
    }

    /// Fait la table des matières : les couvertures, le livre, puis une seule ligne pour toutes
    /// les notes (EPB-25). Elle suit l'ordre des pages.
    fn faire_table(&self, fichiers: &HashMap<&str, String>) -> Vec<Entree> {
        let entree = |titre: String, page: &Page| Entree {
            titre,
            cible: page.fichier.clone(),
            dedans: Vec::new(),
        };
        let mut table = Vec::new();
        for page in &self.pages {
            match page.genre {
                Genre::Couverture(_) => table.push(entree(page.titre.clone(), page)),
                // Sa première ligne est déjà le résumé : le nom de la page est plus clair.
                Genre::Partie(partie)
                    if partie.genre.sorte == SortePartie::QuatriemeDeCouverture =>
                {
                    table.push(entree(self.mots.nommer(&partie.genre), page));
                }
                _ => {}
            }
        }
        table.extend(self.table_du_livre(&self.livre.parties, fichiers));
        let mut pages = self.pages.iter();
        if let Some(page) = pages.find(|page| matches!(page.genre, Genre::Notes(_))) {
            table.push(entree(self.mots.dire("notes"), page));
        }
        table
    }

    /// Rend les divisions, leurs chapitres, puis les intertitres jusqu'au niveau demandé.
    fn table_du_livre(
        &self,
        parties: &'a [Partie],
        fichiers: &HashMap<&str, String>,
    ) -> Vec<Entree> {
        let entree = |partie: &'a Partie| {
            let page = format!("{}.xhtml", fichiers[partie.id.as_str()]);
            let mut dedans = Vec::new();
            for bloc in &partie.blocs {
                if let Contenu::Intertitre(titre) = &bloc.contenu
                    && i64::from(titre.niveau) <= self.options.toc_depth
                    && let Some(ancre) = self.ancres.get(bloc.id.as_str())
                {
                    let entree = Entree {
                        titre: en_ligne(&sans_appels(&titre.textes)),
                        cible: format!("{page}#{ancre}"),
                        dedans: Vec::new(),
                    };
                    ranger(&mut dedans, titre.niveau.saturating_sub(2), entree);
                }
            }
            dedans.extend(self.table_du_livre(&partie.sous_parties, fichiers));
            Entree {
                titre: titre_de(partie, self.mots),
                cible: page,
                dedans,
            }
        };
        let du_livre = |partie: &&Partie| !est_a_part(partie);
        parties.iter().filter(du_livre).map(entree).collect()
    }

    /// Rend l'appel suivant d'une page. Il y en a un par appel du livre, dans le même ordre.
    pub fn prochain_appel(&self, page: &str) -> Option<AppelEcrit> {
        self.appels.borrow_mut().get_mut(page)?.pop_front()?
    }

    /// Rend l'adresse d'un endroit du livre, vu d'une page. `None` s'il n'existe pas.
    pub fn adresse(&self, id: &str, page: &str) -> Option<String> {
        let endroit = self.endroits.get(id)?;
        let ici = endroit
            .strip_prefix(page)
            .filter(|suite| suite.starts_with('#'));
        Some(ici.unwrap_or(endroit).to_string())
    }

    /// Rend la première page du vrai texte, après les préfaces et les dédicaces.
    pub fn debut_du_texte(&self) -> Option<&Page<'a>> {
        let partie =
            |page: &&Page| matches!(page.genre, Genre::Partie(partie) if !est_a_part(partie));
        let texte = |page: &&Page| {
            matches!(page.genre, Genre::Partie(partie) if matches!(
                partie.genre.sorte,
                SortePartie::Division
                    | SortePartie::Chapitre
                    | SortePartie::Prologue
                    | SortePartie::Introduction
            ))
        };
        let mut pages = self.pages.iter();
        pages.find(texte).or_else(|| self.pages.iter().find(partie))
    }
}

/// Dit si une partie entoure le livre sans en être un chapitre.
fn est_a_part(partie: &Partie) -> bool {
    matches!(
        partie.genre.sorte,
        SortePartie::PageDeGarde | SortePartie::QuatriemeDeCouverture
    )
}

/// Range un intertitre sous le dernier du niveau d'au-dessus. Un niveau sauté ne le perd pas.
fn ranger(entrees: &mut Vec<Entree>, profondeur: u8, entree: Entree) {
    match entrees.last_mut() {
        Some(derniere) if profondeur > 0 => ranger(&mut derniere.dedans, profondeur - 1, entree),
        _ => entrees.push(entree),
    }
}

/// Rend le titre d'une partie sur une ligne, ou le nom de sa sorte.
pub fn titre_de(partie: &Partie, mots: &Mots) -> String {
    let titre = en_ligne(&sans_appels(&partie.titre));
    if titre.is_empty() {
        mots.nommer(&partie.genre)
    } else {
        titre
    }
}

/// Rend un texte sans style ni appel de note, pour la table ou la description d'une image.
///
/// L'espace qui précédait un appel part avec lui, sauf entre deux mots : « voitures [1]. »
/// donne « voitures. ».
pub fn sans_appels(textes: &[Texte]) -> String {
    fn relever(textes: &[Texte], texte: &mut String, apres_un_appel: &mut bool) {
        for morceau in textes {
            match morceau {
                Texte::Brut(brut) => {
                    if std::mem::take(apres_un_appel)
                        && !brut.texte.starts_with(char::is_alphanumeric)
                    {
                        texte.truncate(texte.trim_end_matches([' ', '\t']).len());
                    }
                    texte.push_str(&brut.texte);
                }
                Texte::Italique(g) | Texte::Gras(g) | Texte::Exposant(g) | Texte::Indice(g) => {
                    relever(&g.textes, texte, apres_un_appel);
                }
                Texte::Lien(lien) => relever(&lien.textes, texte, apres_un_appel),
                Texte::Etranger(etranger) => relever(&etranger.textes, texte, apres_un_appel),
                Texte::RetourLigne(_) => texte.push(' '),
                Texte::AppelNote(_) => *apres_un_appel = true,
                Texte::Inconnu(_) => {}
            }
        }
    }
    let mut texte = String::new();
    let mut apres_un_appel = false;
    relever(textes, &mut texte, &mut apres_un_appel);
    if apres_un_appel {
        texte.truncate(texte.trim_end().len());
    }
    texte
}

fn en_ligne(texte: &str) -> String {
    texte
        .split([' ', '\n', '\t'])
        .filter(|mot| !mot.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

/// Rend `chapter-03` pour le chapitre 3.
fn nom_simple(partie: &Partie, largeur: usize) -> String {
    let genre = &partie.genre;
    let mut nom = slug(&genre.sorte).to_string();
    if let Some(numero) = genre.numero {
        nom = format!("{nom}-{numero:0largeur$}");
    }
    let libre = genre.nom.as_deref().unwrap_or_default().to_lowercase();
    let mots = libre.split(|c: char| !c.is_ascii_alphanumeric());
    for mot in mots.filter(|mot| !mot.is_empty()) {
        nom = format!("{nom}-{mot}");
    }
    nom
}

fn plus_grand_numero(parties: &[Partie]) -> u32 {
    let numeros = parties.iter().map(|partie| {
        let dedans = plus_grand_numero(&partie.sous_parties);
        partie.genre.numero.unwrap_or(0).max(dedans)
    });
    numeros.max().unwrap_or(0)
}

/// Rend un nom d'ancre encore libre dans une page : `note-3`, puis `note-3-2`.
fn libre(debut: &str, numero: &str, pris: &mut HashSet<String>) -> String {
    let permis: String = numero.chars().filter(char::is_ascii_alphanumeric).collect();
    let base = if permis.is_empty() {
        debut.to_string()
    } else {
        format!("{debut}-{permis}")
    };
    let mut nom = base.clone();
    let mut rang = 2;
    while !pris.insert(nom.clone()) {
        nom = format!("{base}-{rang}");
        rang += 1;
    }
    nom
}

/// Rend toutes les parties, divisions comprises, dans l'ordre du livre.
pub fn toutes<'a>(parties: &'a [Partie]) -> Box<dyn Iterator<Item = &'a Partie> + 'a> {
    let avec_dedans =
        |partie: &'a Partie| std::iter::once(partie).chain(toutes(&partie.sous_parties));
    Box::new(parties.iter().flat_map(avec_dedans))
}

/// Montre chaque morceau de texte d'une partie, notes comprises.
fn parcourir<'a>(partie: &'a Partie, voir: &mut impl FnMut(&'a Texte)) {
    parcourir_corps(partie, voir);
    partie
        .titre_notes
        .iter()
        .for_each(|texte| visiter(texte, voir));
    for note in &partie.notes {
        parcourir_blocs(&note.blocs, voir);
    }
}

/// Montre chaque morceau de texte de la page d'une partie, dans l'ordre où il est écrit.
fn parcourir_corps<'a>(partie: &'a Partie, voir: &mut impl FnMut(&'a Texte)) {
    for texte in partie.titre.iter().chain(&partie.sous_titre) {
        visiter(texte, voir);
    }
    parcourir_blocs(&partie.blocs, voir);
}

fn parcourir_blocs<'a>(blocs: &'a [Bloc], voir: &mut impl FnMut(&'a Texte)) {
    for bloc in blocs {
        let textes = match &bloc.contenu {
            Contenu::Paragraphe(p) => &p.textes,
            Contenu::Intertitre(t) => &t.textes,
            Contenu::Image(i) => &i.legende,
            // `simplifier` a remplacé les autres sortes.
            _ => continue,
        };
        textes.iter().for_each(|texte| visiter(texte, voir));
    }
}

fn visiter<'a>(texte: &'a Texte, voir: &mut impl FnMut(&'a Texte)) {
    voir(texte);
    let dedans = match texte {
        Texte::Italique(g) | Texte::Gras(g) | Texte::Exposant(g) | Texte::Indice(g) => &g.textes,
        Texte::Lien(lien) => &lien.textes,
        Texte::Etranger(etranger) => &etranger.textes,
        _ => return,
    };
    dedans.iter().for_each(|texte| visiter(texte, voir));
}

/// Compte les appels d'une note dans le corps d'une partie.
fn compter_appels(partie: &Partie, note: &str) -> usize {
    let mut nombre = 0;
    parcourir_corps(partie, &mut |texte| {
        nombre += usize::from(matches!(texte, Texte::AppelNote(appel) if appel.note == note));
    });
    nombre
}

#[cfg(test)]
mod tests {
    use librifix_contrat::livre::AppelNote;

    use super::*;

    #[test]
    fn epb_24_un_appel_retire_emporte_son_espace() {
        let sans = |avant: &str, apres: &str| {
            let appel = Texte::AppelNote(AppelNote::default());
            sans_appels(&[Texte::brut(avant), appel, Texte::brut(apres)])
        };
        assert_eq!(sans("Un schéma ", ""), "Un schéma");
        assert_eq!(sans("voitures ", ". Mais"), "voitures. Mais");
        assert_eq!(sans("un mot ", " suivi"), "un mot suivi");
        assert_eq!(sans("un mot ", "suivi"), "un mot suivi");
        assert_eq!(sans("un mot", " !"), "un mot !");
    }
}
