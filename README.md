# app-look

Ein Claude-Code-Plugin, mit dem Desktop-Programme immer gleich aussehen. Inhalte und Funktionen
unterscheiden sich, das Design nicht. Es ist an keine Programmiersprache gebunden.

## Installieren

In Claude Code, mit dem Pfad oder der Git-Adresse dieses Ordners:

```
/plugin marketplace add <Pfad oder Git-Adresse>
/plugin install app-look@app-look
```

## Benutzen

- **Neu:** „Bau mir ein Programm zum Verwalten meiner Pflanzen.“
- **Prüfen:** „Prüf, ob die Oberfläche zu app-look passt.“
- **Direkt:** `/app-look:ui`

## Inhalt

| Datei in `skills/ui/` | Zweck |
|---|---|
| `SKILL.md` | Ablauf und feste Regeln |
| `design.json` | alle Farben und Maße, maschinenlesbar |
| `muster.html` | Musterseite, im Browser öffnen |
| `references/bausteine.md` | Aufbau und Verhalten der Bausteine |
| `references/pruefung.md` | bestehende Programme prüfen |
| `references/technik.md` | optionale Hinweise zu egui, Slint und HTML |

Alle Beispiele sind erfunden. Schriftdateien sind nicht enthalten, die Programme nutzen die
Schrift des Systems.
