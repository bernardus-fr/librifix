//! Les fichiers techniques : `content.opf`, les deux tables, et ce qui est copié tel quel.

use std::env;
use std::io;
use std::time::{SystemTime, UNIX_EPOCH};

use librifix_contrat::livre::{Contributeur, Metadonnees};
use sha2::{Digest, Sha256};

use crate::Fichier;
use crate::plan::{Entree, Genre, Page, Plan};
use crate::xml::Ecrivain;

/// Écrit tout ce qui n'est pas une page.
pub fn ecrire(plan: &Plan) -> io::Result<Vec<Fichier>> {
    let identifiant = identifiant(&plan.livre.metadonnees);
    let fichier = |chemin: &str, contenu: Vec<u8>| Fichier {
        chemin: chemin.to_string(),
        contenu,
    };
    let mut fichiers = vec![
        fichier("META-INF/container.xml", conteneur()?),
        fichier("OEBPS/content.opf", opf(plan, &identifiant)?),
        fichier("OEBPS/toc.ncx", ncx(plan, &identifiant)?),
        fichier(
            "OEBPS/Styles/book.css",
            include_bytes!("../styles/book.css").to_vec(),
        ),
    ];
    for image in plan.images.toutes() {
        let chemin = format!("OEBPS/Images/{}", image.nom);
        fichiers.push(fichier(&chemin, image.contenu.clone()));
    }
    Ok(fichiers)
}

fn conteneur() -> io::Result<Vec<u8>> {
    let mut e = Ecrivain::new(None);
    let attributs = [
        ("version", "1.0"),
        ("xmlns", "urn:oasis:names:tc:opendocument:xmlns:container"),
    ];
    e.ouvrir("container", &attributs);
    e.ouvrir("rootfiles", &[]);
    let racine = [
        ("full-path", "OEBPS/content.opf"),
        ("media-type", "application/oebps-package+xml"),
    ];
    e.vide("rootfile", &racine);
    e.fermer("rootfiles");
    e.fermer("container");
    e.finir()
}

/// Rend l'identifiant du livre : celui de l'utilisateur, son ISBN, ou un calcul qui donne
/// toujours le même pour le même titre, le même auteur et la même langue (EPB-7).
fn identifiant(livre: &Metadonnees) -> String {
    if let Some(identifiant) = &livre.identifiant {
        return identifiant.trim().to_string();
    }
    if let Some(isbn) = &livre.isbn {
        return urn_isbn(isbn);
    }
    let texte = format!("{:?} {:?} {:?}", livre.titre, livre.auteurs, livre.langue);
    let mut octets: Vec<u8> = Sha256::digest(texte).iter().take(16).copied().collect();
    // La version 8 d'un UUID est celle dont le contenu est choisi librement.
    octets[6] = octets[6] & 0x0f | 0x80;
    octets[8] = octets[8] & 0x3f | 0x80;
    let hexa: String = octets.iter().map(|octet| format!("{octet:02x}")).collect();
    let morceaux = [
        &hexa[..8],
        &hexa[8..12],
        &hexa[12..16],
        &hexa[16..20],
        &hexa[20..],
    ];
    format!("urn:uuid:{}", morceaux.join("-"))
}

fn urn_isbn(isbn: &str) -> String {
    let chiffres: String = isbn.chars().filter(|c| c.is_ascii_alphanumeric()).collect();
    format!("urn:isbn:{}", chiffres.to_uppercase())
}

/// Écrit la carte d'identité de l'epub : ce qu'on sait du livre, ses fichiers, leur ordre.
fn opf(plan: &Plan, identifiant: &str) -> io::Result<Vec<u8>> {
    let mut e = Ecrivain::new(None);
    let attributs = [
        ("xmlns", "http://www.idpf.org/2007/opf"),
        ("version", "3.0"),
        ("unique-identifier", "book-id"),
        ("xml:lang", plan.langue),
    ];
    e.ouvrir("package", &attributs);
    metadonnees(&mut e, plan, identifiant);

    e.ouvrir("manifest", &[]);
    let mut declarer = |id: &str, vers: &str, sorte: &str, propriete: Option<&str>| {
        let mut attributs = vec![("id", id), ("href", vers), ("media-type", sorte)];
        attributs.extend(propriete.map(|propriete| ("properties", propriete)));
        e.vide("item", &attributs);
    };
    declarer("ncx", "toc.ncx", "application/x-dtbncx+xml", None);
    declarer("style", "Styles/book.css", "text/css", None);
    for page in &plan.pages {
        let vers = format!("Text/{}", page.fichier);
        let propriete = (page.genre == Genre::Table).then_some("nav");
        declarer(id(page), &vers, "application/xhtml+xml", propriete);
    }
    let couverture = plan.livre.couverture.as_deref();
    let couverture = couverture.and_then(|nom| plan.images.trouver(nom));
    for image in plan.images.toutes() {
        let vers = format!("Images/{}", image.nom);
        let propriete = (Some(image) == couverture).then_some("cover-image");
        declarer(&id_d_image(&image.nom), &vers, image.sorte, propriete);
    }
    e.fermer("manifest");

    e.ouvrir("spine", &[("toc", "ncx")]);
    for page in &plan.pages {
        e.vide("itemref", &[("idref", id(page))]);
    }
    e.fermer("spine");

    // Les liseuses EPUB 3 ont mieux dans `nav.xhtml`, les anciennes n'ont que ceci (EPB-1).
    e.ouvrir("guide", &[]);
    for (sorte, _, page) in reperes(plan) {
        let vers = format!("Text/{}", page.fichier);
        let attributs = [("type", sorte), ("title", &page.titre), ("href", &vers)];
        e.vide("reference", &attributs);
    }
    e.fermer("guide");
    e.fermer("package");
    e.finir()
}

/// Rend l'identifiant d'une page dans l'opf : son nom sans extension.
fn id<'a>(page: &'a Page) -> &'a str {
    page.fichier.trim_end_matches(".xhtml")
}

/// Un identifiant XML ne commence pas par un chiffre, et une image peut s'appeler `nav.jpg`.
fn id_d_image(nom: &str) -> String {
    format!("img-{nom}")
}

fn metadonnees(e: &mut Ecrivain, plan: &Plan, identifiant: &str) {
    let livre = &plan.livre.metadonnees;
    e.ouvrir(
        "metadata",
        &[("xmlns:dc", "http://purl.org/dc/elements/1.1/")],
    );
    e.simple("dc:identifier", &[("id", "book-id")], identifiant);
    if let Some(isbn) = livre.isbn.as_deref().map(urn_isbn)
        && isbn != identifiant
    {
        e.simple("dc:identifier", &[], &isbn);
    }
    e.simple(
        "dc:title",
        &[("id", "title")],
        livre.titre.as_deref().unwrap_or("–"),
    );
    preciser(e, "title", "title-type", None, "main");
    if let Some(sous_titre) = &livre.sous_titre {
        e.simple("dc:title", &[("id", "subtitle")], sous_titre);
        preciser(e, "subtitle", "title-type", None, "subtitle");
    }
    let marc = Some("marc:relators");
    for (rang, auteur) in livre.auteurs.iter().enumerate() {
        let nom = format!("author-{}", rang + 1);
        e.simple("dc:creator", &[("id", &nom)], auteur);
        preciser(e, &nom, "role", marc, "aut");
        preciser(e, &nom, "display-seq", None, &(rang + 1).to_string());
    }
    for (rang, Contributeur { nom, role, .. }) in livre.contributeurs.iter().enumerate() {
        let id = format!("contributor-{}", rang + 1);
        e.simple("dc:contributor", &[("id", &id)], nom);
        match role.as_deref().map(|role| (role, code_du_role(role))) {
            Some((_, Some(code))) => preciser(e, &id, "role", marc, code),
            Some((role, None)) => preciser(e, &id, "role", None, role),
            None => {}
        }
    }
    e.simple("dc:language", &[], plan.langue);
    for (nom, valeur) in [
        ("dc:publisher", &livre.editeur),
        ("dc:date", &livre.date),
        ("dc:description", &livre.description),
        ("dc:rights", &livre.droits),
        ("dc:source", &livre.source),
    ] {
        if let Some(valeur) = valeur {
            e.simple(nom, &[], valeur);
        }
    }
    for sujet in &livre.sujets {
        e.simple("dc:subject", &[], sujet);
    }
    if let Some(serie) = &livre.serie {
        let attributs = [("property", "belongs-to-collection"), ("id", "series")];
        e.simple("meta", &attributs, &serie.nom);
        preciser(e, "series", "collection-type", None, "series");
        if let Some(volume) = serie.volume {
            preciser(e, "series", "group-position", None, &volume.to_string());
        }
    }
    let mut dire = |propriete: &str, valeur: &str| {
        e.simple("meta", &[("property", propriete)], valeur);
    };
    dire("dcterms:modified", &maintenant());
    accessibilite(plan, &mut dire);
    // Pour les liseuses EPUB 2, qui cherchent la couverture ainsi.
    let couverture = plan.livre.couverture.as_deref();
    if let Some(image) = couverture.and_then(|nom| plan.images.trouver(nom)) {
        let id = id_d_image(&image.nom);
        e.vide("meta", &[("name", "cover"), ("content", &id)]);
    }
    e.fermer("metadata");
}

/// Précise une métadonnée déjà écrite, désignée par son identifiant.
fn preciser(e: &mut Ecrivain, id: &str, propriete: &str, scheme: Option<&str>, valeur: &str) {
    let cible = format!("#{id}");
    let mut attributs = vec![("refines", cible.as_str()), ("property", propriete)];
    attributs.extend(scheme.map(|scheme| ("scheme", scheme)));
    e.simple("meta", &attributs, valeur);
}

/// Déclare ce qu'une personne qui ne voit pas peut attendre du livre, sans rien promettre de
/// faux.
fn accessibilite(plan: &Plan, dire: &mut impl FnMut(&str, &str)) {
    dire("schema:accessMode", "textual");
    let images = plan.images.nombre() > 0;
    if images {
        dire("schema:accessMode", "visual");
    } else {
        // Avec des images, il faudrait être sûr que chacune est décrite.
        dire("schema:accessModeSufficient", "textual");
    }
    dire("schema:accessibilityFeature", "tableOfContents");
    dire("schema:accessibilityFeature", "readingOrder");
    dire("schema:accessibilityFeature", "structuralNavigation");
    // Un GIF peut clignoter, et rien ici ne le regarde.
    let hasard = if images { "unknown" } else { "none" };
    dire("schema:accessibilityHazard", hasard);
}

/// Rend le code officiel d'un rôle courant, tel que les bibliothèques l'écrivent.
fn code_du_role(role: &str) -> Option<&'static str> {
    let connus = [
        ("translator", "trl"),
        ("illustrator", "ill"),
        ("editor", "edt"),
        ("author", "aut"),
        ("photographer", "pht"),
        ("cover designer", "cov"),
        ("narrator", "nrt"),
        ("proofreader", "pfr"),
        ("author of introduction", "aui"),
        ("author of afterword", "aft"),
        ("compiler", "com"),
        ("contributor", "ctb"),
    ];
    let role = role.trim().to_lowercase();
    let trouve = connus
        .iter()
        .find(|(nom, code)| role == *nom || role == *code);
    trouve.map(|(_, code)| *code)
}

/// Rend l'heure actuelle, comme `2026-12-31T10:00:00Z`.
///
/// `SOURCE_DATE_EPOCH` la remplace : c'est la façon habituelle de fabriquer deux fois
/// exactement le même fichier (EPB-8).
fn maintenant() -> String {
    let imposee = env::var("SOURCE_DATE_EPOCH");
    let imposee = imposee.ok().and_then(|texte| texte.parse::<u64>().ok());
    let secondes = imposee.unwrap_or_else(|| {
        let depuis = SystemTime::now().duration_since(UNIX_EPOCH);
        depuis.map_or(0, |duree| duree.as_secs())
    });
    en_date(secondes)
}

fn en_date(secondes: u64) -> String {
    let bissextile = |a: u64| a % 4 == 0 && (a % 100 != 0 || a % 400 == 0);
    let mut jours = secondes / 86_400;
    let mut annee = 1970;
    while jours >= if bissextile(annee) { 366 } else { 365 } {
        jours -= if bissextile(annee) { 366 } else { 365 };
        annee += 1;
    }
    let fevrier = if bissextile(annee) { 29 } else { 28 };
    let mut mois = 1;
    for longueur in [31, fevrier, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31] {
        if jours < longueur {
            break;
        }
        jours -= longueur;
        mois += 1;
    }
    let (heure, reste) = (secondes / 3600 % 24, secondes % 3600);
    let (minute, seconde) = (reste / 60, reste % 60);
    format!(
        "{annee:04}-{mois:02}-{:02}T{heure:02}:{minute:02}:{seconde:02}Z",
        jours + 1
    )
}

/// Rend les pages importantes : leur nom dans `guide`, leur nom dans `nav.xhtml`, et la page.
fn reperes<'a>(plan: &'a Plan<'a>) -> Vec<(&'static str, &'static str, &'a Page<'a>)> {
    let mut reperes = Vec::new();
    for page in &plan.pages {
        match page.genre {
            Genre::Couverture(_) => reperes.push(("cover", "cover", page)),
            Genre::Garde => reperes.push(("title-page", "titlepage", page)),
            Genre::Table => reperes.push(("toc", "toc", page)),
            Genre::Partie(_) | Genre::Notes(_) => {}
        }
    }
    if let Some(page) = plan.debut_du_texte() {
        reperes.push(("text", "bodymatter", page));
    }
    reperes
}

/// Écrit la table des matières, à l'intérieur de sa page.
pub fn table(e: &mut Ecrivain, page: &Page, plan: &Plan) {
    let attributs = [
        ("class", "toc"),
        ("epub:type", "toc"),
        ("role", "doc-toc"),
        ("id", "toc"),
    ];
    e.ouvrir("nav", &attributs);
    e.simple("h1", &[], &page.titre);
    if plan.table.is_empty() {
        // Une table vide est interdite : elle mène au moins à elle-même.
        let seule = Entree {
            titre: page.titre.clone(),
            cible: page.fichier.clone(),
            dedans: Vec::new(),
        };
        entrees(e, &[seule]);
    } else {
        entrees(e, &plan.table);
    }
    e.fermer("nav");
    // Cachés : ils servent aux boutons de la liseuse, pas à la lecture.
    e.ouvrir("nav", &[("epub:type", "landmarks"), ("hidden", "hidden")]);
    e.ouvrir("ol", &[]);
    for (_, sens, repere) in reperes(plan) {
        let vers = [("epub:type", sens), ("href", repere.fichier.as_str())];
        e.ligne("li", &[], |e| {
            e.debut("a", &vers);
            e.texte(if repere.titre.trim().is_empty() {
                "–"
            } else {
                &repere.titre
            });
            e.fin("a");
        });
    }
    e.fermer("ol");
    e.fermer("nav");
}

fn entrees(e: &mut Ecrivain, liste: &[Entree]) {
    e.ouvrir("ol", &[]);
    for entree in liste {
        let lien = |e: &mut Ecrivain| {
            e.debut("a", &[("href", entree.cible.as_str())]);
            e.texte(&entree.titre);
            e.fin("a");
        };
        if entree.dedans.is_empty() {
            e.ligne("li", &[], lien);
        } else {
            e.ouvrir("li", &[]);
            e.simple_lien(&entree.cible, &entree.titre);
            entrees(e, &entree.dedans);
            e.fermer("li");
        }
    }
    e.fermer("ol");
}

/// Écrit la même table pour les liseuses EPUB 2 (EPB-25).
fn ncx(plan: &Plan, identifiant: &str) -> io::Result<Vec<u8>> {
    fn profondeur(entrees: &[Entree]) -> usize {
        let dedans = entrees.iter().map(|entree| 1 + profondeur(&entree.dedans));
        dedans.max().unwrap_or(0)
    }
    fn points(e: &mut Ecrivain, entrees: &[Entree], rang: &mut usize) {
        for entree in entrees {
            *rang += 1;
            let (id, ordre) = (format!("nav-{rang}"), rang.to_string());
            e.ouvrir("navPoint", &[("id", &id), ("playOrder", &ordre)]);
            e.ouvrir("navLabel", &[]);
            e.simple("text", &[], &entree.titre);
            e.fermer("navLabel");
            let vers = format!("Text/{}", entree.cible);
            e.vide("content", &[("src", &vers)]);
            points(e, &entree.dedans, rang);
            e.fermer("navPoint");
        }
    }
    let mut e = Ecrivain::new(None);
    let attributs = [
        ("xmlns", "http://www.daisy.org/z3986/2005/ncx/"),
        ("version", "2005-1"),
        ("xml:lang", plan.langue),
    ];
    e.ouvrir("ncx", &attributs);
    e.ouvrir("head", &[]);
    let niveaux = profondeur(&plan.table).max(1).to_string();
    for (nom, valeur) in [
        ("dtb:uid", identifiant),
        ("dtb:depth", &niveaux),
        ("dtb:totalPageCount", "0"),
        ("dtb:maxPageNumber", "0"),
    ] {
        e.vide("meta", &[("name", nom), ("content", valeur)]);
    }
    e.fermer("head");
    e.ouvrir("docTitle", &[]);
    let titre = plan.livre.metadonnees.titre.as_deref();
    e.simple("text", &[], titre.unwrap_or("–"));
    e.fermer("docTitle");
    e.ouvrir("navMap", &[]);
    if plan.table.is_empty() {
        let seule = Entree {
            titre: plan.mots.dire("table-of-contents"),
            cible: "nav.xhtml".to_string(),
            dedans: Vec::new(),
        };
        points(&mut e, &[seule], &mut 0);
    } else {
        points(&mut e, &plan.table, &mut 0);
    }
    e.fermer("navMap");
    e.fermer("ncx");
    e.finir()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn epb_7_l_identifiant_reste_le_meme() {
        let mut livre = Metadonnees {
            titre: Some("T".to_string()),
            ..Metadonnees::default()
        };
        let calcule = identifiant(&livre);
        assert!(
            calcule.starts_with("urn:uuid:") && calcule.len() == 45,
            "{calcule}"
        );
        assert_eq!(identifiant(&livre), calcule);
        livre.langue = Some("fr".to_string());
        assert_ne!(identifiant(&livre), calcule);
        livre.isbn = Some("978-0-00-000000-2".to_string());
        assert_eq!(identifiant(&livre), "urn:isbn:9780000000002");
        livre.identifiant = Some(" abc ".to_string());
        assert_eq!(identifiant(&livre), "abc");
    }

    #[test]
    fn les_dates_sont_justes() {
        assert_eq!(en_date(0), "1970-01-01T00:00:00Z");
        assert_eq!(en_date(951_782_399), "2000-02-28T23:59:59Z");
        assert_eq!(en_date(951_782_400), "2000-02-29T00:00:00Z");
        assert_eq!(en_date(1_798_718_401), "2026-12-31T12:00:01Z");
    }
}
