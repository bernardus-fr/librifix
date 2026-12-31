//! Parcourir un dossier et copier des fichiers.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// Un fichier ou un dossier que le système n'a pas laissé lire ou écrire.
#[derive(Debug)]
pub struct Echec {
    /// Le fichier ou le dossier en cause.
    pub chemin: PathBuf,
    /// Ce qu'en dit le système.
    pub cause: io::Error,
}

/// Ce qu'on trouve dans un dossier.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sorte {
    /// Un fichier ordinaire.
    Fichier,
    /// Un lien vers un dossier. Il n'est pas suivi : il pourrait mener à lui-même.
    DossierLie,
    /// Un dossier dont le nom commence par un point, comme `.git`. Il n'est pas ouvert.
    DossierCache,
}

/// Un fichier ou un dossier trouvé.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Trouve {
    /// Son chemin depuis le dossier parcouru, avec des `/`.
    pub chemin: String,
    /// Son chemin réel.
    pub reel: PathBuf,
    /// Ce que c'est.
    pub sorte: Sorte,
}

/// Rend les fichiers d'un dossier et de ses sous-dossiers, par ordre de chemin : celui du
/// système change d'une machine à l'autre (QUA-4).
///
/// Échoue si un dossier ne peut pas être lu.
pub fn lister(dossier: &Path) -> Result<Vec<Trouve>, Echec> {
    let mut trouves = Vec::new();
    parcourir(dossier, "", &mut trouves)?;
    trouves.sort_by(|a, b| a.chemin.cmp(&b.chemin));
    Ok(trouves)
}

fn parcourir(dossier: &Path, avant: &str, trouves: &mut Vec<Trouve>) -> Result<(), Echec> {
    let echec = |cause| Echec {
        chemin: dossier.to_path_buf(),
        cause,
    };
    for entree in fs::read_dir(dossier).map_err(echec)? {
        let entree = entree.map_err(echec)?;
        let reel = entree.path();
        let nom = entree.file_name().to_string_lossy().into_owned();
        let chemin = format!("{avant}{nom}");
        let est_un_lien = entree.file_type().map_err(echec)?.is_symlink();
        let sorte = match (reel.is_dir(), est_un_lien) {
            (false, _) => Sorte::Fichier,
            (true, true) => Sorte::DossierLie,
            (true, false) if nom.starts_with('.') => Sorte::DossierCache,
            (true, false) => {
                parcourir(&reel, &format!("{chemin}/"), trouves)?;
                continue;
            }
        };
        trouves.push(Trouve {
            chemin,
            reel,
            sorte,
        });
    }
    Ok(())
}

/// Copie un fichier, en créant le dossier où il va.
///
/// Échoue si le fichier ne peut pas être lu, ou sa copie écrite.
pub fn copier(depuis: &Path, vers: &Path) -> Result<(), Echec> {
    let echec = |chemin: &Path, cause| Echec {
        chemin: chemin.to_path_buf(),
        cause,
    };
    if let Some(dossier) = vers.parent() {
        fs::create_dir_all(dossier).map_err(|cause| echec(dossier, cause))?;
    }
    fs::copy(depuis, vers)
        .map(|_| ())
        .map_err(|cause| echec(depuis, cause))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn un_dossier_est_parcouru_dans_l_ordre_sans_ses_dossiers_caches() {
        let dossier = std::env::temp_dir().join(format!("librifix-outils-{}", std::process::id()));
        let source = dossier.join("a.txt");
        fs::create_dir_all(&dossier).unwrap();
        fs::write(&source, "a").unwrap();
        for copie in ["b/c.txt", "B.txt", ".git/config", ".cache"] {
            copier(&source, &dossier.join(copie)).unwrap();
        }
        let trouves = lister(&dossier).unwrap();
        fs::remove_dir_all(&dossier).unwrap();
        let chemins: Vec<(&str, Sorte)> = trouves
            .iter()
            .map(|t| (t.chemin.as_str(), t.sorte))
            .collect();
        let attendus = [
            (".cache", Sorte::Fichier),
            (".git", Sorte::DossierCache),
            ("B.txt", Sorte::Fichier),
            ("a.txt", Sorte::Fichier),
            ("b/c.txt", Sorte::Fichier),
        ];
        assert_eq!(chemins, attendus);
        assert_eq!(lister(&dossier).unwrap_err().chemin, dossier);
    }
}
