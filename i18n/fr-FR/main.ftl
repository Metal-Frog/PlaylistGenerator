## PlaylistGenerator – Français

## Barre d'état et messages
status-initial = Glissez un dossier dans la fenêtre ou cliquez sur « Lire la bibliothèque »
status-summary = { $folders } dossiers · { $files } fichiers · { $source }
scanning = Lecture du dossier : { $path } …
scan-aborted = La lecture du dossier a été interrompue.
scan-done = { $folders } dossiers lus · { $files } fichiers · { $source }
status-created = Playlist créée : { $path } ({ $files } fichiers de { $folders } dossiers)
status-cancelled = Création annulée – le fichier existant n'a pas été écrasé.
status-settings-saved = Paramètres enregistrés.
error-no-folder-selected = Veuillez d'abord cocher au moins un dossier à gauche.

## Notifications
toast-no-files-title = Aucun fichier sélectionné
toast-not-created-title = Playlist non créée
toast-created-title = Playlist créée
toast-created-detail =
    { $path }
    { $files } fichiers de { $folders } dossiers

## Aperçu
preview-loading = Lecture de la bibliothèque …
preview-empty =
    Aucun dossier coché.
    Sélectionnez des dossiers à gauche –
    le début du fichier apparaîtra ici.
file-placeholder = Playlist.m3u

## Sélection de dossier et arborescence
folder-picker-title = Choisir un dossier
folder-tooltip =
    { $path }
    { $count } fichier(s) en dessous
folder-tooltip-direct = { $count } fichier(s) directement dans ce dossier

## Barre de titre
app-subtitle = Choisir des dossiers musicaux · Créer une playlist (.m3u)
settings-button = ⚙ Paramètres
settings-button-tooltip = Ouvrir les paramètres
theme-toggle-tooltip = Changer le thème (clair/sombre)
source-none = aucun dossier lu

## Carte de gauche
section-music-folders = DOSSIERS MUSICAUX
search-hint = Rechercher / filtrer …
btn-all-visible = Tous les visibles
btn-all-visible-tooltip = Cocher tous les dossiers de l'affichage actuel
btn-none-visible = Aucun des visibles
btn-none-visible-tooltip = Décocher l'affichage actuel
btn-invert = Inverser
btn-invert-tooltip = Inverser les cases de l'affichage actuel
btn-reload = ↻ Recharger
btn-reload-tooltip = Relire le dernier dossier lu
btn-library = Lire la bibliothèque
library-tooltip =
    Lire la bibliothèque musicale définie :
    { $path }
loading-label = Lecture du dossier …
empty-no-scan = Aucun dossier lu.
empty-drop-hint =
    Glissez des dossiers musicaux dans cette fenêtre –
    ou cliquez sur « Lire la bibliothèque ».
empty-library = Bibliothèque définie : { $path }
empty-no-music = Aucun dossier musical trouvé.
empty-no-music-detail = Aucune musique trouvée dans le dossier { $path }.
empty-no-filter-results = Aucun dossier pour « { $query } ».
empty-filter-hint = Modifiez ou effacez la recherche.
list-footer = { $shown } sur { $total } affichés · { $selected } cochés · { $files } fichiers
splitter-tooltip = Séparateur – glissez pour changer la largeur des deux cartes

## Carte de droite
section-middle-path = CHEMIN INTERMÉDIAIRE (FACULTATIF)
middle-hint = p. ex. Musique
middle-tooltip =
    Préfixé à chaque chemin relatif :
    intermédiaire\\Album\\fichier.mp3
    Laisser vide pour : Album\\fichier.mp3
middle-help = Préfixé aux chemins relatifs – peut être laissé vide.
section-target-path = CHEMIN CIBLE
target-hint = Dossier du fichier de playlist
target-picker-tooltip = Choisir le dossier cible
section-playlist-title = TITRE DE LA PLAYLIST
title-tooltip = Nom du fichier .m3u. L'extension .m3u est ajoutée automatiquement si elle manque.
target-preview = Fichier cible : { $path }
section-preview = APERÇU (DÉBUT DU FICHIER)
btn-generate = Générer

## Glisser-déposer
drop-overlay-title = Déposez le dossier ici
drop-overlay-detail = Le contenu est lu selon les règles connues.

## Confirmation d'écrasement
overwrite-window-title = Le fichier existe déjà
overwrite-headline = Le fichier de playlist existe déjà.
overwrite-question = Voulez-vous écraser le fichier existant ?
btn-cancel = Annuler
btn-overwrite = Écraser

## Paramètres
settings-window-title = Paramètres
section-library = BIBLIOTHÈQUE MUSICALE
library-picker-tooltip = Choisir la bibliothèque musicale
library-help = Par défaut : { $path } – les dossiers parents sont proposés sous forme de liste.
section-design = THÈME
theme-light = ☀ Clair
theme-dark = ☾ Sombre
section-language = LANGUE
lang-de = Deutsch
lang-en = English
lang-fr = Français
lang-it = Italiano
btn-save = Enregistrer

## Erreurs de la couche de données
err-settings-dir = Impossible de créer le dossier des paramètres : { $error }
err-settings-read = Impossible de lire les paramètres : { $error }
err-settings-save = Impossible d'enregistrer les paramètres : { $error }
err-library-not-found = Bibliothèque musicale introuvable : { $path }
err-library-not-dir = La bibliothèque musicale n'est pas un dossier : { $path }
err-library-unreadable = Impossible de lire la bibliothèque musicale ({ $path }) : { $error }
err-title-empty = Veuillez saisir un titre de playlist.
err-title-invalid = Le titre ne contient que des caractères invalides.
err-target-empty = Veuillez indiquer un chemin cible (dossier de la playlist).
err-no-files = Aucun fichier – veuillez cocher au moins un dossier.
err-target-dir = Impossible de créer le dossier cible ({ $path }) : { $error }
err-playlist-save = Impossible d'enregistrer la playlist ({ $path }) : { $error }
