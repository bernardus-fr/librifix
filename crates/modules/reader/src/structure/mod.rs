//! La structure du livre : quels fichiers, quelles parties, dans quel ordre, avec quels titres.
//!
//! - les fichiers : `fichiers`, `dossiers`, `noms`, et `decoupe` pour un fichier de plusieurs
//!   chapitres ;
//! - leur ordre : `ordre`, `divisions`, puis `sommaire` et `croisement` si l'auteur a écrit une
//!   table des matières ;
//! - le contenu d'un chapitre : `titre`, `blocs`, et `analyse` pour les habitudes de l'auteur.

pub mod analyse;
pub mod blocs;
pub mod croisement;
pub mod decoupe;
pub mod divisions;
pub mod dossiers;
pub mod fichiers;
pub mod noms;
pub mod ordre;
pub mod sommaire;
pub mod titre;
