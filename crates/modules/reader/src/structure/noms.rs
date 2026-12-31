//! Reconnaître un nom dans un texte : « Chapitre 3 », « Partie II : La guerre », « Notes ».
//!
//! Le même nom peut être celui d'un fichier, une ligne du texte ou une ligne de la table des
//! matières. Ces règles sont donc ici, une seule fois.

use librifix_contrat::livre::{Genre, SortePartie};
use librifix_motifs::Motif;
use librifix_motifs::noms::Nom;
use librifix_outils::espaces::est_une_espace;

use crate::convention::Convention;
use crate::structure::fichiers::reconnaitre;

/// Coupe « Chapitre 3 : Enfance » en « Chapitre 3 » et « Enfance », de chaque façon possible.
/// Rien ne dit encore que le premier est un nom : c'est à celui qui appelle de le vérifier.
pub fn couper_titre<'t>(
    texte: &'t str,
    convention: &Convention,
) -> impl Iterator<Item = (&'t str, &'t str)> {
    let separateurs = convention.separateurs_de_titre.iter();
    separateurs.filter_map(|separateur| texte.split_once(separateur.as_str()))
}

/// Retire le signe resté à la fin d'un nom sans titre : « Chapitre 3 : ».
pub fn sans_separateur<'t>(texte: &'t str, convention: &Convention) -> &'t str {
    let texte = texte.trim_end_matches(est_une_espace);
    let mut signes = convention.separateurs_de_titre.iter().map(|s| s.trim());
    let sans_signe =
        signes.find_map(|signe| texte.strip_suffix(signe).filter(|_| !signe.is_empty()));
    sans_signe.map_or(texte, |texte| texte.trim_end_matches(est_une_espace))
}

/// Dit si un nom correspond à l'un de ces motifs.
pub fn correspond(nom: &Nom, motifs: &[Motif]) -> bool {
    motifs.iter().any(|motif| motif.nom(nom).is_some())
}

/// Reconnaît une partie nommée dans un texte. « Autre {texte} » n'est accepté que pour un
/// fichier : ici, il reconnaîtrait des phrases ordinaires.
pub fn nommee_dans_un_texte(nom: &str, convention: &Convention) -> Option<(usize, Genre)> {
    reconnaitre(&Nom::new(nom.trim()), convention)
        .filter(|(_, genre)| genre.sorte != SortePartie::Autre)
}
