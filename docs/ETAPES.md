# Étapes

Chaque étape donne quelque chose qui marche et que tu peux essayer. On ne commence pas la suivante tant que la précédente n'est pas relue, testée et commitée.

**En cours : finir les étapes 1 et 2.** Leurs lots, 1.1 à 1.42 et 2.1 à 2.15, sont écrits. Restent les contrôles sur les trois systèmes, un essai sur de vrais livres et sur de vraies liseuses. L'étape 0 est finie depuis le 28 décembre 2026.

Ce que chaque étape doit prouver est détaillé dans `CAHIER-DES-CHARGES.md`, section 11.

| Étape | Ce que tu peux faire à la fin | Ce que tu apprends en Rust |
|---|---|---|
| **0. Installer** | `cargo run` affiche la version. Les contrôles automatiques tournent sur GitHub | cargo, crates, modules, tests |
| **1. Langage commun et lecture** | `librifix inspect` lit le même chapitre écrit avec `[1]`, `{1}` ou `(1)` | `String` et `&str`, possession et emprunt, `enum`, `match`, `Result` |
| **2. Un premier epub** | `librifix build mon_dossier` fabrique un epub complet : texte, notes, images, couvertures, tables, métadonnées. Les tests le vérifient avec epubcheck | traits, bibliothèques XML et zip, gestion d'erreurs |
| **3. Projets et modules externes** | Les projets, leurs modèles et la reprise du travail existent. `librifix review` pose les questions, montre la conséquence de chaque réponse et retient les choix. `build` vérifie le livre avec epubcheck. Un petit module en Python s'ajoute sans recompiler | JSON ligne par ligne, lancer un programme, verrous |
| **4. Un vrai livre** | Feuilles de style et polices de l'utilisateur, styles au choix, accessibilité. Un livre peut aussi venir de fichiers `.md`, `.html` ou `.xhtml`, adaptés ou conservés | à préciser |
| **5. Vieux txt** | `librifix detect` reconnaît la convention. Lignes recollées, mots coupés réparés, numéros de page retirés, notes de bas de page retrouvées | expressions régulières, algorithmes sur le texte |

**La 2.0 sort ici** : un core au terminal, complet pour les textes. La v1.3 reste disponible pour qui veut des fenêtres en attendant.

**Avant de la sortir**, deux relectures complètes, en plus des tests de chaque lot :

- **les logs** : sur de vrais livres, y compris abîmés, chaque problème doit s'expliquer avec `--debug` seul, sans lire le code ;
- **l'aide et le guide**, vers lequel le README renverra.

Ensuite, chaque chantier est indépendant et sort à son rythme :

| Chantier | Dépend de |
|---|---|
| **Gui** en Qt 6 : choisir, voir les signalements, aperçu du livre | la 2.0 |
| **Pages numérisées** : nettoyage à la ScanTailor, OCR avec Tesseract | la 2.0, puis la gui pour corriger les zones |
| **Webui** | la 2.0 |
| **Lire `.docx`, `.odt` et `.epub`** | la 2.0 |
| **Lire les `.pdf`** | la 2.0, et les pages numérisées pour ceux qui sont scannés |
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

On commence par le langage commun, parce que tout le reste le parle. Douze petits lots :

| Lot | Contenu |
|---|---|
| **1.1** | Le texte brut : des fichiers et leurs lignes, lus et réécrits en JSON sans rien perdre |
| **1.2** | Le livre, avec tous ses éléments, lu et réécrit de la même façon |
| **1.3** | Les identifiants des parties, des blocs et des notes |
| **1.4** | Les signalements, et ce qu'est un module |
| **1.5** | Le module `import` : des fichiers, quel que soit leur encodage, deviennent des lignes. Un premier `inspect` les montre |
| **1.6** | Lire les réglages et leur héritage (`base`) |
| **1.7** | Une erreur claire, avec sa ligne, en cas de faute de frappe dans un réglage |
| **1.8** | Les motifs : transformer `[{n}]` en recherche dans un texte |
| **1.9** | Le module `reader` : reconnaître les fichiers, les titres, les paragraphes |
| **1.10** | `reader` : les notes |
| **1.11** | `reader` : italique, gras, intertitres, séparations |
| **1.12** | `inspect` complet : français et anglais, `--json`, logs |

Les conventions des notes, des intertitres et du style ont été réglées sur les livres d'exemple de la v1.3.

Dix-huit lots s'y ajoutent, pour que les titres et les conventions se reconnaissent avec le moins de signes possible :

| Lot | Contenu |
|---|---|
| **1.13** | Les noms de fichiers dans 26 langues. Ceux de l'utilisateur s'ajoutent. `index.txt` est la table des matières |
| **1.14** | L'analyse du livre entier, avant de le lire : les paragraphes ont-ils un alinéa ? combien d'espaces ou de tabulations par niveau ? combien de niveaux de titres ? Elle le montre, sans changer encore la lecture |
| **1.15** | Les intertitres par alinéa, d'après cette analyse : un alinéa, titre 2 ; deux, titre 3. Ou `##` à `######`, jamais les deux à la fois |
| **1.16** | La table des matières : ses niveaux, et chaque titre retrouvé dans son chapitre. Un titre introuvable est signalé |
| **1.17** | Les divisions (« Première partie ») et l'ordre des chapitres, tirés de cette table |
| **1.18** | Les noms de divisions dans les 26 langues, et des doutes plus clairs sur la structure |
| **1.19** | Les dossiers. Un par partie est la convention recommandée, pas obligatoire : `partie1/chapitre1.txt`, avec une numérotation qui peut repartir à 1. `partie1.txt` donne le titre et l'introduction de la partie. Notes et images sont cherchées d'abord près de leur texte |
| **1.20** | Les notes écrites à la fin d'un texte, trouvées sans rien régler (NOT-2, NOT-11) |
| **1.21** | `librifix help`, les options `-v`, `-d` et `-q`, et les décisions de `reader` dans les logs (CMD-17, QUA-7) |
| **1.22** | Couper `partie1.txt` en chapitres, et signaler les chapitres trouvés dans un autre fichier (FIC-16) |
| **1.23** | Les notes d'une partie ou du livre entier, réparties par chapitre (NOT-12) |
| **1.24** | Croiser les dossiers et la table des matières. Les dossiers donnent le contenu, la table les titres et l'ordre. Une contradiction est à vérifier : l'utilisateur choisit (FIC-18). `partie1.txt` sans dossier peut alors servir, si la table cite ses chapitres |
| **1.25** | `inspect --issues` : tous les doutes, numérotés et rangés par sujet, chacun avec ses réponses possibles. Ce qui manque, comme une image absente, vient en premier (SIG-8, SIG-9, CMD-19) |
| **1.26** | `inspect --answer` : donner une réponse dans la commande et relire le livre avec elle. D'abord pour la structure et ce qui manque (SIG-10, SIG-11, CMD-21) |
| **1.27** | `inspect --preview` : montrer les conséquences de chaque réponse avant de la choisir (CMD-20) |
| **1.28** | `librifix convention` : lister, montrer, créer et vérifier une convention |
| **1.29** | Le manuel, lu aussi avec `librifix help` : commencer, préparer son livre, régler les doutes, toutes les commandes, en cas de problème (CMD-18) |
| **1.30** | Le manuel, page par sujet : fichiers, texte, notes, table des matières, conventions avec tous les réglages, et comment ça marche |

Douze derniers lots rendent cette étape fiable avant de passer à l'epub :

| Lot | Contenu |
|---|---|
| **1.31** | Détecter tout texte perdu : chaque ligne des sources est cherchée dans le livre (SIG-12). Des livres au hasard le vérifient dans les tests |
| **1.32** | Corriger les pertes à leur source : les titres écrits au-dessus de notes partagées (NOT-12) |
| **1.33** | Remettre une ligne perdue après sa voisine et la signaler, ou bloquer le livre |
| **1.34** | Réunir les fonctions répétées de `reader` |
| **1.35** | `librifix-outils`, la bibliothèque commune au core et aux modules |
| **1.36** | Les titres : une image en première ligne reste une image, un paragraphe en première ligne est un doute, une dédicace n'a pas de titre |
| **1.37** | Les signes entre « Chapitre 1 » et son titre se règlent dans la convention |
| **1.38** | Des défauts isolés : HTML dans les notes, projet sans `sources/`, dossiers cachés, apostrophes de Windows, numéros démesurés |
| **1.39** | Des livres de test, un par cas, chacun avec son résultat attendu |
| **1.40** | Découper `reader` en sous-dossiers, sans changer ce qu'il fait |
| **1.41** | Les appels et les notes mal écrits, comme `[2` ou `2]` |
| **1.42** | Les noms de fichiers et d'images presque justes |

La relecture du livre se fait en deux temps. Ici, les bases : les réponses possibles, leur application et leurs conséquences. À l'étape 3, avec les projets : le dialogue `librifix review` (CMD-16), les réponses enregistrées (PRJ-17), et celles des notes et du texte.

L'étape est finie quand le même chapitre, écrit dans trois conventions, donne le même `Livre`, hors indication d'origine.

## Étape 2 en détail

Le core d'abord, puis `epub`. Un vrai epub sort dès le lot 2.3. Ensuite, chaque lot l'enrichit, et chacun doit laisser un epub valide.

| Lot | Où | Contenu |
|---|---|---|
| **2.1** | core, contrat | Fabriquer jusqu'au bout : l'opération `construire`, le dossier d'une `publication` (MOD-25), `epubcheck` qui peut manquer (MOD-3), et `ecriture.rs`, qui pose le livre fini sans jamais en laisser un à moitié écrit (PRJ-6, PRJ-7). Essayé avec un petit module de test |
| **2.2** | core, commande | Les métadonnées : les recevoir de la commande, des préférences, du projet ou de la fiche du dossier, les contrôler, les garder dans les deux cas, et les écrire dans le livre avant `epub`. La gui et la webui appelleront les mêmes opérations (MET-1 à 10, LIV-12) |
| **2.3** | `epub`, commande | `librifix build`, et un premier epub : des chapitres, leurs paragraphes, les fichiers techniques et l'archive. Le module décide tout avant d'écrire (EPB-27). Les tests lancent epubcheck |
| **2.4** | `epub` | Tout le texte : styles, intertitres, séparations, divisions, et une page par partie |
| **2.5** | `epub` | Les notes : une page par chapitre, à la fin du livre, avec les liens aller et retour (EPB-3, EPB-4, EPB-19) |
| **2.6** | `epub` | Les images avec leur légende, placées comme en v1 (EPB-23), les couvertures et la page de garde |
| **2.7** | `epub` | Les deux tables, toutes les métadonnées, l'identifiant stable et les mots ajoutés dans la langue du livre (EPB-21, EPB-24, EPB-25) |
| **2.8** | `epub` | La feuille de style par défaut, proche de celle de la v1 et lisible sur une liseuse EPUB 2 (EPB-14, EPB-26) |
| **2.9** | tout | Le contrôle final : tous les livres de test passent epubcheck, leur texte est comparé, la vitesse est mesurée (QUA-1), et le livre d'exemple est comparé à celui de la v1.3. Le manuel est complété |
| **2.10** | `images`, core | Le module `images`, avant `epub`. Il était prévu à l'étape 4 : sans lui, un epub pèse dix fois trop lourd |
| **2.11** | `images` | Réduire les images trop grandes, et redresser celles dont le fichier dit qu'elles sont couchées (IMG-6, IMG-10) |
| **2.12** | `images` | Choisir le format le plus léger, sans toucher aux animations (IMG-7 à IMG-9) |
| **2.13** | tout | Tous les réglages dans le manuel, epubcheck, et le poids comparé à celui de la v1.3 |
| **2.14** | `reader` | Bloquer un livre qui perdrait une page `.xhtml`, en attendant de savoir la lire (FIC-21), et passer la version en `2.0.0-alpha.2` |
| **2.15** | `epub`, `reader` | Un XHTML et une feuille de style sans rien de superflu, et un test qui le vérifie (EPB-14, EPB-30). Un chapitre dans un format non lu bloque le livre (FIC-22) |

Trois bibliothèques ont été ajoutées : `quick-xml` écrit et relit le XML, `zip` ferme l'archive, et `toml_edit` change un champ de `librifix.toml` sans perdre les commentaires.

Le module `images` en a ajouté trois : `image` lit et réduit, `jpeg-encoder` écrit des JPEG environ 20 % plus légers qu'elle, et `png` écrit des PNG à palette, qu'elle ne sait pas faire.
