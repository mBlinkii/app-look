---
name: ui
description: Gives desktop apps one fixed, always identical look (window layout, colors, text sizes, components), independent of programming language and UI toolkit. Use when a desktop app or windowed tool is built from scratch, when a page, dialog or setting is added to an app with this look, or when an app's interface should be unified or reviewed, even if app-look is not mentioned. Not for websites, mobile apps, console programs or projects with their own design system. Auf Deutsch - Einheitliches Aussehen für Desktop-Programme; benutzen, wenn ein Programm oder Tool mit Fenster gebaut, erweitert, vereinheitlicht oder seine Oberfläche geprüft werden soll.
---

# app-look

Every app built with this skill looks the same. Only name, icon, menu items, content and features
differ. Someone who opens two of these apps side by side should take them for parts of one series.

Talk to the user in their language.

## Sources

- `design.json`: binding colors and sizes. Look values up there, never estimate or recall them.
- The pictures folder next to this file: binding look. It shows the reference page in each design (graphite,
  slate, light) with the pages overview, items, components and settings; file names are design, hyphen, page.
  Two more show a dialog and the smallest window with the sidebar collapsed, both in slate. View the slate
  overview and the slate components before building. If a picture contradicts a text, `design.json` wins for
  values and the picture wins for everything else.
- `references/components.md`: read before building the interface.
- `references/review.md`: read when an existing app is reviewed or aligned.
- `references/tech.md`: read only when using egui, Slint or HTML.

## Technology

Technology is not part of the design. Use what the user names or what the project already uses. If both
are open, pick something suitable and give the reason in one sentence. If a toolkit cannot show a
component as in the reference, draw it yourself. If a difference remains, say so.

## New app or new page

1. Derive menu items, primary action and content from the task. If the project already has a different
   design of its own, ask before replacing it.
2. Map `design.json` in **one** place in the code, using the same role names. After that, no color or
   text size appears anywhere else.
3. Build the frame first (sidebar, top bar, content, design picker), then the pages from the components.
4. Run the app and look at it in Graphite, Slate and Light, plus once in the smallest window and once
   with the sidebar collapsed. Compare with the picture of the same view and fix
   deviations.
5. Only then report it as done. If the app cannot be run or viewed, say exactly that.

## Fixed rules

1. **Three designs:** Graphite, Slate, Light, plus "System" (dark: Graphite, light: Light) as the default
   on first start. The choice applies at once and is saved. The window's title bar turns dark or light
   to match.
2. **No color per app.** If the user wants "something of its own", point to name and icon first. If they
   insist, their word counts.
3. **The frame stays**, even for an app with a single page: a sidebar with that page and "Settings".
4. **At most one primary action per area:** one at the bottom of the sidebar, one in the page header, one
   in a dialog. Everything else is a default button.
5. **Filled red** is only for what deletes or aborts something for good.
6. **Color never carries meaning alone.** Always add text, a sign or a shape.
7. **Data colors** are only for data, in the fixed order, with the same color per group everywhere.
8. **Keyboard:** everything is reachable and focus is visible. Ctrl+S saves (macOS: Cmd+S), Enter confirms
   single-line fields, Esc cancels dialogs.
9. **Nothing jumps:** hover, focus and messages do not change sizes.
10. **No ornament:** no gradients, emojis, shadows on cards or decorative animation.
