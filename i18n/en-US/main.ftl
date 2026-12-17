## PlaylistGenerator – English

## Status bar and messages
status-initial = Drag a folder into the window or click “Read library”
status-summary = { $folders } folders · { $files } files · { $source }
scanning = Reading folder: { $path } …
scan-aborted = Reading the folder was aborted.
scan-done = { $folders } folders read · { $files } files · { $source }
status-created = Playlist created: { $path } ({ $files } files from { $folders } folders)
status-cancelled = Creation cancelled – the existing file was not overwritten.
status-settings-saved = Settings saved.
error-no-folder-selected = Please check at least one folder on the left first.

## Toasts
toast-no-files-title = No files selected
toast-not-created-title = Playlist not created
toast-created-title = Playlist created
toast-created-detail =
    { $path }
    { $files } files from { $folders } folders

## Preview
preview-loading = Reading library …
preview-empty =
    No folders checked yet.
    Select folders on the left –
    the start of the file will appear here.
file-placeholder = Playlist.m3u

## Folder picker and tree
folder-picker-title = Select folder
folder-tooltip =
    { $path }
    { $count } file(s) underneath
folder-tooltip-direct = { $count } file(s) directly in this folder

## Title bar
app-subtitle = Select music folders · Create playlist (.m3u)
settings-button = ⚙ Settings
settings-button-tooltip = Open program settings
theme-toggle-tooltip = Switch theme (light/dark)
source-none = no folder read yet

## Left card
section-music-folders = MUSIC FOLDERS
search-hint = Search / filter …
btn-all-visible = All visible
btn-all-visible-tooltip = Check all folders in the current view
btn-none-visible = None visible
btn-none-visible-tooltip = Clear checks in the current view
btn-invert = Invert
btn-invert-tooltip = Invert checks in the current view
btn-reload = ↻ Reload
btn-reload-tooltip = Read the last folder again
btn-library = Read library
library-tooltip =
    Read the defined music library:
    { $path }
loading-label = Reading folder …
empty-no-scan = No folder read yet.
empty-drop-hint =
    Drag music folders into this window –
    or click “Read library”.
empty-library = Defined library: { $path }
empty-no-music = No music folders found.
empty-no-music-detail = No music found in folder { $path }.
empty-no-filter-results = No folders for “{ $query }”.
empty-filter-hint = Change or clear the search text.
list-footer = { $shown } of { $total } shown · { $selected } checked · { $files } files
splitter-tooltip = Splitter – drag to change the width of both cards

## Right card
section-middle-path = INTERMEDIATE PATH (OPTIONAL)
middle-hint = e.g. Music
middle-tooltip =
    Prepended to every relative path:
    intermediate\\Album\\file.mp3
    Leave empty for: Album\\file.mp3
middle-help = Prepended to the relative paths – may be left empty.
section-target-path = TARGET PATH
target-hint = Folder for the playlist file
target-picker-tooltip = Select target folder
section-playlist-title = PLAYLIST TITLE
title-tooltip = Name of the .m3u file. The .m3u extension is added automatically if missing.
target-preview = Target file: { $path }
section-preview = PREVIEW (START OF FILE)
btn-generate = Generate

## Drag-and-drop hint
drop-overlay-title = Drop folder here
drop-overlay-detail = The contents are read using the known rules.

## Overwrite confirmation
overwrite-window-title = File already exists
overwrite-headline = The playlist file already exists.
overwrite-question = Overwrite the existing file?
btn-cancel = Cancel
btn-overwrite = Overwrite

## Settings
settings-window-title = Program settings
section-library = MUSIC LIBRARY
library-picker-tooltip = Select music library
library-help = Default: { $path } – parent folders are offered as a list.
section-design = DESIGN
theme-light = ☀ Light
theme-dark = ☾ Dark
section-language = LANGUAGE
lang-de = Deutsch
lang-en = English
lang-fr = Français
lang-it = Italiano
btn-save = Save

## Data layer errors
err-settings-dir = Could not create the settings folder: { $error }
err-settings-read = Could not read the settings: { $error }
err-settings-save = Could not save the settings: { $error }
err-library-not-found = Music library not found: { $path }
err-library-not-dir = Music library is not a folder: { $path }
err-library-unreadable = Music library cannot be read ({ $path }): { $error }
err-title-empty = Please enter a playlist title.
err-title-invalid = The playlist title contains only invalid characters.
err-target-empty = Please enter a target path (folder for the playlist).
err-no-files = No files – please check at least one folder.
err-target-dir = Could not create the target folder ({ $path }): { $error }
err-playlist-save = Could not save the playlist ({ $path }): { $error }
