// Builds docs/reference.html from design.json and checks all color contrasts.
// Run after every change to design.json or the template: node tools/build.mjs
import fs from "node:fs";
const at = p => new URL("../" + p, import.meta.url), d = JSON.parse(fs.readFileSync(at("plugin/skills/ui/design.json"), "utf8"));
const rgb = h => [1, 3, 5].map(i => parseInt(h.slice(i, i + 2), 16));
const mix = (a, b, t) => "#" + rgb(a).map((x, i) => Math.round(x * t + rgb(b)[i] * (1 - t)).toString(16).padStart(2, "0")).join("").toUpperCase();
const lum = h => { const c = rgb(h).map(x => (x /= 255) <= .04045 ? x / 12.92 : ((x + .055) / 1.055) ** 2.4); return .2126 * c[0] + .7152 * c[1] + .0722 * c[2]; };
const ratio = (a, b) => { const [x, y] = [lum(a), lum(b)].sort((p, q) => q - p); return (x + .05) / (y + .05); };
const css = [], weak = []; let count = 0;
for (const [key, t] of Object.entries(d.designs)) {
  const c = t.colors, m = t.dark ? "mix_dark" : "mix_light", { body: text, controls_and_graphics: graphic } = d.contrast;
  const sug = mix(c.good, c.card_bg, d.suggestion_surface[m]), sel = mix(c.accent_text, c.card_bg, d.text_selection_surface[m]);
  css.push(`[data-design="${key}"] { color-scheme: ${t.dark ? "dark" : "light"}; ${Object.entries(c).map(([a, b]) => `--${a.replaceAll("_", "-")}: ${b};`).join(" ")} --suggestion-bg: ${sug}; --selection-bg: ${sel}; --scrim: ${t.dark ? d.dialog.scrim : d.dialog.scrim_light}; }`);
  const surfaces = ["app_bg", "sidebar_bg", "card_bg", "subtle_bg", "nav_hover_bg", "nav_active_bg"], g = d.all_designs, pairs = [];
  for (const v of ["text_primary", "text_muted", "accent_text", "good", "bad", "warn"]) for (const b of surfaces) pairs.push([`${v} on ${b}`, c[v], c[b], text]);
  pairs.push(["primary", c.primary_fg, c.primary_bg, text], ["primary hover", c.primary_fg, c.primary_hover_bg, text], ["danger", g.danger_fg, g.danger_bg, text], ["danger hover", g.danger_fg, g.danger_hover_bg, text], ["suggestion", c.good, sug, text], ["text selection", c.text_primary, sel, text], ["button hover", c.text_primary, c.card_border, text], ["bar", c.bar_fill, c.card_bg, graphic], ["scroll bar", c.bar_fill, c.app_bg, graphic]);
  for (const x of [...d.data_colors.order, d.data_colors.other]) pairs.push(["data " + x, x, c.card_bg, graphic]);
  for (const [name, x] of Object.entries(d.accents)) {
    const a = x[t.dark ? "dark" : "light"];
    for (const b of surfaces) pairs.push([`${name} text on ${b}`, a.accent_text, c[b], text], [`${name} button on ${b}`, a.primary_bg, c[b], graphic]);
    pairs.push([`${name} primary`, a.primary_fg, a.primary_bg, text], [`${name} primary hover`, a.primary_fg, a.primary_hover_bg, text], [`${name} text selection`, c.text_primary, mix(a.accent_text, c.card_bg, d.text_selection_surface[m]), text]);
  }
  for (const [what, a, b, min] of pairs) { count++; if (ratio(a, b) < min) weak.push(`${key}, ${what}: ${ratio(a, b).toFixed(2)}`); }
}
fs.writeFileSync(at("docs/reference.html"), fs.readFileSync(at("tools/reference.template.html"), "utf8").replace("/*COLORS*/", css.join("\n")).replace("/*DATACOLORS*/[]", JSON.stringify(d.data_colors.order)));
console.log(`${count} color pairs checked, too weak: ${weak.length ? "\n" + weak.join("\n") : "none"}`);
process.exitCode = weak.length ? 1 : 0;
