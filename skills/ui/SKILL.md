---
name: ui
description: Gibt Desktop-Programmen ein festes, immer gleiches Aussehen (Fensteraufbau, Farben, Schriftgrößen, Bausteine), unabhängig von Programmiersprache und UI-Baukasten. Benutzen, wenn ein Desktop-Programm oder Tool mit Fenster neu gebaut wird, wenn eine Seite, ein Dialog oder eine Einstellung in einem Programm mit diesem Aussehen dazukommt, oder wenn eine Oberfläche vereinheitlicht oder geprüft werden soll, auch wenn app-look nicht genannt wird. Use when building, extending or reviewing the UI of a desktop app or windowed tool in any language. Nicht für Webseiten, Handy-Apps, Konsolenprogramme oder Projekte mit eigenem Designsystem.
---

# app-look

Jedes Programm mit diesem Skill sieht gleich aus. Verschieden sind nur Name, Icon, Menüpunkte,
Inhalte und Funktionen. Wer zwei dieser Programme nebeneinander öffnet, soll sie für Teile
derselben Reihe halten.

## Quellen

- `design.json`: verbindliche Farben und Maße. Werte dort nachschlagen, nie schätzen oder aus dem
  Gedächtnis nehmen.
- `muster.html`: verbindliches Aussehen. Bei Widerspruch zu einem Text gilt für Werte `design.json`,
  für alles andere die Musterseite.
- `references/bausteine.md`: vor dem Bau der Oberfläche lesen.
- `references/pruefung.md`: lesen, wenn ein bestehendes Programm geprüft oder angeglichen wird.
- `references/technik.md`: nur lesen, wenn egui, Slint oder HTML benutzt wird.

## Technik

Die Technik gehört nicht zum Design. Es gilt, was der Nutzer nennt oder das Projekt schon benutzt.
Ist beides offen, eine passende wählen und in einem Satz begründen. Kann ein Baukasten einen Baustein
nicht wie im Muster darstellen, den Baustein selbst zeichnen. Bleibt ein Unterschied, ihn nennen.

## Neues Programm oder neue Seite

1. Menüpunkte, Hauptaktion und Inhalte aus der Aufgabe ableiten. Hat das Projekt schon ein eigenes,
   anderes Design, vor dem Ersetzen fragen.
2. `design.json` an **einer** Stelle im Code abbilden, mit denselben Rollennamen. Danach stehen
   nirgends sonst Farbwerte oder Schriftgrößen.
3. Zuerst den Rahmen bauen (Seitenleiste, Kopfleiste, Inhalt, Design-Wahl), dann die Seiten aus den
   Bausteinen.
4. Das Programm starten und in Graphit, Schiefer und Hell ansehen, dazu einmal im kleinsten Fenster
   und mit eingeklappter Seitenleiste. Mit derselben Ansicht der Musterseite vergleichen, etwa
   `muster.html#schiefer/einstellungen`. Abweichungen beheben.
5. Erst dann „fertig“ melden. Lässt sich das Programm nicht starten oder ansehen, genau das sagen.

## Feste Regeln

1. **Drei Designs:** Graphit, Schiefer, Hell, dazu „System“ (dunkel: Graphit, hell: Hell) als
   Vorgabe beim ersten Start. Die Wahl wirkt sofort und bleibt gespeichert. Die Titelleiste des
   Fensters wird passend hell oder dunkel.
2. **Keine Farbe je Programm.** Auch auf Wunsch nach „etwas Eigenem“ zuerst auf Name und Icon
   verweisen. Besteht der Nutzer darauf, gilt sein Wort.
3. **Der Rahmen bleibt**, auch bei einem Programm mit nur einer Seite: Seitenleiste mit dieser Seite
   und „Einstellungen“.
4. **Höchstens eine Hauptaktion je Bereich:** eine unten in der Seitenleiste, eine im Seitenkopf,
   eine im Dialog. Alles andere ist ein Standardknopf.
5. **Rot gefüllt** ist nur, was etwas endgültig löscht oder abbricht.
6. **Farbe trägt nie allein die Bedeutung.** Immer Text, Zeichen oder Form dazu.
7. **Datenfarben** nur für Daten, in fester Reihenfolge, je Gruppe überall dieselbe Farbe.
8. **Tastatur:** Alles ist erreichbar, der Fokus sichtbar. Strg+S speichert (macOS: Cmd+S), Enter
   bestätigt einzeilige Felder, Esc bricht Dialoge ab.
9. **Nichts springt:** Hover, Fokus und Meldungen ändern keine Größen.
10. **Keine Verzierung:** keine Verläufe, Emojis, Schatten auf Karten oder Animationen zum Schmuck.
