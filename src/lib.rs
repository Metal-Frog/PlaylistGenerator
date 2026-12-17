//! Datenschicht von PlaylistGenerator.
//!
//! Die Oberfläche (`main.rs`, egui) ist nur Darstellung. Alles, was mit
//! Dateien zu tun hat – Bibliothek einlesen, Filter, relative Pfade bauen
//! und die `.m3u` schreiben – liegt hier in `model` und ist mit Tests
//! abgesichert (`cargo test`).
//!
//! Module im Überblick:
//!
//! - `model::Settings` – gespeicherte Werte (Bibliothek, Design,
//!   zuletzt benutzte Felder, Fenstergeometrie).
//! - `model::FolderEntry` – ein Knoten der Auswahlliste (Baum mit
//!   Eltern- und Unterordnern, Haken-Zustand, eigenen Dateien).
//! - `model::scan_library` – Bibliothek von der Platte/NAS lesen.
//! - `model::build_lines` / `generate_playlist` – `.m3u` erzeugen.

pub mod i18n;
pub mod model;
