# Contexte

## Ce que Librifix veut être

Librifix prend de la matière brute et en fait un livre numérique propre, avec le moins de travail manuel possible. La matière peut être un texte déjà découpé, un vieux txt, des fichiers markdown ou HTML, ou des pages numérisées. Le résultat est un epub.

La v1 est née de scripts utiles mis bout à bout. Le projet repart de zéro : on garde le but, pas la structure ni les habitudes.

Les objectifs, du plus proche au plus lointain :

1. **Fabriquer** un epub conforme à partir de textes et d'images.
2. **Récupérer** un vieux txt ou une sortie d'OCR sans devoir le recoder à la main.
3. **Numériser** : partir d'images de pages, les nettoyer, lire le texte, retrouver la structure du livre.
4. **Diffuser** les livres : page web, catalogue, publication.
5. **Diffuser le programme** : l'installer facilement sous Linux, Windows et macOS, et permettre à d'autres d'écrire des modules.

## Les principes

**Le texte reste du texte.** On écrit presque comme sur une page ordinaire, avec le moins de signes possible. Ce que Librifix peut déduire ou régler ailleurs ne s'écrit pas dans le texte.

**Le programme s'adapte au texte, pas l'inverse.** Librifix a une convention par défaut, mais aucune n'est imposée. On peut décrire la sienne, et Librifix essaie d'abord de la deviner.

**Tout le travail est dans des modules.** Fabriquer un epub en est un parmi d'autres. Le core est la langue qu'ils ont en commun, et celui qui les fait travailler ensemble.

**Le terminal d'abord.** Tout ce que fait Librifix peut se faire en ligne de commande. Une interface graphique ne sait rien faire de plus, elle le rend plus facile.

**Le livre fabriqué peut être repris à la main.** Son XHTML est minimal, lisible et facile à modifier. L'apparence est toujours dans une feuille de style, jamais dans le HTML.

**Automatique ne veut pas dire opaque.**

| Confiance | Exemple | Ce que fait Librifix |
|---|---|---|
| Sûre | `(1)` alors que la note 1 existe et que les appels se suivent | Il corrige, et l'indique en info |
| Probable | Un nombre seul sur sa ligne, qui suit la numérotation des pages | Il corrige, et le liste à vérifier |
| Douteuse | `(1978)` alors qu'aucune note 1978 n'existe | Il ne touche à rien, et le liste |

**Les sources sont intouchables**, et aucun texte ne quitte la machine sans que tu l'aies demandé.

## La norme epub

- **EPUB 3.3**, la recommandation actuelle du W3C. La 3.4 est encore candidate en décembre 2026 : on la suit, on ne dépend pas de ses nouveautés.
- **Lisible en epub 2** : `toc.ncx` et section `guide`, images en JPEG, PNG ou GIF.
- **Vérifié par epubcheck** 5.4.0.
- **Accessible** : la norme EPUB Accessibility 1.1 impose de déclarer `accessMode`, `accessibilityFeature` et `accessibilityHazard`. Librifix ne déclare que ce qui est vrai, et signale les images sans vraie description.

## Hors sujet

Librifix ne remplace ni un traitement de texte, ni un éditeur d'epub comme Sigil, ni une bibliothèque comme Calibre. Pas de DRM.

## Décisions

Validées par Tom le 27 décembre 2026, sauf date indiquée. Une décision peut être rouverte, mais on le fait exprès : on en parle, puis on met ce tableau à jour.

| Sujet | Choix | État |
|---|---|---|
| Étapes | Un premier epub simple à l'étape 2, projets et modules externes à l'étape 3 | Décidé le 28 décembre |
| Langage | Rust, avec des étapes assez petites pour l'apprendre | Décidé |
| Point de départ | Zéro. La v1.3 n'est pas un modèle | Décidé |
| Core | Le langage commun des modules, le projet, la chaîne et le compte rendu. Rien d'autre. En ligne de commande d'abord | Décidé |
| Évolution | On fixe maintenant l'essentiel, le reste peut s'ajouter sans rien casser | Décidé |
| Projets | Un projet = un livre, avec des modèles de projet pour les séries | Décidé |
| Textes d'un projet | Copiés dans son dossier `sources/` à la création. C'est la copie qu'on corrige | Décidé le 28 décembre |
| Modules | Tout est module, faciles à ajouter, enchaînés ou appelés | Décidé |
| Place des modules | Automatique, selon onze catégories, ou choisie à la main. Installer un module ne l'active pas | Décidé le 28 décembre |
| Structure du livre | Un dossier par partie est recommandé, jamais obligatoire. Sinon, elle est déduite de la table des matières et des noms. Un doute est signalé, jamais tranché en silence | Décidé le 29 décembre |
| Table des matières contre fichiers | Aucun des deux ne l'emporte d'office. Une contradiction est une question posée à l'utilisateur, dans `review` | Décidé le 30 décembre |
| Relecture de la structure | Une personne la relit et la corrige avec `review`, puis dans la gui. Ses choix sont gardés dans le projet | Décidé le 29 décembre |
| Doutes | Rangés par sujet : ce qui manque, la structure, les notes, le texte, le reste. Le module trouve le doute et applique la réponse, le core range et compare, la commande dialogue | Décidé le 30 décembre |
| Conséquences d'une réponse | Montrées avant de choisir, une question à l'avance, sans calculer toutes les possibilités | Décidé le 30 décembre |
| Ce qui manque | Montré en premier. L'utilisateur corrige, ou ignore quand une échappatoire existe | Décidé le 30 décembre |
| Retrouver une question | Par un identifiant calculé à partir de son contenu, jamais par son numéro ni par sa ligne. Au moindre doute, la question est reposée | Décidé le 30 décembre |
| `review` en deux temps | Les réponses et leurs conséquences à l'étape 1, le dialogue et la sauvegarde à l'étape 3 | Décidé le 30 décembre |
| Table des matières de l'auteur | Si elle existe, elle donne les titres, leur niveau, l'ordre du livre et ses divisions | Décidé le 29 décembre |
| Format produit | L'epub, et lui seul. Une seule chaîne par livre. Un autre format pourra s'ajouter sans casser les projets existants | Décidé le 28 décembre |
| Conventions | Une par défaut, toutes réglables, interprétées par le module `reader` | Décidé |
| Lecture | En deux modules : `import` lit les fichiers, `reader` applique la convention. Les corrections de vieux txt passent entre les deux | Décidé le 28 décembre |
| Contenu d'un livre | Avec listes, vers, tableaux, liens, exposants et indices dès le départ | Décidé le 28 décembre |
| Intertitres | Des blocs dans leur partie. Les sous-parties sont réservées aux vraies divisions | Décidé le 28 décembre |
| Notes répétées | La note est écrite une seule fois dans les sources, et appelée autant de fois qu'on veut. Dans l'epub, un retour par appel, ou une copie par appel sur demande | Décidé le 28 décembre |
| Place des notes | Trouvées seules : fichier à part, fin du chapitre, fin de la partie ou du livre. Une vraie note est appelée dans le texte : sans cette preuve, rien n'est retiré | Décidé le 29 décembre |
| Notes dans l'epub | Dans un fichier séparé de leur chapitre, numérotées par chapitre. Un réglage garde les numéros de l'auteur | Décidé le 29 décembre |
| Place des pages de notes | À la fin du livre, comme en v1.3, pour ne pas couper la lecture entre deux chapitres | Décidé le 31 décembre |
| Formats lus | `.txt` d'abord. `.md`, `.html` et `.xhtml` à l'étape 4, `.docx`, `.odt` et `.epub` après la 2.0, `.pdf` en dernier. C'est `reader` qui les lit, pas un import par format : un livre peut ainsi les mélanger | Décidé le 1er janvier 2027 |
| Pages `.xhtml` fournies | Adaptées au livre par défaut, ou conservées telles quelles par un réglage | Décidé le 1er janvier 2027 |
| XHTML fabriqué | Minimal, lisible, facile à modifier à la main. Jamais de CSS dans le HTML | Décidé le 1er janvier 2027 |
| Epub 2 et 3 | Un seul fichier : un epub 3 que les anciennes liseuses savent lire. Pas de version epub 2 à part | Décidé le 31 décembre |
| Images dans l'epub | Placées comme en v1.3 pour l'instant, à droite puis à gauche, afin de comparer les résultats. À revoir ensuite | Provisoire, 31 décembre |
| Taille des images | Celle d'une liseuse de 8 pouces, 1440 × 1920, en réglage. Pas de liste d'appareils dans le code : elle vieillirait | Décidé le 31 décembre |
| Métadonnées | Reçues et gardées avec ou sans projet, par les mêmes opérations du core pour le terminal, la gui et la webui | Décidé le 31 décembre |
| Découpage de l'epub | Un seul module `epub`, du livre compris au fichier fini. `images` passe avant lui, et `epubcheck` après | Décidé le 31 décembre |
| Partie en un seul fichier | `partie1.txt` peut contenir ses chapitres. Librifix le coupe | Décidé le 29 décembre |
| Logs | Prioritaires : ils doivent permettre de contrôler finement le programme. Chaque décision y figure avec sa raison, et c'est testé. Relecture complète avant la 2.0 | Décidé le 29 décembre |
| Aide | Une aide par commande, et un guide court qui sert aussi d'aide au terminal | Décidé le 29 décembre |
| Convention d'un projet | Copiée dans le projet. Elle ne change que sur demande | Décidé le 28 décembre |
| Fichiers de configuration | Oui, en TOML, pour les conventions, les modules et les projets | Décidé |
| Forme des modules | Interne en Rust, ou programme externe dans n'importe quel langage | Décidé |
| Interfaces | Des programmes à part, pas des modules. Même dépôt au début | Décidé |
| Gui | Qt 6 avec des écrans en QML | Décidé |
| Webui | Serveur `axum`, pages en Svelte | Décidé |
| Contenu de la 2.0 | Le core complet au terminal, epub et vieux txt. Les interfaces sortent ensuite, à leur rythme | Décidé |
| Dépôt | Le même, branche `v2` créée vide. Pas de fusion avec la v1 : à la sortie de la 2.0, `v2` devient la branche principale | Décidé |
| Langue | Français pour le code et `docs/`. Anglais pour tout ce qui est public : README, CHANGELOG, commandes, fichiers de configuration, échanges JSON | Décidé |
| Licence | GPL v3 ou ultérieure | Décidé |

## Pourquoi ces bibliothèques

**Gui : Qt 6.** L'interface devra montrer des pages numérisées, avec un zoom fluide et des zones à déplacer à la souris, de longues listes de signalements, et un aperçu du livre.

| | Pour | Contre |
|---|---|---|
| **Qt 6 / QML** | Le plus complet. Images zoomables, tableaux, et un vrai moteur web pour l'aperçu de l'epub (QtWebEngine). Sigil et ScanTailor, proches de nos besoins, sont en Qt | N'est pas en Rust. Programme lourd à distribuer |
| **Slint** | Pensé pour Rust, léger, sous GPL. Le meilleur second choix | Rien trouvé sur un aperçu web. Glisser-déposer limité à l'intérieur de l'application dans la 1.17 |
| **Tauri** | Écrans en HTML et CSS, partagés avec la webui | Sous Linux, il dépend de WebKitGTK : fenêtres vides documentées avec NVIDIA, et remplacement par Chromium encore expérimental |
| **egui, iced** | Tout en Rust | Pas d'aperçu web intégré, plus de choses à construire soi-même |

Tauri aurait permis de n'écrire qu'une interface pour la gui et la webui, mais ce n'est pas le meilleur choix pour une gui sous Linux.

Relier Qt au core : les écrans sont en QML, et un petit programme les fait parler à la commande `librifix`. Le choix probable est **PySide6**, la version Python officielle de Qt. Le pont Rust, CXX-Qt, se dit encore en début de développement avec une API qui change souvent. À revoir quand on arrivera à cette étape. Le travail lourd reste en Rust dans les deux cas.

**Webui : axum et Svelte.** `axum` est un serveur web Rust très utilisé, qui appelle le core directement. Svelte reste proche du HTML, du CSS et du JavaScript que tu connais. React a plus de composants tout prêts, mais demande plus d'habitudes propres à lui. La différence de vitesse ne se verrait pas ici : c'est le core qui travaille. Le navigateur affiche déjà les epub dépliés, donc l'aperçu est presque gratuit.

Sources : [problèmes graphiques de Tauri sous Linux](https://v2.tauri.app/develop/debug/linux-graphics/), [Chromium dans Tauri](https://github.com/tauri-apps/tauri/issues/14963), [Slint 1.17](https://slint.dev/blog/slint-1.17-released), [CXX-Qt](https://github.com/KDAB/cxx-qt), [Qt for Python 6.12](https://www.qt.io/blog/qt-for-python-release-6.12-is-here). Le confort d'écriture et la maturité générale sont un avis, pas une mesure. Versions et normes vérifiées le 28 décembre 2026.
