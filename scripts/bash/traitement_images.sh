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
#  Script du traitement des fichiers images: traite la taille et le poid si nécessaire,
# déplacement dans la structure epub temporaire, et mise à jour du content.opf. Si l'image
# est la couverture ou le quatrième de couverture, génération des fichires xhtml relatifs.
# Utilisation: ./traitement_images.sh <fichier>


# Définition des Variables d'environnement:
#source scripts/bash/utils.sh
source scripts/bash/utils_variables.sh
source scripts/bash/utils_fonctions.sh

"$LOG" add DEBUG "│ Démarrage du traitement des images."

# Récupérer le fichier image en argument système
if [ "$#" -ne 1 ]; then
    "$LOG" add ERROR "│ Usage : $0 <nom_du_fichier_image>"
    exit 1
fi

image_file="$1"
image_path="$WORKDIR/$image_file"

if [[ ! -f "$image_path" ]]; then
    "$LOG" add ERROR "│ Fichier image introuvable : $image_path"
    exit 1
fi

"$LOG" add DEBUG "│ Traitement de l'image : $image_file"

# Séparer le nom et l'extension: seul le dernier point compte (ex: vue.v2.png)
image_basename="${image_file%.*}"

# Choisir le nom final de l'image dans l'EPUB et l'enregistrer dans images_map.json, que
# gen_html_chap.py utilise pour retrouver l'image. Si le nom est déjà pris par une autre
# image (sans tenir compte de la casse), un numéro est ajouté: photo.jpg, photo_2.jpg...
# Le sous-dossier fait partie du nom: images/photo.png donne images_photo.png
# Utilisation: set_final_name <extension>
set_final_name() {
    local extension="${1,,}"
    local source_name="$image_file"
    # Espaces et caractères spéciaux sont interdits dans les liens et les id de l'EPUB
    local clean_name="${image_basename//[^[:alnum:]._-]/_}"
    local final_name="$clean_name.$extension"
    local number=2

    [[ -f "$IMAGES_MAP" ]] || echo '{}' > "$IMAGES_MAP"

    # Les couvertures gardent toujours leur nom
    if [[ "$image_basename" != "cover" && "$image_basename" != "4cover" ]]; then
        while jq -e --arg src "$source_name" --arg name "$final_name" \
            'any(to_entries[]; .key != $src and (.value | ascii_downcase) == ($name | ascii_downcase))' \
            "$IMAGES_MAP" > /dev/null; do
            final_name="${clean_name}_${number}.$extension"
            number=$((number + 1))
        done
    fi

    # Une couverture renommée reste accessible sous son nom d'origine (ex: couverture.jpg)
    local original_name=""
    [[ -f "$COUVERTURES_JSON" ]] && original_name="$(jq -r --arg src "$source_name" '.[$src] // empty' "$COUVERTURES_JSON")"

    jq --arg src "$source_name" --arg original "${original_name:-$source_name}" --arg name "$final_name" \
        '. + {($src): $name, ($original): $name}' \
        "$IMAGES_MAP" > "$IMAGES_MAP.tmp" && mv "$IMAGES_MAP.tmp" "$IMAGES_MAP"
    image_file="$final_name"  # Modifier la variable globale
}

# Fonction de vérification et traitement des caractéristiques de l'image
process_image() {
    # Utiliser directement les variables globales (pas de local)
    # image_path et image_file sont les variables globales
    
    # Vérifier la taille et les dimensions de l'image
    # (une ligne par image: un GIF animé en contient plusieurs)
    local infos image_size image_width image_height image_depth image_colors
    infos="$(identify -format "%b %w %h %z %k\n" "$image_path")"
    read -r image_size image_width image_height image_depth image_colors <<< "$infos"

    # Le redimensionnement ou la conversion abîmerait un GIF animé, et une image illisible ne
    # peut pas être convertie: l'original est conservé
    local garder_original=false
    if [[ -z "$infos" ]]; then
        garder_original=true
        "$LOG" add ERROR "│ Image illisible, copiée telle quelle : $image_file"
    elif [[ "$infos" == *$'\n'* ]]; then
        garder_original=true
        "$LOG" add DEBUG "│ Image animée, copiée telle quelle : $image_file"
    fi
    
    "$LOG" add DEBUG "│ Dimensions de l'image : ${image_width}x${image_height}, Taille : ${image_size}"
    "$LOG" add DEBUG "│ Profondeur de couleur : ${image_depth} bits, Couleurs : ${image_colors}"
    
    # Détecter si l'image est 1-bit (noir et blanc)
    local is_1bit=false
    if [[ "$image_depth" == "1" ]] || [[ "$image_colors" == "2" ]]; then
        is_1bit=true
        "$LOG" add DEBUG "│ Image 1-bit détectée - optimisation spéciale activée"
    fi
    
    # Vérification des dimensions de l'image
    if (( image_width < 1000 || image_height < 1500 )); then
        "$LOG" add WARNING "│ La qualité de l'image (${image_width}x${image_height}) peut être inadéquate."
    fi
    
    # Redimensionner l'image si elle excède les dimensions autorisées
    if [[ "$garder_original" == false ]] && (( image_width > 1300 || image_height > 2000 )); then
        "$LOG" add DEBUG "│ Redimensionnement de l'image au plus proche de 1024x1600 pixels."
        
        if [[ "$is_1bit" == true ]]; then
            # Redimensionnement spécial pour les images 1-bit
            "$LOG" add DEBUG "│ Redimensionnement 1-bit avec préservation du format."
            distr_magick_convert "$image_path" -resize 1024x1600\> -monochrome "$image_path"
        else
            # Redimensionnement normal
            distr_magick_convert "$image_path" -resize 1024x1600\> "$image_path"
        fi
    fi
    
    # Convertir en JPG si ce n'est pas déjà le cas
    # La conversion passe par un fichier temporaire pour ne pas écraser une autre image.
    # Le JPG n'a pas de transparence: elle est remplacée par un fond blanc, et non noir
    local fond_blanc=(-background white -alpha remove -alpha off)
    local final_extension="${image_file##*.}"
    local temp_jpg="${image_path}.tmp.jpg"
    if [[ "$garder_original" == false && ! "${image_file,,}" =~ \.jpg$ ]]; then
        # Pour les images 1-bit, évaluer si la conversion JPG est pertinente
        if [[ "$is_1bit" == true ]]; then
            "$LOG" add DEBUG "│ Image 1-bit détectée - évaluation de la pertinence de conversion JPG."
            
            # Tester la conversion JPG pour comparaison
            local original_size=$(stat -c%s "$image_path")
            
            # Conversion JPG de test
            distr_magick_convert "$image_path" "${fond_blanc[@]}" -quality 95 "$temp_jpg"
            local jpg_size=$(stat -c%s "$temp_jpg" 2>/dev/null)
            
            # Une conversion échouée ne donne pas de fichier: garder l'original
            if (( ${jpg_size:-0} > 0 && jpg_size < original_size )); then
                "$LOG" add DEBUG "│ Conversion JPG bénéfique pour image 1-bit (${jpg_size} vs ${original_size} octets)."
                image_path="$temp_jpg"  # Modifier la variable globale
                final_extension="jpg"
            else
                "$LOG" add DEBUG "│ Format original plus léger pour image 1-bit (${original_size} vs ${jpg_size} octets)."
                rm -f "$temp_jpg"
            fi
        else
            # Traitement normal pour les images couleur
            "$LOG" add DEBUG "│ Conversion de l'image en format JPG."

            # Sauvegarder la taille du fichier original
            local original_size=$(stat -c%s "$image_path")
            
            # Effectuer la conversion
            distr_magick_convert "$image_path" "${fond_blanc[@]}" "$temp_jpg"

            # Comparer les tailles et garder le plus léger
            local converted_size=$(stat -c%s "$temp_jpg" 2>/dev/null)
            
            if (( ${converted_size:-0} > 0 && converted_size < original_size )); then
                "$LOG" add DEBUG "│ Fichier converti plus léger (${converted_size} vs ${original_size} octets), conservation de la version JPG."
                image_path="$temp_jpg"  # Modifier la variable globale
                final_extension="jpg"
            else
                "$LOG" add DEBUG "│ Fichier original plus léger (${original_size} vs ${converted_size} octets), conservation de l'original."
                rm -f "$temp_jpg"  # Supprimer la version convertie
            fi
        fi
    fi
    
    # Copier l'image finale dans le dossier EPUB
    mkdir -p "$IMG_DIR"
    set_final_name "$final_extension"
    local final_image_path="$IMG_DIR/$image_file"
    cp "$image_path" "$final_image_path"
    rm -f "$temp_jpg"
    "$LOG" add DEBUG "│ Image finalisée copiée dans : $final_image_path"
}

# Vérifier si l'image est cover ou 4cover
if [[ "$image_basename" == "cover" || "$image_basename" == "4cover" ]]; then
    process_image  # Pas de paramètres, utilise les variables globales
    
    # Récupérer l'extension finale après traitement
    final_extension="${image_file##*.}"
    
    # Génération de la page XHTML correspondante
    if [[ "$image_basename" == "cover" ]]; then
        "$LOG" add DEBUG "│ Génération de la page de couverture au format xhtml."
        distr_python "$PY_DIR/generate_cover.py" "Images/$image_basename.$final_extension"
        "$LOG" add DEBUG "│ Génération xhtml terminée pour cover."
        # Mise à jour du manifest
        "$LOG" add DEBUG "│ Mise à jour du manifest pour cover."
        distr_python "$PY_DIR/update_manifest.py" "Images/$image_basename.$final_extension"
        distr_python "$PY_DIR/update_manifest.py" "Text/page_de_couverture.xhtml"
        distr_python "$PY_DIR/update_manifest.py" "Styles/style-cover.css"
        distr_python "$PY_DIR/update_index.py" "page_de_couverture.xhtml"
    elif [[ "$image_basename" == "4cover" ]]; then
        "$LOG" add DEBUG "│ Génération de la quatrième de couverture au format xhtml."
        distr_python "$PY_DIR/generate_cover.py" "Images/$image_basename.$final_extension"
        "$LOG" add DEBUG "│ Génération xhtml terminée pour 4cover."
        # Mise à jour du manifest
        "$LOG" add DEBUG "│ Mise à jour du manifest pour 4cover."
        distr_python "$PY_DIR/update_manifest.py" "Images/$image_basename.$final_extension"
        distr_python "$PY_DIR/update_manifest.py" "Text/quatrieme_couverture.xhtml"
        distr_python "$PY_DIR/update_manifest.py" "Styles/style-cover.css"
        distr_python "$PY_DIR/update_index.py" "quatrieme_couverture.xhtml"
    fi
else
    # Traitement générique pour les autres images
    process_image  # Pas de paramètres, utilise les variables globales
    
    "$LOG" add DEBUG "│ Mise à jour du manifest pour une image générique."
    distr_python "$PY_DIR/update_manifest.py" "Images/$image_file"
fi

"$LOG" add DEBUG "│ Traitement terminé pour l'image : $image_file"

exit 0
