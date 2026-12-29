//! Trouver le nom le plus proche d'un nom mal écrit (CFG-3).

/// Rend le nom connu le plus proche, ou `None` si aucun ne ressemble vraiment.
pub fn nom_proche<'a>(nom: &str, connus: impl IntoIterator<Item = &'a str>) -> Option<&'a str> {
    // Une faute pour trois lettres : au-delà, la proposition n'aiderait pas.
    let limite = (nom.chars().count() / 3).max(1);
    connus
        .into_iter()
        .map(|connu| (distance(nom, connu), connu))
        .filter(|(distance, _)| *distance <= limite)
        .min()
        .map(|(_, connu)| connu)
}

/// Compte les lettres à ajouter, retirer ou changer pour passer d'un nom à l'autre.
fn distance(a: &str, b: &str) -> usize {
    let b: Vec<char> = b.chars().collect();
    // `ligne[j]` est la distance entre le début de `a` déjà lu et les `j` premières lettres
    // de `b` : c'est la méthode de Levenshtein, en ne gardant qu'une ligne du tableau.
    let mut ligne: Vec<usize> = (0..=b.len()).collect();
    for (i, lettre_a) in a.chars().enumerate() {
        let mut diagonale = i;
        ligne[0] = i + 1;
        for (j, lettre_b) in b.iter().enumerate() {
            let changer = diagonale + usize::from(lettre_a != *lettre_b);
            diagonale = ligne[j + 1];
            ligne[j + 1] = changer.min(ligne[j] + 1).min(diagonale + 1);
        }
    }
    ligne[b.len()]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cfg_3_une_faute_de_frappe_trouve_le_bon_nom() {
        let connus = ["notes.reference", "notes.reference-order", "notes.start"];
        let proche = |nom| nom_proche(nom, connus);
        assert_eq!(proche("notes.refrence"), Some("notes.reference"));
        assert_eq!(proche("notes.satrt"), Some("notes.start"));
        assert_eq!(proche("couleur"), None);
        assert_eq!(distance("chat", "chien"), 3);
        assert_eq!(distance("", "abc"), 3);
    }
}
