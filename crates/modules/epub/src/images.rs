//! Les images : leur contenu, leur type et leur nom dans l'epub (EPB-11, EPB-28).
//!
//! Elles sont copiées telles quelles. Les réduire et les convertir est un autre travail.

use std::collections::{BTreeMap, HashSet};
use std::fs;
use std::path::Path;

use librifix_contrat::livre::{Contenu, Livre, Partie};
use librifix_contrat::matiere::ErreurMatiere;
use librifix_contrat::signalement::{Signalement, Sujet};
use librifix_outils::chemins::sans_extension;
use unicode_normalization::UnicodeNormalization;

/// Le sous-dossier des images d'un livre.
const MEDIA: &str = "media";

/// Une image prête à entrer dans l'epub.
#[derive(Debug, Clone, PartialEq)]
pub struct Image {
    /// Son nom dans l'epub, sans dossier.
    pub nom: String,
    /// Son type, comme `image/jpeg`.
    pub sorte: &'static str,
    pub contenu: Vec<u8>,
}

/// Les images du livre, par leur nom dans `media/`.
#[derive(Debug, Default)]
pub struct Images(BTreeMap<String, Image>);

impl Images {
    /// Lit les images citées dans un livre. Une image illisible est laissée de côté et
    /// signalée : elle rendrait l'epub non conforme.
    ///
    /// Échoue si un fichier annoncé par le livre n'existe pas.
    pub fn lire(
        livre: &Livre,
        dossier: &Path,
        signalements: &mut Vec<Signalement>,
    ) -> Result<Self, ErreurMatiere> {
        let mut images = BTreeMap::new();
        let mut pris = HashSet::new();
        for cite in citees(livre) {
            if images.contains_key(cite) {
                continue;
            }
            let chemin = dossier.join(MEDIA).join(cite);
            let contenu =
                fs::read(&chemin).map_err(|cause| ErreurMatiere::fichier(&chemin, cause))?;
            let Some((extension, sorte)) = reconnaitre(&contenu) else {
                let signalement = Signalement::a_verifier("unreadable-image")
                    .sur_le_sujet(Sujet::Manque, &["continue-without"]);
                signalements.push(signalement.dans_fichier(cite));
                continue;
            };
            let nom = choisir_nom(cite, extension, &mut pris);
            tracing::debug!(image = cite, nom, sorte, "image prévue");
            let image = Image {
                nom,
                sorte,
                contenu,
            };
            images.insert(cite.to_string(), image);
        }
        Ok(Self(images))
    }

    pub fn trouver(&self, cite: &str) -> Option<&Image> {
        self.0.get(cite)
    }

    pub fn toutes(&self) -> impl Iterator<Item = &Image> {
        self.0.values()
    }

    pub fn nombre(&self) -> usize {
        self.0.len()
    }
}

/// Rend les images citées, dans l'ordre du livre, celle de couverture d'abord.
fn citees(livre: &Livre) -> Vec<&str> {
    fn relever<'a>(partie: &'a Partie, citees: &mut Vec<&'a str>) {
        let des_notes = partie.notes.iter().flat_map(|note| &note.blocs);
        for bloc in partie.blocs.iter().chain(des_notes) {
            if let Contenu::Image(image) = &bloc.contenu {
                citees.push(&image.fichier);
            }
        }
        for sous_partie in &partie.sous_parties {
            relever(sous_partie, citees);
        }
    }
    let mut citees: Vec<&str> = livre.couverture.as_deref().into_iter().collect();
    for partie in &livre.parties {
        relever(partie, &mut citees);
    }
    citees
}

/// Reconnaît une image à ses premiers octets : un `.jpg` qui contient un PNG rendrait l'epub non
/// conforme. Rend l'extension juste et le type.
fn reconnaitre(contenu: &[u8]) -> Option<(&'static str, &'static str)> {
    let connus: [(&[u8], _, _); 4] = [
        (b"\xff\xd8\xff", "jpg", "image/jpeg"),
        (b"\x89PNG\r\n\x1a\n", "png", "image/png"),
        (b"GIF87a", "gif", "image/gif"),
        (b"GIF89a", "gif", "image/gif"),
    ];
    let trouve = connus
        .iter()
        .find(|(debut, _, _)| contenu.starts_with(debut));
    trouve.map(|(_, extension, sorte)| (*extension, *sorte))
}

/// Choisit un nom que toutes les liseuses acceptent, et que personne n'a déjà. Deux noms qui ne
/// diffèrent que par les majuscules sont le même fichier sur certains systèmes.
fn choisir_nom(cite: &str, extension: &str, pris: &mut HashSet<String>) -> String {
    let permis = |c: char| match c {
        c if c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.') => Some(c),
        // L'accent séparé de sa lettre.
        '\u{300}'..='\u{36f}' => None,
        _ => Some('_'),
    };
    let base: String = sans_extension(cite).nfd().filter_map(permis).collect();
    let base = if base.trim_matches(['_', '.']).is_empty() {
        "image"
    } else {
        base.trim_start_matches('.')
    };
    let mut nom = format!("{base}.{extension}");
    let mut numero = 2;
    while !pris.insert(nom.to_lowercase()) {
        nom = format!("{base}_{numero}.{extension}");
        numero += 1;
    }
    nom
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn epb_11_les_noms_sont_simples_et_uniques() {
        let mut pris = HashSet::new();
        let mut nommer = |cite: &str| choisir_nom(cite, "jpg", &mut pris);
        assert_eq!(nommer("photos/Café (1).jpeg"), "Cafe__1_.jpg");
        assert_eq!(nommer("carte.jpg"), "carte.jpg");
        assert_eq!(nommer("autre/CARTE.png"), "CARTE_2.jpg");
        assert_eq!(nommer("карта.jpg"), "image.jpg");
        assert_eq!(nommer("карта2.jpg"), "_____2.jpg");
        assert_eq!(nommer("地図.jpg"), "image_2.jpg");
    }

    #[test]
    fn epb_28_le_type_vient_du_contenu() {
        let extension = |contenu: &[u8]| reconnaitre(contenu).map(|(e, _)| e);
        assert_eq!(extension(b"\xff\xd8\xff\xe0"), Some("jpg"));
        assert_eq!(extension(b"GIF89a.."), Some("gif"));
        assert_eq!(extension(b"image de test"), None);
    }
}
