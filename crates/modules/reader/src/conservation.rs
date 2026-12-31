//! Vérifier qu'aucun texte n'a disparu entre les sources et le livre (SIG-12).
//!
//! Chaque ligne des sources est cherchée dans le livre, à l'endroit qui dit venir d'elle. Une
//! ligne absente est remise après sa voisine, et signalée. Ce contrôle ne sait pas pourquoi une
//! ligne manque : c'est un filet, et la vraie correction est ailleurs dans `reader`.

use std::collections::{BTreeMap, HashMap, HashSet};

use librifix_contrat::livre::{Bloc, Contenu, Livre, Origine, Paragraphe, Partie, Texte};
use librifix_contrat::signalement::Signalement;
use librifix_contrat::texte_brut::Fichier;
use librifix_motifs::Case;

use crate::convention::Convention;
use crate::notes::fin_de_texte::est_un_trait;
use crate::structure::decoupe;
use crate::texte::lignes;
use crate::texte::{Morceau, analyser, extrait, visible};

/// Entoure un appel dans un texte simplifié. Aucun texte ne peut contenir ce caractère : les
/// caractères de contrôle ont été retirés.
const APPEL: char = '\u{1}';
/// Un retour à la ligne dans un texte simplifié.
const RETOUR: char = '\u{2}';

/// Ce qui n'a pas à être dans le livre. Chaque cas est déjà dit à l'utilisateur, ou voulu par
/// lui.
#[derive(Default)]
pub struct Justifiees {
    /// Des fichiers entiers, comme la table des matières.
    pub fichiers: HashSet<String>,
    /// Des lignes, avec leur fichier.
    pub lignes: HashSet<(String, u32)>,
}

impl Justifiees {
    /// Ajoute des lignes d'un fichier.
    pub fn ajouter(&mut self, fichier: &str, numeros: impl IntoIterator<Item = u32>) {
        let lignes = numeros.into_iter().map(|n| (fichier.to_string(), n));
        self.lignes.extend(lignes);
    }

    fn contient(&self, fichier: &str, numero: u32) -> bool {
        self.fichiers.contains(fichier) || self.lignes.contains(&(fichier.to_string(), numero))
    }
}

/// Une ligne des sources absente du livre.
#[derive(Debug, Clone, PartialEq)]
struct Perdue {
    fichier: String,
    numero: u32,
    texte: String,
}

/// Cherche chaque ligne des sources dans le livre, et y remet celles qui manquent.
///
/// Rend un signalement par ligne remise. Il est bloquant si rien ne dit où la remettre.
pub fn verifier(
    livre: &mut Livre,
    fichiers: &[Fichier],
    justifiees: &Justifiees,
    convention: &Convention,
) -> Vec<Signalement> {
    let perdues = chercher(livre, fichiers, justifiees, convention);
    let remettre = |perdue: Perdue| {
        let remise = remettre(livre, &perdue);
        tracing::warn!(
            fichier = perdue.fichier,
            ligne = perdue.numero,
            remise,
            "ligne absente du livre"
        );
        let signalement = if remise {
            Signalement::a_verifier("text-put-back")
        } else {
            Signalement::bloquant("text-lost")
        };
        signalement
            .avec("text", extrait(&perdue.texte))
            .dans(&perdue.fichier, perdue.numero)
    };
    perdues.into_iter().map(remettre).collect()
}

/// Rend les lignes des sources absentes du livre, dans l'ordre des fichiers.
fn chercher(
    livre: &Livre,
    fichiers: &[Fichier],
    justifiees: &Justifiees,
    convention: &Convention,
) -> Vec<Perdue> {
    let mut index = Index::new(livre);
    let mut perdues = Vec::new();
    for fichier in fichiers {
        for ligne in lignes::lire(&fichier.lignes).0 {
            if ligne.est_vide()
                || justifiees.contient(&fichier.chemin, ligne.numero)
                // Presque toutes les lignes sont dans ce cas, le moins long à vérifier.
                || index.est_un_bloc(&fichier.chemin, ligne.numero, &ligne.texte)
                || est_un_trait(&ligne.texte, convention)
            {
                continue;
            }
            let lectures = lectures(&ligne.texte, convention);
            // Une ligne de `&nbsp;` n'est faite que d'espaces : il n'y a rien à perdre.
            if lectures
                .first()
                .is_some_and(|l| l.elements.is_empty() && l.entier.is_empty())
            {
                continue;
            }
            // Un titre ne dit pas d'où il vient : il passe après les blocs.
            let trouvee = lectures
                .iter()
                .any(|l| index.est_dans_un_bloc(&fichier.chemin, ligne.numero, l, convention))
                || lectures.iter().any(|l| index.est_un_titre(l));
            if !trouvee {
                perdues.push(Perdue {
                    fichier: fichier.chemin.clone(),
                    numero: ligne.numero,
                    texte: ligne.texte,
                });
            }
        }
    }
    perdues
}

/// Un morceau d'une ligne, tel qu'il peut être dans le livre.
#[derive(Debug, Clone, PartialEq)]
enum Element {
    Texte(String),
    /// Un appel : devenu un lien vers sa note, ou resté tel qu'il était écrit.
    Appel {
        lien: String,
        ecrit: String,
    },
}

/// Une façon de comprendre une ligne.
#[derive(Debug, Clone, PartialEq)]
struct LectureDeLigne {
    /// Le numéro de la note qui commence ici, s'il y en a une.
    marque: Option<String>,
    elements: Vec<Element>,
    /// Le même texte avec sa ponctuation, pour une ligne qui n'a aucun mot, comme « … ».
    entier: String,
}

/// Rend toutes les façons de lire une ligne. `reader` en a choisi une, mais laquelle dépend du
/// livre entier : il suffit que l'une d'elles s'y trouve.
fn lectures(texte: &str, convention: &Convention) -> Vec<LectureDeLigne> {
    let mut lectures = Vec::new();
    lire_sans_marque(texte, None, convention, &mut lectures);
    for motif in &convention.debuts_notes {
        if let Some(trouve) = motif.ligne(texte)
            && let Some(marque) = trouve.nombre(texte)
        {
            let suite = trouve.place(Case::Texte).map_or("", |place| &texte[place]);
            lire_sans_marque(suite, Some(marque), convention, &mut lectures);
        }
    }
    lectures
}

/// Lit une ligne sans rien y chercher d'autre que des appels et des styles.
fn telle_quelle(texte: &str, marque: Option<String>, convention: &Convention) -> LectureDeLigne {
    let morceaux = analyser(texte, convention, 0);
    let mut elements = Vec::new();
    en_elements(&morceaux, &mut elements);
    LectureDeLigne {
        marque,
        elements,
        entier: serrer(&visible(&morceaux)),
    }
}

fn lire_sans_marque(
    texte: &str,
    marque: Option<String>,
    convention: &Convention,
    lectures: &mut Vec<LectureDeLigne>,
) {
    let mut ajouter = |texte: &str| {
        lectures.push(telle_quelle(texte, marque.clone(), convention));
    };
    ajouter(texte);
    let intertitres = convention.intertitres.iter().map(|(_, motif)| motif);
    for motif in intertitres.chain(&convention.images) {
        let Some(trouve) = motif.ligne(texte) else {
            continue;
        };
        // D'une image, seule la légende est un texte.
        let place = trouve.place(Case::Texte).or(trouve.place(Case::Legende));
        ajouter(place.map_or("", |place| &texte[place]));
    }
    if let Some(titre) = decoupe::sans_signe(texte, convention) {
        ajouter(titre);
    }
    // Un style ouvert sur une ligne et fermé sur la suivante : seuls les deux ensemble
    // retirent ses signes.
    let mut nu = texte.to_string();
    for style in &convention.styles {
        nu = nu.replace(&style.ouvre, "").replace(&style.ferme, "");
    }
    if nu != texte {
        ajouter(&nu);
    }
}

fn en_elements(morceaux: &[Morceau], elements: &mut Vec<Element>) {
    for morceau in morceaux {
        match morceau {
            Morceau::Texte(texte) => ajouter_texte(elements, &mots(texte)),
            Morceau::Style(_, dedans) => en_elements(dedans, elements),
            Morceau::Code { caractere, .. } => {
                ajouter_texte(elements, &mots(&caractere.to_string()));
            }
            Morceau::Retour => ajouter_texte(elements, &RETOUR.to_string()),
            Morceau::Appel(appel) => elements.push(Element::Appel {
                lien: format!("{APPEL}{}{APPEL}", appel.marque),
                ecrit: mots(&appel.ecrit),
            }),
        }
    }
}

fn ajouter_texte(elements: &mut Vec<Element>, texte: &str) {
    match elements.last_mut() {
        Some(Element::Texte(dernier)) => dernier.push_str(texte),
        _ if texte.is_empty() => {}
        _ => elements.push(Element::Texte(texte.to_string())),
    }
}

/// Garde les lettres et les chiffres : la ponctuation dépend des signes de la convention.
fn mots(texte: &str) -> String {
    texte.chars().filter(|c| c.is_alphanumeric()).collect()
}

fn serrer(texte: &str) -> String {
    texte.chars().filter(|c| !c.is_whitespace()).collect()
}

/// Un texte du livre, simplifié pour être comparé.
#[derive(Default)]
struct Contenant {
    mots: String,
    entier: String,
    /// Jusqu'où il a déjà servi : deux lignes pareilles doivent être là deux fois.
    lu: usize,
    /// Le numéro de la note qu'il commence, s'il en commence une.
    marque: Option<String>,
    image: bool,
}

impl Contenant {
    fn est_exactement(&mut self, texte: &str) -> bool {
        let ligne = texte.chars().filter(|c| c.is_alphanumeric());
        let ici = self.mots.chars().filter(|c| !matches!(*c, APPEL | RETOUR));
        let exact = self.lu == 0 && !self.mots.is_empty() && ligne.eq(ici);
        if exact {
            self.lu = self.mots.len();
        }
        exact
    }

    fn contient(&mut self, lecture: &LectureDeLigne) -> bool {
        if lecture.elements.is_empty() {
            // Sans aucun mot, une image se suffit, et une ponctuation doit être là.
            let ponctuation = !lecture.entier.is_empty() && self.entier.contains(&lecture.entier);
            return ponctuation || lecture.entier.is_empty() && self.image;
        }
        let debuts = self.mots[self.lu..]
            .char_indices()
            .map(|(i, _)| self.lu + i);
        let mut fins = debuts.filter_map(|debut| suivre(&self.mots[debut..], &lecture.elements));
        let Some(reste) = fins.next() else {
            return false;
        };
        self.lu = self.mots.len() - reste;
        true
    }
}

/// Un titre du livre, coupé à ses retours à la ligne.
struct Titre {
    lignes: Vec<LigneDeTitre>,
}

struct LigneDeTitre {
    mots: String,
    entier: String,
    /// Vrai si une ligne des sources y a déjà été retrouvée.
    prise: bool,
}

impl Titre {
    fn new(textes: Contenant) -> Self {
        let entiers = textes.entier.split(RETOUR);
        let lignes = textes.mots.split(RETOUR).zip(entiers);
        Self {
            lignes: lignes
                .map(|(mots, entier)| LigneDeTitre {
                    mots: mots.to_string(),
                    entier: entier.to_string(),
                    prise: false,
                })
                .collect(),
        }
    }

    /// Dit si une ligne de ce titre est exactement celle-ci.
    fn a_pour_ligne(&mut self, lecture: &LectureDeLigne) -> bool {
        if lecture.elements.is_empty() && lecture.entier.is_empty() {
            return false;
        }
        // Une ligne qui contient `<br>` en fait plusieurs dans le livre.
        let retours = |element: &Element| match element {
            Element::Texte(texte) => texte.matches(RETOUR).count(),
            Element::Appel { .. } => 0,
        };
        let nombre = 1 + lecture.elements.iter().map(retours).sum::<usize>();
        let convient = |lignes: &[LigneDeTitre]| {
            let mots: Vec<&str> = lignes.iter().map(|ligne| ligne.mots.as_str()).collect();
            let mots = mots.join(&RETOUR.to_string());
            lignes.iter().all(|ligne| !ligne.prise)
                && suivre(&mots, &lecture.elements) == Some(0)
                && (!lecture.elements.is_empty() || lignes[0].entier == lecture.entier)
        };
        let Some(debut) = self.lignes.windows(nombre).position(convient) else {
            return false;
        };
        for ligne in &mut self.lignes[debut..debut + nombre] {
            ligne.prise = true;
        }
        true
    }
}

/// Si un texte commence par ces éléments, rend la longueur de ce qui reste après eux.
fn suivre(texte: &str, elements: &[Element]) -> Option<usize> {
    let mut reste = texte;
    for element in elements {
        reste = match element {
            Element::Texte(mots) => reste.strip_prefix(mots.as_str())?,
            Element::Appel { lien, ecrit } => reste
                .strip_prefix(lien.as_str())
                .or_else(|| reste.strip_prefix(ecrit.as_str()))?,
        };
    }
    Some(reste.len())
}

/// Les textes du livre, rangés par la ligne d'où ils viennent.
struct Index {
    blocs: HashMap<String, BTreeMap<u32, Vec<Contenant>>>,
    /// Les titres, dont le livre ne dit pas la ligne.
    titres: Vec<Titre>,
    /// Les numéros de notes, pour une note dont le texte est à la ligne suivante.
    marques: HashSet<String>,
}

impl Index {
    fn new(livre: &Livre) -> Self {
        let mut index = Self {
            blocs: HashMap::new(),
            titres: Vec::new(),
            marques: HashSet::new(),
        };
        for partie in &livre.parties {
            index.ranger(partie);
        }
        index
    }

    fn ranger(&mut self, partie: &Partie) {
        let marques: HashMap<&str, &str> = partie
            .notes
            .iter()
            .map(|note| (note.id.as_str(), note.marque.as_str()))
            .collect();
        for titre in [&partie.titre, &partie.titre_notes] {
            self.titres.push(Titre::new(contenant(titre, &marques)));
        }
        for bloc in &partie.blocs {
            self.ranger_bloc(bloc, None, &marques);
        }
        for note in &partie.notes {
            self.marques.insert(note.marque.clone());
            for (rang, bloc) in note.blocs.iter().enumerate() {
                let marque = (rang == 0).then(|| note.marque.clone());
                self.ranger_bloc(bloc, marque, &marques);
            }
        }
        for partie in &partie.sous_parties {
            self.ranger(partie);
        }
    }

    fn ranger_bloc(&mut self, bloc: &Bloc, marque: Option<String>, marques: &HashMap<&str, &str>) {
        let Some((fichier, ligne)) = place(bloc) else {
            return;
        };
        let textes: &[Texte] = match &bloc.contenu {
            Contenu::Paragraphe(paragraphe) => &paragraphe.textes,
            Contenu::Intertitre(titre) => &titre.textes,
            Contenu::Image(image) => &image.legende,
            // `reader` ne crée que des séparations en plus : elles n'ont pas de texte.
            _ => &[],
        };
        let contenant = Contenant {
            marque,
            image: matches!(bloc.contenu, Contenu::Image(_)),
            ..contenant(textes, marques)
        };
        let lignes = self.blocs.entry(fichier.to_string()).or_default();
        lignes.entry(ligne).or_default().push(contenant);
    }

    /// Dit si un bloc entier est cette ligne, mot pour mot. Un appel compte pour son numéro.
    fn est_un_bloc(&mut self, fichier: &str, numero: u32, texte: &str) -> bool {
        let lignes = self.blocs.get_mut(fichier);
        let ici = lignes.and_then(|lignes| lignes.get_mut(&numero));
        ici.is_some_and(|contenants| contenants.iter_mut().any(|c| c.est_exactement(texte)))
    }

    fn est_un_titre(&mut self, lecture: &LectureDeLigne) -> bool {
        let mut titres = self.titres.iter_mut();
        lecture.marque.is_none() && titres.any(|titre| titre.a_pour_ligne(lecture))
    }

    /// Cherche une ligne dans le bloc qui vient d'elle.
    fn est_dans_un_bloc(
        &mut self,
        fichier: &str,
        numero: u32,
        lecture: &LectureDeLigne,
        convention: &Convention,
    ) -> bool {
        if lecture.marque.is_some() && lecture.elements.is_empty() && lecture.entier.is_empty() {
            return lecture.marque.iter().any(|m| self.marques.contains(m));
        }
        let lignes = self.blocs.get_mut(fichier);
        // Un paragraphe de plusieurs lignes ne garde que la première.
        let ici = lignes.and_then(|lignes| lignes.range_mut(..=numero).next_back());
        let ici = ici.filter(|(ligne, _)| **ligne == numero || convention.ligne_vide);
        let Some((_, contenants)) = ici else {
            return false;
        };
        let mut memes = contenants
            .iter_mut()
            .filter(|contenant| lecture.marque.is_none() || contenant.marque == lecture.marque);
        memes.any(|contenant| contenant.contient(lecture))
    }
}

fn place(bloc: &Bloc) -> Option<(&str, u32)> {
    let origine = bloc.origine.as_ref()?;
    Some((origine.fichier.as_deref()?, origine.ligne?))
}

fn contenant(textes: &[Texte], marques: &HashMap<&str, &str>) -> Contenant {
    let mut contenant = Contenant::default();
    relever(textes, marques, &mut contenant);
    contenant
}

fn relever(textes: &[Texte], marques: &HashMap<&str, &str>, contenant: &mut Contenant) {
    for texte in textes {
        match texte {
            Texte::Brut(brut) => {
                contenant.mots.push_str(&mots(&brut.texte));
                contenant.entier.push_str(&serrer(&brut.texte));
            }
            Texte::Italique(g) | Texte::Gras(g) | Texte::Exposant(g) | Texte::Indice(g) => {
                relever(&g.textes, marques, contenant);
            }
            Texte::AppelNote(appel) => {
                let marque = marques.get(appel.note.as_str()).copied().unwrap_or("");
                contenant.mots.push_str(&format!("{APPEL}{marque}{APPEL}"));
            }
            Texte::RetourLigne(_) => {
                contenant.mots.push(RETOUR);
                contenant.entier.push(RETOUR);
            }
            // `reader` n'en crée pas d'autres.
            _ => {}
        }
    }
}

/// Remet une ligne perdue à côté de sa voisine : après celle d'avant, sinon avant celle
/// d'après. Rend faux si rien du même fichier n'est dans le livre.
fn remettre(livre: &mut Livre, perdue: &Perdue) -> bool {
    let mut numeros = Vec::new();
    parcourir(&mut livre.parties, &mut |blocs| {
        let places = blocs.iter().filter_map(place);
        let ici = places.filter(|(fichier, _)| *fichier == perdue.fichier);
        numeros.extend(ici.map(|(_, ligne)| ligne));
        false
    });
    let avant = numeros.iter().copied().filter(|n| *n < perdue.numero).max();
    let apres = numeros.iter().copied().min();
    let Some(voisine) = avant.or(apres) else {
        return false;
    };
    let mut bloc = Bloc::new(Contenu::Paragraphe(Paragraphe {
        // Rien n'est interprété : la ligne est rendue comme elle était écrite.
        textes: vec![Texte::brut(&perdue.texte)],
        ..Paragraphe::default()
    }));
    bloc.origine = Some(Origine {
        fichier: Some(perdue.fichier.clone()),
        ligne: Some(perdue.numero),
        ..Origine::default()
    });
    let mut bloc = Some(bloc);
    parcourir(&mut livre.parties, &mut |blocs| {
        let est_voisine = |b: &Bloc| place(b) == Some((perdue.fichier.as_str(), voisine));
        let Some(i) = blocs.iter().rposition(est_voisine) else {
            return false;
        };
        if let Some(bloc) = bloc.take() {
            blocs.insert(i + usize::from(avant.is_some()), bloc);
        }
        true
    })
}

/// Montre à `voir` chaque suite de blocs du livre, jusqu'à ce qu'il rende vrai.
fn parcourir(parties: &mut [Partie], voir: &mut impl FnMut(&mut Vec<Bloc>) -> bool) -> bool {
    parties.iter_mut().any(|partie| {
        voir(&mut partie.blocs)
            || partie.notes.iter_mut().any(|note| voir(&mut note.blocs))
            || parcourir(&mut partie.sous_parties, voir)
    })
}

#[cfg(test)]
mod tests {
    use librifix_contrat::livre::{Objet, SortePartie};
    use librifix_contrat::signalement::Gravite;
    use librifix_contrat::texte_brut::Ligne;
    use serde_json::{Value, json};

    use super::*;

    /// La convention par défaut, assemblée comme le ferait le core.
    fn convention() -> Convention {
        let mut options = json!({"order": []});
        for toml in [
            include_str!("../../../../conventions/file-names.toml"),
            include_str!("../../../../conventions/librifix.toml"),
        ] {
            let table: Objet = toml::from_str(toml).unwrap();
            for (nom, valeur) in table {
                match valeur {
                    Value::Object(rubrique) => {
                        for (cle, valeur) in rubrique {
                            options[&nom][&cle] = valeur;
                        }
                    }
                    valeur => options[&nom] = valeur,
                }
            }
        }
        Convention::preparer(options.as_object().unwrap()).unwrap()
    }

    fn fichier(texte: &str) -> Fichier {
        let lignes = (1..).zip(texte.lines()).map(|(n, l)| Ligne::new(n, l));
        Fichier::new("a.txt", lignes.collect())
    }

    /// Un livre dont chaque bloc vient de la ligne donnée.
    fn livre(titre: &str, blocs: &[(u32, &str)]) -> Livre {
        let mut partie = Partie::new(SortePartie::Chapitre);
        partie.titre = vec![Texte::brut(titre)];
        for (ligne, texte) in blocs {
            let mut bloc = Bloc::new(Contenu::Paragraphe(Paragraphe {
                textes: vec![Texte::brut(texte)],
                ..Paragraphe::default()
            }));
            bloc.origine = Some(Origine {
                fichier: Some("a.txt".to_string()),
                ligne: Some(*ligne),
                ..Origine::default()
            });
            partie.blocs.push(bloc);
        }
        Livre::new(vec![partie])
    }

    fn lignes_du_livre(livre: &Livre) -> Vec<u32> {
        let blocs = livre.parties[0].blocs.iter();
        blocs.filter_map(|bloc| Some(place(bloc)?.1)).collect()
    }

    #[test]
    fn sig_12_un_livre_entier_ne_dit_rien() {
        let texte = "Titre\n\nUn *mot* ici.\n* * *\n…\n\\# Annulé";
        let mut livre = livre("Titre", &[(3, "Un mot ici."), (5, "…"), (6, "# Annulé")]);
        let trouves = verifier(
            &mut livre,
            &[fichier(texte)],
            &Justifiees::default(),
            &convention(),
        );
        assert_eq!(trouves, []);
    }

    #[test]
    fn sig_12_une_ligne_perdue_est_remise_apres_sa_voisine() {
        let texte = "Titre\nUn.\nDeux.\nDeux.\nTrois.";
        // Le deuxième « Deux. » manque : le premier ne doit pas le cacher.
        let mut incomplet = livre("Titre", &[(3, "Deux."), (5, "Trois.")]);
        let trouves = verifier(
            &mut incomplet,
            &[fichier(texte)],
            &Justifiees::default(),
            &convention(),
        );
        assert_eq!(lignes_du_livre(&incomplet), [2, 3, 4, 5]);
        let codes: Vec<(&str, Option<u32>)> = trouves
            .iter()
            .map(|s| (s.code.as_str(), s.origine.ligne))
            .collect();
        assert_eq!(
            codes,
            [("text-put-back", Some(2)), ("text-put-back", Some(4))]
        );
        // Une fois remises, plus rien ne manque.
        let encore = verifier(
            &mut incomplet,
            &[fichier(texte)],
            &Justifiees::default(),
            &convention(),
        );
        assert_eq!(encore, []);
    }

    #[test]
    fn sig_12_une_ligne_qu_on_ne_sait_pas_remettre_bloque_le_livre() {
        let mut vide = livre("Autre", &[]);
        let sources = [fichier("Perdu")];
        let trouves = verifier(&mut vide, &sources, &Justifiees::default(), &convention());
        assert_eq!(trouves[0].code, "text-lost");
        assert_eq!(trouves[0].gravite, Gravite::Bloquant);
        // Ce que l'utilisateur a retiré n'est pas une perte.
        let mut justifiees = Justifiees::default();
        justifiees.ajouter("a.txt", [1]);
        assert_eq!(
            verifier(&mut vide, &sources, &justifiees, &convention()),
            []
        );
    }
}
