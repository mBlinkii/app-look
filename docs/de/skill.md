# app-look (deutsche Fassung)

> Übersetzung zum Nachlesen. Claude benutzt die englische Fassung in `plugin/skills/ui/`.

Jedes Programm mit diesem Skill sieht gleich aus. Verschieden sind nur Name, Icon, Menüpunkte,
Inhalte, Funktionen sowie die gewählten Designs und die Akzentfarbe. Wer zwei dieser Programme nebeneinander öffnet, soll sie für Teile
derselben Reihe halten.

## Quellen

- `design.json`: verbindliche Farben und Maße. Werte dort nachschlagen, nie schätzen oder aus dem
  Gedächtnis nehmen.
- `aufbau.md`: verbindliches Aussehen des fertigen Fensters mit Positionen. Vor dem Bau der Oberfläche lesen.
  Bei Widerspruch gilt für Werte `design.json`.
- `bausteine.md`: vor dem Bau der Oberfläche lesen.
- `pruefung.md`: lesen, wenn ein bestehendes Programm geprüft oder angeglichen wird.
- `technik.md`: nur lesen, wenn egui, Slint oder HTML benutzt wird.

## Technik

Die Technik gehört nicht zum Design. Es gilt, was der Nutzer nennt oder das Projekt schon benutzt.
Ist beides offen, eine passende wählen und in einem Satz begründen. Kann ein Baukasten einen Baustein
nicht wie im Muster darstellen, den Baustein selbst zeichnen. Bleibt ein Unterschied, ihn nennen.

## Zwei Fragen bei einem neuen Programm

Beide zusammen stellen, einmal, auch wenn ein anderer Skill die Planung leitet. Die Antwort abwarten und erst dann
die erste Skizze zeigen, damit sie schon dazu passt:

1. **Designs:** alle drei zum Umschalten (Standard), zwei davon oder nur eins? Graphit (dunkel, neutral), Schiefer
   (dunkel, bläulich) und Hell nennen, in der Sprache des Nutzers wie unter `name` in `design.json`. Wenn nicht alle drei, fragen, welche.
2. **Akzentfarbe:** der Standard jedes Designs, oder Blau, Türkis, Violett oder eine eigene Farbe? Je Design ist
   auch eine andere Farbe möglich.

Weglassen, was der Nutzer schon beantwortet hat. Überlässt er es Claude oder kann er nicht gefragt werden, gilt der
Standard, mit kurzem Hinweis. Bei einer neuen Seite in einem bestehenden Programm nicht fragen, sondern beibehalten,
was das Programm hat. Wie die Antworten umgesetzt werden, steht unter „Designs und Akzentfarbe“ in `bausteine.md`.

## Neues Programm oder neue Seite

1. Menüpunkte, Hauptaktion und Inhalte aus der Aufgabe ableiten. Hat das Projekt schon ein eigenes,
   anderes Design, vor dem Ersetzen fragen. Schon jede Skizze und jeder Plan zeigt diesen Rahmen, auch wenn
   ein anderer Skill die Planung leitet.
2. `design.json` an **einer** Stelle im Code abbilden, mit denselben Rollennamen. Danach stehen
   nirgends sonst Farbwerte oder Schriftgrößen.
3. Zuerst den Rahmen bauen (Seitenleiste, Kopfleiste, Inhalt, bei mehr als einem Design die Design-Wahl), dann die Seiten aus den
   Bausteinen.
4. Das Programm starten und in jedem gewählten Design ansehen, dazu einmal im kleinsten Fenster
   und mit eingeklappter Seitenleiste. Positionen und Farben in eigenen
   Bildschirmfotos messen, mit `aufbau.md` und `design.json` vergleichen, Abweichungen beheben.
5. Erst dann „fertig“ melden. Lässt sich das Programm nicht starten oder ansehen, genau das sagen.

## Feste Regeln

1. **Nur die gewählten Designs** aus Graphit, Schiefer und Hell. Mit einem dunklen und dem hellen gibt es
   auch „System“, die Vorgabe beim ersten Start. Ein Wechsel wirkt sofort und bleibt gespeichert. Die Titelleiste des
   Fensters wird passend hell oder dunkel.
2. **Eigene Farben nur als Akzent:** Flächen, Texte und Zustandsfarben bleiben wie in `design.json`. Besteht der
   Nutzer auf mehr, gilt sein Wort.
3. **Der Rahmen bleibt**, auch bei einem Programm mit nur einer Seite: Seitenleiste mit dieser Seite
   und „Einstellungen“.
4. **Höchstens eine Hauptaktion je Bereich:** Die Hauptaktion des Programms, etwa einen Eintrag anlegen, steht immer
   unten in der Seitenleiste. Der Seitenkopf darf eine andere haben, die allein zu dieser Seite gehört, ein
   Dialog hat seine eigene. Alles andere ist ein Standardknopf.
5. **Rot gefüllt** ist nur, was etwas endgültig löscht oder abbricht.
6. **Farbe trägt nie allein die Bedeutung.** Immer Text, Zeichen oder Form dazu.
7. **Datenfarben** nur für Daten, in fester Reihenfolge, je Gruppe überall dieselbe Farbe.
8. **Tastatur:** Alles ist erreichbar, der Fokus sichtbar. Strg+S speichert (macOS: Cmd+S), Enter
   bestätigt einzeilige Felder, Esc bricht Dialoge ab.
9. **Nichts springt:** Hover, Fokus und Meldungen ändern keine Größen.
10. **Keine Verzierung:** keine Verläufe, Emojis, Schatten auf Karten oder Animationen zum Schmuck.
