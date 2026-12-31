# Les images

Une photo ou une couverture pèse souvent plusieurs mégaoctets, bien plus que ce qu'une liseuse peut montrer. Librifix allège les images en fabriquant le livre. Tes propres fichiers ne changent jamais.

<!-- use: start -->

Pour placer une image dans ton texte, vois [Le texte](text.md). Pour la mettre à droite, à gauche ou au centre, vois [L'epub](epub.md).

## Ce que fait Librifix

- **Une image trop grande est réduite** à 1440 × 1920 pixels au plus, sans être déformée. Elle n'est jamais agrandie.
- **Un PNG ou un GIF devient ce qui pèse le moins.** Une photo devient un JPEG. Un dessin, une carte ou un schéma reste en général un PNG, car le JPEG brouille les traits et les petits textes : il n'est choisi que s'il pèse moins de la moitié.
- **Un JPEG qui a la bonne taille n'est pas touché** : le réécrire lui ferait perdre un peu de détail.
- **Un GIF ou un PNG animé n'est jamais touché**, sinon l'animation disparaîtrait. S'il est trop grand, c'est signalé.
- **Une photo couchée est redressée**, si son fichier dit dans quel sens la regarder.
- **La transparence devient du blanc** quand une image passe en JPEG, qui ne la connaît pas.

Avec `-v`, Librifix dit combien d'images ont été allégées, et ce que tu y gagnes. Avec `-d`, il donne le détail de chacune.

## Les réglages

Ils se donnent avec `--set images.`, ou sous `[options.images]` dans `librifix.toml` ou `config.toml`.

- `resize` : `true` réduit les images trop grandes, `false` garde leur taille.
- `max-width` et `max-height` : la largeur et la hauteur à ne pas dépasser, en pixels. `0` enlève cette limite.
- `convert` : `true` change le format d'une image si elle devient plus légère, `false` garde le sien. Un GIF n'est alors plus réduit.
- `jpeg-quality` : la qualité des JPEG, de `1` à `100`. `85` ne se distingue pas de l'original, `70` pèse moins lourd.
- `auto-rotate` : `true` redresse une photo couchée, `false` ignore ce que dit son fichier.

Une seule fois, pour essayer :

```sh
librifix build mon_livre --title "Alan Turing" --lang fr --set images.jpeg-quality=70
```

Pour tous tes livres, dans tes préférences :

```toml ~/.config/librifix/config.toml
[options.images]
max-width = 1860
max-height = 2480
```

Pour ne rien changer aux images :

```sh
librifix build mon_livre --force --set images.resize=false --set images.convert=false --set images.auto-rotate=false
```

## Choisir une taille

La valeur de départ remplit l'écran de la plupart des liseuses. Si tu fabriques un livre pour un appareil précis, donne la taille de son écran :

- Kobo Clara, 6 pouces : 1072 × 1448
- Kindle Paperwhite et Colorsoft, Kobo Libra, 7 pouces : 1264 × 1680
- Kobo Sage, 8 pouces : 1440 × 1920
- Kobo Elipsa 2E, 10,3 pouces : 1404 × 1872
- Kindle Scribe de 2024, 10,2 pouces : 1860 × 2480
- Kindle Scribe Colorsoft : 1980 × 2640

Ces tailles, relevées fin 2026 dans des comparatifs, sont à vérifier auprès du fabricant.

Une grande image coûte peu si elle est en JPEG : c'est surtout le changement de format qui allège un livre.
