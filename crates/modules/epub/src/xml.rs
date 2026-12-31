//! Écrire du XML lisible : un élément de bloc par ligne, indenté (EPB-12).
//!
//! Le texte d'un paragraphe et ses balises restent sur une seule ligne : une indentation au
//! milieu d'une phrase y ajouterait une espace visible (EPB-13).

use std::io;

use quick_xml::Writer;
use quick_xml::escape::partial_escape;
use quick_xml::events::{BytesDecl, BytesEnd, BytesStart, BytesText, Event};

/// Des attributs : `[("class", "author")]`.
pub type Attributs<'a> = &'a [(&'a str, &'a str)];

/// Un document en cours d'écriture.
pub struct Ecrivain {
    xml: Writer<Vec<u8>>,
    niveau: usize,
    /// La première erreur. La garder évite un `?` à chaque balise : elle est rendue à la fin.
    erreur: Option<io::Error>,
}

impl Ecrivain {
    /// Commence un document. `doctype` est celui de ce qui suit, comme `html`.
    pub fn new(doctype: Option<&str>) -> Self {
        let mut ecrivain = Self {
            xml: Writer::new(Vec::new()),
            niveau: 0,
            erreur: None,
        };
        let declaration = BytesDecl::new("1.0", Some("UTF-8"), None);
        ecrivain.ecrire(Event::Decl(declaration));
        if let Some(doctype) = doctype {
            ecrivain.a_la_ligne();
            ecrivain.ecrire(Event::DocType(BytesText::from_escaped(doctype)));
        }
        ecrivain
    }

    fn ecrire(&mut self, evenement: Event) {
        if self.erreur.is_none()
            && let Err(cause) = self.xml.write_event(evenement)
        {
            self.erreur = Some(cause);
        }
    }

    fn a_la_ligne(&mut self) {
        let retrait = format!("\n{}", "  ".repeat(self.niveau));
        self.ecrire(Event::Text(BytesText::from_escaped(retrait)));
    }

    /// Ouvre un élément qui en contient d'autres, chacun sur sa ligne.
    pub fn ouvrir(&mut self, nom: &str, attributs: Attributs) {
        self.a_la_ligne();
        self.debut(nom, attributs);
        self.niveau += 1;
    }

    /// Ferme un élément ouvert avec [`Ecrivain::ouvrir`].
    pub fn fermer(&mut self, nom: &str) {
        self.niveau = self.niveau.saturating_sub(1);
        self.a_la_ligne();
        self.fin(nom);
    }

    /// Écrit un élément et tout son contenu sur une seule ligne.
    pub fn ligne(&mut self, nom: &str, attributs: Attributs, contenu: impl FnOnce(&mut Self)) {
        self.commencer_ligne(nom, attributs);
        contenu(self);
        self.fin(nom);
    }

    /// Commence une telle ligne. [`Ecrivain::fin`] la termine.
    pub fn commencer_ligne(&mut self, nom: &str, attributs: Attributs) {
        self.a_la_ligne();
        self.debut(nom, attributs);
    }

    /// Écrit un élément qui ne contient que du texte, sur sa ligne.
    pub fn simple(&mut self, nom: &str, attributs: Attributs, texte: &str) {
        self.ligne(nom, attributs, |e| e.texte(texte));
    }

    /// Écrit un lien seul sur sa ligne.
    pub fn simple_lien(&mut self, vers: &str, texte: &str) {
        self.simple("a", &[("href", vers)], texte);
    }

    /// Écrit un élément vide, sur sa ligne.
    pub fn vide(&mut self, nom: &str, attributs: Attributs) {
        self.a_la_ligne();
        self.vide_ici(nom, attributs);
    }

    /// Ouvre un élément au milieu d'une phrase.
    pub fn debut(&mut self, nom: &str, attributs: Attributs) {
        let debut = BytesStart::new(nom).with_attributes(attributs.iter().copied());
        self.ecrire(Event::Start(debut));
    }

    /// Ferme un élément au milieu d'une phrase.
    pub fn fin(&mut self, nom: &str) {
        self.ecrire(Event::End(BytesEnd::new(nom)));
    }

    /// Écrit un élément vide au milieu d'une phrase, comme `<br/>`.
    pub fn vide_ici(&mut self, nom: &str, attributs: Attributs) {
        let vide = BytesStart::new(nom).with_attributes(attributs.iter().copied());
        self.ecrire(Event::Empty(vide));
    }

    /// Écrit du texte. Seuls `&`, `<` et `>` sont remplacés : une apostrophe reste lisible.
    pub fn texte(&mut self, texte: &str) {
        let permis = texte.replace(est_interdit, "");
        let protege = partial_escape(permis.as_str());
        self.ecrire(Event::Text(BytesText::from_escaped(protege)));
    }

    /// Rend le document. Échoue si une écriture a échoué.
    pub fn finir(mut self) -> io::Result<Vec<u8>> {
        self.ecrire(Event::Text(BytesText::from_escaped("\n")));
        match self.erreur {
            Some(cause) => Err(cause),
            None => Ok(self.xml.into_inner()),
        }
    }
}

/// Dit si un caractère est interdit dans du XML.
pub fn est_interdit(c: char) -> bool {
    c.is_control() && !matches!(c, '\t' | '\n' | '\r' | '\u{7f}'..='\u{9f}')
        || matches!(c, '\u{fffe}' | '\u{ffff}')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn epb_12_et_13_les_blocs_sont_indentes_et_les_phrases_entieres() {
        let mut e = Ecrivain::new(Some("html"));
        e.ouvrir("body", &[("class", "a \"b\"")]);
        e.ligne("p", &[], |e| {
            e.texte("L'été, R&D <et> ");
            e.debut("em", &[]);
            e.texte(" suite\u{1}");
            e.fin("em");
            e.vide_ici("br", &[]);
        });
        e.vide("hr", &[]);
        e.fermer("body");
        let texte = String::from_utf8(e.finir().unwrap()).unwrap();
        let attendu = "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<!DOCTYPE html>\n\
             <body class=\"a &quot;b&quot;\">\n  <p>L'été, R&amp;D &lt;et&gt; <em> suite</em><br/></p>\n  \
             <hr/>\n</body>\n";
        assert_eq!(texte, attendu);
    }
}
