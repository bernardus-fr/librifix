//! Ce qu'on sait du livre : son titre, ses auteurs, sa langue... (MET-1 à MET-10).
//!
//! Le terminal, la gui et la webui passent tous par ici : ils donnent des champs, le core les
//! contrôle et les garde. Dans un projet, c'est dans `librifix.toml`. Sans projet, c'est dans
//! une fiche rangée avec les données de Librifix, jamais dans le dossier de l'utilisateur.

use std::fs;
use std::path::{Path, PathBuf};

use librifix_contrat::identifiants::resumer;
use librifix_contrat::livre::Metadonnees;
use librifix_contrat::livre::Origine;
use librifix_contrat::signalement::Signalement;
use toml::{Table, Value};
use toml_edit::{Array, DocumentMut, Item, value};

use crate::ecriture;
use crate::erreur::Erreur;
use crate::preferences::Preferences;
use crate::projet::FICHIER;
use crate::reglages::fichiers::FichierReglages;
use crate::reglages::fusion::{inconnu, mauvais_type};

/// Les champs de `[book]`, pour proposer le bon en cas de faute de frappe.
const CHAMPS: [&str; 14] = [
    "title",
    "subtitle",
    "authors",
    "contributors",
    "language",
    "publisher",
    "date",
    "identifier",
    "isbn",
    "series",
    "subjects",
    "description",
    "rights",
    "source",
];
/// Ceux qui ont un sens pour tous les livres d'une personne (MET-5).
const COMMUNS: [&str; 4] = ["authors", "language", "publisher", "rights"];

/// Un champ donné par l'utilisateur : `("title", "Alan Turing")`. Un champ qui est une liste,
/// comme `authors`, se répète. Une valeur vide le retire.
pub type Champ = (String, String);

/// L'endroit où sont gardées les métadonnées d'un livre.
#[derive(Debug, Clone)]
pub struct Rangement {
    /// Le fichier, qu'il existe déjà ou non.
    pub fichier: PathBuf,
    /// Le dossier décrit, si ce fichier est une fiche et non un projet.
    dossier: Option<PathBuf>,
}

impl Rangement {
    /// Trouve l'endroit qui convient à un dossier. Rend `None` pour un simple dossier, si
    /// Librifix n'a nulle part où ranger ses données.
    pub fn de(dossier: &Path, preferences: &Preferences) -> Option<Self> {
        let projet = dossier.join(FICHIER);
        if projet.is_file() {
            return Some(Self {
                fichier: projet,
                dossier: None,
            });
        }
        let reel = fs::canonicalize(dossier).ok()?;
        let nom = format!("{}.toml", resumer(&reel.to_string_lossy()));
        Some(Self {
            fichier: preferences.donnees.as_ref()?.join("books").join(nom),
            dossier: Some(reel),
        })
    }

    /// Lit ce qui est déjà gardé. Rien n'est encore contrôlé.
    pub(crate) fn lire(&self) -> Result<Option<FichierReglages>, Erreur> {
        FichierReglages::lire(&self.fichier)
    }

    /// Garde ces champs, sans toucher au reste du fichier ni à ses commentaires.
    ///
    /// Échoue si un champ est mal écrit, ou si le fichier ne peut pas être écrit. Il est alors
    /// intact.
    pub fn enregistrer(&self, champs: &[Champ]) -> Result<(), Erreur> {
        let nouveaux = lire_champs(champs).map_err(Erreur::Configuration)?;
        lire_livre(&nouveaux).map_err(Erreur::Configuration)?;
        if nouveaux.table.is_empty() {
            return Ok(());
        }
        let ancien = match fs::read_to_string(&self.fichier) {
            Ok(toml) => toml,
            Err(cause) if cause.kind() == std::io::ErrorKind::NotFound => String::new(),
            Err(cause) => return Err(Erreur::fichier(&self.fichier, cause)),
        };
        let mut document: DocumentMut = ancien.parse().map_err(|cause: toml_edit::TomlError| {
            let defaut = Signalement::bloquant("invalid-toml").avec("detail", cause.message());
            let nom = self.fichier.display().to_string();
            Erreur::Configuration(vec![defaut.dans_fichier(&nom)])
        })?;
        if let Some(dossier) = &self.dossier {
            // Pour qu'une personne qui ouvre ce fichier sache de quel livre il parle.
            document["folder"] = value(dossier.to_string_lossy().into_owned());
        }
        if let Some(Value::Table(livre)) = nouveaux.table.get("book") {
            recopier(livre, &mut document["book"]);
        }
        let texte = document.to_string();
        // Relire évite de garder un fichier que le prochain lancement refuserait.
        let nom = self.fichier.display().to_string();
        let relu = FichierReglages::depuis_toml(&nom, &texte)
            .map_err(|defaut| Erreur::Configuration(vec![*defaut]))?;
        lire_livre(&relu).map_err(Erreur::Configuration)?;
        ecriture::ecrire_texte(&self.fichier, &texte)
    }
}

/// Écrit une table dans un document, champ par champ.
fn recopier(table: &Table, vers: &mut Item) {
    if !vers.is_table_like() {
        *vers = Item::Table(toml_edit::Table::new());
    }
    for (nom, valeur) in table {
        if est_vide(valeur) {
            if let Some(vers) = vers.as_table_like_mut() {
                vers.remove(nom);
            }
        } else if let Value::Table(dedans) = valeur {
            recopier(dedans, &mut vers[nom.as_str()]);
        } else {
            let place = &mut vers[nom.as_str()];
            let commentaire = place.as_value().map(|ancienne| ancienne.decor().clone());
            *place = en_document(valeur);
            if let (Some(commentaire), Some(nouvelle)) = (commentaire, place.as_value_mut()) {
                *nouvelle.decor_mut() = commentaire;
            }
        }
    }
}

fn en_document(valeur: &Value) -> Item {
    match valeur {
        Value::Integer(nombre) => value(*nombre),
        Value::Array(valeurs) => {
            let mut liste = Array::new();
            for valeur in valeurs {
                match valeur {
                    Value::Table(table) => {
                        let mut en_ligne = toml_edit::InlineTable::new();
                        for (nom, valeur) in table {
                            en_ligne.insert(nom, en_texte(valeur).into());
                        }
                        liste.push(en_ligne);
                    }
                    valeur => liste.push(en_texte(valeur)),
                }
            }
            value(liste)
        }
        valeur => value(en_texte(valeur)),
    }
}

fn en_texte(valeur: &Value) -> String {
    valeur
        .as_str()
        .map_or_else(|| valeur.to_string(), str::to_string)
}

/// Une valeur vide demande de retirer le champ.
fn est_vide(valeur: &Value) -> bool {
    match valeur {
        Value::String(texte) => texte.trim().is_empty(),
        Value::Array(valeurs) => valeurs.iter().all(est_vide),
        _ => false,
    }
}

/// Réunit les métadonnées, de la moins à la plus prioritaire (MET-4) : les préférences, ce qui
/// est gardé pour ce livre, puis la commande.
///
/// Échoue avec les défauts trouvés, chacun à sa place.
pub(crate) fn assembler(
    preferences: Option<&FichierReglages>,
    garde: Option<&FichierReglages>,
    commande: &[Champ],
) -> Result<Metadonnees, Vec<Signalement>> {
    let commande = lire_champs(commande)?;
    if let Some(fichier) = preferences
        && let Some(Value::Table(livre)) = fichier.table.get("book")
        && let Some(nom) = livre.keys().find(|nom| !COMMUNS.contains(&nom.as_str()))
    {
        let defaut = if CHAMPS.contains(&nom.as_str()) {
            Signalement::bloquant("not-in-preferences").avec("name", nom.as_str())
        } else {
            inconnu("unknown-setting", nom, COMMUNS)
        };
        return Err(vec![placer(fichier, &["book", nom], defaut)]);
    }
    let mut livre = Table::new();
    for fichier in [preferences, garde, Some(&commande)].into_iter().flatten() {
        lire_livre(fichier)?;
        if let Some(Value::Table(couche)) = fichier.table.get("book") {
            recouvrir(&mut livre, couche);
        }
    }
    retirer_vides(&mut livre);
    // Chaque couche est juste, mais une série peut avoir perdu son nom.
    livre
        .try_into()
        .map_err(|_| vec![mauvais_type("book.series.name", "text")])
}

fn recouvrir(dessous: &mut Table, dessus: &Table) {
    for (nom, valeur) in dessus {
        match (dessous.get_mut(nom), valeur) {
            (Some(Value::Table(dessous)), Value::Table(dessus)) => recouvrir(dessous, dessus),
            _ => {
                dessous.insert(nom.clone(), valeur.clone());
            }
        }
    }
}

fn retirer_vides(table: &mut Table) {
    for (_, valeur) in table.iter_mut() {
        if let Value::Table(dedans) = valeur {
            retirer_vides(dedans);
        }
    }
    table.retain(|_, valeur| {
        let table_vide = valeur.as_table().is_some_and(Table::is_empty);
        !est_vide(valeur) && !table_vide
    });
}

/// Range les champs de la commande dans une table `[book]`.
fn lire_champs(champs: &[Champ]) -> Result<FichierReglages, Vec<Signalement>> {
    let mut livre = Table::new();
    let mut defauts = Vec::new();
    for (nom, texte) in champs {
        let texte = texte.trim();
        let vide = || Value::String(String::new());
        let ajouter = |livre: &mut Table, valeur: Value| {
            let liste = livre
                .entry(nom.clone())
                .or_insert_with(|| Value::Array(vec![]));
            if let Value::Array(liste) = liste {
                liste.push(valeur);
            }
        };
        match nom.as_str() {
            "series" | "series.name" => {
                poser_dans_serie(&mut livre, "name", Value::String(texte.to_string()));
            }
            "series.volume" if texte.is_empty() => {
                poser_dans_serie(&mut livre, "volume", vide());
            }
            "series.volume" => match texte.parse::<u32>() {
                Ok(volume) => {
                    poser_dans_serie(&mut livre, "volume", Value::Integer(volume.into()));
                }
                Err(_) => defauts.push(mauvais_type(nom, "integer").dans_fichier("--meta")),
            },
            "authors" | "subjects" => ajouter(&mut livre, Value::String(texte.to_string())),
            "contributors" => ajouter(&mut livre, lire_contributeur(texte)),
            nom if CHAMPS.contains(&nom) => {
                livre.insert(nom.to_string(), Value::String(texte.to_string()));
            }
            nom => {
                let connus = CHAMPS.into_iter().chain(["series.name", "series.volume"]);
                defauts.push(inconnu("unknown-setting", nom, connus).dans_fichier("--meta"));
            }
        }
    }
    if !defauts.is_empty() {
        return Err(defauts);
    }
    let mut fichier = FichierReglages::a_cet_endroit(Origine {
        fichier: Some("--meta".to_string()),
        ..Origine::default()
    });
    if !livre.is_empty() {
        fichier
            .table
            .insert("book".to_string(), Value::Table(livre));
    }
    Ok(fichier)
}

fn poser_dans_serie(livre: &mut Table, nom: &str, valeur: Value) {
    let serie = livre
        .entry("series")
        .or_insert_with(|| Value::Table(Table::new()));
    if let Value::Table(serie) = serie {
        serie.insert(nom.to_string(), valeur);
    }
}

/// Lit « Anne Martin (translator) » : un nom, et un rôle facultatif.
fn lire_contributeur(texte: &str) -> Value {
    let coupe = texte.strip_suffix(')').and_then(|t| t.rsplit_once('('));
    let (nom, role) = coupe.map_or((texte, None), |(nom, role)| (nom.trim(), Some(role.trim())));
    if nom.is_empty() {
        return Value::String(String::new());
    }
    let mut personne = Table::new();
    personne.insert("name".to_string(), Value::String(nom.to_string()));
    if let Some(role) = role {
        personne.insert("role".to_string(), Value::String(role.to_string()));
    }
    Value::Table(personne)
}

fn placer(fichier: &FichierReglages, chemin: &[&str], defaut: Signalement) -> Signalement {
    let chemin: Vec<String> = chemin.iter().map(|nom| nom.to_string()).collect();
    Signalement {
        origine: fichier.origine(&chemin),
        ..defaut
    }
}

/// Contrôle la rubrique `[book]` d'un fichier : les noms, les formes et les valeurs (MET-6).
fn lire_livre(fichier: &FichierReglages) -> Result<(), Vec<Signalement>> {
    let table = match fichier.table.get("book") {
        None => return Ok(()),
        Some(Value::Table(table)) => table,
        Some(_) => {
            let defaut = mauvais_type("book", "table");
            return Err(vec![placer(fichier, &["book"], defaut)]);
        }
    };
    // Chaque champ est essayé seul : l'erreur peut ainsi nommer le bon, avec sa ligne.
    for (nom, valeur) in table {
        let ici = |defaut| Err(vec![placer(fichier, &["book", nom], defaut)]);
        if !CHAMPS.contains(&nom.as_str()) {
            return ici(inconnu("unknown-setting", nom, CHAMPS));
        }
        if est_vide(valeur) {
            continue;
        }
        let mut valeur = valeur.clone();
        if let Value::Table(serie) = &mut valeur {
            // La commande peut ne donner que le numéro du tome, ou retirer l'un des deux.
            retirer_vides(serie);
            serie
                .entry("name")
                .or_insert_with(|| Value::String("…".to_string()));
        }
        let seul = Table::from_iter([(nom.clone(), valeur)]);
        let lu: Metadonnees = match seul.try_into() {
            Ok(lu) => lu,
            Err(cause) => {
                let detail = cause.message().to_string();
                return ici(Signalement::bloquant("wrong-book-field")
                    .avec("name", nom.as_str())
                    .avec("detail", detail));
            }
        };
        let faux = |valeur: &Option<String>, juste: fn(&str) -> bool| {
            valeur.clone().filter(|valeur| !juste(valeur.trim()))
        };
        for (code, texte) in [
            ("wrong-book-language", faux(&lu.langue, est_une_langue)),
            ("wrong-book-date", faux(&lu.date, est_une_date)),
            ("wrong-book-isbn", faux(&lu.isbn, est_un_isbn)),
        ] {
            if let Some(texte) = texte {
                return ici(Signalement::bloquant(code).avec("text", texte));
            }
        }
    }
    Ok(())
}

/// Dit si un texte a la forme d'un code de langue : `fr`, `pt-BR`, `zh-Hant`.
fn est_une_langue(texte: &str) -> bool {
    let mut morceaux = texte.split('-');
    let premier = morceaux.next().unwrap_or_default();
    (2..=3).contains(&premier.len())
        && premier.chars().all(|c| c.is_ascii_alphabetic())
        && morceaux
            .all(|m| (2..=8).contains(&m.len()) && m.chars().all(|c| c.is_ascii_alphanumeric()))
}

/// Dit si une date s'écrit `2026`, `2026-12` ou `2026-12-27`, et existe.
fn est_une_date(texte: &str) -> bool {
    let morceaux: Vec<&str> = texte.split('-').collect();
    let nombre = |texte: &str, chiffres: usize| {
        let juste = texte.len() == chiffres && texte.chars().all(|c| c.is_ascii_digit());
        juste.then(|| texte.parse::<u32>().ok()).flatten()
    };
    let annee = nombre(morceaux[0], 4);
    let mois = morceaux.get(1).map(|m| nombre(m, 2));
    let jour = morceaux.get(2).map(|j| nombre(j, 2));
    let Some(annee) = annee.filter(|_| morceaux.len() <= 3) else {
        return false;
    };
    let bissextile = annee % 4 == 0 && (annee % 100 != 0 || annee % 400 == 0);
    let jours = |mois: u32| match mois {
        4 | 6 | 9 | 11 => 30,
        2 if bissextile => 29,
        2 => 28,
        _ => 31,
    };
    match (mois, jour) {
        (None, _) => true,
        (Some(Some(mois @ 1..=12)), None) => mois > 0,
        (Some(Some(mois @ 1..=12)), Some(Some(jour))) => (1..=jours(mois)).contains(&jour),
        _ => false,
    }
}

/// Dit si le dernier chiffre d'un ISBN correspond aux autres. Les tirets ne comptent pas.
fn est_un_isbn(texte: &str) -> bool {
    let signes: Vec<char> = texte.chars().filter(|c| !matches!(c, '-' | ' ')).collect();
    let chiffre = |(i, c): (usize, &char)| match c {
        'X' | 'x' if i == 9 && signes.len() == 10 => Some(10),
        c => c.to_digit(10),
    };
    let Some(chiffres) = signes
        .iter()
        .enumerate()
        .map(chiffre)
        .collect::<Option<Vec<u32>>>()
    else {
        return false;
    };
    let somme = |poids: fn(usize) -> u32| -> u32 {
        chiffres.iter().enumerate().map(|(i, n)| n * poids(i)).sum()
    };
    match chiffres.len() {
        10 => somme(|i| 10 - i as u32) % 11 == 0,
        13 => somme(|i| if i % 2 == 0 { 1 } else { 3 }) % 10 == 0,
        _ => false,
    }
}

/// Dit ce qui manque pour fabriquer un livre (MET-1).
pub(crate) fn manques(livre: &Metadonnees) -> Vec<Signalement> {
    let mut manques = Vec::new();
    if livre.titre.is_none() {
        manques.push(Signalement::bloquant("missing-title"));
    }
    if livre.langue.is_none() {
        manques.push(Signalement::bloquant("missing-language"));
    }
    manques
}

/// Complète les métadonnées que les sources contenaient déjà (LIV-12). Celles de l'utilisateur
/// l'emportent.
pub(crate) fn completer(
    des_sources: &Metadonnees,
    livre: &Metadonnees,
) -> Result<Metadonnees, serde_json::Error> {
    let mut valeur = serde_json::to_value(des_sources)?;
    if let (Some(dessous), serde_json::Value::Object(dessus)) =
        (valeur.as_object_mut(), serde_json::to_value(livre)?)
    {
        dessous.extend(dessus);
    }
    serde_json::from_value(valeur)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fichier(toml: &str) -> FichierReglages {
        FichierReglages::depuis_toml("librifix.toml", toml).unwrap()
    }

    fn champs(champs: &[(&str, &str)]) -> Vec<Champ> {
        let champs = champs.iter();
        champs
            .map(|(n, v)| (n.to_string(), v.to_string()))
            .collect()
    }

    #[test]
    fn tous_les_champs_proposes_existent() {
        for champ in CHAMPS {
            // Un champ connu refuse un booléen, un champ inconnu l'accepte.
            let toml = format!("[book]\n{champ} = true");
            let defauts = lire_livre(&fichier(&toml)).unwrap_err();
            assert_eq!(defauts[0].code, "wrong-book-field", "{champ}");
        }
    }

    #[test]
    fn cfg_3_et_met_6_une_faute_dans_book_donne_sa_ligne() {
        for (ligne, code) in [
            ("langage = \"fr\"", "unknown-setting-suggestion"),
            ("authors = \"Jean\"", "wrong-book-field"),
            ("language = \"français\"", "wrong-book-language"),
            ("date = \"2026-02-30\"", "wrong-book-date"),
            ("isbn = \"9780000000003\"", "wrong-book-isbn"),
        ] {
            let toml = format!("[book]\ntitle = \"a\"\n{ligne}");
            let defauts = lire_livre(&fichier(&toml)).unwrap_err();
            assert_eq!(defauts[0].code, code, "{ligne}");
            assert_eq!(defauts[0].origine.ligne, Some(3), "{ligne}");
        }
    }

    #[test]
    fn met_6_les_valeurs_justes_sont_acceptees() {
        for langue in ["fr", "pt-BR", "zh-Hant-TW", "grc"] {
            assert!(est_une_langue(langue), "{langue}");
        }
        for langue in ["f", "français", "fr_FR", "fr-"] {
            assert!(!est_une_langue(langue), "{langue}");
        }
        for date in ["1998", "2026-12", "2024-02-29"] {
            assert!(est_une_date(date), "{date}");
        }
        for date in [
            "98",
            "2026-13",
            "2026-2-1",
            "2023-02-29",
            "2026-12-27-1",
            "",
            "2026-",
        ] {
            assert!(!est_une_date(date), "{date}");
        }
        for isbn in [
            "9780000000002",
            "978-2-07-036822-8",
            "2-07-036822-X",
            "207036822X",
        ] {
            assert!(est_un_isbn(isbn), "{isbn}");
        }
        for isbn in ["123", "978000000000X", "2070368229"] {
            assert!(!est_un_isbn(isbn), "{isbn}");
        }
    }

    #[test]
    fn met_4_la_commande_l_emporte_sur_le_projet_et_lui_sur_les_preferences() {
        let preferences = fichier("[book]\npublisher = \"Moi\"\nlanguage = \"en\"");
        let projet = fichier(
            "[book]\ntitle = \"T\"\nlanguage = \"fr\"\nrights = \"CC\"\n\
             [book.series]\nname = \"S\"\nvolume = 1",
        );
        let commande = champs(&[
            ("authors", "A"),
            ("authors", "B"),
            ("series.volume", "2"),
            ("rights", ""),
            ("contributors", "Anne (translator)"),
        ]);
        let livre = assembler(Some(&preferences), Some(&projet), &commande).unwrap();
        assert_eq!(livre.titre.as_deref(), Some("T"));
        assert_eq!(livre.langue.as_deref(), Some("fr"));
        assert_eq!(livre.editeur.as_deref(), Some("Moi"));
        assert_eq!(livre.auteurs, ["A", "B"]);
        assert_eq!(livre.droits, None);
        assert_eq!(livre.contributeurs[0].role.as_deref(), Some("translator"));
        let serie = livre.serie.unwrap();
        assert_eq!((serie.nom.as_str(), serie.volume), ("S", Some(2)));
    }

    #[test]
    fn met_5_les_preferences_n_acceptent_que_ce_qui_revient_a_chaque_livre() {
        let refus = |toml: &str| {
            let fichier = fichier(toml);
            let defauts = assembler(Some(&fichier), None, &[]).unwrap_err();
            defauts[0].code.clone()
        };
        assert_eq!(refus("[book]\ntitle = \"T\""), "not-in-preferences");
        assert_eq!(
            refus("[book]\nautors = [\"T\"]"),
            "unknown-setting-suggestion"
        );
    }

    #[test]
    fn met_3_un_champ_inconnu_dans_la_commande_est_refuse() {
        let refus = |nom: &str, valeur: &str| {
            let defauts = assembler(None, None, &champs(&[(nom, valeur)])).unwrap_err();
            defauts[0].code.clone()
        };
        assert_eq!(refus("titre", "T"), "unknown-setting-suggestion");
        assert_eq!(refus("series.volume", "deux"), "wrong-type");
        assert_eq!(refus("date", "hier"), "wrong-book-date");
        // Un numéro de tome sans série n'a pas de sens.
        assert_eq!(refus("series.volume", "2"), "wrong-type");
    }

    #[test]
    fn met_2_garder_ne_touche_pas_au_reste_du_fichier() {
        let nom = format!("librifix-metadonnees-{}", std::process::id());
        let dossier = std::env::temp_dir().join(nom);
        fs::create_dir_all(&dossier).unwrap();
        let projet = dossier.join(FICHIER);
        let toml = "# Mon livre\n[book]\ntitle = \"Avant\"  # à revoir\nrights = \"CC\"\n\n\
                    [options.reader]\nconvention = \"braces\"\n";
        fs::write(&projet, toml).unwrap();
        let rangement = Rangement::de(&dossier, &Preferences::default()).unwrap();
        let nouveaux = [
            ("title", "Après"),
            ("rights", ""),
            ("authors", "A"),
            ("series", "S"),
        ];
        rangement.enregistrer(&champs(&nouveaux)).unwrap();
        let lu = fs::read_to_string(&projet).unwrap();
        assert!(lu.starts_with("# Mon livre\n[book]\n"), "{lu}");
        assert!(lu.contains("convention = \"braces\""), "{lu}");
        assert!(!lu.contains("rights"), "{lu}");
        assert!(lu.contains("title = \"Après\"  # à revoir"), "{lu}");
        let livre = assembler(None, rangement.lire().unwrap().as_ref(), &[]).unwrap();
        assert_eq!(livre.titre.as_deref(), Some("Après"));
        assert_eq!(livre.auteurs, ["A"]);
        assert_eq!(livre.serie.unwrap().nom, "S");
        // Un champ faux ne change rien.
        assert!(rangement.enregistrer(&champs(&[("date", "hier")])).is_err());
        assert_eq!(fs::read_to_string(&projet).unwrap(), lu);
        fs::remove_dir_all(dossier).unwrap();
    }
}
