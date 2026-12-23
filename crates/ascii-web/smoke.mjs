// Browser test of the built site, run in CI: `node smoke.mjs <dist>`.
// Opens the real pages in Chrome and uses them with mouse, keyboard and touch.
// Set CHROME to a browser's path to use another than the installed Chrome.
import { createServer } from "node:http";
import { readFile } from "node:fs/promises";
import { extname, join, resolve } from "node:path";
import { chromium } from "playwright-core";

const dist = resolve(process.argv[2] ?? "dist");
const TYPES = { ".html": "text/html", ".js": "text/javascript", ".css": "text/css", ".wasm": "application/wasm", ".woff2": "font/woff2" };
const missing = [];
const servedOld = new Set();
const server = createServer(async (req, res) => {
  let path = new URL(req.url, "http://x").pathname;
  // `/old-<file>/` is the same site just after an update: that file first
  // comes in an old version, which the browser may keep for ten minutes.
  const [, old, rest] = path.match(/^\/old-([^/]+)(\/.*)$/) ?? [];
  if (old) path = rest;
  if (old && path.endsWith(`/${old}`) && !servedOld.has(old)) {
    servedOld.add(old);
    return res.writeHead(200, { "content-type": TYPES[extname(path)], "cache-control": "max-age=600" }).end("old");
  }
  try {
    const body = await readFile(join(dist, path === "/" ? "index.html" : path));
    res.writeHead(200, { "content-type": TYPES[extname(path)] ?? "text/html" }).end(body);
  } catch {
    missing.push(path);
    res.writeHead(404).end();
  }
}).listen(0, "127.0.0.1");
await new Promise((done) => server.once("listening", done));
const site = `http://127.0.0.1:${server.address().port}/`;
const browser = await chromium.launch(process.env.CHROME ? { executablePath: process.env.CHROME } : { channel: "chrome" });

const MENU = [["Physics", "ball", "pendulum", "waves", "orbits"], ["Maths", "lorenz", "reaction"], ["AI", "swarm"], ["Algorithms", "a-star", "sorting"]];
const EXPERIMENTS = MENU.flatMap(([, ...ids]) => ids);
const PHONE = { viewport: { width: 390, height: 844 }, hasTouch: true, isMobile: true };
let checks = 0;
const check = (ok, what) => { checks++; if (!ok) throw new Error(what); };
const same = (got, want, what) => check(JSON.stringify(got) === JSON.stringify(want), `${what}: ${JSON.stringify(got)}, not ${JSON.stringify(want)}`);

// Opens a page and hands it to `test`; any error on the page fails it.
async function visit(query, options, test) {
  const context = await browser.newContext({ viewport: { width: 1280, height: 800 }, permissions: ["clipboard-read", "clipboard-write"], ...options });
  const page = await context.newPage();
  const errors = [];
  page.on("pageerror", (e) => errors.push(e.message));
  page.on("console", (m) => m.type() === "error" && errors.push(m.text()));
  try {
    await page.goto(site + query);
    await page.waitForSelector("#hud");
    await test(page);
    same(errors, [], "errors on the page");
  } catch (e) {
    e.message = `${query || "(no query)"} ${options?.isMobile ? "on a phone" : ""}: ${e.message}`;
    throw e;
  }
  await context.close();
}
// The tests below only queue up; they run four at a time.
const queue = [];
const on = (...visitArgs) => queue.push(() => visit(...visitArgs));
const centre = async (page, css) => { const b = await page.locator(css).boundingBox(); return [b.x + b.width / 2, b.y + b.height / 2]; };
const settle = (page) => page.waitForTimeout(300); // the address follows after 150 ms
const query = (page) => page.evaluate(() => location.search);
const readouts = (page) => page.locator("#hud").innerText();
const tick = async (page) => Number(await page.locator("#hud dd").first().innerText());
const isPaused = async (page) => (await page.locator("#pause span").innerText()) === "Play";
const pause = async (page) => { if (!(await isPaused(page))) await page.click("#pause"); };
// Colours on the canvas: how many pixels are lit, and how many colours there are.
const pixels = (page) => page.evaluate(() => {
  const c = document.getElementById("screen");
  const d = c.getContext("2d").getImageData(0, 0, c.width, c.height).data;
  const colours = new Set();
  let lit = 0;
  for (let i = 0; i < d.length; i += 4) {
    if (d[i] + d[i + 1] + d[i + 2] > 40) { lit++; colours.add((d[i] << 16) | (d[i + 1] << 8) | d[i + 2]); }
  }
  return { lit, colours: colours.size };
});

try {
  // Every experiment runs, draws and has working controls.
  for (const exp of [...EXPERIMENTS, "pendulum&versus=euler"]) {
    const address = `?exp=${exp.replace("&", "&seed=42&mode=braille&")}` + (exp.includes("&") ? "" : "&seed=42&mode=braille");
    on(`?exp=${exp}`, {}, async (page) => {
      await page.waitForFunction(() => Number(document.querySelector("#hud dd").textContent) > 60);
      check((await pixels(page)).lit > 100, "the picture is blank");
      check(!/NaN|inf|diverged/.test(await readouts(page)), `readouts ${await readouts(page)}`);
      same(await query(page), address, "address");
      check((await page.title()).startsWith(await page.locator("h1").innerText()), "title");
      for (const input of await page.locator("main input, main select").all()) {
        const id = await input.getAttribute("id");
        check(id === null || (await page.locator(`label[for="${id}"]`).count()) === 1, `${id} has no label`);
      }
      await page.locator("main [id^=p-][type=range]").first().press("ArrowRight");
      await settle(page);
      check((await query(page)) !== address, "a slider did not change the address");
    });
  }

  // Links: values, old modes, bad values.
  for (const [asked, got] of [
    ["?exp=waves&mode=ramp", "?exp=waves&seed=42&mode=braille"],
    ["?exp=waves&mode=half&wavelength=5&seed=9", "?exp=waves&seed=9&mode=braille&wavelength=5"],
    ["?exp=waves&mode=solid&scene=rain", "?exp=waves&seed=42&mode=solid&scene=rain"],
  ]) {
    on(asked, {}, async (page) => {
      await settle(page);
      same(await query(page), got, "address");
      check((await page.locator("#error").count()) === 0, "an error shows");
    });
  }
  on("?exp=waves&wavelength=5&scene=rain", {}, async (page) => {
    same(await page.inputValue("#p-wavelength"), "5", "slider");
    same(await page.locator("#speed").getAttribute("aria-keyshortcuts"), "- +", "shortcuts of the speed slider");
    same(await page.inputValue("#p-scene"), "rain", "choice");
    await page.selectOption("#p-scene", "one-source");
    await settle(page);
    check((await query(page)).includes("scene=one-source"), "choice not in the address");
  });
  on("?exp=ball&g=1000", {}, async (page) => {
    await settle(page);
    check((await page.locator("#error").innerText()).includes("bad value"), "no message");
    same(await query(page), "?exp=ball&g=1000", "address of a bad link");
  });

  // Buttons and shortcuts.
  on("?exp=ball", {}, async (page) => {
    await pause(page);
    const t = await tick(page);
    await page.keyboard.press(".");
    same(await tick(page), t + 1, "tick after a step");
    await page.click("#reset");
    same(await tick(page), 0, "tick after a restart");
    // Space pauses also right after a click, but presses a button reached by Tab.
    await page.keyboard.press(" ");
    check(!(await isPaused(page)), "Space after a click did not play");
    await page.keyboard.press(" ");
    await page.keyboard.press("s");
    await settle(page);
    const seeded = await query(page);
    check(!seeded.includes("seed=42&"), "s kept the seed");
    await page.click("#reseed");
    await page.keyboard.press("Tab");
    await page.keyboard.press("Shift+Tab");
    await page.keyboard.press(" ");
    await settle(page);
    check(await isPaused(page), "Space on a button reached by Tab paused");
    check((await query(page)) !== seeded, "Space on a button reached by Tab did not press it");
    await page.keyboard.press("+");
    same(await page.locator("output[for=speed]").innerText(), "1.2×", "speed");
    await page.keyboard.press("-");
    same(await page.locator("output[for=speed]").innerText(), "1.0×", "speed");
    await page.keyboard.press(".");
    await page.keyboard.press("r");
    same(await tick(page), 0, "tick after r");
    await page.click("#copy");
    await page.waitForFunction(() => document.getElementById("copy").textContent === "Copied");
    same(await page.evaluate(() => navigator.clipboard.readText()), page.url(), "copied link");
  });
  on("?exp=ball", { reducedMotion: "reduce" }, async (page) => check(await isPaused(page), "reduced motion plays"));

  // What a screen reader hears of the picture follows the page, also while it is paused.
  on("?exp=ball", { reducedMotion: "reduce" }, async (page) => {
    const label = () => page.locator("#screen").getAttribute("aria-label");
    const agrees = async (what) => {
      await page.waitForTimeout(1300);
      const shown = await page.locator("#hud > div").evaluateAll((all) => all.map((d) =>
        [d.querySelector("dt").textContent, d.querySelector("dd").firstChild.textContent, d.querySelector("small").textContent].join(" ").trim()));
      same(await label(), `Bouncing balls. ${[...shown, "[paused]"].join("   ")}`, `canvas label after ${what}`);
    };
    for (let i = 0; i < 5; i++) await page.keyboard.press(".");
    await agrees("steps");
    await page.locator("#p-n").press("ArrowRight");
    await agrees("a setting");
    await page.locator("#speed").fill("0.1");
    await page.click("#pause");
    await page.waitForTimeout(1300);
    check(!(await label()).includes("[paused]"), "the canvas label says paused");
    await page.click("#pause");
    await agrees("a pause");
  });

  // A file that does not arrive is an error message, not an endless wait.
  for (const file of ["ascii_web.js", "ascii_web_bg.wasm"]) {
    queue.push(async () => {
      const page = await browser.newPage();
      await page.route(`**/${file}`, (route) => route.abort());
      await page.goto(site);
      await page.waitForFunction(() => document.getElementById("wait").textContent.includes("failed to start"), null, { timeout: 5000 })
        .catch(() => check(false, `no message without ${file}`));
      await page.close();
    });
  }

  // An old file kept from before an update is fetched again, without the reader doing anything.
  for (const file of ["ascii_web.js", "ascii_web_bg.wasm"]) {
    queue.push(async () => {
      const page = await browser.newPage();
      await page.goto(`${site}old-${file}/?exp=lorenz`);
      await page.waitForSelector("#hud", { timeout: 10000 }).catch(() => check(false, `an old ${file} stops the page`));
      check(servedOld.has(file), `no old ${file} was served`);
      same(await page.locator("h1").innerText(), "Lorenz attractor", `the experiment after an old ${file}`);
      await page.close();
    });
  }

  // Braille has round dots, whose edges have more shades, and solid whole squares; the menu keeps the choice.
  on("?exp=ball", {}, async (page) => {
    await pause(page);
    const round = await pixels(page);
    await page.locator("#style label").nth(1).click();
    const solid = await pixels(page);
    check(solid.lit >= round.lit && solid.colours < round.colours && solid.colours <= 8, `dots ${JSON.stringify({ round, solid })}`);
    await page.click("#menu");
    await page.click("#experiments a[href*=lorenz]");
    await page.waitForURL("**exp=lorenz*");
    await page.waitForSelector("#hud");
    check(await page.locator("#style input[value=solid]").isChecked(), "the menu dropped the style");
  });

  // Touch: scrolling past a slider changes nothing; drags and taps do.
  for (const exp of EXPERIMENTS) {
    on(`?exp=${exp}`, PHONE, async (page) => {
      const touch = await page.context().newCDPSession(page);
      const swipe = async (x, y, dx, dy, steps = 10) => {
        const send = (type, touchPoints) => touch.send("Input.dispatchTouchEvent", { type, touchPoints });
        await send("touchStart", [{ x, y }]);
        for (let i = 1; i <= steps; i++) await send("touchMove", [{ x: x + (dx * i) / steps, y: y + (dy * i) / steps }]);
        await send("touchEnd", []);
        await settle(page);
      };
      await page.waitForFunction(() => Number(document.querySelector("#hud dd").textContent) > 20);
      await pause(page);
      await settle(page);
      const state = async () => [await query(page), await readouts(page), await page.locator("main output").allInnerTexts(),
        await page.locator("input[type=range]").evaluateAll((all) => all.map((e) => e.value))];
      for (const id of await page.locator("input[type=range]").evaluateAll((all) => all.map((e) => e.id))) {
        const middle = async () => {
          await page.evaluate((id) => scrollBy(0, document.getElementById(id).getBoundingClientRect().top - 560), id);
          await page.waitForTimeout(50);
          const box = await page.locator(`#${id}`).boundingBox();
          check(box.height >= 44, `${id} is ${box.height} px high`);
          return box.y + box.height / 2;
        };
        for (const dx of [0, 75]) { // straight up, and 30 degrees off
          const before = await state();
          const from = await page.evaluate(() => scrollY);
          await swipe(270, await middle(), dx, -130);
          same(await state(), before, `${id} after a swipe`);
          check(dx || from !== (await page.evaluate(() => scrollY)) || id === "speed", `${id}: the page did not scroll`);
        }
        const value = () => page.inputValue(`#${id}`);
        const before = await value();
        await swipe(100, await middle(), 170, 5);
        const dragged = await value();
        await swipe(60, await middle(), 0, 0, 1);
        check(before !== dragged && dragged !== (await value()), `${id}: a drag or a tap changed nothing`);
      }
    });
  }

  // The menu lists every experiment once, under its category, and each opens by a tap.
  for (const to of EXPERIMENTS) {
    on(`?exp=${to === "ball" ? "waves" : "ball"}`, PHONE, async (page) => {
      const listed = await page.locator("#experiments section").evaluateAll((all) =>
        all.map((s) => [s.querySelector("h2").textContent, ...[...s.querySelectorAll("a")].map((a) => new URL(a.href).searchParams.get("exp"))]));
      same(listed, MENU, "menu");
      await page.touchscreen.tap(...(await centre(page, "#menu")));
      await page.touchscreen.tap(...(await centre(page, `#experiments a[href="?exp=${to}"]`)));
      await page.waitForURL(`**exp=${to}*`, { timeout: 5000 });
      await page.waitForSelector("#hud");
      const group = MENU.find((g) => g.includes(to))[0];
      same(await page.locator("#menu").innerText(), `${group}:\n${await page.locator("h1").innerText()}`, "menu button");
    });
  }
  // By keyboard: the button opens it, Tab reaches the links, Escape closes it.
  on("?exp=ball", {}, async (page) => {
    await page.locator("#menu").focus();
    await page.keyboard.press("Enter");
    await page.keyboard.press("Tab");
    same(await page.evaluate(() => document.activeElement.textContent), "Bouncing balls", "first link");
    await page.keyboard.press("Escape");
    check(!(await page.locator("#experiments").isVisible()), "Escape left the menu open");
    // Shortcuts rest while it is open, and Space presses its button; then they are back.
    await pause(page);
    await settle(page);
    const before = [await query(page), await readouts(page), await page.locator("output[for=speed]").innerText()];
    await page.click("#menu");
    for (const key of ["s", "r", ".", "+"]) await page.keyboard.press(key);
    await settle(page);
    same([await query(page), await readouts(page), await page.locator("output[for=speed]").innerText()], before, "shortcuts with the menu open");
    await page.keyboard.press(" ");
    check(await isPaused(page), "Space with the menu open played");
    check(!(await page.locator("#experiments").isVisible()), "Space on the menu's button left it open");
    await page.keyboard.press("s");
    await settle(page);
    check((await query(page)) !== before[0], "s does nothing after the menu closed");
  });

  // Layout: nothing sticks out, the buttons are in view, targets are large.
  for (const [width, height] of [[320, 568], [360, 640], [390, 844], [430, 932], [667, 375], [844, 390], [820, 1180], [1024, 768], [1280, 800], [1920, 1080]]) {
    on("?exp=pendulum", { viewport: { width, height }, hasTouch: width < 1000, isMobile: width < 1000 }, async (page) => {
      const size = `${width}x${height}`;
      same(await page.evaluate(() => document.documentElement.scrollWidth - innerWidth), 0, `${size} scrolls sideways by`);
      for (const id of ["pause", "step", "reset"]) {
        const b = await page.locator(`#${id}`).boundingBox();
        check(b.x >= 0 && b.y >= 0 && b.x + b.width <= width && b.y + b.height <= height, `${size}: #${id} is out of view`);
      }
      await page.click("#menu");
      const m = await page.locator("#experiments").boundingBox();
      check(m.x >= 0 && m.x + m.width <= width && m.y + m.height <= height, `${size}: the menu sticks out ${JSON.stringify(m)}`);
      const small = await page.locator("a, button, select, input[type=range], #style label").evaluateAll((all) =>
        all.map((e) => [e.id || e.textContent, e.getBoundingClientRect().height]).filter(([, h]) => h < 44));
      check(width >= 1000 || small.length === 0, `${size}: small targets ${JSON.stringify(small)}`);
      check((await page.locator("#screen").boundingBox()).height > 120, `${size}: small picture`);
    });
  }
  await Promise.all([1, 2, 3, 4].map(async () => { while (queue.length) await queue.shift()(); }));
  same(missing.filter((p) => p !== "/favicon.ico"), [], "missing files");
  console.log(`smoke ok: ${checks} checks`);
} catch (e) {
  console.error(`smoke: ${e.message}`);
  process.exitCode = 1;
} finally {
  await browser.close();
  server.close();
}
