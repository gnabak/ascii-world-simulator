// Page glue: owns the canvas, timing and controls. All simulation and
// rendering logic is in Rust (ascii-web/src/app.rs).
import init, { WebApp } from "./pkg/ascii_web.js";
import { drawGlyph, isDrawn } from "./glyphs.js";

const FONT_PX = 15;
const LINE = 1.2; // cell height as a multiple of the font size
const NO_COLOR = 0xffffffff;
const DEFAULT_FG = "#d6dbe2";
const BG = "#0d0f12";

const $ = (id) => document.getElementById(id);
const hex = (c) => "#" + c.toString(16).padStart(6, "0");

async function main() {
  await init();
  await document.fonts.load(`${FONT_PX}px "Cascadia Mono"`).catch(() => {});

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

  const canvas = $("screen");
  const ctx = canvas.getContext("2d", { alpha: false });
  let cellW = 0, cellH = 0, dpr = 1;

  function layout() {
    dpr = window.devicePixelRatio || 1;
    const rect = canvas.getBoundingClientRect();
    canvas.width = Math.max(1, Math.floor(rect.width * dpr));
    canvas.height = Math.max(1, Math.floor(rect.height * dpr));
    ctx.font = `${FONT_PX * dpr}px "Cascadia Mono", ui-monospace, monospace`;
    ctx.textBaseline = "middle";
    cellW = ctx.measureText("M").width;
    cellH = Math.round(FONT_PX * LINE * dpr);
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
    for (let r = 0; r < rows; r++) {
      for (let c = 0; c < cols; c++) {
        const i = r * cols + c;
        const cp = chars[i];
        const x = ox + c * cellW, y = oy + r * cellH;
        if (bg[i] !== NO_COLOR) {
          ctx.fillStyle = hex(bg[i]);
          ctx.fillRect(x, y, Math.ceil(cellW), cellH);
        }
        if (cp === 32) continue;
        const color = fg[i] === NO_COLOR ? DEFAULT_FG : hex(fg[i]);
        if (isDrawn(cp) && drawGlyph(ctx, cp, x, y, cellW, cellH, color)) continue;
        ctx.fillStyle = color;
        ctx.fillText(String.fromCodePoint(cp), x, y + cellH / 2);
      }
    }
    $("hud").textContent = app.hud();
    canvas.setAttribute("aria-label", `${$("title").textContent}. ${app.hud()}`);
  }

  // ---- controls ----
  const info = JSON.parse(app.params_json());
  $("title").textContent = info.title;
  $("blurb").textContent = info.blurb;
  document.title = `${info.title} · ascii-world-simulator`;

  for (const e of JSON.parse(WebApp.experiments_json())) {
    const a = document.createElement("a");
    a.href = `?exp=${e.id}`;
    a.textContent = e.title.toLowerCase();
    if (e.id === info.id) a.setAttribute("aria-current", "page");
    $("experiments").append(a);
  }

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

  for (const m of ["braille", "ramp", "half"]) {
    const b = document.createElement("button");
    b.textContent = m;
    b.setAttribute("role", "radio");
    b.dataset.mode = m;
    b.onclick = () => { app.set_mode(m); syncModes(); syncUrl(); paint(); };
    $("modes").append(b);
  }
  function syncModes() {
    for (const b of $("modes").children) b.setAttribute("aria-checked", String(b.dataset.mode === app.mode()));
  }

  for (const p of info.params) {
    const wrap = document.createElement("label");
    wrap.className = "param";
    const name = document.createElement("span");
    name.className = "name";
    const out = document.createElement("output");
    name.append(`${p.label}${p.unit ? ` (${p.unit})` : ""}`, out);
    let input;
    if (p.kind === "float" || p.kind === "int") {
      input = Object.assign(document.createElement("input"), { type: "range", min: p.min, max: p.max, step: p.step, value: p.value });
      // At most 4 decimals (more if the step has them), trailing zeros
      // dropped: 8/3 reads 2.6667 rather than 2.6666666666666665, and 9.81
      // stays 9.81 on a 0.1 step.
      const digits = Math.max(4, (String(p.step).split(".")[1] ?? "").length);
      const show = (v) => (out.textContent = String(Number(Number(v).toFixed(digits))));
      show(p.value);
      input.oninput = () => {
        try { app.set_param(p.key, input.value); show(input.value); }
        catch (e) { out.textContent = "invalid"; return; }
        syncUrl();
        paint();
      };
    } else if (p.kind === "bool") {
      input = Object.assign(document.createElement("input"), { type: "checkbox", checked: p.value });
      input.onchange = () => { app.set_param(p.key, input.checked ? "1" : "0"); syncUrl(); paint(); };
    } else {
      input = document.createElement("select");
      p.options.forEach((o, i) => input.append(new Option(o, o, false, i === p.value)));
      input.onchange = () => { app.set_param(p.key, input.value); syncUrl(); paint(); };
    }
    wrap.append(name, input);
    $("params").append(wrap);
  }

  const setPauseLabel = () => ($("pause").textContent = app.paused() ? "play" : "pause");
  const setSpeed = (s) => {
    const v = app.set_speed(s);
    $("speed").value = v;
    $("speed-out").textContent = `${v.toFixed(1)}x`;
  };
  $("pause").onclick = () => { app.toggle_pause(); setPauseLabel(); };
  $("step").onclick = () => { app.step_once(); paint(); };
  $("reset").onclick = () => { app.reset(); paint(); };
  $("reseed").onclick = () => { app.reseed(BigInt(Math.floor(Math.random() * 2 ** 32))); syncUrl(); paint(); };
  $("speed").oninput = () => setSpeed(Number($("speed").value));
  $("copy").onclick = async () => {
    // Built from the app, not location.href, which may lag a moment behind (see syncUrl).
    const link = `${location.origin}${location.pathname}?${app.query()}`;
    try { await navigator.clipboard.writeText(link); $("copy").textContent = "copied"; }
    catch { $("copy").textContent = "copy failed"; }
    setTimeout(() => ($("copy").textContent = "copy link"), 1500);
  };

  window.addEventListener("keydown", (e) => {
    if (e.target.closest("input, select, textarea")) return;
    // Leave browser shortcuts (Ctrl+R, Cmd+=, ...) alone, and let a focused
    // button handle its own Space and Enter.
    if (e.ctrlKey || e.metaKey || e.altKey) return;
    // Only keyboard focus counts: a mouse click also focuses a button in
    // most browsers, and Space after a click should still pause.
    if (e.target.closest("button, a")?.matches(":focus-visible") && (e.key === " " || e.key === "Enter")) return;
    const modes = ["braille", "ramp", "half"];
    switch (e.key) {
      case " ": e.preventDefault(); $("pause").click(); break;
      case ".": $("step").click(); break;
      case "+": case "=": setSpeed(app.speed() * 1.25); break;
      case "-": setSpeed(app.speed() / 1.25); break;
      case "r": $("reset").click(); break;
      case "s": $("reseed").click(); break;
      case "m": app.set_mode(modes[(modes.indexOf(app.mode()) + 1) % 3]); syncModes(); syncUrl(); paint(); break;
      default: return;
    }
  });

  // Respect reduced motion: start paused.
  if (window.matchMedia("(prefers-reduced-motion: reduce)").matches && !app.paused()) app.toggle_pause();

  syncModes();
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

function showError(msg) {
  $("error").textContent = msg;
  $("error").hidden = false;
}

main().catch((e) => {
  showError(`failed to start: ${e.message ?? e}`);
  console.error(e);
});
