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
#  Recherche des images citées dans les textes, commune à noms_fichiers.py (vérification avant le
# traitement) et gen_html_chap.py. Une image peut être rangée dans un sous-dossier du livre et
# citée avec son chemin (images/photo.png) ou par son seul nom (photo.png).


import os
import posixpath
from pathlib import Path
from LibFix import utils

EXTENSIONS = (".jpg", ".jpeg", ".png", ".gif")

def lister(dossier):
    """
    Renvoie les chemins des images d'un livre, relatifs à son dossier, sans les fichiers cachés
    """
    trouvees = set()
    for racine, sous_dossiers, fichiers in os.walk(dossier):
        sous_dossiers[:] = [nom for nom in sous_dossiers if not nom.startswith(".")]
        for fichier in fichiers:
            if not fichier.startswith(".") and Path(fichier).suffix.lower() in EXTENSIONS:
                trouvees.add((Path(racine) / fichier).relative_to(dossier).as_posix())
    return trouvees

def homonymes(cite, chemins):
    """
    Renvoie les images qui portent le même nom de fichier, quel que soit leur dossier
    """
    nom = posixpath.basename(cite.replace("\\", "/"))
    return sorted(chemin for chemin in chemins if posixpath.basename(chemin) == nom)

def trouver(cite, chemins):
    """
    Renvoie le chemin de l'image citée, ou None si elle est absente ou si plusieurs
    sous-dossiers ont une image de ce nom.
    """
    if cite in chemins:
        return cite
    normalise = posixpath.normpath(cite.replace("\\", "/"))
    if normalise in chemins:
        return normalise
    candidats = homonymes(cite, chemins)
    return candidats[0] if len(candidats) == 1 else None

def lignes_images(texte):
    """
    Renvoie [(indice de ligne, image citée)]. La première ligne non vide est le titre.
    """
    citations = []
    titre_vu = False
    for i, ligne in enumerate(texte.split("\n")):
        if not ligne.strip():
            continue
        if titre_vu and utils.is_image_path(ligne):
            citations.append((i, ligne.split(":", 1)[0].strip()))
        titre_vu = True
    return citations
