# Layout

What the finished window looks like, as positions. `design.json` holds the colors and basic sizes, this file shows
how they add up. All numbers are logical pixels in a window with 1280 × 860 of content, written as x / y from the
top left. Texts are made-up examples of a small store. Text is centered vertically in its row unless noted.

## Sidebar, 224 wide, full height

| Part | Position and size | Look |
|---|---|---|
| App icon | 20 / 16, 22 × 22 | radius 5 |
| App name | starts at x 50 | semibold body |
| Menu items | x 12, width 199, height 32, at y 52, 86, 120, 154 | radius 6, icon at x 22, text at x 50 |
| Section title | x 22, y 206 | small, muted |
| Section rows | x 12, height 26, at y 227, 253, 279 | dot 8 at x 22, name in label size at x 42 in `text_primary`, number right-aligned at x 201, muted |
| Primary action | x 12, width 199, height 32 | topmost part of the block at the bottom |
| Design picker | same width, height 30 | text "Design: Slate", small filled triangle on the right |
| Collapse | same width, height 30, ends 16 above the window edge | like a menu item, label size, double angle icon |

The last three form a block at the bottom with gaps of 8. The free space lies between sections and that block. A
1 px line in `card_border` closes the sidebar on the right.

**Collapsed, 64 wide:** icons stay at the same x and y, the active row shrinks to 39 wide. The primary action is a
filled button with "+". Name, sections and picker are gone, the collapse icon is mirrored.

## Top bar, 47 high including its line

Search field at 256 / 8, 260 × 30. On the right, ending at x 1256: status text such as "● Unsaved changes" in
`warn`, 8 px gap, then a default button "Save", height 30. The bar has the same surface as the content.

## Page header

Page title at 256 / 73 with a line height of 30. Tabs or buttons are right-aligned with the cards at x 1248. A tab is
29 high with 4 px at each side, 8 px between tabs, and its 2 px underline sits at the lower edge, inset by 2. The
first card starts at y 115.

## Overview page

- **Metrics:** three cards of 320 × 124 at x 256, 592 and 928. Inside, from the top of the card: label at 15,
  number at 33 with a line height of 34, bar at 69 with a height of 6, explanation at 79, comparison at 95. Without
  a bar, explanation and comparison move up to 67 and 83. The comparison starts with ▲ or ▼, or says "unchanged".
  With a bar, the last line reaches 2 px into the bottom padding. Do not clip it there.
- **Chart card:** at y 255, 992 × 258. Title and legend share one row: squares of 12 with radius 3 and muted text in
  label size, 22 px before each entry and 8 px between square and text. Below it the drawing, 200 high: axis numbers right-aligned in the first 42 px, plot from 52 px on, 28 px
  for the day names at the bottom. Four or five grid lines. Bars are 24 wide, centered in equal slots.
- **Notices card:** at y 529. Each notice is 20 high with 4 px below it, also after the last: sign of 20 × 20, 8 px gap, text in the same color
  as the sign. The error sign is a filled circle of radius 8, the warning sign a filled triangle, both with an
  exclamation mark in `card_bg`.

## List page

One card with the title at 15 from the top, then the table over the full inner width with 8 px inset at both ends.
Head row 31, body rows 38. Text columns are left-aligned, numbers right-aligned under right-aligned heads. States
such as "available", "low" and "missing" are colored text without a background. A second card shows the empty state:
centered muted sentence, 8 px below it a default button, 32 px of space above and below.

## Settings page

One card per topic. Rows of 30 with a gap of 8: label at the left inner edge, control 262 further right. Pickers are
180 wide, text fields 260, number fields 115. Hint, unit or value follows 8 px after the control. A slider is 260
wide with a round handle of 16 in `card_bg` and a 2.5 px ring in `accent_text`; the part left of it is filled. The track
is inset by 9 px at both ends.

## Dialog

Centered in the window, 400 wide or more, padding 14. Title with a line height of 27, 6 px gap, sentence, then the
small muted line, 12 px gap, buttons of height 30 at the bottom left with a gap of 8. For deleting: "Delete" in red,
then "Cancel".

**Form in a dialog:** labels at the left inner edge, fields start 110 further right. If a label needs more room, all
fields move right together until 12 px stay free after the longest one. Rows of 30 with a gap of 8, field widths as
on the settings page. 10 px below the title, 16 px above the buttons.

Everything behind the dialog is dimmed evenly, including sidebar and top bar. Soft shadow 0 / 4 / 16.

## Small parts

- **Chip:** height 30, radius 6. **Badge:** height 20, small text, radius 4, `subtle_bg`, no border.
- **Radio and checkbox:** 16 with a 1 px border in `text_muted`, text 6 px to the right. When on: border, dot of 8 or
  check mark in `accent_text`. The checkbox has radius 4.
- **Scroll bar:** 8 wide at the right edge of the area, inside the padding, so the content never gets narrower. Only
  the handle is visible, in `bar_fill` with radius 4, no track and no arrows.
- **Tooltip:** `card_bg` with a `card_border` line, soft shadow 0 / 2 / 10.
- **Suggestion:** height 37, padding 12, the word "Suggestion" semibold in `good`, then the text.

## Smallest window, 860 × 560

Everything keeps its size, only the content gets narrower and scrolls. With the sidebar open, the metrics form two
columns, with it collapsed three. If the height is not enough, section rows disappear first. The block at the bottom of
the sidebar always stays visible.

## How it should feel

Calm and flat. Large areas in two or three close surface tones, thin lines instead of shadows, one accent color used
sparingly: tab underline, focus, slider, selected chip. The only large colored area is the primary button. Colored
text appears only for states.
