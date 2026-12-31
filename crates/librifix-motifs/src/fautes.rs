//! Les fautes de frappe dans un numéro : `[2`, `2]`, `[2)` ou `[ 2 ]` au lieu de `[2]`.
//!
//! Elles se déduisent du motif : rien n'est écrit pour les crochets en particulier. Ce crate
//! dit seulement que ça y ressemble. Seul le reste du livre peut dire si c'en est une.

use std::ops::Range;

use regex::Regex;

use crate::{Case, Morceau, Motif, sans_zeros};

/// Un texte qui ressemble à un motif sans le suivre tout à fait.
#[derive(Debug, Clone, PartialEq)]
pub struct Ressemblance {
    /// Le nombre lu, sans zéros devant.
    pub nombre: String,
    /// L'endroit du texte qui ressemble au motif, en octets.
    pub place: Range<usize>,
}

/// Les écritures fautives d'un motif.
#[derive(Debug, Clone)]
pub struct Fautes(Regex);

impl Fautes {
    /// Prépare les fautes d'un motif comme `[{n}]` ou `[{n}] {text}`.
    ///
    /// Rend `None` si aucun signe ne touche le nombre : `{n}` seul ressemble à n'importe quel
    /// nombre.
    ///
    /// ```
    /// use librifix_motifs::Motif;
    /// use librifix_motifs::fautes::Fautes;
    ///
    /// let fautes = Fautes::de(&Motif::lire("[{n}]")?).unwrap();
    /// let trouvees = fautes.chercher("Un mot[2 et un autre 3].");
    /// let nombres: Vec<&str> = trouvees.iter().map(|t| t.nombre.as_str()).collect();
    /// assert_eq!(nombres, ["2", "3"]);
    /// # Ok::<(), librifix_motifs::ErreurMotif>(())
    /// ```
    pub fn de(motif: &Motif) -> Option<Self> {
        let est_le_nombre = |m: &Morceau| *m == Morceau::Case(Case::Nombre);
        let i = motif.morceaux.iter().position(est_le_nombre)?;
        let lettres = |morceau: Option<&Morceau>| match morceau {
            Some(Morceau::Lettres(lettres)) => lettres.clone(),
            _ => String::new(),
        };
        // Seuls comptent les signes collés au nombre, pas les mots comme dans « note [{n}] ».
        let avant = lettres(i.checked_sub(1).and_then(|i| motif.morceaux.get(i)));
        let avant = avant.rsplit(' ').next().unwrap_or_default();
        let apres = lettres(motif.morceaux.get(i + 1));
        let apres = apres.split(' ').next().unwrap_or_default();
        let (ouvre, ferme) = (regex::escape(avant), regex::escape(apres));
        let mut formes = Vec::new();
        if !avant.is_empty() && !apres.is_empty() {
            formes.push(format!(r"{ouvre}\s*([0-9]+)\s*[)\]}}>]"));
            formes.push(format!(r"[(\[{{<]\s*([0-9]+)\s*{ferme}"));
        }
        if !avant.is_empty() {
            formes.push(format!(r"{ouvre}\s*([0-9]+)"));
        }
        if !apres.is_empty() {
            formes.push(format!(r"([0-9]+)\s*{ferme}"));
        }
        if formes.is_empty() {
            return None;
        }
        Regex::new(&formes.join("|")).ok().map(Self)
    }

    /// Cherche ce qui ressemble au motif, dans l'ordre du texte. Le motif bien écrit est trouvé
    /// aussi : c'est à celui qui appelle de l'écarter.
    pub fn chercher(&self, texte: &str) -> Vec<Ressemblance> {
        let trouvees = self.0.captures_iter(texte).filter_map(|trouve| {
            let nombre = trouve.iter().skip(1).flatten().next()?;
            Some(Ressemblance {
                nombre: sans_zeros(nombre.as_str()),
                place: trouve.get(0)?.range(),
            })
        });
        trouvees.collect()
    }
}

impl Motif {
    /// Écrit ce motif avec un nombre et un texte : `[{n}] {text}` donne « [2] Une note ».
    pub fn ecrire(&self, nombre: &str, texte: &str) -> String {
        let morceaux = self.morceaux.iter().map(|morceau| match morceau {
            Morceau::Lettres(lettres) => lettres.as_str(),
            Morceau::Case(Case::Nombre) => nombre,
            Morceau::Case(_) => texte,
        });
        morceaux.collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn trouver(motif: &str, texte: &str) -> Vec<String> {
        let Some(fautes) = Fautes::de(&Motif::lire(motif).unwrap()) else {
            return vec!["rien".to_string()];
        };
        let montrer = |r: &Ressemblance| format!("{}:{}", r.nombre, &texte[r.place.clone()]);
        fautes.chercher(texte).iter().map(montrer).collect()
    }

    #[test]
    fn mot_8_un_signe_oublie_ou_remplace_est_reconnu() {
        let texte = "a[2 b3] c(4] d[05) e[ 6 ] 7 (8)";
        let attendu = ["2:[2", "3:3]", "4:(4]", "5:[05)", "6:[ 6 ]"];
        assert_eq!(trouver("[{n}]", texte), attendu);
        assert_eq!(trouver("{{n}}", "a{2 b3}"), ["2:{2", "3:3}"]);
        assert_eq!(trouver("note [{n}] {text}", "[2 Deux"), ["2:[2"]);
        // Un seul signe : sans lui, il ne reste qu'un nombre.
        assert_eq!(trouver("{n}) {text}", "1 Un, 2) Deux"), ["2:2)"]);
        assert_eq!(trouver("{n}", "1"), ["rien"]);
        assert_eq!(trouver("{superscript}", "²"), ["rien"]);
    }

    #[test]
    fn un_motif_se_recrit_avec_son_nombre() {
        let motif = Motif::lire("[{n}] {text}").unwrap();
        assert_eq!(motif.ecrire("2", "Deux."), "[2] Deux.");
    }
}
