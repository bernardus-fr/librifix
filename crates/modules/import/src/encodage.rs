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
        let texte = convertir(&octets[taille..], encodage)?;
        return Some(Texte {
            texte,
            devine: None,
        });
    }
    if let Some(texte) = convertir(octets, UTF_8) {
        return Some(Texte {
            texte,
            devine: None,
        });
    }
    // De l'UTF-8 abîmé se lirait aussi en Windows-1252, mais avec « Ã© » au lieu de « é ».
    if est_utf8_abime(octets) {
        return None;
    }
    let texte = convertir(octets, ancien)?;
    Some(Texte {
        texte,
        devine: Some(ancien.name()),
    })
}

fn convertir(octets: &[u8], encodage: &'static Encoding) -> Option<String> {
    let texte = encodage.decode_without_bom_handling_and_without_replacement(octets)?;
    let utf16 = encodage == UTF_16LE || encodage == UTF_16BE;
    est_du_texte(&texte, utf16).then(|| texte.into_owned())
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
