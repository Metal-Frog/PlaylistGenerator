//! Datenschicht: Einstellungen, Bibliothek einlesen, Playlist erzeugen.
//!
//! Die Bibliothek wird als Baum gelesen: Jeder Ordner in der Bibliothek,
//! der selbst Musik enthält oder unter dem Musik liegt, wird ein
//! Knoten der Auswahlliste – übergeordnete Ordner stehen über ihren
//! Unterordnern (z. B. `Balance Of Power` über
//! `2024 - Balance Of Power - Fresh From The Abyss`, Jahreszahl bleibt
//! stehen). In die `.m3u` kommen relative Pfade mit kompletter
//! Hierarchie: `[zwischenpfad\]Balance Of Power\2024 - ...\Datei.mp3`.

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

use crate::fl;

/// Standard-Bibliothek, wenn noch nichts in den Einstellungen steht.
pub const DEFAULT_LIBRARY_PATH: &str = r"\\kelpinas2\music";

/// Datei-Endungen, die als Musikdatei gelten (ohne Punkt, klein).
pub const AUDIO_EXTENSIONS: &[&str] = &[
    "mp3", "flac", "wma", "m4a", "aac", "ogg", "oga", "opus", "wav", "aiff", "aif", "ape", "mpc",
    "wv", "mka",
];

// ---------------------------------------------------------------------------
// Einstellungen
// ---------------------------------------------------------------------------

/// Alle dauerhaft gespeicherten Werte der App.
#[derive(Debug, Clone, PartialEq)]
pub struct Settings {
    pub library_path: PathBuf,
    /// `true` = dunkles Design, `false` = helles Design.
    pub dark: bool,
    /// Zuletzt eingegebener Zielpfad.
    pub target_dir: String,
    /// Zuletzt eingegebener Zwischenpfad.
    pub middle_path: String,
    /// Zuletzt eingegebener Playlisttitel.
    pub playlist_title: String,
    /// Zuletzt bekannte Fensterposition/-größe (Monitor-Koordinaten).
    pub window_x: Option<i32>,
    pub window_y: Option<i32>,
    pub window_width: Option<u32>,
    pub window_height: Option<u32>,
    /// Breitenverhältnis der linken Karte (0.5 = Karten halbieren).
    /// Wird mit dem Splitter zwischen den Karten eingestellt.
    pub left_ratio: f32,
    /// Aktive Sprache als Kennung (`de-DE`, `en-US`). Leer = beim Start
    /// aus der Systemsprache ermitteln.
    pub language: String,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            library_path: PathBuf::from(DEFAULT_LIBRARY_PATH),
            dark: true,
            target_dir: String::new(),
            middle_path: String::new(),
            playlist_title: String::new(),
            window_x: None,
            window_y: None,
            window_width: None,
            window_height: None,
            left_ratio: 0.5,
            language: String::new(),
        }
    }
}

/// Speicherort: `%LOCALAPPDATA%\PlaylistGenerator\settings.json`.
pub fn settings_path() -> PathBuf {
    match std::env::var_os("LOCALAPPDATA") {
        Some(base) if !base.is_empty() => PathBuf::from(base)
            .join("PlaylistGenerator")
            .join("settings.json"),
        _ => PathBuf::from("settings.json"),
    }
}

/// Einstellungen lesen; fehlende/ungültige Werte fallen einzeln auf die
/// Standardwerte zurück.
pub fn load_settings_at(path: &Path) -> Settings {
    // Mit Standardwerten starten, dann wird die Datei Feld für Feld
    // darübergelegt – so bleibt die App auch bei fehlender oder
    // unvollständiger Datei startfähig.
    let mut settings = Settings::default();

    let Ok(text) = fs::read_to_string(path) else {
        return settings;
    };
    let Ok(value) = serde_json::from_str::<serde_json::Value>(&text) else {
        return settings;
    };
    if let Some(s) = value.get("library_path").and_then(|v| v.as_str()) {
        if !s.trim().is_empty() {
            settings.library_path = PathBuf::from(s);
        }
    }
    if let Some(s) = value.get("theme").and_then(|v| v.as_str()) {
        settings.dark = s != "light";
    }
    if let Some(s) = value.get("target_dir").and_then(|v| v.as_str()) {
        settings.target_dir = s.to_string();
    }
    if let Some(s) = value.get("middle_path").and_then(|v| v.as_str()) {
        settings.middle_path = s.to_string();
    }
    if let Some(s) = value.get("playlist_title").and_then(|v| v.as_str()) {
        settings.playlist_title = s.to_string();
    }
    if let Some(s) = value.get("language").and_then(|v| v.as_str()) {
        if !s.trim().is_empty() {
            settings.language = s.to_string();
        }
    }
    // Fenstergeometrie (optional; fehlt sie, bleibt es bei `None`
    // und das Fenster öffnet an der Standardposition).
    settings.window_x = value
        .get("window_x")
        .and_then(|v| v.as_i64())
        .map(|n| n as i32);
    settings.window_y = value
        .get("window_y")
        .and_then(|v| v.as_i64())
        .map(|n| n as i32);
    settings.window_width = value
        .get("window_width")
        .and_then(|v| v.as_u64())
        .map(|n| n as u32);
    settings.window_height = value
        .get("window_height")
        .and_then(|v| v.as_u64())
        .map(|n| n as u32);

    // Splitter-Verhältnis zwischen den Karten (falls vorhanden und
    // plausibel; die Oberfläche begrenzt zusätzlich auf Mindestbreiten).
    if let Some(ratio) = value.get("left_ratio").and_then(|v| v.as_f64()) {
        if ratio.is_finite() {
            settings.left_ratio = (ratio as f32).clamp(0.2, 0.8);
        }
    }
    settings
}

pub fn load_settings() -> Settings {
    load_settings_at(&settings_path())
}

/// Einstellungen als JSON schreiben (Ordner wird bei Bedarf angelegt).
///
/// Geschrieben werden alle Werte – auch die Fenstergeometrie – damit
/// beim nächsten Start alles wieder so ist wie beim Schließen.
pub fn save_settings_at(path: &Path, settings: &Settings) -> Result<(), String> {
    // Zielordner (z. B. `%LOCALAPPDATA%\PlaylistGenerator`) anlegen.
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| fl!("err-settings-dir", error = e.to_string()))?;
    }
    let value = serde_json::json!({
        "library_path": settings.library_path.to_string_lossy(),
        "theme": if settings.dark { "dark" } else { "light" },
        "target_dir": settings.target_dir,
        "middle_path": settings.middle_path,
        "playlist_title": settings.playlist_title,
        "language": settings.language,
        "window_x": settings.window_x,
        "window_y": settings.window_y,
        "window_width": settings.window_width,
        "window_height": settings.window_height,
        "left_ratio": settings.left_ratio as f64,
    });
    let text = serde_json::to_string_pretty(&value)
        .map_err(|e| fl!("err-settings-read", error = e.to_string()))?;
    fs::write(path, text)
        .map_err(|e| fl!("err-settings-save", error = e.to_string()))
}

pub fn save_settings(settings: &Settings) -> Result<(), String> {
    save_settings_at(&settings_path(), settings)
}

// ---------------------------------------------------------------------------
// Einträge der Auswahlliste (Baum)
// ---------------------------------------------------------------------------

/// Eine einzelne Audiodatei eines Ordner-Knotens.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrackFile {
    pub file_name: String,
    /// Ordner relativ zum Albumordner, z. B. `CD1` bei Mehrfach-CDs.
    pub sub_path: String,
}

/// Haken-Zustand eines Knotens gegenüber seiner ganzen Teilbaum-Fläche.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CheckState {
    Checked,
    Unchecked,
    Partial,
}

/// Ein Ordner-Knoten der Baumliste.
///
/// `tracks` sind die Musikdateien, die *direkt* in diesem Ordner liegen
/// (plus `CD1`/`CD2`-Unterordner). Reine Sammelordner (z. B. ein
/// Künstler) haben keine eigenen `tracks`, steuern aber über ihre
/// `children` die Auswahl.
#[derive(Debug, Clone)]
pub struct FolderEntry {
    /// Echter Ordnername, z. B. `2024 - Balance Of Power - ...` oder
    /// `Balance Of Power` – wird unverändert angezeigt.
    pub folder_name: String,
    /// Voller Pfad des Ordners in der Bibliothek.
    pub folder_path: PathBuf,
    /// Pfad ab der obersten Bibliotheks-Ebene, z. B.
    /// `Balance Of Power\2024 - Balance Of Power - Fresh From The Abyss`.
    /// Wird in den relativen Playlist-Pfaden verwendet.
    pub rel_path: String,
    /// Einrücktiefe in der Liste: 0 = oberste Ebene.
    pub depth: usize,
    /// Eigene Audiodateien dieses Ordners, nach Dateiname sortiert.
    pub tracks: Vec<TrackFile>,
    /// Untergeordnete Ordner (eingerückt darunter angezeigt).
    pub children: Vec<FolderEntry>,
    /// Haken für die eigenen Dateien dieses Ordners.
    pub selected: bool,
}

impl FolderEntry {
    /// Eigene Dateien plus alle Dateien darunter.
    pub fn total_track_count(&self) -> usize {
        self.tracks.len()
            + self
                .children
                .iter()
                .map(|c| c.total_track_count())
                .sum::<usize>()
    }

    /// Dateien, deren Haken (an diesem bzw. einem darunterliegenden
    /// Ordner) gesetzt ist.
    pub fn selected_track_count(&self) -> usize {
        let own = if self.selected { self.tracks.len() } else { 0 };
        own + self
            .children
            .iter()
            .map(|c| c.selected_track_count())
            .sum::<usize>()
    }

    /// (ausgewählte, gesamte) Einheiten im Teilbaum. Eine Einheit ist
    /// ein Ordner mit eigenen Dateien; reine Sammelordner zählen nicht
    /// selbst, aber ihre Kinder.
    fn counts(&self) -> (usize, usize) {
        let mut selected = 0;
        let mut total = 0;
        if !self.tracks.is_empty() {
            total += 1;
            if self.selected {
                selected += 1;
            }
        }
        for child in &self.children {
            let (s, t) = child.counts();
            selected += s;
            total += t;
        }
        (selected, total)
    }

    /// Haken-Zustand: alles an = Checked, nichts an = Unchecked,
    /// dazwischen = Partial (wird als „–“ angezeigt).
    pub fn check_state(&self) -> CheckState {
        let (selected, total) = self.counts();
        if total == 0 || selected == 0 {
            CheckState::Unchecked
        } else if selected >= total {
            CheckState::Checked
        } else {
            CheckState::Partial
        }
    }

    /// Diesen Ordner und alle darunterliegenden anhaken/abwählen.
    pub fn set_subtree_selected(&mut self, value: bool) {
        self.selected = value;
        for child in &mut self.children {
            child.set_subtree_selected(value);
        }
    }

    /// Relative Pfade aller angehakten Dateien dieses Teilbaums sammeln.
    /// `middle` muss bereits normalisiert sein.
    pub fn collect_lines(&self, middle: &str, out: &mut Vec<String>) {
        if self.selected {
            for track in &self.tracks {
                let mut parts: Vec<&str> = Vec::new();
                if !middle.is_empty() {
                    parts.push(middle);
                }
                parts.push(&self.rel_path);
                if !track.sub_path.is_empty() {
                    parts.push(&track.sub_path);
                }
                parts.push(&track.file_name);
                out.push(parts.join("\\"));
            }
        }
        for child in &self.children {
            child.collect_lines(middle, out);
        }
    }
}

/// Alle Knoten einer Liste zählen (inkl. Unterordner).
pub fn count_nodes(entries: &[FolderEntry]) -> usize {
    entries.iter().map(|e| 1 + count_nodes(&e.children)).sum()
}

/// Alle Audiodateien einer Liste zählen.
pub fn count_tracks(entries: &[FolderEntry]) -> usize {
    entries.iter().map(|e| e.total_track_count()).sum()
}

/// Angehakte Audiodateien einer Liste zählen.
pub fn count_selected_tracks(entries: &[FolderEntry]) -> usize {
    entries.iter().map(|e| e.selected_track_count()).sum()
}

/// Ordner mit eigenen Dateien und gesetztem Haken zählen.
pub fn count_selected_own(entries: &[FolderEntry]) -> usize {
    entries
        .iter()
        .map(|e| usize::from(e.selected && !e.tracks.is_empty()) + count_selected_own(&e.children))
        .sum()
}

/// Ist das ein CD-/Disc-Unterordner wie `CD1`, `CD 2` oder `Disc 3`?
/// Solche Ordner gehören zum Album darüber und werden keine eigenen
/// Einträge (sonst stünden da nur lauter „CD1"/„CD2" in der Liste).
pub fn is_disc_folder(name: &str) -> bool {
    let lower = name.trim().to_lowercase();
    for prefix in ["cd", "disc", "disk"] {
        if let Some(rest) = lower.strip_prefix(prefix) {
            let rest = rest.trim_start_matches([' ', '-', '_', '.']);
            if rest.chars().next().is_some_and(|c| c.is_ascii_digit()) {
                return true;
            }
        }
    }
    false
}

/// Gehört eine Datei zu den Musikdateien? (Endung entscheidet.)
pub fn is_audio_file(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| AUDIO_EXTENSIONS.contains(&e.to_lowercase().as_str()))
}

/// Filter der Liste: Ordnername oder relativer Pfad muss den Suchtext
/// enthalten (Groß-/Kleinschreibung egal). So findet z. B. auch die
/// Suche nach einem Künstlernamen seine Alben über deren Pfad.
pub fn matches_filter(entry: &FolderEntry, query: &str) -> bool {
    let q = query.trim().to_lowercase();
    if q.is_empty() {
        return true;
    }
    entry.folder_name.to_lowercase().contains(&q) || entry.rel_path.to_lowercase().contains(&q)
}

/// Nach einem Neu-Einlesen die Haken der alten Einträge wiederherstellen
/// (gleicher Ordnerpfad = gleicher Haken, im ganzen Baum).
pub fn restore_selection(entries: &mut [FolderEntry], previous: &HashMap<PathBuf, bool>) {
    for entry in entries.iter_mut() {
        if let Some(selected) = previous.get(&entry.folder_path) {
            entry.selected = *selected;
        }
        restore_selection(&mut entry.children, previous);
    }
}

/// Alle Haken (Ordnerpfad -> gesetzt) eines Baums als Map sammeln.
pub fn collect_selection(entries: &[FolderEntry], out: &mut HashMap<PathBuf, bool>) {
    for entry in entries {
        out.insert(entry.folder_path.clone(), entry.selected);
        collect_selection(&entry.children, out);
    }
}

// ---------------------------------------------------------------------------
// Bibliothek einlesen
// ---------------------------------------------------------------------------

/// Knoten des gelesenen Ordnerbaums (nur Name und direkte Musikdateien).
///
/// Das ist die rohe Lesestruktur vom Dateisystem; daraus wird
/// anschließend der Baum für die Auswahlliste (`FolderEntry`) gebaut.
#[derive(Debug)]
struct DirNode {
    /// Ordnername (nur der letzte Pfadteil).
    name: String,
    /// Voller Pfad des Ordners.
    path: PathBuf,
    /// Audiodateinamen, die direkt in diesem Ordner liegen.
    direct_files: Vec<String>,
    /// Alle (nicht übersprungenen) Unterordner.
    children: Vec<DirNode>,
    /// `true`, wenn irgendwo unter diesem Ordner Musik liegt.
    has_audio_subtree: bool,
}

/// Liest einen Ordner rekursiv als `DirNode`-Baum.
///
/// Pro Ordner werden nur die direkten Audiodateien und die
/// Unterordner festgehalten; versteckte Ordner (Beginn mit `.`)
/// sowie die Windows-Systemordner werden übersprungen.
fn build_dir_node(dir: &Path) -> DirNode {
    // Anzeigename = letzter Pfadteil (Fallback: ganzer Pfad).
    let name = dir
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| dir.to_string_lossy().to_string());

    let mut direct_files: Vec<String> = Vec::new();
    let mut subdirs: Vec<PathBuf> = Vec::new();

    if let Ok(read) = fs::read_dir(dir) {
        for entry in read.flatten() {
            let path = entry.path();
            let Ok(file_type) = entry.file_type() else {
                continue;
            };
            if file_type.is_dir() {
                let dir_name = entry.file_name().to_string_lossy().to_string();

                // Versteckte und Windows-Systemordner nicht mitlesen.
                if dir_name.starts_with('.')
                    || dir_name.eq_ignore_ascii_case("$RECYCLE.BIN")
                    || dir_name.eq_ignore_ascii_case("System Volume Information")
                {
                    continue;
                }
                subdirs.push(path);
            } else if file_type.is_file() && is_audio_file(&path) {
                direct_files.push(entry.file_name().to_string_lossy().to_string());
            }
        }
    }

    // Dateien und Ordner für eine ruhige, vorhersehbare Anzeige
    // alphabetisch sortieren (ohne Groß-/Kleinschreibung).
    direct_files.sort_by(|a, b| {
        a.to_lowercase()
            .cmp(&b.to_lowercase())
            .then_with(|| a.cmp(b))
    });
    subdirs.sort_by(|a, b| {
        let an = a
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .to_lowercase();
        let bn = b
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .to_lowercase();
        an.cmp(&bn)
    });

    // Rekursiv in die Unterordner absteigen.
    let children: Vec<DirNode> = subdirs.iter().map(|p| build_dir_node(p)).collect();

    // Liegt hier oder darunter überhaupt Musik? (Steuert später,
    // welche Ordner in der Liste erscheinen.)
    let has_audio_subtree =
        !direct_files.is_empty() || children.iter().any(|c| c.has_audio_subtree);

    DirNode {
        name,
        path: dir.to_path_buf(),
        direct_files,
        children,
        has_audio_subtree,
    }
}

/// Alle Audiodateien unter `node` einsammeln. `prefix` ist der Pfad relativ
/// zum Albumordner (z. B. `CD1`), der in der Playlist mit ausgegeben wird.
fn collect_tracks(node: &DirNode, prefix: &str, out: &mut Vec<TrackFile>) {
    // Eigene Dateien bekommen den bisherigen Unterpfad (z. B. `CD1`).
    for file_name in &node.direct_files {
        out.push(TrackFile {
            file_name: file_name.clone(),
            sub_path: prefix.to_string(),
        });
    }
    // Dann rekursiv in die Unterordner – ihr Name verlängert den
    // Unterpfad (`CD1`, darin ggf. weitere Ebenen).
    for child in &node.children {
        if !child.has_audio_subtree {
            continue;
        }
        let child_prefix = if prefix.is_empty() {
            child.name.clone()
        } else {
            format!("{prefix}\\{}", child.name)
        };
        collect_tracks(child, &child_prefix, out);
    }
}

/// Aus einem gelesenen Ordner-Knoten einen Baum-Knoten der Liste machen.
///
/// - Jeder Ordner, unter dem es irgendwo Musik gibt, wird angezeigt:
///   oberste Ebene (Tiefe 0), seine Unterordner eingerückt darunter.
/// - Eigene Audiodateien des Ordners (inkl. `CD1`-Unterordner) sind die
///   `tracks` dieses Knotens; `CD1/CD2` selbst erscheinen nicht.
/// - Sonstige Unterordner mit Musik werden Kinder dieses Knotens –
///   auch wenn der Ordner selbst schon Musik enthält (Mischfall:
///   lose Dateien plus Serien-Unterordner).
/// - Unterordner ohne jede Musik (z. B. `Covers`) erzeugen nichts.
fn build_entry(node: &DirNode, parent_rel: &str, depth: usize) -> Option<FolderEntry> {
    // Relativer Pfad ab der obersten Ebene (wird später in der
    // `.m3u` ausgegeben, inkl. Jahreszahl im Ordnernamen).
    let rel_path = if parent_rel.is_empty() {
        node.name.clone()
    } else {
        format!("{parent_rel}\\{}", node.name)
    };

    // CD-/Disc-Unterordner (`CD1`, `Disc 2`, …) gehören zum Album
    // darüber und werden keine eigenen Listeneinträge.
    let disc_children: Vec<&DirNode> = node
        .children
        .iter()
        .filter(|c| c.has_audio_subtree && is_disc_folder(&c.name))
        .collect();

    let mut tracks: Vec<TrackFile> = Vec::new();
    if !node.direct_files.is_empty() || !disc_children.is_empty() {
        tracks.extend(node.direct_files.iter().map(|f| TrackFile {
            file_name: f.clone(),
            sub_path: String::new(),
        }));
        for disc in &disc_children {
            collect_tracks(disc, &disc.name, &mut tracks);
        }
        tracks.sort_by(|a, b| {
            a.sub_path
                .to_lowercase()
                .cmp(&b.sub_path.to_lowercase())
                .then_with(|| a.file_name.to_lowercase().cmp(&b.file_name.to_lowercase()))
        });
    }

    // Alle übrigen Unterordner mit Musik werden eingerückte Kinder.
    let mut children: Vec<FolderEntry> = Vec::new();
    for child in node
        .children
        .iter()
        .filter(|c| c.has_audio_subtree && !is_disc_folder(&c.name))
    {
        if let Some(entry) = build_entry(child, &rel_path, depth + 1) {
            children.push(entry);
        }
    }

    // Weder eigene Dateien noch Kinder: Nichts anzeigen.
    if tracks.is_empty() && children.is_empty() {
        return None;
    }

    Some(FolderEntry {
        folder_name: node.name.clone(),
        folder_path: node.path.clone(),
        rel_path,
        depth,
        tracks,
        children,
        selected: false,
    })
}

/// Die Bibliothek einlesen und den Baum der Auswahlliste liefern.
/// Die Reihenfolge folgt den Ordnern: oberste Ebene alphabetisch,
/// darunter die Unterordner alphabetisch (Jahreszahl-Ordner also
/// chronologisch).
pub fn scan_library(root: &Path) -> Result<Vec<FolderEntry>, String> {
    // Erst prüfen, ob die Bibliothek überhaupt erreichbar ist –
    // klare Fehlermeldungen für die Statuszeile statt leerer Liste.
    if !root.exists() {
        return Err(fl!(
            "err-library-not-found",
            path = root.display().to_string()
        ));
    }
    if !root.is_dir() {
        return Err(fl!(
            "err-library-not-dir",
            path = root.display().to_string()
        ));
    }
    fs::read_dir(root).map_err(|e| {
        fl!(
            "err-library-unreadable",
            path = root.display().to_string(),
            error = e.to_string()
        )
    })?;

    // Ordnerbaum lesen und die oberste Ebene als Listeneinträge
    // übernehmen (ihre Unterordner entstehen rekursiv darunter).
    let root_node = build_dir_node(root);
    let mut entries = Vec::new();
    for child in root_node.children.iter().filter(|c| c.has_audio_subtree) {
        if let Some(entry) = build_entry(child, "", 0) {
            entries.push(entry);
        }
    }
    Ok(entries)
}

// ---------------------------------------------------------------------------
// Playlist bauen und schreiben
// ---------------------------------------------------------------------------

/// Zwischenpfad aus dem Textfeld aufräumen: Schrägstriche werden zu
/// Backslashes, Leerzeichen an den Rändern und leere Teile fliegen raus.
pub fn normalize_middle_path(input: &str) -> String {
    input
        .replace('/', "\\")
        .split('\\')
        .map(|part| part.trim())
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("\\")
}

/// Aus der Titel-Eingabe einen Dateinamen machen.
/// - unerlaubte Zeichen (`\ / : * ? " < > |`) werden zu `-`
/// - fehlt die Endung, wird `.m3u` angehängt (`.m3u`/`.m3u8` bleibt)
pub fn playlist_filename(title_input: &str) -> Result<String, String> {
    let trimmed = title_input.trim().trim_matches('"').trim();
    if trimmed.is_empty() {
        return Err(fl!("err-title-empty").to_string());
    }
    let sanitized: String = trimmed
        .chars()
        .map(|c| {
            if matches!(c, '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*') || c.is_control() {
                '-'
            } else {
                c
            }
        })
        .collect();
    let sanitized = sanitized.trim().trim_end_matches([' ', '.']).trim_end();
    if sanitized.is_empty() {
        return Err(fl!("err-title-invalid").to_string());
    }
    let lower = sanitized.to_lowercase();
    if lower.ends_with(".m3u") || lower.ends_with(".m3u8") {
        Ok(sanitized.to_string())
    } else {
        Ok(format!("{sanitized}.m3u"))
    }
}

/// Vollständigen Zielpfad (`Zielordner` + `Playlisttitel.m3u`) berechnen,
/// ohne etwas zu schreiben. Dient der Oberfläche für die Vorschau und
/// für die Nachfrage, ob eine bestehende Datei überschrieben werden soll.
pub fn playlist_path(target_dir: &str, title_input: &str) -> Result<PathBuf, String> {
    let target_trimmed = target_dir.trim().trim_matches('"').trim();
    if target_trimmed.is_empty() {
        return Err(fl!("err-target-empty").to_string());
    }
    let target = PathBuf::from(target_trimmed);
    Ok(target.join(playlist_filename(title_input)?))
}

/// Die relativen Pfade aller angehakten Dateien bauen, z. B.
/// `zwischenpfad\Balance Of Power\2024 - Balance Of Power - Fresh From The Abyss\01 - ....mp3`
/// (ohne Zwischenpfad entsprechend ohne den ersten Teil).
pub fn build_lines(entries: &[FolderEntry], middle_path: &str) -> Vec<String> {
    let middle = normalize_middle_path(middle_path);
    let mut lines = Vec::new();
    for entry in entries {
        entry.collect_lines(&middle, &mut lines);
    }
    lines
}

/// Die `.m3u`-Datei in den Zielpfad schreiben (vorhandene Datei wird
/// ersetzt). Der Zielordner wird bei Bedarf angelegt.
pub fn generate_playlist(
    target_dir: &str,
    title_input: &str,
    lines: &[String],
) -> Result<PathBuf, String> {
    let out_path = playlist_path(target_dir, title_input)?;
    write_playlist(&out_path, lines)?;
    Ok(out_path)
}

/// Playlist-Inhalt in eine konkrete Datei schreiben (vorhandene Datei
/// wird ersetzt). Der Zielordner wird bei Bedarf angelegt.
pub fn write_playlist(out_path: &Path, lines: &[String]) -> Result<(), String> {
    if lines.is_empty() {
        return Err(fl!("err-no-files").to_string());
    }
    if let Some(parent) = out_path.parent() {
        fs::create_dir_all(parent).map_err(|e| {
            fl!(
                "err-target-dir",
                path = parent.display().to_string(),
                error = e.to_string()
            )
        })?;
    }

    let mut content = String::from("#EXTM3U\r\n");
    content.push_str(&lines.join("\r\n"));
    content.push_str("\r\n");
    fs::write(out_path, content).map_err(|e| {
        fl!(
            "err-playlist-save",
            path = out_path.display().to_string(),
            error = e.to_string()
        )
    })?;
    Ok(())
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    static COUNTER: AtomicUsize = AtomicUsize::new(0);

    struct TempDir {
        path: PathBuf,
    }

    impl TempDir {
        fn new(label: &str) -> Self {
            let n = COUNTER.fetch_add(1, Ordering::SeqCst);
            let path = std::env::temp_dir().join(format!(
                "playlist-generator-test-{}-{label}-{n}",
                std::process::id()
            ));
            let _ = fs::remove_dir_all(&path);
            fs::create_dir_all(&path).expect("Temp-Ordner anlegen");
            Self { path }
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.path);
        }
    }

    fn touch(path: &Path) {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).expect("Elternordner anlegen");
        }
        fs::write(path, b"x").expect("Datei schreiben");
    }

    /// Bibliothek: Flach-Album, Künstler mit Alben (inkl. Doppel-CD),
    /// dreistufige Kategorie, gemischter Ordner.
    fn fixture() -> (TempDir, Vec<FolderEntry>) {
        let tmp = TempDir::new("scan");
        let root = tmp.path.join("music");
        touch(&root.join("Flat Album (2020)").join("01 - Song.mp3"));
        touch(&root.join("Flat Album (2020)").join("cover.jpg"));
        touch(
            &root
                .join("Artist")
                .join("2020 - Artist - First")
                .join("01 - A.mp3"),
        );
        touch(
            &root
                .join("Artist")
                .join("2020 - Artist - First")
                .join("02 - B.mp3"),
        );
        touch(
            &root
                .join("Artist")
                .join("2020 - Artist - First")
                .join("Covers")
                .join("cover.jpg"),
        );
        touch(
            &root
                .join("Artist")
                .join("2021 - Artist - Second")
                .join("CD1")
                .join("01 - C.mp3"),
        );
        touch(
            &root
                .join("Artist")
                .join("2021 - Artist - Second")
                .join("CD2")
                .join("01 - D.mp3"),
        );
        touch(
            &root
                .join("Category")
                .join("Sub")
                .join("Plain Album")
                .join("01 - E.flac"),
        );
        touch(&root.join("Mixed").join("lose.mp3"));
        touch(&root.join("Mixed").join("Series Album").join("01 - F.mp3"));
        let entries = scan_library(&root).expect("Bibliothek einlesen");
        (tmp, entries)
    }

    fn find_mut_opt<'a>(
        entries: &'a mut [FolderEntry],
        rel_path: &str,
    ) -> Option<&'a mut FolderEntry> {
        for entry in entries.iter_mut() {
            if entry.rel_path == rel_path {
                return Some(entry);
            }
            if let Some(found) = find_mut_opt(&mut entry.children, rel_path) {
                return Some(found);
            }
        }
        None
    }

    fn find_mut<'a>(entries: &'a mut [FolderEntry], rel_path: &str) -> &'a mut FolderEntry {
        find_mut_opt(entries, rel_path)
            .unwrap_or_else(|| panic!("rel_path nicht gefunden: {rel_path}"))
    }

    #[test]
    fn disc_folders_are_recognized() {
        assert!(is_disc_folder("CD1"));
        assert!(is_disc_folder("CD 2"));
        assert!(is_disc_folder("Disc 1"));
        assert!(is_disc_folder("disk-3"));
        assert!(!is_disc_folder("Casting Crowns"));
        assert!(!is_disc_folder("CD"));
        assert!(!is_disc_folder("Covers"));
    }

    #[test]
    fn playlist_filename_appends_m3u_when_missing() {
        assert_eq!(playlist_filename("Meine Liste").unwrap(), "Meine Liste.m3u");
        assert_eq!(
            playlist_filename("Meine Liste.m3u").unwrap(),
            "Meine Liste.m3u"
        );
        assert_eq!(playlist_filename("Liste.M3U").unwrap(), "Liste.M3U");
        assert_eq!(playlist_filename("Liste.m3u8").unwrap(), "Liste.m3u8");
        assert_eq!(
            playlist_filename("Frühling: Mix?").unwrap(),
            "Frühling- Mix-.m3u"
        );
        assert!(playlist_filename("   ").is_err());
    }

    #[test]
    fn middle_path_is_normalized() {
        assert_eq!(normalize_middle_path(""), "");
        assert_eq!(normalize_middle_path("Musik"), "Musik");
        assert_eq!(normalize_middle_path("Musik\\"), "Musik");
        assert_eq!(normalize_middle_path("\\Musik/Alben\\"), "Musik\\Alben");
    }

    #[test]
    fn scan_builds_tree_with_parent_and_year() {
        let (_tmp, entries) = fixture();
        let tops: Vec<&str> = entries.iter().map(|e| e.folder_name.as_str()).collect();
        assert_eq!(
            tops,
            vec!["Artist", "Category", "Flat Album (2020)", "Mixed"]
        );

        // Künstler -> Alben mit Jahreszahl, Tiefe 1, voller rel. Pfad.
        let artist = &entries[0];
        assert_eq!(artist.depth, 0);
        assert!(artist.tracks.is_empty());
        let names: Vec<&str> = artist
            .children
            .iter()
            .map(|c| c.folder_name.as_str())
            .collect();
        assert_eq!(
            names,
            vec!["2020 - Artist - First", "2021 - Artist - Second"]
        );
        assert_eq!(artist.children[0].depth, 1);
        assert_eq!(artist.children[0].rel_path, "Artist\\2020 - Artist - First");
        assert_eq!(artist.children[0].tracks.len(), 2);

        // Doppel-CD: ein Eintrag, CD1/CD2 als sub_path.
        let second = &artist.children[1];
        let subs: Vec<(&str, &str)> = second
            .tracks
            .iter()
            .map(|t| (t.sub_path.as_str(), t.file_name.as_str()))
            .collect();
        assert_eq!(subs, vec![("CD1", "01 - C.mp3"), ("CD2", "01 - D.mp3")]);

        // Drei Ebenen: Category -> Sub -> Plain Album.
        let plain = &entries[1].children[0].children[0];
        assert_eq!(plain.folder_name, "Plain Album");
        assert_eq!(plain.depth, 2);
        assert_eq!(plain.rel_path, "Category\\Sub\\Plain Album");

        // Gemischt: Mixed hat eine lose Datei und ein Kind.
        let mixed = &entries[3];
        assert_eq!(mixed.tracks.len(), 1);
        assert_eq!(mixed.children.len(), 1);
        assert_eq!(mixed.children[0].folder_name, "Series Album");

        // Flach: Blatt auf Tiefe 0 ohne Kinder.
        assert_eq!(entries[2].tracks.len(), 1);
        assert!(entries[2].children.is_empty());
    }

    #[test]
    fn checking_parent_checks_children_and_vice_versa() {
        let (_tmp, mut entries) = fixture();

        // Elternteil anhaken -> alle Unterordner anhaken, Zustand Checked.
        let artist = find_mut(&mut entries, "Artist");
        assert_eq!(artist.check_state(), CheckState::Unchecked);
        artist.set_subtree_selected(true);
        assert_eq!(artist.check_state(), CheckState::Checked);
        assert!(artist.children.iter().all(|c| c.selected));

        // Ein Unterordner abwählen -> Elternteil Partial.
        let first = find_mut(&mut entries, "Artist\\2020 - Artist - First");
        first.selected = false;
        let artist = find_mut(&mut entries, "Artist");
        assert_eq!(artist.check_state(), CheckState::Partial);

        // Unterordner wieder anhaken -> Elternteil umgekehrt Checked.
        let first = find_mut(&mut entries, "Artist\\2020 - Artist - First");
        first.selected = true;
        let artist = find_mut(&mut entries, "Artist");
        assert_eq!(artist.check_state(), CheckState::Checked);

        // Elternteil im Checked-Zustand anklicken -> alles abwählen.
        artist.set_subtree_selected(artist.check_state() != CheckState::Checked);
        assert_eq!(artist.check_state(), CheckState::Unchecked);
    }

    #[test]
    fn lines_use_full_hierarchy_with_year_and_middle_path() {
        let (_tmp, mut entries) = fixture();
        find_mut(&mut entries, "Artist").set_subtree_selected(true);
        let lines = build_lines(&entries, "zwischenpfad");
        assert_eq!(
            lines,
            vec![
                "zwischenpfad\\Artist\\2020 - Artist - First\\01 - A.mp3",
                "zwischenpfad\\Artist\\2020 - Artist - First\\02 - B.mp3",
                "zwischenpfad\\Artist\\2021 - Artist - Second\\CD1\\01 - C.mp3",
                "zwischenpfad\\Artist\\2021 - Artist - Second\\CD2\\01 - D.mp3",
            ]
        );

        // Ohne Zwischenpfad, nur ein Album angehakt.
        let (_t2, mut entries2) = fixture();
        find_mut(&mut entries2, "Flat Album (2020)").selected = true;
        assert_eq!(
            build_lines(&entries2, ""),
            vec!["Flat Album (2020)\\01 - Song.mp3"]
        );
    }

    #[test]
    fn filter_matches_name_rel_path_and_year_case_insensitive() {
        let (_tmp, entries) = fixture();
        let album = &entries[0].children[0];
        assert!(matches_filter(album, "first"));
        assert!(matches_filter(album, "2020"));
        assert!(matches_filter(album, "ARTIST"));
        assert!(!matches_filter(album, "casting"));
    }

    #[test]
    fn generate_playlist_writes_m3u() {
        let tmp = TempDir::new("gen");
        let target = tmp.path.join("Ziel").join("Playlisten");
        let lines = vec!["Musik\\Album\\01 - Song.mp3".to_string()];
        let out = generate_playlist(target.to_string_lossy().as_ref(), "Meine Playlist", &lines)
            .expect("Playlist schreiben");
        assert_eq!(
            out.file_name().unwrap().to_string_lossy(),
            "Meine Playlist.m3u"
        );
        assert_eq!(
            fs::read_to_string(&out).unwrap(),
            "#EXTM3U\r\nMusik\\Album\\01 - Song.mp3\r\n"
        );
        assert!(generate_playlist("", "Titel", &lines).is_err());
        assert!(generate_playlist("irgendwo", "", &lines).is_err());
        assert!(generate_playlist("irgendwo", "Titel", &[]).is_err());
    }

    #[test]
    fn settings_roundtrip_includes_title_and_window() {
        let tmp = TempDir::new("settings");
        let path = tmp.path.join("PlaylistGenerator").join("settings.json");

        let loaded = load_settings_at(&path);
        assert_eq!(loaded.library_path, PathBuf::from(DEFAULT_LIBRARY_PATH));
        assert!(loaded.dark);
        assert_eq!(loaded.playlist_title, "");
        assert_eq!(loaded.left_ratio, 0.5);
        assert_eq!(loaded.language, "");

        let settings = Settings {
            library_path: PathBuf::from(r"D:\Musik"),
            dark: false,
            target_dir: r"D:\Playlisten".to_string(),
            middle_path: "Musik".to_string(),
            playlist_title: "Meine Liste".to_string(),
            window_x: Some(120),
            window_y: Some(-40),
            window_width: Some(1100),
            window_height: Some(750),
            left_ratio: 0.62,
            language: "en-US".to_string(),
        };
        save_settings_at(&path, &settings).expect("Einstellungen speichern");
        assert_eq!(load_settings_at(&path), settings);
    }

    #[test]
    fn restore_selection_works_across_tree() {
        let (_tmp, mut entries) = fixture();
        let mut previous = HashMap::new();
        collect_selection(&entries, &mut previous);
        for entry in entries.iter_mut() {
            entry.set_subtree_selected(true);
        }
        restore_selection(&mut entries, &previous);
        assert_eq!(count_selected_tracks(&entries), 0);
        // Einzelnen Haken über die Map zurückspielen.
        let key = find_mut(&mut entries, "Artist\\2021 - Artist - Second")
            .folder_path
            .clone();
        previous.insert(key, true);
        restore_selection(&mut entries, &previous);
        assert_eq!(count_selected_tracks(&entries), 2);
    }
}
