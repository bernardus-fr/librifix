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
#  Formatation de chaque numéro de note codée [1], [2], [3],... dans le texte du chapitre
# en ajoutant le lien correspondant au texte de la note dans le fichiers note. Un numéro sans
# note correspondante reste tel quel. Gère les références multiples avec un indice dans l'ID
# de la balise.


import sys
import os
from LibFix import utils, appels_notes

# Vérifier les arguments
if len(sys.argv) != 5:
    print("Usage : python3 chapitre.py <chapitre> <notes> <notes_modifie> <chapitre_modifie>")
    sys.exit(1)

# Configuration
fichier_chapitre = sys.argv[1]	# Chemin du fichier chapitre de base
fichier_notes = sys.argv[2]	# Chemin du fichier notes de base
chemin_fichier_notes = sys.argv[3]	# Chemin du fichier notes déjà travaillé
fichier_sortie = sys.argv[4]	# Chemin du fichier chapitre fini
id_note_pattern = "nbp{}-{}"  # Identifiant unique des notes
id_texte_pattern = "ntt{}-{}"  # Identifiant unique pour le lien dans le texte

def ajouter_balises_chapitre_avec_doublons(texte, notes, chemin_fichier_notes):
    """
    Ajoute des balises HTML dans le fichier chapitre pour gérer les doublons de notes.
    """
    occurences = {}  # Compteur des occurrences pour chaque numéro de note

    def remplacer_note(num_note):
        # Compter combien de fois cette note est déjà apparue
        occurences[num_note] = occurences.get(num_note, 0) + 1
        suffixe = occurences[num_note]
        
        # Générer les identifiants uniques
        id_note = id_note_pattern.format(num_note, suffixe)
        id_texte = id_texte_pattern.format(num_note, suffixe)
        
        # Extraction du nom de fichier dans le chemin
        nom_fichier_notes = os.path.basename(chemin_fichier_notes)
        
        # Construire la balise HTML
        return f'(<sup><a epub:type="noteref" href="{nom_fichier_notes}#{id_note}" id="{id_texte}">{num_note}</a></sup>)'

    # Remplacer les références qui ont une note avec les balises générées
    texte_modifie = appels_notes.remplacer_appels(texte, notes, remplacer_note)
    return texte_modifie

# Lecture du fichier
utils.log_message("DEBUG", f"│ Ouverture de {fichier_chapitre} pour lier les numéros de notes")
with open(fichier_chapitre, "r", encoding="utf-8") as fichier:
    texte_chapitre = fichier.read()
with open(fichier_notes, "r", encoding="utf-8") as fichier:
    notes = appels_notes.numeros_notes(fichier.read())

# Ajout des balises avec gestion des doublons
texte_modifie = ajouter_balises_chapitre_avec_doublons(texte_chapitre, notes, chemin_fichier_notes)
utils.log_message("DEBUG", f"│ Nunéros de notes liées pour {fichier_chapitre}")

# Écriture dans le fichier
with open(fichier_sortie, "w", encoding="utf-8") as fichier:
    fichier.write(texte_modifie)

utils.log_message("DEBUG", f"│ Enregistrement de {fichier_sortie}")
