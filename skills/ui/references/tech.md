# Notes per technology (optional)

Pitfalls only, not requirements. The goals are the same for any other toolkit: roles in one place, own drawing
instead of foreign default looks, a matching title bar.

## All

- Sizes are logical pixels. System scaling comes on top.
- Font: Segoe UI on Windows, otherwise the system font. Do not ship Segoe UI.
- Windows: the title bar turns dark through `DwmSetWindowAttribute` with attribute 20
  (`DWMWA_USE_IMMERSIVE_DARK_MODE`). Set it before the first frame, or it flashes light.

## egui

- Map the roles to `Visuals`: `panel_fill`, `window_fill`, `widgets.*`, `selection`. Set `expansion` to 0 so
  nothing grows on hover.
- Use whole-pixel borders. At 1.5 px a text field jumps when clicked.
- Semibold needs its own font family. If the font file is missing, fall back to the built-in one.
- Draw sidebar, menu items, tabs and sliders yourself.
- Place content in a fixed rectangle with `new_child`. `scope_builder` moves the cursor of the outer `Ui`, and the
  next card slides over the current one.
- Set `animation_time` to 0, otherwise dialogs fade in.
- After a change in Windows settings, winit resets the title bar to the system design. With a fixed design, set
  it again afterwards.

## Slint

- Define the roles as `export global Theme` and set them from the program when the design changes. Also switch
  `Palette.color-scheme` so standard elements follow.
- `ComboBox`, `LineEdit` and similar have their own look. Where it differs from the reference, build your own
  components.
- The note on winit under egui applies here too.
- Depending on the chosen license, Slint requires a visible notice. Put it in the settings or, small, at the end
  of the sidebar.

## HTML (such as Tauri or Electron)

- Define the roles as CSS variables per design. The reference page shows one way to do it and may serve as a
  starting point, without its sample content.
- Check scroll bars and drop-down lists, which otherwise follow the browser. Set `color-scheme`.
- Turn off text selection on buttons and menu items so it feels like an app.
