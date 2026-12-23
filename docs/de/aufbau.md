# Aufbau

So sieht das fertige Fenster aus, als Positionen. `design.json` enthält Farben und Grundmaße, hier steht, wie sie
zusammenspielen. Alle Zahlen sind logische Pixel in einem Fenster mit 1280 × 860 Inhalt, als x / y von links oben.
Die Texte sind erfundene Beispiele eines kleinen Lagers. Text steht senkrecht mittig in seiner Zeile.

## Seitenleiste, 224 breit, volle Höhe

| Teil | Position und Größe | Aussehen |
|---|---|---|
| App-Icon | 20 / 16, 22 × 22 | Radius 5 |
| App-Name | ab x 50 | halbfett, Grundgröße |
| Menüpunkte | x 12, Breite 199, Höhe 32, bei y 52, 86, 120, 154 | Radius 6, Icon bei x 22, Text bei x 50 |
| Abschnittstitel | x 22, y 206 | klein, gedämpft |
| Abschnittszeilen | x 12, Höhe 26, bei y 227, 253, 279 | Punkt 8 bei x 22, Name bei x 42 in `text_primary`, Zahl rechtsbündig bei x 201, gedämpft |
| Hauptaktion | x 12, Breite 199, Höhe 32 | oberster Teil des unteren Blocks |
| Design-Wahl | gleiche Breite, Höhe 30 | Text „Design: Schiefer“, rechts ein kleines gefülltes Dreieck |
| Einklappen | gleiche Breite, Höhe 30, endet 16 über dem Fensterrand | wie ein Menüpunkt, doppelter Winkel als Icon |

Die letzten drei bilden unten einen Block mit Abständen von 8. Der freie Platz liegt zwischen Abschnitten und Block.
Rechts schließt eine 1-px-Linie in `card_border` die Seitenleiste ab.

**Eingeklappt, 64 breit:** Icons bleiben an derselben Stelle, die aktive Zeile ist 39 breit. Die Hauptaktion ist ein
gefüllter Knopf mit „+“. Name, Abschnitte und Design-Wahl fehlen, das Einklapp-Icon ist gespiegelt.

## Kopfleiste, 47 hoch samt Linie

Suchfeld bei 256 / 8, 260 × 30. Rechts, bis x 1256: Status wie „● Ungespeicherte Änderungen“ in `warn`, 8 px
Abstand, dann der Standardknopf „Speichern“, Höhe 30. Die Fläche ist dieselbe wie beim Inhalt.

## Seitenkopf

Seitentitel bei 256 / 73, Zeilenhöhe 30. Tabs oder Knöpfe enden mit den Karten bei x 1248. Ein Tab ist 29 hoch, mit
4 px an jeder Seite und 8 px bis zum nächsten. Die 2-px-Unterstreichung sitzt an der Unterkante, 2 px eingerückt. Die
erste Karte beginnt bei y 115.

## Übersicht

- **Kennzahlen:** drei Karten mit 320 × 124 bei x 256, 592 und 928. Darin, ab Kartenoberkante: Bezeichnung bei 15,
  Zahl bei 33 mit Zeilenhöhe 34, Balken bei 69 mit Höhe 6, Erklärung bei 79, Vergleich bei 95. Ohne Balken rücken
  Erklärung und Vergleich auf 67 und 83. Der Vergleich beginnt mit ▲ oder ▼ oder sagt „unverändert“.
  Mit Balken ragt die letzte Zeile 2 px in den unteren Innenabstand. Dort nicht abschneiden.
- **Diagrammkarte:** bei y 255, 992 × 258. Titel und Legende in einer Zeile: Quadrate von 12 mit Radius 3, gedämpfter
  Text, 22 px vor jedem Eintrag, 8 px zwischen Quadrat und Text. Darunter die Zeichnung, 200 hoch: Achsenzahlen rechtsbündig in den ersten 42 px, Fläche ab 52 px, unten 28 px
  für die Tage. Vier oder fünf Gitterlinien. Balken 24 breit, mittig in gleich breiten Feldern.
- **Hinweiskarte:** bei y 529. Jeder Hinweis ist 20 hoch mit 4 px darunter, auch nach dem letzten: Zeichen 20 × 20, 8 px Abstand, Text in derselben
  Farbe. Fehler: gefüllter Kreis mit Radius 8, Warnung: gefülltes Dreieck, beide mit Ausrufezeichen in `card_bg`.

## Listenseite

Eine Karte mit Titel, darunter die Tabelle über die volle Innenbreite mit 8 px Einzug an beiden Enden. Kopfzeile 31,
Zeilen 38. Textspalten linksbündig, Zahlen und ihre Köpfe rechtsbündig. Zustände wie „vorrätig“, „knapp“ und „fehlt“
sind farbiger Text ohne Fläche. Eine zweite Karte zeigt den leeren Zustand: gedämpfter Satz in der Mitte, 8 px
darunter ein Standardknopf, darüber und darunter 32 px Luft.

## Einstellungen

Eine Karte je Thema. Zeilen von 30 mit Abstand 8: Beschriftung links, Bedienelement 262 weiter rechts. Auswahllisten
sind 180 breit, Textfelder 260, Zahlenfelder 115. Hinweis, Einheit oder Wert folgt nach 8 px. Ein Schieberegler ist
260 breit, mit rundem Griff von 16 in `card_bg` und 2,5 px Ring in `accent_text`, links davon ist er gefüllt.
Die Schiene ist an beiden Enden 9 px eingerückt.

## Dialog

Mittig im Fenster, mindestens 400 breit, Innenabstand 14. Titel mit Zeilenhöhe 27, 6 px Abstand, Satz, kleine
gedämpfte Zeile, 12 px Abstand, unten links Knöpfe mit Höhe 30 und Abstand 8. Beim Löschen: „Löschen“ in Rot, dann
„Abbrechen“.

**Formular im Dialog:** Beschriftung am linken Innenrand, die Felder beginnen 110 weiter rechts. Braucht eine
Beschriftung mehr Platz, rücken alle Felder gemeinsam nach rechts, bis nach der längsten 12 px frei bleiben. Zeilen
mit Höhe 30 und Abstand 8, Feldbreiten wie auf der Einstellungsseite. 10 px unter dem Titel, 16 px über den Knöpfen.

Alles hinter dem Dialog ist gleichmäßig abgedunkelt. Weicher Schatten 0 / 4 / 16.

## Kleine Teile

- **Chip:** Höhe 30, Radius 6. **Plakette:** Höhe 20, kleiner Text, Radius 4, `subtle_bg`, kein Rahmen.
- **Optionsfeld und Kästchen:** 16 mit 1 px Rahmen in `text_muted`, Text 6 px rechts. Eingeschaltet: Rahmen, Punkt von
  8 oder Haken in `accent_text`. Das Kästchen hat Radius 4.
- **Bildlaufleiste:** 8 breit am rechten Rand des Bereichs, innerhalb des Innenabstands, damit der Inhalt nie schmaler
  wird. Nur der Griff ist sichtbar, in `bar_fill` mit Radius 4, ohne Schiene und Pfeile.
- **Tooltip:** `card_bg` mit Linie in `card_border`, weicher Schatten 0 / 2 / 10.
- **Vorschlag:** Höhe 37, Innenabstand 12, das Wort „Vorschlag“ halbfett in `good`, dann der Text.

## Kleinstes Fenster, 860 × 560

Alles behält seine Größe, nur der Inhalt wird schmaler und scrollt. Mit offener Seitenleiste stehen die Kennzahlen in
zwei Spalten, eingeklappt in drei. Reicht die Höhe nicht, verschwinden zuerst Abschnittszeilen. Der Block unten in der
Seitenleiste bleibt immer sichtbar.

## Gesamteindruck

Ruhig und flach. Große Flächen in zwei oder drei nahen Tönen, dünne Linien statt Schatten, eine sparsam eingesetzte
Akzentfarbe: Tab-Unterstreichung, Fokus, Schieberegler, gewählter Chip. Die einzige große Farbfläche ist die
Hauptaktion. Farbiger Text steht nur für Zustände.
