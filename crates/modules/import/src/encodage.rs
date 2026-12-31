//! Trouver l'encodage d'un fichier de texte et le convertir (TXT-1, TXT-2).
//!
//! Rien n'est jamais remplacé par des `?` : un fichier qu'on ne sait pas lire est refusé.

use encoding_rs::{Encoding, UTF_8, UTF_16BE, UTF_16LE, WINDOWS_1250, WINDOWS_1252};

/// Les langues d'Europe centrale, dont les vieux fichiers sont en Windows-1250.
const EUROPE_CENTRALE: [&str; 8] = ["bs", "cs", "hr", "hu", "pl", "ro", "sk", "sl"];

/// Un texte converti.
pub struct Texte {
    /// Le texte, sans marque BOM.
    pub texte: String,
    /// Le nom de l'encodage s'il a été deviné, donc s'il peut être faux.
    pub devine: Option<&'static str>,
    /// Combien de signes ont été réparés, comme l'apostrophe de Windows.
    pub repares: usize,
}

/// Rend l'ancien encodage à essayer pour cette langue, comme `fr` ou `pl-PL`.
pub fn ancien_encodage(langue: Option<&str>) -> &'static Encoding {
    let langue = langue.unwrap_or_default().to_lowercase();
    let principale = langue.split(['-', '_']).next().unwrap_or_default();
    if EUROPE_CENTRALE.contains(&principale) {
        WINDOWS_1250
    } else {
        WINDOWS_1252
    }
}

/// Convertit le contenu d'un fichier. Rend `None` s'il est illisible.
pub fn decoder(octets: &[u8], ancien: &'static Encoding) -> Option<Texte> {
    if let Some((encodage, taille)) = Encoding::for_bom(octets) {
        return convertir_unicode(&octets[taille..], encodage, ancien);
    }
    if let Some(texte) = convertir_unicode(octets, UTF_8, ancien) {
        return Some(texte);
    }
    // De l'UTF-8 abîmé se lirait aussi en Windows-1252, mais avec « Ã© » au lieu de « é ».
    if est_utf8_abime(octets) {
        return None;
    }
    let texte = convertir(octets, ancien)?;
    Some(Texte {
        texte,
        devine: Some(ancien.name()),
        repares: 0,
    })
}

fn convertir(octets: &[u8], encodage: &'static Encoding) -> Option<String> {
    let texte = encodage.decode_without_bom_handling_and_without_replacement(octets)?;
    est_du_texte(&texte, false).then(|| texte.into_owned())
}

/// Convertit de l'Unicode, et répare les signes mal copiés d'un ancien fichier.
fn convertir_unicode(
    octets: &[u8],
    encodage: &'static Encoding,
    ancien: &'static Encoding,
) -> Option<Texte> {
    let texte = encodage.decode_without_bom_handling_and_without_replacement(octets)?;
    let mut repares = 0;
    let texte: String = texte
        .chars()
        .map(|c| match signe_mal_copie(c, ancien) {
            Some(signe) => {
                repares += 1;
                signe
            }
            None => c,
        })
        .collect();
    let utf16 = encodage == UTF_16LE || encodage == UTF_16BE;
    est_du_texte(&texte, utf16).then_some(Texte {
        texte,
        devine: None,
        repares,
    })
}

/// Rend l'apostrophe, le tiret ou le guillemet que ce caractère de contrôle devait être.
///
/// Un logiciel qui croit lire du Latin-1 transforme l'octet 0x92 de Windows, une apostrophe, en
/// U+0092, qui n'est pas du texte. L'octet est resté le même : l'ancien encodage le retrouve.
fn signe_mal_copie(c: char, ancien: &'static Encoding) -> Option<char> {
    let octet = u8::try_from(c)
        .ok()
        .filter(|octet| (0x80..=0x9f).contains(octet))?;
    let signe = ancien
        .decode_without_bom_handling(&[octet])
        .0
        .chars()
        .next()?;
    (!signe.is_control()).then_some(signe)
}

/// Refuse ce qui contient des octets nuls, trop de caractères de contrôle, ou un octet qui
/// n'existe pas dans l'encodage.
fn est_du_texte(texte: &str, utf16: bool) -> bool {
    let mut total = 0_usize;
    let mut controles = 0_usize;
    for c in texte.chars() {
        total += 1;
        match c {
            '\t' | '\n' | '\r' | '\u{c}' => {}
            '\0' if !utf16 => return false,
            // `encoding_rs` rend ces caractères pour un octet que Windows-1252 n'utilise pas.
            '\u{80}'..='\u{9f}' => return false,
            c if c.is_control() => controles += 1,
            _ => {}
        }
    }
    // Au plus 1 % : un vieux fichier peut garder un caractère de contrôle isolé.
    controles * 100 <= total
}

/// Vrai si les lettres accentuées sont surtout écrites en UTF-8, malgré des octets faux.
fn est_utf8_abime(octets: &[u8]) -> bool {
    let mut justes = 0;
    let mut faux = 0;
    for morceau in octets.utf8_chunks() {
        justes += morceau.valid().chars().filter(|c| !c.is_ascii()).count();
        faux += usize::from(!morceau.invalid().is_empty());
    }
    justes > faux
}

#[cfg(test)]
mod tests {
    use super::*;

    const PHRASE: &str = "Été à l'école : cœur, « garçon », 3 €";

    fn lire(octets: &[u8], langue: &str) -> Option<(String, Option<&'static str>)> {
        decoder(octets, ancien_encodage(Some(langue))).map(|lu| (lu.texte, lu.devine))
    }

    fn utf16(texte: &str, octets: fn(u16) -> [u8; 2]) -> Vec<u8> {
        format!("\u{feff}{texte}")
            .encode_utf16()
            .flat_map(octets)
            .collect()
    }

    #[test]
    fn txt_1_un_encodage_sur_n_est_pas_signale() {
        let attendu = Some((PHRASE.to_string(), None));
        assert_eq!(lire(PHRASE.as_bytes(), "fr"), attendu);
        assert_eq!(lire(format!("\u{feff}{PHRASE}").as_bytes(), "fr"), attendu);
        assert_eq!(lire(&utf16(PHRASE, u16::to_le_bytes), "fr"), attendu);
        assert_eq!(lire(&utf16(PHRASE, u16::to_be_bytes), "fr"), attendu);
    }

    #[test]
    fn txt_1_un_vieil_encodage_est_devine_selon_la_langue() {
        let (octets, _, _) = WINDOWS_1252.encode(PHRASE);
        let attendu = Some((PHRASE.to_string(), Some("windows-1252")));
        assert_eq!(lire(&octets, "fr"), attendu);

        let polonais = "Zażółć gęślą jaźń";
        let (octets, _, _) = WINDOWS_1250.encode(polonais);
        let attendu = Some((polonais.to_string(), Some("windows-1250")));
        assert_eq!(lire(&octets, "pl-PL"), attendu);
    }

    #[test]
    fn txt_15_les_signes_mal_copies_sont_repares() {
        let texte = "L\u{92}été \u{96} c\u{9c}ur\u{85}";
        let lu = decoder(texte.as_bytes(), WINDOWS_1252).unwrap();
        assert_eq!(lu.texte, "L’été – cœur…");
        assert_eq!((lu.devine, lu.repares), (None, 4));
        let lu = decoder(&utf16(texte, u16::to_le_bytes), WINDOWS_1252).unwrap();
        assert_eq!(lu.texte, "L’été – cœur…");
        // Celui-ci ne correspond à aucun signe : le fichier reste illisible.
        assert!(decoder("a\u{81}".as_bytes(), WINDOWS_1252).is_none());
    }

    #[test]
    fn txt_2_un_fichier_illisible_est_refuse() {
        assert_eq!(lire(b"abc\0def", "fr"), None, "octet nul");
        // Un seul suffit, même dans un long texte.
        let mut inexistant = vec![b'a'; 1000];
        inexistant.push(0x81);
        assert_eq!(lire(&inexistant, "fr"), None, "octet inexistant");
        assert_eq!(lire(b"\x01\x02\x03abc", "fr"), None, "contrôles");
        assert_eq!(lire(b"\xff\xfe\x00\xd8a\0", "fr"), None, "UTF-16 mal formé");
        let mut abime = PHRASE.as_bytes().to_vec();
        abime.push(0xc3);
        assert_eq!(lire(&abime, "fr"), None, "UTF-8 abîmé");
    }

    #[test]
    fn txt_2_un_caractere_de_controle_isole_est_accepte() {
        let texte = format!("{}\u{1}", "a".repeat(200));
        assert_eq!(lire(texte.as_bytes(), "fr"), Some((texte, None)));
    }
}
