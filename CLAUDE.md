# Librifix v2

Librifix est une chaîne de fabrication de livres numériques : on lui donne des textes, des images ou des pages numérisées, et il en tire un livre propre, en epub d'abord. Le projet repart de zéro, en Rust. Le core est la langue commune des modules et celui qui les fait travailler ensemble. Il s'utilise au terminal, et tout le reste s'y branche.

À lire avant de travailler :
- `docs/CONTEXTE.md` : les objectifs, les principes, les décisions prises
- `docs/CAHIER-DES-CHARGES.md` : ce que le core doit faire, exigence par exigence
- `docs/CONVENTIONS.md` : comment l'utilisateur décrit ses fichiers, et les fichiers de configuration
- `docs/ARCHITECTURE.md` : le core, les modules, les interfaces
- `docs/CORE-EN-DETAIL.md` : chaque fichier du core et le trajet d'un livre
- `docs/ETAPES.md` : l'étape en cours et ce qu'elle doit livrer

L'ancienne version (Python et bash) n'est pas un modèle : ne reprends ni sa structure ni ses conventions par réflexe. Elle reste utile pour ses pièges déjà rencontrés et ses listes de mots : `git show v1.3:lang/files_name.json`.

## Travailler avec Tom

- Tom gère git : ni commit, ni push, ni changement de branche. À la fin d'un lot, propose un message de commit.
- Français, tutoiement, réponses directes.
- Montre ton plan et attends son accord avant de modifier des fichiers.
- Un lot = une seule chose, assez petite pour être relue en une fois. Ne déborde pas sur l'étape suivante.
- Tom découvre Rust et connaît le C, Python, bash et le web. À la fin de chaque lot, explique la ou les notions Rust nouvelles à partir du code écrit, en comparant au C ou à Python. Entre deux écritures correctes, prends la plus lisible.
- Si une demande contredit ces documents, dis-le. Si une décision change, mets le document à jour dans le même lot.

## Règles qui ne se négocient pas

1. **Ne jamais modifier les sources de l'utilisateur.** Librifix les lit, et n'écrit que dans le dossier de projet et à l'endroit choisi pour le livre.
2. **Ne jamais perdre de texte en silence.** Tout ce qui est retiré ou ignoré produit un signalement.
3. **Dans le doute, garder le texte tel quel et signaler.**
4. **Ne jamais annoncer un succès qui n'en est pas un** : epub non créé, non conforme ou non vérifié, c'est dit clairement.
5. **Le core ne parle à personne** : pas de `println!`, pas de fenêtre, pas de question. Il renvoie un résultat et des signalements, l'interface les affiche.
6. **Le core ne comprend ni les conventions, ni les textes, ni l'epub.** Il connaît le format du livre, le projet, la chaîne et le compte rendu. Si un lot lui fait apprendre autre chose, la place de ce code est dans un module.
7. **Aucune convention en dur.** Une façon d'écrire une note, un titre ou un nom de fichier vient toujours d'un fichier de convention.
8. **Un module ne connaît que le contrat**, jamais un autre module.
9. **Un livre ne peut pas lancer de programme.** Son fichier de projet peut nommer un module installé, jamais donner une commande à exécuter.
10. **Ajouter au langage commun ne casse rien.** Un module recopie ce qu'il ne connaît pas. Changer le sens de l'existant demande l'accord de Tom.
11. **Le XHTML fabriqué est minimal et fait pour être repris à la main.** Rien de superflu : chaque balise, classe ou attribut a une raison. Il se lit, se comprend et se modifie facilement. Jamais de CSS dans le HTML, ni attribut `style` ni balise `<style>` : l'apparence est toujours dans une feuille de style (EPB-12, EPB-14, EPB-30).

## Règles de code

- Rust stable, édition 2024. `unsafe` interdit.
- Noms et commentaires en français, sans accents dans les noms : `lire_chapitre`, `AppelNote`. Les noms imposés par Rust restent en anglais (`new`, `from`, `Error`). Tout ce qui est public est en anglais : README, CHANGELOG, commandes, mots-clés TOML, clés JSON, noms de modules, codes de signalement.
- Dans le core, pas de `unwrap()`, `expect()` ni `panic!` hors des tests : les erreurs remontent par `Result`.
- Le XML et le XHTML passent toujours par une bibliothèque, jamais par des chaînes collées bout à bout.
- Le core ne lance que des modules. Epubcheck, Tesseract et les autres passent toujours par un module externe.
- Chemins avec `Path`, jamais de `/` écrit en dur : le code doit marcher sous Linux, Windows et macOS.
- Résultat reproductible : même livre et mêmes réglages donnent le même contenu, quel que soit le nombre de threads.
- Aucun texte destiné à l'utilisateur en dur dans le code : il va dans `lang/`.
- Nouvelle dépendance : seulement si elle évite un vrai travail, avec une licence compatible GPL v3, et ajoutée à `third_party_licenses.md`. Explique pourquoi avant de l'ajouter.

## Commentaires

Le code doit pouvoir être relu dans un an par quelqu'un qui débute en Rust.

- **En tête de chaque fichier** (`//!`) : son rôle en quelques lignes, et ce qu'il ne fait pas.
- **Sur chaque élément public** (`///`) : ce qu'il fait, ce qu'il rend, dans quels cas il échoue. Un petit exemple quand l'usage n'est pas évident : `cargo test` vérifie ces exemples, ils ne peuvent donc pas mentir.
- **Dans le code** : le pourquoi. Un choix surprenant, un piège, une limite, le numéro de l'exigence appliquée (`NOT-1`). Jamais une traduction de la ligne du dessous.
- Un passage difficile est d'abord simplifié. On le commente s'il reste difficile.
- Un commentaire se met à jour en même temps que le code. Pas de code mis en commentaire : git garde l'ancien.
- Un `TODO` dit ce qui manque et pourquoi ce n'est pas fait.

## Logs

Un log doit permettre de comprendre ce qui s'est passé sans relancer le programme. Il parle du programme ; ce qui concerne le livre est un signalement.

| Niveau | Pour | Visible |
|---|---|---|
| `error` | le travail s'arrête | toujours |
| `warn` | le programme continue, mais autrement que prévu | toujours |
| `info` | début et fin de chaque étape, avec durée et quantités | `--verbose` |
| `debug` | les décisions et leurs raisons | `--debug` |
| `trace` | le détail d'une boucle | sur demande, pour chercher un bug |

- Une phrase courte et fixe, puis les valeurs à part : `étape terminée module=reader duree=12ms`. On peut ainsi chercher et trier.
- Toujours de quoi retrouver l'endroit : module, fichier, ligne.
- Une erreur est écrite une seule fois, là où elle est traitée, avec sa cause.
- Jamais le texte du livre, sauf un court extrait en `debug`. Jamais de mot de passe ni de clé.
- Rien au-dessus de `trace` dans une boucle qui passe sur chaque mot ou chaque ligne.
- Les logs sont en français, comme le code.

## Avant de dire qu'un lot est fini

```
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

Vérifie les exigences du cahier des charges visées par le lot, et cite leurs numéros dans le nom ou le commentaire des tests. Chaque bug corrigé reçoit un test qui échouait avant. Dès l'étape 2, chaque epub fabriqué par les tests doit passer epubcheck sans erreur. Si quelque chose n'a pas pu être vérifié, dis-le.
