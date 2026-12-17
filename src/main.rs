//! PlaylistGenerator – Oberfläche mit **egui/eframe**.
//!
//! Aufbau wie im Sketch und an EspansoGUI (egui-Variante) orientiert:
//! neutrales MailCraft-inspiriertes Grau, Karten mit 1px-Rand, Titelzeile
//! oben, Statuszeile unten. Links die Musikordner mit Checkboxen und
//! Suche darüber, rechts Zwischenpfad, Zielpfad, Playlisttitel und der
//! Generieren-Button. Das Zahnrad öffnet die Programmeinstellungen
//! (Musikbibliothek und helles/dunkles Design).
//!
//! Beim Start wird **nicht** automatisch eingelesen: Die Liste bleibt
//! leer, bis ein Ordner per Drag-and-drop in das Fenster gezogen wird
//! oder der Button „Bibliothek einlesen“ die definierte Bibliothek
//! lädt. „Neu laden“ wiederholt die jeweils letzte Quelle.
//!
//! Starten:
//!     cargo run
//! Release:
//!     cargo build --release
//!
//! Einstellungen liegen in `%LOCALAPPDATA%\PlaylistGenerator\settings.json`.
//! Zielpfad, Zwischenpfad, Playlisttitel und Fensterposition/-größe
//! werden in denselben Einstellungen gespeichert und beim nächsten
//! Start wiederhergestellt.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::mpsc::{channel, Receiver, TryRecvError};
use std::time::{Duration, Instant};

use eframe::egui::{self, Color32, Rounding, Shadow, Stroke};
use playlist_generator_lib::model::{self, CheckState, FolderEntry, Settings};
use playlist_generator_lib::{fl, i18n};

/// App-Icon für die Windows-Titelzeile (wird beim Start geladen).
const APP_ICON_PNG: &[u8] = include_bytes!("../assets/icon.png");

/// Kurzer, automatisch verschwindender Hinweis (in-app statt
/// Windows-Benachrichtigung – keine zusätzlichen Abhängigkeiten).
struct Toast {
    /// Fettgedruckte erste Zeile (z. B. „Playlist erstellt“).
    title: String,
    /// Detailzeile (Dateipfad, Dateianzahl …).
    detail: String,
    /// Rot statt grün, wenn etwas schiefgelaufen ist.
    error: bool,
    /// Zeitpunkt, zu dem der Hinweis verschwindet.
    until: Instant,
}

/// Aufbereitetes Erzeugen einer Playlist, das noch auf eine
/// Bestätigung wartet (Datei existiert bereits).
struct PendingGenerate {
    /// Ziel-Datei, die geschrieben werden soll.
    out_path: PathBuf,
    /// Bereits fertig berechnete Playlist-Zeilen (relative Pfade).
    lines: Vec<String>,
    /// Anzahl ausgewählter oberster Ordner (für die Erfolgsmeldung).
    selected_albums: usize,
}

struct PlaylistApp {
    /// Dauerhaft gespeicherte Einstellungen (Bibliothek, Design, zuletzt
    /// benutzter Ziel-/Zwischenpfad).
    settings: Settings,
    /// Aktuell dunkles Design? (gespeicherter Wert, Vorschau im
    /// Einstellungsfenster läuft über `settings_draft_dark`)
    dark: bool,

    /// Baum der Auswahlliste (aus dem zuletzt eingelesenen Ordner).
    entries: Vec<FolderEntry>,
    /// Ordner, dessen Inhalt gerade in der Liste steht. `None` = es
    /// wurde noch nichts eingelesen (Startzustand). Das kann der per
    /// Drag-and-drop abgelegte Ordner oder die definierte Bibliothek
    /// sein.
    scan_root: Option<PathBuf>,
    /// Wird während eines laufenden Scans ein Ordner abgelegt, wird
    /// er hier gemerkt und nach Abschluss des aktuellen Scans gelesen.
    pending_scan: Option<PathBuf>,

    /// Zuletzt gesehene Fensterposition/-größe (wird beim Beenden und
    /// bei jeder Einstellungsspeicherung mitgesichert).
    last_window_rect: Option<(i32, i32, u32, u32)>,
    /// Suchtext über der Liste.
    search: String,

    /// Textfelder auf der rechten Seite.

    /// Optionaler Zwischenpfad, der jedem relativen Pfad in der
    /// `.m3u` vorangestellt wird (z. B. `Musik`).
    middle_path: String,
    /// Ordner, in den die `.m3u` geschrieben wird.
    target_dir: String,
    /// Dateiname der Playlist; `.m3u` wird bei Bedarf ergänzt.
    playlist_title: String,

    /// Text der Statuszeile unten im Fenster.
    status: String,
    /// `true`, wenn `status` eine Fehlermeldung ist (rote Schrift).
    status_error: bool,

    /// Aktuell sichtbarer Hinweis nach dem Generieren (oder `None`).
    toast: Option<Toast>,
    /// Steht an, nachdem der Nutzer „Generieren“ gedrückt hat, aber
    /// die Zieldatei schon existiert – dann wird erst nachgefragt.
    pending_generate: Option<PendingGenerate>,
    /// Läuft gerade das Einlesen der Bibliothek (im Hintergrund)?
    loading: bool,
    /// Kanal, über den der Hintergrund-Thread das Scan-Ergebnis
    /// liefert; `None`, wenn gerade kein Scan läuft.
    scan_receiver: Option<Receiver<Result<Vec<FolderEntry>, String>>>,

    /// Einstellungsfenster offen? Die beiden Werte darunter sind
    /// die Entwürfe im Fenster – sie werden erst beim Speichern in
    /// die echten Einstellungen übernommen.
    settings_open: bool,
    settings_draft_path: String,
    settings_draft_dark: bool,
    /// Entwurf der Sprachauswahl im Einstellungsfenster.
    settings_draft_language: String,
}

impl PlaylistApp {
    /// Erzeugt die App aus den geladenen Einstellungen.
    ///
    /// Die drei Textfelder starten mit den zuletzt gespeicherten
    /// Werten. Die Baumliste bleibt beim Start bewusst **leer**: Erst
    /// ein per Drag-and-drop abgelegter Ordner oder ein Klick auf
    /// „Bibliothek einlesen“ füllt sie (kein automatischer Start-Scan).
    fn new(settings: Settings) -> Self {
        let language = settings.language.clone();
        Self {
            dark: settings.dark,
            middle_path: settings.middle_path.clone(),
            target_dir: settings.target_dir.clone(),
            playlist_title: settings.playlist_title.clone(),
            settings,
            entries: Vec::new(),
            scan_root: None,
            pending_scan: None,
            last_window_rect: None,
            search: String::new(),
            status: fl!("status-initial").to_string(),
            status_error: false,
            loading: false,
            scan_receiver: None,
            settings_open: false,
            settings_draft_path: String::new(),
            settings_draft_dark: false,
            settings_draft_language: language,
            toast: None,
            pending_generate: None,
        }
    }

    // ------------------------------------------------------------- Laden

    /// Die in den Einstellungen definierte Musikbibliothek einlesen
    /// (Button „Bibliothek einlesen“).
    fn start_scan(&mut self) {
        let library = self.settings.library_path.clone();
        self.start_scan_from(library);
    }

    /// Einen beliebigen Ordner im Hintergrund einlesen – entweder den
    /// per Drag-and-drop abgelegten oder die definierte Bibliothek.
    /// Der Ordner kann auf einem Netzlaufwerk liegen, deshalb läuft
    /// der Scan in einem eigenen Thread und das Fenster bleibt sofort
    /// bedienbar.
    fn start_scan_from(&mut self, path: PathBuf) {
        // Ein zweiter Scan parallel ist nicht nötig; der neue Ordner
        // wird gemerkt und nach dem laufenden Scan nachgeholt.
        if self.loading {
            self.pending_scan = Some(path);
            return;
        }

        // Einfacher mpsc-Kanal: Der Thread schickt genau ein Ergebnis
        // (Baum oder Fehlermeldung) zurück an die Oberfläche.
        let (sender, receiver) = channel();
        let scan_path = path.clone();
        std::thread::spawn(move || {
            let _ = sender.send(model::scan_library(&scan_path));
        });
        self.scan_receiver = Some(receiver);
        self.scan_root = Some(path.clone());
        self.loading = true;
        self.status_error = false;
        self.status = fl!("scanning", path = path.display().to_string());
    }

    /// Scan als beendet markieren und – falls währenddessen ein neuer
    /// Ordner abgelegt wurde – dessen Scan direkt anschließen.
    fn finish_scan(&mut self) {
        self.loading = false;
        self.scan_receiver = None;
        if let Some(path) = self.pending_scan.take() {
            self.start_scan_from(path);
        }
    }

    /// Ergebnis eines Hintergrund-Scans abholen, falls eines da ist.
    ///
    /// Wird in jedem Frame aufgerufen; solange der Thread noch
    /// arbeitet, passiert hier nichts (der nächste Frame fragt erneut
    /// an – `update` sorgt dafür, dass während des Ladens weiter
    /// gezeichnet wird).
    fn poll_scan(&mut self) {
        // Zustand erst aus dem Kanal holen, danach die App verändern
        // (sonst überlappt eine ausgeliehene Referenz auf den Receiver
        // die Änderung an `self`).
        enum Poll {
            NoScan,
            Waiting,
            Result(Result<Vec<FolderEntry>, String>),
            Failed,
        }
        let poll = if let Some(receiver) = self.scan_receiver.as_ref() {
            match receiver.try_recv() {
                Ok(value) => Poll::Result(value),
                Err(TryRecvError::Empty) => Poll::Waiting,
                Err(TryRecvError::Disconnected) => Poll::Failed,
            }
        } else {
            Poll::NoScan
        };

        match poll {
            // Noch kein Ergebnis da – nächster Frame fragt erneut an.
            Poll::NoScan | Poll::Waiting => {}
            // Thread unerwartet beendet.
            Poll::Failed => {
                self.set_error(fl!("scan-aborted").to_string());
                self.finish_scan();
            }
            Poll::Result(Ok(entries)) => {
                // Erfolg: Haken der bisherigen Einträge übernehmen,
                // damit ein Neu-Laden die Auswahl nicht zurücksetzt.
                // Schlüssel ist der echte Ordnerpfad.
                let mut previous: HashMap<PathBuf, bool> = HashMap::new();
                model::collect_selection(&self.entries, &mut previous);
                let mut entries = entries;
                model::restore_selection(&mut entries, &previous);
                let folders = model::count_nodes(&entries);
                let files = model::count_tracks(&entries);
                self.entries = entries;
                let source = self
                    .scan_root
                    .as_ref()
                    .map(|path| path.display().to_string())
                    .unwrap_or_default();
                self.status_error = false;
                self.status = fl!(
                    "scan-done",
                    folders = folders.to_string(),
                    files = files.to_string(),
                    source = source
                );
                self.finish_scan();
            }
            Poll::Result(Err(error)) => {
                // Der Thread ist fertig, aber der Ordner ließ sich
                // nicht lesen – Fehler in der Statuszeile zeigen.
                self.set_error(error);
                self.finish_scan();
            }
        }
    }

    // --------------------------------------------------------- Aktionen

    /// Fehlermeldung in der Statuszeile anzeigen (rot).
    fn set_error(&mut self, message: String) {
        self.status_error = true;
        self.status = message;
    }

    /// Erfolgs-/Hinweismeldung in der Statuszeile anzeigen.
    fn set_ok(&mut self, message: String) {
        self.status_error = false;
        self.status = message;
    }

    /// Deutlichen, kurz sichtbaren Hinweis einblenden (Toast).
    fn show_toast(&mut self, title: impl Into<String>, detail: impl Into<String>, error: bool) {
        self.toast = Some(Toast {
            title: title.into(),
            detail: detail.into(),
            error,
            until: Instant::now() + Duration::from_secs(5),
        });
    }

    /// Zielpfad, Zwischenpfad, Playlisttitel und die zuletzt gesehene
    /// Fensterposition in die Einstellungen übernehmen und speichern.
    /// Wird bei jeder Feldänderung, beim Generieren und beim Beenden
    /// aufgerufen – so steht beim nächsten Start alles wieder da.
    fn persist_fields(&mut self) -> Result<(), String> {
        self.settings.target_dir = self.target_dir.clone();
        self.settings.middle_path = self.middle_path.clone();
        self.settings.playlist_title = self.playlist_title.clone();
        if let Some((x, y, w, h)) = self.last_window_rect {
            self.settings.window_x = Some(x);
            self.settings.window_y = Some(y);
            self.settings.window_width = Some(w);
            self.settings.window_height = Some(h);
        }
        model::save_settings(&self.settings)
    }

    /// Aktuelle Fensterposition/-größe merken (nicht im maximierten
    /// oder minimierten Zustand – dann gilt der alte Wert weiter).
    ///
    /// Wichtig: Die Position kommt vom äußeren Rahmen (`outer_rect`),
    /// die Größe aber vom Innenbereich (`inner_rect`). Beim
    /// Wiederherstellen setzt `with_inner_size` genau diese
    /// Innenmaße – mit Außenmaßen würde das Fenster bei jedem Start
    /// um Rahmen und Titelzeile wachsen.
    fn track_window_rect(&mut self, ctx: &egui::Context) {
        let (outer, inner, maximized, minimized) = ctx.input(|i| {
            let v = i.viewport();
            (v.outer_rect, v.inner_rect, v.maximized, v.minimized)
        });
        if maximized == Some(true) || minimized == Some(true) {
            return;
        }
        if let Some(outer_rect) = outer {
            // Innenmaße bevorzugen; notfalls auf die Außenmaße fallen.
            let size_rect = inner.unwrap_or(outer_rect);
            let w = size_rect.width().round() as i64;
            let h = size_rect.height().round() as i64;
            if w >= 300 && h >= 200 {
                self.last_window_rect = Some((
                    outer_rect.min.x.round() as i32,
                    outer_rect.min.y.round() as i32,
                    w as u32,
                    h as u32,
                ));
            }
        }
    }

    /// Theme umschalten und dauerhaft speichern.
    fn toggle_theme(&mut self) {
        self.dark = !self.dark;
        self.settings.dark = self.dark;
        if let Err(error) = self.persist_fields() {
            self.set_error(error);
        }
    }

    /// Sprache umstellen, dauerhaft speichern und die bereits
    /// erzeugten Statusmeldungen in der neuen Sprache neu setzen.
    fn switch_language(&mut self, language: &str) {
        if language == self.settings.language {
            return;
        }
        if let Err(error) = i18n::set_language(language) {
            self.set_error(error);
            return;
        }
        self.settings.language = language.to_string();
        self.settings_draft_language = language.to_string();
        self.status = fl!("status-initial");
        self.status_error = false;
        if let Err(error) = self.persist_fields() {
            self.set_error(error);
        }
    }

    /// Einstellungsfenster öffnen: Aktuelle Werte in die Entwurfs-
    /// felder kopieren, damit „Abbrechen“ nichts verändert.
    fn open_settings(&mut self) {
        self.settings_draft_path = self.settings.library_path.to_string_lossy().to_string();
        self.settings_draft_dark = self.dark;
        self.settings_draft_language = self.settings.language.clone();
        self.settings_open = true;
    }

    /// Generieren-Button: Playlist aus den angehakten Ordnern schreiben.
    ///
    /// Ablauf: relative Pfade aller angehakten Dateien bauen, Zielpfad
    /// bestimmen. Existiert die Datei bereits, wird erst nachgefragt
    /// (`pending_generate`), sonst wird sofort geschrieben.
    fn generate(&mut self) {
        // Relative Pfade (inkl. Zwischenpfad) aus dem Baum sammeln.
        let lines = model::build_lines(&self.entries, &self.middle_path);
        if lines.is_empty() {
            let msg = fl!("error-no-folder-selected").to_string();
            self.set_error(msg.clone());
            self.show_toast(fl!("toast-no-files-title"), msg, true);
            return;
        }
        let selected_albums = model::count_selected_own(&self.entries);

        let out_path = match model::playlist_path(&self.target_dir, &self.playlist_title) {
            Ok(path) => path,
            Err(error) => {
                self.set_error(error.clone());
                self.show_toast(fl!("toast-not-created-title"), error, true);
                return;
            }
        };

        // Datei schon vorhanden? Dann erst nachfragen, nicht still ersetzen.
        if out_path.exists() {
            self.pending_generate = Some(PendingGenerate {
                out_path,
                lines,
                selected_albums,
            });
            return;
        }

        self.write_playlist(out_path, lines, selected_albums);
    }

    /// Playlist tatsächlich schreiben (nach Bestätigung oder wenn sie neu ist).
    fn write_playlist(&mut self, out_path: PathBuf, lines: Vec<String>, selected_albums: usize) {
        match model::write_playlist(&out_path, &lines) {
            Ok(()) => {
                // Eingaben (inkl. Titel) für den nächsten Start merken.
                let _ = self.persist_fields();
                let detail = fl!(
                    "toast-created-detail",
                    path = out_path.display().to_string(),
                    files = lines.len().to_string(),
                    folders = selected_albums.to_string()
                );
                self.set_ok(fl!(
                    "status-created",
                    path = out_path.display().to_string(),
                    files = lines.len().to_string(),
                    folders = selected_albums.to_string()
                ));
                self.show_toast(fl!("toast-created-title"), detail, false);
            }
            Err(error) => {
                self.set_error(error.clone());
                self.show_toast(fl!("toast-not-created-title"), error, true);
            }
        }
    }

    /// Erste Einträge der künftigen Datei als Vorschau anzeigen.
    /// Bricht früh ab, damit auch bei tausenden angehakten Dateien
    /// nicht alles in jedem Frame neu gebaut wird.
    fn preview_text(&self) -> String {
        if self.loading {
            return fl!("preview-loading").to_string();
        }
        let middle = model::normalize_middle_path(&self.middle_path);
        let mut out = String::from("#EXTM3U");
        let mut shown = 0usize;

        // Den Baum rekursiv durchlaufen und die ersten acht Zeilen
        // der künftigen Datei zusammensetzen (wie `build_lines`,
        // nur mit früher Abbruchgrenze für die Anzeige).
        fn visit(entry: &FolderEntry, middle: &str, shown: &mut usize, out: &mut String) {
            if *shown >= 8 {
                return;
            }
            if entry.selected {
                for track in &entry.tracks {
                    if *shown >= 8 {
                        return;
                    }
                    let mut parts: Vec<&str> = Vec::new();
                    if !middle.is_empty() {
                        parts.push(middle);
                    }
                    parts.push(&entry.rel_path);
                    if !track.sub_path.is_empty() {
                        parts.push(&track.sub_path);
                    }
                    parts.push(&track.file_name);
                    out.push('\n');
                    out.push_str(&parts.join("\\"));
                    *shown += 1;
                }
            }
            for child in &entry.children {
                visit(child, middle, shown, out);
            }
        }

        for entry in &self.entries {
            visit(entry, &middle, &mut shown, &mut out);
            if shown >= 8 {
                break;
            }
        }
        if shown == 0 {
            out.push_str("\n\n");
            out.push_str(&fl!("preview-empty"));
        }
        out
    }

    /// Ziel-Datei, wie sie mit den aktuellen Feldern heißen würde.
    fn target_preview(&self) -> String {
        let target = self.target_dir.trim();
        let file = match model::playlist_filename(&self.playlist_title) {
            Ok(name) => name,
            Err(_) => fl!("file-placeholder").to_string(),
        };
        if target.is_empty() {
            file
        } else {
            format!("{}\\{}", target.trim_end_matches(['\\', '/']), file)
        }
    }
}

/// Ordner-Auswahldialog für die „..."-Buttons.
///
/// `initial` ist der aktuelle Feldinhalt: Existiert der Ordner, öffnet
/// der Dialog dort; sonst startet er im Standardordner. `None` heißt:
/// Auswahl abgebrochen, das Feld bleibt unverändert.
fn pick_folder(initial: &str) -> Option<PathBuf> {
    let mut dialog = rfd::FileDialog::new().set_title(fl!("folder-picker-title"));

    let initial_path = PathBuf::from(initial.trim());
    if initial_path.is_dir() {
        dialog = dialog.set_directory(initial_path);
    }

    dialog.pick_folder()
}

/// Was die Buttons „Alle/Keine sichtbaren“ und „Umkehren“ mit den
/// sichtbaren eigenen Dateien eines Knotens machen.
#[derive(Debug, Clone, Copy)]
enum VisibleAction {
    All,
    None,
    Invert,
}

/// Sichtbar ist ein Knoten, wenn er selbst oder einer seiner
/// Unterordner den Suchtext enthält. So bleibt z. B. beim Suchen nach
/// einem Album der Künstler-Ordner darüber als Kontext stehen.
fn entry_is_visible(entry: &FolderEntry, query: &str) -> bool {
    model::matches_filter(entry, query) || entry.children.iter().any(|c| entry_is_visible(c, query))
}

/// Sichtbare Knoten der Liste zählen (inkl. Unterordner).
fn count_visible(entries: &[FolderEntry], query: &str) -> usize {
    entries
        .iter()
        .map(|e| usize::from(entry_is_visible(e, query)) + count_visible(&e.children, query))
        .sum()
}

/// Die Aktion auf alle sichtbaren Ordner mit eigenen Dateien anwenden.
/// Reine Sammelordner haben keine eigenen Dateien und werden über
/// ihre Kinder gesteuert; nicht sichtbare Unterordner bleiben in
/// ihrem bisherigen Zustand.
fn apply_visible_action(entry: &mut FolderEntry, query: &str, action: VisibleAction) {
    if !entry_is_visible(entry, query) {
        return;
    }
    if !entry.tracks.is_empty() {
        entry.selected = match action {
            VisibleAction::All => true,
            VisibleAction::None => false,
            VisibleAction::Invert => !entry.selected,
        };
    }
    for child in &mut entry.children {
        apply_visible_action(child, query, action);
    }
}

/// Einen Baum-Knoten als eingerückte Zeile mit Drei-Zustands-Haken
/// zeichnen: ✓ = alles darunter angehakt, – = nur einiges,
/// leer = nichts. Ein Klick auf einen nicht voll angehakten Ordner
/// hakt ihn und alle Unterordner an; ein Klick auf einen voll
/// angehakten Ordner nimmt alle Haken darunter weg.
fn render_folder_entry(ui: &mut egui::Ui, entry: &mut FolderEntry, query: &str) {
    if !entry_is_visible(entry, query) {
        return;
    }
    // Zustand (an / aus / teils) leitet sich immer aus dem ganzen
    // Teilbaum ab – deshalb wird er hier frisch berechnet und nicht
    // aus `entry.selected` allein gelesen.
    let state = entry.check_state();

    // Tooltip: voller Pfad plus Dateianzahlen (insgesamt / direkt).
    let mut tooltip = fl!(
        "folder-tooltip",
        path = entry.folder_path.display().to_string(),
        count = entry.total_track_count().to_string()
    );
    if !entry.tracks.is_empty() {
        tooltip.push('\n');
        tooltip.push_str(&fl!(
            "folder-tooltip-direct",
            count = entry.tracks.len().to_string()
        ));
    }

    ui.horizontal(|ui| {
        // Einrückung: 18 Punkte je Ebene über der obersten Ebene.
        ui.add_space(entry.depth as f32 * 18.0);

        let (rect, box_response) =
            ui.allocate_exact_size(egui::vec2(17.0, 17.0), egui::Sense::click());
        // Kleiner Abstand zwischen Haken und Ordnername.
        ui.add_space(4.0);
        let visuals = ui.visuals();
        let (fill, stroke_color) = match state {
            CheckState::Checked | CheckState::Partial => (accent(), accent()),
            CheckState::Unchecked => {
                let fill = if box_response.hovered() {
                    if visuals.dark_mode {
                        Color32::from_gray(70)
                    } else {
                        Color32::from_gray(235)
                    }
                } else if visuals.dark_mode {
                    Color32::from_gray(32)
                } else {
                    Color32::WHITE
                };
                let stroke = if visuals.dark_mode {
                    Color32::from_gray(120)
                } else {
                    Color32::from_gray(160)
                };
                (fill, stroke)
            }
        };
        let painter = ui.painter();
        painter.rect_filled(rect, Rounding::same(2.0), fill);
        painter.rect_stroke(
            rect,
            Rounding::same(2.0),
            Stroke::new(1.0_f32, stroke_color),
        );
        match state {
            CheckState::Checked => {
                painter.add(egui::Shape::line(
                    vec![
                        rect.left_center() + egui::vec2(3.0, 0.5),
                        rect.center() + egui::vec2(0.5, 3.5),
                        rect.right_center() + egui::vec2(-3.0, -4.0),
                    ],
                    Stroke::new(1.8_f32, Color32::WHITE),
                ));
            }
            CheckState::Partial => {
                painter.add(egui::Shape::line(
                    vec![
                        rect.left_center() + egui::vec2(3.5, 0.0),
                        rect.right_center() + egui::vec2(-3.5, 0.0),
                    ],
                    Stroke::new(1.8_f32, Color32::WHITE),
                ));
            }
            CheckState::Unchecked => {}
        }

        let mut text = egui::RichText::new(entry.folder_name.clone());
        if !entry.children.is_empty() && entry.tracks.is_empty() {
            // Reine Sammelordner (z. B. Künstler) fett hervorheben.
            text = text.strong();
        }
        // Wichtig: `truncate()` verhindert, dass ein langer Ordnername
        // das horizontale Layout und damit die ganze Karte über ihre
        // zugewiesene Breite hinaus dehnt (das verschiebt sonst nach
        // dem Einlesen den Splitter und den rechten Button). Der volle
        // Name steht weiterhin im Tooltip oben.
        let label_response = ui.add(
            egui::Label::new(text)
                .sense(egui::Sense::click())
                .truncate(),
        );

        // Klick auf Haken oder Beschriftung schaltet die Zeile um:
        // voll angehakt -> alles darunter abwählen, sonst alles anhaken.
        let clicked = box_response.clicked() || label_response.clicked();
        box_response.on_hover_text(tooltip.clone());
        label_response.on_hover_text(tooltip);
        if clicked {
            let new_value = state != CheckState::Checked;
            entry.set_subtree_selected(new_value);
        }
    });

    for child in &mut entry.children {
        render_folder_entry(ui, child, query);
    }
}

// ---------------------------------------------------------------------------
// MailCraft-inspiriertes Design (wie EspansoGUI-egui)
// ---------------------------------------------------------------------------

/// Zurückhaltendes Outlook-Blau als Akzent.
fn accent() -> Color32 {
    Color32::from_rgb(68, 114, 196)
}

/// Neutrales Grau-Thema, hell oder dunkel.
///
/// Aufbau: egui-Standardthema als Basis nehmen und danach Fenster,
/// Panels, Auswahlfarben und alle Widget-Zustände einheitlich auf
/// ruhiges Grau mit feiner 1px-Kontur und ohne Schatten einstellen.
fn mailcraft_visuals(dark: bool) -> egui::Visuals {
    let mut visuals = if dark {
        egui::Visuals::dark()
    } else {
        egui::Visuals::light()
    };

    let hairline = if dark {
        Color32::from_rgb(70, 70, 70)
    } else {
        Color32::from_rgb(210, 210, 210)
    };
    let base = if dark {
        Color32::from_rgb(43, 43, 43)
    } else {
        Color32::from_rgb(245, 245, 245)
    };
    let panel = if dark {
        Color32::from_rgb(48, 48, 48)
    } else {
        Color32::from_rgb(240, 240, 240)
    };

    // Fenster, Panels und Ecken.
    visuals.dark_mode = dark;
    visuals.window_fill = base;
    visuals.panel_fill = panel;
    visuals.window_rounding = Rounding::same(3.0);
    visuals.menu_rounding = Rounding::same(2.0);
    visuals.window_shadow = Shadow::NONE;
    visuals.popup_shadow = Shadow::NONE;
    visuals.window_stroke = Stroke::new(1.0_f32, hairline);
    visuals.faint_bg_color = if dark {
        Color32::from_rgb(55, 55, 55)
    } else {
        Color32::from_rgb(232, 232, 232)
    };
    visuals.extreme_bg_color = if dark {
        Color32::from_rgb(32, 32, 32)
    } else {
        Color32::from_rgb(255, 255, 255)
    };
    visuals.code_bg_color = visuals.extreme_bg_color;
    visuals.hyperlink_color = accent();

    // Keine gestreiften Zeilen – die Listen bleiben ruhig einfarbig.
    visuals.striped = false;
    visuals.selection.bg_fill = if dark {
        Color32::from_rgb(38, 79, 120)
    } else {
        Color32::from_rgb(207, 226, 255)
    };

    // Alle Widget-Zustände bekommen dieselbe Eckenrundung und Kontur.
    let widgets = [
        &mut visuals.widgets.noninteractive,
        &mut visuals.widgets.inactive,
        &mut visuals.widgets.hovered,
        &mut visuals.widgets.active,
        &mut visuals.widgets.open,
    ];
    for widget in widgets {
        widget.rounding = Rounding::same(2.0);
        widget.bg_stroke = Stroke::new(1.0_f32, hairline);
    }
    visuals.widgets.inactive.weak_bg_fill = if dark {
        Color32::from_rgb(60, 60, 60)
    } else {
        Color32::from_rgb(250, 250, 250)
    };
    visuals.widgets.hovered.weak_bg_fill = if dark {
        Color32::from_rgb(72, 72, 72)
    } else {
        Color32::from_rgb(230, 236, 248)
    };
    visuals.widgets.active.weak_bg_fill = if dark {
        Color32::from_rgb(38, 79, 120)
    } else {
        Color32::from_rgb(207, 226, 255)
    };

    visuals
}

/// Kleine Beschriftung in normaler UI-Schrift.
fn small_label(ui: &mut egui::Ui, text: impl Into<String>, color: Color32) {
    ui.label(egui::RichText::new(text).size(11.5).color(color));
}

/// Karte mit abgerundeten Ecken und 1px-Rand – wie die Bereiche in MailCraft.
fn card_frame(dark: bool) -> egui::Frame {
    let border = if dark {
        Color32::from_rgb(68, 68, 68)
    } else {
        Color32::from_rgb(210, 210, 210)
    };
    let fill = if dark {
        Color32::from_rgb(51, 51, 51)
    } else {
        Color32::from_rgb(250, 250, 250)
    };
    egui::Frame {
        inner_margin: egui::Margin::same(10.0),
        rounding: Rounding::same(6.0),
        stroke: Stroke::new(1.0_f32, border),
        fill,
        shadow: Shadow::NONE,
        ..Default::default()
    }
}

impl eframe::App for PlaylistApp {
    /// Wird von eframe beim Beenden (und periodisch) aufgerufen:
    /// aktuelle Eingaben und Fensterposition noch einmal in die
    /// Einstellungen schreiben.
    fn save(&mut self, _storage: &mut dyn eframe::Storage) {
        let _ = self.persist_fields();
    }

    /// Zeichnet das gesamte Fenster neu (wird von egui bei jeder
    /// Änderung aufgerufen). Reihenfolge hier: erst Zustand aus
    /// Hintergrund-Thread und Fenstergeometrie übernehmen, dann
    /// Titelleiste, Statuszeile und Hauptbereich zeichnen.
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Aktuelle Fensterposition/-größe für die Einstellungen merken.
        self.track_window_rect(ctx);

        // Falls der Scan fertig ist: Baum und Status übernehmen.
        self.poll_scan();

        // Per Drag-and-drop in das Fenster gezogene Ordner einlesen.
        // egui/eframe meldet abgelegte Dateien über `dropped_files`;
        // bei einer Datei wird deren Ordner als Quelle genommen.
        let dropped: Vec<PathBuf> = ctx.input(|input| {
            input
                .raw
                .dropped_files
                .iter()
                .filter_map(|file| file.path.clone())
                .collect()
        });
        if let Some(path) = dropped
            .iter()
            .find(|path| path.is_dir())
            .cloned()
            .or_else(|| {
                dropped
                    .first()
                    .and_then(|path| path.parent().map(|parent| parent.to_path_buf()))
            })
        {
            self.start_scan_from(path);
        }
        // Wird gerade ein Ordner über das Fenster gezogen, zeigen wir
        // dezent an, dass hier abgelegt werden kann.
        let drop_hover = ctx.input(|input| !input.raw.hovered_files.is_empty());

        // Während des Ladens aktiv weiterzeichnen, damit die
        // Anzeige nicht stehen bleibt, bis der Thread meldet.
        // Auch ein sichtbarer Toast braucht regelmäßige Frames,
        // damit er nach Ablauf der Zeit automatisch verschwindet.
        if self.loading {
            ctx.request_repaint();
        }
        if let Some(toast) = &self.toast {
            if Instant::now() < toast.until {
                ctx.request_repaint_after(Duration::from_millis(200));
            }
        }

        // Einstellungs-Vorschau gewinnt, sonst der gespeicherte Wert.
        let effective_dark = if self.settings_open {
            self.settings_draft_dark
        } else {
            self.dark
        };
        ctx.set_visuals(mailcraft_visuals(effective_dark));
        let dark = effective_dark;
        let strong = if dark {
            Color32::from_gray(225)
        } else {
            Color32::from_gray(35)
        };
        let muted = if dark {
            Color32::from_gray(150)
        } else {
            Color32::from_gray(100)
        };

        let preview = self.preview_text();
        let target_preview = self.target_preview();
        let mut generate_clicked = false;
        let mut fields_changed = false;

        // -------------------------------------------------------- Titelleiste
        egui::TopBottomPanel::top("titlebar")
            .exact_height(34.0)
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    // Bewusst *ohne* Programmname und Icon: Die
                    // Windows-Titelzeile zeigt beides schon. Hier
                    // steht nur der kurze Untertitel, damit sich die
                    // beiden Leisten nicht doppeln.
                    small_label(
                        ui,
                        fl!("app-subtitle"),
                        muted,
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        // Zahnrad: Programmeinstellungen (Bibliothek + Design).
                        if ui
                            .button(fl!("settings-button"))
                            .on_hover_text(fl!("settings-button-tooltip"))
                            .clicked()
                        {
                            self.open_settings();
                        }
                        if ui
                            .button(if self.dark { "☀" } else { "☾" })
                            .on_hover_text(fl!("theme-toggle-tooltip"))
                            .clicked()
                        {
                            self.toggle_theme();
                        }
                        // Kleines Sprach-Dropdown mit allen Sprachen.
                        let current_language = self.settings.language.clone();
                        let mut picked_language: Option<&'static str> = None;
                        egui::ComboBox::from_id_salt("titlebar-language")
                            .selected_text(i18n::language_code(&current_language))
                            .width(52.0)
                            .show_ui(ui, |ui| {
                                for (id, _) in i18n::LANGUAGES {
                                    let label = format!(
                                        "{} · {}",
                                        i18n::language_code(id),
                                        i18n::language_name(id)
                                    );
                                    if ui
                                        .selectable_label(current_language == *id, label)
                                        .clicked()
                                    {
                                        picked_language = Some(*id);
                                    }
                                }
                            });
                        if let Some(id) = picked_language {
                            self.switch_language(id);
                        }
                    });
                });
            });

        // ---------------------------------------------------------- Statusbar
        let status_text = self.status.clone();
        let status_error = self.status_error;
        // In der Statuszeile steht die Quelle, die tatsächlich in der
        // Liste liegt – das kann ein abgelegter Ordner sein oder die
        // konfigurierte Bibliothek.
        let source_text = self
            .scan_root
            .as_ref()
            .map(|path| path.display().to_string())
            .unwrap_or_else(|| fl!("source-none").to_string());
        let total_files = model::count_tracks(&self.entries);
        let total_entries = model::count_nodes(&self.entries);
        egui::TopBottomPanel::bottom("status")
            .exact_height(26.0)
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    let color = if status_error {
                        if dark {
                            Color32::from_rgb(255, 120, 120)
                        } else {
                            Color32::from_rgb(190, 40, 40)
                        }
                    } else {
                        strong
                    };
                    ui.label(egui::RichText::new(status_text).color(color));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        small_label(
                            ui,
                            fl!(
                                "status-summary",
                                folders = total_entries.to_string(),
                                files = total_files.to_string(),
                                source = source_text
                            ),
                            muted,
                        );
                    });
                });
            });

        // -------------------------------------------------------
        // Hauptbereich: zwei Karten mit ziehbarem Splitter dazwischen.
        // `left_ratio` (gespeichert) bestimmt die Breite der linken
        // Karte; beide Karten behalten ihre Mindestbreiten.
        // -------------------------------------------------------
        egui::CentralPanel::default().show(ctx, |ui| {
            let splitter_width = 10.0;
            let total_width = ui.available_width();
            let total_height = ui.available_height();
            let usable_width = (total_width - splitter_width).max(200.0);

            let min_left_width = 280.0;
            let min_right_width = 340.0;
            let min_ratio = min_left_width / usable_width;
            let max_ratio = ((usable_width - min_right_width) / usable_width).max(min_ratio);
            let left_ratio = if max_ratio > min_ratio {
                self.settings.left_ratio.clamp(min_ratio, max_ratio)
            } else {
                0.5
            };
            let left_width = usable_width * left_ratio;
            let right_width = usable_width - left_width;

            ui.horizontal(|ui| {
                // Abstände setzen wir selbst (Splitter hat eigene Breite).
                ui.spacing_mut().item_spacing.x = 0.0;

                // ---- Links: Suche + Checkbox-Liste (wie im Sketch) ----
                // Vertikale Ausrichtung innerhalb der Kartenfläche
                // (die horizontale gehört nur zum Splitter-Layout).
                ui.allocate_ui_with_layout(
                    egui::vec2(left_width, total_height),
                    egui::Layout::top_down_justified(egui::Align::LEFT),
                    |ui| {
                    // Feste Breite: Der Inhalt darf die zugewiesene
                    // Kartenbreite nicht überschreiten, sonst rutscht
                    // der Splitter und damit die rechte Karte nach
                    // rechts (Generieren-Button wird abgeschnitten).
                    ui.set_width(left_width);

                    // Beide Karten auf die volle Höhe des Hauptbereichs
                    // strecken, damit ihre Rahmen unten bündig enden.
                    // Abzuziehen sind nur der obere und untere Rand (je
                    // 10 Punkte) der Karte selbst.
                    let card_height = (ui.available_height() - 20.0).max(160.0);

                    card_frame(dark).show(ui, |ui| {
                        ui.set_min_height(card_height);

                        small_label(ui, fl!("section-music-folders"), muted);

                        ui.add(
                            egui::TextEdit::singleline(&mut self.search)
                                .hint_text(fl!("search-hint"))
                                .desired_width(f32::INFINITY),
                        );

                        // Sichtbare Baum-Knoten für Filter, Buttons und Fußzeile.
                        let query = self.search.trim().to_lowercase();
                        let visible_count = count_visible(&self.entries, &query);

                        // `horizontal_wrapped` statt `horizontal`: Bei
                        // schmaler Karte rutscht „Neu laden“ in die
                        // nächste Zeile, statt sich mit „Umkehren“ zu
                        // überlappen.
                        ui.horizontal_wrapped(|ui| {
                            if ui
                                .button(fl!("btn-all-visible"))
                                .on_hover_text(fl!("btn-all-visible-tooltip"))
                                .clicked()
                            {
                                for entry in &mut self.entries {
                                    apply_visible_action(entry, &query, VisibleAction::All);
                                }
                            }
                            if ui
                                .button(fl!("btn-none-visible"))
                                .on_hover_text(fl!("btn-none-visible-tooltip"))
                                .clicked()
                            {
                                for entry in &mut self.entries {
                                    apply_visible_action(entry, &query, VisibleAction::None);
                                }
                            }
                            if ui.button(fl!("btn-invert")).on_hover_text(fl!("btn-invert-tooltip")).clicked() {
                                for entry in &mut self.entries {
                                    apply_visible_action(entry, &query, VisibleAction::Invert);
                                }
                            }
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                // „Neu laden“ wiederholt die zuletzt
                                // eingelesene Quelle (Drop-Ordner oder
                                // Bibliothek); ohne Quelle gilt die
                                // definierte Bibliothek.
                                if ui
                                    .add_enabled(!self.loading, egui::Button::new(fl!("btn-reload")))
                                    .on_hover_text(fl!("btn-reload-tooltip"))
                                    .clicked()
                                {
                                    match self.scan_root.clone() {
                                        Some(path) => self.start_scan_from(path),
                                        None => self.start_scan(),
                                    }
                                }
                                // Eigener Button für die in den
                                // Einstellungen definierte Bibliothek –
                                // unabhängig vom letzten Drop-Ordner.
                                let library_tooltip = fl!(
                                    "library-tooltip",
                                    path = self.settings.library_path.display().to_string()
                                );
                                if ui
                                    .add_enabled(
                                        !self.loading,
                                        egui::Button::new(fl!("btn-library")),
                                    )
                                    .on_hover_text(library_tooltip)
                                    .clicked()
                                {
                                    self.start_scan();
                                }
                            });
                        });

                        ui.separator();

                        if self.loading {
                            ui.horizontal(|ui| {
                                ui.spinner();
                                ui.label(fl!("loading-label"));
                            });
                            let source = self
                                .scan_root
                                .as_ref()
                                .map(|path| path.display().to_string())
                                .unwrap_or_default();
                            small_label(ui, source, muted);
                        } else if self.scan_root.is_none() {
                            // Startzustand: bewusst noch nichts eingelesen.
                            ui.label(fl!("empty-no-scan"));
                            small_label(
                                ui,
                                fl!("empty-drop-hint"),
                                muted,
                            );
                            small_label(
                                ui,
                                fl!(
                                    "empty-library",
                                    path = self.settings.library_path.display().to_string()
                                ),
                                muted,
                            );
                        } else if self.entries.is_empty() {
                            ui.label(fl!("empty-no-music"));
                            let source = self
                                .scan_root
                                .as_ref()
                                .map(|path| path.display().to_string())
                                .unwrap_or_default();
                            small_label(ui, fl!("empty-no-music-detail", path = source), muted);
                        } else if visible_count == 0 {
                            ui.label(fl!("empty-no-filter-results", query = self.search.trim().to_string()));
                            small_label(ui, fl!("empty-filter-hint"), muted);
                        } else {
                            // Listenhöhe begrenzen: Unten müssen noch
                            // Trennlinie und Fußzeile in der Karte Platz
                            // finden (großzügig reserviert, damit die
                            // Karte nicht über den Hauptbereich hinaus-
                            // wächst und ihr Rahmen unten sauber schließt).
                            let list_height = (ui.available_height() - 48.0).max(80.0);
                            egui::ScrollArea::vertical()
                                .id_salt("folders")
                                .max_height(list_height)
                                .auto_shrink([false, false])
                                .show(ui, |ui| {
                                    for entry in &mut self.entries {
                                        render_folder_entry(ui, entry, &query);
                                    }
                                });
                        }

                        ui.separator();
                        let selected_albums = model::count_selected_own(&self.entries);
                        let selected_files = model::count_selected_tracks(&self.entries);
                        small_label(
                            ui,
                            fl!(
                                "list-footer",
                                shown = visible_count.to_string(),
                                total = model::count_nodes(&self.entries).to_string(),
                                selected = selected_albums.to_string(),
                                files = selected_files.to_string()
                            ),
                            muted,
                        );
                    });
                });

                // ---- Splitter: schmale, ziehbare Trennlinie ----
                // Der Bereich ist 10 Punkte breit, gezeichnet wird
                // eine Linie in der Mitte. Ziehen verändert das
                // Breitenverhältnis; nach dem Loslassen wird es
                // gespeichert (nächster Start übernimmt es wieder).
                let (splitter_rect, splitter_response) = ui.allocate_exact_size(
                    egui::vec2(splitter_width, total_height),
                    egui::Sense::drag(),
                );
                let splitter_response =
                    splitter_response.on_hover_cursor(egui::CursorIcon::ResizeHorizontal);
                let splitter_active =
                    splitter_response.dragged() || splitter_response.hovered();
                let line_color = if splitter_active {
                    accent()
                } else if dark {
                    Color32::from_gray(90)
                } else {
                    Color32::from_gray(190)
                };
                let center_x = splitter_rect.center().x;
                let painter = ui.painter();
                painter.line_segment(
                    [
                        egui::pos2(center_x, splitter_rect.top() + 6.0),
                        egui::pos2(center_x, splitter_rect.bottom() - 6.0),
                    ],
                    Stroke::new(
                        if splitter_active { 2.0_f32 } else { 1.0_f32 },
                        line_color,
                    ),
                );
                // Drei kleine Griffpunkte in der Mitte der Linie.
                for dy in [-10.0, 0.0, 10.0] {
                    painter.circle_filled(
                        egui::pos2(center_x, splitter_rect.center().y + dy),
                        1.6,
                        line_color,
                    );
                }
                if splitter_response.dragged() {
                    let delta_x = splitter_response.drag_delta().x;
                    let max_left =
                        (usable_width - min_right_width).max(min_left_width);
                    let new_left = (left_width + delta_x).clamp(min_left_width, max_left);
                    self.settings.left_ratio = new_left / usable_width;
                }
                if splitter_response.drag_stopped() {
                    let _ = self.persist_fields();
                }
                let _ = splitter_response
                    .on_hover_text(fl!("splitter-tooltip"));

                // ---- Rechts: Zwischenpfad, Zielpfad, Titel, Generieren ----
                // Wie links: vertikale Ausrichtung in der Karte.
                ui.allocate_ui_with_layout(
                    egui::vec2(right_width, total_height),
                    egui::Layout::top_down_justified(egui::Align::LEFT),
                    |ui| {
                    // Auch rechts feste Breite (siehe links): so kann
                    // kein Inhalt die Karte über den Fensterrand hinaus
                    // schieben und der Button bleibt mittig sichtbar.
                    ui.set_width(right_width);

                    // Gleiche Kartenhöhe wie links, damit die unteren
                    // Rahmen beider Karten auf einer Linie liegen.
                    let card_height = (ui.available_height() - 20.0).max(160.0);

                    card_frame(dark).show(ui, |ui| {
                        ui.set_min_height(card_height);

                        small_label(ui, fl!("section-middle-path"), muted);
                        let middle_response = ui.add(
                            egui::TextEdit::singleline(&mut self.middle_path)
                                .hint_text(fl!("middle-hint"))
                                .desired_width(f32::INFINITY),
                        );
                        let middle_response = middle_response.on_hover_text(
                            fl!("middle-tooltip"),
                        );
                        fields_changed |= middle_response.changed();
                        ui.add(
                            egui::Label::new(
                                egui::RichText::new(
                                    fl!("middle-help"),
                                )
                                .size(11.5)
                                .color(muted),
                            )
                            .wrap(),
                        );

                        ui.add_space(12.0);

                        // Zielpfad mit „...“-Button zum Ordner Auswählen.
                        small_label(ui, fl!("section-target-path"), muted);
                        ui.horizontal(|ui| {
                            let width = (ui.available_width() - 44.0).max(120.0);
                            let target_response = ui.add(
                                egui::TextEdit::singleline(&mut self.target_dir)
                                    .hint_text(fl!("target-hint"))
                                    .desired_width(width),
                            );
                            fields_changed |= target_response.changed();
                            if ui
                                .button("...")
                                .on_hover_text(fl!("target-picker-tooltip"))
                                .clicked()
                            {
                                if let Some(folder) = pick_folder(&self.target_dir.clone()) {
                                    self.target_dir = folder.to_string_lossy().to_string();
                                    fields_changed = true;
                                }
                            }
                        });

                        ui.add_space(6.0);

                        small_label(ui, fl!("section-playlist-title"), muted);
                        let title_response = ui.add(
                            egui::TextEdit::singleline(&mut self.playlist_title)
                                .hint_text(fl!("file-placeholder"))
                                .desired_width(f32::INFINITY),
                        );
                        let title_response = title_response.on_hover_text(
                            fl!("title-tooltip"),
                        );
                        fields_changed |= title_response.changed();

                        small_label(ui, fl!("target-preview", path = target_preview), muted);

                        ui.separator();

                        small_label(ui, fl!("section-preview"), muted);

                        // Die Vorschau darf die gesamte restliche
                        // Kartenhöhe nutzen und wächst immer bis zum
                        // Generieren-Button. Reserviert wird nur der
                        // Platz für den Button darunter (ca. 40 Punkte
                        // + Abstand). Die dunkle Fläche bekommt dafür
                        // eine Mindesthöhe in Scrollbereichshöhe –
                        // so ist sie unabhängig von der Zeilenzahl
                        // immer vollständig ausgefüllt.
                        // Reserviert wird etwas mehr als die reine
                        // Button-Mindest Höhe: Text (17 pt) plus Padding
                        // macht den Button geringfügig höher als 40 Punkte.
                        // Mit der Extra-Reserve bleibt die rechte Karte
                        // exakt so hoch wie die linke (Rahmen bündig).
                        let button_reserve = 58.0;
                        let preview_height =
                            (ui.available_height() - button_reserve).max(96.0);

                        let preview_frame = egui::Frame {
                            fill: ui.visuals().extreme_bg_color,
                            rounding: Rounding::same(2.0),
                            inner_margin: egui::Margin::same(8.0),
                            stroke: ui.visuals().window_stroke,
                            shadow: Shadow::NONE,
                            ..Default::default()
                        };
                        // Breite *vor* dem Scrollbereich merken: Innen
                        // wäre sie (zu) groß/unendlich, die Vorschau
                        // würde dann nicht umbrechen, sondern abgeschnitten.
                        let preview_outer_width = ui.available_width();
                        egui::ScrollArea::vertical()
                            .id_salt("preview")
                            .max_height(preview_height)
                            .auto_shrink([false, false])
                            .show(ui, |ui| {
                                preview_frame.show(ui, |ui| {
                                    // Fester Platzblock in Kartenbreite
                                    // (abzüglich Rahmenränder und Platz für
                                    // die Bildlaufleiste): Nur so ist die
                                    // Umbruchbreite sicher bekannt, lange
                                    // Zeilen umbrechen statt abgeschnitten
                                    // zu werden. Die Höhe ist die nutzbare
                                    // Scrollbereichshöhe minus Rahmenränder.
                                    let label_width =
                                        (preview_outer_width - 16.0 - 14.0).max(50.0);
                                    let label_height =
                                        (preview_height - 16.0).max(40.0);
                                    ui.allocate_ui_with_layout(
                                        egui::vec2(label_width, label_height),
                                        egui::Layout::top_down_justified(egui::Align::LEFT),
                                        |ui| {
                                            // Mindesthöhe des Platzblocks:
                                            // Ohne sie schrumpft die Fläche
                                            // auf die Texthöhe zusammen.
                                            ui.set_min_height(label_height);
                                            ui.add(
                                                egui::Label::new(
                                                    egui::RichText::new(preview.clone())
                                                        .font(egui::FontId::monospace(12.0)),
                                                )
                                                .wrap(),
                                            );
                                        },
                                    );
                                });
                            });

                        ui.add_space(10.0);

                        ui.vertical_centered(|ui| {
                            // Bewusst groß: fette Schrift und feste
                            // Mindestgröße, damit der Button als
                            // Hauptauslöser klar heraussticht.
                            let button = egui::Button::new(
                                egui::RichText::new(fl!("btn-generate")).size(17.0).strong(),
                            )
                            .min_size(egui::vec2(185.0, 40.0))
                            .fill(accent())
                            .stroke(Stroke::new(1.0_f32, accent()));
                            if ui.add_enabled(!self.loading, button).clicked() {
                                generate_clicked = true;
                            }
                        });
                    });
                });
            });
        });

        // Dezent anzeigen, dass hier ein Ordner abgelegt werden kann,
        // solange eine Datei/ein Ordner über das Fenster gezogen wird.
        if drop_hover {
            egui::Window::new("drop-hint")
                .collapsible(false)
                .resizable(false)
                .title_bar(false)
                .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
                .frame(card_frame(dark))
                .show(ctx, |ui| {
                    ui.add_space(12.0);
                    ui.vertical_centered(|ui| {
                        ui.label(
                            egui::RichText::new(fl!("drop-overlay-title"))
                                .size(18.0)
                                .strong(),
                        );
                        small_label(
                            ui,
                            fl!("drop-overlay-detail"),
                            muted,
                        );
                    });
                    ui.add_space(12.0);
                });
        }

        // Zielpfad, Zwischenpfad und Playlisttitel bei jeder Änderung
        // sofort speichern – so sind sie beim nächsten Start wieder da,
        // auch ohne „Generieren“.
        if fields_changed {
            let _ = self.persist_fields();
        }

        if generate_clicked {
            self.generate();
        }

        self.render_overwrite_confirm(ctx);
        self.render_settings(ctx);
        self.render_toast(ctx);
    }
}

impl PlaylistApp {
    /// Nachfrage, wenn die Ziel-`.m3u` schon existiert: Erst beim
    /// Bestätigen wird überschrieben, sonst passiert nichts.
    fn render_overwrite_confirm(&mut self, ctx: &egui::Context) {
        let Some(pending) = self.pending_generate.as_ref() else {
            return;
        };
        let path_text = pending.out_path.display().to_string();
        let mut overwrite = false;
        let mut cancel = false;

        egui::Window::new(fl!("overwrite-window-title"))
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
            .show(ctx, |ui| {
                ui.set_width(460.0);
                ui.label(egui::RichText::new(fl!("overwrite-headline")).strong());
                ui.add_space(6.0);
                ui.label(fl!("overwrite-question"));
                ui.add_space(6.0);
                ui.label(egui::RichText::new(path_text).monospace().size(11.5));
                ui.add_space(12.0);
                ui.horizontal(|ui| {
                    if ui.button(fl!("btn-cancel")).clicked() {
                        cancel = true;
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let overwrite_btn =
                            egui::Button::new(egui::RichText::new(fl!("btn-overwrite")).strong())
                                .fill(accent())
                                .stroke(Stroke::new(1.0_f32, accent()));
                        if ui.add(overwrite_btn).clicked() {
                            overwrite = true;
                        }
                    });
                });
            });

        // Escape wie Abbrechen.
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            cancel = true;
        }

        if cancel {
            self.pending_generate = None;
            self.set_ok(
                fl!("status-cancelled").to_string(),
            );
        } else if overwrite {
            if let Some(pending) = self.pending_generate.take() {
                self.write_playlist(pending.out_path, pending.lines, pending.selected_albums);
            }
        }
    }

    /// Deutlicher Hinweis unten rechts, der nach ein paar Sekunden
    /// von selbst verschwindet (kein Klick nötig).
    fn render_toast(&mut self, ctx: &egui::Context) {
        let Some(toast) = self.toast.as_ref() else {
            return;
        };
        if Instant::now() >= toast.until {
            self.toast = None;
            return;
        }

        let (bg, border, title_color) = if toast.error {
            (
                Color32::from_rgb(90, 35, 35),
                Color32::from_rgb(180, 80, 80),
                Color32::from_rgb(255, 170, 170),
            )
        } else {
            (
                Color32::from_rgb(35, 78, 48),
                Color32::from_rgb(90, 170, 110),
                Color32::from_rgb(180, 255, 190),
            )
        };
        let text_color = Color32::from_gray(235);
        let detail = toast.detail.clone();
        let title = toast.title.clone();

        egui::Area::new(egui::Id::new("generate-toast"))
            .anchor(egui::Align2::RIGHT_BOTTOM, egui::vec2(-18.0, -18.0))
            .order(egui::Order::Foreground)
            .interactable(false)
            .show(ctx, |ui| {
                egui::Frame {
                    fill: bg,
                    stroke: Stroke::new(1.0_f32, border),
                    rounding: Rounding::same(8.0),
                    inner_margin: egui::Margin::symmetric(16.0, 12.0),
                    shadow: Shadow {
                        offset: egui::vec2(0.0, 2.0),
                        blur: 10.0,
                        spread: 2.0,
                        color: Color32::from_black_alpha(80),
                    },
                    ..Default::default()
                }
                .show(ui, |ui| {
                    ui.set_max_width(420.0);
                    ui.label(
                        egui::RichText::new(title)
                            .size(15.0)
                            .strong()
                            .color(title_color),
                    );
                    ui.add_space(4.0);
                    ui.label(egui::RichText::new(detail).size(12.0).color(text_color));
                });
            });
    }

    /// Das Zahnrad-Fenster: Musikbibliothek und Design.
    /// Der Design-Radio stellt die Vorschau sofort um; „Abbrechen"
    /// verwirft sie (nächster Frame nimmt wieder den gespeicherten Wert).
    fn render_settings(&mut self, ctx: &egui::Context) {
        if !self.settings_open {
            return;
        }
        let muted = if self.settings_draft_dark {
            Color32::from_gray(160)
        } else {
            Color32::from_gray(100)
        };

        // Klicks werden erst nach dem Zeichnen ausgewertet, damit
        // das Fenster in Ruhe zu Ende gezeichnet werden kann.
        let mut save_clicked = false;
        let mut cancel_clicked = false;

        // Escape schließt das Fenster wie „Abbrechen" – Entwürfe
        // werden dabei verworfen, nichts wird gespeichert.
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            cancel_clicked = true;
        }

        egui::Window::new(fl!("settings-window-title"))
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
            .show(ctx, |ui| {
                ui.set_width(520.0);

                small_label(ui, fl!("section-library"), muted);
                ui.horizontal(|ui| {
                    let width = (ui.available_width() - 44.0).max(160.0);
                    ui.add(
                        egui::TextEdit::singleline(&mut self.settings_draft_path)
                            .desired_width(width),
                    );
                    if ui
                        .button("...")
                        .on_hover_text(fl!("library-picker-tooltip"))
                        .clicked()
                    {
                        if let Some(folder) = pick_folder(&self.settings_draft_path.clone()) {
                            self.settings_draft_path = folder.to_string_lossy().to_string();
                        }
                    }
                });
                ui.add(
                    egui::Label::new(
                        egui::RichText::new(fl!(
                            "library-help",
                            path = model::DEFAULT_LIBRARY_PATH.to_string()
                        ))
                        .size(11.5)
                        .color(muted),
                    )
                    .wrap(),
                );

                ui.add_space(10.0);
                ui.separator();

                small_label(ui, fl!("section-design"), muted);
                ui.horizontal(|ui| {
                    ui.radio_value(&mut self.settings_draft_dark, false, fl!("theme-light"));
                    ui.radio_value(&mut self.settings_draft_dark, true, fl!("theme-dark"));
                });

                ui.add_space(10.0);
                ui.separator();

                small_label(ui, fl!("section-language"), muted);
                ui.horizontal(|ui| {
                    let selected = i18n::language_name(&self.settings_draft_language);
                    egui::ComboBox::from_id_salt("language")
                        .selected_text(selected)
                        .show_ui(ui, |ui| {
                            for (id, _) in i18n::LANGUAGES {
                                ui.selectable_value(
                                    &mut self.settings_draft_language,
                                    id.to_string(),
                                    i18n::language_name(id),
                                );
                            }
                        });
                });

                ui.add_space(12.0);
                ui.horizontal(|ui| {
                    if ui.button(fl!("btn-cancel")).clicked() {
                        cancel_clicked = true;
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui
                            .button(egui::RichText::new(fl!("btn-save")).strong())
                            .clicked()
                        {
                            save_clicked = true;
                        }
                    });
                });
            });

        // Abbrechen: Entwürfe verwerfen, gespeicherte Werte bleiben.
        if cancel_clicked {
            self.settings_open = false;
            return;
        }

        // Speichern: Entwürfe in die Einstellungen übernehmen.
        if save_clicked {
            let previous_library = self.settings.library_path.clone();
            self.settings.library_path =
                PathBuf::from(self.settings_draft_path.trim().trim_matches('"').trim());
            self.dark = self.settings_draft_dark;
            self.settings.dark = self.dark;
            let previous_language = self.settings.language.clone();
            self.settings.language = self.settings_draft_language.clone();
            if self.settings.language != previous_language {
                if let Err(error) = i18n::set_language(&self.settings.language) {
                    self.set_error(error);
                    return;
                }
                self.status = fl!("status-initial");
                self.status_error = false;
            }
            self.settings_open = false;
            // persist_fields übernimmt Zielpfad, Zwischenpfad,
            // Playlisttitel und Fensterposition mit.
            match self.persist_fields() {
                Ok(()) => self.set_ok(fl!("status-settings-saved").to_string()),
                Err(error) => self.set_error(error),
            }
            // Nur bei geänderter Bibliothek erneut einlesen.
            if self.settings.library_path != previous_library {
                self.start_scan();
            }
        }
    }
}

/// Programmstart: Einstellungen laden, Fenster mit Icon und
/// zuletzt gespeicherter Geometrie öffnen, App anzeigen.
fn main() -> eframe::Result<()> {
    // Gespeicherte Werte (Bibliothek, Design, Felder, Fenster).
    let mut settings = model::load_settings();

    // Sprache festlegen: gespeicherte Wahl oder – beim ersten Start –
    // die Systemsprache (Deutsch/Englisch). Fallback ist Deutsch.
    let language = if settings.language.trim().is_empty() {
        i18n::detect_system_language()
    } else {
        settings.language.clone()
    };
    if let Err(error) = i18n::set_language(&language) {
        eprintln!("Sprache {language} konnte nicht geladen werden: {error}");
    }
    settings.language = language;
    let _ = model::save_settings(&settings);

    // Fenster-Icon aus der eingebetteten PNG erzeugen (falls das
    // Bild fehlt, einfach ohne Icon weiterlaufen).
    let window_icon = image::load_from_memory(APP_ICON_PNG).ok().map(|loaded| {
        let rgba = loaded.to_rgba8();
        let (width, height) = rgba.dimensions();
        egui::IconData {
            rgba: rgba.into_raw(),
            width,
            height,
        }
    });

    let mut viewport = egui::ViewportBuilder::default()
        .with_title("PlaylistGenerator")
        .with_inner_size([1020.0, 700.0])
        .with_min_inner_size([760.0, 540.0])
        // Windows: Drag-and-drop aktivieren, sonst bleiben abgelegte
        // Ordner in `RawInput::dropped_files` unsichtbar.
        .with_drag_and_drop(true);
    // Zuletzt gespeicherte Fensterposition/-größe wiederherstellen.
    if let (Some(width), Some(height)) = (settings.window_width, settings.window_height) {
        if width >= 300 && height >= 200 {
            viewport = viewport.with_inner_size([width as f32, height as f32]);
        }
    }
    if let (Some(x), Some(y)) = (settings.window_x, settings.window_y) {
        viewport = viewport.with_position([x as f32, y as f32]);
    }
    if let Some(icon) = window_icon {
        viewport = viewport.with_icon(icon);
    }

    let options = eframe::NativeOptions {
        viewport,
        // Position/-Größe kommen aus unseren eigenen Einstellungen
        // (settings.json), daher eframes Speicher dafür abschalten.
        persist_window: false,
        centered: false,
        ..Default::default()
    };

    // Das Design muss vor dem ersten Frame stehen, damit es nicht
    // kurz aufblitzt; `update` setzt es danach in jedem Frame neu.
    let initial_dark = settings.dark;
    eframe::run_native(
        "PlaylistGenerator",
        options,
        Box::new(move |cc| {
            cc.egui_ctx.set_visuals(mailcraft_visuals(initial_dark));
            Ok(Box::new(PlaylistApp::new(settings)))
        }),
    )
}
