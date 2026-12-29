//! Régler les logs. Ils vont sur la sortie d'erreur, jamais avec les résultats (CMD-2).

use std::io;

use tracing::level_filters::LevelFilter;

use crate::arguments::Communes;

/// Prépare les logs, selon les options données.
pub fn preparer(communes: Communes) {
    let niveau = if communes.debug {
        LevelFilter::DEBUG
    } else if communes.verbose {
        LevelFilter::INFO
    } else if communes.quiet {
        LevelFilter::ERROR
    } else {
        LevelFilter::WARN
    };
    let journal = tracing_subscriber::fmt()
        .with_writer(io::stderr)
        .with_max_level(niveau)
        .with_target(false)
        .without_time()
        .finish();
    // Ne peut échouer que si les logs sont déjà réglés : on garde alors ce réglage.
    let _ = tracing::subscriber::set_global_default(journal);
}
