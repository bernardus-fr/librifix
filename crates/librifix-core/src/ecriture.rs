//! Poser le livre fini, sans jamais en laisser un à moitié écrit (PRJ-6, PRJ-7).
//!
//! Le fichier est d'abord copié sous un nom provisoire, dans le dossier où il va, puis renommé
//! d'un seul coup. Une coupure laisse donc l'ancien livre intact.

use std::fs::{self, File};
use std::io;
use std::path::{Path, PathBuf};
use std::process;
use std::sync::atomic::{AtomicU32, Ordering};

use crate::erreur::Erreur;

/// La longueur maximale d'un nom, en octets, sans l'extension. Les systèmes s'arrêtent à 255.
const LONGUEUR: usize = 200;

/// Où poser le livre fini.
#[derive(Debug, Clone)]
pub struct Destination {
    /// Le fichier ou le dossier choisi par l'utilisateur, avec `--output`.
    pub choisie: Option<PathBuf>,
    /// Le dossier utilisé s'il n'a rien choisi, hors d'un projet.
    pub courant: PathBuf,
    /// Vrai pour remplacer un fichier existant, avec `--force`.
    pub remplacer: bool,
}

impl Destination {
    /// Rend le chemin du livre, et s'il a le droit d'en remplacer un.
    ///
    /// `sortie` est le dossier `output/` d'un projet : ce qu'il contient a été fabriqué, et peut
    /// l'être à nouveau.
    pub(crate) fn chemin(
        &self,
        sortie: Option<&Path>,
        titre: &str,
        extension: &str,
    ) -> (PathBuf, bool) {
        let nom = format!("{}.{extension}", nom_de_fichier(titre));
        match (&self.choisie, sortie) {
            (Some(dossier), _) if dossier.is_dir() => (dossier.join(nom), self.remplacer),
            (Some(fichier), _) => {
                let mut fichier = fichier.clone();
                let ecrite = fichier.extension().map(|e| e.to_string_lossy());
                if !ecrite.is_some_and(|ecrite| ecrite.eq_ignore_ascii_case(extension)) {
                    // « Tome 1. La mer » : ce qui suit le point n'est pas une extension.
                    let mut nom = fichier.file_name().unwrap_or_default().to_os_string();
                    nom.push(format!(".{extension}"));
                    fichier.set_file_name(nom);
                }
                (fichier, self.remplacer)
            }
            (None, Some(sortie)) => (sortie.join(nom), true),
            (None, None) => (self.courant.join(nom), self.remplacer),
        }
    }
}

/// Fait un nom de fichier avec un titre, accepté par Linux, Windows et macOS.
///
/// ```
/// use librifix_core::ecriture::nom_de_fichier;
///
/// assert_eq!(nom_de_fichier("Qui a peur ? 1/2"), "Qui a peur 1-2");
/// assert_eq!(nom_de_fichier("..."), "livre");
/// ```
pub fn nom_de_fichier(titre: &str) -> String {
    let permis: String = titre
        .chars()
        .map(|c| match c {
            '/' | '\\' | '|' => '-',
            ':' | '*' | '?' | '"' | '<' | '>' => ' ',
            c if c.is_control() => ' ',
            c => c,
        })
        .collect();
    let mots: Vec<&str> = permis.split_whitespace().collect();
    let mut nom = mots.join(" ");
    while nom.len() > LONGUEUR {
        nom.pop();
    }
    // Windows refuse un nom qui finit par un point, et un nom qui commence par un point est
    // caché ailleurs.
    let nom = nom.trim_matches(['.', ' ']);
    // Ces noms désignent des appareils sous Windows, même avec une extension.
    let base = nom.split('.').next().unwrap_or_default().to_uppercase();
    let numerote = ["COM", "LPT"].iter().any(|appareil| {
        let numero = base.strip_prefix(appareil);
        numero.is_some_and(|n| n.len() == 1 && n.chars().all(|c| c.is_ascii_digit()))
    });
    if nom.is_empty() {
        "livre".to_string()
    } else if numerote || ["CON", "PRN", "AUX", "NUL"].contains(&base.as_str()) {
        format!("{nom}_")
    } else {
        nom.to_string()
    }
}

/// Refuse un fichier qui irait dans les sources de l'utilisateur (PRJ-2).
pub(crate) fn verifier_place(fichier: &Path, sources: &Path) -> Result<(), Erreur> {
    let dossier = match fichier.parent() {
        Some(dossier) if !dossier.as_os_str().is_empty() => dossier,
        _ => Path::new("."),
    };
    // Un dossier qui n'existe pas encore n'a pas de chemin réel : le premier qui existe suffit.
    let reel = dossier.ancestors().find_map(|d| fs::canonicalize(d).ok());
    match (reel, fs::canonicalize(sources)) {
        (Some(reel), Ok(sources)) if reel.starts_with(&sources) => {
            Err(Erreur::DansLesSources(fichier.to_path_buf()))
        }
        _ => Ok(()),
    }
}

/// Un fichier provisoire, effacé s'il n'a pas pris sa place.
struct Provisoire(PathBuf);

impl Drop for Provisoire {
    fn drop(&mut self) {
        match fs::remove_file(&self.0) {
            Err(cause) if cause.kind() != io::ErrorKind::NotFound => {
                let fichier = self.0.display();
                tracing::warn!(%fichier, %cause, "fichier provisoire non effacé");
            }
            _ => {}
        }
    }
}

/// Pose une copie de `source` à la place voulue, en créant son dossier.
///
/// Échoue si un fichier s'y trouve déjà et ne doit pas être remplacé, ou si le système refuse
/// d'écrire. Dans les deux cas, ce qui s'y trouvait est intact.
pub fn poser(source: &Path, vers: &Path, remplacer: bool) -> Result<(), Erreur> {
    ecrire(vers, remplacer, |provisoire| {
        fs::copy(source, provisoire).map(|_| ())
    })
}

/// Écrit un texte de la même façon : jamais à moitié.
pub(crate) fn ecrire_texte(vers: &Path, texte: &str) -> Result<(), Erreur> {
    ecrire(vers, true, |provisoire| fs::write(provisoire, texte))
}

fn ecrire(
    vers: &Path,
    remplacer: bool,
    remplir: impl FnOnce(&Path) -> io::Result<()>,
) -> Result<(), Erreur> {
    static NUMERO: AtomicU32 = AtomicU32::new(0);
    let erreur = |cause| Erreur::fichier(vers, cause);
    let dossier = match vers.parent() {
        Some(dossier) if !dossier.as_os_str().is_empty() => dossier.to_path_buf(),
        _ => PathBuf::from("."),
    };
    fs::create_dir_all(&dossier).map_err(|cause| Erreur::fichier(&dossier, cause))?;
    if !remplacer && vers.exists() {
        return Err(Erreur::DejaLa(vers.to_path_buf()));
    }
    let numero = NUMERO.fetch_add(1, Ordering::Relaxed);
    let nom = format!(".librifix-{}-{numero}.tmp", process::id());
    let provisoire = Provisoire(dossier.join(nom));
    remplir(&provisoire.0).map_err(erreur)?;
    // Sans cela, une coupure de courant juste après pourrait laisser un fichier vide. Il faut
    // pouvoir y écrire pour que Windows accepte.
    let ouvert = File::options().write(true).open(&provisoire.0);
    ouvert.and_then(|f| f.sync_all()).map_err(erreur)?;
    if remplacer {
        return fs::rename(&provisoire.0, vers).map_err(erreur);
    }
    // Renommer écraserait un fichier apparu entre-temps. Un lien, lui, échoue s'il existe.
    match fs::hard_link(&provisoire.0, vers) {
        Ok(()) => Ok(()),
        Err(cause) if cause.kind() == io::ErrorKind::AlreadyExists => {
            Err(Erreur::DejaLa(vers.to_path_buf()))
        }
        // Une clé USB ne connaît souvent pas les liens.
        Err(_) => fs::rename(&provisoire.0, vers).map_err(erreur),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dossier(nom: &str) -> PathBuf {
        let nom = format!("librifix-ecriture-{}-{nom}", process::id());
        let dossier = std::env::temp_dir().join(nom);
        let _ = fs::remove_dir_all(&dossier);
        fs::create_dir_all(&dossier).unwrap();
        dossier
    }

    #[test]
    fn prj_6_et_7_un_livre_existant_reste_intact() {
        let dossier = dossier("poser");
        let (source, vers) = (dossier.join("a"), dossier.join("neuf/livre.epub"));
        fs::write(&source, "un").unwrap();
        poser(&source, &vers, false).unwrap();
        fs::write(&source, "deux").unwrap();
        let refus = poser(&source, &vers, false).unwrap_err();
        assert!(matches!(refus, Erreur::DejaLa(_)));
        assert_eq!(fs::read_to_string(&vers).unwrap(), "un");
        // Une copie qui échoue ne touche à rien non plus.
        assert!(poser(&dossier.join("absent"), &vers, true).is_err());
        assert_eq!(fs::read_to_string(&vers).unwrap(), "un");
        poser(&source, &vers, true).unwrap();
        assert_eq!(fs::read_to_string(&vers).unwrap(), "deux");
        // Aucun fichier provisoire oublié.
        assert_eq!(fs::read_dir(dossier.join("neuf")).unwrap().count(), 1);
        fs::remove_dir_all(dossier).unwrap();
    }

    #[test]
    fn un_titre_donne_un_nom_accepte_partout() {
        for (titre, nom) in [
            ("Alan Turing", "Alan Turing"),
            ("L'île : tome 1", "L'île tome 1"),
            ("a/b\\c|d", "a-b-c-d"),
            ("Fin...", "Fin"),
            ("  \t ", "livre"),
            ("con", "con_"),
            ("COM1.fr", "COM1.fr_"),
            ("Comment", "Comment"),
        ] {
            assert_eq!(nom_de_fichier(titre), nom);
        }
        let long = nom_de_fichier(&"é".repeat(300));
        assert!(long.len() <= LONGUEUR && long.starts_with('é'));
    }

    #[test]
    fn la_place_du_livre_depend_du_choix_et_du_projet() {
        let dossier = dossier("place");
        let destination = |choisie: Option<&str>| Destination {
            choisie: choisie.map(|c| dossier.join(c)),
            courant: PathBuf::from("ici"),
            remplacer: false,
        };
        let sortie = Path::new("projet/output");
        let place = |choisie, sortie| destination(choisie).chemin(sortie, "A : b", "epub");
        assert_eq!(place(None, None), (PathBuf::from("ici/A b.epub"), false));
        assert_eq!(place(None, Some(sortie)), (sortie.join("A b.epub"), true));
        let choisi = |nom: &str| (dossier.join(nom), false);
        assert_eq!(place(Some(""), Some(sortie)), choisi("A b.epub"));
        assert_eq!(place(Some("x.EPUB"), None), choisi("x.EPUB"));
        assert_eq!(place(Some("Tome 1. Mer"), None), choisi("Tome 1. Mer.epub"));
        fs::remove_dir_all(&dossier).unwrap();
    }
}
