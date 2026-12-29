//! L'atelier : un dossier pour le résultat de chaque étape.
//!
//! À cette étape il est toujours temporaire, et effacé à la fin. Celui d'un projet, gardé
//! d'une fois sur l'autre, arrive à l'étape 3.

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process;
use std::sync::atomic::{AtomicU32, Ordering};

use crate::erreur::Erreur;

/// Un atelier temporaire. Il s'efface quand la valeur disparaît.
#[derive(Debug)]
pub struct Atelier {
    dossier: PathBuf,
}

impl Atelier {
    /// Crée un dossier vide, propre à ce lancement.
    pub fn temporaire() -> Result<Self, Erreur> {
        static NUMERO: AtomicU32 = AtomicU32::new(0);
        // Un ancien dossier peut porter le même nom, si un lancement a été tué. On ne prend
        // que celui qu'on vient de créer.
        for _ in 0..1000 {
            let numero = NUMERO.fetch_add(1, Ordering::Relaxed);
            let nom = format!("librifix-{}-{numero}", process::id());
            let dossier = env::temp_dir().join(nom);
            match fs::create_dir(&dossier) {
                Ok(()) => return Ok(Self { dossier }),
                Err(cause) if cause.kind() == std::io::ErrorKind::AlreadyExists => {}
                Err(cause) => return Err(Erreur::fichier(&dossier, cause)),
            }
        }
        let cause = std::io::Error::from(std::io::ErrorKind::AlreadyExists);
        Err(Erreur::fichier(&env::temp_dir(), cause))
    }

    /// Crée le dossier d'une étape, comme `1-import`.
    pub fn etape(&self, numero: usize, module: &str) -> Result<PathBuf, Erreur> {
        let dossier = self.dossier.join(format!("{numero}-{module}"));
        fs::create_dir(&dossier).map_err(|cause| Erreur::fichier(&dossier, cause))?;
        Ok(dossier)
    }

    /// Rend le dossier de l'atelier.
    pub fn dossier(&self) -> &Path {
        &self.dossier
    }
}

impl Drop for Atelier {
    fn drop(&mut self) {
        if let Err(cause) = fs::remove_dir_all(&self.dossier) {
            let dossier = self.dossier.display();
            tracing::warn!(%dossier, %cause, "dossier temporaire non effacé");
        }
    }
}
