//! Le chef d'atelier de Librifix : le projet et ses réglages, la chaîne de modules,
//! le compte rendu.
//!
//! Ce crate ne parle à personne : il rend des résultats, et l'interface les affiche.
//! Il ne comprend ni les conventions, ni les textes, ni l'epub.

// Une erreur remonte par `Result`, elle n'arrête jamais le programme (QUA-2).
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
// Seule l'interface parle à l'utilisateur.
#![deny(clippy::print_stdout, clippy::print_stderr)]

/// Rend la version de Librifix, celle qui est écrite dans le `Cargo.toml` du projet.
///
/// ```
/// assert!(librifix_core::version().starts_with("2."));
/// ```
pub fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}
