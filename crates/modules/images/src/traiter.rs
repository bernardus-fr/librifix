//! Décider de ce que devient une image : redressée, réduite, convertie, ou laissée telle quelle.

use std::panic::{self, AssertUnwindSafe};

use image::imageops::{self, FilterType};
use image::metadata::Orientation;
use image::{DynamicImage, ImageBuffer, Rgba, RgbaImage};
use serde::Deserialize;

use crate::ecrire::{self, Effort};
use crate::lire::{Format, Image, Lue, lire};

/// Un JPEG brouille les traits et les petits textes d'un dessin. Il ne remplace une image sans
/// perte que s'il est au moins tant de fois plus léger : une photo l'est toujours, un dessin
/// presque jamais.
const GAIN_DU_JPEG: usize = 2;
/// Un PNG écrit vite et tant de fois plus lourd que le JPEG le restera, même bien serré.
const SUREMENT_UNE_PHOTO: usize = 4;

/// Les réglages. La fiche leur donne une valeur par défaut, et `verifier` leurs limites.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct Reglages {
    pub resize: bool,
    /// En pixels. 0 : pas de limite.
    pub max_width: u32,
    pub max_height: u32,
    pub convert: bool,
    pub jpeg_quality: u8,
    pub auto_rotate: bool,
}

/// Ce qu'il faut dire d'une image.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sort {
    Juste,
    /// Elle dépasse la limite, et n'a pas été réduite pour ne pas l'abîmer.
    TropGrande,
    /// Elle n'a pas pu être lue.
    Abimee,
}

/// Une image traitée.
#[derive(Debug)]
pub struct Traitee {
    /// Le nouveau fichier. `None` si l'image reste telle quelle.
    pub nouveau: Option<Vec<u8>>,
    /// Sa taille d'origine en pixels, telle qu'elle est montrée. (0, 0) si elle est illisible.
    pub avant: (u32, u32),
    pub apres: (u32, u32),
    pub sort: Sort,
    /// Pourquoi, pour les logs.
    pub raison: &'static str,
}

impl Traitee {
    fn intacte(taille: (u32, u32), sort: Sort, raison: &'static str) -> Self {
        Self {
            nouveau: None,
            avant: taille,
            apres: taille,
            sort,
            raison,
        }
    }
}

/// Traite une image. Ne perd jamais une image : dans le doute, elle reste telle quelle.
pub fn traiter(contenu: &[u8], reglages: &Reglages) -> Traitee {
    let Some(format) = Format::de(contenu) else {
        // Ce n'est pas une image d'epub : le module qui écrit le livre le dira.
        return Traitee::intacte((0, 0), Sort::Juste, "format inconnu");
    };
    // Un fichier piégé peut faire échouer une bibliothèque sans prévenir : cela ne doit pas
    // arrêter le livre (QUA-2).
    let travail = AssertUnwindSafe(|| match lire(contenu, format) {
        Err(cause) => {
            tracing::debug!(%cause, "image illisible");
            Traitee::intacte((0, 0), Sort::Abimee, "illisible")
        }
        Ok(Lue::Intouchable(raison, taille)) => {
            let sort = if reglages.reduire(taille) == taille {
                Sort::Juste
            } else {
                Sort::TropGrande
            };
            Traitee::intacte(taille, sort, raison)
        }
        Ok(Lue::Fixe(image, orientation)) => fixe(contenu, format, image, orientation, reglages),
    });
    panic::catch_unwind(travail)
        .unwrap_or_else(|_| Traitee::intacte((0, 0), Sort::Abimee, "illisible"))
}

fn fixe(
    contenu: &[u8],
    format: Format,
    mut image: Image,
    orientation: Orientation,
    reglages: &Reglages,
) -> Traitee {
    let tournee = reglages.auto_rotate && orientation != Orientation::NoTransforms;
    if tournee {
        let mut pixels = DynamicImage::ImageRgba8(image.pixels);
        pixels.apply_orientation(orientation);
        image.pixels = pixels.into_rgba8();
    }
    let avant = image.pixels.dimensions();
    let apres = reglages.reduire(avant);
    let reduite = apres != avant;
    let rien_a_faire = !tournee && !reduite;
    match format {
        Format::Jpeg if rien_a_faire => {
            // Le réécrire lui ferait perdre un peu de détail pour rien.
            return Traitee::intacte(avant, Sort::Juste, "déjà bonne");
        }
        Format::Png if rien_a_faire && !reglages.convert => {
            return Traitee::intacte(avant, Sort::Juste, "déjà bonne");
        }
        // Écrire un GIF réduit perdrait des couleurs, et un autre format n'est pas permis.
        Format::Gif if !reglages.convert => {
            let sort = if reduite {
                Sort::TropGrande
            } else {
                Sort::Juste
            };
            return Traitee::intacte(avant, sort, "conversion désactivée");
        }
        _ => {}
    }
    if reduite {
        image.pixels = reduire(&image.pixels, apres);
    }

    // Une image tournée ou réduite est toujours remplacée : la limite est un choix de
    // l'utilisateur. Les autres ne le sont que pour y gagner.
    let limite = if tournee || reduite {
        usize::MAX
    } else {
        contenu.len()
    };
    let jpeg = (format == Format::Jpeg || reglages.convert)
        .then(|| ecrire::jpeg(&image, reglages.jpeg_quality))
        .flatten();
    let png = match (format, &jpeg) {
        (Format::Jpeg, _) => None,
        // Serrer un PNG prend du temps. Un essai rapide suffit à reconnaître une photo.
        (_, Some(jpeg)) if jpeg.len() < limite / GAIN_DU_JPEG => {
            ecrire::png(&image, Effort::Rapide)
                .filter(|essai| essai.len() < jpeg.len() * SUREMENT_UNE_PHOTO)
                .and_then(|_| ecrire::png(&image, Effort::Soigne))
        }
        _ => ecrire::png(&image, Effort::Soigne),
    };
    let png = png.filter(|png| png.len() < limite);
    let maximum = match format {
        Format::Jpeg => limite,
        _ => png.as_ref().map_or(limite, Vec::len) / GAIN_DU_JPEG,
    };
    let (choisi, raison) = match (jpeg.filter(|jpeg| jpeg.len() < maximum), png) {
        (Some(jpeg), _) => (Some(jpeg), "JPEG"),
        (None, Some(png)) => (Some(png), "PNG"),
        (None, None) => (None, "l'original est plus léger"),
    };
    if choisi.is_none() {
        return Traitee::intacte(avant, Sort::Juste, raison);
    }
    Traitee {
        nouveau: choisi,
        avant,
        apres,
        sort: Sort::Juste,
        raison,
    }
}

impl Reglages {
    /// Rend la taille d'une image ramenée à la limite, avec les mêmes proportions. Une image
    /// n'est jamais agrandie.
    fn reduire(&self, (largeur, hauteur): (u32, u32)) -> (u32, u32) {
        let rapport = |limite: u32, cote: u32| match limite {
            0 => 1.0,
            limite => f64::from(limite) / f64::from(cote.max(1)),
        };
        let rapport = rapport(self.max_width, largeur).min(rapport(self.max_height, hauteur));
        if !self.resize || rapport >= 1.0 {
            return (largeur, hauteur);
        }
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "le résultat est positif et plus petit que le côté de départ"
        )]
        let ramener = |cote: u32| ((f64::from(cote) * rapport).round() as u32).max(1);
        (ramener(largeur), ramener(hauteur))
    }
}

/// Réduit une image.
fn reduire(pixels: &RgbaImage, (largeur, hauteur): (u32, u32)) -> RgbaImage {
    let deux_tons = pixels
        .pixels()
        .all(|p| matches!(p.0, [0, 0, 0, 255] | [255, 255, 255, 255]));
    let mut reduite = if ecrire::est_opaque(pixels) {
        imageops::resize(pixels, largeur, hauteur, FilterType::Lanczos3)
    } else {
        reduire_transparente(pixels, largeur, hauteur)
    };
    if deux_tons {
        // Réduire du noir et blanc crée des gris. Les écrans de liseuse en montrent 16 : en
        // garder autant rend l'image bien plus légère, sans que cela se voie.
        for couleur in reduite.iter_mut() {
            *couleur = u8::try_from((u16::from(*couleur) + 8) / 17 * 17).unwrap_or(u8::MAX);
        }
    }
    reduite
}

/// Réduit une image transparente. Une couleur compte autant qu'elle se voit : sinon, celle qui
/// se cache sous le transparent déborderait sur les bords.
fn reduire_transparente(pixels: &RgbaImage, largeur: u32, hauteur: u32) -> RgbaImage {
    let melangee: ImageBuffer<Rgba<f32>, Vec<f32>> =
        ImageBuffer::from_fn(pixels.width(), pixels.height(), |x, y| {
            let [r, v, b, a] = pixels.get_pixel(x, y).0.map(|c| f32::from(c) / 255.0);
            Rgba([r * a, v * a, b * a, a])
        });
    let reduite = imageops::resize(&melangee, largeur, hauteur, FilterType::Lanczos3);
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "la valeur est ramenée entre 0 et 255"
    )]
    let en_octet = |c: f32| (c.clamp(0.0, 1.0) * 255.0).round() as u8;
    ImageBuffer::from_fn(largeur, hauteur, |x, y| {
        let [r, v, b, a] = reduite.get_pixel(x, y).0;
        let vraie = |c: f32| if a > 0.0 { en_octet(c / a) } else { 0 };
        Rgba([vraie(r), vraie(v), vraie(b), en_octet(a)])
    })
}

#[cfg(test)]
mod tests {
    use image::codecs::gif::GifEncoder;
    use image::{Frame, load_from_memory};
    use jpeg_encoder::{ColorType, Encoder};

    use super::*;

    fn reglages() -> Reglages {
        Reglages {
            resize: true,
            max_width: 100,
            max_height: 200,
            convert: true,
            jpeg_quality: 85,
            auto_rotate: true,
        }
    }

    /// Une « photo » : des nuances partout, et presque jamais deux fois la même couleur.
    fn photo(largeur: u32, hauteur: u32) -> RgbaImage {
        let onde = |valeur: u32, pas: f32| {
            let valeur = f32::from(u16::try_from(valeur).unwrap()) / pas;
            u8::try_from((valeur.sin() * 120.0 + 128.0).round() as i32).unwrap()
        };
        RgbaImage::from_fn(largeur, hauteur, |x, y| {
            // Du grain, comme en a toute photo.
            let bruit = (x * 7919 + y * 104_729).wrapping_mul(2_654_435_761) >> 28;
            let bruit = u8::try_from(bruit).unwrap();
            let rouge = onde(x + y, 40.0).saturating_add(bruit);
            Rgba([rouge, onde(x, 23.0), onde(y, 31.0), 255])
        })
    }

    /// Un dessin : des traits noirs d'un pixel sur du blanc.
    fn dessin(largeur: u32, hauteur: u32) -> RgbaImage {
        RgbaImage::from_fn(largeur, hauteur, |x, y| {
            let trait_noir = x % 25 == 0 || y % 40 == 0;
            Rgba(if trait_noir { [0, 0, 0, 255] } else { [255; 4] })
        })
    }

    /// Un PNG ordinaire, comme en écrit un logiciel de dessin.
    fn en_png(pixels: &RgbaImage) -> Vec<u8> {
        let mut ecrit = std::io::Cursor::new(Vec::new());
        pixels
            .write_to(&mut ecrit, image::ImageFormat::Png)
            .unwrap();
        ecrit.into_inner()
    }

    fn en_gif(images: &[RgbaImage]) -> Vec<u8> {
        let mut ecrit = Vec::new();
        let mut encodeur = GifEncoder::new(&mut ecrit);
        for image in images {
            encodeur.encode_frame(Frame::new(image.clone())).unwrap();
        }
        drop(encodeur);
        ecrit
    }

    /// Un JPEG, avec cette orientation dans son fichier.
    fn en_jpeg(pixels: &RgbaImage, orientation: u8) -> Vec<u8> {
        let mut ecrit = Vec::new();
        let mut encodeur = Encoder::new(&mut ecrit, 95);
        // Le plus petit bloc Exif possible : un seul champ, le 0x0112.
        let mut exif = b"II*\0\x08\0\0\0\x01\0\x12\x01\x03\0\x01\0\0\0".to_vec();
        exif.extend([orientation, 0, 0, 0, 0, 0, 0, 0]);
        encodeur.add_exif_metadata(&exif).unwrap();
        let taille = (pixels.width() as u16, pixels.height() as u16);
        encodeur
            .encode(pixels.as_raw(), taille.0, taille.1, ColorType::Rgba)
            .unwrap();
        ecrit
    }

    fn format(traitee: &Traitee) -> Option<Format> {
        Format::de(traitee.nouveau.as_deref()?)
    }

    #[test]
    fn img_6_une_image_est_ramenee_a_la_limite_sans_etre_deformee() {
        let reglages = reglages();
        let cas = [
            ((200, 200), (100, 100)),
            ((100, 400), (50, 200)),
            ((5000, 10), (100, 1)),
            // Jamais agrandie.
            ((100, 200), (100, 200)),
            ((10, 10), (10, 10)),
        ];
        for (avant, apres) in cas {
            assert_eq!(reglages.reduire(avant), apres);
        }
        let sans_largeur = Reglages {
            max_width: 0,
            ..reglages.clone()
        };
        assert_eq!(sans_largeur.reduire((5000, 100)), (5000, 100));
        let jamais = Reglages {
            resize: false,
            ..reglages.clone()
        };
        assert_eq!(jamais.reduire((5000, 5000)), (5000, 5000));

        let grande = en_jpeg(&photo(300, 300), 1);
        let traitee = traiter(&grande, &reglages);
        let relue = load_from_memory(&traitee.nouveau.unwrap()).unwrap();
        assert_eq!((relue.width(), relue.height()), (100, 100));
    }

    #[test]
    fn img_7_une_photo_devient_un_jpeg_et_un_dessin_reste_net() {
        let larges = Reglages {
            max_width: 0,
            max_height: 0,
            ..reglages()
        };
        let traitee = traiter(&en_png(&photo(400, 400)), &larges);
        assert_eq!(format(&traitee), Some(Format::Jpeg));
        let contenu = en_png(&dessin(90, 190));
        let traitee = traiter(&contenu, &reglages());
        assert_ne!(format(&traitee), Some(Format::Jpeg));
        let garde = traitee.nouveau.as_deref().unwrap_or(&contenu);
        // Pas un pixel ne change.
        let relu = load_from_memory(garde).unwrap().into_rgba8();
        assert_eq!(relu, dessin(90, 190));
        // Un PNG mal serré l'est mieux, sans changer de format.
        let mut mal_serre = Vec::new();
        let mut encodeur = png::Encoder::new(&mut mal_serre, 90, 190);
        encodeur.set_color(png::ColorType::Rgba);
        encodeur.set_compression(png::Compression::NoCompression);
        let mut ecrivain = encodeur.write_header().unwrap();
        ecrivain.write_image_data(dessin(90, 190).as_raw()).unwrap();
        ecrivain.finish().unwrap();
        let traitee = traiter(&mal_serre, &reglages());
        assert_eq!(format(&traitee), Some(Format::Png));
        // Réduit, il reste sans perte.
        let contenu = en_png(&dessin(300, 300));
        let traitee = traiter(&contenu, &reglages());
        assert_eq!(format(&traitee), Some(Format::Png));
        assert_eq!(traitee.apres, (100, 100));

        let sans = Reglages {
            convert: false,
            ..reglages()
        };
        let contenu = en_png(&photo(90, 190));
        assert!(traiter(&contenu, &sans).nouveau.is_none());
        let reduite = traiter(&en_png(&photo(300, 300)), &sans);
        assert_eq!(format(&reduite), Some(Format::Png));
        assert_eq!(reduite.apres, (100, 100));
    }

    #[test]
    fn img_7_un_jpeg_qui_convient_n_est_pas_recompresse() {
        let traitee = traiter(&en_jpeg(&photo(90, 190), 1), &reglages());
        assert!(traitee.nouveau.is_none());
        assert_eq!(traitee.sort, Sort::Juste);
    }

    #[test]
    fn img_7_la_qualite_du_jpeg_se_regle() {
        let poids = |jpeg_quality| {
            let reglages = Reglages {
                jpeg_quality,
                ..reglages()
            };
            let traitee = traiter(&en_jpeg(&photo(300, 300), 1), &reglages);
            traitee.nouveau.unwrap().len()
        };
        assert!(poids(40) < poids(85));
    }

    #[test]
    fn img_9_une_animation_n_est_jamais_touchee() {
        let animee = en_gif(&[photo(300, 300), dessin(300, 300)]);
        let traitee = traiter(&animee, &reglages());
        assert!(traitee.nouveau.is_none());
        assert_eq!(traitee.sort, Sort::TropGrande);
        let petite = en_gif(&[photo(20, 20), dessin(20, 20)]);
        assert_eq!(traiter(&petite, &reglages()).sort, Sort::Juste);

        // Un PNG peut être animé aussi.
        let mut ecrit = Vec::new();
        let mut encodeur = png::Encoder::new(&mut ecrit, 1, 1);
        encodeur.set_color(png::ColorType::Rgba);
        encodeur.set_animated(2, 0).unwrap();
        let mut ecrivain = encodeur.write_header().unwrap();
        ecrivain.write_image_data(&[255; 4]).unwrap();
        ecrivain.write_image_data(&[0; 4]).unwrap();
        ecrivain.finish().unwrap();
        let traitee = traiter(&ecrit, &reglages());
        assert!(traitee.nouveau.is_none());
        assert_eq!(traitee.raison, "animée");
    }

    #[test]
    fn img_9_des_couleurs_d_imprimerie_ne_sont_pas_touchees() {
        let mut ecrit = Vec::new();
        let points = [90; 300 * 300 * 4];
        let encodeur = Encoder::new(&mut ecrit, 85);
        encodeur.encode(&points, 300, 300, ColorType::Cmyk).unwrap();
        let traitee = traiter(&ecrit, &reglages());
        assert!(traitee.nouveau.is_none());
        assert_eq!(traitee.avant, (300, 300));
        assert_eq!(traitee.sort, Sort::TropGrande);
    }

    #[test]
    fn img_9_un_gif_fixe_devient_ce_qui_pese_le_moins() {
        let contenu = en_gif(&[photo(300, 300)]);
        let traitee = traiter(&contenu, &reglages());
        assert!(traitee.nouveau.as_ref().unwrap().len() < contenu.len());
        assert_eq!(traitee.apres, (100, 100));
        // Sans conversion, il ne peut pas être réduit : c'est dit.
        let sans = Reglages {
            convert: false,
            ..reglages()
        };
        let traitee = traiter(&contenu, &sans);
        assert!(traitee.nouveau.is_none());
        assert_eq!(traitee.sort, Sort::TropGrande);
    }

    #[test]
    fn img_10_une_photo_couchee_est_redressee_sauf_si_on_ne_veut_pas() {
        let contenu = en_jpeg(&photo(80, 40), 6);
        let traitee = traiter(&contenu, &reglages());
        assert_eq!(traitee.apres, (40, 80));
        let relue = load_from_memory(&traitee.nouveau.unwrap()).unwrap();
        assert_eq!((relue.width(), relue.height()), (40, 80));
        let sans = Reglages {
            auto_rotate: false,
            ..reglages()
        };
        let traitee = traiter(&contenu, &sans);
        assert!(traitee.nouveau.is_none());
        assert_eq!(traitee.apres, (80, 40));
    }

    #[test]
    fn img_8_le_transparent_ne_deborde_pas_en_reduisant() {
        // Un disque rouge, sur du vert transparent que personne ne doit voir.
        let pixels = RgbaImage::from_fn(300, 300, |x, y| {
            let loin = x.abs_diff(150).pow(2) + y.abs_diff(150).pow(2) > 10_000;
            Rgba(if loin {
                [0, 255, 0, 0]
            } else {
                [255, 0, 0, 255]
            })
        });
        let reduite = reduire(&pixels, (100, 100));
        let vert = reduite.pixels().filter(|p| p.0[3] > 0 && p.0[1] > 0);
        assert_eq!(vert.count(), 0);
    }

    #[test]
    fn qua_2_une_image_abimee_reste_telle_quelle() {
        let entiere = en_png(&photo(90, 190));
        for contenu in [&entiere[..entiere.len() / 2], &entiere[..20], b"GIF89a"] {
            let traitee = traiter(contenu, &reglages());
            assert!(traitee.nouveau.is_none());
            assert_eq!(traitee.sort, Sort::Abimee);
        }
        // Un PNG de quelques octets qui prétend faire 60000 × 60000 pixels.
        let mut piege = entiere;
        piege[16..24].copy_from_slice(&[0, 0, 0xea, 0x60, 0, 0, 0xea, 0x60]);
        assert_eq!(traiter(&piege, &reglages()).sort, Sort::Abimee);
        assert_eq!(traiter(b"du texte", &reglages()).sort, Sort::Juste);
    }

    #[test]
    fn img_6_et_7_le_meme_fichier_donne_toujours_le_meme_resultat() {
        let contenu = en_png(&photo(300, 300));
        let un = traiter(&contenu, &reglages()).nouveau;
        assert_eq!(un, traiter(&contenu, &reglages()).nouveau);
    }
}
