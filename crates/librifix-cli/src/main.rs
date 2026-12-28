//! La commande `librifix` : elle appelle le core et affiche ses réponses.
//!
//! Aucune règle sur les livres ici : leur place est dans le core ou dans un module.

fn main() {
    println!("librifix {}", librifix_core::version());
}
