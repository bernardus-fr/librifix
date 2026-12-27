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
#  Définir fonctions récurentes, etc et centraliser
# les récurences dans le code pour alléger chaque script.


# Affichage d'une fenêtre d'ereur Zenity
afficher_message() {
    local status="$1"
    local message="$2"

    # Sans zenity (premier lancement), afficher le message dans le terminal
    if ! command -v zenity &>/dev/null; then
        echo "[$status] $message" >&2
        return
    fi

    # --no-markup: un nom de fichier peut contenir & ou <
    case "$status" in
        info )
            zenity_choix --info --no-markup --title="$LANG_TITLE_INFO" --text="$message"
            ;;
        warning )
            zenity_choix --warning --no-markup --title="$LANG_TITLE_WARNING" --text="$message"
            ;;
        error )
            zenity_choix --error --no-markup --title="$LANG_TITLE_ERROR" --text="$message"
            ;;
    esac

    # Fenêtre impossible à afficher: le message ne doit pas être perdu
    if [[ $? -eq 2 ]]; then
        echo "[$status] $message" >&2
    fi
}

# Lance zenity en distinguant un clic d'une erreur. Codes de retour:
#   0 = bouton principal, 1 = autre bouton ou fenêtre fermée, 2 = erreur de zenity
# Le code 1 de zenity est ambigu: "Annuler", mais aussi un écran inaccessible. Les vrais clics
# reçoivent donc leurs propres codes. Le texte d'un bouton supplémentaire est affiché sur stdout.
zenity_choix() {
    local code journal="$CURRENT_LOG"
    # Le verrou est vérifié avant la création du log
    [[ -f "$journal" ]] || journal="/dev/stderr"
    ZENITY_OK=0 ZENITY_CANCEL=10 ZENITY_ESC=11 ZENITY_EXTRA=12 zenity "$@" 2>> "$journal"
    code=$?
    case $code in
        0)        return 0 ;;
        10|11|12) return 1 ;;
    esac
    # Sur stderr: la sortie standard contient la réponse de l'utilisateur
    "$LOG" add ERROR "│ Erreur de zenity (code $code) : $1" >&2
    return 2
}

# Arrêt du programme après une erreur de zenity. Un projet dont la saisie est complète est
# conservé dans temp/, pour être repris au prochain lancement.
arret_erreur_zenity() {
    local garder=""
    [[ -n "$(jq -r '.workdir // empty' "$METADATA_FILE" 2>/dev/null)" ]] && garder="garder"

    afficher_message error "$LANG_TEXT_ERROR_ZENITY $LANG_MESSAGE_EXIT"
    "$EXIT_SCRIPT" "error" "$garder"
    exit 1
}

# Fonction d'initialisation du config.ini
initialize_config() {
    "$LOG" add DEBUG "Début de la configuration du programme"
    # Détecter la langue du système
    SYS_LANG=$(locale | grep "^LANG=" | cut -d= -f2 | cut -d_ -f1)

    # Si aucune langue détectée, utiliser "en" par défaut
    [[ -z "$SYS_LANG" ]] && SYS_LANG="en"
    "$LOG" add DEBUG "Langue du système détectée $SYS_LANG"

    # -------------

    # Détecter la distribution
    if [ -f /etc/os-release ]; then
        . /etc/os-release
        DISTRO=$ID
        "$LOG" add DEBUG "Distribution système détectée $DISTRO"
    elif command -v lsb_release &>/dev/null; then
        DISTRO=$(lsb_release -i | awk -F: '{print $2}' | xargs)
        "$LOG" add DEBUG "Distribution système détectée $DISTRO"
    else
        "$LOG" add WARNING "Impossible de détecter la distribution."
    fi

    # -------------

    # Créer le fichier config.ini avec la section [General]
    cat <<EOL > "$CONFIG_FILE"
[General]
language=$SYS_LANG
distrib=$DISTRO
last_exit=run
EOL

    "$LOG" add DEBUG "Fichier de configuration initialisé : $CONFIG_FILE"
}

# Exécuter une commande en administrateur
run_as_root() {
    if [[ $EUID -eq 0 ]]; then
        "$@"
    else
        sudo "$@"
    fi
}

# Installer un paquet avec le gestionnaire de la distribution
install_package() {
    local pkg="$1"

    "$LOG" add INFO "Installation de $pkg..."
    case "$DISTRO_FAMILY" in
        debian) run_as_root apt-get install -y "$pkg" ;;
        fedora)
            if command -v dnf &>/dev/null; then
                run_as_root dnf install -y "$pkg"
            else
                run_as_root yum install -y "$pkg"
            fi
            ;;
        suse)   run_as_root zypper --non-interactive install "$pkg" ;;
        arch)   run_as_root pacman -S --needed --noconfirm "$pkg" ;;
        *)      return 1 ;;
    esac || "$LOG" add WARNING "L'installation de $pkg a échoué."
}

# Vérifier que BeautifulSoup est disponible pour le Python choisi
has_bs4() {
    [[ -n "$LIBRIFIX_PYTHON" ]] && "$LIBRIFIX_PYTHON" -c "import bs4" &>/dev/null
}

# Fonction de vérification et installation des dépendances du programme.
# Les commandes elles-mêmes sont recherchées, et non les paquets: une dépendance
# installée autrement est donc acceptée. Retourne 1 s'il manque une dépendance obligatoire.
check_and_install_dependencies() {
    # Dépendances au format commande:paquet
    local dependencies=() python_pkg="" bs4_pkg="" entry cmd missing=()

    "$LOG" add DEBUG "Vérification des dépendances pour $DISTRO (famille : ${DISTRO_FAMILY:-inconnue})..."

    case "$DISTRO_FAMILY" in
        debian)
            dependencies=("zenity:zenity" "zip:zip" "jq:jq" "identify:imagemagick" "ps:procps" "java:default-jre")
            python_pkg="python3"
            bs4_pkg="python3-bs4"
            ;;
        fedora)
            dependencies=("zenity:zenity" "zip:zip" "jq:jq" "identify:ImageMagick" "ps:procps-ng" "java:java-headless")
            python_pkg="python3.12"
            bs4_pkg="python3-beautifulsoup4"
            ;;
        suse)
            dependencies=("zenity:zenity" "zip:zip" "jq:jq" "identify:ImageMagick" "ps:procps" "java:java-21-openjdk")
            python_pkg="python312"
            ;;
        arch)
            dependencies=("zenity:zenity" "zip:zip" "jq:jq" "identify:imagemagick" "ps:procps-ng" "java:jre-openjdk")
            python_pkg="python"
            bs4_pkg="python-beautifulsoup4"
            ;;
        *)
            "$LOG" add WARNING "Distribution $DISTRO non reconnue : pas d'installation automatique."
            afficher_message warning "${LANG_TEXT_ERROR_DEPEND_DISTRO:-Unable to check dependencies on your system! Please check them manually.}"
            ;;
    esac

    # Commandes système
    local apt_updated=false
    for entry in "${dependencies[@]}"; do
        cmd="${entry%%:*}"
        if command -v "$cmd" &>/dev/null; then
            "$LOG" add DEBUG "$cmd : [OK]"
        else
            "$LOG" add DEBUG "$cmd non trouvé."
            if [[ "$DISTRO_FAMILY" == "debian" && "$apt_updated" == false ]]; then
                run_as_root apt-get update
                apt_updated=true
            fi
            install_package "${entry#*:}"
        fi
    done

    # Python 3.12 ou plus récent
    LIBRIFIX_PYTHON="$(find_python)"
    if [[ -z "$LIBRIFIX_PYTHON" && -n "$python_pkg" ]]; then
        "$LOG" add DEBUG "Python 3.12 ou plus récent non trouvé."
        install_package "$python_pkg"
        LIBRIFIX_PYTHON="$(find_python)"
    fi

    # BeautifulSoup: paquet de la distribution, sinon environnement virtuel .venv
    if [[ -n "$LIBRIFIX_PYTHON" ]] && ! has_bs4; then
        "$LOG" add DEBUG "BeautifulSoup non trouvé pour $LIBRIFIX_PYTHON."
        if [[ "$DISTRO_FAMILY" == "suse" ]]; then
            # openSUSE a un paquet par version de Python
            bs4_pkg="$("$LIBRIFIX_PYTHON" -c 'import sys; print("python%d%d-beautifulsoup4" % sys.version_info[:2])')"
        fi
        [[ -n "$bs4_pkg" ]] && install_package "$bs4_pkg"
        LIBRIFIX_PYTHON="$(find_python)"
        if ! has_bs4; then
            "$LOG" add DEBUG "Installation de BeautifulSoup dans .venv"
            "$LIBRIFIX_PYTHON" -m venv .venv && ./.venv/bin/python3 -m pip install beautifulsoup4
            LIBRIFIX_PYTHON="$(find_python)"
        fi
    fi
    export LIBRIFIX_PYTHON

    # Relire les variables: les textes de l'interface dépendent de jq
    source scripts/bash/utils_variables.sh

    # Contrôle final
    for cmd in zenity zip jq identify; do
        command -v "$cmd" &>/dev/null || missing+=("$cmd")
    done
    [[ -n "$LIBRIFIX_PYTHON" ]] || missing+=("python >= 3.12")
    has_bs4 || missing+=("python: bs4 (BeautifulSoup)")

    # Facultatifs: seules la vérification et l'ouverture de l'EPUB en dépendent
    command -v java &>/dev/null || "$LOG" add WARNING "java absent : l'EPUB ne sera pas vérifié par EPUBCheck."
    command -v ebook-viewer &>/dev/null || "$LOG" add INFO "Calibre absent : l'EPUB ne sera pas ouvert automatiquement."

    if (( ${#missing[@]} > 0 )); then
        local list
        list="$(printf '%s, ' "${missing[@]}")"
        "$LOG" add ERROR "Dépendances manquantes : ${list%, }"
        afficher_message error "${LANG_TEXT_ERROR_DEPEND_MISSING:-Missing dependencies, please install them (see README.md):} ${list%, }"
        return 1
    fi
    "$LOG" add DEBUG "Toutes les dépendances obligatoires sont présentes (Python : $LIBRIFIX_PYTHON)."
}

# Fonction de vérification de l'intégrité du programme
check_program_integrity() {
    "$LOG" add DEBUG "Vérification de l'intégrité du programme..."

    # Liste des scripts Bash
    local scripts_bash=(
        "$LOG"
        "$EXIT_SCRIPT"
        "$CHECK_TEMP"
        "$META_MANAG"
        "$VERIF_NOMS"
        "$CHOIX_SORTIE"
        "$TRAIT_WORKDIR"
        "$INSERT_FILES"
        "$TRAIT_XHTML"
        "$TRAIT_IMG"
        "$TRAIT_OTH"
        "$EPUBIZER"
    )

    # Liste des scripts Python
    local scripts_python=(
        "$GEN_UUID"
        "$NOMS_FICHIERS"
        "$CONVERTIR_NOTES"
        "$ANALYSE_FILES"
        "$SYNC_CHAP_NOTES"
        "$TRAIT_CHAP_REF"
        "$TRAIT_NOTES_REF"
        "$TRAIT_CHAP_HTML"
        "$TRAIT_NOTES_HTML"
        "$GEN_COVER"
        "$UPDATE_META_CONTENT"
        "$UPDATE_META_GARDE"
        "$UPDATE_META_TOC"
        "$UPDATE_META_NAV"
        "$MAN_JSON"
        "$UPDATE_MANIFEST"
        "$UPDATE_INDEX"
    )

    # Liste des autres fichiers
    local others_files=(
        "./utils/templates/epub/mimetype"
        "./utils/templates/epub/META-INF/container.xml"
        "./utils/templates/epub/OEBPS/content.opf"
        "./utils/templates/epub/OEBPS/toc.ncx"
        "./utils/templates/epub/OEBPS/Styles/style-garde.css"
        "./utils/templates/epub/OEBPS/Styles/style-global.css"
        "./utils/templates/epub/OEBPS/Styles/style-index.css"
        "./utils/templates/epub/OEBPS/Styles/style-notes.css"
        "./utils/templates/epub/OEBPS/Text/nav.xhtml"
        "./utils/templates/epub/OEBPS/Text/page_de_garde.xhtml"
        "./lang/files_name.json"
        "./lang/iso_code_lang.json"
        "./lang/interface/fr.json"
        "./lang/interface/it.json"
        "./lang/interface/en.json"
        "./lang/interface/es.json"
        "./lang/interface/de.json"
        "./lang/interface/da.json"
        "./lang/interface/hu.json"
        "./lang/interface/nl.json"
        "./lang/interface/pl.json"
        "./lang/interface/pt.json"
        "./lang/epub/fr.txt"
    )

    # Vérification des scripts Bash
    for script in "${scripts_bash[@]}"; do
        if [[ ! -f "$script" ]]; then
            "$LOG" add CRITICAL "$script : [MANQUANT]"
            afficher_message "error" "$LANG_MESSAGE_FILE_NOT_FOUND : $script - $LANG_MESSAGE_RE_INSTALL"
            "$EXIT_SCRIPT" "error"
            exit 1
        elif [[ ! -x "$script" ]]; then
            "$LOG" add WARNING "$script n'est pas exécutable. Correction..."
            chmod +x "$script"
            "$LOG" add DEBUG "$script : [OK]"
        else
            "$LOG" add DEBUG "$script : [OK]"
        fi
    done

    # Vérification des scripts Python
    for script in "${scripts_python[@]}"; do
        if [[ ! -f "$script" ]]; then
            "$LOG" add CRITICAL "$script : [MANQUANT]"
            afficher_message error "$LANG_MESSAGE_FILE_NOT_FOUND : $script - $LANG_MESSAGE_RE_INSTALL"
            "$EXIT_SCRIPT" "error"
            exit 1
        else
            "$LOG" add DEBUG "$script : [OK]"
        fi
    done

    # Vérification des utils
    for file in "${others_files[@]}"; do
        if [[ ! -f "$file" ]]; then
            "$LOG" add CRITICAL "$file : [MANQUANT]"
            afficher_message error "$LANG_MESSAGE_FILE_NOT_FOUND : $script - $LANG_MESSAGE_RE_INSTALL"
            "$EXIT_SCRIPT" "error"
            exit 1
        else
            "$LOG" add DEBUG "$file : [OK]"
        fi
    done

    "$LOG" add DEBUG "Vérification de l'intégrité terminée avec succès."
}

check_last_exit_status() {
    # Vérifie si le fichier de configuration existe
    if [[ ! -f "$CONFIG_FILE" ]]; then
        "$LOG" add ERROR "Fichier de configuration introuvable : $CONFIG_FILE"
        exit 1
    fi

    # Récupère la valeur de last_exit dans le fichier config.ini
    local last_exit_status
    last_exit_status=$(grep "^last_exit=" "$CONFIG_FILE" | cut -d '=' -f2)

    # Définition du program comme en cours
    # Vérifie si la section [General] existe, sinon l'ajoute
    if ! grep -q "^\[General\]" "$CONFIG_FILE"; then
        echo -e "\n[General]" >> "$CONFIG_FILE"
    fi

    # Met à jour ou ajoute la valeur last_exit avec "run"
    if grep -q "^last_exit=" "$CONFIG_FILE"; then
        sed -i "s|^last_exit=.*|last_exit=run|" "$CONFIG_FILE"
    else
        echo "last_exit=run" >> "$CONFIG_FILE"
    fi

    "$LOG" add DEBUG "État du programme enregistré : run"

    # Si la valeur est vide, on considère que c'est un premier lancement
    if [[ -z "$last_exit_status" ]]; then
        "$LOG" add DEBUG "Aucun statut trouvé, probablement un premier lancement."
        return 0
    fi

    "$LOG" add DEBUG "Le dernier état du programme était : $last_exit_status"

    # Affiche le dernier statut et retourne un code différent selon le cas
    case "$last_exit_status" in
        "success")
            return 0
            ;;
        "cancel")
            return 0
            ;;
        "run")
            return 1
            ;;
        "error")
            return 1
            ;;
        *)
            "$LOG" add ERROR "Valeur inconnue pour last_exit : $last_exit_status"
            return 1
            ;;
    esac
}

get_lang_iso_code() {
    local lang="$1"

    # Conversion de la casse en minuscule
    local language=$(echo "$language" | tr '[:upper:]' '[:lower:]')

    # Recherche du code ISO avec jq
    iso_code=$(jq -r --arg lang "$language" '
        to_entries[] | select(.value[] | ascii_downcase == $lang) | .key' "$ISO_LANG"
    )

    # Vérification du résultat
    if [[ -n "$iso_code" ]]; then
        echo "$iso_code"
    else
        echo "en"
    fi

}
