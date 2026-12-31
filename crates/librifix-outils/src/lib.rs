//! La bibliothèque maison : de petits outils dont le core et les modules ont besoin.
//!
//! Un outil entre ici s'il sert à au moins deux crates, et s'il ne sait rien des livres ni des
//! conventions. Ce que dit une convention est dans `librifix-motifs`, et la forme d'un livre
//! dans `librifix-contrat`.

// Une erreur remonte par `Result`, elle n'arrête jamais le programme (QUA-2).
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
// Seule l'interface parle à l'utilisateur.
#![deny(clippy::print_stdout, clippy::print_stderr)]

pub mod chemins;
pub mod disque;
pub mod espaces;
pub mod proche;
