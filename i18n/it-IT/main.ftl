## PlaylistGenerator – Italiano

## Barra di stato e messaggi
status-initial = Trascina una cartella nella finestra o fai clic su « Leggi libreria »
status-summary = { $folders } cartelle · { $files } file · { $source }
scanning = Lettura della cartella: { $path } …
scan-aborted = Lettura della cartella interrotta.
scan-done = { $folders } cartelle lette · { $files } file · { $source }
status-created = Playlist creata: { $path } ({ $files } file da { $folders } cartelle)
status-cancelled = Creazione annullata – il file esistente non è stato sovrascritto.
status-settings-saved = Impostazioni salvate.
error-no-folder-selected = Seleziona prima almeno una cartella a sinistra.

## Notifiche
toast-no-files-title = Nessun file selezionato
toast-not-created-title = Playlist non creata
toast-created-title = Playlist creata
toast-created-detail =
    { $path }
    { $files } file da { $folders } cartelle

## Anteprima
preview-loading = Lettura della libreria …
preview-empty =
    Nessuna cartella selezionata.
    Seleziona le cartelle a sinistra –
    qui apparirà l'inizio del file.
file-placeholder = Playlist.m3u

## Selezione cartella e albero
folder-picker-title = Seleziona cartella
folder-tooltip =
    { $path }
    { $count } file sotto
folder-tooltip-direct = { $count } file direttamente in questa cartella

## Barra del titolo
app-subtitle = Seleziona cartelle musicali · Crea playlist (.m3u)
settings-button = ⚙ Impostazioni
settings-button-tooltip = Apri le impostazioni
theme-toggle-tooltip = Cambia tema (chiaro/scuro)
source-none = nessuna cartella letta

## Scheda sinistra
section-music-folders = CARTELLE MUSICALI
search-hint = Cerca / filtra …
btn-all-visible = Tutte le visibili
btn-all-visible-tooltip = Seleziona tutte le cartelle nella vista corrente
btn-none-visible = Nessuna delle visibili
btn-none-visible-tooltip = Rimuovi le selezioni nella vista corrente
btn-invert = Inverti
btn-invert-tooltip = Inverti le selezioni nella vista corrente
btn-reload = ↻ Ricarica
btn-reload-tooltip = Rileggi l'ultima cartella
btn-library = Leggi libreria
library-tooltip =
    Leggi la libreria musicale definita:
    { $path }
loading-label = Lettura della cartella …
empty-no-scan = Nessuna cartella letta.
empty-drop-hint =
    Trascina le cartelle musicali in questa finestra –
    oppure fai clic su « Leggi libreria ».
empty-library = Libreria definita: { $path }
empty-no-music = Nessuna cartella musicale trovata.
empty-no-music-detail = Nessuna musica trovata nella cartella { $path }.
empty-no-filter-results = Nessuna cartella per « { $query } ».
empty-filter-hint = Modifica o cancella la ricerca.
list-footer = { $shown } di { $total } mostrate · { $selected } selezionate · { $files } file
splitter-tooltip = Divisore – trascina per cambiare la larghezza delle due schede

## Scheda destra
section-middle-path = PERCORSO INTERMEDIO (FACOLTATIVO)
middle-hint = es. Musica
middle-tooltip =
    Anteposto a ogni percorso relativo:
    intermedio\\Album\\file.mp3
    Lascia vuoto per: Album\\file.mp3
middle-help = Anteposto ai percorsi relativi – può essere lasciato vuoto.
section-target-path = PERCORSO DI DESTINAZIONE
target-hint = Cartella del file playlist
target-picker-tooltip = Seleziona la cartella di destinazione
section-playlist-title = TITOLO DELLA PLAYLIST
title-tooltip = Nome del file .m3u. L'estensione .m3u viene aggiunta automaticamente se manca.
target-preview = File di destinazione: { $path }
section-preview = ANTEPRIMA (INIZIO DEL FILE)
btn-generate = Genera

## Trascinamento
drop-overlay-title = Rilascia qui la cartella
drop-overlay-detail = Il contenuto viene letto secondo le regole note.

## Conferma di sovrascrittura
overwrite-window-title = Il file esiste già
overwrite-headline = Il file playlist esiste già.
overwrite-question = Sovrascrivere il file esistente?
btn-cancel = Annulla
btn-overwrite = Sovrascrivi

## Impostazioni
settings-window-title = Impostazioni
section-library = LIBRERIA MUSICALE
library-picker-tooltip = Seleziona la libreria musicale
library-help = Predefinito: { $path } – le cartelle superiori sono proposte come elenco.
section-design = TEMA
theme-light = ☀ Chiaro
theme-dark = ☾ Scuro
section-language = LINGUA
lang-de = Deutsch
lang-en = English
lang-fr = Français
lang-it = Italiano
btn-save = Salva

## Errori del livello dati
err-settings-dir = Impossibile creare la cartella delle impostazioni: { $error }
err-settings-read = Impossibile leggere le impostazioni: { $error }
err-settings-save = Impossibile salvare le impostazioni: { $error }
err-library-not-found = Libreria musicale non trovata: { $path }
err-library-not-dir = La libreria musicale non è una cartella: { $path }
err-library-unreadable = Impossibile leggere la libreria musicale ({ $path }): { $error }
err-title-empty = Inserisci un titolo per la playlist.
err-title-invalid = Il titolo contiene solo caratteri non validi.
err-target-empty = Inserisci un percorso di destinazione (cartella della playlist).
err-no-files = Nessun file – seleziona almeno una cartella.
err-target-dir = Impossibile creare la cartella di destinazione ({ $path }): { $error }
err-playlist-save = Impossibile salvare la playlist ({ $path }): { $error }
