#!/usr/bin/env python3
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
#  Conversion d'un ancien livre vers la convention de notes actuelle: les appels (1) deviennent
# [1] et, dans les fichiers de notes, 1) devient [1]. Le livre est copié dans un nouveau dossier,
# l'original n'est jamais modifié. Les cas douteux sont signalés, à vérifier à la main.
# Utilisation: python3 scripts/py/convertir_notes.py <dossier_livre> [<dossier_sortie>]


import re
import shutil
import sys
from pathlib import Path
from LibFix import appels_notes

# Ancienne convention
ANCIEN_APPEL = re.compile(r"\(([0-9]+)\)")
ANCIENNE_NOTE = re.compile(r"^(\s*)([0-9]+)\)")

ANCIENNE_LIMITE = 150  # L'ancienne version ne liait pas les appels au-delà

def est_annee(numero):
    return 1000 <= int(numero) <= 2100

def lire(chemin):
    # newline="" conserve les fins de ligne d'origine. utf-8-sig retire un éventuel BOM,
    # qui cacherait une note placée en première ligne
    with open(chemin, "r", encoding="utf-8-sig", newline="") as f:
        return f.read()

def ecrire(chemin, texte):
    with open(chemin, "w", encoding="utf-8", newline="") as f:
        f.write(texte)

def extrait(ligne, debut=0, fin=0):
    """
    Renvoie la partie de la ligne autour du passage signalé
    """
    gauche, droite = max(0, debut - 35), fin + 35
    texte = ligne[gauche:droite].strip()
    return ("…" if gauche else "") + texte + ("…" if droite < len(ligne.rstrip()) else "")

def convertir_fichier_notes(texte, signaler):
    """
    Remplace 1) par [1] au début de chaque note. Renvoie (texte converti, nombre de notes)
    """
    lignes = texte.split("\n")
    total = 0
    precedent = 0
    deja_vus = set()

    for i, ligne in enumerate(lignes):
        if appels_notes.lire_debut_note(ligne):
            signaler(i, "crochets déjà présents, lus comme un début de note", extrait(ligne))
            continue
        match = ANCIENNE_NOTE.match(ligne)
        if not match:
            continue

        numero = int(match.group(2))
        if est_annee(numero) and numero != precedent + 1:
            signaler(i, "année en début de ligne ? laissée telle quelle", extrait(ligne))
            continue
        if numero in deja_vus:
            signaler(i, f"note {numero} en double, convertie", extrait(ligne))
        elif numero != precedent + 1:
            signaler(i, f"note {numero} hors suite (après {precedent}), convertie", extrait(ligne))

        lignes[i] = ANCIENNE_NOTE.sub(r"\1[\2]", ligne)
        deja_vus.add(numero)
        precedent = numero
        total += 1

    return "\n".join(lignes), total

def convertir_texte(texte, notes, signaler):
    """
    Remplace (1) par [1] si la note existe. Renvoie (texte converti, nombre d'appels)
    """
    lignes = texte.split("\n")
    total = 0

    for i, ligne in enumerate(lignes):
        nom_image, reste = appels_notes.separer_nom_image(ligne)

        for match in ANCIEN_APPEL.finditer(nom_image):
            signaler(i, f"{match.group(0)} dans un nom d'image, laissé tel quel", extrait(ligne))
        for match in appels_notes.MOTIF_APPEL.finditer(reste):
            if match.group(1) in notes:
                signaler(i, f"{match.group(0)} déjà présent, deviendra un lien vers la note",
                         extrait(reste, *match.span()))

        def convertir(match):
            nonlocal total
            numero = match.group(1)
            passage = extrait(reste, *match.span())
            if numero not in notes:
                nature = "année ?" if est_annee(numero) else "aucune note correspondante,"
                signaler(i, f"{match.group(0)} {nature} laissé tel quel", passage)
                return match.group(0)
            if int(numero) > ANCIENNE_LIMITE:
                signaler(i, f"{match.group(0)} converti, mais l'ancienne version ne le liait pas", passage)
            total += 1
            return f"[{numero}]"

        lignes[i] = nom_image + ANCIEN_APPEL.sub(convertir, reste)

    return "\n".join(lignes), total

def convertir_livre(dossier):
    """
    Convertit sur place la copie du livre. Renvoie la liste des signalements
    """
    signalements = []

    def signaleur(chemin):
        return lambda i, motif, passage: signalements.append((f"{chemin.name}:{i + 1}", motif, passage))

    fichiers_notes = sorted(dossier.glob("notes_*.txt"))
    if not fichiers_notes:
        print("Aucun fichier de notes: rien à convertir.")

    for chemin_notes in fichiers_notes:
        chemin_texte = dossier / chemin_notes.name.removeprefix("notes_")
        try:
            texte_notes = lire(chemin_notes)
            texte = lire(chemin_texte) if chemin_texte.is_file() else None
        except UnicodeDecodeError:
            signalements.append((chemin_notes.name, "fichier de notes ou texte non UTF-8, copié sans conversion", ""))
            continue

        # Une ligne comme "1978)" peut rester dans un fichier converti: comparer les nombres de notes
        lignes = texte_notes.split("\n")
        anciennes = sum(1 for ligne in lignes if ANCIENNE_NOTE.match(ligne))
        nouvelles = sum(1 for ligne in lignes if appels_notes.lire_debut_note(ligne))
        if nouvelles > anciennes:
            print(f"{chemin_notes.name}: déjà converti, copié tel quel")
            continue

        texte_notes, total_notes = convertir_fichier_notes(texte_notes, signaleur(chemin_notes))
        ecrire(chemin_notes, texte_notes)
        if texte is None:
            signalements.append((chemin_notes.name, f"{chemin_texte.name} introuvable, notes converties seules", ""))
            continue

        notes = appels_notes.numeros_notes(texte_notes)
        texte, total_appels = convertir_texte(texte, notes, signaleur(chemin_texte))
        ecrire(chemin_texte, texte)
        print(f"{chemin_texte.name}: {total_appels} appels, {total_notes} notes")

        jamais_appelees = notes - appels_notes.compter_appels(texte, notes).keys()
        if jamais_appelees:
            liste = ", ".join(sorted(jamais_appelees, key=int))
            signalements.append((chemin_notes.name, f"jamais appelées dans {chemin_texte.name}: {liste}", ""))

    return signalements

def main():
    if len(sys.argv) not in (2, 3):
        print("Usage : python3 scripts/py/convertir_notes.py <dossier_livre> [<dossier_sortie>]")
        sys.exit(1)

    source = Path(sys.argv[1]).resolve()
    sortie = Path(sys.argv[2]).resolve() if len(sys.argv) == 3 else source.with_name(source.name + "_converti")

    if not source.is_dir():
        sys.exit(f"Dossier introuvable : {source}")
    if sortie.exists():
        sys.exit(f"{sortie} existe déjà : rien n'a été modifié.")
    if sortie.is_relative_to(source):
        sys.exit("Le dossier de sortie ne peut pas être dans le dossier du livre.")

    shutil.copytree(source, sortie)
    signalements = convertir_livre(sortie)

    print(f"\nLivre converti : {sortie}")
    if signalements:
        print(f"\n{len(signalements)} cas à vérifier :")
        for endroit, motif, passage in signalements:
            print(f"  {endroit} - {motif}" + (f"\n      {passage}" if passage else ""))
    else:
        print("Aucun cas douteux.")

if __name__ == "__main__":
    main()
