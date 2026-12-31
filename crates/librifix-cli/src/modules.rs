//! La liste des modules internes. Le core n'en connaît aucun : la commande les lui donne.

use librifix_contrat::module::Module;
use librifix_epub::Epub;
use librifix_images::Images;
use librifix_import::Import;
use librifix_reader::Reader;

/// Rend tous les modules internes.
pub fn internes() -> Vec<Box<dyn Module>> {
    vec![
        Box::new(Import),
        Box::new(Reader),
        Box::new(Images),
        Box::new(Epub),
    ]
}
