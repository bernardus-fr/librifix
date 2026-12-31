# Les livres de test

Un dossier par cas, chacun avec quelques textes très courts. Tu peux aussi les lire toi-même :

```sh
cargo run -- inspect tests/livres/images -v
```

`attendus/` contient, pour chaque livre, ce que Librifix doit en comprendre :

- chaque morceau du livre, avec son niveau et sa ligne dans les sources ;
- ce que dit `inspect -v` ;
- chaque question, ses réponses, et ce que chaque réponse changerait.

`cargo test --test livres` compare. Si une différence est voulue, cette commande récrit les fichiers :

```sh
LIBRIFIX_ACCEPT=1 cargo test --test livres
```

Relis ensuite `git diff tests/livres/attendus` : c'est la seule vérification qui reste.

## Ajouter un cas

Crée un dossier avec ses textes, puis lance la commande ci-dessus. Avec un `librifix.toml`, les textes vont dans `sources/`.

| Livre | Ce qu'il montre |
|---|---|
| `simple` | deux chapitres, rien d'autre |
| `crochets`, `accolades`, `parentheses` | le même livre dans trois conventions |
| `livre-complet` | toutes les sortes de parties, et les couvertures |
| `un-dossier-par-partie`, `une-partie-en-un-fichier` | les deux façons d'écrire un livre en parties |
| `table-des-matieres`, `table-qui-contredit` | la table de l'auteur, d'accord ou non avec les fichiers |
| `intertitres`, `intertitres-en-retrait`, `titres-douteux` | les titres |
| `notes-a-la-fin-du-texte`, `notes-du-livre-entier` | les notes, là où elles peuvent être |
| `notes-douteuses`, `notes-impossibles-a-repartir` | ce qui ne va pas dans les notes |
| `notes-mal-ecrites`, `noms-presque-justes` | les fautes de frappe |
| `images`, `styles`, `html`, `paragraphes-coupes` | le texte |
| `convention-a-soi`, `en-allemand` | une autre façon d'écrire, une autre langue |
| `vieux-encodages`, `illisible`, `fichiers-douteux`, `page-xhtml` | des fichiers abîmés, mal nommés, ou que Librifix ne sait pas encore lire |
