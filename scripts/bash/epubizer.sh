#!/bin/bash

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
#  Création de l'archive epub et vérification de conformité
# Codes de sortie: 0 = succès, 1 = epub non créé, 2 = epub créé mais non conforme,
# 3 = epub créé mais impossible à enregistrer à l'emplacement choisi


# Définir les variables de répertoires et de fichiers
EPUB_DIR="temp/epub_temp"
EPUB_TEMP_FILE="temp/livre.epub"
EPUB_FILE="$(jq -r '.output // empty' temp/metadata.json)"
META_INF_DIR="$EPUB_DIR/META-INF"
OEBPS_DIR="$EPUB_DIR/OEBPS"
LOG="./scripts/bash/log_manager.sh"
CURRENT_LOG="logs/current.log"
CHECK="utils/epubcheck-5.2.0/epubcheck.jar"
EXIT_CODE=0

# Vérifier que le répertoire temp/epub_temp existe
if [ ! -d "$EPUB_DIR" ]; then
    "$LOG" add ERROR "│ Le dossier $EPUB_DIR n'existe pas. Abandon de la création de l'EPUB."
    exit 1
fi

# Vérifier la présence des fichiers nécessaires dans META-INF et OEBPS
if [ ! -d "$META_INF_DIR" ] || [ ! -d "$OEBPS_DIR" ]; then
    "$LOG" add ERROR "Les fichiers nécessaires dans $META_INF_DIR ou $OEBPS_DIR sont manquants. Abandon de la création de l'EPUB."
    exit 1
fi

# Créer l'archive EPUB
"$LOG" add DEBUG "│ Création de l'archive EPUB..."

# Créer un fichier zip et ajouter tous les fichiers et dossiers nécessaires
rm -f "$EPUB_TEMP_FILE"
cd "$EPUB_DIR" || exit 1
zip -Xr ../livre.epub mimetype * -x "*.DS_Store"
cd - || exit 1

if [ ! -f "$EPUB_TEMP_FILE" ]; then
    "$LOG" add ERROR "│ L'archive EPUB n'a pas pu être créée."
    exit 1
fi

# Enregistrer l'epub à l'emplacement choisi. Copie sous un nom provisoire, puis renommage:
# si la copie échoue, un ancien fichier du même nom reste intact.
PARTIAL_FILE="$(dirname -- "$EPUB_FILE")/.librifix-$$.tmp"
if [ -z "$EPUB_FILE" ] || ! cp "$EPUB_TEMP_FILE" "$PARTIAL_FILE" || ! mv -fT "$PARTIAL_FILE" "$EPUB_FILE"; then
    rm -f "$PARTIAL_FILE"
    "$LOG" add ERROR "│ Impossible d'enregistrer l'EPUB : $EPUB_FILE"
    exit 3
fi

"$LOG" add DEBUG "│ L'EPUB a été créé avec succès : $EPUB_FILE"

# Vérification de la conformité avec les normes epub.
if [[ ! -f "$CHECK" ]]; then
    "$LOG" add WARNING "│ EPUBCHECK n'a pas été trouvé, Impossible de vérifier la conformité epub."
elif ! command -v java &> /dev/null; then
    "$LOG" add WARNING "│ Java n'est pas installé, Impossible de vérifier la conformité epub."
else
    "$LOG" add DEBUG "│ Vérification de conformité avec EPUBCHECK..."
    # Le rapport est aussi ajouté au log; PIPESTATUS donne le résultat de java et non de tee
    java -jar "$CHECK" "$EPUB_FILE" 2>&1 | tee -a "$CURRENT_LOG"
    if [[ ${PIPESTATUS[0]} -ne 0 ]]; then
        "$LOG" add ERROR "│ EPUBCHECK a trouvé des erreurs dans $EPUB_FILE."
        EXIT_CODE=2
    fi
fi

# Exécution du livre dans ebook-viewer
if command -v ebook-viewer &> /dev/null; then
    "$LOG" add DEBUG "│ ebook-viewer présent dans le système, ouverture du livre..."
    ebook-viewer "$EPUB_FILE" &
fi

exit $EXIT_CODE
