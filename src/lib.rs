//! Datenschicht des Playlist Generators.
//!
//! Die Oberfläche (`main.rs`, egui) ist nur Darstellung. Alles, was mit
//! Dateien zu tun hat – Bibliothek einlesen, Filter, relative Pfade bauen
//! und die `.m3u` schreiben – liegt hier in `model` und ist mit Tests
//! abgesichert (`cargo test`).

pub mod model;
