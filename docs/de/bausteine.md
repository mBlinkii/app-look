# Bausteine

Namen in `Codeschrift` sind Rollen aus `design.json`. Maße stehen dort, hier steht das Verhalten.

## Rahmen

```
┌────────────┬──────────────────────────────┐
│ Icon Name  │ Suche*       Status  Aktion* │  Kopfleiste
│ Menüpunkte ├──────────────────────────────┤
│            │ Seitentitel   Reiter/Knöpfe* │  Seitenkopf
│ Abschnitt* │ Kennzahlen*                  │
│            │ Karten                       │
│ Hauptaktion│                              │
│ Design     │                              │
│ Einklappen │                              │
└────────────┴──────────────────────────────┘
* nur, wenn das Programm es braucht
```

- **Seitenleiste:** Fläche `sidebar_bg`, rechts eine Linie `card_border`. „Einstellungen“ ist immer der
  letzte Menüpunkt. Fehlt eine sinnvolle Hauptaktion, bleibt ihr Platz leer.
- **Menüpunkt:** normal `text_muted`, Hover `nav_hover_bg`, aktiv `nav_active_bg` mit `text_primary`.
- **Eingeklappt:** nur Symbole mit Tooltip, die Hauptaktion als „+“ oder passendes Zeichen. Abschnitte
  und Design-Wahl entfallen. Der Zustand bleibt gespeichert.
- **Abschnitt:** kurze Liste mit Farbpunkt, Name und Zahl. Bei wenig Höhe verschwindet er zuerst.
- **Kopfleiste:** links Suche oder Zustand, rechts Speicherstand und Aktion. Braucht keine Seite etwas
  davon, entfällt sie ganz. Braucht mindestens eine Seite sie, bleibt sie auf allen Seiten stehen, notfalls leer,
  damit beim Seitenwechsel nichts springt. Speichert das Programm automatisch, gibt es keinen Knopf „Speichern“.
- **Inhalt:** scrollt senkrecht, Seitenleiste und Kopfleiste bleiben stehen. Kein waagerechtes Scrollen
  außer in breiten Tabellen und Protokollen.
- **Statuszeile unten:** nur, solange ein Vorgang läuft oder eine Meldung ansteht.

## Designs und Akzentfarbe

| Gewählt | Design-Wahl in Seitenleiste und Einstellungen | Beim ersten Start |
|---|---|---|
| alle drei | System, Graphit, Schiefer, Hell | System (dunkel: Graphit, hell: Hell) |
| ein dunkles und Hell | System und diese beiden | System (dunkel: das gewählte dunkle) |
| Graphit und Schiefer | diese beiden, kein „System“ | Graphit |
| nur eins | keine, die Hauptaktion rückt nach unten, 8 px über „Einklappen“ | dieses |

Nicht gewählte Designs kommen im Code nicht vor. Die Titelleiste passt immer zum gezeigten Design.

**Akzentfarbe:** Beim Standard bleiben alle Farben wie unter `designs`. Ein gewählter Akzent ersetzt genau vier Rollen
in jedem Design, für das er gilt: `accent_text`, `primary_bg`, `primary_hover_bg` und `primary_fg`. Auch die Hauptaktion
bekommt also die Farbe. Werte für Blau, Türkis und Violett stehen unter `accents`, `dark` für Graphit und Schiefer,
`light` für Hell.

Bei einer eigenen Farbe des Nutzers die vier Werte je Design ableiten. Den Farbton behalten und nur die Helligkeit
ändern, so wenig wie möglich:

- `accent_text`: Kontrast mindestens 4,5 auf `app_bg`, `sidebar_bg`, `card_bg`, `subtle_bg`, `nav_hover_bg` und
  `nav_active_bg`.
- `primary_bg`: mindestens 3 auf denselben Flächen. `primary_hover_bg` in dunklen Designs etwas heller, in Hell etwas
  dunkler.
- `primary_fg`: fast Schwarz oder Weiß, mindestens 4,5 auf beiden Knopffarben.

Den Kontrast ausrechnen, nicht schätzen, und dem Nutzer sagen, wenn die Farbe angepasst werden musste. Ist es ein Rot,
darauf hinweisen, dass es leicht mit Löschen und Fehlern verwechselt wird, und eine andere Farbe vorschlagen.

## Symbole

Einfache Linien in der Textfarbe, 18 px, Strich 1,7 px, runde Formen mit kleinen Radien, keine Füllung
außer Punkten und Balken. Immer selbst gezeichnet oder als SVG, keine Emojis und keine Symbolschrift.

## Flächen

- **Karte:** `card_bg`, Linie `card_border`, Titel halbfett. Karten liegen nicht in Karten.
- **Kennzahl:** Beschriftung, große Zahl mit Einheit, optional Balken, eine Zeile Erklärung, eine
  gedämpfte Zeile Vergleich. Alle Kennzahlen einer Reihe sind gleich hoch.
- **Balken:** Spur `bar_track`, Füllung `bar_fill`. `good`, `warn` oder `bad` nur bei echter Wertung.

## Bedienelemente

| Element | Normal | Hover | Fokus |
|---|---|---|---|
| Standardknopf | `subtle_bg`, Linie `text_muted` | `card_border`, Linie `text_primary` | Linie `accent_text`, 2 px |
| Hauptaktion | `primary_bg`, Text `primary_fg`, halbfett | `primary_hover_bg` | wie oben, mit 2 px Abstand |
| Gefahr | `danger_bg`, Text `danger_fg`, halbfett | `danger_hover_bg` | wie oben, mit 2 px Abstand |
| Leiser Knopf | durchsichtig, Text `text_muted` | `nav_hover_bg` | Linie `accent_text`, 2 px |
| Textfeld | `app_bg`, Linie `text_muted` | Linie `text_primary` | Linie `accent_text`, 2 px |

- **Gedrückt:** Standardknopf mit `nav_active_bg` und Linie `accent_text`, sonst wie Hover.
- **Gesperrt:** halbe Deckkraft. Ein Tooltip nennt den Grund, wenn er nicht offensichtlich ist.
- **Reiter:** nur Text. Aktiv halbfett mit Strich in `accent_text`.
- **Chip:** gewählt mit Linie `accent_text` auf `nav_active_bg`.
- **Schieber:** für feste Stufen. Der Wert steht halbfett daneben, Pfeiltasten gehen eine Stufe weiter.
- **Formular:** Beschriftung links in fester Spalte, Feld rechts. Beispiel oder Einheit gedämpft
  dahinter. Fehler rot an derselben Stelle, mit Linie `bad` am Feld.

## Tabellen und Listen

Spaltenköpfe gedämpft, Trennlinien `card_border`, keine senkrechten Linien. Zahlen rechtsbündig mit
gleich breiten Ziffern. Zeilen mit Hover `nav_hover_bg`. Fehlende Werte als „–“.

## Diagramme

Waagerechte Gitterlinien `card_border`, Achsentext klein und gedämpft. Balken höchstens 24 px breit und
nur oben gerundet, 2 px Lücke zwischen gestapelten Teilen. Eine einzelne Linie in `accent_text` mit
zarter Fläche. Ab zwei Reihen immer eine Legende. Werte erscheinen im Tooltip.

## Dialoge und Rückmeldung

- **Dialog:** mittig über abgedunkeltem Fenster. Titel, ein bis zwei Sätze, Knöpfe links unten: zuerst
  die Aktion, „Abbrechen“ zuletzt.
- **Löschen:** Der Titel fragt („Artikel löschen?“), der Text nennt das Ding, der rote Knopf heißt
  „Löschen“ und nicht „Ja“. Lässt es sich nicht rückgängig machen, steht das da.
- **Fehler:** roter Kreis mit Ausrufezeichen. **Warnung:** gelbes Dreieck. Dazu Text in derselben Farbe.
- **Vorschlag:** Fläche aus `good` und `card_bg` gemischt, Linie `good`.
- **Leer:** gedämpfter Satz („Noch keine Artikel“), darunter der Knopf, der das ändert.
- **Laden:** Inhalt stehen lassen und den Vorgang nennen, statt die Seite zu leeren.
- **Tooltip:** Titel halbfett, Angaben als Paare, zuletzt gedämpft, was ein Klick bewirkt.

## Texte

- In der Sprache der Nutzer des Programms, kurz und ohne Fachwörter. Knöpfe sagen, was passiert
  („Artikel anlegen“).
- Meldungen nennen das Problem und den nächsten Schritt, ohne Schuldzuweisung oder Ausrufezeichen.
- „…“ am Knopf, wenn danach noch ein Dialog kommt.
- Datum und Zahlen in der Schreibweise der Sprache, deutsch zum Beispiel 24.03.2026 und 1.250,50.

## Einstellungen

Karten nach Themen, die Karte „Darstellung“ mit Design und Schriftgröße gehört immer dazu, bei nur einem
Design allein mit der Schriftgröße. Die Schriftgröße ist immer ein Schieberegler mit den Stufen 80, 90, 100, 110, 125, 150 %, beim ersten
Start 100 %, der Wert steht daneben. Sie ändert Text, Abstände und Höhen gemeinsam. Änderungen gelten sofort oder über
„Übernehmen“ und „Verwerfen“, aber einheitlich im ganzen Programm.

## Fenster und Icon

Start- und Mindestgröße stehen in `design.json`. Größe und Lage bleiben gespeichert, ein Fenster
außerhalb der Bildschirme wird zurückgeholt. Das Icon ist ein abgerundetes Quadrat mit einem einfachen
hellen Zeichen und auch bei 16 px erkennbar.
