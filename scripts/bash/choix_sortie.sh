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
#  Choix du dossier et du nom de l'epub dans une fenêtre Zenity. Le chemin est conservé dans
# metadata.json (clé "output") et dans la variable EPUB_OUTPUT.
#  À appeler avec source. L'argument "force" redemande un emplacement même s'il y en a déjà
# un: utilisé quand l'enregistrement final a échoué.


# Nom de fichier tiré du titre du livre, sans extension
nom_depuis_titre() {
    local nom
    # Caractères interdits sous Linux, Windows ou sur une clé USB, remplacés par une espace
    nom="$(printf '%s' "$1" | LC_ALL=C tr -s '/\\:*?"<>|[:cntrl:]' ' ')"
    [[ "${nom,,}" == *.epub ]] && nom="${nom:0:-5}"

    # Longueur limitée: un nom de fichier ne peut pas dépasser 255 octets
    nom="${nom:0:200}"
    while (( $(printf '%s' "$nom" | wc -c) > 200 )); do
        nom="${nom:0:-1}"
    done

    # Points et espaces retirés au début (fichier caché) et à la fin
    nom="${nom#"${nom%%[!. ]*}"}"
    nom="${nom%"${nom##*[!. ]}"}"
    printf '%s' "${nom:-livre}"
}

# Vérifie que le fichier peut être créé ou remplacé
sortie_accessible() {
    local fichier="$1" dossier
    dossier="$(dirname -- "$fichier")"

    [[ "$fichier" == /* && -d "$dossier" && -w "$dossier" && -x "$dossier" ]] || return 1
    if [[ -e "$fichier" ]]; then
        [[ -f "$fichier" && -w "$fichier" ]]
    else
        # Essai réel: détecte aussi un nom trop long ou refusé par le système de fichiers
        { : > "$fichier"; } 2>/dev/null && rm -f -- "$fichier"
    fi
}

# Dernier dossier utilisé s'il est encore accessible, sinon dossier personnel
dossier_propose() {
    local dossier
    dossier="$(sed -n 's/^last_dir=//p' "$CONFIG_FILE" 2>/dev/null | head -n 1)"
    if [[ -n "$dossier" && -d "$dossier" && -w "$dossier" ]]; then
        printf '%s' "$dossier"
    else
        printf '%s' "$HOME"
    fi
}

# Mémorise le dossier dans config.ini
memoriser_dossier() {
    [[ "$1" == *$'\n'* ]] && return
    { grep -v '^last_dir=' "$CONFIG_FILE"; printf 'last_dir=%s\n' "$1"; } > "$CONFIG_FILE.tmp" \
        && mv "$CONFIG_FILE.tmp" "$CONFIG_FILE"
}

choisir_sortie() {
    local proposition choix statut fichier dossier nom options=()

    # Projet repris: réutiliser l'emplacement déjà choisi
    EPUB_OUTPUT="$(jq -r '.output // empty' "$METADATA_FILE")"
    if [[ "$1" != "force" && -n "$EPUB_OUTPUT" ]] && sortie_accessible "$EPUB_OUTPUT"; then
        "$LOG" add DEBUG "│ Emplacement de l'epub déjà choisi : $EPUB_OUTPUT"
        return
    fi

    if [[ -n "$EPUB_OUTPUT" ]]; then
        nom="$(basename -- "$EPUB_OUTPUT")"
    else
        nom="$(nom_depuis_titre "$(jq -r '.title // empty' "$METADATA_FILE")").epub"
    fi
    dossier="$(dossier_propose)"
    proposition="${dossier%/}/$nom"

    # Zenity 4 demande toujours confirmation avant d'écraser un fichier, zenity 3 seulement
    # avec cette option
    [[ "$(zenity --version 2>/dev/null)" == 3.* ]] && options=(--confirm-overwrite)

    while true; do
        choix="$(zenity_choix --file-selection --save "${options[@]}" \
            --title="$LANG_TITLE_SAVE" --filename="$proposition")"
        statut=$?
        [[ $statut -eq 2 ]] && arret_erreur_zenity
        if [[ $statut -ne 0 || -z "$choix" ]]; then
            "$LOG" add DEBUG "│ Aucun emplacement choisi pour l'epub."
            zenity_choix --question --no-markup --title="$LANG_TITLE_QUESTION" \
                --text="$LANG_TEXT_SAVE_CANCEL" \
                --ok-label="$LANG_LABEL_RETRY" --cancel-label="$LANG_LABEL_QUIT"
            statut=$?
            [[ $statut -eq 2 ]] && arret_erreur_zenity
            [[ $statut -eq 0 ]] && continue
            "$LOG" add DEBUG "└-Annulation par l'utilisateur lors du choix de l'emplacement de l'epub."
            "$EXIT_SCRIPT" "annulation"
            exit 0
        fi

        # Extension .epub ajoutée si elle manque, et toujours en minuscules
        dossier="$(dirname -- "$choix")"
        nom="$(basename -- "$choix")"
        [[ "${nom,,}" == *.epub ]] && nom="${nom:0:-5}"
        fichier="${dossier%/}/${nom:-livre}.epub"
        proposition="$fichier"

        if ! sortie_accessible "$fichier"; then
            "$LOG" add WARNING "│ Emplacement non accessible en écriture : $fichier"
            afficher_message error "$(printf "$LANG_TEXT_ERROR_NOT_WRITABLE" "$fichier")"
            continue
        fi

        # La fenêtre n'a vérifié que le nom saisi: demander si le nom corrigé existe déjà
        if [[ "$fichier" != "$choix" && -e "$fichier" ]]; then
            zenity_choix --question --no-markup --title="$LANG_TITLE_QUESTION" \
                --text="$(printf "$LANG_TEXT_OVERWRITE" "$fichier")" \
                --ok-label="$LANG_LABEL_YES" --cancel-label="$LANG_LABEL_NO"
            statut=$?
            [[ $statut -eq 2 ]] && arret_erreur_zenity
            [[ $statut -ne 0 ]] && continue
        fi
        break
    done

    EPUB_OUTPUT="$fichier"
    jq --arg output "$EPUB_OUTPUT" '. + {output: $output}' "$METADATA_FILE" > "$METADATA_FILE.tmp" \
        && mv "$METADATA_FILE.tmp" "$METADATA_FILE"
    memoriser_dossier "$dossier"
    "$LOG" add DEBUG "│ L'epub sera enregistré dans : $EPUB_OUTPUT"
}

# Sans metadata.json (projet repris incomplet), work_dir.sh arrêtera le programme
if [[ -f "$METADATA_FILE" ]]; then
    choisir_sortie "$1"
fi
