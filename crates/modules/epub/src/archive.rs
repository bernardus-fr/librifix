//! Fermer l'epub : une archive zip dont le premier fichier dit ce qu'elle est.

use std::io::{Cursor, Write};

use zip::result::ZipError;
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, DateTime, ZipWriter};

use crate::Fichier;

/// Réunit les fichiers dans une archive.
///
/// Les dates y sont toutes les mêmes : le même livre donne le même fichier (EPB-8).
pub fn fermer(fichiers: &[Fichier]) -> Result<Vec<u8>, ZipError> {
    let mut archive = ZipWriter::new(Cursor::new(Vec::new()));
    let options = SimpleFileOptions::default().last_modified_time(DateTime::default());
    // La norme le veut en premier et sans compression : un programme peut ainsi reconnaître un
    // epub à ses premiers octets.
    let tel_quel = options.compression_method(CompressionMethod::Stored);
    archive.start_file("mimetype", tel_quel)?;
    archive.write_all(b"application/epub+zip")?;
    let compresse = options.compression_method(CompressionMethod::Deflated);
    for fichier in fichiers {
        // Une image est déjà compressée : recommencer prendrait du temps pour rien.
        let est_une_image = fichier.chemin.starts_with("OEBPS/Images/");
        let options = if est_une_image { tel_quel } else { compresse };
        archive.start_file(fichier.chemin.as_str(), options)?;
        archive.write_all(&fichier.contenu)?;
    }
    Ok(archive.finish()?.into_inner())
}
