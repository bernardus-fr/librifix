//! Comprendre ce que l'utilisateur a tapé.

use std::path::PathBuf;

use clap::builder::NonEmptyStringValueParser;
use clap::error::{ContextKind, ContextValue, ErrorKind};
use clap::{Arg, ArgAction, ArgMatches, Command, value_parser};

use librifix_core::metadonnees::Champ;

use crate::guide::{self, PAGES, Page};
use crate::langue::{self, Langue};

/// Ce que l'utilisateur demande.
#[derive(Debug)]
pub enum Demande {
    /// Montrer un texte tout prêt : l'aide ou la version.
    Texte(String),
    /// Montrer ce qui est compris d'un dossier.
    Inspecter(Inspecter),
    /// Fabriquer un livre.
    Construire(Construire),
    /// S'occuper des conventions.
    Convention(Convention),
}

/// Ce qu'on demande sur les conventions (CMD-22).
#[derive(Debug)]
pub enum Convention {
    /// Lister celles qui existent.
    Lister,
    /// Montrer les réglages de l'une d'elles.
    Montrer(String),
    /// En créer une, à partir d'une autre.
    Creer { nom: String, base: Option<String> },
    /// Vérifier qu'elle est bien écrite.
    Verifier(String),
}

/// Les choix de `inspect`.
#[derive(Debug)]
pub struct Inspecter {
    pub dossier: PathBuf,
    /// Ce que la commande dit du livre : sa langue, son titre...
    pub livre: Vec<Champ>,
    pub choix: Vec<String>,
    pub threads: Option<usize>,
    /// Vrai pour ne montrer que les doutes, avec leurs réponses (CMD-19).
    pub doutes: bool,
    /// Les réponses, comme `4=b` ou `2=a:chapitre 3`.
    pub reponses: Vec<String>,
    /// La question dont on veut voir les conséquences, comme `4` ou `4=b`.
    pub apercu: Option<String>,
}

/// Les choix de `build`.
#[derive(Debug)]
pub struct Construire {
    pub dossier: PathBuf,
    /// Ce que la commande dit du livre, gardé pour la fois suivante (MET-3).
    pub livre: Vec<Champ>,
    pub choix: Vec<String>,
    pub threads: Option<usize>,
    pub reponses: Vec<String>,
    /// Où poser le livre, si ce n'est pas la place habituelle.
    pub sortie: Option<PathBuf>,
    /// Vrai pour remplacer un livre existant.
    pub remplacer: bool,
}

/// Les options communes à toutes les commandes (CMD-6).
#[derive(Debug, Default, Clone, Copy)]
pub struct Communes {
    pub verbose: bool,
    pub debug: bool,
    pub quiet: bool,
    pub json: bool,
}

/// Les options courtes qui changent la façon de répondre.
const COURTES: [(&str, char); 3] = [("verbose", 'v'), ("debug", 'd'), ("quiet", 'q')];

/// Cherche les options qui changent la façon de répondre, avant toute analyse : même une
/// commande mal écrite doit recevoir sa réponse dans la bonne langue et la bonne forme.
pub fn reperer(arguments: &[String]) -> (Communes, Option<&str>) {
    let arguments = arguments.split(|a| a == "--").next().unwrap_or_default();
    // `-vd` réunit deux options courtes.
    let courtes = |a: &str| {
        let lettres = a.strip_prefix('-').unwrap_or_default();
        let connues = lettres.chars().all(|c| "hvdqV".contains(c));
        connues.then(|| lettres.to_string())
    };
    let contient = |nom: &str| {
        let courte = COURTES.iter().find(|(longue, _)| nom.ends_with(longue));
        let est_courte =
            |a: &String| courte.is_some_and(|(_, c)| courtes(a).is_some_and(|l| l.contains(*c)));
        arguments.iter().any(|a| a == nom || est_courte(a))
    };
    let communes = Communes {
        verbose: contient("--verbose"),
        debug: contient("--debug"),
        quiet: contient("--quiet"),
        json: contient("--json"),
    };
    let collee = arguments.iter().find_map(|a| a.strip_prefix("--ui-lang="));
    let suivante = arguments.windows(2).find(|deux| deux[0] == "--ui-lang");
    let langue = collee.or_else(|| suivante.map(|deux| deux[1].as_str()));
    (communes, langue)
}

/// Analyse la commande tapée, sans le nom du programme.
///
/// Échoue avec une phrase à montrer si elle est mal écrite.
pub fn analyser(arguments: &[String], langue: &Langue) -> Result<Demande, String> {
    let mut commande = commande(langue);
    if arguments.is_empty() {
        return Ok(Demande::Texte(commande.render_help().to_string()));
    }
    match commande.try_get_matches_from_mut(arguments) {
        Ok(choix) => {
            if let Some(("help", choix)) = choix.subcommand() {
                // `help inspect` donne exactement la réponse de `inspect --help`.
                let voulue = choix.get_many::<String>("command").into_iter().flatten();
                let mut arguments: Vec<String> = voulue.cloned().collect();
                if let [sujet] = &arguments[..]
                    && let Some(page) = Page::trouver(sujet)
                {
                    let texte = page.texte(&langue.nom);
                    return Ok(Demande::Texte(guide::pour_le_terminal(texte)));
                }
                arguments.push("--help".to_string());
                return analyser(&arguments, langue);
            }
            Ok(match choix.subcommand() {
                Some(("inspect", choix)) => Demande::Inspecter(inspecter(choix)),
                Some(("build", choix)) => match construire(choix) {
                    Ok(voulu) => Demande::Construire(voulu),
                    Err(texte) => {
                        let phrase = langue.dire_avec("usage-meta", &[("text", texte.into())]);
                        return Err(format!("{phrase}\n{}", langue.dire("usage-hint")));
                    }
                },
                Some((nom, choix)) => match convention(choix) {
                    Some(voulue) => Demande::Convention(voulue),
                    // `librifix convention` seul montre ce qu'on peut en faire.
                    None => return analyser(&[nom.to_string(), "--help".to_string()], langue),
                },
                None => Demande::Texte(commande.render_help().to_string()),
            })
        }
        Err(erreur) => match erreur.kind() {
            ErrorKind::DisplayHelp | ErrorKind::DisplayVersion => {
                Ok(Demande::Texte(erreur.render().to_string()))
            }
            _ => Err(expliquer(&erreur, langue)),
        },
    }
}

/// Rend toutes les valeurs d'une option qui se répète.
fn plusieurs(choix: &ArgMatches, nom: &str) -> Vec<String> {
    let valeurs = choix.get_many(nom);
    valeurs.map_or_else(Vec::new, |valeurs| valeurs.cloned().collect())
}

/// Rend un champ du livre donné par sa propre option, comme `--title`.
fn champ(choix: &ArgMatches, option: &str, nom: &str) -> Option<Champ> {
    let valeur: &String = choix.get_one(option)?;
    Some((nom.to_string(), valeur.clone()))
}

/// Échoue avec le texte d'un `--meta` sans signe égal.
fn construire(choix: &ArgMatches) -> Result<Construire, String> {
    let mut livre: Vec<Champ> = champ(choix, "title", "title").into_iter().collect();
    let auteurs = plusieurs(choix, "author").into_iter();
    livre.extend(auteurs.map(|auteur| ("authors".to_string(), auteur)));
    livre.extend(champ(choix, "lang", "language"));
    for ecrit in plusieurs(choix, "meta") {
        let (nom, valeur) = ecrit.split_once('=').ok_or_else(|| ecrit.clone())?;
        livre.push((nom.trim().to_string(), valeur.to_string()));
    }
    Ok(Construire {
        dossier: choix.get_one("folder").cloned().unwrap_or_default(),
        livre,
        choix: plusieurs(choix, "set"),
        threads: choix.get_one::<u16>("threads").map(|n| usize::from(*n)),
        reponses: plusieurs(choix, "answer"),
        sortie: choix.get_one("output").cloned(),
        remplacer: choix.get_flag("force"),
    })
}

fn inspecter(choix: &ArgMatches) -> Inspecter {
    Inspecter {
        dossier: choix.get_one("folder").cloned().unwrap_or_default(),
        livre: champ(choix, "lang", "language").into_iter().collect(),
        choix: plusieurs(choix, "set"),
        threads: choix.get_one::<u16>("threads").map(|n| usize::from(*n)),
        doutes: choix.get_flag("issues"),
        reponses: plusieurs(choix, "answer"),
        apercu: choix.get_one("preview").cloned(),
    }
}

fn convention(choix: &ArgMatches) -> Option<Convention> {
    let (action, choix) = choix.subcommand()?;
    let nom = || choix.get_one("name").cloned().unwrap_or_default();
    Some(match action {
        "show" => Convention::Montrer(nom()),
        "new" => Convention::Creer {
            nom: nom(),
            base: choix.get_one("base").cloned(),
        },
        "check" => Convention::Verifier(nom()),
        _ => Convention::Lister,
    })
}

/// Décrit la commande. Les textes viennent de `lang/`.
fn commande(langue: &Langue) -> Command {
    let dire = |code: &str| langue.dire(code);
    let options = dire("help-options");
    let communes = dire("help-common");
    let modele = format!(
        "{{about}}\n\n{} {{usage}}\n\n{{all-args}}{{after-help}}",
        dire("help-usage")
    );
    let drapeau = |nom: &'static str| {
        let aide = dire(&format!("help-{nom}"));
        let arg = Arg::new(nom).long(nom).help(aide).global(true);
        let courte = COURTES.iter().find(|(longue, _)| *longue == nom);
        let arg = arg.short(courte.map(|(_, courte)| *courte));
        arg.action(ArgAction::SetTrue)
            .help_heading(communes.clone())
    };
    let valeur = |nom: &'static str, exemple: &'static str| {
        let arg = Arg::new(nom).long(nom).value_name(exemple);
        arg.help(dire(&format!("help-{nom}")))
            .help_heading(options.clone())
    };
    let aide = |court: bool| {
        let arg = Arg::new("help").long("help").action(ArgAction::Help);
        let arg = if court { arg.short('h') } else { arg };
        arg.help(dire("help-help")).help_heading(communes.clone())
    };
    let dossier = || {
        Arg::new("folder")
            .value_name("FOLDER")
            .required(true)
            .value_parser(value_parser!(PathBuf))
            .help(dire("help-folder"))
            .help_heading(dire("help-arguments"))
    };
    let build = Command::new("build")
        .about(dire("help-build"))
        .after_help(dire("help-build-examples"))
        .help_template(modele.clone())
        .disable_help_flag(true)
        .arg(dossier())
        .arg(valeur("title", "TITLE"))
        .arg(valeur("author", "NAME").action(ArgAction::Append))
        .arg(
            valeur("lang", "CODE")
                .help(dire("help-book-lang"))
                .value_parser(NonEmptyStringValueParser::new()),
        )
        .arg(valeur("meta", "FIELD=VALUE").action(ArgAction::Append))
        .arg(valeur("output", "PATH").value_parser(value_parser!(PathBuf)))
        .arg(drapeau("force").global(false).help_heading(options.clone()))
        .arg(valeur("answer", "QUESTION=ANSWER").action(ArgAction::Append))
        .arg(valeur("set", "MODULE.SETTING=VALUE").action(ArgAction::Append))
        .arg(aide(true));
    let inspect = Command::new("inspect")
        .about(dire("help-inspect"))
        .after_help(dire("help-inspect-examples"))
        .help_template(modele.clone())
        .disable_help_flag(true)
        .arg(dossier())
        .arg(
            drapeau("issues")
                .global(false)
                .help_heading(options.clone()),
        )
        .arg(valeur("answer", "QUESTION=ANSWER").action(ArgAction::Append))
        .arg(valeur("preview", "QUESTION").conflicts_with("issues"))
        .arg(valeur("lang", "CODE").value_parser(NonEmptyStringValueParser::new()))
        .arg(valeur("set", "MODULE.SETTING=VALUE").action(ArgAction::Append))
        .arg(aide(true));
    let nom = || {
        let arg = Arg::new("name").value_name("NAME").required(true);
        arg.help(dire("help-name"))
            .help_heading(dire("help-arguments"))
    };
    let action = |action: &'static str| {
        Command::new(action)
            .about(dire(&format!("help-convention-{action}")))
            .after_help(dire(&format!("help-convention-{action}-examples")))
            .help_template(modele.clone())
            .disable_help_flag(true)
    };
    let convention = Command::new("convention")
        .about(dire("help-convention"))
        .after_help(dire("help-convention-examples"))
        .help_template(modele.clone())
        .subcommand_help_heading(dire("help-commands"))
        .disable_help_subcommand(true)
        .disable_help_flag(true)
        .arg(aide(true))
        .subcommand(action("list").arg(aide(true)))
        .subcommand(action("show").arg(nom()).arg(aide(true)))
        .subcommand(
            action("new")
                .arg(nom())
                .arg(valeur("base", "NAME"))
                .arg(aide(true)),
        )
        .subcommand(action("check").arg(nom()).arg(aide(true)));
    let help = Command::new("help")
        .about(dire("help-help-command"))
        .after_help(format!(
            "{}\n\n{}",
            montrer_pages(langue),
            dire("help-help-examples")
        ))
        .help_template(modele.clone())
        .disable_help_flag(true)
        .arg(aide(true))
        .arg(
            Arg::new("command")
                .value_name("COMMAND")
                .num_args(0..)
                .help(dire("help-command"))
                .help_heading(dire("help-arguments")),
        );
    Command::new("librifix")
        .no_binary_name(true)
        .bin_name("librifix")
        .version(librifix_core::version())
        .about(dire("help-about"))
        .after_help(format!(
            "{}\n\n{}",
            montrer_pages(langue),
            dire("help-exit-codes")
        ))
        .help_template(modele)
        .subcommand_help_heading(dire("help-commands"))
        .disable_help_subcommand(true)
        .disable_help_flag(true)
        .disable_version_flag(true)
        .arg(aide(true))
        .arg(
            Arg::new("version")
                .long("version")
                .short('V')
                .action(ArgAction::Version)
                .help(dire("help-version"))
                .help_heading(communes.clone()),
        )
        .arg(drapeau("verbose"))
        .arg(drapeau("debug"))
        .arg(drapeau("quiet"))
        .arg(drapeau("json"))
        .arg(
            // Aucun module ne s'en sert encore : la montrer serait une promesse fausse.
            valeur("threads", "N")
                .global(true)
                .hide(true)
                .value_parser(value_parser!(u16).range(1..)),
        )
        .arg(
            valeur("ui-lang", "CODE")
                .global(true)
                .help_heading(communes.clone())
                .value_parser(|texte: &str| langue::reconnaitre(texte).ok_or("langue non fournie")),
        )
        .subcommand(build)
        .subcommand(inspect)
        .subcommand(convention)
        .subcommand(help)
}

/// Liste les pages du manuel, avec leur titre.
fn montrer_pages(langue: &Langue) -> String {
    let largeur = PAGES.iter().map(|page| page.nom.len()).max().unwrap_or(0);
    let mut lignes = vec![langue.dire("help-pages")];
    for page in &PAGES {
        let titre = page.titre(&langue.nom);
        lignes.push(format!("  {:largeur$}  {titre}", page.nom));
    }
    lignes.join("\n")
}

/// Explique ce qui ne va pas dans la commande, dans la langue de l'utilisateur (CMD-7).
fn expliquer(erreur: &clap::Error, langue: &Langue) -> String {
    let detail = |sorte| match erreur.get(sorte) {
        Some(ContextValue::String(texte)) => texte.clone(),
        Some(ContextValue::Strings(textes)) => textes.join(", "),
        _ => String::new(),
    };
    let argument = detail(ContextKind::InvalidArg);
    let phrase = match erreur.kind() {
        ErrorKind::UnknownArgument => {
            langue.dire_avec("usage-unknown", &[("text", argument.into())])
        }
        ErrorKind::InvalidSubcommand => {
            let commande = detail(ContextKind::InvalidSubcommand);
            langue.dire_avec("usage-unknown", &[("text", commande.into())])
        }
        ErrorKind::MissingRequiredArgument => {
            langue.dire_avec("usage-missing", &[("text", argument.into())])
        }
        ErrorKind::InvalidValue | ErrorKind::ValueValidation => {
            let valeur = detail(ContextKind::InvalidValue);
            let valeurs = [("value", valeur.into()), ("option", argument.into())];
            langue.dire_avec("usage-wrong-value", &valeurs)
        }
        ErrorKind::ArgumentConflict => {
            langue.dire_avec("usage-conflict", &[("text", argument.into())])
        }
        _ => langue.dire("usage-other"),
    };
    format!("{phrase}\n{}", langue.dire("usage-hint"))
}

#[cfg(test)]
mod tests {
    use librifix_core::chaine::catalogue::Catalogue;

    use super::*;

    /// Relève ce qui n'est pas expliqué dans une commande et celles qu'elle contient.
    fn sans_aide(commande: &Command, manques: &mut Vec<String>) {
        // Une phrase absente de `lang/` est remplacée par son code.
        let absente = |aide: Option<String>| {
            aide.is_none_or(|aide| aide.trim().is_empty() || aide.contains("help-"))
        };
        let nom = commande.get_name();
        if absente(commande.get_about().map(ToString::to_string)) {
            manques.push(nom.to_string());
        }
        if absente(commande.get_after_help().map(ToString::to_string)) {
            manques.push(format!("{nom}, exemples"));
        }
        for argument in commande.get_arguments().filter(|a| !a.is_hide_set()) {
            if absente(argument.get_help().map(ToString::to_string)) {
                manques.push(format!("{nom} {}", argument.get_id()));
            }
        }
        for dedans in commande.get_subcommands() {
            sans_aide(dedans, manques);
        }
    }

    #[test]
    fn cmd_17_chaque_commande_et_chaque_option_sont_expliquees() {
        let catalogue = Catalogue::new(crate::modules::internes()).unwrap();
        for nom in ["fr", "en"] {
            let mut manques = Vec::new();
            let commande = commande(&Langue::new(nom, &catalogue).unwrap());
            sans_aide(&commande, &mut manques);
            assert!(
                manques.is_empty(),
                "sans explication en {nom} : {manques:?}"
            );
        }
    }

    /// Relève chaque commande, comme `convention new`, et ses options.
    fn relever(commande: &Command, nom: &str, trouvees: &mut Vec<(String, Vec<String>)>) {
        let visibles = commande.get_arguments().filter(|a| !a.is_hide_set());
        let options = visibles.flat_map(|argument| {
            let longue = argument.get_long().map(|longue| format!("--{longue}"));
            let courte = argument.get_short().map(|courte| format!("-{courte}"));
            longue.into_iter().chain(courte)
        });
        trouvees.push((nom.to_string(), options.collect()));
        for dedans in commande.get_subcommands() {
            let nom = format!("{nom} {}", dedans.get_name());
            relever(dedans, nom.trim(), trouvees);
        }
    }

    #[test]
    fn cmd_18_le_manuel_decrit_toutes_les_commandes_et_rien_d_autre() {
        let catalogue = Catalogue::new(crate::modules::internes()).unwrap();
        for nom in ["fr", "en"] {
            let mut commandes = Vec::new();
            let langue = Langue::new(nom, &catalogue).unwrap();
            relever(&commande(&langue), "", &mut commandes);
            let page = Page::trouver("commands").unwrap().texte(nom);
            for (commande, options) in &commandes {
                let titre = format!("# {commande}\n");
                assert!(
                    commande.is_empty() || page.contains(&titre),
                    "{nom} : {commande}"
                );
                for option in options {
                    assert!(page.contains(&format!("`{option}")), "{nom} : {option}");
                }
            }
            // Le manuel ne promet pas une option qui n'existe pas.
            let connues: Vec<&String> = commandes.iter().flat_map(|(_, o)| o).collect();
            for page in &PAGES {
                let lignes = page.texte(nom).lines();
                let ailleurs = |l: &&str| l.starts_with("git ") || l.starts_with("cargo ");
                for mot in lignes
                    .filter(|l| !ailleurs(l))
                    .flat_map(str::split_whitespace)
                {
                    let mot = mot.trim_start_matches(['`', '"', '«', '(']);
                    let fin = |c: char| !(c.is_ascii_alphabetic() || c == '-');
                    let mot = mot.split(fin).next().unwrap_or_default();
                    // `---` est un trait, pas une option.
                    let nom_long = mot.strip_prefix("--").unwrap_or_default();
                    if nom_long.starts_with(|c: char| c.is_ascii_alphabetic()) {
                        let connue = connues.iter().any(|option| *option == mot);
                        assert!(connue, "{} {nom} : {mot}", page.nom);
                    }
                }
            }
        }
    }

    #[test]
    fn cmd_18_le_manuel_explique_tous_les_reglages() {
        let catalogue = Catalogue::new(crate::modules::internes()).unwrap();
        let connus = |module: &str| -> Vec<String> {
            let disponible = catalogue.trouver(module).unwrap();
            disponible.fiche.reglages.keys().cloned().collect()
        };
        let lus = connus("reader");
        for langue in ["fr", "en"] {
            let page = |nom| Page::trouver(nom).unwrap().texte(langue);
            let (conventions, fichiers) = (page("conventions"), page("files"));
            for reglage in &lus {
                let explique = match reglage.strip_prefix("files.") {
                    // Une liste de noms est expliquée avec les fichiers.
                    Some(sorte) => fichiers.contains(&format!("- `{sorte}`")),
                    None => conventions.contains(&format!("`{reglage}`")),
                };
                // Celui qui choisit une convention est montré dans les exemples, celui des
                // grandes parties n'est pas un nom de fichier.
                let ailleurs = ["convention", "files.division"].contains(&reglage.as_str());
                assert!(explique || ailleurs, "{langue} : {reglage}");
            }
            // Un réglage expliqué existe.
            for code in conventions.split('`').skip(1).step_by(2) {
                let rubriques = [
                    "files.",
                    "text.",
                    "structure.",
                    "notes.",
                    "images.",
                    "style.",
                ];
                if rubriques.iter().any(|rubrique| code.starts_with(rubrique)) {
                    assert!(lus.iter().any(|connu| connu == code), "{langue} : {code}");
                }
            }
            for module in ["epub", "images"] {
                for reglage in connus(module) {
                    let explique = page(module).contains(&format!("`{reglage}`"));
                    assert!(explique, "{langue} : {module}.{reglage}");
                }
            }
            for reglage in connus("import") {
                assert!(
                    fichiers.contains(&format!("`{reglage}`")),
                    "{langue} : {reglage}"
                );
            }
        }
    }

    #[test]
    fn cmd_6_les_options_courtes_sont_reperees() {
        let reperer = |texte: &str| {
            let arguments: Vec<String> = texte.split(' ').map(str::to_string).collect();
            let communes = reperer(&arguments).0;
            (communes.verbose, communes.debug, communes.quiet)
        };
        assert_eq!(reperer("inspect a -v"), (true, false, false));
        assert_eq!(reperer("-d inspect a"), (false, true, false));
        assert_eq!(reperer("inspect -qv a"), (true, false, true));
        assert_eq!(reperer("inspect a --debug"), (false, true, false));
        // Un dossier nommé `-d`, une version, une option inconnue.
        assert_eq!(reperer("inspect -- -d"), (false, false, false));
        assert_eq!(reperer("-V -dbg vd"), (false, false, false));
    }
}
