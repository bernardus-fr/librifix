//! Écrire les pages : le texte, les notes, la couverture et la page de garde.

use std::io;

use librifix_contrat::livre::{Bloc, Cible, Contenu, Image, Partie, SortePartie, Texte};
use librifix_contrat::signalement::Signalement;

use crate::paquet;
use crate::plan::{Genre, NoteEcrite, Page, Plan, sans_appels, toutes};
use crate::xml::{Attributs, Ecrivain};

/// Les espaces de noms d'une page.
const XHTML: &str = "http://www.w3.org/1999/xhtml";
const EPUB: &str = "http://www.idpf.org/2007/ops";
/// Le signe du retour au texte. Le second caractère demande un signe simple : sans lui,
/// certaines liseuses montrent une image colorée.
const RETOUR: &str = "↩\u{fe0e}";

/// Écrit une page entière.
pub fn ecrire(page: &Page, plan: &Plan) -> io::Result<Vec<u8>> {
    let mut e = Ecrivain::new(Some("html"));
    let attributs = [
        ("xmlns", XHTML),
        ("xmlns:epub", EPUB),
        ("lang", plan.langue),
        ("xml:lang", plan.langue),
    ];
    e.ouvrir("html", &attributs);
    e.ouvrir("head", &[]);
    // Un titre vide est interdit, et ne dirait rien à qui écoute le livre.
    let titre = if page.titre.trim().is_empty() {
        "–"
    } else {
        &page.titre
    };
    e.simple("title", &[], titre);
    let style = [
        ("rel", "stylesheet"),
        ("type", "text/css"),
        ("href", "../Styles/book.css"),
    ];
    e.vide("link", &style);
    e.fermer("head");
    e.ouvrir("body", &[]);
    let mut ecriture = Ecriture {
        e,
        plan,
        page: &page.fichier,
        images: 0,
        apres_un_appel: false,
    };
    match page.genre {
        Genre::Couverture(image) => ecriture.couverture(image),
        Genre::Garde => ecriture.garde(),
        Genre::Table => paquet::table(&mut ecriture.e, page, plan),
        Genre::Partie(partie) => ecriture.partie(partie, &page.titre),
        Genre::Notes(partie) => ecriture.notes(partie),
    }
    let mut e = ecriture.e;
    e.fermer("body");
    e.fermer("html");
    e.finir()
}

struct Ecriture<'a> {
    e: Ecrivain,
    plan: &'a Plan<'a>,
    page: &'a str,
    /// Combien d'images dans cette page : elles sont à droite puis à gauche.
    images: usize,
    /// Vrai si un appel vient d'être écrit : « ¹ » puis « ² » se liraient « 12 ».
    apres_un_appel: bool,
}

impl Ecriture<'_> {
    fn couverture(&mut self, image: &str) {
        self.e
            .ouvrir("section", &[("class", "cover"), ("epub:type", "cover")]);
        if let Some(image) = self.plan.images.trouver(image) {
            let source = format!("../Images/{}", image.nom);
            let alt = self.plan.mots.dire("cover");
            self.e.vide("img", &[("src", &source), ("alt", &alt)]);
        } else {
            // L'image était illisible, et c'est signalé : la page ne reste pas vide.
            let titre = self.plan.livre.metadonnees.titre.as_deref();
            self.e.simple("h1", &[], titre.unwrap_or("–"));
        }
        self.e.fermer("section");
    }

    fn garde(&mut self) {
        let livre = &self.plan.livre.metadonnees;
        let attributs = [("class", "title-page"), ("epub:type", "titlepage")];
        self.e.ouvrir("section", &attributs);
        for auteur in &livre.auteurs {
            self.e.simple("p", &[("class", "author")], auteur);
        }
        self.e
            .simple("h1", &[], livre.titre.as_deref().unwrap_or("–"));
        if let Some(sous_titre) = &livre.sous_titre {
            self.e.simple("p", &[("class", "subtitle")], sous_titre);
        }
        if let Some(serie) = &livre.serie {
            let volume = serie.volume.map(|v| format!(" – {v}")).unwrap_or_default();
            let texte = format!("{}{volume}", serie.nom);
            self.e.simple("p", &[("class", "series")], &texte);
        }
        if let Some(editeur) = &livre.editeur {
            self.e.simple("p", &[("class", "publisher")], editeur);
        }
        self.e.fermer("section");
    }

    fn partie(&mut self, partie: &Partie, titre: &str) {
        let (sens, role) = sens(&partie.genre.sorte);
        let quatrieme = partie.genre.sorte == SortePartie::QuatriemeDeCouverture;
        let mut attributs = Vec::new();
        attributs.extend(classe(partie).map(|classe| ("class", classe)));
        attributs.extend(sens.map(|sens| ("epub:type", sens)));
        attributs.extend(role.map(|role| ("role", role)));
        if partie.titre.is_empty() {
            // Sans titre à l'écran, une lecture vocale dit au moins où l'on est.
            attributs.push(("aria-label", titre));
        }
        self.e.ouvrir("section", &attributs);
        if !partie.titre.is_empty() {
            self.textes_en_bloc("h1", &[], &partie.titre);
        }
        if !partie.sous_titre.is_empty() {
            self.textes_en_bloc("p", &[("class", "subtitle")], &partie.sous_titre);
        }
        self.blocs(&partie.blocs, quatrieme);
        self.e.fermer("section");
    }

    fn notes(&mut self, partie: &Partie) {
        let attributs = [
            ("class", "notes"),
            ("epub:type", "footnotes"),
            ("role", "doc-endnotes"),
        ];
        self.e.ouvrir("section", &attributs);
        if partie.titre_notes.is_empty() {
            self.e.simple("h1", &[], &self.plan.mots.dire("notes"));
        } else {
            self.textes_en_bloc("h1", &[], &partie.titre_notes);
        }
        let de = crate::plan::titre_de(partie, self.plan.mots);
        self.e.simple("p", &[("class", "chapter-title")], &de);
        for note in self.plan.notes.get(self.page).into_iter().flatten() {
            self.note(note);
        }
        self.e.fermer("section");
    }

    /// Écrit une note : son numéro devant sa première ligne, ses retours après la dernière.
    fn note(&mut self, note: &NoteEcrite) {
        let mut attributs = vec![("epub:type", "footnote"), ("role", "doc-footnote")];
        attributs.extend(note.citee.then_some(("id", note.ancre.as_str())));
        self.e.ouvrir("aside", &attributs);
        let blocs = &note.note.blocs;
        let est_un_paragraphe =
            |bloc: Option<&Bloc>| matches!(bloc.map(|b| &b.contenu), Some(Contenu::Paragraphe(_)));
        if !est_un_paragraphe(blocs.first()) {
            let seule = blocs.is_empty();
            self.commencer("p", &[]);
            self.numero(note);
            if seule {
                self.retours(note);
            }
            self.e.fin("p");
        }
        for (rang, bloc) in blocs.iter().enumerate() {
            let Contenu::Paragraphe(paragraphe) = &bloc.contenu else {
                self.blocs(std::slice::from_ref(bloc), false);
                continue;
            };
            self.commencer("p", &self.attributs_de(bloc));
            if rang == 0 {
                self.numero(note);
            }
            self.textes(&paragraphe.textes);
            if rang + 1 == blocs.len() {
                self.retours(note);
            }
            self.e.fin("p");
        }
        if !blocs.is_empty() && !est_un_paragraphe(blocs.last()) && !note.retours.is_empty() {
            self.commencer("p", &[]);
            self.retours(note);
            self.e.fin("p");
        }
        self.e.fermer("aside");
    }

    fn numero(&mut self, note: &NoteEcrite) {
        self.e.debut("span", &[("class", "note-number")]);
        self.e.texte(&format!("{}. ", note.numero));
        self.e.fin("span");
    }

    /// Écrit `↩`, ou `↩a ↩b` si la note est appelée plusieurs fois (EPB-4).
    fn retours(&mut self, note: &NoteEcrite) {
        for (rang, retour) in note.retours.iter().enumerate() {
            let vers = retour.depuis(self.page);
            let attributs = [
                ("class", "note-back"),
                ("role", "doc-backlink"),
                ("href", vers.as_str()),
            ];
            self.e.debut("a", &attributs);
            let lettre = if note.retours.len() > 1 {
                en_lettres(rang)
            } else {
                String::new()
            };
            self.e.texte(&format!(" {RETOUR}{lettre}"));
            self.e.fin("a");
        }
    }

    fn blocs(&mut self, blocs: &[Bloc], pleine_page: bool) {
        for bloc in blocs {
            let attributs = self.attributs_de(bloc);
            match &bloc.contenu {
                Contenu::Paragraphe(p) => self.textes_en_bloc("p", &attributs, &p.textes),
                Contenu::Intertitre(titre) => {
                    let nom = format!("h{}", titre.niveau.clamp(2, 6));
                    self.textes_en_bloc(&nom, &attributs, &titre.textes);
                }
                Contenu::Separateur(_) => self.e.vide("hr", &attributs),
                Contenu::Image(image) => self.image(image, attributs, pleine_page),
                // `simplifier` a remplacé les autres sortes, et `controle` le vérifierait.
                _ => {}
            }
        }
    }

    /// Rend l'`id` d'un bloc, si quelque chose y mène (EPB-10).
    fn attributs_de<'b>(&self, bloc: &Bloc) -> Vec<(&'b str, &'b str)>
    where
        Self: 'b,
    {
        let ancre = self.plan.ancres.get(bloc.id.as_str());
        ancre
            .map(|ancre| ("id", ancre.as_str()))
            .into_iter()
            .collect()
    }

    fn image(&mut self, image: &Image, attributs: Vec<(&str, &str)>, pleine_page: bool) {
        let fichier = self.plan.images.trouver(&image.fichier);
        if fichier.is_some() {
            self.images += 1;
        }
        let cote = if self.images % 2 == 1 {
            "image-right"
        } else {
            "image-left"
        };
        let classe = match self.plan.options.image_layout.as_str() {
            _ if pleine_page || fichier.is_none() => None,
            "center" => None,
            _ => Some(("class", cote)),
        };
        let mut tous = Vec::from_iter(classe);
        tous.extend(attributs);
        if fichier.is_none() && image.legende.is_empty() {
            return;
        }
        self.e.ouvrir("figure", &tous);
        if let Some(fichier) = fichier {
            let source = format!("../Images/{}", fichier.nom);
            let alt = match (&image.description, self.plan.options.default_alt.as_str()) {
                (Some(description), _) => description.clone(),
                (None, "none") => String::new(),
                (None, "caption") => sans_appels(&image.legende),
                (None, texte) => texte.to_string(),
            };
            self.e.vide("img", &[("src", &source), ("alt", &alt)]);
        }
        if !image.legende.is_empty() {
            self.textes_en_bloc("figcaption", &[], &image.legende);
        }
        self.e.fermer("figure");
    }

    fn commencer(&mut self, nom: &str, attributs: Attributs) {
        // `ligne` ferme l'élément elle-même : ici, le contenu a besoin de `self`.
        self.e.commencer_ligne(nom, attributs);
        self.apres_un_appel = false;
    }

    fn textes_en_bloc(&mut self, nom: &str, attributs: Attributs, textes: &[Texte]) {
        self.commencer(nom, attributs);
        self.textes(textes);
        self.e.fin(nom);
    }

    fn textes(&mut self, textes: &[Texte]) {
        for (rang, texte) in textes.iter().enumerate() {
            match texte {
                Texte::Brut(brut)
                    if commence_par_un_appel(&textes[rang + 1..])
                        && brut.texte.ends_with([' ', '\t']) =>
                {
                    // Sans cela, l'appel pourrait se retrouver seul au début d'une ligne (EPB-29).
                    self.apres_un_appel = false;
                    self.e.texte(brut.texte.trim_end_matches([' ', '\t']));
                    self.e.texte("\u{a0}");
                }
                _ => self.texte(texte),
            }
        }
    }

    fn texte(&mut self, texte: &Texte) {
        let colle = std::mem::take(&mut self.apres_un_appel);
        match texte {
            Texte::Brut(brut) => self.e.texte(&brut.texte),
            Texte::Italique(g) => self.entourer("em", &[], &g.textes),
            Texte::Gras(g) => self.entourer("strong", &[], &g.textes),
            Texte::Exposant(g) => self.entourer("sup", &[], &g.textes),
            Texte::Indice(g) => self.entourer("sub", &[], &g.textes),
            Texte::RetourLigne(_) => self.e.vide_ici("br", &[]),
            Texte::Etranger(etranger) => {
                let langue = etranger.langue.as_str();
                let attributs = [("lang", langue), ("xml:lang", langue)];
                self.entourer("span", &attributs, &etranger.textes);
            }
            Texte::Lien(lien) => {
                let vers = match &lien.cible {
                    Cible::Adresse(adresse) => Some(adresse.trim().replace(' ', "%20")),
                    Cible::Endroit(id) => self.plan.adresse(id, self.page),
                };
                match vers.filter(|vers| !vers.is_empty()) {
                    Some(vers) => self.entourer("a", &[("href", &vers)], &lien.textes),
                    // Un lien cassé est déjà signalé par le core : son texte reste (LIV-20).
                    None => self.textes(&lien.textes),
                }
            }
            Texte::AppelNote(_) => self.appel(colle),
            Texte::Inconnu(_) => {}
        }
    }

    fn entourer(&mut self, nom: &str, attributs: Attributs, textes: &[Texte]) {
        self.e.debut(nom, attributs);
        self.textes(textes);
        self.e.fin(nom);
    }

    fn appel(&mut self, colle: bool) {
        let Some(appel) = self.plan.prochain_appel(self.page) else {
            return;
        };
        if colle {
            self.e.debut("sup", &[("class", "note-separator")]);
            self.e.texte(", ");
            self.e.fin("sup");
        }
        let vers = appel.vers.depuis(self.page);
        let mut attributs = vec![
            ("class", "note-ref"),
            ("epub:type", "noteref"),
            ("role", "doc-noteref"),
            ("href", vers.as_str()),
        ];
        attributs.extend(appel.ancre.as_deref().map(|ancre| ("id", ancre)));
        // `<sup>` et pas seulement du CSS : une vieille liseuse le comprend aussi.
        self.e.debut("sup", &[]);
        self.e.debut("a", &attributs);
        self.e.texte(&appel.numero);
        self.e.fin("a");
        self.e.fin("sup");
        self.apres_un_appel = true;
    }
}

/// Dit si un appel de note est la première chose écrite, même dans un style.
fn commence_par_un_appel(textes: &[Texte]) -> bool {
    match textes.first() {
        Some(Texte::AppelNote(_)) => true,
        Some(Texte::Italique(g) | Texte::Gras(g) | Texte::Exposant(g) | Texte::Indice(g)) => {
            commence_par_un_appel(&g.textes)
        }
        _ => false,
    }
}

/// Rend a, b... z, aa, ab... comme les colonnes d'un tableur.
fn en_lettres(rang: usize) -> String {
    let lettre = char::from(b'a' + u8::try_from(rang % 26).unwrap_or(0));
    match rang / 26 {
        0 => lettre.to_string(),
        avant => format!("{}{lettre}", en_lettres(avant - 1)),
    }
}

/// Rend la classe d'une partie, si sa mise en page est particulière. Les autres suivent la
/// règle générale et n'en ont pas besoin (EPB-30).
fn classe(partie: &Partie) -> Option<&'static str> {
    Some(match partie.genre.sorte {
        SortePartie::Division => "part",
        SortePartie::Dedicace => "dedication",
        SortePartie::Epigraphe => "epigraph",
        SortePartie::MentionsLegales => "copyright",
        SortePartie::AcheveDImprimer => "colophon",
        SortePartie::PageDeGarde => "title-page",
        SortePartie::QuatriemeDeCouverture => "cover",
        _ => return None,
    })
}

/// Rend le sens d'une partie, pour les liseuses (`epub:type`) et les lecteurs d'écran (`role`).
fn sens(sorte: &SortePartie) -> (Option<&'static str>, Option<&'static str>) {
    let (sens, role) = match sorte {
        SortePartie::PageDeGarde => ("titlepage", None),
        SortePartie::MentionsLegales => ("copyright-page", None),
        SortePartie::Dedicace => ("dedication", Some("doc-dedication")),
        SortePartie::Epigraphe => ("epigraph", Some("doc-epigraph")),
        SortePartie::Preface => ("preface", Some("doc-preface")),
        SortePartie::AvantPropos => ("foreword", Some("doc-foreword")),
        SortePartie::Introduction => ("introduction", Some("doc-introduction")),
        SortePartie::Prologue => ("prologue", Some("doc-prologue")),
        SortePartie::Division => ("part", Some("doc-part")),
        SortePartie::Chapitre => ("chapter", Some("doc-chapter")),
        SortePartie::Epilogue => ("epilogue", Some("doc-epilogue")),
        SortePartie::Conclusion => ("conclusion", Some("doc-conclusion")),
        SortePartie::Postface => ("afterword", Some("doc-afterword")),
        SortePartie::Annexe => ("appendix", Some("doc-appendix")),
        SortePartie::Remerciements => ("acknowledgments", Some("doc-acknowledgments")),
        SortePartie::AcheveDImprimer => ("colophon", Some("doc-colophon")),
        // `glossary`, `index` et `bibliography` promettent une structure que ces textes n'ont
        // pas forcément : ne rien dire vaut mieux que dire faux.
        _ => return (None, None),
    };
    (Some(sens), role)
}

/// Donne en une fois la liste des images sans vraie description (EPB-17).
pub fn sans_description(plan: &Plan) -> Option<Signalement> {
    let mut noms: Vec<&str> = Vec::new();
    for partie in toutes(&plan.livre.parties) {
        let des_notes = partie.notes.iter().flat_map(|note| &note.blocs);
        for bloc in partie.blocs.iter().chain(des_notes) {
            if let Contenu::Image(image) = &bloc.contenu
                && image.description.is_none()
                && plan.images.trouver(&image.fichier).is_some()
                && !noms.contains(&image.fichier.as_str())
            {
                noms.push(&image.fichier);
            }
        }
    }
    let signalement = Signalement::info("images-without-description")
        .avec("count", noms.len())
        .avec("names", noms.join(", "));
    (!noms.is_empty()).then_some(signalement)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn epb_4_les_retours_vont_plus_loin_que_z() {
        let lettres = [0, 25, 26, 27, 701, 702].map(en_lettres);
        assert_eq!(lettres, ["a", "z", "aa", "ab", "zz", "aaa"]);
    }
}
