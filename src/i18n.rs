//! Zentrale Übersetzungen (Fluent) für PlaylistGenerator.
//!
//! Die `.ftl`-Dateien liegen unter `i18n/{Sprache}/main.ftl` und werden
//! über `rust-embed` in das Binary eingebettet – zur Laufzeit werden also
//! keine Dateien benötigt. Der Loader ist ein `LazyLock`: er lädt beim
//! ersten Zugriff die Fallback-Sprache und kann zur Laufzeit auf eine
//! andere Sprache umgestellt werden (`set_language`).
//!
//! Aufruf in UI und Datenschicht:
//!
//! ```ignore
//! fl!("status-initial")
//! fl!("scan-done", folders = n.to_string(), files = m.to_string(), source = path)
//! ```
//!
//! Das Makro prüft Nachrichten-ID und Argumente beim Kompilieren gegen
//! die Fallback-Datei (`i18n.toml`).

use std::sync::LazyLock;

use i18n_embed::{fluent::FluentLanguageLoader, LanguageLoader};
use rust_embed::RustEmbed;
use unic_langid::LanguageIdentifier;

/// Muss mit `domain` in `i18n.toml` übereinstimmen.
const DOMAIN: &str = "main";

/// Vollständige Referenzsprache (alle Nachrichten müssen vorhanden sein).
pub const FALLBACK_LANGUAGE: &str = "de-DE";

/// Unterstützte Sprachen: (Sprachkennung, Anzeigename).
pub const LANGUAGES: &[(&str, &str)] = &[("de-DE", "Deutsch"), ("en-US", "English")];

/// Eingebettete Übersetzungsdateien.
#[derive(RustEmbed)]
#[folder = "i18n/"]
struct Localizations;

/// Der gemeinsame Loader – mit Interior Mutability, daher für UI und
/// Datenschicht gleichzeitig nutzbar.
pub static LOADER: LazyLock<FluentLanguageLoader> = LazyLock::new(|| {
    let loader = FluentLanguageLoader::new(
        DOMAIN,
        FALLBACK_LANGUAGE.parse().expect("Fallback-Sprachkennung"),
    );
    loader
        .load_languages(
            &Localizations,
            &[FALLBACK_LANGUAGE.parse().expect("Fallback-Sprachkennung")],
        )
        .expect("Fallback-Übersetzungen einbetten");
    // Keine unsichtbaren Unicode-Isolationszeichen um Argumente – die
    // Texte werden sonst z. B. in Dateipfaden unnötig verändert.
    loader.set_use_isolating(false);
    loader
});

/// Sprache des Loaders als Kennung (z. B. `de-DE`).
pub fn current_language() -> String {
    LOADER.current_language().to_string()
}

/// Anzeigename zu einer Sprachkennung.
pub fn language_name(language: &str) -> &'static str {
    LANGUAGES
        .iter()
        .find(|(id, _)| *id == language)
        .map(|(_, name)| *name)
        .unwrap_or(LANGUAGES[0].1)
}

/// Systemsprache auf eine der unterstützten Sprachen abbilden.
pub fn detect_system_language() -> String {
    let locale = sys_locale::get_locale().unwrap_or_default().to_lowercase();
    if locale.starts_with("de") {
        "de-DE".to_string()
    } else if locale.starts_with("en") {
        "en-US".to_string()
    } else {
        FALLBACK_LANGUAGE.to_string()
    }
}

/// Aktive Sprache umstellen. Die Fallback-Sprache bleibt als Second
/// Level geladen, damit fehlende Übersetzungen automatisch auffallen.
pub fn set_language(language: &str) -> Result<(), String> {
    let fallback: LanguageIdentifier = FALLBACK_LANGUAGE.parse().expect("Fallback-Sprachkennung");
    let requested: LanguageIdentifier = if language.trim().is_empty() {
        fallback.clone()
    } else {
        language
            .trim()
            .parse()
            .map_err(|error| format!("Ungültige Sprachkennung {language:?}: {error}"))?
    };

    let mut languages = vec![requested.clone()];
    if requested != fallback {
        languages.push(fallback);
    }
    LOADER
        .load_languages(&Localizations, &languages)
        .map_err(|error| error.to_string())?;
    LOADER.set_use_isolating(false);
    Ok(())
}

/// Kurzform für `i18n_embed_fl::fl!` mit dem gemeinsamen Loader.
///
/// Nachrichten-IDs und Argumente werden beim Kompilieren geprüft.
#[macro_export]
macro_rules! fl {
    ($message_id:literal) => {
        i18n_embed_fl::fl!($crate::i18n::LOADER, $message_id)
    };
    ($message_id:literal, $($args:tt)*) => {
        i18n_embed_fl::fl!($crate::i18n::LOADER, $message_id, $($args)*)
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn switching_language_changes_messages_and_keeps_args() {
        set_language("de-DE").expect("Deutsch laden");
        assert_eq!(crate::fl!("btn-generate"), "Generieren");
        assert_eq!(
            crate::fl!("status-summary", folders = "1", files = "2", source = "X"),
            "1 Ordner · 2 Dateien · X"
        );

        set_language("en-US").expect("Englisch laden");
        assert_eq!(fl!("btn-generate"), "Generate");
        assert_eq!(
            fl!("status-summary", folders = "1", files = "2", source = "X"),
            "1 folders · 2 files · X"
        );

        // Fallback wiederherstellen, damit andere Tests unbeeinflusst laufen.
        set_language("de-DE").expect("Deutsch wiederherstellen");
    }
}
