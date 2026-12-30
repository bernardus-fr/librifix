//! Les identifiants des parties, des notes et des blocs d'un livre (LIV-2).
//!
//! Celui d'un bloc est calculé à partir de son contenu : il reste le même quand on ajoute
//! ou déplace d'autres paragraphes (LIV-7). Ces identifiants servent au travail, ils ne
//! sortent jamais dans l'epub (EPB-9).

use std::collections::{HashMap, HashSet};
use std::error::Error;
use std::fmt;

use serde_json::Value;
use sha2::{Digest, Sha256};

use crate::livre::{Bloc, Contenu, Genre, Livre, Partie};

/// Ce qui empêche de donner ses identifiants à un livre.
#[derive(Debug)]
pub enum ErreurIdentifiants {
    /// Deux éléments portent déjà cet identifiant.
    EnDouble(String),
    /// Un contenu n'a pas pu être converti en JSON. Ce n'est pas attendu.
    Json(serde_json::Error),
}

// Ces phrases vont dans les logs. Celles de l'utilisateur viendront de `lang/`.
impl fmt::Display for ErreurIdentifiants {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EnDouble(id) => write!(f, "identifiant en double : {id}"),
            Self::Json(cause) => write!(f, "contenu impossible à convertir : {cause}"),
        }
    }
}

impl Error for ErreurIdentifiants {}

/// Remplit les identifiants vides d'un livre, sans changer ceux qui existent.
///
/// Échoue si deux éléments ont déjà le même identifiant. Le livre n'est alors pas modifié.
///
/// ```
/// use librifix_contrat::identifiants;
/// use librifix_contrat::livre::{Livre, Partie, SortePartie};
///
/// let mut chapitre = Partie::new(SortePartie::Chapitre);
/// chapitre.genre.numero = Some(1);
/// let mut livre = Livre::new(vec![chapitre]);
///
/// identifiants::completer(&mut livre)?;
/// assert_eq!(livre.parties[0].id, "chapter-1");
/// # Ok::<(), identifiants::ErreurIdentifiants>(())
/// ```
pub fn completer(livre: &mut Livre) -> Result<(), ErreurIdentifiants> {
    // Tous les identifiants existants sont relevés d'abord : un nouveau ne doit pas prendre
    // la place d'un ancien, même s'il se trouve plus loin dans le livre.
    let mut registre = Registre::default();
    for partie in &mut livre.parties {
        registre.relever_partie(partie)?;
    }
    // Les notes passent avant les blocs, dont l'empreinte dépend de la marque des notes.
    let mut marques = HashMap::new();
    for partie in &mut livre.parties {
        nommer_partie(partie, None, &mut registre, &mut marques)?;
    }
    for partie in &mut livre.parties {
        nommer_blocs_de_partie(partie, &mut registre, &marques)?;
    }
    Ok(())
}

/// Les identifiants déjà pris.
#[derive(Default)]
struct Registre {
    pris: HashSet<String>,
    /// Le prochain numéro à essayer pour un texte répété. Sans lui, un livre avec des
    /// milliers de séparations referait la recherche depuis 2 à chaque fois.
    prochains: HashMap<String, u32>,
}

impl Registre {
    fn relever_partie(&mut self, partie: &mut Partie) -> Result<(), ErreurIdentifiants> {
        self.relever(&partie.id)?;
        self.relever_blocs(&mut partie.blocs)?;
        for note in &mut partie.notes {
            self.relever(&note.id)?;
            self.relever_blocs(&mut note.blocs)?;
        }
        for sous_partie in &mut partie.sous_parties {
            self.relever_partie(sous_partie)?;
        }
        Ok(())
    }

    fn relever_blocs(&mut self, blocs: &mut [Bloc]) -> Result<(), ErreurIdentifiants> {
        for bloc in blocs {
            self.relever(&bloc.id)?;
            for suite in bloc.contenu.suites_de_blocs() {
                self.relever_blocs(suite)?;
            }
        }
        Ok(())
    }

    /// Note un identifiant existant. Un identifiant vide n'en est pas un.
    fn relever(&mut self, id: &str) -> Result<(), ErreurIdentifiants> {
        // `insert` rend faux si la valeur était déjà là.
        if id.is_empty() || self.pris.insert(id.to_string()) {
            Ok(())
        } else {
            Err(ErreurIdentifiants::EnDouble(id.to_string()))
        }
    }

    /// Réserve `base`, ou `base#2`, `base#3`... si elle est déjà prise.
    fn reserver(&mut self, base: String) -> String {
        if self.pris.insert(base.clone()) {
            return base;
        }
        let prochain = self.prochains.entry(base.clone()).or_insert(2);
        loop {
            let id = format!("{base}#{prochain}");
            *prochain += 1;
            if self.pris.insert(id.clone()) {
                return id;
            }
        }
    }
}

/// Nomme une partie, ses notes et ses sous-parties, et retient la marque de chaque note.
fn nommer_partie(
    partie: &mut Partie,
    parent: Option<&str>,
    registre: &mut Registre,
    marques: &mut HashMap<String, String>,
) -> Result<(), ErreurIdentifiants> {
    if partie.id.is_empty() {
        let nom = nom_de_partie(&partie.genre)?;
        let base = match parent {
            Some(parent) => format!("{parent}/{nom}"),
            None => nom,
        };
        partie.id = registre.reserver(base);
    }
    for note in &mut partie.notes {
        if note.id.is_empty() {
            note.id = registre.reserver(format!("{}/note-{}", partie.id, note.marque));
        }
        marques.insert(note.id.clone(), note.marque.clone());
    }
    for sous_partie in &mut partie.sous_parties {
        nommer_partie(sous_partie, Some(&partie.id), registre, marques)?;
    }
    Ok(())
}

/// Rend `chapter-1`, `other-chronologie`, ou `preface` sans numéro ni nom.
fn nom_de_partie(genre: &Genre) -> Result<String, ErreurIdentifiants> {
    // Le nom anglais n'est écrit qu'à un endroit, dans `livre.rs` : on le reprend du JSON.
    let sorte = serde_json::to_value(&genre.sorte).map_err(ErreurIdentifiants::Json)?;
    let sorte = sorte.as_str().unwrap_or_default();
    Ok(match (genre.numero, &genre.nom) {
        (Some(numero), _) => format!("{sorte}-{numero}"),
        (None, Some(nom)) => {
            let mots: Vec<&str> = nom.split_whitespace().collect();
            format!("{sorte}-{}", mots.join("-").to_lowercase())
        }
        (None, None) => sorte.to_string(),
    })
}

fn nommer_blocs_de_partie(
    partie: &mut Partie,
    registre: &mut Registre,
    marques: &HashMap<String, String>,
) -> Result<(), ErreurIdentifiants> {
    nommer_blocs(&mut partie.blocs, registre, marques)?;
    for note in &mut partie.notes {
        nommer_blocs(&mut note.blocs, registre, marques)?;
    }
    for sous_partie in &mut partie.sous_parties {
        nommer_blocs_de_partie(sous_partie, registre, marques)?;
    }
    Ok(())
}

fn nommer_blocs(
    blocs: &mut [Bloc],
    registre: &mut Registre,
    marques: &HashMap<String, String>,
) -> Result<(), ErreurIdentifiants> {
    for bloc in blocs {
        if bloc.id.is_empty() {
            bloc.id = registre.reserver(empreinte(&bloc.contenu, marques)?);
        }
        for suite in bloc.contenu.suites_de_blocs() {
            nommer_blocs(suite, registre, marques)?;
        }
    }
    Ok(())
}

/// Calcule l'identifiant d'un bloc à partir de son contenu, comme `b-7f3a91c2d4`.
///
/// Changer ce calcul change tous les identifiants des livres existants.
fn empreinte(
    contenu: &Contenu,
    marques: &HashMap<String, String>,
) -> Result<String, ErreurIdentifiants> {
    let valeur = serde_json::to_value(contenu).map_err(ErreurIdentifiants::Json)?;
    let mut description = String::new();
    decrire(&valeur, marques, &mut description);

    // Dix caractères suffisent : si deux textes différents tombaient sur les mêmes, le
    // second recevrait un numéro, comme un texte répété.
    let debut: String = Sha256::digest(description)
        .iter()
        .take(5)
        .map(|octet| format!("{octet:02x}"))
        .collect();
    Ok(format!("b-{debut}"))
}

/// Résume un texte en seize caractères, toujours les mêmes pour le même texte.
///
/// ```
/// use librifix_contrat::identifiants::resumer;
///
/// assert_eq!(resumer("Enfance"), resumer("Enfance"));
/// assert_ne!(resumer("Enfance"), resumer("École"));
/// ```
pub fn resumer(texte: &str) -> String {
    let octets = Sha256::digest(texte);
    let octets = octets.iter().take(8);
    octets.map(|octet| format!("{octet:02x}")).collect()
}

/// Écrit dans `sortie` ce qui compte pour reconnaître un contenu, toujours dans le même ordre.
fn decrire(valeur: &Value, marques: &HashMap<String, String>, sortie: &mut String) {
    match valeur {
        Value::Object(champs) => {
            let sorte = champs.get("type").and_then(Value::as_str);
            let mut cles: Vec<&String> = champs.keys().collect();
            cles.sort();

            sortie.push('{');
            for cle in cles {
                let compte = match cle.as_str() {
                    // Ils disent d'où vient un bloc contenu dans celui-ci, pas ce qu'il dit.
                    "id" | "origin" | "extensions" => false,
                    // La description d'une image vient des réglages, pas du texte (IMG-4).
                    "alt" => sorte != Some("image"),
                    _ => true,
                };
                if !compte {
                    continue;
                }
                sortie.push_str(cle);
                sortie.push(':');
                match &champs[cle] {
                    // L'identifiant d'une note contient le numéro du chapitre. Sa marque,
                    // non : le bloc garde le sien si le chapitre change de numéro.
                    Value::String(note) if cle == "note" && sorte == Some("note_ref") => {
                        let marque = marques.get(note).unwrap_or(note);
                        sortie.push_str(&Value::from(marque.as_str()).to_string());
                    }
                    autre => decrire(autre, marques, sortie),
                }
                sortie.push(',');
            }
            sortie.push('}');
        }
        Value::Array(valeurs) => {
            sortie.push('[');
            for valeur in valeurs {
                decrire(valeur, marques, sortie);
                sortie.push(',');
            }
            sortie.push(']');
        }
        // Écrits en JSON, un texte et un nombre ne peuvent pas être confondus.
        simple => sortie.push_str(&simple.to_string()),
    }
}
