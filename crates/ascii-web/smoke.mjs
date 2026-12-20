// Smoke test for the built site, run by the pages workflow: `node smoke.mjs <dist>`.
// Loads the real wasm bindings in Node and checks the page's HTML has every
// element main.js looks up.
import { readFileSync } from "node:fs";
import { pathToFileURL } from "node:url";
import { join, resolve } from "node:path";

const dist = resolve(process.argv[2] ?? "dist");
const fail = (msg) => { console.error(`smoke: ${msg}`); process.exit(1); };
const check = (cond, msg) => { if (!cond) fail(msg); };

const mod = await import(pathToFileURL(join(dist, "pkg/ascii_web.js")).href);
await mod.default({ module_or_path: readFileSync(join(dist, "pkg/ascii_web_bg.wasm")) });
const { WebApp } = mod;

const app = new WebApp("?exp=ball&seed=7&mode=ramp");
check(app.query().startsWith("exp=ball&seed=7&mode=ramp"), `query round trip: ${app.query()}`);
check(app.resize(60, 20, 0.5) === true, "resize 60x20 refused");
check(app.resize(60, 20, 150) === false && app.cols() === 60, "out-of-range aspect accepted");
check(app.resize(0, 20, 0.5) === false, "zero width accepted");
const n = app.frame(1 / 60);
check(n > 0 && typeof app.tick() === "bigint" && app.tick() === BigInt(n), `frame ran ${n}, tick ${app.tick()}`);
const chars = app.chars();
check(chars.length === 60 * 20 && app.fg().length === chars.length && app.bg().length === chars.length, "array sizes");
check(chars.some((c) => c !== 32), "blank frame");
const info = JSON.parse(app.params_json());
check(info.id === "ball" && info.params.length > 0, "params_json");
check(JSON.parse(WebApp.experiments_json()).some((e) => e.id === "ball"), "experiments_json");
app.reseed(9n);
check(app.query().includes("seed=9"), "reseed");
let threw = false;
try { new WebApp("?exp=ball&g=1000"); } catch { threw = true; }
check(threw, "bad query value did not throw");

const html = readFileSync(join(dist, "index.html"), "utf8");
const js = readFileSync(join(dist, "main.js"), "utf8");
const ids = [...js.matchAll(/\$\("([\w-]+)"\)/g)].map((m) => m[1]);
check(ids.length > 0, "no element lookups found in main.js");
for (const id of new Set(ids)) check(html.includes(`id="${id}"`), `index.html has no #${id}`);
for (const f of ["style.css", "glyphs.js", "fonts/cascadia-mono-latin-400-normal.woff2"]) {
  check(html.includes(f) || js.includes(f), `${f} not referenced`);
  readFileSync(join(dist, f));
}
console.log(`smoke ok: ${ids.length} element lookups, frame ${app.cols()}x${app.rows()}, tick ${app.tick()}`);
