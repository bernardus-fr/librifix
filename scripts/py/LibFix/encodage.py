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
#  Lecture des textes de l'utilisateur, quel que soit leur encodage: UTF-8 avec ou sans BOM,
# UTF-16 avec BOM, ou ancien encodage de Windows selon la langue du livre.


import codecs
import re

# Encodage de Windows pour les langues d'Europe centrale. Le même octet donne une autre lettre
# en cp1252: il serait donc converti sans erreur, mais faux.
CP1250 = ("cs", "hr", "hu", "pl", "ro")
# L'espéranto n'a pas de page de code Windows courante: rien n'est deviné
SANS_ENCODAGE_WINDOWS = ("eo",)

# Caractères de contrôle absents d'un vrai texte: signe d'un mauvais encodage ou d'un fichier binaire
CONTROLES = re.compile(r"[\x00-\x08\x0e-\x1f\x7f]")

def decoder(octets, langue):
    """
    Renvoie (texte sans BOM, encodage), ou None si l'encodage n'est pas reconnu
    """
    if octets.startswith(codecs.BOM_UTF8):
        encodages = ["utf-8-sig"]
    elif octets.startswith((codecs.BOM_UTF16_LE, codecs.BOM_UTF16_BE)):
        encodages = ["utf-16"]
    else:
        encodages = ["utf-8"]
        if langue not in SANS_ENCODAGE_WINDOWS:
            encodages.append("cp1250" if langue in CP1250 else "cp1252")

    for encodage in encodages:
        try:
            texte = octets.decode(encodage)
        except UnicodeDecodeError:
            continue
        # Un fichier UTF-16 sans BOM peut passer pour de l'UTF-8, avec un octet nul par lettre
        if "\0" in texte or (encodage.startswith("cp") and CONTROLES.search(texte)):
            return None
        return texte, encodage
    return None
