//! Le livre : ce que `reader` a compris des textes, et ce que `epub` met en page.
//!
//! Ce fichier décrit cette forme et la convertit en JSON, dans les deux sens. Il décrit le
//! sens, jamais l'apparence (LIV-4), et ne calcule pas les identifiants.
//!
//! Deux règles valent partout :
//! - `inconnus` garde les champs que cette version ne connaît pas, et les réécrit (LIV-10) ;
//! - un champ absent et un champ vide veulent dire la même chose, sauf la description
//!   d'une image (LIV-14).

use serde::de::{DeserializeOwned, Error as _};
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::{Map, Value};

use crate::versions::{self, ErreurLecture};

/// Le numéro du format écrit par cette version de Librifix.
///
/// Il n'augmente que si un champ est retiré ou change de sens, jamais pour un ajout (LIV-9).
pub const FORMAT: u32 = 1;

/// Un objet JSON gardé tel quel : des noms, et une valeur pour chacun.
pub type Objet = Map<String, Value>;

/// Un livre entier.
///
/// ```
/// use librifix_contrat::livre::{Bloc, Contenu, Livre, Paragraphe, Partie, SortePartie, Texte};
///
/// let paragraphe = Paragraphe {
///     textes: vec![Texte::brut("Turing naît à Londres.")],
///     ..Default::default()
/// };
/// let mut chapitre = Partie::new(SortePartie::Chapitre);
/// chapitre.blocs.push(Bloc::new(Contenu::Paragraphe(paragraphe)));
/// let livre = Livre::new(vec![chapitre]);
///
/// let json = livre.vers_json()?;
/// assert_eq!(Livre::depuis_json(&json)?, livre);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Livre {
    /// Le numéro du format, voir [`FORMAT`].
    pub format: u32,
    /// Le titre, les auteurs, la langue...
    #[serde(rename = "metadata", default)]
    pub metadonnees: Metadonnees,
    /// Le nom de l'image de couverture, dans `media/` (LIV-15).
    #[serde(rename = "cover", default, skip_serializing_if = "Option::is_none")]
    pub couverture: Option<String>,
    /// Les parties, dans l'ordre de lecture.
    #[serde(rename = "parts")]
    pub parties: Vec<Partie>,
    /// Ce que des modules ajoutent pour eux-mêmes, rangé sous leur nom (LIV-11).
    #[serde(default, skip_serializing_if = "Map::is_empty")]
    pub extensions: Objet,
    /// Les champs que cette version ne connaît pas.
    #[serde(flatten)]
    pub inconnus: Objet,
}

/// Ce qu'on sait du livre. Tout est facultatif ici : `reader` ne trouve pas tout dans les
/// textes, et le projet complète ensuite (LIV-12).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Metadonnees {
    /// Le titre.
    #[serde(rename = "title", default, skip_serializing_if = "Option::is_none")]
    pub titre: Option<String>,
    /// Le sous-titre.
    #[serde(rename = "subtitle", default, skip_serializing_if = "Option::is_none")]
    pub sous_titre: Option<String>,
    /// Les auteurs, dans l'ordre où ils sont cités.
    #[serde(rename = "authors", default, skip_serializing_if = "Vec::is_empty")]
    pub auteurs: Vec<String>,
    #[serde(
        rename = "contributors",
        default,
        skip_serializing_if = "Vec::is_empty"
    )]
    /// Les autres personnes : traducteur, illustrateur...
    pub contributeurs: Vec<Contributeur>,
    /// La langue du livre, comme `fr` ou `en`.
    #[serde(rename = "language", default, skip_serializing_if = "Option::is_none")]
    pub langue: Option<String>,
    /// L'éditeur.
    #[serde(rename = "publisher", default, skip_serializing_if = "Option::is_none")]
    pub editeur: Option<String>,
    /// La date de publication : `2026`, `2026-12` ou `2026-12-27`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub date: Option<String>,
    #[serde(
        rename = "identifier",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    /// L'identifiant du livre, le même à chaque fabrication.
    pub identifiant: Option<String>,
    /// L'ISBN.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub isbn: Option<String>,
    /// La série et le numéro du tome.
    #[serde(rename = "series", default, skip_serializing_if = "Option::is_none")]
    pub serie: Option<Serie>,
    /// Les sujets, pour classer le livre.
    #[serde(rename = "subjects", default, skip_serializing_if = "Vec::is_empty")]
    pub sujets: Vec<String>,
    /// Le résumé.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Les droits ou la licence.
    #[serde(rename = "rights", default, skip_serializing_if = "Option::is_none")]
    pub droits: Option<String>,
    /// L'ouvrage d'origine, par exemple l'édition papier.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    /// Les champs que cette version ne connaît pas.
    #[serde(flatten)]
    pub inconnus: Objet,
}

/// Une personne qui a participé au livre sans en être l'auteur.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Contributeur {
    /// Son nom.
    #[serde(rename = "name")]
    pub nom: String,
    /// Traducteur, illustrateur...
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub role: Option<String>,
    /// Les champs que cette version ne connaît pas.
    #[serde(flatten)]
    pub inconnus: Objet,
}

/// La série à laquelle le livre appartient.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Serie {
    /// Le nom de la série.
    #[serde(rename = "name")]
    pub nom: String,
    /// Le numéro du tome.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub volume: Option<u32>,
    /// Les champs que cette version ne connaît pas.
    #[serde(flatten)]
    pub inconnus: Objet,
}

/// Une préface, un chapitre, une annexe...
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Partie {
    /// Vide tant que le core ne l'a pas rempli (LIV-2).
    #[serde(default)]
    pub id: String,
    /// Ce qu'elle est, et son numéro.
    #[serde(rename = "kind")]
    pub genre: Genre,
    /// Son titre, qui peut contenir de l'italique ou un appel de note.
    ///
    /// C'est le titre de niveau 1. Ceux des niveaux suivants sont des [`Intertitre`].
    #[serde(rename = "title", default)]
    pub titre: Vec<Texte>,
    /// Son sous-titre.
    #[serde(rename = "subtitle", default, skip_serializing_if = "Vec::is_empty")]
    pub sous_titre: Vec<Texte>,
    /// Son contenu, dans l'ordre de lecture.
    #[serde(rename = "blocks", default)]
    pub blocs: Vec<Bloc>,
    /// Ses notes, chacune écrite une seule fois.
    #[serde(default)]
    pub notes: Vec<Note>,
    /// Le titre écrit au-dessus des notes, comme « Notes du chapitre 1 ».
    #[serde(rename = "notes_title", default, skip_serializing_if = "Vec::is_empty")]
    pub titre_notes: Vec<Texte>,
    /// Seulement pour une vraie division, comme « Première partie », qui contient des
    /// chapitres. Un intertitre est un bloc (LIV-13).
    #[serde(rename = "subparts", default)]
    pub sous_parties: Vec<Partie>,
    /// Ce que des modules ajoutent pour eux-mêmes, rangé sous leur nom (LIV-11).
    #[serde(default, skip_serializing_if = "Map::is_empty")]
    pub extensions: Objet,
    /// Les champs que cette version ne connaît pas.
    #[serde(flatten)]
    pub inconnus: Objet,
}

/// Ce qu'est une partie, et son numéro si elle en a un.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Genre {
    /// Préface, chapitre, annexe...
    #[serde(rename = "type")]
    pub sorte: SortePartie,
    /// Le numéro, comme 3 pour le chapitre 3.
    #[serde(rename = "number", default, skip_serializing_if = "Option::is_none")]
    pub numero: Option<u32>,
    /// Un nom libre, pour [`SortePartie::Autre`].
    #[serde(rename = "name", default, skip_serializing_if = "Option::is_none")]
    pub nom: Option<String>,
    /// Les champs que cette version ne connaît pas.
    #[serde(flatten)]
    pub inconnus: Objet,
}

/// Les sortes de parties, dans l'ordre habituel d'un livre.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum SortePartie {
    /// La page de garde, si l'utilisateur fournit la sienne.
    #[serde(rename = "title_page")]
    PageDeGarde,
    /// Les autres livres du même auteur.
    #[serde(rename = "also_by")]
    DuMemeAuteur,
    /// Les mentions légales : droits, éditeur, dépôt légal.
    #[serde(rename = "copyright")]
    MentionsLegales,
    /// Une dédicace.
    #[serde(rename = "dedication")]
    Dedicace,
    /// Une épigraphe, la citation placée en tête du livre.
    #[serde(rename = "epigraph")]
    Epigraphe,
    /// Une préface.
    #[serde(rename = "preface")]
    Preface,
    /// Un avant-propos.
    #[serde(rename = "foreword")]
    AvantPropos,
    /// Une introduction.
    #[serde(rename = "introduction")]
    Introduction,
    /// Un prologue.
    #[serde(rename = "prologue")]
    Prologue,
    /// Une division qui contient des chapitres.
    #[serde(rename = "part")]
    Division,
    /// Un chapitre.
    #[serde(rename = "chapter")]
    Chapitre,
    /// Un épilogue.
    #[serde(rename = "epilogue")]
    Epilogue,
    /// Une conclusion.
    #[serde(rename = "conclusion")]
    Conclusion,
    /// Une postface.
    #[serde(rename = "afterword")]
    Postface,
    /// Une annexe, ou un complément.
    #[serde(rename = "appendix")]
    Annexe,
    /// Une chronologie.
    #[serde(rename = "chronology")]
    Chronologie,
    /// Un glossaire.
    #[serde(rename = "glossary")]
    Glossaire,
    /// Une liste d'abréviations.
    #[serde(rename = "abbreviations")]
    Abreviations,
    /// Une bibliographie.
    #[serde(rename = "bibliography")]
    Bibliographie,
    /// Un index alphabétique. Le sommaire n'est pas une partie : `epub` le fabrique.
    #[serde(rename = "index")]
    Index,
    /// Des remerciements.
    #[serde(rename = "acknowledgments")]
    Remerciements,
    /// Une présentation de l'auteur.
    #[serde(rename = "about_author")]
    AProposDeLAuteur,
    /// Une autre partie, avec un nom libre.
    #[serde(rename = "other")]
    Autre,
    /// L'achevé d'imprimer, ou les détails de fabrication.
    #[serde(rename = "colophon")]
    AcheveDImprimer,
    /// La quatrième de couverture, en texte ou en image.
    #[serde(rename = "back_cover")]
    QuatriemeDeCouverture,
    /// Une sorte ajoutée par une version plus récente, gardée telle quelle (LIV-10).
    #[serde(untagged)]
    Inconnue(String),
}

/// Une note de l'auteur, appelée depuis le texte par [`Texte::AppelNote`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Note {
    /// Vide tant que le core ne l'a pas rempli (LIV-2).
    #[serde(default)]
    pub id: String,
    /// Ce qui était écrit : 1, *, a. Le numéro affiché est choisi plus tard (LIV-3).
    #[serde(rename = "mark")]
    pub marque: String,
    /// Son texte, en un ou plusieurs blocs.
    #[serde(rename = "blocks", default)]
    pub blocs: Vec<Bloc>,
    /// Ce que des modules ajoutent pour eux-mêmes, rangé sous leur nom (LIV-11).
    #[serde(default, skip_serializing_if = "Map::is_empty")]
    pub extensions: Objet,
    /// Les champs que cette version ne connaît pas.
    #[serde(flatten)]
    pub inconnus: Objet,
}

/// Un élément du contenu d'une partie ou d'une note.
///
/// Ses champs inconnus sont rangés avec son contenu.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Bloc {
    /// Vide tant que le core ne l'a pas rempli (LIV-2).
    #[serde(default)]
    pub id: String,
    /// D'où il vient, si on le sait.
    #[serde(rename = "origin", default, skip_serializing_if = "Option::is_none")]
    pub origine: Option<Origine>,
    /// Ce que des modules ajoutent pour eux-mêmes, rangé sous leur nom (LIV-11).
    #[serde(default, skip_serializing_if = "Map::is_empty")]
    pub extensions: Objet,
    /// Paragraphe, image, liste...
    #[serde(flatten)]
    pub contenu: Contenu,
}

/// L'endroit des sources d'où vient un bloc (LIV-5).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Origine {
    /// Le chemin du fichier, depuis le dossier des sources.
    #[serde(rename = "file", default, skip_serializing_if = "Option::is_none")]
    pub fichier: Option<String>,
    /// Le numéro de la ligne, à partir de 1.
    #[serde(rename = "line", default, skip_serializing_if = "Option::is_none")]
    pub ligne: Option<u32>,
    /// Le numéro de la page, pour un livre numérisé.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page: Option<u32>,
    /// Les champs que cette version ne connaît pas.
    #[serde(flatten)]
    pub inconnus: Objet,
}

/// Rend le texte seul : sans style, ni appel de note.
pub fn texte_seul(textes: &[Texte]) -> String {
    textes
        .iter()
        .map(|texte| match texte {
            Texte::Brut(t) => t.texte.clone(),
            Texte::Italique(g) | Texte::Gras(g) | Texte::Exposant(g) | Texte::Indice(g) => {
                texte_seul(&g.textes)
            }
            Texte::Lien(lien) => texte_seul(&lien.textes),
            Texte::Etranger(etranger) => texte_seul(&etranger.textes),
            Texte::RetourLigne(_) => " ".to_string(),
            Texte::AppelNote(_) | Texte::Inconnu(_) => String::new(),
        })
        .collect()
}

/// Les sortes de blocs.
///
/// Une nouvelle sorte s'ajoute à deux endroits : ici, et dans la lecture plus bas.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "type")]
pub enum Contenu {
    /// Un paragraphe.
    #[serde(rename = "paragraph")]
    Paragraphe(Paragraphe),
    /// Un titre à l'intérieur d'une partie.
    #[serde(rename = "heading")]
    Intertitre(Intertitre),
    /// Une liste, numérotée ou non.
    #[serde(rename = "list")]
    Liste(Liste),
    /// Une citation détachée du texte.
    #[serde(rename = "quote")]
    Citation(Citation),
    /// Un poème.
    #[serde(rename = "verse")]
    Poeme(Poeme),
    /// Un tableau.
    #[serde(rename = "table")]
    Tableau(Tableau),
    /// Une image.
    #[serde(rename = "image")]
    Image(Image),
    /// Une coupure entre deux scènes.
    #[serde(rename = "separator")]
    Separateur(Separateur),
    /// Une page fournie toute faite.
    #[serde(rename = "xhtml")]
    Xhtml(Xhtml),
    /// Une sorte ajoutée par une version plus récente, gardée telle quelle (LIV-10).
    #[serde(untagged)]
    Inconnu(Objet),
}

/// Un paragraphe.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Paragraphe {
    /// Son texte, en un ou plusieurs morceaux.
    #[serde(rename = "inlines")]
    pub textes: Vec<Texte>,
    /// Les champs que cette version ne connaît pas.
    #[serde(flatten)]
    pub inconnus: Objet,
}

/// Un titre à l'intérieur d'une partie (LIV-13).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Intertitre {
    /// 2 sous le titre de la partie, puis 3, 4... Le niveau 1 est ce titre lui-même : le
    /// lire ici est une erreur.
    #[serde(rename = "level", deserialize_with = "lire_niveau")]
    pub niveau: u8,
    /// Son texte, en un ou plusieurs morceaux.
    #[serde(rename = "inlines")]
    pub textes: Vec<Texte>,
    /// Les champs que cette version ne connaît pas.
    #[serde(flatten)]
    pub inconnus: Objet,
}

/// Une liste (LIV-17).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Liste {
    /// Vrai pour 1, 2, 3... Faux pour des tirets ou des points.
    #[serde(rename = "ordered", default)]
    pub numerotee: bool,
    /// Le premier numéro, s'il n'est pas 1.
    #[serde(rename = "start", default, skip_serializing_if = "Option::is_none")]
    pub debut: Option<u32>,
    /// Ses éléments.
    #[serde(rename = "items")]
    pub elements: Vec<Element>,
    /// Les champs que cette version ne connaît pas.
    #[serde(flatten)]
    pub inconnus: Objet,
}

/// Un élément de liste. Il contient des blocs, donc parfois une autre liste (LIV-17).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Element {
    /// Son contenu.
    #[serde(rename = "blocks")]
    pub blocs: Vec<Bloc>,
    /// Les champs que cette version ne connaît pas.
    #[serde(flatten)]
    pub inconnus: Objet,
}

/// Une citation détachée du texte.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Citation {
    /// Son contenu.
    #[serde(rename = "blocks")]
    pub blocs: Vec<Bloc>,
    /// Les champs que cette version ne connaît pas.
    #[serde(flatten)]
    pub inconnus: Objet,
}

/// Un poème (LIV-18).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Poeme {
    /// Ses strophes.
    #[serde(rename = "stanzas")]
    pub strophes: Vec<Strophe>,
    /// Les champs que cette version ne connaît pas.
    #[serde(flatten)]
    pub inconnus: Objet,
}

/// Une strophe.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Strophe {
    /// Ses vers.
    #[serde(rename = "lines")]
    pub vers: Vec<Vers>,
    /// Les champs que cette version ne connaît pas.
    #[serde(flatten)]
    pub inconnus: Objet,
}

/// Un vers. Il n'est jamais recollé au suivant.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Vers {
    /// Son texte, en un ou plusieurs morceaux.
    #[serde(rename = "inlines")]
    pub textes: Vec<Texte>,
    /// Les champs que cette version ne connaît pas.
    #[serde(flatten)]
    pub inconnus: Objet,
}

/// Un tableau (LIV-19).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Tableau {
    /// Sa légende.
    #[serde(rename = "caption", default, skip_serializing_if = "Vec::is_empty")]
    pub legende: Vec<Texte>,
    /// Ses rangées, de haut en bas.
    #[serde(rename = "rows")]
    pub rangees: Vec<Rangee>,
    /// Les champs que cette version ne connaît pas.
    #[serde(flatten)]
    pub inconnus: Objet,
}

/// Une rangée de tableau.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Rangee {
    /// Ses cellules, de gauche à droite.
    #[serde(rename = "cells")]
    pub cellules: Vec<Cellule>,
    /// Les champs que cette version ne connaît pas.
    #[serde(flatten)]
    pub inconnus: Objet,
}

/// Une cellule de tableau.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Cellule {
    /// Son texte, en un ou plusieurs morceaux.
    #[serde(rename = "inlines")]
    pub textes: Vec<Texte>,
    /// Vrai si elle nomme une colonne ou une rangée.
    #[serde(rename = "header", default)]
    pub entete: bool,
    /// Le nombre de colonnes couvertes, si ce n'est pas une seule.
    #[serde(rename = "colspan", default, skip_serializing_if = "Option::is_none")]
    pub colonnes: Option<u32>,
    /// Le nombre de rangées couvertes, si ce n'est pas une seule.
    #[serde(rename = "rowspan", default, skip_serializing_if = "Option::is_none")]
    pub rangees: Option<u32>,
    /// Les champs que cette version ne connaît pas.
    #[serde(flatten)]
    pub inconnus: Objet,
}

/// Une image.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Image {
    /// Son nom dans `media/`.
    #[serde(rename = "file")]
    pub fichier: String,
    /// Ce qu'on voit, pour ceux qui ne voient pas l'image. `None` : on ne sait pas.
    /// Vide : l'image est décorative (LIV-14).
    #[serde(rename = "alt", default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Le texte visible sous l'image.
    #[serde(rename = "caption", default, skip_serializing_if = "Vec::is_empty")]
    pub legende: Vec<Texte>,
    /// Les champs que cette version ne connaît pas.
    #[serde(flatten)]
    pub inconnus: Objet,
}

/// Une coupure entre deux scènes. Son apparence est choisie plus tard (LIV-16).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Separateur {
    /// Les champs que cette version ne connaît pas.
    #[serde(flatten)]
    pub inconnus: Objet,
}

/// Une page fournie toute faite, gardée telle quelle.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Xhtml {
    /// Le XHTML de la page.
    pub source: String,
    /// Les champs que cette version ne connaît pas.
    #[serde(flatten)]
    pub inconnus: Objet,
}

/// Un morceau de phrase.
///
/// Une nouvelle sorte s'ajoute à deux endroits : ici, et dans la lecture plus bas.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "type")]
pub enum Texte {
    /// Du texte sans mise en valeur.
    #[serde(rename = "plain")]
    Brut(Brut),
    /// De l'italique.
    #[serde(rename = "italic")]
    Italique(Groupe),
    /// Du gras.
    #[serde(rename = "bold")]
    Gras(Groupe),
    /// Comme dans XXᵉ.
    #[serde(rename = "superscript")]
    Exposant(Groupe),
    /// Comme dans H₂O.
    #[serde(rename = "subscript")]
    Indice(Groupe),
    /// Un lien.
    #[serde(rename = "link")]
    Lien(Lien),
    /// Un retour à la ligne sans changer de paragraphe, dans une adresse par exemple.
    #[serde(rename = "line_break")]
    RetourLigne(RetourLigne),
    /// Un passage dans une autre langue que le livre.
    #[serde(rename = "foreign")]
    Etranger(Etranger),
    /// Un appel de note.
    #[serde(rename = "note_ref")]
    AppelNote(AppelNote),
    /// Une sorte ajoutée par une version plus récente, gardée telle quelle (LIV-10).
    #[serde(untagged)]
    Inconnu(Objet),
}

/// Du texte sans mise en valeur.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Brut {
    /// Le texte, avec ses espaces.
    #[serde(rename = "text")]
    pub texte: String,
    /// Les champs que cette version ne connaît pas.
    #[serde(flatten)]
    pub inconnus: Objet,
}

/// Des morceaux qui partagent une mise en valeur. L'italique peut ainsi contenir du gras.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Groupe {
    /// Les morceaux concernés.
    #[serde(rename = "inlines")]
    pub textes: Vec<Texte>,
    /// Les champs que cette version ne connaît pas.
    #[serde(flatten)]
    pub inconnus: Objet,
}

/// Un lien.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Lien {
    /// Le texte sur lequel on clique.
    #[serde(rename = "inlines")]
    pub textes: Vec<Texte>,
    /// L'endroit où il mène.
    #[serde(flatten)]
    pub cible: Cible,
    /// Les champs que cette version ne connaît pas.
    #[serde(flatten)]
    pub inconnus: Objet,
}

/// Un retour à la ligne sans changer de paragraphe (LIV-22).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct RetourLigne {
    /// Les champs que cette version ne connaît pas.
    #[serde(flatten)]
    pub inconnus: Objet,
}

/// Un passage dans une autre langue, pour que la lecture vocale le prononce bien (LIV-23).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Etranger {
    /// Sa langue, comme `en` ou `la`.
    #[serde(rename = "language")]
    pub langue: String,
    /// Son texte, en un ou plusieurs morceaux.
    #[serde(rename = "inlines")]
    pub textes: Vec<Texte>,
    /// Les champs que cette version ne connaît pas.
    #[serde(flatten)]
    pub inconnus: Objet,
}

/// L'endroit où mène un lien (LIV-20).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Cible {
    /// Une adresse, comme `https://example.org`.
    #[serde(rename = "url")]
    Adresse(String),
    /// Un endroit du livre, désigné par son identifiant.
    #[serde(rename = "ref")]
    Endroit(String),
}

/// Un appel de note.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct AppelNote {
    /// L'identifiant de la note appelée.
    pub note: String,
    /// Les champs que cette version ne connaît pas.
    #[serde(flatten)]
    pub inconnus: Objet,
}

impl Livre {
    /// Crée un livre au format actuel, sans métadonnées.
    pub fn new(parties: Vec<Partie>) -> Self {
        Self {
            format: FORMAT,
            metadonnees: Metadonnees::default(),
            couverture: None,
            parties,
            extensions: Map::new(),
            inconnus: Map::new(),
        }
    }

    /// Lit un livre écrit en JSON.
    ///
    /// Échoue si le JSON est mal formé, s'il lui manque un champ obligatoire, ou si son
    /// format n'est pas celui de cette version. Une sorte inconnue n'est pas une erreur.
    pub fn depuis_json(json: &str) -> Result<Self, ErreurLecture> {
        versions::lire(json, FORMAT)
    }

    /// Écrit ce livre en JSON, indenté pour rester lisible.
    ///
    /// L'échec vient de `serde_json`. Il n'est pas attendu avec ces structures.
    pub fn vers_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(self)
    }
}

impl Partie {
    /// Crée une partie vide, sans titre ni numéro.
    pub fn new(sorte: SortePartie) -> Self {
        Self {
            id: String::new(),
            genre: Genre {
                sorte,
                numero: None,
                nom: None,
                inconnus: Map::new(),
            },
            titre: Vec::new(),
            sous_titre: Vec::new(),
            blocs: Vec::new(),
            notes: Vec::new(),
            titre_notes: Vec::new(),
            sous_parties: Vec::new(),
            extensions: Map::new(),
            inconnus: Map::new(),
        }
    }
}

impl Bloc {
    /// Crée un bloc sans identifiant ni origine.
    pub fn new(contenu: Contenu) -> Self {
        Self {
            id: String::new(),
            origine: None,
            extensions: Map::new(),
            contenu,
        }
    }
}

impl Contenu {
    /// Rend les suites de blocs contenues dans celui-ci : ceux d'une citation, ou de chaque
    /// élément d'une liste. Une sorte inconnue n'en rend pas, même si elle en contient.
    pub fn suites_de_blocs(&mut self) -> Vec<&mut Vec<Bloc>> {
        // Chaque sorte est citée : en ajouter une oblige à décider ici.
        match self {
            Self::Citation(citation) => vec![&mut citation.blocs],
            Self::Liste(liste) => liste.elements.iter_mut().map(|e| &mut e.blocs).collect(),
            Self::Paragraphe(_)
            | Self::Intertitre(_)
            | Self::Poeme(_)
            | Self::Tableau(_)
            | Self::Image(_)
            | Self::Separateur(_)
            | Self::Xhtml(_)
            | Self::Inconnu(_) => Vec::new(),
        }
    }
}

impl Texte {
    /// Crée un morceau de texte simple.
    pub fn brut(texte: &str) -> Self {
        Self::Brut(Brut {
            texte: texte.to_string(),
            inconnus: Map::new(),
        })
    }
}

// La lecture des sortes est écrite à la main. `serde` sait la produire, mais un paragraphe
// mal formé deviendrait alors une sorte « inconnue », sans aucune erreur.

impl<'de> Deserialize<'de> for Contenu {
    fn deserialize<D: Deserializer<'de>>(source: D) -> Result<Self, D::Error> {
        let (sorte, champs) = separer_sorte(source)?;
        match sorte.as_str() {
            "paragraph" => remplir(champs).map(Self::Paragraphe),
            "heading" => remplir(champs).map(Self::Intertitre),
            "list" => remplir(champs).map(Self::Liste),
            "quote" => remplir(champs).map(Self::Citation),
            "verse" => remplir(champs).map(Self::Poeme),
            "table" => remplir(champs).map(Self::Tableau),
            "image" => remplir(champs).map(Self::Image),
            "separator" => remplir(champs).map(Self::Separateur),
            "xhtml" => remplir(champs).map(Self::Xhtml),
            _ => Ok(Self::Inconnu(remettre_sorte(sorte, champs))),
        }
    }
}

impl<'de> Deserialize<'de> for Texte {
    fn deserialize<D: Deserializer<'de>>(source: D) -> Result<Self, D::Error> {
        let (sorte, champs) = separer_sorte(source)?;
        match sorte.as_str() {
            "plain" => remplir(champs).map(Self::Brut),
            "italic" => remplir(champs).map(Self::Italique),
            "bold" => remplir(champs).map(Self::Gras),
            "superscript" => remplir(champs).map(Self::Exposant),
            "subscript" => remplir(champs).map(Self::Indice),
            "link" => remplir(champs).map(Self::Lien),
            "line_break" => remplir(champs).map(Self::RetourLigne),
            "foreign" => remplir(champs).map(Self::Etranger),
            "note_ref" => remplir(champs).map(Self::AppelNote),
            _ => Ok(Self::Inconnu(remettre_sorte(sorte, champs))),
        }
    }
}

/// Lit le niveau d'un intertitre, qui commence à 2.
fn lire_niveau<'de, D: Deserializer<'de>>(source: D) -> Result<u8, D::Error> {
    match u8::deserialize(source)? {
        niveau @ (0 | 1) => Err(D::Error::custom(format!(
            "`level` vaut {niveau}, un intertitre commence à 2"
        ))),
        niveau => Ok(niveau),
    }
}

/// Lit un objet JSON et met son champ `type` à part.
fn separer_sorte<'de, D: Deserializer<'de>>(source: D) -> Result<(String, Objet), D::Error> {
    let mut champs = Objet::deserialize(source)?;
    match champs.remove("type") {
        Some(Value::String(sorte)) => Ok((sorte, champs)),
        Some(_) => Err(D::Error::custom("`type` doit être un texte")),
        None => Err(D::Error::missing_field("type")),
    }
}

/// Remet le champ `type` à sa place, pour qu'une sorte inconnue soit réécrite entière.
fn remettre_sorte(sorte: String, mut champs: Objet) -> Objet {
    champs.insert("type".to_string(), Value::String(sorte));
    champs
}

/// Remplit une structure avec les champs d'un objet JSON.
fn remplir<T: DeserializeOwned, E: serde::de::Error>(champs: Objet) -> Result<T, E> {
    serde_json::from_value(Value::Object(champs)).map_err(E::custom)
}
