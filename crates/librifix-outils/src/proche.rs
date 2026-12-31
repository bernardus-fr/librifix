//! Trouver le nom le plus proche d'un nom mal écrit.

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

/// Rend le nom dont celui-ci est sans doute une faute de frappe, ou `None` si rien n'est sûr.
///
/// C'est plus strict que [`nom_proche`], car la réponse désigne un fichier précis : une faute
/// pour quatre lettres, les mêmes nombres, et un seul nom à cette distance.
///
/// ```
/// use librifix_outils::proche::faute_probable;
///
/// assert_eq!(faute_probable("cartes.png", ["carte.png", "volet.png"]), Some("carte.png"));
/// // La photo 2 n'est pas une faute de frappe pour la photo 1.
/// assert_eq!(faute_probable("photo1.png", ["photo2.png"]), None);
/// ```
pub fn faute_probable<'a>(nom: &str, connus: impl IntoIterator<Item = &'a str>) -> Option<&'a str> {
    let nom = nom.to_lowercase();
    let limite = nom.chars().count() / 4;
    let mut proches: Vec<(usize, &str)> = connus
        .into_iter()
        .filter(|connu| nombres(connu) == nombres(&nom))
        .map(|connu| (distance(&nom, &connu.to_lowercase()), connu))
        .filter(|(distance, _)| *distance <= limite)
        .collect();
    let plus_proche = proches.iter().map(|(distance, _)| *distance).min()?;
    proches.retain(|(distance, _)| *distance == plus_proche);
    proches.dedup();
    match proches[..] {
        [(_, seul)] => Some(seul),
        _ => None,
    }
}

/// Rend les nombres écrits dans un nom.
fn nombres(nom: &str) -> Vec<&str> {
    nom.split(|c: char| !c.is_ascii_digit())
        .filter(|nombre| !nombre.is_empty())
        .map(|nombre| nombre.trim_start_matches('0'))
        .collect()
}

/// Compte les fautes entre deux noms : une lettre à ajouter, à retirer ou à changer, ou deux
/// lettres voisines échangées, la faute de frappe la plus courante.
fn distance(a: &str, b: &str) -> usize {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    // `lignes[i][j]` est la distance entre les `i` premières lettres de `a` et les `j`
    // premières de `b` : c'est la méthode de Levenshtein, avec l'échange en plus.
    let mut lignes = vec![(0..=b.len()).collect::<Vec<usize>>()];
    for i in 1..=a.len() {
        let mut ligne = vec![i];
        for j in 1..=b.len() {
            let changer = lignes[i - 1][j - 1] + usize::from(a[i - 1] != b[j - 1]);
            let mut mieux = changer.min(ligne[j - 1] + 1).min(lignes[i - 1][j] + 1);
            if i > 1 && j > 1 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1] {
                mieux = mieux.min(lignes[i - 2][j - 2] + 1);
            }
            ligne.push(mieux);
        }
        lignes.push(ligne);
    }
    lignes[a.len()][b.len()]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn une_faute_de_frappe_trouve_le_bon_nom() {
        let connus = ["notes.reference", "notes.reference-order", "notes.start"];
        let proche = |nom| nom_proche(nom, connus);
        assert_eq!(proche("notes.refrence"), Some("notes.reference"));
        assert_eq!(proche("notes.satrt"), Some("notes.start"));
        assert_eq!(proche("couleur"), None);
        assert_eq!(distance("chat", "chien"), 3);
        assert_eq!(distance("", "abc"), 3);
        assert_eq!(distance("chaptire", "chapitre"), 1);
    }

    #[test]
    fn une_faute_probable_est_seule_et_garde_ses_nombres() {
        assert_eq!(
            faute_probable("chaptire 3", ["chapitre 3"]),
            Some("chapitre 3")
        );
        assert_eq!(
            faute_probable("CARTE.PNG", ["carte.png"]),
            Some("carte.png")
        );
        assert_eq!(
            faute_probable("carte 01.png", ["cartes 1.png"]),
            Some("cartes 1.png")
        );
        // Deux noms aussi proches : lequel ?
        assert_eq!(
            faute_probable("carte.png", ["cartes.png", "cartel.png"]),
            None
        );
        assert_eq!(faute_probable("mer", ["mère"]), None, "trop court");
        assert_eq!(faute_probable("brouillon", ["prologue"]), None);
    }
}
