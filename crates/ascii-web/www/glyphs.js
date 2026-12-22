// Braille, block and box-drawing glyphs are drawn as shapes so they tile
// exactly in any font; everything else uses the webfont.
// Decision recorded in the spec: Cascadia Mono + drawn glyphs.

const BRAILLE_DOTS = [
  [0, 0], [0, 1], [0, 2], [1, 0], [1, 1], [1, 2], [0, 3], [1, 3],
]; // bit i -> (dx, dy), Unicode dot order

// Dot radius as a fraction of the distance between dots: large enough that a
// line of dots reads as a line, small enough that single dots stay apart.
const DOT_RADIUS = 0.47;

export const isBraille = (cp) => cp >= 0x2800 && cp <= 0x28ff;

// Braille is drawn in two steps, because thousands of circles per frame are
// slow. First each raised dot is a plain square, `pitch` wide, in the current
// fillStyle; (x, y) is the cell's corner.
export function dotSquares(ctx, cp, x, y, pitch) {
  if (cp === 0x28ff) return ctx.fillRect(x, y, pitch * 2, pitch * 4);
  for (let bits = cp - 0x2800, i = 0; bits; bits >>= 1, i++) {
    if (bits & 1) ctx.fillRect(x + pitch * BRAILLE_DOTS[i][0], y + pitch * BRAILLE_DOTS[i][1], pitch, pitch);
  }
}

// Then one fill with this pattern, which is `background` with a round hole per
// dot, turns every square into a circle. The pattern repeats from (0, 0).
export function dotMask(ctx, pitch, background) {
  const tile = document.createElement("canvas");
  tile.width = tile.height = pitch;
  const t = tile.getContext("2d");
  t.fillStyle = background;
  t.fillRect(0, 0, pitch, pitch);
  t.globalCompositeOperation = "destination-out";
  t.beginPath();
  t.arc(pitch / 2, pitch / 2, pitch * DOT_RADIUS, 0, Math.PI * 2);
  t.fill();
  return ctx.createPattern(tile, "repeat");
}

// Box drawing: which arms reach the cell edge (left, right, up, down).
const BOX = {
  "─": "lr", "│": "ud", "┌": "rd", "┐": "ld", "└": "ru", "┘": "lu",
  "├": "udr", "┤": "udl", "┬": "lrd", "┴": "lru", "┼": "lrud",
};

// Block elements as [x0, y0, x1, y1] in cell fractions.
const BLOCKS = {
  "█": [0, 0, 1, 1], "▀": [0, 0, 1, 0.5], "▄": [0, 0.5, 1, 1],
  "▌": [0, 0, 0.5, 1], "▐": [0.5, 0, 1, 1],
};
const SHADES = { "░": 0.25, "▒": 0.5, "▓": 0.75 };

export function isDrawn(cp) {
  return cp >= 0x2500 && cp <= 0x259f;
}

// Draw the block or box glyph of cell (x, y, w, h) for code point cp with colour fg (CSS string).
// Returns false if the glyph is not one we draw, so the caller uses the font.
export function drawGlyph(ctx, cp, x, y, w, h, fg) {
  ctx.fillStyle = fg;
  const ch = String.fromCodePoint(cp);
  const arms = BOX[ch];
  if (arms) {
    const t = Math.max(1, Math.round(h * 0.07));
    const mx = Math.round(x + w / 2 - t / 2);
    const my = Math.round(y + h / 2 - t / 2);
    for (const a of arms) {
      if (a === "l") ctx.fillRect(x, my, mx - x + t, t);
      if (a === "r") ctx.fillRect(mx, my, x + w - mx, t);
      if (a === "u") ctx.fillRect(mx, y, t, my - y + t);
      if (a === "d") ctx.fillRect(mx, my, t, y + h - my);
    }
    return true;
  }
  const b = BLOCKS[ch];
  if (b) {
    const x0 = Math.round(x + b[0] * w), x1 = Math.round(x + b[2] * w);
    const y0 = Math.round(y + b[1] * h), y1 = Math.round(y + b[3] * h);
    ctx.fillRect(x0, y0, x1 - x0, y1 - y0);
    return true;
  }
  if (ch in SHADES) {
    ctx.globalAlpha = SHADES[ch];
    ctx.fillRect(x, y, w, h);
    ctx.globalAlpha = 1;
    return true;
  }
  return false;
}
