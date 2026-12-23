# Components

Names in `code style` are roles from `design.json`. Sizes are listed there, behavior is described here.

## Frame

```
┌────────────┬──────────────────────────────┐
│ Icon Name  │ Search*      Status  Action* │  Top bar
│ Menu items ├──────────────────────────────┤
│            │ Page title     Tabs/Buttons* │  Page header
│ Section*   │ Metrics*                     │
│            │ Cards                        │
│ Primary    │                              │
│ Design     │                              │
│ Collapse   │                              │
└────────────┴──────────────────────────────┘
* only if the app needs it
```

- **Sidebar:** surface `sidebar_bg`, a `card_border` line on the right. "Settings" is always the last menu
  item. If there is no sensible primary action, its place stays empty.
- **Menu item:** normal `text_muted`, hover `nav_hover_bg`, active `nav_active_bg` with `text_primary`.
- **Collapsed:** icons only, with tooltips; the primary action becomes "+" or a fitting sign. Sections and
  the design picker disappear. The state is saved.
- **Section:** a short list with color dot, name and number. It is the first to go when height is short.
- **Top bar:** search or status on the left, save state and action on the right. If the app has none of
  these on any page, leave the bar out. If at least one page needs it, it stays on all pages, empty where there is
  nothing to show, so that nothing jumps when the page changes. If it saves automatically, there is no "Save" button.
- **Content:** scrolls vertically while sidebar and top bar stay in place. No horizontal scrolling except in
  wide tables and logs.
- **Status line at the bottom:** only while a task is running or a message is pending.

## Designs and accent color

| Chosen | Picker in sidebar and settings | On first start |
|---|---|---|
| all three | System, Graphite, Slate, Light | System (dark: Graphite, light: Light) |
| one dark and Light | System and these two | System (dark: the chosen dark one) |
| Graphite and Slate | these two, no "System" | Graphite |
| only one | none, the primary action moves down to 8 px above "Collapse" | this one |

Designs that were not chosen do not appear in the code. The title bar always matches the design shown.

**Accent color:** with the standard, all colors stay as listed under `designs`. A chosen accent replaces exactly four
roles in every design it applies to: `accent_text`, `primary_bg`, `primary_hover_bg` and `primary_fg`. So the primary
button takes the color too. Values for Blue, Teal and Violet are listed under `accents`, with `dark` for Graphite and
Slate and `light` for Light.

For a color of the user's own, derive the four values per design. Keep the hue and change only the lightness, as
little as possible:

- `accent_text`: contrast of at least 4.5 on `app_bg`, `sidebar_bg`, `card_bg`, `subtle_bg`, `nav_hover_bg` and
  `nav_active_bg`.
- `primary_bg`: at least 3 on the same surfaces. `primary_hover_bg` a little lighter in dark designs, a little darker
  in Light.
- `primary_fg`: almost black or white, at least 4.5 on both button colors.

Calculate the contrast, do not judge by eye, and tell the user if the color had to be adjusted. If the color is a red,
say that it is easily confused with deleting and errors, and suggest another one.

## Icons

Simple lines in the text color, 18 px, 1.7 px stroke, round shapes with small radii, no fill except dots and
bars. Always drawn or SVG, no emojis and no icon fonts.

Recurring icons on an 18 × 18 grid. Draw others in the same manner.

```
Overview   four rounded squares 5.5 × 5.5, radius 1.5, at 1.8/1.8  10.7/1.8  1.8/10.7  10.7/10.7
List       lines M5.4 3.6h11.7 M5.4 9h11.7 M5.4 14.4h11.7, dots of radius 1.6 at x 1.8
Statistics base line M1 17h16, filled bars 2.9 wide, radius 1, at x 2.7  7.6  12.4
Settings   lines M1 2.7h9 M14.4 2.7H17 M1 9h2.2 M7.6 9H17 M1 15.3h7.2 M12.6 15.3H17,
           circles of radius 2.2 at 12.2/2.7  5.4/9  10.4/15.3
Collapse   M9 3L3 9l6 6 M15 3L9 9l6 6, mirrored for expand
```

## Surfaces

- **Card:** `card_bg`, border `card_border`, semibold title. Cards never sit inside cards.
- **Metric:** label, large number with unit, optional bar, one line of explanation, one muted line of
  comparison. All metrics in a row have the same height.
- **Bar:** track `bar_track`, fill `bar_fill`. `good`, `warn` or `bad` only for a real judgement.

## Controls

| Element | Normal | Hover | Focus |
|---|---|---|---|
| Default button | `subtle_bg`, border `text_muted` | `card_border`, border `text_primary` | border `accent_text`, 2 px |
| Primary | `primary_bg`, text `primary_fg`, semibold | `primary_hover_bg` | same, with a 2 px gap |
| Danger | `danger_bg`, text `danger_fg`, semibold | `danger_hover_bg` | same, with a 2 px gap |
| Quiet button | transparent, text `text_muted` | `nav_hover_bg` | border `accent_text`, 2 px |
| Text field | `app_bg`, border `text_muted` | border `text_primary` | border `accent_text`, 2 px |

- **Pressed:** default button with `nav_active_bg` and border `accent_text`, all others as on hover.
- **Disabled:** half opacity. A tooltip gives the reason if it is not obvious.
- **Tab:** text only. Active is semibold with an `accent_text` underline.
- **Chip:** selected with border `accent_text` on `nav_active_bg`.
- **Slider:** for fixed steps. The value stands next to it in semibold, arrow keys move one step.
- **Form:** label on the left in a fixed column, field on the right. Example or unit follows in muted text.
  Errors appear in red in the same place, with border `bad` on the field.

## Tables and lists

Muted column heads, `card_border` row lines, no vertical lines. Numbers are right-aligned with equal-width
digits. Rows use `nav_hover_bg` on hover. Missing values are shown as "–".

## Charts

Horizontal grid lines `card_border`, small muted axis text. Bars are at most 24 px wide and rounded only at the
top, with a 2 px gap between stacked parts. A single line uses `accent_text` with a soft area. From two series
on there is always a legend. Values appear in a tooltip.

## Dialogs and feedback

- **Dialog:** centered over the dimmed window. Title, one or two sentences, buttons at the bottom left: the
  action first, "Cancel" last.
- **Delete:** the title asks ("Delete item?"), the text names the thing, the red button says "Delete" and not
  "Yes". If it cannot be undone, the dialog says so.
- **Error:** red circle with an exclamation mark. **Warning:** yellow triangle. Text in the same color.
- **Suggestion:** surface mixed from `good` and `card_bg`, border `good`.
- **Empty:** a muted sentence ("No items yet"), below it the button that changes that.
- **Loading:** keep the content and name the task instead of clearing the page.
- **Tooltip:** semibold title, details as pairs, and last, muted, what a click does.

## Texts

- In the language of the app's users, short and without jargon. Buttons say what happens ("Add item").
- Messages name the problem and the next step, without blame or exclamation marks.
- "…" on a button if another dialog follows.
- Dates and numbers in the notation of that language.

## Settings

One card per topic. The "Appearance" card with design and text size is always there, with only one design
just text size. Text size is always a slider with the steps 80, 90, 100, 110, 125, 150 %, 100 % at first start, the value next to it. It
scales text, gaps and heights together. Changes apply at once or through "Apply" and "Discard", but the same way across
the whole app.

## Window and icon

Initial and minimum size are in `design.json`. Size and position are saved, and a window outside the screens is
brought back. The icon is a rounded square with a simple light sign, recognizable even at 16 px.
