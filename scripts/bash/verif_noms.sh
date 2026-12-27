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
#  Vérifie les fichiers du dossier de travail avant le traitement, sans rien modifier, et affiche
# une fenêtre si deux fichiers donnent le même nom, si un .txt n'est pas reconnu, si son encodage
# est illisible ou si une image citée est introuvable.
#  Propose ensuite de convertir les notes d'un ancien livre: la réponse est conservée dans
# metadata.json (clé "convertir_notes"), et noms_fichiers.py convertit la copie de travail.
#  À appeler avec source.


# Liste limitée à 15 lignes pour que la fenêtre tienne à l'écran
liste_rapport() {
    jq -r ".$2"' | .[:15] + (if length > 15 then ["… (+\(length - 15))"] else [] end) | .[]' <<< "$1"
}

# Demande s'il faut convertir les notes (1) d'un ancien livre en [1]
proposer_conversion() {
    local rapport="$1" anciennes a_verifier message reponse statut convertir=false

    anciennes="$(liste_rapport "$rapport" anciennes_notes)"
    if [[ -n "$anciennes" ]]; then
        "$LOG" add WARNING "│ Notes à l'ancien format : ${anciennes//$'\n'/ ; }"
        message="$(printf "$LANG_TEXT_OLD_NOTES" "$anciennes")"
        a_verifier="$(liste_rapport "$rapport" a_verifier)"
        [[ -n "$a_verifier" ]] && message+=$'\n\n'"$(printf "$LANG_TEXT_OLD_NOTES_CHECK" "$a_verifier")"

        reponse="$(zenity_choix --question --width=700 --no-markup --title="$LANG_TITLE_QUESTION" --text="$message" \
            --ok-label="$LANG_LABEL_CONVERT" --cancel-label="$LANG_LABEL_QUIT" \
            --extra-button="$LANG_LABEL_CONTINUE_UNCONVERTED")"
        statut=$?
        if [[ $statut -eq 2 ]]; then
            arret_erreur_zenity
        elif [[ $statut -eq 0 ]]; then
            convertir=true
        elif [[ -n "$reponse" && "$reponse" == "$LANG_LABEL_CONTINUE_UNCONVERTED" ]]; then
            "$LOG" add WARNING "│ L'utilisateur continue sans convertir les anciennes notes."
        else
            "$LOG" add DEBUG "└-Annulation par l'utilisateur lors de la conversion des notes."
            "$EXIT_SCRIPT" "annulation"
            exit 0
        fi
    fi

    # Toujours enregistré: un projet repris peut contenir une ancienne réponse
    jq --argjson convertir "$convertir" '. + {convertir_notes: $convertir}' "$METADATA_FILE" \
        > "$METADATA_FILE.tmp" && mv "$METADATA_FILE.tmp" "$METADATA_FILE"
}

verifier_noms() {
    local dossier rapport doublons inconnus illisibles introuvables message reponse statut options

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
        inconnus="$(liste_rapport "$rapport" inconnus)"
        illisibles="$(liste_rapport "$rapport" illisibles)"
        introuvables="$(liste_rapport "$rapport" introuvables)"

        if [[ -z "$doublons$inconnus$illisibles$introuvables" ]]; then
            "$LOG" add DEBUG "│ Fichiers du dossier de travail : [OK]"
            break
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
        if [[ -n "$introuvables" ]]; then
            "$LOG" add WARNING "│ Images introuvables : ${introuvables//$'\n'/ ; }"
            message+="${message:+$'\n\n'}$(printf "$LANG_TEXT_IMAGES_MISSING" "$introuvables")"
        fi
        # Un doublon doit être corrigé: impossible de savoir quel fichier garder. Un texte illisible
        # aussi: le chapitre manquerait dans le livre
        [[ -z "$doublons$illisibles" ]] && options=(--extra-button="$LANG_LABEL_CONTINUE_WITHOUT")

        # Le bouton supplémentaire affiche son texte sur la sortie standard
        reponse="$(zenity_choix --question --width=700 --no-markup --title="$LANG_TITLE_WARNING" --text="$message" \
            --ok-label="$LANG_LABEL_RECHECK" --cancel-label="$LANG_LABEL_QUIT" "${options[@]}")"
        statut=$?
        if [[ $statut -eq 2 ]]; then
            arret_erreur_zenity
        elif [[ $statut -eq 0 ]]; then
            continue
        elif [[ -n "$reponse" && "$reponse" == "$LANG_LABEL_CONTINUE_WITHOUT" ]]; then
            "$LOG" add WARNING "│ L'utilisateur continue sans les fichiers non reconnus ou introuvables."
            break
        fi
        "$LOG" add DEBUG "└-Annulation par l'utilisateur lors de la vérification des noms de fichiers."
        "$EXIT_SCRIPT" "annulation"
        exit 0
    done

    proposer_conversion "$rapport"
}

verifier_noms
