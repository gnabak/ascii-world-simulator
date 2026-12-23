// Page glue: owns the canvas, timing and controls. All simulation and
// rendering logic is in Rust (ascii-web/src/app.rs).
import init, { WebApp } from "./pkg/ascii_web.js";
import { dotMask, dotSquares, drawGlyph, isBraille, isDrawn } from "./glyphs.js";

const NO_COLOR = 0xffffffff;
const DEFAULT_FG = "#d6dbe2";
const BG = "#0d0f12"; // --stage in style.css

// The picture is about this many dots wide, so shapes keep the same detail on
// every screen; the distance between dots stays within these CSS pixels.
const DOTS_ACROSS = 200;
const PITCH_MIN = 3, PITCH_MAX = 6;

// Width over height of each simulation's world, to give the canvas its shape
// when the page is one column. 1.6 for any not listed.
const SHAPES = { ball: 2, pendulum: 1, lorenz: 4 / 3 };

// Frames of the simulations themselves at 14x4 cells, for the menu.
const THUMBS = {
  ball: ["⡖⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒⢲", "⡇       ⣴⣷⠆  ⢸", "⡇       ⠉⠁ ⢀⣤⣸", "⣇⣀⣀⣀⣀⣀⣀⣀⣀⣀⣀⣀⣉⣹"],
  pendulum: ["        ⣀     ", "   ⢰⡆  ⣀⣹⢧    ", "   ⠸⡇  ⠁ ⢸⡆   ", "    ⠙⠶⠦⠤⠴⠋    "],
  lorenz: ["    ⢀⡀  ⣠⡄    ", "    ⠸⣿⣦⣼⢻⡇    ", "     ⢻⣿⣧⡿     ", "       ⠉⠁     "],
  waves: ["⠈⣀⣤⣤⣄⡈⠻⣆⠈⢷⡀⢹⡄ ", "⢸⠋⢠⣤⡈⢻⡄⢸⡆⠸⡇⠈⡇ ", "⢸⣄⠘⠛⢁⣼⠃⢸⠇⢰⡇⢀⡇ ", "⢀⠉⠛⠛⠋⢁⣴⠏⢀⡾⠁⣸⠃ "],
  orbits: ["      ⣀⡀      ", "    ⢰⢫⣷⣶⡆     ", "    ⣸⣜⠿⠿⡃⢀⡖   ", "    ⠈⠛⠯⠭⠗⠋    "],
  reaction: ["  ⠹⣄⣀⣬⠇⠧⠶⠶⠚⠁  ", "      ⠰⣏⢙⡉⣹⠆  ", "   ⣀⣀⣀⢾⢵⡏⠷⠭⠧  ", "  ⣾⠁ ⢸⡞⣯⠱⠏⣽⠃  "],
};

const $ = (id) => document.getElementById(id);
const hex = (c) => "#" + c.toString(16).padStart(6, "0");

// Dim colours, such as old trail points, are raised: the dimmest that the
// experiments use reach 3:1 against BG. Contrast c becomes 2.6 c^0.67, so
// brighter stays brighter, trails still fade, and the brightest colours
// hardly change.
const linear = (v) => (v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4);
const encoded = (v) => (v <= 0.0031308 ? v * 12.92 : 1.055 * v ** (1 / 2.4) - 0.055);
const luminance = ([r, g, b]) => 0.2126 * r + 0.7152 * g + 0.0722 * b;
const rgb = (c) => [16, 8, 0].map((shift) => linear(((c >> shift) & 255) / 255));
const DARK = luminance(rgb(parseInt(BG.slice(1), 16))) + 0.05;
const lifted = new Map();
function lift(c) {
  let css = lifted.get(c);
  if (css) return css;
  const from = rgb(c), had = luminance(from);
  const want = Math.max(had, 2.6 * ((had + 0.05) / DARK) ** 0.67 * DARK - 0.05);
  const up = had > 0 ? want / had : 1;
  css = `rgb(${from.map((v) => Math.round(255 * encoded(Math.min(1, v * up))))})`;
  if (lifted.size > 20000) lifted.clear();
  lifted.set(c, css);
  return css;
}

async function main() {
  await init();
  await document.fonts.load('16px "Cascadia Mono"').catch(() => {});

  let app;
  let badLink = false;
  try {
    app = new WebApp(location.search);
  } catch (e) {
    // Stays visible until the user changes something; the link is kept as is.
    showError(`This link has a bad value (${e.message ?? e}). Showing the defaults.`);
    badLink = true;
    app = new WebApp("");
  }

  // The page has two styles; links from before may ask for another mode.
  if (app.mode() !== "solid" && app.mode() !== "braille") app.set_mode("braille");

  const info = JSON.parse(app.params_json());
  const shape = SHAPES[info.id] ?? 1.6;

  const canvas = $("screen");
  canvas.style.setProperty("--shape", shape);
  const ctx = canvas.getContext("2d", { alpha: false });
  let pitch = 1, cellW = 2, cellH = 4, mask;

  function layout() {
    const dpr = window.devicePixelRatio || 1;
    const rect = canvas.getBoundingClientRect();
    const width = rect.width - 2 * canvas.clientLeft, height = rect.height - 2 * canvas.clientTop; // without the border
    canvas.width = Math.max(1, Math.floor(width * dpr));
    canvas.height = Math.max(1, Math.floor(height * dpr));
    // A whole number of device pixels between dots keeps every dot equally
    // sharp; under 4 they are too few to draw a round one.
    const css = Math.min(width, height * shape) / DOTS_ACROSS;
    pitch = Math.max(4, Math.round(Math.min(PITCH_MAX, Math.max(PITCH_MIN, css)) * dpr));
    cellW = pitch * 2;
    cellH = pitch * 4;
    mask = dotMask(ctx, pitch, BG);
    ctx.font = '100px "Cascadia Mono", ui-monospace, monospace';
    ctx.font = `${(100 * cellW) / ctx.measureText("M").width}px "Cascadia Mono", ui-monospace, monospace`;
    ctx.textBaseline = "middle";
    const cols = Math.max(1, Math.min(1024, Math.floor(canvas.width / cellW)));
    const rows = Math.max(1, Math.min(1024, Math.floor(canvas.height / cellH)));
    app.resize(cols, rows, cellW / cellH);
    app.redraw();
  }

  function paint() {
    const cols = app.cols(), rows = app.rows();
    const chars = app.chars(), fg = app.fg(), bg = app.bg();
    ctx.fillStyle = BG;
    ctx.fillRect(0, 0, canvas.width, canvas.height);
    const ox = Math.floor((canvas.width - cols * cellW) / 2);
    const oy = Math.floor((canvas.height - rows * cellH) / 2);
    ctx.save();
    ctx.translate(ox, oy); // the mask's holes start at the first cell's corner
    let color = -1;
    const others = [];
    for (let i = 0; i < chars.length; i++) {
      if (chars[i] === 32 && bg[i] === NO_COLOR) continue;
      if (!isBraille(chars[i]) || bg[i] !== NO_COLOR) { others.push(i); continue; }
      if (fg[i] !== color) {
        color = fg[i];
        ctx.fillStyle = color === NO_COLOR ? DEFAULT_FG : lift(color);
      }
      dotSquares(ctx, chars[i], (i % cols) * cellW, Math.floor(i / cols) * cellH, pitch);
    }
    if (app.mode() !== "solid") {
      ctx.fillStyle = mask;
      ctx.fillRect(0, 0, cols * cellW, rows * cellH);
    }
    // Anything that is not plain braille goes on top. No experiment has any
    // today.
    for (const i of others) {
      const x = (i % cols) * cellW, y = Math.floor(i / cols) * cellH;
      if (bg[i] !== NO_COLOR) {
        ctx.fillStyle = hex(bg[i]);
        ctx.fillRect(x, y, cellW, cellH);
      }
      const fgColor = fg[i] === NO_COLOR ? DEFAULT_FG : lift(fg[i]);
      if (isDrawn(chars[i]) && drawGlyph(ctx, chars[i], x, y, cellW, cellH, fgColor)) continue;
      ctx.fillStyle = fgColor;
      ctx.fillText(String.fromCodePoint(chars[i]), x, y + cellH / 2);
    }
    ctx.restore();
    showReadouts();
  }

  // The HUD line is "tick 12   left (rk4) drift 0.1 %   ...": entries of name,
  // number and unit, three spaces between them. Each entry keeps its own cell,
  // and only changed text is written. "[paused]" is left to the pause button.
  const ENTRY = /^(.+?) (-?(?:[\d.]+|inf|NaN))(?: (.+))?$/;
  const cells = new Map();
  let labelled = 0;
  function showReadouts() {
    const hud = app.hud();
    const now = performance.now();
    if (now - labelled > 1000) {
      labelled = now;
      canvas.setAttribute("aria-label", `${info.title}. ${hud}`);
    }
    const seen = new Set();
    for (const entry of hud.split("   ")) {
      const found = ENTRY.exec(entry);
      if (!found) continue;
      const [, name, value, unit = ""] = found;
      seen.add(name);
      let cell = cells.get(name);
      if (!cell) {
        const box = document.createElement("div"), dt = document.createElement("dt");
        const dd = document.createElement("dd"), small = document.createElement("small");
        const text = document.createTextNode("");
        dt.textContent = name;
        dd.append(text, small);
        box.append(dt, dd);
        box.classList.toggle("wide", name.length > 12);
        $("hud").append(box);
        cells.set(name, (cell = { box, dd, text, small, unit: "" }));
      }
      if (cell.text.data !== value) {
        cell.text.data = value;
        cell.dd.classList.toggle("minus", value[0] === "-");
      }
      if (cell.unit !== unit) cell.small.textContent = cell.unit = unit;
    }
    for (const [name, cell] of cells) if (!seen.has(name)) { cell.box.remove(); cells.delete(name); }
  }

  // ---- controls ----
  $("title").textContent = info.title;
  $("blurb").textContent = info.blurb;
  document.title = `${info.title} · ascii-world-simulator`;

  for (const e of JSON.parse(WebApp.experiments_json())) {
    const a = document.createElement("a");
    a.dataset.exp = e.id;
    if (e.id === info.id) a.setAttribute("aria-current", "page");
    $("experiments").append(a);
    if (THUMBS[e.id]) a.append(thumbnail(THUMBS[e.id], getComputedStyle(a).color));
    a.append(e.title);
  }
  // On a narrow screen the menu scrolls sideways: bring the current one in,
  const nav = $("experiments"), here = nav.querySelector("[aria-current]");
  if (here) nav.scrollLeft = here.offsetLeft - (nav.clientWidth - here.offsetWidth) / 2;
  // and fade the side where there is more.
  const fadeMenu = () => {
    nav.classList.toggle("more-left", nav.scrollLeft > 4);
    nav.classList.toggle("more-right", nav.scrollLeft < nav.scrollWidth - nav.clientWidth - 4);
  };
  nav.addEventListener("scroll", fadeMenu, { passive: true });
  // Not for a press: the link would move away before the release, and no click follow.
  nav.addEventListener("focusin", (e) => {
    if (e.target.matches(":focus-visible")) e.target.scrollIntoView({ block: "nearest", inline: "center" });
  });
  new ResizeObserver(fadeMenu).observe(nav);

  // Browsers limit how often a page may rewrite its URL (Safari throws), so
  // dragging a slider updates it once the drag pauses.
  let urlTimer = 0;
  const syncUrl = () => {
    $("error").hidden = true;
    clearTimeout(urlTimer);
    urlTimer = setTimeout(() => {
      try { history.replaceState(null, "", `?${app.query()}`); } catch { /* keep the old URL */ }
    }, 150);
  };

  // Braille or solid: the same dots, round or as whole squares that join up.
  // The menu's links keep the choice.
  const keepStyle = () => {
    for (const a of nav.children) a.href = `?exp=${a.dataset.exp}${app.mode() === "solid" ? "&mode=solid" : ""}`;
  };
  for (const input of $("style").querySelectorAll("input")) {
    input.checked = input.value === app.mode();
    input.onchange = () => { app.set_mode(input.value); keepStyle(); syncUrl(); paint(); };
  }
  keepStyle();

  // One row per parameter: label, value, control.
  for (const p of info.params) {
    const row = document.createElement("div");
    row.className = "param";
    const label = Object.assign(document.createElement("label"), { textContent: p.label, htmlFor: `p-${p.key}` });
    let input;
    if (p.kind === "float" || p.kind === "int") {
      input = Object.assign(document.createElement("input"), { type: "range", min: p.min, max: p.max, step: p.step, value: p.value });
      const out = document.createElement("output");
      out.htmlFor = `p-${p.key}`;
      // At most 4 decimals (more if the step has them), trailing zeros
      // dropped: 8/3 reads 2.6667 rather than 2.6666666666666665, and 9.81
      // stays 9.81 on a 0.1 step.
      const digits = Math.max(4, (String(p.step).split(".")[1] ?? "").length);
      const show = (v) => {
        out.textContent = String(Number(Number(v).toFixed(digits))) + (p.unit === "°" ? p.unit : p.unit && ` ${p.unit}`);
        input.setAttribute("aria-valuetext", out.textContent);
        fillTrack(input);
      };
      show(p.value);
      onSlide(input, () => {
        try { app.set_param(p.key, input.value); show(input.value); }
        catch { out.textContent = "invalid"; return; }
        syncUrl();
        paint();
      });
      row.append(label, out, input);
    } else if (p.kind === "bool") {
      input = Object.assign(document.createElement("input"), { type: "checkbox", checked: p.value });
      input.onchange = () => { app.set_param(p.key, input.checked ? "1" : "0"); syncUrl(); paint(); };
      row.append(label, input);
    } else {
      input = document.createElement("select");
      p.options.forEach((o, i) => input.append(new Option(o, o, false, i === p.value)));
      input.onchange = () => { app.set_param(p.key, input.value); syncUrl(); paint(); };
      const control = document.createElement("div"); // carries the arrow
      control.className = "select";
      control.append(input);
      if (p.unit) label.append(` (${p.unit})`);
      row.append(label, control);
    }
    input.id = `p-${p.key}`;
    $("params").append(row);
  }

  const setPauseLabel = () => {
    $("pause-text").textContent = app.paused() ? "Play" : "Pause";
    $("pause").classList.toggle("paused", app.paused());
  };
  const setSpeed = (s) => {
    const v = app.set_speed(s);
    $("speed").value = v;
    $("speed-out").textContent = `${v.toFixed(1)}×`;
    $("speed").setAttribute("aria-valuetext", $("speed-out").textContent);
    fillTrack($("speed"));
  };
  $("pause").onclick = () => { app.toggle_pause(); setPauseLabel(); };
  $("step").onclick = () => { app.step_once(); paint(); };
  $("reset").onclick = () => { app.reset(); paint(); };
  $("reseed").onclick = () => { app.reseed(BigInt(Math.floor(Math.random() * 2 ** 32))); syncUrl(); paint(); };
  onSlide($("speed"), () => setSpeed(Number($("speed").value)));
  setSpeed(app.speed());
  $("copy").onclick = async () => {
    // Built from the app, not location.href, which may lag a moment behind (see syncUrl).
    const link = `${location.origin}${location.pathname}?${app.query()}`;
    try { await navigator.clipboard.writeText(link); $("copy").textContent = "Copied"; }
    catch { $("copy").textContent = "Copy failed"; }
    setTimeout(() => ($("copy").textContent = "Copy link"), 1500);
  };

  let tabbed = false; // the focus was moved by keyboard, not by a click
  window.addEventListener("pointerdown", () => (tabbed = false), true);
  window.addEventListener("keydown", (e) => {
    if (e.key === "Tab") tabbed = true;
    if (e.target.closest("input:not([type=radio]), select, textarea")) return;
    // Leave browser shortcuts (Ctrl+R, Cmd+=, ...) alone.
    if (e.ctrlKey || e.metaKey || e.altKey) return;
    // Space on a button reached by keyboard presses that button.
    if (e.key === " " && tabbed && e.target.matches("button, a")) return;
    switch (e.key) {
      case " ": e.preventDefault(); $("pause").click(); break;
      case ".": $("step").click(); break;
      case "+": case "=": setSpeed(app.speed() * 1.25); break;
      case "-": setSpeed(app.speed() / 1.25); break;
      case "r": $("reset").click(); break;
      case "s": $("reseed").click(); break;
      default: return;
    }
  });

  // Respect reduced motion: start paused.
  if (window.matchMedia("(prefers-reduced-motion: reduce)").matches && !app.paused()) app.toggle_pause();

  setPauseLabel();
  if (!badLink) syncUrl();
  new ResizeObserver(() => { layout(); paint(); }).observe(canvas);
  // Moving the window to a screen with another pixel density changes
  // devicePixelRatio without resizing the canvas.
  const watchDpr = () => {
    // Optional call: Safari before 14 has no MediaQueryList.addEventListener.
    matchMedia(`(resolution: ${window.devicePixelRatio}dppx)`).addEventListener?.(
      "change", () => { layout(); paint(); watchDpr(); }, { once: true });
  };
  watchDpr();
  layout();

  let last = performance.now();
  function loop(now) {
    const dt = (now - last) / 1000;
    last = now;
    app.frame(dt);
    paint();
    requestAnimationFrame(loop);
  }
  requestAnimationFrame(loop);
}

// Tells style.css where the slider's thumb (28px wide) is.
function fillTrack(input) {
  const at = (input.value - input.min) / (input.max - input.min);
  input.style.setProperty("--at", `calc(14px + ${at} * (100% - 28px))`);
}

// Calls `apply` when the user changes the slider. Setting a parameter can
// restart the simulation, so a touch counts only once it has moved mostly
// sideways, or ends as a tap. One that moves up or down, or that the browser
// takes over to scroll the page (pointercancel), puts the slider back.
function onSlide(input, apply) {
  let start = null; // of a touch not yet decided
  input.addEventListener("pointerdown", (e) => {
    if (e.pointerType === "touch") start ??= { id: e.pointerId, x: e.clientX, y: e.clientY, value: input.value };
  });
  const moved = (e) => [Math.abs(e.clientX - start.x), Math.abs(e.clientY - start.y)];
  const accept = () => {
    const changed = input.value !== start.value;
    start = null;
    if (changed) apply();
  };
  const undo = () => {
    input.value = start.value;
    start = null;
    fillTrack(input);
  };
  input.addEventListener("pointermove", (e) => {
    if (e.pointerId !== start?.id) return;
    const [dx, dy] = moved(e);
    if (dx > 8 && dx > dy) accept();
  });
  input.addEventListener("pointerup", (e) => { if (e.pointerId === start?.id) (moved(e)[1] > 8 ? undo : accept)(); });
  input.addEventListener("pointercancel", (e) => { if (e.pointerId === start?.id) undo(); });
  input.addEventListener("input", () => (start ? fillTrack(input) : apply()));
}

function thumbnail(lines, color) {
  const c = document.createElement("canvas"), pitch = 5; // 70x40 CSS pixels, drawn at twice that
  c.width = 14 * 2 * pitch;
  c.height = 4 * 4 * pitch;
  const ctx = c.getContext("2d");
  ctx.fillStyle = color;
  lines.forEach((line, r) => [...line].forEach((ch, i) => {
    if (ch !== " ") dotSquares(ctx, ch.codePointAt(0), i * 2 * pitch, r * 4 * pitch, pitch);
  }));
  ctx.fillStyle = dotMask(ctx, pitch, "#000");
  ctx.globalCompositeOperation = "destination-out"; // keeps the thumbnail see-through
  ctx.fillRect(0, 0, c.width, c.height);
  return c;
}

function showError(msg) {
  $("error").textContent = msg;
  $("error").hidden = false;
}

main().catch((e) => {
  showError(`failed to start: ${e.message ?? e}`);
  console.error(e);
});
