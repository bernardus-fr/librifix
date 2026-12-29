//! Les lignes d'un fichier, débarrassées de ce qui ne se voit pas.

use librifix_contrat::texte_brut::Fichier;

/// Une ligne et sa place dans les sources.
#[derive(Debug, Clone, PartialEq)]
pub struct Ligne {
    pub numero: u32,
    pub page: Option<u32>,
    /// Le texte, sans espaces au début ni à la fin.
    pub texte: String,
}

impl Ligne {
    /// Rend une ligne à la même place, avec un autre texte.
    pub fn avec_texte(&self, texte: &str) -> Self {
        Self {
            texte: texte.to_string(),
            ..self.clone()
        }
    }

    pub fn est_vide(&self) -> bool {
        self.texte.is_empty()
    }
}

/// Lit les lignes d'un fichier, et compte les caractères de contrôle retirés : un epub ne
/// peut pas les contenir.
pub fn lire(fichier: &Fichier) -> (Vec<Ligne>, usize) {
    let interdit = |c: char| c.is_control() && c != '\t' || matches!(c, '\u{fffe}' | '\u{ffff}');
    let mut retires = 0;
    let lignes = fichier
        .lignes
        .iter()
        .map(|ligne| {
            let mut texte = ligne.texte.clone();
            texte.retain(|c| {
                // Un saut de page n'est pas du texte : il disparaît sans être compté.
                retires += usize::from(interdit(c) && c != '\u{c}');
                !interdit(c)
            });
            Ligne {
                numero: ligne.numero,
                page: ligne.page,
                texte: texte.trim_matches([' ', '\t']).to_string(),
            }
        })
        .collect();
    (lignes, retires)
}
