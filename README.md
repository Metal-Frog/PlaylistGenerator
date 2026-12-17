# PlaylistGenerator

Eine kleine Windows-App (Rust/egui), die aus Musikordnern deiner
Bibliothek eine **`.m3u`-Playlist mit relativen Pfaden** erzeugt.

Links wählst du Ordner per Checkbox aus, rechts gibst du Zielpfad und
Playlisttitel ein – ein Klick auf **Generieren** schreibt die Datei.

## Starten

Fertige EXE nach dem Bauen:

```text
target\release\playlist-generator.exe
```

Einfach doppelklicken. Es wird kein Installer und kein Browser/WebView
benötigt – die App ist ein einzelnes natives Programm.

## Neu bauen / Entwicklung

```powershell
cd E:\Rust\Playlistgenerator

cargo test            # 11 Tests (Scan, Pfade, M3U, Einstellungen, Sprachwechsel)
cargo run             # Entwicklung starten
cargo build --release # fertige EXE unter target\release\
```

## So bedient sie sich

0. **Beim Start wird nichts automatisch eingelesen.** Die Liste bleibt
   leer, bis du einen Ordner **per Drag-and-drop in das Fenster ziehst**
   (z. B. `D:\Pfad\Musik`) – dann wird genau dieser Inhalt
   nach den bekannten Regeln aufgelistet. Alternativ liest der Button
   **„Bibliothek einlesen“** die in den Einstellungen definierte
   Musikbibliothek. „↻ Neu laden“ wiederholt die zuletzt verwendete
   Quelle (Drop-Ordner oder Bibliothek). Beim Überfahren des Fensters
   mit einem Ordner erscheint ein Hinweis zum Ablegen.
1. **Links** steht der Ordnerbaum mit Checkboxen: Elternordner werden
   angezeigt, ihre Unterordner eingerückt darunter (inkl. Jahreszahl).
   Ein Haken am Elternordner schaltet alle Unterordner mit ein bzw. aus
   (teilweise Auswahl zeigt einen Strich im Häkchen). Das Textfeld
   darüber **filtert** die Liste (Groß-/Kleinschreibung egal, findet
   auch über die Jahreszahl im Ordnernamen). „Alle sichtbaren /
   Keine sichtbaren / Umkehren“ wirken auf die gerade angezeigte
   (gefilterte) Liste. Die **Trennlinie zwischen linker und rechter
   Karte** lässt sich per Maus ziehen – die Breite wird gespeichert.
   In der Statuszeile steht immer der Ordner, der aktuell in der Liste
   liegt.
2. **Zwischenpfad** (optional): wird jedem relativen Pfad vorangestellt,
   z. B. `zwischenpfad\Band\2024 - Band - Album\01 - ….mp3`.
   Leer lassen = Pfad beginnt direkt mit dem obersten Ordnernamen.
3. **Zielpfad**: Ordner, in den die `.m3u` geschrieben wird. Der
   **„…“-Button** öffnet die Ordnerauswahl.
4. **Playlisttitel**: Name der Datei. Die Endung **`.m3u` wird
   automatisch ergänzt**, wenn sie fehlt.
5. **Generieren** schreibt die Datei (eine vorhandene wird ersetzt) und
   zeigt unten in der Statuszeile den vollständigen Pfad. Die Vorschau
   rechts zeigt vorher den Anfang der Datei.
6. Das **Zahnrad oben rechts** öffnet die **Programmeinstellungen**:
   Pfad der Musikbibliothek (Standard: `\\server\music`, ebenfalls
   mit „…“-Ordnerauswahl) und **Design Hell/Dunkel**. Der Wechsel
   wirkt sofort und wird gespeichert. Zusätzlich gibt es den
   ☀/☾-Knopf in der Titelzeile für einen schnellen Wechsel.

Der zuletzt benutzte Ziel- und Zwischenpfad wird mitgespeichert, sodass
sie beim nächsten Start schon in den Feldern stehen.

## Wie die Liste entsteht

Die Bibliothek wird bis zu den Ordnern durchsucht, die **Audiodateien**
enthalten (`.mp3`, `.flac`, `.wma`, `.m4a`, `.ogg`, `.opus`, `.wav` u. a.).
Jeder solche Ordner wird ein Eintrag:

| In der Bibliothek | In der Liste |
|---|---|
| `About A Mile - About A Mile (2014)\01 - …mp3` (keine Unterordner) | `About A Mile - About A Mile (2014)` |
| `Balance Of Power\2024 - Balance Of Power - Fresh From The Abyss\…` | `Balance Of Power` (Elternordner, fett) mit eingerücktem Kind `2024 - Balance Of Power - Fresh From The Abyss` |
| `Balance Of Power\1997 - Balance Of Power - When The World Falls Down\…` | ebenso: Eltern `Balance Of Power`, Kind mit Jahreszahl |

Das heißt:

- **Jeder Ordner mit Musik in seinem Unterbaum** wird ein Knoten –
  Elternordner erscheinen (fett), ihre Unterordner eingerückt darunter.
  Die **Jahreszahl im Ordnernamen bleibt erhalten**.
- Ein Häkchen am Elternordner schaltet alle Nachfahren ein/aus; ist nur
  ein Teil ausgewählt, zeigt das Häkchen einen Strich (teilweise).
- Die Suche findet über den Namen und den vollen relativen Pfad, also
  auch über die Jahreszahl (z. B. `2024`).

Ergänzungen für verschachtelte Sonderfälle derselben Idee:

- **Mehrere Ebenen** wie `_Christmas\ChristianRock\<Album>` erscheinen
  als echte Baumkette (Eltern → Kind → Album).
- **`CD1`/`CD2`-Unterordner** (Doppel-CDs) werden keine eigenen
  Einträge – sie gehören zum Album darüber und stehen als
  `Album\CD1\Datei.mp3` in der Playlist.
- **Gemischte Ordner** (lose Dateien plus Unterordner, z. B.
  `_Podcasts`) behalten ihre eigenen Dateien und zeigen ihre
  Unterordner zusätzlich als Kinder.
- **Ordner ohne Musik** (z. B. `Covers`) tauchen gar nicht auf.

## Was in der `.m3u` steht

Pro Audiodatei der angehakten Ordner eine Zeile, relativ, mit
Backslashes. Die Zeile enthält die **volle Ordnerhierarchie inkl.
Jahreszahl**, genau wie in der Bibliothek:

```text
#EXTM3U
zwischenpfad\Balance Of Power\2024 - Balance Of Power - Fresh From The Abyss\01 - Last Man Down - Fresh From The Abyss - Balance Of Power.mp3
zwischenpfad\Balance Of Power\2024 - Balance Of Power - Fresh From The Abyss\02 - Never Be Here Again - Fresh From The Abyss - Balance Of Power.mp3
```

Ohne Zwischenpfad beginnt die Zeile direkt mit dem obersten
Ordnernamen. Die Reihenfolge der Dateien ist alphabetisch nach
Dateiname (passt zu den `01 -`, `02 -`-Nummern), die der Ordner folgt
der Bibliothek.

> **Wichtig:** Die Pfade sind relativ zum Speicherort der Playlist und
> bilden die echte Bibliotheksstruktur ab (inkl. `2024 - …`). Lege die
> Playlist also dorthin, wo diese Struktur relativ passt.

## Einstellungen

Gespeichert unter:

```text
%LOCALAPPDATA%\PlaylistGenerator\settings.json
```

mit `library_path`, `theme` (`dark`/`light`), zuletzt benutztem
`target_dir`, `middle_path` und `playlist_title`, der per Splitter
eingestellten Kartenbreite (`left_ratio`) sowie Fensterposition und
-größe (`window_x/y/width/height`) – alles wird beim nächsten Start
wiederhergestellt. In den Einstellungen schließt die **Escape-Taste**
das Fenster wie „Abbrechen“.

## Sprachen

Die Oberfläche ist **viersprachig (Deutsch, Englisch, Französisch,
Italienisch)**; beim ersten Start wird die Systemsprache verwendet,
danach gilt die gespeicherte Wahl.

- **Schnellwechsel:** das kleine Sprach-Dropdown in der Titelleiste
  (`DE`, `EN`, `FR`, `IT`) – die aktuelle Sprache steht oben abgekürzt.
- **explizit:** Zahnrad → **Sprache** → `Deutsch` / `English` / `Français` /
  `Italiano` → Speichern.

Die Übersetzungen liegen in
`i18n/{de-DE,en-US,fr-FR,it-IT}/main.ftl`. Neue Sprachen
einfach als weiteres Verzeichnis mit `main.ftl` anlegen und in
`src/i18n.rs` in `LANGUAGES` eintragen. `de-DE` ist die Fallback-Sprache:
jede Nachricht muss dort vorhanden sein. Das `fl!()`-Makro prüft
Nachrichten-IDs und Argumente bereits beim Kompilieren; die Dateien
werden ins Binary eingebettet (`rust-embed`).

## Projektstruktur

```text
E:\Rust\Playlistgenerator\
├── Cargo.toml
├── i18n.toml              Fallback-Sprache, Fluent-Konfiguration
├── assets\icon.png        App-Symbol
├── i18n\
│   ├── de-DE\main.ftl     Deutsch (Fallback, vollständig)
│   ├── en-US\main.ftl     Englisch
│   ├── fr-FR\main.ftl     Französisch
│   └── it-IT\main.ftl     Italienisch
├── src\
│   ├── lib.rs             Module: i18n + model
│   ├── i18n.rs            Fluent-Loader, Sprachwechsel, fl!()-Makro
│   ├── model.rs           Bibliothek scannen, Filter, Pfade, .m3u schreiben,
│   │                      Einstellungen + Tests
│   └── main.rs            egui-Oberfläche (MailCraft-Grau wie EspansoGUI-egui)
└── README.md
```

**Ein Satz zum Merken:** Die Oberfläche ist nur Darstellung – das
Einlesen der Ordner, das Bauen der relativen Pfade und das Schreiben der
`.m3u` passiert in `src/model.rs` und ist durch Tests abgesichert.
