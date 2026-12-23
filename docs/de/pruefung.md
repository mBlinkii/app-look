# Bestehendes Programm prüfen

Prüfen ändert nichts. Erst berichten, dann auf das Ja warten.

1. Finden, wo Farben, Größen und Bausteine festgelegt sind. Mit `design.json` vergleichen.
2. Im übrigen Code nach festen Farbwerten und Schriftgrößen suchen, die daran vorbeigehen.
3. Das Programm starten und jede Seite in jedem angebotenen Design mit `aufbau.md` vergleichen. Dabei nur
   mit Beispieldaten arbeiten. Bilder mit echten Daten nicht speichern oder weitergeben.
   Weniger Designs oder eine eigene Akzentfarbe sind erlaubt, siehe „Designs und Akzentfarbe“ in
   `bausteine.md`. Dort nur den Kontrast prüfen.
4. Rahmen, Zustände (Hover, Fokus, gesperrt, leer, Fehler), Tastatur und Texte gegen `bausteine.md`
   durchgehen.

## Bericht

Eine Tabelle, das Auffälligste zuerst:

| Stelle | Ist | Soll | Wirkung |
|---|---|---|---|
| Hell, gedämpfter Text | `#888888` | `text_muted` `#63635C` | schlecht lesbar |

Danach in einem Satz, was schon passt, und was nicht geprüft werden konnte. Absichtliche
Besonderheiten des Programms als Frage aufführen, nicht als Fehler. Zum Schluss fragen, was
angeglichen werden soll.

Beim Angleichen zuerst die zentrale Stelle für Farben und Größen, dann den Rahmen, dann die Bausteine.
Funktionen und gespeicherte Daten bleiben unverändert.
