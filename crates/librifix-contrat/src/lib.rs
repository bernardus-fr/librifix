//! Le langage commun de Librifix : le livre, le texte brut, les signalements
//! et les messages échangés avec les modules.
//!
//! Ce crate décrit, il ne travaille pas : il ne lance aucun module et ne connaît
//! aucun autre crate du projet.

// Une erreur remonte par `Result`, elle n'arrête jamais le programme (QUA-2).
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
// Seule l'interface parle à l'utilisateur.
#![deny(clippy::print_stdout, clippy::print_stderr)]

pub mod fiche;
pub mod identifiants;
pub mod liens;
pub mod livre;
pub mod matiere;
pub mod module;
pub mod signalement;
pub mod texte_brut;
pub mod versions;
