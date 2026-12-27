# Librifix - Open Source Software
# Copyright (C) 2025 Bernard Langlet
#
# This program is free software; you can redistribute it and/or modify
# it under the terms of the GNU General Public License as published by
# the Free Software Foundation; either version 3 of the License, or
# (at your option) any later version.
#
# This program is distributed in the hope that it will be useful, but WITHOUT ANY WARRANTY;
# without even the implied warranty of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.
# See the GNU General Public License for more details.
#
# You should have received a copy of the GNU General Public License along with this program.
# If not, see <http://www.gnu.org/licenses/>.

#       FONCTION DU SCRIPT:
#  Reconnaissance des noms de fichiers de l'utilisateur dans toutes les langues prévues par
# lang/files_name.json, et renommage vers les noms internes: chapter 01.txt -> chapitre1.txt.
# Utilisation: noms_fichiers.py verifier <dossier>   Affiche les problèmes en JSON, sans rien modifier
#              noms_fichiers.py renommer             Convertit les textes de temp/workdir en UTF-8
#                                                    et renomme les fichiers
#  Tous les noms sont acceptés quelle que soit la langue du livre. Un nom doit correspondre
# exactement à la liste, avec un seul numéro pour les chapitres et compléments: rien n'est deviné.


import json
import os
import re
import sys
import unicodedata
from pathlib import Path
from LibFix import encodage, utils
from LibFix.ordre import NUMEROTES

NOMS_JSON = "lang/files_name.json"
WORKDIR = "temp/workdir"
COUVERTURES_JSON = "temp/couvertures.json"
METADATA_JSON = "temp/metadata.json"

IMAGES = (".jpg", ".jpeg", ".png", ".gif")
COUVERTURES = ("cover", "4cover")
PAGE_DE_GARDE = "page_de_garde"

# Lettres que unicodedata ne décompose pas en lettre + accent
LETTRES = str.maketrans({
    "æ": "ae", "œ": "oe", "ø": "o", "ł": "l", "đ": "d", "ð": "d", "þ": "th", "ı": "i",
})

# Minuscules sans accents
def simplifier(nom):
    nom = unicodedata.normalize("NFKD", nom.casefold())
    return "".join(c for c in nom if not unicodedata.combining(c)).translate(LETTRES)

# Garder seulement les lettres et les chiffres
def compacter(nom):
    return "".join(c for c in simplifier(nom) if c.isalnum())

# Charger les noms reconnus: {nom compacté: type de fichier}
def charger_noms():
    with open(NOMS_JSON, "r", encoding="utf-8") as f:
        listes = json.load(f)

    noms = {}
    for type_fichier, liste in listes.items():
        if type_fichier == "Commentaire":
            continue
        for nom in liste:
            if nom.startswith("--"):    # Séparateur de langue
                continue
            cle = compacter(nom)
            if noms.setdefault(cle, type_fichier) != type_fichier:
                raise ValueError(f"{NOMS_JSON}: « {nom} » désigne à la fois {noms[cle]} et {type_fichier}")
    return noms

# Nom interne sans extension (chapitre1, preface...), ou None
def reconnaitre(nom, noms):
    type_fichier = noms.get(compacter(nom))
    if type_fichier and type_fichier not in NUMEROTES:
        return type_fichier

    # Les numéros sont cherchés avant de retirer les espaces: "chapitre 1 2" n'est pas le 12
    nom = simplifier(nom)
    numeros = re.findall(r"[0-9]+", nom)
    if len(numeros) == 1:
        type_fichier = noms.get(compacter(re.sub(r"[0-9]+", "", nom)))
        if type_fichier in NUMEROTES:
            return f"{type_fichier}{int(numeros[0])}"
    return None

# Renvoie {fichier: nom interne}, {nom interne: [fichiers en double]} et [fichiers .txt inconnus]
def analyser(dossier):
    noms = charger_noms()
    dossier = Path(dossier)
    trouves = {}
    inconnus = []

    for racine, sous_dossiers, fichiers in os.walk(dossier):
        sous_dossiers.sort()
        for fichier in sorted(fichiers):
            chemin = (Path(racine) / fichier).relative_to(dossier)
            extension = chemin.suffix.lower()
            if fichier.startswith("."):
                continue

            # Seuls les fichiers placés directement dans le dossier de travail sont traités
            interne = reconnaitre(chemin.stem, noms) if len(chemin.parts) == 1 else None

            if extension == ".txt":
                if interne is None or interne in COUVERTURES or interne == PAGE_DE_GARDE:
                    inconnus.append(str(chemin))
                    continue
            elif extension in IMAGES:
                if interne not in COUVERTURES:
                    continue
            elif extension != ".xhtml" or interne != PAGE_DE_GARDE:
                continue
            trouves.setdefault(interne, []).append((str(chemin), interne + extension))

    renommages = {}
    doublons = {}
    for interne, fichiers in trouves.items():
        if len(fichiers) > 1:
            doublons[interne] = [fichier for fichier, _ in fichiers]
        else:
            renommages[fichiers[0][0]] = fichiers[0][1]
    return renommages, doublons, inconnus

def est_texte(fichier):
    return Path(fichier).suffix.lower() == ".txt"

# Afficher les problèmes en JSON pour verif_noms.sh (pas de log ici: il s'affiche aussi sur stdout)
def verifier(dossier):
    renommages, doublons, inconnus = analyser(dossier)
    langue = utils.check_json_value(METADATA_JSON, "language")
    illisibles = [fichier for fichier in renommages if est_texte(fichier)
                  and encodage.decoder((Path(dossier) / fichier).read_bytes(), langue) is None]
    print(json.dumps({"doublons": doublons, "inconnus": inconnus, "illisibles": illisibles},
                     ensure_ascii=False))

# Convertir les textes de la copie de travail en UTF-8 sans BOM
def convertir_textes(dossier, fichiers):
    langue = utils.check_json_value(METADATA_JSON, "language")
    for fichier in filter(est_texte, fichiers):
        octets = (dossier / fichier).read_bytes()
        resultat = encodage.decoder(octets, langue)
        if resultat is None:
            utils.log_message("ERROR", f"│ Encodage non reconnu : {fichier}")
            sys.exit(1)
        texte, origine = resultat
        if texte.encode("utf-8") != octets:
            (dossier / fichier).write_bytes(texte.encode("utf-8"))
            utils.log_message("INFO", f"│ Texte converti en UTF-8 : {fichier} ({origine})")

# Convertir et renommer les fichiers de la copie de travail
def renommer():
    dossier = Path(WORKDIR)
    renommages, doublons, inconnus = analyser(dossier)

    if doublons:
        for interne, fichiers in doublons.items():
            utils.log_message("ERROR", f"│ Plusieurs fichiers pour {interne} : {', '.join(fichiers)}")
        sys.exit(1)

    # Fichiers écartés par l'utilisateur, et fichiers cachés comme ._chapitre1.txt
    for fichier in inconnus:
        (dossier / fichier).unlink()
        utils.log_message("WARNING", f"│ Fichier texte non reconnu, ignoré : {fichier}")
    for fichier in dossier.rglob(".*"):
        if fichier.is_file():
            fichier.unlink()

    # Avant le renommage, pour que le log cite les noms d'origine
    convertir_textes(dossier, renommages)

    # En deux étapes: Chapitre1.txt et chapitre1.txt sont le même fichier sur certains systèmes
    a_renommer = {ancien: nouveau for ancien, nouveau in renommages.items() if ancien != nouveau}
    for i, ancien in enumerate(a_renommer):
        (dossier / ancien).rename(dossier / f".librifix-{i}")
    for i, (ancien, nouveau) in enumerate(a_renommer.items()):
        (dossier / f".librifix-{i}").rename(dossier / nouveau)
        utils.log_message("INFO", f"│ Fichier reconnu : {ancien} -> {nouveau}")

    # Nom d'origine des couvertures, au cas où un texte les cite (voir traitement_images.sh)
    couvertures = {nouveau: ancien for ancien, nouveau in a_renommer.items()
                   if Path(nouveau).stem in COUVERTURES}
    with open(COUVERTURES_JSON, "w", encoding="utf-8") as f:
        json.dump(couvertures, f, ensure_ascii=False, indent=4)

if __name__ == "__main__":
    if len(sys.argv) == 3 and sys.argv[1] == "verifier":
        verifier(sys.argv[2])
    elif len(sys.argv) == 2 and sys.argv[1] == "renommer":
        renommer()
    else:
        print("Usage : python3 noms_fichiers.py verifier <dossier> | renommer")
        sys.exit(1)
