# Architecture

## Vue d'ensemble

```
        terminal          gui (Qt)          webui (navigateur)
            │                 │                    │
            └─────────────────┼────────────────────┘
                              ▼
                            core
       langage commun, projet, chaîne, compte rendu
                              │
       ┌──────────┬───────────┼───────────┬──────────┐
       ▼          ▼           ▼           ▼          ▼
    import     reader        epub        ocr        ia ...
                         les modules
```

- **Le core fait le lien.** Il définit la langue que parlent les modules et les fait travailler ensemble. Il ne sait ni ce qu'est un `[1]`, ni ce qu'est un epub.
- **Les modules travaillent.** Chacun fait une seule chose.
- **Les interfaces pilotent.** Elles demandent au core et affichent ses réponses.

## Le rôle du core

Le core garde ce dont Librifix ne peut pas se passer, et rien d'autre :

1. **Le langage commun.** C'est sa raison d'être. Il comprend le format du livre et le contrat d'échange : ce qu'on demande à un module, ce qu'il répond. Deux modules qui ne se connaissent pas se comprennent parce qu'ils parlent cette langue.
2. **Le projet.** Où sont les sources, les réglages et le résultat. Il assemble les réglages venus des différents fichiers, sans savoir ce qu'ils veulent dire, et remet à chaque module ceux qui le concernent.
3. **La chaîne.** Lancer les modules dans l'ordre, vérifier qu'ils vont ensemble, reprendre après un arrêt.
4. **Le compte rendu.** Rassembler ce qui a été corrigé, ce qui est douteux et ce qui a échoué.

Un exemple avec une note écrite `{1}` :

| Qui | Ce qu'il sait |
|---|---|
| Le core | Le module `reader` a un réglage nommé `reference`. Il le transmet |
| `reader` | `{{n}}` veut dire « un nombre entre accolades ». Il trouve la note et écrit un `note_ref` dans le livre |
| `epub` | Il reçoit un `note_ref` et en fait un lien. Il ignore comment la note était écrite |

### Fixé maintenant, ou libre d'évoluer

Ce que d'autres vont utiliser doit être stable. Le reste peut changer quand on veut.

| Fixé maintenant | Libre d'évoluer |
|---|---|
| Un livre est fait de parties, de blocs et de notes, chacun avec un identifiant | Les sortes de blocs à ajouter : théâtre, formules... |
| Un module lit une matière et en rend une | La liste des matières |
| Demande et réponses en JSON, une ligne par message | De nouvelles actions et de nouveaux champs |
| Un numéro de version pour le format et pour le contrat | Ce qui se passe à l'intérieur du core et des modules |
| L'ordre de priorité des réglages | Les réglages de chaque module |

Deux règles rendent cette évolution possible :
- **Ajouter ne casse rien.** Un module laisse intact ce qu'il ne connaît pas et le recopie. Un vieux module continue donc de marcher avec un livre plus riche.
- **Un module a son coin à lui.** Il peut ranger ses propres informations dans `extensions`, sous son nom. Un OCR peut y noter sa fiabilité sans qu'on change le format. Si ça sert à tout le monde, on l'intègre un jour au langage commun.

Quand un changement casse vraiment quelque chose, le numéro de version augmente et le core sait convertir l'ancien format.

## Le core et le terminal

Le core est une bibliothèque Rust, et la commande `librifix` sa première interface. Tu n'utilises que la commande, mais cette séparation permet à la webui d'appeler le core sans passer par un terminal.

```
librifix detect mon_dossier        devine la convention
librifix inspect mon_dossier       montre ce qui est compris, sans rien écrire dans le projet
librifix build mon_dossier         déroule la chaîne et fabrique le livre
librifix new mon_livre             crée un projet et y copie tes textes
librifix template save mon_livre   garde les réglages d'un projet comme modèle
librifix run dehyphenate mon_livre lance un seul module
librifix modules                   liste les modules et ce qu'ils acceptent
librifix add dehyphenate mon_livre active un module, à sa place logique
librifix config                    montre chaque réglage et d'où il vient
librifix update mon_livre          remet à jour la copie de la convention
librifix install epubcheck         télécharge epubcheck, pour vérifier les livres
```

Avec `--json`, les réponses sont faites pour être lues par un programme : c'est par là que passe la gui.

Les codes de sortie sont dans le cahier des charges, section 8.

## Ce qui circule entre les modules

Un module reçoit une matière et en rend une. Seul un module de contrôle ne rend rien (`output = "none"`). Il n'y a que cinq matières :

| Matière | Contenu |
|---|---|
| `source` | le dossier de l'utilisateur, en lecture seule |
| `pages` | des images de pages |
| `text` | du texte brut, ligne par ligne, avec sa page, sa position et sa fiabilité si on les connaît, et les fichiers qui l'accompagnent (images, `.xhtml`) |
| `book` | le livre structuré : parties, titres, paragraphes, notes, images |
| `publication` | le résultat : un seul fichier, l'epub |

Chaque matière est un dossier. Pour un livre : `book.json` et ses images. Pour du texte brut : `text.json` et les fichiers qui l'accompagnent.

```
textes :   source ─ import ─► text ─ corrections ─► text ─ reader ─► book ─ images ─► book ─ epub ─► publication ─ epubcheck
pages :    source ─ import des pages ─► pages ─ nettoyage ─► pages ─ ocr ─► text ─ corrections ─► ...
```

Les fichiers `.md`, `.html` et `.xhtml` suivront le premier chemin (étape 4) : `import` transmet leurs lignes, et `reader` les comprend selon leur extension. Un import par format perdrait les titres et les notes qu'ils marquent déjà, et empêcherait de les mélanger dans un livre.

Un livre numérisé rejoint donc le même chemin dès qu'il devient un `text`. Tout ce qu'on écrit pour les vieux txt lui sert aussi. Si `reader` ne suffit pas pour retrouver la structure de pages numérisées, un autre module qui prend un `text` et rend un `book` pourra prendre sa place.

**Pourquoi lire en deux fois.** `import` transforme des fichiers en lignes de texte, sans rien comprendre à ce qu'elles disent. `reader` applique la convention et en tire un livre. Entre les deux, on corrige ce qui dépend des lignes : mots coupés, numéros de page, titres courants. Après `reader`, ce serait trop tard : un `book` contient des paragraphes, et plus rien n'y dit où une ligne finissait. Un module peut toujours corriger un `book`, si ce qu'il cherche n'a pas besoin des lignes.

Le `book` est le cœur du projet. En Rust, l'essentiel est là. La version complète est dans `crates/librifix-contrat/src/livre.rs` :

```rust
pub struct Livre {
    pub format: u32,                // version du format, pour les modules externes
    pub metadonnees: Metadonnees,
    pub couverture: Option<String>, // le nom de l'image, dans media/
    pub parties: Vec<Partie>,
    pub extensions: Extensions,     // ce qu'un module ajoute, rangé sous son nom
    pub inconnus: Inconnus,         // les champs qu'on ne comprend pas, gardés et réécrits
}

/// Préface, chapitre, annexe... Seule une vraie division, comme « Première partie »,
/// en contient d'autres. Un intertitre est un bloc, pas une sous-partie.
pub struct Partie {
    pub id: String,
    pub genre: Genre,
    pub titre: Vec<Texte>,          // le niveau 1. Les intertitres commencent à 2
    pub sous_titre: Vec<Texte>,
    pub blocs: Vec<Bloc>,
    pub notes: Vec<Note>,
    pub titre_notes: Vec<Texte>,    // « Notes du chapitre 1 »
    pub sous_parties: Vec<Partie>,
    pub extensions: Extensions,
    pub inconnus: Inconnus,
}

pub struct Bloc {
    pub id: String,
    pub origine: Option<Origine>,   // fichier et ligne, ou page
    pub extensions: Extensions,
    pub contenu: Contenu,           // ses champs inconnus sont gardés dedans
}

pub enum Contenu {
    Paragraphe(Paragraphe),
    Intertitre(Intertitre),
    Liste(Liste),
    Citation(Citation),
    Poeme(Poeme),
    Tableau(Tableau),
    Image(Image),
    Separateur(Separateur),         // une coupure entre deux scènes : * * *
    Xhtml(Xhtml),                   // page fournie, conservée telle quelle sur demande
    Inconnu(Json),                  // une sorte ajoutée plus tard : gardée telle quelle
}

/// Chaque sorte a sa structure, avec ses champs. Par exemple :
pub struct Image {
    pub fichier: String,
    pub description: Option<String>, // None : inconnue. Vide : image décorative
    pub legende: Vec<Texte>,
    pub inconnus: Inconnus,
}

pub enum Texte {
    Brut(Brut),
    Italique(Groupe),               // un groupe contient d'autres morceaux de texte
    Gras(Groupe),
    Exposant(Groupe),
    Indice(Groupe),
    Lien(Lien),                     // vers une adresse, ou un endroit du livre
    RetourLigne(RetourLigne),
    Etranger(Etranger),             // un passage dans une autre langue
    AppelNote(AppelNote),           // l'identifiant de la note
    Inconnu(Json),
}

pub struct Note {
    pub id: String,
    pub marque: String,             // ce qui était écrit : 1, *, a
    pub blocs: Vec<Bloc>,
    pub extensions: Extensions,
    pub inconnus: Inconnus,
}
```

`[1]`, `{1}`, `(1)` et `¹` donnent tous le même `AppelNote`. Après la lecture, plus personne ne sait quelle convention était utilisée. Dans `book.json`, ces champs portent des noms anglais (`parts`, `blocks`, `note_ref`), comme tout ce que lisent les modules externes. La liste complète des éléments est dans le cahier des charges, section 5.

## Définir un module

Un module est un dossier avec une fiche, `module.toml` :

```toml
[module]
name = "ocr-tesseract"
version = "0.1.0"
contract = 1                       # version des règles d'échange
stage = "ocr"                      # sa catégorie, donc sa place logique
input = "pages"
output = "text"
actions = ["check", "run"]          # ce qu'il sait faire
metadata = ["language"]            # ce qu'il a besoin de savoir du livre
command = ["python3", "ocr.py"]   # absent pour un module interne

[options.language]
type = "text"
default = "fra"
```

Chaque réglage est déclaré sous `[options.son-nom]`, avec son type : `text`, `integer`, `boolean`, `list`, `table` (des noms libres, chacun avec un texte), ou `choice` avec ses `values`. Un réglage rangé dans une rubrique s'écrit `[options."notes.reference"]`. S'il accepte deux formes, il donne les deux : `type = ["choice", "list"]`. `merge = "add"` dit qu'une liste s'ajoute à celle du niveau précédent au lieu de la remplacer. `folder = "conventions"` dit que ce réglage nomme un fichier, à chercher dans ce dossier. `per-book = true` marque ce qui est propre à un livre, et qu'un modèle ne doit pas recopier.

Un module existe sous deux formes, avec la même fiche et les mêmes règles :

- **Interne**, écrit en Rust et compilé dans Librifix : rapide, toujours là. Il lit et écrit les mêmes dossiers qu'un module externe. Pour `import`, `reader`, les corrections, les images et l'epub.
- **Externe**, un programme séparé, dans le langage que tu veux, rangé dans `~/.local/share/librifix/modules/` si tu l'ajoutes, ou livré à côté de Librifix. Pour l'OCR, l'IA, epubcheck, ou un petit script à toi en Python ou en bash.

Un module externe reçoit une demande en JSON, sur son entrée standard :

```json
{"contract": 1, "action": "run", "input": "…/3-input", "output": "…/3-output",
 "options": {"language": "fra"}, "book": {"language": "fr"},
 "machine": {"threads": 8}}
```

Si l'utilisateur a déjà répondu à des doutes, la demande les contient dans `answers`, chacun avec son choix : `{"code": "missing-image", "file": "chapitre1.txt", "line": 12, "answer": {"code": "remove-line"}}`. Le module applique ceux qu'il reconnaît, et peut ignorer les autres : le core signale les réponses restées sans effet.

Il écrit son résultat dans le dossier `output`, et raconte ce qu'il fait sur sa sortie standard, une ligne JSON à la fois :

```json
{"type": "progress", "done": 12, "total": 300}
{"type": "report", "severity": "warning", "code": "unreadable-word", "page": 12}
{"type": "end"}
```

Un module de contrôle, comme `epubcheck`, ajoute son verdict : `{"type": "end", "verdict": "passed"}`. C'est ainsi que le core sait si un livre est conforme sans rien savoir de l'epub. Les trois verdicts sont `passed`, `failed` et `not-checked`.

Trois actions existent au départ :

- **`run`** : faire le travail. La seule obligatoire.
- **`check`** : vérifier le sens de ses réglages avant que la chaîne commence. Le core a déjà contrôlé leur nom et leur type avec la fiche : une faute comme `refrence` est trouvée sans lancer le module. Reste ce que lui seul peut juger, comme un motif mal écrit. Il répond par un `report` qui nomme le réglage, `"option": "notes.reference"`, et le core ajoute dans quel fichier et à quelle ligne.
- **`detect`** : regarder sa matière d'entrée et proposer des réglages. Quand tu tapes `librifix detect`, le core déroule la chaîne jusqu'au premier module qui connaît cette action, et la lui demande. Dans la chaîne habituelle, `import` lit les fichiers, puis `reader` devine la convention.

C'est fait pour tenir en une quinzaine de lignes de Python, ce qu'un module de test devra montrer (`ETAPES.md`). Deux autres solutions ont été écartées : les bibliothèques chargées à la volée, parce que Rust ne garantit pas leur compatibilité d'une version à l'autre, et WebAssembly, qui isole bien les modules mais complique l'accès au GPU et à Tesseract. WebAssembly pourra s'ajouter plus tard sans changer le contrat.

Sécurité : un module externe a les mêmes droits que toi sur la machine. Librifix ne lance donc que ceux que tu as installés et ceux livrés avec lui. Un livre reçu de quelqu'un peut demander un module par son nom, jamais apporter le sien.

## Donner un ordre, ou appeler

- **Un ordre** : la chaîne du projet, `steps = ["import", "dehyphenate", "reader", "images", "epub", "epubcheck"]`. Avant de commencer, le core vérifie que chaque sortie correspond à l'entrée suivante, et que chaque module est installé. Seul un contrôle final comme `epubcheck` peut manquer : le livre est alors annoncé « non vérifié ».
- **Une place automatique** : chaque module déclare sa catégorie (`stage`), et le core connaît l'ordre des catégories (cahier des charges, section 6). `librifix add dehyphenate mon_livre` l'insère donc au bon endroit et l'écrit dans le projet. Tu peux ensuite changer l'ordre à la main : le tien l'emporte. Installer un module ne l'active nulle part.
- **Un appel** : `librifix run dehyphenate mon_livre` lance un seul module, à partir de ce que l'atelier contient déjà (CMD-11).

Un module n'en appelle jamais un autre : seul le core le fait. Sinon, on ne pourrait plus en remplacer un sans casser les autres.

## GPU et IA

Le **GPU n'est pas un module** à part : il n'a rien à faire tout seul. C'est une capacité de la machine. Le module de nettoyage des pages ou celui de l'OCR l'utilise s'il sait le faire, et marche sans. Le jour où un premier module en aura besoin, le core pourra l'annoncer dans `machine` : ajouter un champ ne casse rien.

L'**IA, elle, donne de vrais modules** : un OCR par IA qui prend la place de Tesseract dans la chaîne, ou un module qui cherche les erreurs dans un `book`. Elle est locale et facultative. Elle signale et propose, sans réécrire le texte en silence.

## Le projet, sur le disque

Pour un livre simple, `librifix build mon_dossier` suffit. Pour un livre de 300 pages à numériser, il faut pouvoir s'arrêter et reprendre. `librifix new` crée alors un dossier de projet :

```
mon_livre/
├── librifix.toml       les réglages du livre
├── sources/            la copie de tes textes et de tes images
├── conventions/        la copie de la convention utilisée
├── work/               l'atelier : le résultat de chaque étape, gardé pour reprendre
└── output/             le livre fini
```

Pour plusieurs tomes, un **modèle de projet** garde les réglages communs, et `librifix new tome-2 --template ma-serie` les recopie.

Tes textes sont **copiés** dans `sources/` à la création du projet. Les originaux ne bougent pas, et ne servent plus : c'est dans `sources/` que tu corriges. Le projet contient ainsi tout ce qu'il lui faut, et peut être déplacé ou sauvegardé d'un bloc.

Si tu changes un réglage de l'epub, Librifix ne refait pas l'OCR : il repart de la dernière étape encore valable. On peut effacer `work/` sans rien perdre d'autre que du temps de calcul.

Reste à concevoir, avant la gui : où ranger tes corrections faites à la main, pour qu'une étape relancée ne les efface pas.

## Les interfaces

La gui et la webui sont des **programmes à part**, pas des modules. Un module fait une étape du travail et ne connaît pas les autres. Une interface pilote l'ensemble. Les mélanger obligerait le core à connaître des fenêtres.

- La **gui** lance la commande `librifix --json`. Elle peut donc être écrite avec la meilleure bibliothèque pour ça, quel que soit son langage.
- La **webui** est un petit serveur en Rust qui utilise la bibliothèque core. Il n'écoute que sur ta machine, sauf si tu décides de l'ouvrir.

Elles restent dans le même dépôt au début : quand les échanges changent, on corrige tout en même temps. On pourra les séparer une fois le contrat stable.

## Les dossiers du dépôt

```
librifix/
├── CLAUDE.md
├── Cargo.toml              liste des crates et règles communes
├── docs/
├── crates/
│   ├── librifix-contrat/   le langage commun : livre, signalements, échanges
│   ├── librifix-core/      projet et réglages, chaîne, compte rendu
│   ├── librifix-motifs/    les motifs comme `[{n}]`, partagés entre modules
│   ├── librifix-outils/    la bibliothèque maison : chemins, dossiers, espaces, noms proches
│   ├── librifix-cli/       la commande `librifix`
│   └── modules/            un crate par module interne, et la liste de tous
├── modules-externes/       ceux fournis avec Librifix : epubcheck, ocr...
├── interfaces/             gui et webui, le moment venu
├── conventions/            celles fournies avec Librifix
├── lang/                   traductions
└── tests/livres/           petits livres de test, un par cas
```

Un crate est à peu près une bibliothèque ou un programme. `librifix-contrat` et `librifix-core` forment ensemble le core. Le premier est séparé pour qu'un module n'ait besoin de connaître que la langue commune, pas celui qui l'appelle. `librifix-motifs` est un outil à côté : `reader` s'en sert, les modules de vieux txt et d'OCR aussi, mais pas le core.

`librifix-outils` est la bibliothèque maison, pour le core comme pour les modules. Un outil y entre s'il sert à au moins deux crates, et s'il ne sait rien des livres ni des conventions. Une fonction utile à un seul module reste dans ce module.

## Signalements et logs

Un **signalement** parle du livre et s'adresse à toi : *info* (corrigé, voilà quoi), *à vérifier* (passage douteux) ou *bloquant* (pas de livre sans décision, comme deux fichiers pour le chapitre 1). Un **log** parle du programme et sert à chercher un bug : discret par défaut, avec `--verbose` et `--debug`.

## Plusieurs threads

Avec `rayon`, dans les modules où ça compte : images et pages d'abord. Les résultats sont toujours remis dans l'ordre du livre.

## Les tests

- **Un petit test par règle** : un motif, un nom de fichier, un encodage.
- **Un petit livre par cas**, avec le résultat attendu, dans `tests/livres/` (voir son `LISEZMOI.md`). Les pièges connus de la v1 (guillemets, `&`, notes au-delà de 100, vieux encodages) en font partie.
- **Le même livre dans plusieurs conventions** doit donner le même résultat.
- **Aucun mot perdu** : `reader` cherche chaque ligne des sources à l'endroit du livre qui dit venir d'elle (SIG-12). Chercher seulement si chaque mot existe ne suffirait pas : un « de » perdu parmi mille passerait inaperçu. Des livres fabriqués au hasard, toujours les mêmes, le vérifient aussi par un autre chemin.
- **Chaque module externe** passe un test commun qui vérifie qu'il respecte le contrat.
