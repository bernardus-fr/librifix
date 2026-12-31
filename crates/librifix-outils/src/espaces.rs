//! Les espaces qu'on ne distingue pas à l'œil.

/// Dit si un caractère est une espace à l'intérieur d'une phrase : ordinaire, tabulation,
/// insécable, ou insécable fine, comme avant un « ; » bien imprimé.
pub fn est_une_espace(c: char) -> bool {
    matches!(c, ' ' | '\t' | '\u{a0}' | '\u{202f}')
}

/// Les mêmes espaces, pour une expression régulière : une ou plusieurs.
pub const ESPACES: &str = r"[ \t\u{a0}\u{202f}]+";
