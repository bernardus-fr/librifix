//! Ouvrir une image : ses pixels, et ce que son fichier en dit.
//!
//! Ce fichier ne change rien à l'image. Une animation n'est pas lue en entier : elle est
//! seulement reconnue, pour être laissée tranquille.

use std::io::Cursor;

use image::codecs::gif::GifDecoder;
use image::codecs::jpeg::JpegDecoder;
use image::codecs::png::PngDecoder;
use image::error::{LimitError, LimitErrorKind};
use image::metadata::Orientation;
use image::{
    AnimationDecoder, DynamicImage, ImageDecoder, ImageError, ImageResult, Limits, RgbaImage,
};

/// La mémoire qu'une image peut prendre. Une image piégée en demanderait bien plus (QUA-2).
const MEMOIRE: u64 = 512 * 1024 * 1024;

/// Le format d'un fichier, reconnu à ses premiers octets.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    Jpeg,
    Png,
    Gif,
}

impl Format {
    /// Reconnaît le format d'un fichier. `None` si ce n'est pas une image d'epub.
    pub fn de(contenu: &[u8]) -> Option<Self> {
        let connus: [(&[u8], Self); 4] = [
            (b"\xff\xd8\xff", Self::Jpeg),
            (b"\x89PNG\r\n\x1a\n", Self::Png),
            (b"GIF87a", Self::Gif),
            (b"GIF89a", Self::Gif),
        ];
        let trouve = connus.iter().find(|(debut, _)| contenu.starts_with(debut));
        trouve.map(|(_, format)| *format)
    }
}

/// Les couleurs d'une image et la façon de les comprendre.
#[derive(Debug, Clone)]
pub struct Image {
    pub pixels: RgbaImage,
    /// Le profil de couleurs, pour que les teintes restent les mêmes.
    pub profil: Option<Vec<u8>>,
    /// Vrai si l'image était en gris : un profil ne vaut que pour l'un ou l'autre.
    pub grise: bool,
}

/// Ce qu'un fichier contient.
pub enum Lue {
    /// Une image fixe, et le sens dans lequel il faut la montrer.
    Fixe(Image, Orientation),
    /// Une image à ne pas toucher : une animation, ou des couleurs d'imprimerie (CMJN), qui
    /// changeraient de teinte. Avec sa taille.
    Intouchable(&'static str, (u32, u32)),
}

/// Lit une image.
///
/// Échoue si elle est abîmée, ou si elle demande trop de mémoire.
pub fn lire(contenu: &[u8], format: Format) -> ImageResult<Lue> {
    let lecteur = Cursor::new(contenu);
    match format {
        Format::Jpeg => {
            let decodeur = JpegDecoder::new(lecteur)?;
            // La bibliothèque convertit ces couleurs sans le dire.
            if composantes(contenu) == Some(4) {
                let taille = decodeur.dimensions();
                return Ok(Lue::Intouchable("couleurs d'imprimerie", taille));
            }
            fixe(decodeur)
        }
        Format::Png => {
            let decodeur = PngDecoder::new(lecteur)?;
            if decodeur.is_apng()? {
                return Ok(Lue::Intouchable("animée", decodeur.dimensions()));
            }
            fixe(decodeur)
        }
        Format::Gif => {
            let mut decodeur = GifDecoder::new(lecteur)?;
            let taille = decodeur.dimensions();
            if u64::from(taille.0) * u64::from(taille.1) * 4 > MEMOIRE {
                return Err(trop_de_memoire());
            }
            decodeur.set_limits(limites())?;
            // Une deuxième image, même abîmée, fait une animation.
            if decodeur.into_frames().take(2).count() > 1 {
                return Ok(Lue::Intouchable("animée", taille));
            }
            fixe(GifDecoder::new(Cursor::new(contenu))?)
        }
    }
}

/// Rend le nombre de couleurs d'un JPEG : 1 pour du gris, 3 à l'écran, 4 en imprimerie.
fn composantes(jpeg: &[u8]) -> Option<u8> {
    // Après les deux octets du début, chaque bloc a un signe `FF`, sa sorte, puis sa longueur.
    let mut reste = jpeg.get(2..)?;
    loop {
        let (sorte, longueur) = match *reste {
            // Du remplissage est permis entre deux blocs.
            [0xff, 0xff, ..] => {
                reste = &reste[1..];
                continue;
            }
            [0xff, sorte, haut, bas, ..] => (sorte, usize::from(haut) << 8 | usize::from(bas)),
            _ => return None,
        };
        // Les sortes C0 à CF décrivent l'image, sauf trois qui sont des tables.
        if matches!(sorte, 0xc0..=0xcf) && !matches!(sorte, 0xc4 | 0xc8 | 0xcc) {
            return reste.get(9).copied();
        }
        reste = reste.get(2 + longueur..)?;
    }
}

fn fixe(mut decodeur: impl ImageDecoder) -> ImageResult<Lue> {
    if decodeur.total_bytes() > MEMOIRE {
        return Err(trop_de_memoire());
    }
    decodeur.set_limits(limites())?;
    // Une note illisible n'empêche pas de voir l'image.
    let profil = decodeur.icc_profile().unwrap_or_default();
    let orientation = decodeur.orientation().unwrap_or(Orientation::NoTransforms);
    let grise = !decodeur.color_type().has_color();
    let pixels = DynamicImage::from_decoder(decodeur)?.into_rgba8();
    let image = Image {
        pixels,
        profil,
        grise,
    };
    Ok(Lue::Fixe(image, orientation))
}

fn limites() -> Limits {
    let mut limites = Limits::default();
    limites.max_alloc = Some(MEMOIRE);
    limites
}

fn trop_de_memoire() -> ImageError {
    ImageError::Limits(LimitError::from_kind(LimitErrorKind::InsufficientMemory))
}
