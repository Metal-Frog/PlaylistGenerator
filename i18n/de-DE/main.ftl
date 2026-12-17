## PlaylistGenerator – Deutsch (Fall back / vollständige Referenz)

## Statuszeile und Meldungen
status-initial = Ordner in das Fenster ziehen oder „Bibliothek einlesen“ klicken
status-summary = { $folders } Ordner · { $files } Dateien · { $source }
scanning = Ordner wird eingelesen: { $path } …
scan-aborted = Einlesen des Ordners ist abgebrochen.
scan-done = { $folders } Ordner eingelesen · { $files } Dateien · { $source }
status-created = Playlist erstellt: { $path } ({ $files } Dateien aus { $folders } Ordnern)
status-cancelled = Erstellen abgebrochen – bestehende Datei wurde nicht überschrieben.
status-settings-saved = Einstellungen gespeichert.
error-no-folder-selected = Bitte zuerst mindestens einen Ordner links anhaken.

## Hinweise (Toasts)
toast-no-files-title = Keine Dateien ausgewählt
toast-not-created-title = Playlist nicht erstellt
toast-created-title = Playlist erstellt
toast-created-detail =
    { $path }
    { $files } Dateien aus { $folders } Ordnern

## Vorschau
preview-loading = Bibliothek wird eingelesen …
preview-empty =
    Noch keine Ordner angehakt.
    Links Ordner auswählen –
    hier steht dann der Anfang der Datei.
file-placeholder = Playlisttitel.m3u

## Ordnerauswahl und Baum
folder-picker-title = Ordner auswählen
folder-tooltip =
    { $path }
    { $count } Datei(en) darunter
folder-tooltip-direct = { $count } Datei(en) direkt in diesem Ordner

## Titelleiste
app-subtitle = Musikordner auswählen · Playlist (.m3u) erzeugen
settings-button = ⚙ Einstellungen
settings-button-tooltip = Programmeinstellungen öffnen
theme-toggle-tooltip = Design wechseln (hell/dunkel)
source-none = noch kein Ordner eingelesen

## Linke Karte
section-music-folders = MUSIKORDNER
search-hint = Suchen / filtern …
btn-all-visible = Alle sichtbaren
btn-all-visible-tooltip = Alle Ordner der aktuellen Anzeige anhaken
btn-none-visible = Keine sichtbaren
btn-none-visible-tooltip = Haken der aktuellen Anzeige entfernen
btn-invert = Umkehren
btn-invert-tooltip = Haken der aktuellen Anzeige umkehren
btn-reload = ↻ Neu laden
btn-reload-tooltip = Zuletzt eingelesenen Ordner erneut lesen
btn-library = Bibliothek einlesen
library-tooltip =
    Definierte Musikbibliothek einlesen:
    { $path }
loading-label = Ordner wird eingelesen …
empty-no-scan = Noch kein Ordner eingelesen.
empty-drop-hint =
    Musikordner in dieses Fenster ziehen –
    alternativ „Bibliothek einlesen“ anklicken.
empty-library = Definierte Bibliothek: { $path }
empty-no-music = Keine Musikordner gefunden.
empty-no-music-detail = Im Ordner { $path } wurde keine Musik gefunden.
empty-no-filter-results = Keine Ordner für „{ $query }“.
empty-filter-hint = Suchtext ändern oder löschen.
list-footer = { $shown } von { $total } angezeigt · { $selected } ausgewählt · { $files } Dateien
splitter-tooltip = Splitter – Breite der beiden Karten ziehen

## Rechte Karte
section-middle-path = ZWISCHENPFAD (OPTIONAL)
middle-hint = z. B. Musik
middle-tooltip =
    Wird jedem relativen Pfad vorangestellt:
    zwischenpfad\\Album\\Datei.mp3
    Leer lassen für: Album\\Datei.mp3
middle-help = Wird den relativen Pfaden vorangestellt – leer lassen ist möglich.
section-target-path = ZIELPFAD
target-hint = Ordner für die Playlist-Datei
target-picker-tooltip = Zielordner auswählen
section-playlist-title = PLAYLISTTITEL
title-tooltip = Name der .m3u-Datei. Die Endung .m3u wird automatisch ergänzt, wenn sie fehlt.
target-preview = Zieldatei: { $path }
section-preview = VORSCHAU (ANFANG DER DATEI)
btn-generate = Generieren

## Drag-and-drop-Hinweis
drop-overlay-title = Ordner hier ablegen
drop-overlay-detail = Der Inhalt wird nach den bekannten Regeln eingelesen.

## Nachfrage beim Überschreiben
overwrite-window-title = Datei existiert bereits
overwrite-headline = Die Playlist-Datei gibt es schon.
overwrite-question = Soll die bestehende Datei überschrieben werden?
btn-cancel = Abbrechen
btn-overwrite = Überschreiben

## Einstellungen
settings-window-title = Programmeinstellungen
section-library = MUSIKBIBLIOTHEK
library-picker-tooltip = Musikbibliothek auswählen
library-help = Standard: { $path } – Ordner darüber werden als Liste angeboten.
section-design = DESIGN
theme-light = ☀ Hell
theme-dark = ☾ Dunkel
section-language = SPRACHE
lang-de = Deutsch
lang-en = English
lang-fr = Français
lang-it = Italiano
btn-save = Speichern

## Fehlermeldungen der Datenschicht
err-settings-dir = Einstellungsordner konnte nicht erstellt werden: { $error }
err-settings-read = Einstellungen konnten nicht gelesen werden: { $error }
err-settings-save = Einstellungen konnten nicht gespeichert werden: { $error }
err-library-not-found = Musikbibliothek nicht gefunden: { $path }
err-library-not-dir = Musikbibliothek ist kein Ordner: { $path }
err-library-unreadable = Musikbibliothek kann nicht gelesen werden ({ $path }): { $error }
err-title-empty = Bitte einen Playlisttitel angeben.
err-title-invalid = Der Playlisttitel enthält nur ungültige Zeichen.
err-target-empty = Bitte einen Zielpfad angeben (Ordner für die Playlist).
err-no-files = Keine Dateien – bitte mindestens einen Ordner anhaken.
err-target-dir = Zielordner konnte nicht erstellt werden ({ $path }): { $error }
err-playlist-save = Playlist konnte nicht gespeichert werden ({ $path }): { $error }
