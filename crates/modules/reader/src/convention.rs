//! La convention : la façon d'écrire de l'utilisateur, prête à être appliquée.
//!
//! Tout vient des réglages. Aucune façon d'écrire n'est fixée ici (CNV-1).

use std::collections::{BTreeMap, HashMap, HashSet};

use librifix_contrat::livre::{Objet, SortePartie};
use librifix_contrat::signalement::Signalement;
use librifix_motifs::fautes::Fautes;
use librifix_motifs::{Case, ErreurMotif, Motif};
use serde::Deserialize;
use serde_json::Value;

use crate::reponses::Reponses;

/// Les sortes de parties qu'un fichier peut contenir, dans l'ordre du livre (FIC-2), avec
/// leur nom sous `[files]`.
const PARTIES: [(&str, SortePartie); 24] = [
    ("title-page", SortePartie::PageDeGarde),
    ("also-by", SortePartie::DuMemeAuteur),
    ("copyright", SortePartie::MentionsLegales),
    ("dedication", SortePartie::Dedicace),
    ("epigraph", SortePartie::Epigraphe),
    ("preface", SortePartie::Preface),
    ("foreword", SortePartie::AvantPropos),
    ("introduction", SortePartie::Introduction),
    ("prologue", SortePartie::Prologue),
    ("chapter", SortePartie::Chapitre),
    ("epilogue", SortePartie::Epilogue),
    ("conclusion", SortePartie::Conclusion),
    ("afterword", SortePartie::Postface),
    ("appendix", SortePartie::Annexe),
    ("chronology", SortePartie::Chronologie),
    ("glossary", SortePartie::Glossaire),
    ("abbreviations", SortePartie::Abreviations),
    ("bibliography", SortePartie::Bibliographie),
    ("index", SortePartie::Index),
    ("acknowledgments", SortePartie::Remerciements),
    ("about-author", SortePartie::AProposDeLAuteur),
    ("other", SortePartie::Autre),
    ("colophon", SortePartie::AcheveDImprimer),
    ("back-cover", SortePartie::QuatriemeDeCouverture),
];

/// Les réglages, tels que le core les donne. La fiche garantit leur forme.
#[derive(Deserialize)]
struct Options {
    order: Vec<String>,
    files: BTreeMap<String, Vec<String>>,
    text: OptionsTexte,
    structure: OptionsStructure,
    notes: OptionsNotes,
    images: OptionsImages,
    style: OptionsStyle,
}

#[derive(Deserialize)]
#[serde(rename_all = "kebab-case")]
struct OptionsTexte {
    escape: String,
    html: bool,
    html_codes: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "kebab-case")]
struct OptionsStructure {
    title: Value,
    untitled: Vec<String>,
    title_separator: Vec<String>,
    paragraph: String,
    chapter: Vec<String>,
    subheading: Vec<String>,
    #[serde(rename = "subheading-3")]
    subheading_3: Vec<String>,
    #[serde(rename = "subheading-4")]
    subheading_4: Vec<String>,
    #[serde(rename = "subheading-5")]
    subheading_5: Vec<String>,
    #[serde(rename = "subheading-6")]
    subheading_6: Vec<String>,
    guess_subheading: bool,
    separator: Vec<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "kebab-case")]
struct OptionsNotes {
    reference: Vec<String>,
    reference_order: String,
    start: Vec<String>,
    placement: String,
    heading: Vec<String>,
    divider: Vec<String>,
}

#[derive(Deserialize)]
struct OptionsImages {
    line: Vec<String>,
}

#[derive(Deserialize)]
struct OptionsStyle {
    italic: Vec<String>,
    bold: Vec<String>,
    superscript: Vec<String>,
    subscript: Vec<String>,
}

/// Une mise en valeur, et les signes qui l'entourent.
#[derive(Debug, Clone)]
pub struct Style {
    pub sorte: SorteStyle,
    pub ouvre: String,
    pub ferme: String,
}

/// Les mises en valeur.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SorteStyle {
    Italique,
    Gras,
    Exposant,
    Indice,
}

/// Où sont les notes (NOT-2).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Placement {
    /// Dans leur fichier, ou à la fin du texte si elles y sont reconnues.
    Auto,
    /// Dans leur fichier seulement.
    Fichier,
    /// À la fin du texte, même si rien ne le prouve.
    Fin,
}

/// Une convention prête à l'emploi.
pub struct Convention {
    /// L'ordre voulu par l'utilisateur, vide s'il garde celui d'un livre ordinaire.
    pub ordre: Vec<String>,
    /// Les noms de fichiers de chaque sorte de partie, dans l'ordre du livre.
    pub parties: Vec<(SortePartie, Vec<Motif>)>,
    /// Les noms de fichiers de texte tels qu'ils sont écrits, pour en proposer un.
    pub noms_ecrits: Vec<String>,
    pub fichiers_notes: Vec<Motif>,
    pub couverture: Vec<Motif>,
    pub table_des_matieres: Vec<Motif>,
    /// Le signe qui annule un appel ou un style. Vide : aucun.
    pub echappement: String,
    /// Vrai pour comprendre aussi `<br>`, `<sup>` et `<sub>`.
    pub html: bool,
    /// Vrai pour remplacer les codes comme `&amp;` par leur caractère.
    pub codes_html: bool,
    /// Vrai si les paragraphes sont séparés par une ligne vide, faux si chaque ligne en est un.
    pub ligne_vide: bool,
    /// Les titres de chapitres écrits avec un signe, dans un fichier coupé.
    pub chapitres: Vec<Motif>,
    /// Les intertitres, avec leur niveau.
    pub intertitres: Vec<(u8, Motif)>,
    pub deviner_intertitres: bool,
    /// Ce qui sépare le nom d'une partie de son titre : « Chapitre 3 : Enfance ».
    pub separateurs_de_titre: Vec<String>,
    /// Les sortes de parties qui n'ont pas de titre, comme une dédicace.
    pub sans_titre: Vec<SortePartie>,
    pub separateurs: Vec<Motif>,
    /// Les noms de divisions, comme « Partie II » ou « Section 3 ».
    pub divisions: Vec<Motif>,
    pub appels: Vec<Motif>,
    /// Vrai si les premiers appels doivent suivre la numérotation (NOT-8).
    pub appels_en_ordre: bool,
    pub debuts_notes: Vec<Motif>,
    /// Les mêmes, avec un signe oublié ou remplacé.
    pub fautes_appels: Vec<Fautes>,
    pub fautes_notes: Vec<Fautes>,
    pub placement: Placement,
    /// Les titres écrits au-dessus des notes, comme « Notes ».
    pub titres_notes: Vec<Motif>,
    /// Les signes qui, répétés, font un trait au-dessus des notes.
    pub traits_notes: Vec<String>,
    pub images: Vec<Motif>,
    /// Les mises en valeur, du signe le plus long au plus court (MOT-6).
    pub styles: Vec<Style>,
    /// Ce que l'utilisateur a déjà répondu sur ce livre.
    pub reponses: Reponses,
}

impl Convention {
    /// Prépare une convention.
    ///
    /// Échoue avec tous les défauts trouvés, chacun nommant son réglage.
    pub fn preparer(options: &Objet) -> Result<Self, Vec<Signalement>> {
        let options: Options =
            serde_json::from_value(Value::Object(options.clone())).map_err(|cause| {
                // La convention par défaut donne tous les réglages. S'il en manque un, c'est
                // qu'un projet en a une copie incomplète.
                let defaut = Signalement::bloquant("incomplete-convention");
                vec![
                    defaut
                        .avec("detail", cause.to_string())
                        .sur_reglage("convention"),
                ]
            })?;
        let mut lecteur = Lecteur::default();
        let vide = Vec::new();
        let noms = |cle: &str| options.files.get(cle).unwrap_or(&vide);

        let structure = &options.structure;
        if structure.title != "first-line" {
            lecteur.pas_encore("structure.title", &structure.title.to_string());
        }
        let notes = &options.notes;
        if notes.placement == "page-bottom" {
            lecteur.pas_encore("notes.placement", &notes.placement);
        }

        let parties: Vec<(SortePartie, Vec<Motif>)> = PARTIES
            .into_iter()
            .map(|(cle, sorte)| {
                (
                    sorte,
                    lecteur.noms(&format!("files.{cle}"), noms(cle), None),
                )
            })
            .collect();
        let table = "table-of-contents";
        let table_des_matieres = lecteur.noms("files.table-of-contents", noms(table), None);
        let cles = PARTIES.iter().map(|(cle, _)| *cle);
        let motifs = parties.iter().map(|(_, motifs)| motifs);
        let mut sortes: Vec<(&str, &Vec<Motif>)> = cles.zip(motifs).collect();
        sortes.push((table, &table_des_matieres));
        let divisions = lecteur.noms("files.division", noms("division"), None);
        sortes.push(("division", &divisions));
        lecteur.refuser_doublons(&sortes, &options.files);
        let mut intertitres = Vec::new();
        for (niveau, nom, motifs) in [
            (2, "structure.subheading", &structure.subheading),
            (3, "structure.subheading-3", &structure.subheading_3),
            (4, "structure.subheading-4", &structure.subheading_4),
            (5, "structure.subheading-5", &structure.subheading_5),
            (6, "structure.subheading-6", &structure.subheading_6),
        ] {
            let motifs = lecteur.motifs(nom, motifs, Some(Case::Texte));
            intertitres.extend(motifs.into_iter().map(|motif| (niveau, motif)));
        }
        let style = &options.style;
        let mut styles = Vec::new();
        for (sorte, nom, motifs) in [
            (SorteStyle::Gras, "style.bold", &style.bold),
            (SorteStyle::Italique, "style.italic", &style.italic),
            (
                SorteStyle::Exposant,
                "style.superscript",
                &style.superscript,
            ),
            (SorteStyle::Indice, "style.subscript", &style.subscript),
        ] {
            styles.extend(lecteur.styles(sorte, nom, motifs));
        }
        if options.text.html {
            styles.extend(styles_html());
        }
        // Le tri garde l'ordre des motifs de même longueur : le premier de la liste gagne.
        styles.sort_by_key(|style| std::cmp::Reverse(style.ouvre.len()));

        let appels = lecteur.numeros("notes.reference", &notes.reference);
        let debuts_notes = lecteur.numeros("notes.start", &notes.start);
        // Dans l'ordre du livre. Une image de couverture n'est pas un texte.
        let cles = PARTIES.iter().map(|(cle, _)| *cle);
        let noms_ecrits = cles
            .chain([table, "division"])
            .flat_map(|cle| noms(cle).iter().cloned())
            .collect();
        let convention = Self {
            parties,
            noms_ecrits,
            fichiers_notes: lecteur.noms("files.notes", noms("notes"), Some(Case::Fichier)),
            couverture: lecteur.noms("files.cover", noms("cover"), None),
            table_des_matieres,
            ordre: options.order,
            echappement: options.text.escape,
            html: options.text.html,
            codes_html: options.text.html_codes,
            ligne_vide: structure.paragraph == "blank-line",
            chapitres: lecteur.motifs("structure.chapter", &structure.chapter, Some(Case::Texte)),
            intertitres,
            deviner_intertitres: structure.guess_subheading,
            separateurs_de_titre: lecteur
                .signes("structure.title-separator", &structure.title_separator),
            sans_titre: lecteur.sortes("structure.untitled", &structure.untitled),
            divisions,
            separateurs: lecteur.motifs("structure.separator", &structure.separator, None),
            fautes_appels: appels.iter().filter_map(Fautes::de).collect(),
            fautes_notes: debuts_notes.iter().filter_map(Fautes::de).collect(),
            appels,
            appels_en_ordre: notes.reference_order == "sequential",
            debuts_notes,
            placement: match notes.placement.as_str() {
                "file" => Placement::Fichier,
                "end" => Placement::Fin,
                _ => Placement::Auto,
            },
            titres_notes: lecteur.noms("notes.heading", &notes.heading, None),
            traits_notes: notes.divider.clone(),
            images: lecteur.motifs("images.line", &options.images.line, Some(Case::Fichier)),
            styles,
            reponses: Reponses::default(),
        };
        if lecteur.defauts.is_empty() {
            Ok(convention)
        } else {
            Err(lecteur.defauts)
        }
    }

    /// Dit si une ligne est une coupure entre deux scènes.
    pub fn est_un_separateur(&self, texte: &str) -> bool {
        let mut motifs = self.separateurs.iter();
        motifs.any(|motif| motif.ligne(texte).is_some())
    }

    /// Dit si une ligne est un intertitre écrit avec un signe.
    pub fn est_un_intertitre(&self, texte: &str) -> bool {
        let mut motifs = self.intertitres.iter();
        motifs.any(|(_, motif)| motif.ligne(texte).is_some())
    }
}

/// Lit des motifs et retient les défauts, pour les montrer tous ensemble.
#[derive(Default)]
struct Lecteur {
    defauts: Vec<Signalement>,
}

impl Lecteur {
    /// Lit des motifs de lignes ou de texte. `obligatoire` est la case qu'ils doivent avoir.
    fn motifs(&mut self, nom: &str, motifs: &[String], obligatoire: Option<Case>) -> Vec<Motif> {
        let juste = |motif: &Motif| obligatoire.is_none_or(|case| motif.cases().contains(&case));
        self.lire(nom, motifs, Motif::lire, juste)
    }

    /// Lit des motifs de noms de fichiers.
    fn noms(&mut self, nom: &str, motifs: &[String], obligatoire: Option<Case>) -> Vec<Motif> {
        let juste = |motif: &Motif| obligatoire.is_none_or(|case| motif.cases().contains(&case));
        self.lire(nom, motifs, Motif::lire_nom, juste)
    }

    /// Lit des motifs qui doivent contenir un numéro.
    fn numeros(&mut self, nom: &str, motifs: &[String]) -> Vec<Motif> {
        let numero = |case: &Case| matches!(case, Case::Nombre | Case::Romain | Case::Exposant);
        let juste = |motif: &Motif| motif.cases().iter().any(numero);
        self.lire(nom, motifs, Motif::lire, juste)
    }

    fn lire(
        &mut self,
        nom: &str,
        motifs: &[String],
        lire: impl Fn(&str) -> Result<Motif, ErreurMotif>,
        juste: impl Fn(&Motif) -> bool,
    ) -> Vec<Motif> {
        let mut lus = Vec::new();
        for texte in motifs {
            match lire(texte) {
                Ok(motif) if juste(&motif) => lus.push(motif),
                Ok(_) => self.defauts.push(case_absente(nom, texte)),
                Err(cause) => self.defauts.push(refus(nom, texte, cause)),
            }
        }
        lus
    }

    /// Lit des signes, pris au pied de la lettre. Un signe vide couperait partout.
    fn signes(&mut self, nom: &str, ecrits: &[String]) -> Vec<String> {
        if ecrits.iter().any(String::is_empty) {
            self.defauts.push(refus(nom, "", ErreurMotif::Vide));
        }
        ecrits.to_vec()
    }

    /// Lit des sortes de parties, écrites comme sous `[files]`.
    fn sortes(&mut self, nom: &str, ecrites: &[String]) -> Vec<SortePartie> {
        let mut sortes = Vec::new();
        for ecrite in ecrites {
            match PARTIES.into_iter().find(|(cle, _)| cle == ecrite) {
                Some((_, sorte)) => sortes.push(sorte),
                None => {
                    let defaut = Signalement::bloquant("unknown-part-kind");
                    let defaut = defaut.avec("name", ecrite.as_str());
                    self.defauts.push(defaut.sur_reglage(nom));
                }
            }
        }
        sortes
    }

    fn styles(&mut self, sorte: SorteStyle, nom: &str, motifs: &[String]) -> Vec<Style> {
        let motifs = self.lire(nom, motifs, Motif::lire, |motif| {
            motif.encadrement().is_some()
        });
        let en_style = |motif: &Motif| {
            let (ouvre, ferme) = motif.encadrement()?;
            Some(Style {
                sorte,
                ouvre: ouvre.to_string(),
                ferme: ferme.to_string(),
            })
        };
        motifs.iter().filter_map(en_style).collect()
    }

    /// Refuse un nom de fichier qui désigne deux sortes de parties : le choix se ferait au
    /// hasard de l'ordre.
    fn refuser_doublons(
        &mut self,
        sortes: &[(&str, &Vec<Motif>)],
        ecrits: &BTreeMap<String, Vec<String>>,
    ) {
        let mut connus: HashMap<&str, &str> = HashMap::new();
        let mut vus = HashSet::new();
        for (cle, motifs) in sortes {
            for motif in *motifs {
                let autre = *connus.entry(motif.forme()).or_insert(cle);
                // « colofón » et « colofon » sont le même nom : un seul message suffit.
                if autre == *cle || !vus.insert((motif.forme(), *cle)) {
                    continue;
                }
                let meme = |ecrit: &&String| {
                    Motif::lire_nom(ecrit).is_ok_and(|lu| lu.forme() == motif.forme())
                };
                let ecrit = ecrits.get(*cle).and_then(|noms| noms.iter().find(meme));
                let defaut = Signalement::bloquant("name-used-twice")
                    .avec("name", ecrit.map_or("", String::as_str))
                    .avec("first", autre)
                    .avec("second", *cle);
                self.defauts
                    .push(defaut.sur_reglage(&format!("files.{cle}")));
            }
        }
    }

    fn pas_encore(&mut self, nom: &str, valeur: &str) {
        let defaut = Signalement::bloquant("not-yet-supported").avec("value", valeur);
        self.defauts.push(defaut.sur_reglage(nom));
    }
}

/// Un motif bien écrit, mais sans la case dont ce réglage a besoin.
fn case_absente(nom: &str, motif: &str) -> Signalement {
    let defaut = Signalement::bloquant("pattern-without-slot").avec("pattern", motif);
    defaut.sur_reglage(nom)
}

fn refus(nom: &str, motif: &str, cause: ErreurMotif) -> Signalement {
    let defaut = match cause {
        ErreurMotif::Vide => Signalement::bloquant("pattern-empty"),
        ErreurMotif::CaseInconnue(case) => {
            Signalement::bloquant("pattern-unknown-slot").avec("slot", case)
        }
        ErreurMotif::CaseRepetee(case) => {
            Signalement::bloquant("pattern-repeated-slot").avec("slot", case)
        }
        ErreurMotif::TropLong => Signalement::bloquant("pattern-too-long"),
    };
    defaut.avec("pattern", motif).sur_reglage(nom)
}

/// Les balises de style du HTML, une norme et non une convention.
fn styles_html() -> impl Iterator<Item = Style> {
    [
        (SorteStyle::Italique, "em"),
        (SorteStyle::Italique, "i"),
        (SorteStyle::Gras, "strong"),
        (SorteStyle::Gras, "b"),
        (SorteStyle::Exposant, "sup"),
        (SorteStyle::Indice, "sub"),
    ]
    .into_iter()
    .map(|(sorte, balise)| Style {
        sorte,
        ouvre: format!("<{balise}>"),
        ferme: format!("</{balise}>"),
    })
}
