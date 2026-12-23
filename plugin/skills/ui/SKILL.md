---
name: ui
description: Gives desktop apps one fixed, always identical look (window layout, colors, text sizes, components), independent of programming language and UI toolkit. Use when a desktop app or windowed tool is planned, sketched or built from scratch, already before the first mockup or design proposal, when a page, dialog or setting is added to an app with this look, or when an app's interface should be unified or reviewed, even if app-look is not mentioned. Not for websites, mobile apps, console programs or projects with their own design system. Auf Deutsch - Einheitliches Aussehen für Desktop-Programme; benutzen, wenn ein Programm oder Tool mit Fenster geplant, skizziert, gebaut, erweitert, vereinheitlicht oder seine Oberfläche geprüft werden soll.
---

# app-look

Every app built with this skill looks the same. Only name, icon, menu items, content, features
and the chosen designs and accent color differ. Someone who opens two of these apps side by side should take them for parts of one series.

Talk to the user in their language.

## Sources

- `design.json`: binding colors and sizes. Look values up there, never estimate or recall them.
- `references/layout.md`: binding look of the finished window with positions. Read before building the
  interface. If it contradicts `design.json`, `design.json` wins for values.
- `references/components.md`: read before building the interface.
- `references/review.md`: read when an existing app is reviewed or aligned.
- `references/tech.md`: read only when using egui, Slint or HTML.

## Technology

Technology is not part of the design. Use what the user names or what the project already uses. If both
are open, pick something suitable and give the reason in one sentence. If a toolkit cannot show a
component as described, draw it yourself. If a difference remains, say so.

## Two questions for a new app

Ask both together, once, even when another skill leads the planning. Wait for the answer before showing the first
sketch, so that the sketch already fits it:

1. **Designs:** all three to switch between (standard), two of them, or just one? Name Graphite (dark, neutral),
   Slate (dark, bluish) and Light, in the user's language as listed under `name` in `design.json`.
   If not all three, ask which.
2. **Accent color:** the standard of each design, or Blue, Teal, Violet or a color of their own? Different colors
   per design are possible.

Skip what the user has already answered. If they leave it to you or cannot be asked, take the standard and say so.
For a new page in an existing app do not ask, keep what the app has. How to apply the answers is described under
"Designs and accent color" in `references/components.md`.

## New app or new page

1. Derive menu items, primary action and content from the task. If the project already has a different
   design of its own, ask before replacing it. Every sketch, mockup or plan already shows this frame, even
   when another skill leads the planning.
2. Map `design.json` in **one** place in the code, using the same role names. After that, no color or
   text size appears anywhere else.
3. Build the frame first (sidebar, top bar, content, design picker if there is more than one design), then the pages from the components.
4. Run the app and look at it in every chosen design, plus once in the smallest window and once
   with the sidebar collapsed. Measure positions and colors in your own screenshots,
   compare with `layout.md` and `design.json`, and fix deviations.
5. Only then report it as done. If the app cannot be run or viewed, say exactly that.

## Fixed rules

1. **Only the chosen designs** out of Graphite, Slate and Light. With a dark and a light one there is also
   "System", the default on first start. Switching applies at once and is saved. The window's title bar turns dark or light
   to match.
2. **Own colors only as accent:** surfaces, text and state colors stay as in `design.json`. If the user insists
   on more, their word counts.
3. **The frame stays**, even for an app with a single page: a sidebar with that page and "Settings".
4. **At most one primary action per area:** the app's main action, such as creating an entry, is always at the bottom
   of the sidebar. The page header may have a different one that belongs to that page alone, a dialog has one of
   its own. Everything else is a default button.
5. **Filled red** is only for what deletes or aborts something for good.
6. **Color never carries meaning alone.** Always add text, a sign or a shape.
7. **Data colors** are only for data, in the fixed order, with the same color per group everywhere.
8. **Keyboard:** everything is reachable and focus is visible. Ctrl+S saves (macOS: Cmd+S), Enter confirms
   single-line fields, Esc cancels dialogs.
9. **Nothing jumps:** hover, focus and messages do not change sizes.
10. **No ornament:** no gradients, emojis, shadows on cards or decorative animation.
