//! Les images qui accompagnent les textes.

use std::collections::HashMap;

use librifix_motifs::noms::composer;

use crate::dossiers::{dernier, dossier};

/// Les images connues, retrouvées par leur chemin ou par leur nom.
#[derive(Debug, Default)]
pub struct Images {
    /// Le chemin réel de chaque image.
    chemins: HashMap<String, String>,
    /// Le chemin réel, par dossier et par nom. Un dossier contient aussi les images de ses
    /// sous-dossiers. `None` si plusieurs portent ce nom.
    noms: HashMap<(String, String), Option<String>>,
}

impl Images {
    /// Prépare la recherche parmi ces chemins (IMG-3).
    pub fn new<'a>(chemins: impl Iterator<Item = &'a str>) -> Self {
        let mut images = Self::default();
        for chemin in chemins {
            let compose = composer(chemin);
            for dossier in remonter(&compose) {
                let cle = (dossier.to_string(), dernier(&compose).to_string());
                images
                    .noms
                    .entry(cle)
                    .and_modify(|connu| *connu = None)
                    .or_insert_with(|| Some(chemin.to_string()));
            }
            images.chemins.insert(compose, chemin.to_string());
        }
        images
    }

    /// Rend le chemin d'une image citée dans un fichier. L'image la plus proche l'emporte :
    /// deux parties peuvent avoir chacune leur « carte.png ».
    pub fn trouver(&self, cite: &str, fichier: &str) -> Option<&str> {
        let (cite, fichier) = (composer(cite), composer(fichier));
        for dossier in remonter(&fichier) {
            let exact = if dossier.is_empty() {
                self.chemins.get(&cite)
            } else {
                self.chemins.get(&format!("{dossier}/{cite}"))
            };
            if exact.is_some() {
                return exact.map(String::as_str);
            }
            // Un nom répété ici l'est aussi plus haut : seul un chemin exact le retrouvera.
            if let Some(Some(chemin)) = self.noms.get(&(dossier.to_string(), cite.clone())) {
                return Some(chemin);
            }
        }
        None
    }

    /// Dit si un texte a la forme d'un nom d'image.
    pub fn est_un_nom(texte: &str) -> bool {
        let extension = texte.rsplit_once('.').map(|(_, e)| e.to_lowercase());
        extension.is_some_and(|e| ["jpg", "jpeg", "png", "gif"].contains(&e.as_str()))
    }
}

/// Rend le dossier d'un fichier, puis ceux qui le contiennent, jusqu'à la racine : `""`.
fn remonter(chemin: &str) -> impl Iterator<Item = &str> {
    let premier = dossier(chemin).unwrap_or_default();
    std::iter::successors(Some(premier), |ici| {
        (!ici.is_empty()).then(|| dossier(ici).unwrap_or_default())
    })
}
