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
#  Vérifie les noms des fichiers du dossier de travail avant le traitement, sans rien modifier,
# et affiche une fenêtre si deux fichiers donnent le même nom, si un .txt n'est pas reconnu ou
# si son encodage est illisible.
#  À appeler avec source.


verifier_noms() {
    local dossier rapport doublons inconnus illisibles message reponse statut options

    # Dossier absent (projet repris incomplet): work_dir.sh arrêtera le programme
    dossier="$(jq -r '.workdir // empty' "$METADATA_FILE" 2>/dev/null)"
    [[ -d "$dossier" ]] || return

    while true; do
        if ! rapport="$(distr_python "$NOMS_FICHIERS" verifier "$dossier")"; then
            "$LOG" add ERROR "│ La vérification des noms de fichiers a échoué."
            afficher_message error "$LANG_TEXT_ERROR_WORKDIR $LANG_MESSAGE_EXIT"
            "$EXIT_SCRIPT" "error"
            exit 1
        fi

        # Listes limitées à 15 lignes pour que la fenêtre tienne à l'écran
        doublons="$(jq -r '.doublons | to_entries | map("\(.key) : \(.value | join(", "))")
            | .[:15] + (if length > 15 then ["… (+\(length - 15))"] else [] end) | .[]' <<< "$rapport")"
        inconnus="$(jq -r '.inconnus
            | .[:15] + (if length > 15 then ["… (+\(length - 15))"] else [] end) | .[]' <<< "$rapport")"

        illisibles="$(jq -r '.illisibles
            | .[:15] + (if length > 15 then ["… (+\(length - 15))"] else [] end) | .[]' <<< "$rapport")"

        if [[ -z "$doublons$inconnus$illisibles" ]]; then
            "$LOG" add DEBUG "│ Noms de fichiers : [OK]"
            return
        fi

        message=""
        options=()
        if [[ -n "$doublons" ]]; then
            "$LOG" add WARNING "│ Plusieurs fichiers pour le même nom : ${doublons//$'\n'/ ; }"
            message="$(printf "$LANG_TEXT_NAMES_DUPLICATE" "$doublons")"
        fi
        if [[ -n "$inconnus" ]]; then
            "$LOG" add WARNING "│ Fichiers texte non reconnus : ${inconnus//$'\n'/ ; }"
            message+="${message:+$'\n\n'}$(printf "$LANG_TEXT_NAMES_UNKNOWN" "$inconnus")"
        fi
        if [[ -n "$illisibles" ]]; then
            "$LOG" add ERROR "│ Encodage non reconnu : ${illisibles//$'\n'/ ; }"
            message+="${message:+$'\n\n'}$(printf "$LANG_TEXT_ENCODING_UNKNOWN" "$illisibles")"
        fi
        # Un doublon doit être corrigé: impossible de savoir quel fichier garder. Un texte illisible
        # aussi: le chapitre manquerait dans le livre
        [[ -z "$doublons$illisibles" ]] && options=(--extra-button="$LANG_LABEL_CONTINUE_WITHOUT")

        # Le bouton supplémentaire affiche son texte sur la sortie standard
        reponse="$(zenity_choix --question --no-markup --title="$LANG_TITLE_WARNING" --text="$message" \
            --ok-label="$LANG_LABEL_RECHECK" --cancel-label="$LANG_LABEL_QUIT" "${options[@]}")"
        statut=$?
        if [[ $statut -eq 2 ]]; then
            arret_erreur_zenity
        elif [[ $statut -eq 0 ]]; then
            continue
        elif [[ -n "$reponse" && "$reponse" == "$LANG_LABEL_CONTINUE_WITHOUT" ]]; then
            "$LOG" add WARNING "│ L'utilisateur continue sans les fichiers non reconnus."
            return
        fi
        "$LOG" add DEBUG "└-Annulation par l'utilisateur lors de la vérification des noms de fichiers."
        "$EXIT_SCRIPT" "annulation"
        exit 0
    done
}

verifier_noms
