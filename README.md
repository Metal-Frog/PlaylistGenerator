# Playlist Generator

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

cargo test            # 10 Tests der Datenschicht (Scan, Pfade, M3U, Einstellungen)
cargo run             # Entwicklung starten
cargo build --release # fertige EXE unter target\release\
```

## So bedient sie sich

1. **Links** steht die Liste der Musikordner mit Checkboxen. Das
   Textfeld darüber **filtert** die Liste (Groß-/Kleinschreibung egal).
   „Alle sichtbaren / Keine sichtbaren / Umkehren“ wirken auf die
   gerade angezeigte (gefilterte) Liste, „↻ Neu laden“ liest die
   Bibliothek erneut ein.
2. **Zwischenpfad** (optional): wird jedem relativen Pfad vorangestellt,
   z. B. aus `Balance Of Power - Fresh From The Abyss\01 - ….mp3` wird
   `zwischenpfad\Balance Of Power - Fresh From The Abyss\01 - ….mp3`.
   Leer lassen = Pfad beginnt direkt mit dem Albumordner.
3. **Zielpfad**: Ordner, in den die `.m3u` geschrieben wird. Der
   **„…“-Button** öffnet die Ordnerauswahl.
4. **Playlisttitel**: Name der Datei. Die Endung **`.m3u` wird
   automatisch ergänzt**, wenn sie fehlt.
5. **Generieren** schreibt die Datei (eine vorhandene wird ersetzt) und
   zeigt unten in der Statuszeile den vollständigen Pfad. Die Vorschau
   rechts zeigt vorher den Anfang der Datei.
6. Das **Zahnrad oben rechts** öffnet die **Programmeinstellungen**:
   Pfad der Musikbibliothek (Standard: `\\kelpinas2\music`, ebenfalls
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
| `Balance Of Power\2024 - Balance Of Power - Fresh From The Abyss\…` | `Balance Of Power - Fresh From The Abyss` |
| `Balance Of Power\1997 - Balance Of Power - When The World Falls Down\…` | `Balance Of Power - When The World Falls Down` |

Das heißt:

- **Ohne Unterordner** wird der Ordner selbst angezeigt.
- **Mit Unterordnern** werden stattdessen diese Unterordner angezeigt –
  bei `Jahr - Künstler - Album` ohne die führende Jahreszahl.
- Die Suche findet auch über den echten Ordnernamen, also auch über
  die Jahreszahl (z. B. `2024`).

Ergänzungen für verschachtelte Sonderfälle derselben Idee:

- **Drei Ebenen** wie `_Christmas\ChristianRock\<Album>` werden bis zum
  Album-Ordner aufgelöst (statt nur „ChristianRock“ anzuzeigen, der
  keine Dateien enthielte).
- **`CD1`/`CD2`-Unterordner** (Doppel-CDs) werden keine eigenen
  Einträge – sie gehören zum Album und stehen als `Album\CD1\Datei.mp3`
  in der Playlist.
- **Gemischte Ordner** (lose Dateien plus Serien-Unterordner, z. B.
  `_Podcasts`) bekommen einen Eintrag für die losen Dateien plus je
  Eintrag einen für die Unterordner.
- **Ordner ohne Musik** (z. B. `Covers`) tauchen gar nicht auf.

## Was in der `.m3u` steht

Pro Audiodatei der angehakten Ordner eine Zeile, relativ, mit
Backslashes. Der Albumteil ist der **Anzeigename** (also ohne
Jahreszahl), genau wie in der Liste:

```text
#EXTM3U
zwischenpfad\Balance Of Power - Fresh From The Abyss\01 - Last Man Down - Fresh From The Abyss - Balance Of Power.mp3
zwischenpfad\Balance Of Power - Fresh From The Abyss\02 - Never Be Here Again - Fresh From The Abyss - Balance Of Power.mp3
```

Ohne Zwischenpfad beginnt die Zeile direkt mit dem Albumordner.
Die Reihenfolge der Dateien ist alphabetisch nach Dateiname (passt zu
den `01 -`, `02 -`-Nummern), die der Ordner folgt der Bibliothek.

> **Wichtig:** Die Pfade sind relativ zum Speicherort der Playlist und
> benutzen die Albumordner *ohne* Jahreszahl. Das passt zu einer
> kopierten Musiksammlung, deren Ordner so aufgebaut sind (z. B.
> `zwischenpfad\Album\Dateien`). Wenn deine Sammlung an anderer Stelle
> die Jahres-Ordnernamen benutzt, sag Bescheid – dann wird der echte
> Ordnername (`2024 - …`) in die Pfade geschrieben.

## Einstellungen

Gespeichert unter:

```text
%LOCALAPPDATA%\PlaylistGenerator\settings.json
```

mit `library_path`, `theme` (`dark`/`light`) sowie zuletzt benutztem
`target_dir` und `middle_path`. Fensterposition und -größe merkt sich
eframe selbst.

## Projektstruktur

```text
E:\Rust\Playlistgenerator\
├── Cargo.toml
├── assets\icon.png        App-Symbol
├── src\
│   ├── lib.rs             nur Verweis auf die Datenschicht
│   ├── model.rs           Bibliothek scannen, Filter, Pfade, .m3u schreiben,
│   │                      Einstellungen + Tests
│   └── main.rs            egui-Oberfläche (MailCraft-Grau wie EspansoGUI-egui)
└── README.md
```

**Ein Satz zum Merken:** Die Oberfläche ist nur Darstellung – das
Einlesen der Ordner, das Bauen der relativen Pfade und das Schreiben der
`.m3u` passiert in `src/model.rs` und ist durch Tests abgesichert.
