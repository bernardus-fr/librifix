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
#              noms_fichiers.py renommer             Prépare temp/workdir: textes en UTF-8, fichiers
#                                                    renommés, anciennes notes converties si
#                                                    l'utilisateur l'a accepté, images introuvables
#                                                    retirées des textes
#  Tous les noms sont acceptés quelle que soit la langue du livre. Un nom doit correspondre
# exactement à la liste, avec un seul numéro pour les chapitres et compléments: rien n'est deviné.


import json
import os
import re
import sys
import unicodedata
from pathlib import Path
import convertir_notes
from LibFix import encodage, images, utils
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

# Images présentes: chemins relatifs, et couvertures sous leur nom d'origine et leur nom interne
def images_presentes(dossier, renommages):
    couvertures = {nom for noms in renommages.items() for nom in noms
                   if Path(nom).suffix.lower() in IMAGES}
    return images.lister(dossier) | couvertures

# Convertit les anciennes notes. textes: {nom interne: (nom affiché, texte)}
# Renvoie {nom interne: texte converti} et la liste des cas douteux
def convertir_anciennes_notes(textes):
    convertis = {}
    signalements = []
    for interne, (nom, texte) in sorted(textes.items()):
        if not interne.startswith("notes_"):
            continue
        interne_texte = interne.removeprefix("notes_")
        nom_chapitre, chapitre = textes.get(interne_texte, (interne_texte, None))
        resultat = convertir_notes.convertir_si_ancien(nom, texte, nom_chapitre, chapitre)
        if resultat is None:
            continue
        convertis[interne] = resultat[0]
        if chapitre is not None:
            convertis[interne_texte] = resultat[1]
        signalements += resultat[4]
    return convertis, signalements

# Afficher les problèmes en JSON pour verif_noms.sh (pas de log ici: il s'affiche aussi sur stdout)
def verifier(dossier):
    renommages, doublons, inconnus = analyser(dossier)
    langue = utils.check_json_value(METADATA_JSON, "language")
    illisibles = []
    textes = {}
    for fichier, interne in filter(lambda noms: est_texte(noms[0]), renommages.items()):
        resultat = encodage.decoder((Path(dossier) / fichier).read_bytes(), langue)
        if resultat is None:
            illisibles.append(fichier)
        else:
            textes[interne] = (fichier, resultat[0].replace("\r\n", "\n").replace("\r", "\n"))

    # Images introuvables, avec les chemins possibles si plusieurs sous-dossiers ont ce nom
    presentes = images_presentes(dossier, renommages)
    introuvables = []
    for interne, (fichier, texte) in textes.items():
        if interne.startswith("notes_"):
            continue
        for _, cite in images.lignes_images(texte):
            if images.trouver(cite, presentes) is None:
                possibles = images.homonymes(cite, presentes)
                ligne = f"{fichier} : {cite}" + (f" ({' / '.join(possibles)} ?)" if possibles else "")
                if ligne not in introuvables:
                    introuvables.append(ligne)

    convertis, signalements = convertir_anciennes_notes(textes)
    print(json.dumps({
        "doublons": doublons, "inconnus": inconnus, "illisibles": illisibles,
        "introuvables": introuvables,
        "anciennes_notes": [textes[nom][0] for nom in convertis if nom.startswith("notes_")],
        "a_verifier": [endroit + (f" : {passage}" if passage else "")
                       for endroit, _, passage in signalements],
    }, ensure_ascii=False))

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

# Convertir les notes (1) en [1] dans la copie de travail
def convertir_notes_copie(dossier, internes):
    textes = {nom: (nom, (dossier / nom).read_text(encoding="utf-8")) for nom in internes}
    convertis, signalements = convertir_anciennes_notes(textes)
    for nom, texte in convertis.items():
        (dossier / nom).write_text(texte, encoding="utf-8")
        utils.log_message("INFO", f"│ Anciennes notes converties : {nom}")
    for endroit, motif, passage in signalements:
        utils.log_message("WARNING", f"│ Notes à vérifier : {endroit} - {motif} {passage}".rstrip())

# Retirer des textes les lignes des images introuvables, légende comprise: un appel de note resté
# dans la légende donnerait un lien cassé. Retirer aussi de la copie les images des sous-dossiers
# qui ne sont citées nulle part (originaux, brouillons...)
def preparer_images(dossier, internes, presentes):
    citees = set()
    for nom in internes:
        if nom.startswith("notes_"):
            continue
        texte = (dossier / nom).read_text(encoding="utf-8")
        absentes = set()
        for i, cite in images.lignes_images(texte):
            chemin = images.trouver(cite, presentes)
            if chemin is None:
                absentes.add(i)
                utils.log_message("WARNING", f"│ Image introuvable, retirée de {nom} : {cite}")
            else:
                citees.add(chemin)
        if absentes:
            lignes = [ligne for i, ligne in enumerate(texte.split("\n")) if i not in absentes]
            (dossier / nom).write_text("\n".join(lignes), encoding="utf-8")

    for chemin in list(dossier.rglob("*")):
        relatif = chemin.relative_to(dossier)
        if (len(relatif.parts) > 1 and chemin.is_file() and chemin.suffix.lower() in IMAGES
                and relatif.as_posix() not in citees):
            chemin.unlink()
            utils.log_message("DEBUG", f"│ Image de sous-dossier non citée, ignorée : {relatif}")

# Préparer les fichiers de la copie de travail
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

    internes = [nouveau for nouveau in renommages.values() if est_texte(nouveau)]
    if utils.check_json_value(METADATA_JSON, "convertir_notes"):
        convertir_notes_copie(dossier, internes)
    preparer_images(dossier, internes, images_presentes(dossier, renommages))

if __name__ == "__main__":
    if len(sys.argv) == 3 and sys.argv[1] == "verifier":
        verifier(sys.argv[2])
    elif len(sys.argv) == 2 and sys.argv[1] == "renommer":
        renommer()
    else:
        print("Usage : python3 noms_fichiers.py verifier <dossier> | renommer")
        sys.exit(1)
