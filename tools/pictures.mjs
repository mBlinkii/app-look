// Takes the pictures of docs/reference.html for the skill and draws the plugin icon.
// Run after node tools/build.mjs. Needs Edge or Chrome; set BROWSER to its path if it is not found.
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { execFile } from "node:child_process";
import { fileURLToPath, pathToFileURL } from "node:url";
import { promisify } from "node:util";
const root = fileURLToPath(new URL("..", import.meta.url)), out = path.join(root, "plugin/skills/ui/pictures");
const browser = [process.env.BROWSER, "C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe", "C:/Program Files/Google/Chrome/Application/chrome.exe", "/usr/bin/google-chrome", "/usr/bin/chromium", "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome"].find(p => p && fs.existsSync(p));
if (!browser) throw new Error("No browser found, set BROWSER");
const temp = fs.mkdtempSync(path.join(os.tmpdir(), "app-look-")), page = pathToFileURL(path.join(root, "docs/reference.html")).href;
const icon = path.join(temp, "icon.html");
fs.writeFileSync(icon, `<body style="margin:0"><svg width="512" height="512" viewBox="0 0 64 64" style="display:block"><rect width="64" height="64" rx="14" fill="#5FB3A3"/><g fill="none" stroke="#fff" stroke-width="4" stroke-linejoin="round"><rect x="13" y="15" width="38" height="34" rx="5"/><path d="M26 15v34"/></g><g fill="#fff"><rect x="32" y="22" width="13" height="8" rx="2"/><rect x="32" y="35" width="13" height="8" rx="2"/></g></svg>`);
const jobs = [[pathToFileURL(icon).href, path.join(root, "plugin/.claude-plugin/icon.png"), "512,512"]];
for (const d of ["graphite", "slate", "light"]) for (const [p, h] of [["overview", 860], ["items", 860], ["components", 860], ["settings", 860]]) jobs.push([`${page}#${d}/${p}/en`, path.join(out, `${d}-${p}.png`), `1280,${h}`]);
jobs.push([`${page}#slate/items/dialog/en`, path.join(out, "slate-dialog.png"), "1280,860"], [`${page}#slate/overview/collapsed/en`, path.join(out, "slate-smallest-collapsed.png"), "860,560"]);
fs.mkdirSync(out, { recursive: true });
let n = 0;
const work = async k => { for (let j; (j = jobs.shift()); n++) await promisify(execFile)(browser, ["--headless", "--disable-gpu", "--hide-scrollbars", "--no-first-run", "--default-background-color=00000000", `--user-data-dir=${path.join(temp, "p" + k)}`, `--window-size=${j[2]}`, `--screenshot=${j[1]}`, j[0]], { timeout: 40000 }); };
await Promise.all([0, 1, 2, 3].map(work));
try { fs.rmSync(temp, { recursive: true, force: true, maxRetries: 5, retryDelay: 300 }); } catch {}
console.log(`${n} pictures`);
