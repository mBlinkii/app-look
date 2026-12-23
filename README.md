# app-look

**English** · [Deutsch](README.de.md)

A Claude Code plugin that gives desktop apps one consistent look. Content and features differ, the design does
not. It works with any programming language and UI toolkit.

![Sample app Plants in the Slate design](docs/images/overview-slate.png)

| Graphite | Light |
|---|---|
| ![Overview in Graphite](docs/images/overview-graphite.png) | ![Overview in Light](docs/images/overview-light.png) |
| ![Dialog in Graphite](docs/images/dialog-graphite.png) | ![Settings in Light](docs/images/settings-light.png) |

The pictures show [Plants](examples/plants), a small sample app built with this skill. All data in it is made up.

## Install

In Claude Code:

```
/plugin marketplace add mBlinkii/app-look
/plugin install app-look@app-look
```

## Use

- **New app:** "Use app-look to build me an app for my plants."
- **Review:** "Check whether this interface matches app-look."
- **Directly:** `/app-look:ui`

You choose the technology, or Claude picks one that fits.

## What is always the same

- window layout with sidebar, top bar and cards
- text sizes, spacing, buttons, fields, tables, charts and dialogs
- readable contrast, visible keyboard focus and short, clear texts

Name, icon, menu items, content and features are up to each app.

## What you choose

For a new app Claude asks two questions:

- **Designs:** Graphite, Slate and Light to switch between, only two of them, or just one
- **Accent color:** the standard, Blue, Teal, Violet or a color of your own

## What is inside

| File | Purpose |
|---|---|
| [`plugin/skills/ui/SKILL.md`](plugin/skills/ui/SKILL.md) | workflow and fixed rules |
| [`plugin/skills/ui/design.json`](plugin/skills/ui/design.json) | all colors and sizes, machine-readable |
| [`docs/reference.html`](docs/reference.html) | reference page with every component, open it in a browser |
| [`plugin/skills/ui/references/`](plugin/skills/ui/references) | layout, components, reviewing, optional notes on egui, Slint and HTML |
| [`examples/plants/`](examples/plants) | sample app |
| [`docs/de/`](docs/de) | German translation of the skill |

## Change the design

Edit `plugin/skills/ui/design.json` or `tools/reference.template.html`, then run `node tools/build.mjs`. It rebuilds the
reference page and checks that all colors are readable. If sizes change, adjust `references/layout.md` too. The sample app has its own copy of the colors; `cargo test`
reports any difference.

Font files are not included. Apps use the font of the system.

## License

MIT, see [`LICENSE`](LICENSE).
