# Hinweise je Technik (Zusatz)

Nur Stolperstellen, keine Vorgabe. Bei anderen Baukästen gelten dieselben Ziele: Rollen an einer
Stelle, eigene Zeichnung statt fremder Standardoptik, passende Titelleiste.

## Alle

- Maße sind logische Pixel. Die Skalierung des Systems kommt dazu.
- Schrift: Segoe UI unter Windows, sonst die Schrift des Systems. Segoe UI nicht mitliefern.
- Windows: Die Titelleiste wird über `DwmSetWindowAttribute` mit Attribut 20
  (`DWMWA_USE_IMMERSIVE_DARK_MODE`) dunkel. Schon vor dem ersten Bild setzen, sonst blitzt sie hell auf.

## egui

- Rollen in `Visuals` übertragen: `panel_fill`, `window_fill`, `widgets.*`, `selection`. `expansion`
  auf 0, damit beim Hover nichts wächst.
- Linien in ganzen Pixeln. Bei 1,5 px springt ein Textfeld beim Hineinklicken.
- Halbfett braucht eine eigene Schriftfamilie. Fehlt die Schriftdatei, auf die eingebaute zurückfallen.
- Seitenleiste, Menüpunkte, Reiter und Schieber selbst zeichnen.
- Inhalte in einem festen Rechteck mit `new_child` anlegen. `scope_builder` verschiebt die Zeichenposition
  der äußeren `Ui`, dann rutscht die nächste Karte über die aktuelle.
- `animation_time` auf 0 setzen, sonst blenden Dialoge ein.
- winit setzt die Titelleiste nach einer Änderung der Windows-Einstellungen auf das Systemdesign zurück.
  Bei fest gewähltem Design danach erneut setzen.

## Slint

- Rollen als `export global Theme` anlegen und beim Wechsel aus dem Programm setzen. Zusätzlich
  `Palette.color-scheme` umstellen, damit Standardelemente mitziehen.
- `ComboBox`, `LineEdit` und ähnliche haben eine eigene Optik. Wo sie vom Muster abweicht, eigene
  Komponenten bauen.
- Der Hinweis zu winit unter egui gilt auch hier.
- Je nach gewählter Lizenz verlangt Slint einen sichtbaren Hinweis. Er gehört in die Einstellungen oder
  klein ans Ende der Seitenleiste.

## HTML (etwa Tauri oder Electron)

- Rollen als CSS-Variablen je Design. Die Musterseite zeigt eine mögliche Umsetzung und darf als
  Ausgangspunkt dienen, ohne ihre Beispielinhalte.
- Eigene Scrollleisten und Auswahllisten prüfen, sie folgen sonst dem Browser. `color-scheme` setzen.
- Textauswahl auf Knöpfen und Menüpunkten abschalten, damit es sich wie ein Programm anfühlt.
