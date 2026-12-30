//! Retrouver une question d'une lecture à l'autre (SIG-11).
//!
//! Les questions sont refaites à chaque lecture, et leur numéro change dès qu'un doute
//! disparaît. Leur identifiant est donc calculé à partir de leur contenu. Dans le doute, une
//! question n'est pas retrouvée : elle sera reposée, plutôt que de recevoir la réponse d'une
//! autre.

use std::collections::HashMap;

use librifix_contrat::identifiants::resumer;
use librifix_contrat::signalement::{Gravite, Signalement};
use librifix_contrat::texte_brut::TexteBrut;
use serde_json::{Value, json};

/// Ce que contient un identifiant.
#[derive(Debug, Clone, PartialEq)]
struct Repere {
    /// Le résumé de la question elle-même.
    question: String,
    /// Le résumé de la ligne concernée et de ses voisines.
    contexte: String,
    /// Combien de questions ont le même résumé dans ce livre.
    jumelles: usize,
    /// Combien ont aussi le même contexte, et la place de celle-ci parmi elles.
    pareilles: usize,
    rang: usize,
}

impl Repere {
    fn ecrire(&self) -> String {
        let (jumelles, pareilles, rang) = (self.jumelles, self.pareilles, self.rang);
        format!(
            "{}-{}-{jumelles}-{pareilles}-{rang}",
            self.question, self.contexte
        )
    }

    fn lire(id: &str) -> Option<Self> {
        let morceaux: Vec<&str> = id.split('-').collect();
        let [question, contexte, jumelles, pareilles, rang] = morceaux[..] else {
            return None;
        };
        Some(Self {
            question: question.to_string(),
            contexte: contexte.to_string(),
            jumelles: jumelles.parse().ok()?,
            pareilles: pareilles.parse().ok()?,
            rang: rang.parse().ok()?,
        })
    }
}

/// Donne son identifiant à chaque doute. `texte` est le texte brut des sources, pour regarder
/// autour d'une ligne.
pub fn identifier(signalements: &mut [Signalement], texte: Option<&TexteBrut>) {
    let est_un_doute = |s: &Signalement| s.gravite > Gravite::Info;
    let resumes: Vec<Option<(String, String)>> = signalements
        .iter()
        .map(|s| est_un_doute(s).then(|| (question(s), contexte(s, texte))))
        .collect();
    let mut jumelles: HashMap<&str, usize> = HashMap::new();
    let mut pareilles: HashMap<&(String, String), usize> = HashMap::new();
    for resume in resumes.iter().flatten() {
        *jumelles.entry(&resume.0).or_default() += 1;
        *pareilles.entry(resume).or_default() += 1;
    }
    let mut vues: HashMap<&(String, String), usize> = HashMap::new();
    for (signalement, resume) in signalements.iter_mut().zip(&resumes) {
        let Some(resume) = resume else {
            continue;
        };
        let rang = vues.entry(resume).or_default();
        *rang += 1;
        let repere = Repere {
            question: resume.0.clone(),
            contexte: resume.1.clone(),
            jumelles: jumelles[resume.0.as_str()],
            pareilles: pareilles[resume],
            rang: *rang,
        };
        signalement.id = repere.ecrire();
        let (code, id) = (signalement.code.as_str(), signalement.id.as_str());
        let fichier = signalement.origine.fichier.as_deref();
        tracing::debug!(
            code,
            fichier,
            ligne = signalement.origine.ligne,
            id,
            "doute"
        );
    }
}

/// Retrouve le doute qui avait cet identifiant lors d'une autre lecture.
///
/// Rend `None` si ce n'est pas certain : le texte concerné a changé, ou plusieurs doutes
/// conviennent.
///
/// ```
/// use librifix_contrat::signalement::Signalement;
/// use librifix_core::reperes::{identifier, retrouver};
///
/// let image = |ligne| Signalement::a_verifier("missing-image")
///     .avec("name", "carte.png")
///     .dans("chapitre1.txt", ligne);
/// let mut avant = [image(3)];
/// identifier(&mut avant, None);
///
/// // Des lignes ont été ajoutées plus haut : c'est toujours la même question.
/// let mut apres = [image(12)];
/// identifier(&mut apres, None);
/// assert_eq!(retrouver(&avant[0].id, &apres), Some(&apres[0]));
/// ```
pub fn retrouver<'a>(id: &str, signalements: &'a [Signalement]) -> Option<&'a Signalement> {
    let voulu = Repere::lire(id)?;
    let connus = signalements.iter();
    let connus = connus.filter_map(|s| Some((s, Repere::lire(&s.id)?)));
    let memes: Vec<_> = connus
        .filter(|(_, repere)| repere.question == voulu.question)
        .collect();
    if let ([(seul, _)], 1) = (&memes[..], voulu.jumelles) {
        return Some(seul);
    }
    // Des questions jumelles ne se distinguent que par le texte qui les entoure.
    let autour = memes.iter().filter(|(_, r)| r.contexte == voulu.contexte);
    let autour: Vec<_> = autour.collect();
    if autour.len() != voulu.pareilles {
        return None;
    }
    let rang = voulu.rang.checked_sub(1)?;
    autour.get(rang).map(|(signalement, _)| *signalement)
}

/// Résume ce qui désigne une question : son code, son fichier, et ses valeurs écrites en
/// texte. Un nombre compte des choses et change facilement, comme la ligne : il est ignoré.
fn question(signalement: &Signalement) -> String {
    let origine = &signalement.origine;
    let textes = signalement.valeurs.iter();
    let textes: Vec<(&String, &Value)> = textes.filter(|(_, v)| v.is_string()).collect();
    let contenu = json!([
        signalement.code,
        signalement.reglage,
        origine.fichier,
        origine.page,
        textes
    ]);
    resumer(&contenu.to_string())
}

/// Résume la ligne concernée, et les lignes écrites juste avant et juste après elle.
fn contexte(signalement: &Signalement, texte: Option<&TexteBrut>) -> String {
    let autour = || {
        let origine = &signalement.origine;
        let (fichier, numero) = (origine.fichier.as_deref()?, origine.ligne?);
        let mut fichiers = texte?.fichiers.iter();
        let lignes = &fichiers.find(|f| f.chemin == fichier)?.lignes;
        let ici = lignes.iter().position(|ligne| ligne.numero == numero)?;
        let ecrite = |ligne: &&str| !ligne.is_empty();
        let mut avant = lignes[..ici].iter().map(|ligne| ligne.texte.trim());
        let mut apres = lignes[ici + 1..].iter().map(|ligne| ligne.texte.trim());
        let (avant, apres) = (avant.rfind(ecrite), apres.find(ecrite));
        Some(json!([avant, lignes[ici].texte.trim(), apres]).to_string())
    };
    resumer(&autour().unwrap_or_default())
}

#[cfg(test)]
mod tests {
    use librifix_contrat::texte_brut::{Fichier, Ligne};

    use super::*;

    /// Lit un texte où chaque ligne « ? nom » est un doute sur ce nom.
    fn lire(texte: &str) -> Vec<Signalement> {
        lire_dans("a.txt", texte)
    }

    fn lire_dans(fichier: &str, texte: &str) -> Vec<Signalement> {
        let lignes: Vec<Ligne> = (1..)
            .zip(texte.lines())
            .map(|(numero, ligne)| Ligne::new(numero, ligne))
            .collect();
        let doutes = lignes.iter().filter_map(|ligne| {
            let nom = ligne.texte.strip_prefix("? ")?;
            // Un comptage change avec le reste du livre.
            let doute = Signalement::a_verifier("doute").avec("count", lignes.len());
            Some(doute.avec("name", nom).dans(fichier, ligne.numero))
        });
        let mut doutes: Vec<Signalement> = doutes.collect();
        let texte = TexteBrut::new(vec![Fichier::new(fichier, lignes)]);
        identifier(&mut doutes, Some(&texte));
        doutes
    }

    /// Rend, pour chaque doute d'avant, la ligne où il est retrouvé.
    fn suivre(avant: &str, apres: &str) -> Vec<Option<u32>> {
        let apres = lire(apres);
        let avant = lire(avant).into_iter();
        let ligne = |doute: Signalement| retrouver(&doute.id, &apres)?.origine.ligne;
        avant.map(ligne).collect()
    }

    #[test]
    fn sig_11_une_question_est_retrouvee_quand_le_reste_change() {
        // Des lignes ajoutées partout, un autre doute résolu.
        assert_eq!(suivre("x\n? a\n? b\ny", "x\nz\n\n? b\nw"), [None, Some(4)]);
        assert_eq!(suivre("? a\n? b", "? b\n\n? a"), [Some(3), Some(1)]);
        // Le texte concerné a changé : la question sera reposée.
        assert_eq!(suivre("x\n? a", "x\n? A"), [None]);
        let avant = &lire("? a")[0];
        assert_eq!(retrouver(&avant.id, &lire_dans("b.txt", "? a")), None);
    }

    #[test]
    fn sig_11_des_questions_jumelles_se_distinguent_a_leurs_voisines() {
        let deux = "un\n? a\ndeux\ntrois\n? a\nquatre";
        assert_eq!(suivre(deux, deux), [Some(2), Some(5)]);
        // L'ordre a changé, avec des lignes vides en plus.
        let change = "trois\n\n? a\n\nquatre\nun\n? a\ndeux";
        assert_eq!(suivre(deux, change), [Some(7), Some(3)]);
        // Une seule reste : elle garde sa réponse, et ne prend pas celle de l'autre.
        assert_eq!(suivre(deux, "un\n? a\ndeux"), [Some(2), None]);
        // Une voisine a changé : on ne sait plus de laquelle il s'agit.
        let touche = deux.replace("deux", "2");
        assert_eq!(suivre(deux, &touche), [None, Some(5)]);
        // Une jumelle ajoutée ne prend pas la réponse de la première.
        assert_eq!(suivre("un\n? a\ndeux", deux), [Some(2)]);
        assert_eq!(suivre("x\n? a\ny", deux), [None]);
    }

    #[test]
    fn sig_11_des_questions_identiques_ne_sont_jamais_devinees() {
        let deux = "x\n? a\ny\nx\n? a\ny";
        // Tant qu'il y en a autant, leur ordre suffit.
        assert_eq!(suivre(deux, &format!("z\n{deux}")), [Some(3), Some(6)]);
        // L'une a disparu, ou une troisième est venue : rien ne dit laquelle.
        assert_eq!(suivre(deux, "x\n? a\ny"), [None, None]);
        assert_eq!(suivre(deux, &format!("{deux}\nx\n? a\ny")), [None, None]);
        assert_eq!(suivre("x\n? a\ny", deux), [None]);
    }

    #[test]
    fn sig_11_ce_qui_designe_une_question() {
        let base = || {
            Signalement::a_verifier("a")
                .avec("name", "x")
                .dans_fichier("f")
        };
        let page = |numero| {
            let mut doute = base();
            doute.origine.page = Some(numero);
            doute
        };
        let autre_code = Signalement {
            code: "b".to_string(),
            ..base()
        };
        let mut doutes = [
            base(),
            autre_code,
            page(1),
            page(2),
            base().sur_reglage("order"),
            base().avec("text", "y"),
        ];
        identifier(&mut doutes, None);
        // Aucune n'est la jumelle d'une autre.
        for doute in &doutes {
            assert!(doute.id.ends_with("-1-1-1"), "{doute:?}");
        }
        // Deux lignes différentes, entre les mêmes voisines.
        let lignes = ["x", "voir (1)", "x", "et (1)", "x"];
        let lignes = (1..).zip(lignes).map(|(n, texte)| Ligne::new(n, texte));
        let texte = TexteBrut::new(vec![Fichier::new("f", lignes.collect())]);
        let mut appels = [2, 4].map(|n| Signalement::a_verifier("a").dans("f", n));
        identifier(&mut appels, Some(&texte));
        assert!(appels.iter().all(|appel| appel.id.ends_with("-2-1-1")));
    }

    #[test]
    fn sig_11_chaque_question_a_un_identifiant_different() {
        let doutes = lire("x\n? a\ny\nx\n? a\ny\n? a\n? b");
        let mut ids: Vec<&str> = doutes.iter().map(|d| d.id.as_str()).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), 4);
        // Une information n'est pas une question.
        let mut infos = [Signalement::info("a")];
        identifier(&mut infos, None);
        assert_eq!(infos[0].id, "");
        // Un identifiant abîmé ne retrouve rien, et ne plante pas.
        for id in [
            "",
            "a",
            "a-b-c-d-e",
            "a-b-1-1-0",
            "a-b-1-1-99999999999999999999",
        ] {
            assert_eq!(retrouver(id, &doutes), None, "{id}");
        }
        let zero = doutes[3].id.replace("-1-1-1", "-2-1-0");
        assert_eq!(retrouver(&zero, &doutes), None);
    }
}
