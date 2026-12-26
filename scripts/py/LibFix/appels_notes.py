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


#       FONCTION DU MODULE:
#  Convention des notes, commune à chapitre.py, synch.py, notes.py et convertir_notes.py:
#   - dans un texte, [n] est un appel si la note n existe dans le fichier de notes associé;
#   - dans un fichier de notes, chaque note commence par [n] en début de ligne.


import re
from LibFix import utils

# Appel de note dans un texte: [1]
MOTIF_APPEL = re.compile(r"\[([0-9]+)\]")

# Début d'une note dans un fichier de notes: [1] Texte de la note
MOTIF_NOTE = re.compile(r"^\[([0-9]+)\]\s*(.*)")

def lire_debut_note(ligne):
    """
    Renvoie (numéro, texte) si la ligne commence une note, sinon None
    """
    match = MOTIF_NOTE.match(ligne.strip())
    return match.groups() if match else None

def numeros_notes(texte_notes):
    """
    Renvoie l'ensemble des numéros de notes définis dans un fichier de notes
    """
    debuts = (lire_debut_note(ligne) for ligne in texte_notes.splitlines())
    return {debut[0] for debut in debuts if debut}

def separer_nom_image(ligne):
    """
    Renvoie (nom d'image, reste de la ligne): un nom d'image ne contient pas d'appel de note.
    Le nom est vide si la ligne n'est pas une image.
    """
    if not utils.is_image_path(ligne):
        return "", ligne
    nom, separateur, description = ligne.partition(":")
    return nom + separateur, description

def remplacer_appels(texte, notes, remplacer):
    """
    Applique remplacer(numéro) à chaque appel dont la note existe. Le reste est inchangé.
    """
    def remplacer_si_note(match):
        return remplacer(match.group(1)) if match.group(1) in notes else match.group(0)

    lignes = []
    for ligne in texte.split("\n"):
        nom_image, reste = separer_nom_image(ligne)
        lignes.append(nom_image + MOTIF_APPEL.sub(remplacer_si_note, reste))
    return "\n".join(lignes)

def compter_appels(texte, notes):
    """
    Renvoie le nombre d'appels de chaque note dans un texte: {numéro: nombre}
    """
    appels = {}

    def compter(numero):
        appels[numero] = appels.get(numero, 0) + 1
        return ""

    remplacer_appels(texte, notes, compter)
    return appels
