//! Compter ce que contient une partie, pour les deux façons d'afficher.

use librifix_contrat::livre::{Contenu, Partie};

/// Ce que contient une partie, sans ses sous-parties.
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct Bilan {
    pub paragraphes: usize,
    pub intertitres: usize,
    pub images: usize,
    pub notes: usize,
}

impl Bilan {
    /// Compte le contenu d'une partie.
    pub fn new(partie: &Partie) -> Self {
        let mut bilan = Self {
            notes: partie.notes.len(),
            ..Self::default()
        };
        for bloc in &partie.blocs {
            match bloc.contenu {
                Contenu::Paragraphe(_) => bilan.paragraphes += 1,
                Contenu::Intertitre(_) => bilan.intertitres += 1,
                Contenu::Image(_) => bilan.images += 1,
                _ => {}
            }
        }
        bilan
    }

    /// Ajoute un autre bilan à celui-ci.
    pub fn ajouter(&mut self, autre: Self) {
        self.paragraphes += autre.paragraphes;
        self.intertitres += autre.intertitres;
        self.images += autre.images;
        self.notes += autre.notes;
    }
}
