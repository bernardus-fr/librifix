//! Comprendre ce que l'utilisateur a tapé.

use std::path::PathBuf;

use clap::builder::NonEmptyStringValueParser;
use clap::error::{ContextKind, ContextValue, ErrorKind};
use clap::{Arg, ArgAction, ArgMatches, Command, value_parser};

use crate::langue::{self, Langue};

/// Ce que l'utilisateur demande.
#[derive(Debug)]
pub enum Demande {
    /// Montrer un texte tout prêt : l'aide ou la version.
    Texte(String),
    /// Montrer ce qui est compris d'un dossier.
    Inspecter(Inspecter),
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
    pub langue: Option<String>,
    pub choix: Vec<String>,
    pub threads: Option<usize>,
    /// Vrai pour ne montrer que les doutes, avec leurs réponses (CMD-19).
    pub doutes: bool,
    /// Les réponses, comme `4=b` ou `2=a:chapitre 3`.
    pub reponses: Vec<String>,
    /// La question dont on veut voir les conséquences, comme `4` ou `4=b`.
    pub apercu: Option<String>,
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
                let aide = "--help".to_string();
                let arguments: Vec<String> = voulue.cloned().chain([aide]).collect();
                return analyser(&arguments, langue);
            }
            Ok(match choix.subcommand() {
                Some(("inspect", choix)) => Demande::Inspecter(inspecter(choix)),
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

fn inspecter(choix: &ArgMatches) -> Inspecter {
    Inspecter {
        dossier: choix.get_one("folder").cloned().unwrap_or_default(),
        langue: choix.get_one("lang").cloned(),
        choix: choix
            .get_many("set")
            .map_or_else(Vec::new, |choix| choix.cloned().collect()),
        threads: choix.get_one::<u16>("threads").map(|n| usize::from(*n)),
        doutes: choix.get_flag("issues"),
        reponses: choix
            .get_many("answer")
            .map_or_else(Vec::new, |reponses| reponses.cloned().collect()),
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
    let modele = format!(
        "{{about}}\n\n{} {{usage}}\n\n{{all-args}}{{after-help}}",
        dire("help-usage")
    );
    let drapeau = |nom: &'static str| {
        let aide = dire(&format!("help-{nom}"));
        let arg = Arg::new(nom).long(nom).help(aide).global(true);
        let courte = COURTES.iter().find(|(longue, _)| *longue == nom);
        let arg = arg.short(courte.map(|(_, courte)| *courte));
        arg.action(ArgAction::SetTrue).help_heading(options.clone())
    };
    let valeur = |nom: &'static str, exemple: &'static str| {
        let arg = Arg::new(nom).long(nom).value_name(exemple);
        arg.help(dire(&format!("help-{nom}")))
            .help_heading(options.clone())
    };
    let aide = |court: bool| {
        let arg = Arg::new("help").long("help").action(ArgAction::Help);
        let arg = if court { arg.short('h') } else { arg };
        arg.help(dire("help-help")).help_heading(options.clone())
    };
    let inspect = Command::new("inspect")
        .about(dire("help-inspect"))
        .after_help(dire("help-inspect-examples"))
        .help_template(modele.clone())
        .disable_help_flag(true)
        .arg(aide(true))
        .arg(
            Arg::new("folder")
                .value_name("FOLDER")
                .required(true)
                .value_parser(value_parser!(PathBuf))
                .help(dire("help-folder"))
                .help_heading(dire("help-arguments")),
        )
        .arg(drapeau("issues").global(false))
        .arg(valeur("answer", "QUESTION=ANSWER").action(ArgAction::Append))
        .arg(valeur("preview", "QUESTION").conflicts_with("issues"))
        .arg(valeur("lang", "CODE").value_parser(NonEmptyStringValueParser::new()))
        .arg(valeur("set", "MODULE.SETTING=VALUE").action(ArgAction::Append));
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
            .arg(aide(true))
    };
    let convention = Command::new("convention")
        .about(dire("help-convention"))
        .after_help(dire("help-convention-examples"))
        .help_template(modele.clone())
        .subcommand_help_heading(dire("help-commands"))
        .disable_help_subcommand(true)
        .disable_help_flag(true)
        .arg(aide(true))
        .subcommand(action("list"))
        .subcommand(action("show").arg(nom()))
        .subcommand(action("new").arg(nom()).arg(valeur("base", "NAME")))
        .subcommand(action("check").arg(nom()));
    let help = Command::new("help")
        .about(dire("help-help-command"))
        .after_help(dire("help-help-examples"))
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
        .after_help(dire("help-exit-codes"))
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
                .help_heading(options.clone()),
        )
        .arg(drapeau("verbose"))
        .arg(drapeau("debug"))
        .arg(drapeau("quiet"))
        .arg(drapeau("json"))
        .arg(
            valeur("threads", "N")
                .global(true)
                .value_parser(value_parser!(u16).range(1..)),
        )
        .arg(
            valeur("ui-lang", "CODE")
                .global(true)
                .value_parser(|texte: &str| langue::reconnaitre(texte).ok_or("langue non fournie")),
        )
        .subcommand(inspect)
        .subcommand(convention)
        .subcommand(help)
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
        for argument in commande.get_arguments() {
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
