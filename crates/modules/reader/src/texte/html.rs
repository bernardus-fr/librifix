//! Le HTML dans un texte : ce qui est compris, et ce qui reste à signaler (TXT-6).

/// Reconnaît `<br>`, `<br/>` et `<br />`.
pub fn retour_html(texte: &str) -> Option<usize> {
    ["<br>", "<br/>", "<br />"]
        .into_iter()
        .find(|balise| texte.starts_with(balise))
        .map(str::len)
}

/// Lit un code comme `&amp;` ou `&#233;`.
pub fn caractere_html(texte: &str) -> Option<(char, usize)> {
    let longueur = code_html(texte)?;
    let code = &texte[1..longueur - 1];
    let caractere = match code {
        "amp" => '&',
        "lt" => '<',
        "gt" => '>',
        "quot" => '"',
        "apos" => '\'',
        "nbsp" => '\u{a0}',
        _ => {
            let numero = code.strip_prefix('#')?;
            let numero = match numero.strip_prefix(['x', 'X']) {
                Some(hexa) => u32::from_str_radix(hexa, 16).ok()?,
                None => numero.parse().ok()?,
            };
            char::from_u32(numero).filter(|c| !c.is_control())?
        }
    };
    Some((caractere, longueur))
}

/// Si le texte commence par un code HTML, rend sa longueur.
fn code_html(texte: &str) -> Option<usize> {
    let suite = texte.strip_prefix('&')?;
    let fin = suite.find(|c: char| !c.is_ascii_alphanumeric() && c != '#')?;
    // Le plus long code du HTML a 31 lettres. « R&D; » n'en est pas un, mais y ressemble :
    // un code a au moins deux signes.
    ((2..=31).contains(&fin) && suite[fin..].starts_with(';')).then_some(fin + 2)
}

/// Si le texte commence par une balise HTML, rend sa longueur.
pub fn balise_html(texte: &str) -> Option<usize> {
    let suite = texte.strip_prefix('<')?;
    let nom = suite.strip_prefix('/').unwrap_or(suite);
    if !nom.starts_with(|c: char| c.is_ascii_alphabetic()) {
        return None;
    }
    let fin = suite.find(['<', '>'])?;
    suite[fin..].starts_with('>').then_some(fin + 2)
}

/// Rend les balises et les codes HTML restés dans un texte (TXT-6).
pub fn restes_html(texte: &str) -> Vec<&str> {
    let mut restes = Vec::new();
    let mut i = 0;
    while let Some(saut) = texte[i..].find(['<', '&']) {
        i += saut;
        let reste = &texte[i..];
        match balise_html(reste).or_else(|| code_html(reste)) {
            Some(longueur) => {
                restes.push(&reste[..longueur]);
                i += longueur;
            }
            None => i += 1,
        }
    }
    restes
}
