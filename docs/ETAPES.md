# Étapes

Chaque étape donne quelque chose qui marche et que tu peux essayer. On ne commence pas la suivante tant que la précédente n'est pas relue, testée et commitée.

**En cours : l'étape 0.**

Ce que chaque étape doit prouver est détaillé dans `CAHIER-DES-CHARGES.md`, section 11.

| Étape | Ce que tu peux faire à la fin | Ce que tu apprends en Rust |
|---|---|---|
| **0. Installer** | `cargo run` affiche la version. Les contrôles automatiques tournent sur GitHub | cargo, crates, modules, tests |
| **1. Langage commun et lecture** | `librifix inspect` lit le même chapitre écrit avec `[1]`, `{1}` ou `(1)` | `String` et `&str`, possession et emprunt, `enum`, `match`, `Result` |
| **2. Un premier epub** | `librifix build mon_dossier` fabrique un epub simple, que les tests vérifient avec epubcheck | traits, bibliothèques XML et zip, gestion d'erreurs |
| **3. Projets et modules externes** | Les projets, leurs modèles et la reprise du travail existent. `build` vérifie le livre avec epubcheck. Un petit module en Python s'ajoute sans recompiler | JSON ligne par ligne, lancer un programme, verrous |
| **4. Un vrai livre** | Images, couvertures, langues, métadonnées complètes, accessibilité, styles au choix | threads avec rayon, traitement d'images |
| **5. Vieux txt** | `librifix detect` reconnaît la convention. Lignes recollées, mots coupés réparés, numéros de page retirés, notes de bas de page retrouvées | expressions régulières, algorithmes sur le texte |

**La 2.0 sort ici** : un core au terminal, complet pour les textes. La v1.3 reste disponible pour qui veut des fenêtres en attendant.

Ensuite, chaque chantier est indépendant et sort à son rythme :

| Chantier | Dépend de |
|---|---|
| **Gui** en Qt 6 : choisir, voir les signalements, aperçu du livre | la 2.0 |
| **Pages numérisées** : nettoyage à la ScanTailor, OCR avec Tesseract | la 2.0, puis la gui pour corriger les zones |
| **Webui** | la 2.0 |
| **Diffusion** : page web, catalogue | la 2.0 |
| **IA locale, GPU** | les pages numérisées |

Le mieux est de faire la gui puis les pages numérisées : corriger des zones de page sans les voir serait pénible.

## Étape 0 en détail

- Trois crates qui compilent, presque vides : `librifix-contrat` (le langage commun), `librifix-core`, `librifix-cli`. `librifix-motifs`, `import` et `reader` arrivent à l'étape 1.
- Les règles de `CLAUDE.md` vérifiées par `Cargo.toml` quand c'est possible (`unsafe`, et dans le core `unwrap`, `expect`, `panic!` et `println!`, sauf dans les tests).
- Un fichier GitHub Actions lance les contrôles sous Linux, Windows et macOS.
- Licence, README en anglais et `.gitignore`.

## Des essais à refaire en tests

Pendant la conception, plusieurs idées ont été essayées à la main, sans garder les fichiers. Elles doivent devenir des tests dans le dépôt :

- étape 1 : les trois conventions de `CONVENTIONS.md`, et un chapitre de 101 notes ;
- étape 3 : un module externe d'une quinzaine de lignes en Python.

## Étape 1 en détail

On commence par le langage commun, parce que tout le reste le parle :

1. Écrire les formats du livre, du texte brut et des signalements, les lire et les réécrire sans rien perdre.
2. Lire les réglages et leur héritage (`base`), avec une erreur claire en cas de faute de frappe.
3. Transformer un motif comme `[{n}]` en recherche dans un texte.
4. Écrire le module `import` : des fichiers, quel que soit leur encodage, deviennent des lignes de texte.
5. Écrire le module `reader` : les lignes d'un chapitre et de ses notes deviennent un `Livre`.
6. Afficher le résultat avec `inspect`, signalements compris.

L'étape est finie quand le même chapitre, écrit dans trois conventions, donne le même `Livre`, hors indication d'origine.
