# Reviewing an existing app

A review changes nothing. Report first, then wait for a yes.

1. Find where colors, sizes and components are defined. Compare with `design.json`.
2. Search the rest of the code for fixed colors and text sizes that bypass them.
3. Run the app and compare every page in each design the app offers with `layout.md`. Use sample data only. Do
   not save or share pictures that show real data.
   Fewer designs or an accent color of its own are allowed choices, see "Designs and accent color" in
   `components.md`. Check only their contrast.
4. Go through frame, states (hover, focus, disabled, empty, error), keyboard and texts with `components.md`.

## Report

One table, most noticeable first:

| Place | Is | Should be | Effect |
|---|---|---|---|
| Light, muted text | `#888888` | `text_muted` `#63635C` | hard to read |

Then one sentence on what already fits, and what could not be checked. List deliberate special features of the
app as questions, not as errors. Finish by asking what should be aligned.

When aligning, start with the central place for colors and sizes, then the frame, then the components. Features
and saved data stay unchanged.
