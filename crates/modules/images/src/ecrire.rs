//! Écrire une image en JPEG ou en PNG, aussi légère que possible.
//!
//! Le JPEG perd un peu de détail, le PNG n'en perd aucun. Choisir entre les deux est le travail
//! de `traiter`.

use std::borrow::Cow;
use std::collections::BTreeMap;

use image::RgbaImage;
use jpeg_encoder::{ColorType as CouleurJpeg, Encoder as EncodeurJpeg, SamplingFactor};
use png::{BitDepth, ColorType, Compression, Encoder as EncodeurPng, Filter, Info};

use crate::lire::Image;

/// Écrit un JPEG. Ce format n'a pas de transparence : le fond devient blanc, comme une page.
///
/// Rend `None` si l'image est trop grande pour ce format.
pub fn jpeg(image: &Image, qualite: u8) -> Option<Vec<u8>> {
    let largeur = u16::try_from(image.pixels.width()).ok()?;
    let hauteur = u16::try_from(image.pixels.height()).ok()?;
    let sur_blanc = |couleur: u8, opacite: u8| {
        let (couleur, opacite) = (u32::from(couleur), u32::from(opacite));
        let melange = (couleur * opacite + 255 * (255 - opacite) + 127) / 255;
        u8::try_from(melange).unwrap_or(u8::MAX)
    };
    let en_gris = peut_etre_grise(image);
    let mut octets = Vec::new();
    for pixel in image.pixels.pixels() {
        let [r, v, b, opacite] = pixel.0;
        octets.push(sur_blanc(r, opacite));
        if !en_gris {
            octets.extend([sur_blanc(v, opacite), sur_blanc(b, opacite)]);
        }
    }
    let mut ecrit = Vec::new();
    let mut encodeur = EncodeurJpeg::new(&mut ecrit, qualite);
    // L'œil voit mal les détails de couleur : en garder un sur quatre ne se remarque pas.
    encodeur.set_sampling_factor(SamplingFactor::F_2_2);
    encodeur.set_optimized_huffman_tables(true);
    if let Some(profil) = image.profil.as_ref().filter(|_| en_gris == image.grise) {
        encodeur.add_icc_profile(profil).ok()?;
    }
    let couleur = if en_gris {
        CouleurJpeg::Luma
    } else {
        CouleurJpeg::Rgb
    };
    encodeur.encode(&octets, largeur, hauteur, couleur).ok()?;
    Some(ecrit)
}

/// Le temps à passer sur un PNG.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Effort {
    /// Pour se faire une idée de son poids.
    Rapide,
    /// Pour le livre.
    Soigne,
}

/// Écrit un PNG, sous la forme la plus légère qui garde chaque pixel : en gris, avec une palette
/// de 256 couleurs au plus, ou en entier.
pub fn png(image: &Image, effort: Effort) -> Option<Vec<u8>> {
    let pixels = &image.pixels;
    let mut infos = Info::with_size(pixels.width(), pixels.height());
    let mut filtre = Filter::Adaptive;
    let octets;
    let opaque = est_opaque(pixels);
    let en_gris = opaque && peut_etre_grise(image);
    if en_gris {
        // Du noir et blanc tient sur 1 bit, et 16 gris sur 4.
        let tous = |pas: u8| pixels.pixels().all(|p| p.0[0] % pas == 0);
        let (bits, pas) = [(1, 255), (2, 85), (4, 17)]
            .into_iter()
            .find(|(_, pas)| tous(*pas))
            .unwrap_or((8, 1));
        infos.color_type = ColorType::Grayscale;
        infos.bit_depth = profondeur(bits);
        octets = serrer(pixels, bits, |pixel| pixel[0] / pas);
    } else if let Some(palette) = palette(pixels) {
        let bits = match palette.len() {
            0..=2 => 1,
            3..=4 => 2,
            5..=16 => 4,
            _ => 8,
        };
        infos.color_type = ColorType::Indexed;
        infos.bit_depth = profondeur(bits);
        let couleurs = palette.keys().flat_map(|[_, r, v, b]| [*r, *v, *b]);
        infos.palette = Some(Cow::Owned(couleurs.collect()));
        // Les couleurs transparentes sont les premières : les autres n'ont rien à dire.
        let opacites = palette.keys().map(|couleur| couleur[0]);
        let opacites: Vec<u8> = opacites.take_while(|opacite| *opacite < 255).collect();
        infos.trns = (!opacites.is_empty()).then_some(Cow::Owned(opacites));
        // Un filtre compare des nuances voisines : entre des numéros, il n'aide pas.
        filtre = Filter::NoFilter;
        octets = serrer(pixels, bits, |[r, v, b, a]| {
            palette.get(&[a, r, v, b]).copied().unwrap_or(0)
        });
    } else if opaque {
        infos.color_type = ColorType::Rgb;
        let rvb = pixels.pixels().flat_map(|p| [p.0[0], p.0[1], p.0[2]]);
        octets = rvb.collect();
    } else {
        infos.color_type = ColorType::Rgba;
        octets = pixels.as_raw().clone();
    }
    let profil = image.profil.as_ref().filter(|_| en_gris == image.grise);
    infos.icc_profile = profil.map(|profil| Cow::Borrowed(profil.as_slice()));

    let mut ecrit = Vec::new();
    let mut encodeur = EncodeurPng::with_info(&mut ecrit, infos).ok()?;
    encodeur.set_compression(match effort {
        Effort::Rapide => Compression::Fast,
        Effort::Soigne => Compression::High,
    });
    encodeur.set_filter(filtre);
    let mut ecrivain = encodeur.write_header().ok()?;
    ecrivain.write_image_data(&octets).ok()?;
    ecrivain.finish().ok()?;
    Some(ecrit)
}

/// Dit si tous les pixels cachent entièrement le fond.
pub fn est_opaque(pixels: &RgbaImage) -> bool {
    pixels.pixels().all(|pixel| pixel.0[3] == 255)
}

/// Dit si une image n'a que des gris.
pub fn est_grise(pixels: &RgbaImage) -> bool {
    pixels
        .pixels()
        .all(|p| p.0[0] == p.0[1] && p.0[1] == p.0[2])
}

/// Dit si une image peut s'écrire en gris. Un profil de couleurs l'interdit : il ne vaudrait
/// plus rien.
fn peut_etre_grise(image: &Image) -> bool {
    (image.grise || image.profil.is_none()) && est_grise(&image.pixels)
}

/// Relève les couleurs d'une image avec leur numéro, l'opacité d'abord. `None` s'il y en a plus
/// de 256. Leur ordre ne dépend que d'elles : le même livre donne le même fichier.
fn palette(pixels: &RgbaImage) -> Option<BTreeMap<[u8; 4], u8>> {
    let mut couleurs = BTreeMap::new();
    for pixel in pixels.pixels() {
        let [r, v, b, a] = pixel.0;
        couleurs.insert([a, r, v, b], 0);
        if couleurs.len() > 256 {
            return None;
        }
    }
    for (numero, place) in (0..=u8::MAX).zip(couleurs.values_mut()) {
        *place = numero;
    }
    Some(couleurs)
}

fn profondeur(bits: u8) -> BitDepth {
    match bits {
        1 => BitDepth::One,
        2 => BitDepth::Two,
        4 => BitDepth::Four,
        _ => BitDepth::Eight,
    }
}

/// Range plusieurs pixels dans chaque octet, de gauche à droite. Chaque ligne commence un nouvel
/// octet, comme le veut le PNG.
fn serrer(pixels: &RgbaImage, bits: u8, valeur: impl Fn([u8; 4]) -> u8) -> Vec<u8> {
    let par_octet = usize::from(8 / bits);
    let mut octets = Vec::new();
    for ligne in pixels.rows() {
        let valeurs: Vec<u8> = ligne.map(|pixel| valeur(pixel.0)).collect();
        for groupe in valeurs.chunks(par_octet) {
            let mut octet = 0_u8;
            for (rang, valeur) in (1..).zip(groupe) {
                octet |= valeur << (8 - bits * rang);
            }
            octets.push(octet);
        }
    }
    octets
}

#[cfg(test)]
mod tests {
    use image::Rgba;

    use super::*;

    /// Une image de 5 × 3 pixels, une taille qui ne remplit aucun octet.
    fn image(couleur: impl Fn(u32) -> [u8; 4]) -> Image {
        Image {
            pixels: RgbaImage::from_fn(5, 3, |x, y| Rgba(couleur(x + 5 * y))),
            profil: None,
            grise: false,
        }
    }

    #[test]
    fn img_8_un_png_garde_chaque_pixel_sous_toutes_ses_formes() {
        let octet = |n: u32| u8::try_from(n % 256).unwrap();
        let gris = |n| [n, n, n, 255];
        let cas = [
            (image(|n| gris(octet(n % 2 * 255))), "Grayscale One"),
            (image(|n| gris(octet(n % 4 * 85))), "Grayscale Two"),
            (image(|n| gris(octet(n * 17))), "Grayscale Four"),
            (image(|n| gris(octet(n))), "Grayscale Eight"),
            (image(|n| [255, 0, octet(n % 2), 255]), "Indexed One"),
            (
                image(|n| [9, octet(n % 3), 0, octet(n % 2 * 255)]),
                "Indexed Four",
            ),
        ];
        for (image, attendu) in cas {
            let ecrit = png(&image, Effort::Soigne).unwrap();
            let infos = png::Decoder::new(std::io::Cursor::new(&ecrit));
            let lecteur = infos.read_info().unwrap();
            let infos = lecteur.info();
            let forme = format!("{:?} {:?}", infos.color_type, infos.bit_depth);
            assert_eq!(forme, attendu);
            let relue = image::load_from_memory(&ecrit).unwrap().into_rgba8();
            assert_eq!(relue, image.pixels, "{attendu}");
        }
        // Plus de 256 couleurs, opaques ou non.
        for opacite in [255, 100] {
            let grande = Image {
                pixels: RgbaImage::from_fn(300, 2, |x, y| {
                    Rgba([octet(x), octet(x / 256), octet(y), opacite])
                }),
                ..image(|_| [0; 4])
            };
            let relue = image::load_from_memory(&png(&grande, Effort::Soigne).unwrap()).unwrap();
            assert_eq!(relue.into_rgba8(), grande.pixels);
        }
    }

    #[test]
    fn img_8_un_jpeg_met_du_blanc_sous_la_transparence() {
        let ecrit = jpeg(&image(|_| [0, 0, 0, 0]), 90).unwrap();
        let relue = image::load_from_memory(&ecrit).unwrap().into_rgb8();
        assert!(relue.pixels().all(|p| p.0.iter().all(|c| *c > 250)));
    }
}
