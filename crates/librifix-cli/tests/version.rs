//! Lance la vraie commande `librifix`, comme le ferait un utilisateur.

use std::process::Command;

#[test]
fn la_commande_affiche_sa_version() {
    let sortie = Command::new(env!("CARGO_BIN_EXE_librifix"))
        .output()
        .expect("la commande librifix doit pouvoir être lancée");

    assert!(sortie.status.success());
    assert_eq!(
        String::from_utf8_lossy(&sortie.stdout),
        "librifix 2.0.0-dev\n"
    );
}
