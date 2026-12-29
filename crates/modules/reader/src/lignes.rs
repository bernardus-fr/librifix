//! Les lignes d'un fichier, débarrassées de ce qui ne se voit pas.

use librifix_contrat::texte_brut::Fichier;

/// La largeur d'une tabulation, en espaces.
const TABULATION: usize = 4;

/// Une ligne et sa place dans les sources.
#[derive(Debug, Clone, PartialEq)]
pub struct Ligne {
    pub numero: u32,
    pub page: Option<u32>,
    /// La largeur du blanc au début de la ligne, en espaces.
    pub retrait: usize,
    /// Le texte, sans blancs au début ni à la fin.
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
            let sans_retrait = texte.trim_start_matches(est_un_blanc);
            Ligne {
                numero: ligne.numero,
                page: ligne.page,
                retrait: mesurer(&texte[..texte.len() - sans_retrait.len()]),
                texte: sans_retrait.trim_end_matches([' ', '\t']).to_string(),
            }
        })
        .collect();
    (lignes, retires)
}

/// Les blancs qui servent à décaler une ligne : espace, tabulation, espace insécable, et les
/// espaces larges des traitements de texte.
fn est_un_blanc(c: char) -> bool {
    matches!(
        c,
        ' ' | '\t' | '\u{a0}' | '\u{2002}' | '\u{2003}' | '\u{3000}'
    )
}

/// Mesure un retrait. Une tabulation va jusqu'au multiple de quatre suivant, comme à l'écran.
fn mesurer(blancs: &str) -> usize {
    blancs.chars().fold(0, |largeur, c| match c {
        '\t' => (largeur / TABULATION + 1) * TABULATION,
        _ => largeur + 1,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use librifix_contrat::texte_brut::Ligne as LigneBrute;

    #[test]
    fn txt_11_le_retrait_est_mesure_et_le_texte_garde() {
        let retrait = |texte: &str| {
            let fichier = Fichier::new("a.txt", vec![LigneBrute::new(1, texte)]);
            let ligne = lire(&fichier).0.remove(0);
            (ligne.retrait, ligne.texte)
        };
        for (texte, largeur) in [
            ("a b", 0),
            ("  a b ", 2),
            ("\ta b", 4),
            ("\t\ta b", 8),
            ("  \ta b", 4),
            ("\u{a0}\u{2003}a b", 2),
        ] {
            assert_eq!(retrait(texte), (largeur, "a b".to_string()), "{texte:?}");
        }
        assert_eq!(retrait(" \u{a0} ").1, "");
    }
}
