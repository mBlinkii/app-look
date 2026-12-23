# app-look

[English](README.md) · **Deutsch**

Ein Claude-Code-Plugin, mit dem Desktop-Programme einheitlich aussehen. Inhalte und Funktionen unterscheiden
sich, das Design nicht. Es funktioniert mit jeder Programmiersprache und jedem UI-Baukasten.

![Beispielprogramm Pflanzen im Design Schiefer](docs/images/de/overview-slate.png)

| Graphit | Hell |
|---|---|
| ![Übersicht in Graphit](docs/images/de/overview-graphite.png) | ![Übersicht in Hell](docs/images/de/overview-light.png) |
| ![Dialog in Graphit](docs/images/de/dialog-graphite.png) | ![Einstellungen in Hell](docs/images/de/settings-light.png) |

Die Bilder zeigen [Plants](examples/plants), ein kleines Beispielprogramm, das mit diesem Skill entstanden ist.
Alle Daten darin sind erfunden.

## Installieren

In Claude Code:

```
/plugin marketplace add mBlinkii/app-look
/plugin install app-look@app-look
```

## Benutzen

- **Neues Programm:** „Bau mir mit app-look ein Programm für meine Pflanzen.“
- **Prüfen:** „Prüf, ob diese Oberfläche zu app-look passt.“
- **Direkt:** `/app-look:ui`

Die Technik bestimmst du, oder Claude wählt eine passende.

## Was immer gleich ist

- drei Designs, Graphit, Schiefer und Hell, jederzeit umschaltbar
- Fensteraufbau mit Seitenleiste, Kopfleiste und Karten
- Schriftgrößen, Abstände, Knöpfe, Felder, Tabellen, Diagramme und Dialoge
- gut lesbare Kontraste, sichtbarer Tastaturfokus und kurze, klare Texte

Name, Icon, Menüpunkte, Inhalte und Funktionen bestimmt jedes Programm selbst.

## Was drin ist

| Datei | Zweck |
|---|---|
| [`plugin/skills/ui/SKILL.md`](plugin/skills/ui/SKILL.md) | Ablauf und feste Regeln (englisch) |
| [`plugin/skills/ui/design.json`](plugin/skills/ui/design.json) | alle Farben und Maße, maschinenlesbar |
| [`docs/reference.html`](docs/reference.html) | Musterseite mit allen Bausteinen, im Browser öffnen |
| [`plugin/skills/ui/pictures/`](plugin/skills/ui/pictures) | Bilder der Musterseite, damit arbeitet der Skill |
| [`plugin/skills/ui/references/`](plugin/skills/ui/references) | Bausteine, Prüfung, optionale Hinweise zu egui, Slint und HTML (englisch) |
| [`examples/plants/`](examples/plants) | Beispielprogramm |
| [`docs/de/`](docs/de) | deutsche Fassung des Skills |

## Design ändern

Ändere `plugin/skills/ui/design.json` oder `tools/reference.template.html` und führe `node tools/build.mjs` und `node tools/pictures.mjs` aus. Das baut
die Musterseite und ihre Bilder neu und prüft, ob alle Farben lesbar sind. Das Beispielprogramm hat eine eigene Kopie der Farben,
`cargo test` meldet Abweichungen. Claude benutzt die englische Fassung, Änderungen gehören also in beide.

Schriftdateien sind nicht enthalten. Die Programme nutzen die Schrift des Systems.

## Lizenz

MIT, siehe [`LICENSE`](LICENSE).
