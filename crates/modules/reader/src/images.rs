//! Les images qui accompagnent les textes.

use std::collections::HashMap;

use librifix_motifs::noms::composer;

/// Les images connues, retrouvées par leur chemin ou par leur nom.
#[derive(Debug, Default)]
pub struct Images {
    /// Le chemin réel, par chemin et par nom. `None` si plusieurs images ont ce nom.
    chemins: HashMap<String, Option<String>>,
}

impl Images {
    /// Prépare la recherche parmi ces chemins (IMG-3).
    pub fn new<'a>(chemins: impl Iterator<Item = &'a str> + Clone) -> Self {
        let mut images = Self::default();
        for chemin in chemins.clone() {
            let nom = chemin.rsplit('/').next().unwrap_or(chemin);
            images
                .chemins
                .entry(composer(nom))
                .and_modify(|connu| *connu = None)
                .or_insert_with(|| Some(chemin.to_string()));
        }
        // Un chemin exact l'emporte toujours sur un nom répété ailleurs.
        for chemin in chemins {
            let exact = Some(chemin.to_string());
            images.chemins.insert(composer(chemin), exact);
        }
        images
    }

    /// Rend le chemin d'une image citée dans un texte.
    pub fn trouver(&self, cite: &str) -> Option<&str> {
        self.chemins.get(&composer(cite))?.as_deref()
    }

    /// Dit si un texte a la forme d'un nom d'image.
    pub fn est_un_nom(texte: &str) -> bool {
        let extension = texte.rsplit_once('.').map(|(_, e)| e.to_lowercase());
        extension.is_some_and(|e| ["jpg", "jpeg", "png", "gif"].contains(&e.as_str()))
    }
}
