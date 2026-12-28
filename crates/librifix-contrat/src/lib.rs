//! Le langage commun de Librifix : le livre, le texte brut, les signalements
//! et les messages échangés avec les modules.
//!
//! Ce crate décrit, il ne travaille pas : il ne lance aucun module et ne connaît
//! aucun autre crate du projet. Il est encore vide, son contenu arrive à l'étape 1.

// Une erreur remonte par `Result`, elle n'arrête jamais le programme (QUA-2).
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
// Seule l'interface parle à l'utilisateur.
#![deny(clippy::print_stdout, clippy::print_stderr)]
