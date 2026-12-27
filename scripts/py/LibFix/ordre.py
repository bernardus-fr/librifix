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
#  Ordre de lecture des pages de l'epub, commun au spine (update_manifest.py) et aux tables
# des matières (update_index.py). Le nombre de chapitres et de compléments n'est pas limité.


import re

# "garde" est l'id de page_de_garde.xhtml dans content.opf
ORDRE = {
    "page_de_couverture": 0,
    "quatrieme_couverture": 1,
    "page_de_garde": 2,
    "garde": 2,
    "nav": 3,
    "preface": 4,
    "introduction": 5,
    "chapitre": 6,
    "complement": 7,
    "notes_preface": 8,
    "notes_introduction": 9,
    "notes_chapitre": 10,
    "notes_complement": 11,
}
NUMEROTES = ("chapitre", "complement", "notes_chapitre", "notes_complement")

# Clé de tri d'une page, à partir de son nom sans extension
def cle_ordre(nom):
    numerote = re.fullmatch(r"(\D+)([0-9]+)", nom)
    if numerote and numerote[1] in NUMEROTES:
        return (ORDRE[numerote[1]], int(numerote[2]), nom)
    if nom in ORDRE and nom not in NUMEROTES:
        return (ORDRE[nom], 0, nom)
    # Les autres pages vont à la fin, par ordre alphabétique
    return (len(ORDRE), 0, nom)
