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
}

/// Les choix de `inspect`.
#[derive(Debug)]
pub struct Inspecter {
    pub dossier: PathBuf,
    pub langue: Option<String>,
    pub choix: Vec<String>,
    pub threads: Option<usize>,
}

/// Les options communes à toutes les commandes (CMD-6).
#[derive(Debug, Default, Clone, Copy)]
pub struct Communes {
    pub verbose: bool,
    pub debug: bool,
    pub quiet: bool,
    pub json: bool,
}

/// Cherche les options qui changent la façon de répondre, avant toute analyse : même une
/// commande mal écrite doit recevoir sa réponse dans la bonne langue et la bonne forme.
pub fn reperer(arguments: &[String]) -> (Communes, Option<&str>) {
    let arguments = arguments.split(|a| a == "--").next().unwrap_or_default();
    let contient = |nom: &str| arguments.iter().any(|a| a == nom);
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
            let texte = Demande::Texte(commande.render_help().to_string());
            Ok(choix
                .subcommand()
                .map_or(texte, |(_, choix)| Demande::Inspecter(inspecter(choix))))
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
    }
}

/// Décrit la commande. Les textes viennent de `lang/`.
fn commande(langue: &Langue) -> Command {
    let dire = |code: &str| langue.dire(code);
    let options = dire("help-options");
    let modele = format!(
        "{{about}}\n\n{} {{usage}}\n\n{{all-args}}",
        dire("help-usage")
    );
    let drapeau = |nom: &'static str| {
        let aide = dire(&format!("help-{nom}"));
        let arg = Arg::new(nom).long(nom).help(aide).global(true);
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
        .arg(valeur("lang", "CODE").value_parser(NonEmptyStringValueParser::new()))
        .arg(valeur("set", "MODULE.SETTING=VALUE").action(ArgAction::Append));
    Command::new("librifix")
        .no_binary_name(true)
        .bin_name("librifix")
        .version(librifix_core::version())
        .about(dire("help-about"))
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
