//! The painting of the glyph field, as page JavaScript: Dioxus desktop and
//! mobile run Rust outside the webview, so the canvas is drawn in the page.

/// `inkGlyphs`, `measure` and `paint`, with `REST_ALPHA` and `RIPPLE_MS`,
/// declared for the engine that follows them.
pub const GLYPH_PAINT_JS: &str = r#"
const CELL_PX = 22;
const HALF_CELL_PX = CELL_PX / 2;
const GLYPH_PX = 12;
const SPRITE_PX = 16;
const HALF_SPRITE_PX = SPRITE_PX / 2;
const GLYPHS = ['·', '+', '/'];
const DOT_SHARE = 62;
const DOT_OR_PLUS_SHARE = 86;
const LENS_RADIUS_PX = 150;
const LENS_INK = 0.6;
const RIPPLE_MS = 1500;
const RIPPLE_SPEED_PX = 560;
const RIPPLE_HALF_BAND_PX = 27;
const RIPPLE_PUSH_PX = 5;
const RIPPLE_INK = 0.55;
const MAX_PIXEL_RATIO = 2;
const REST_ALPHA = 0.01;

function glyphIndexOf(column, row) {
  const columnHash = Math.imul(column, 73856093);
  const rowHash = Math.imul(row, 19349663);
  const mixed = Math.imul(columnHash ^ rowHash, 2654435761);
  const positive = mixed >>> 0;
  const share = positive % 100;
  if (share < DOT_SHARE) {
    return 0;
  }
  if (share < DOT_OR_PLUS_SHARE) {
    return 1;
  }
  return 2;
}

function spriteOf(glyph, ink, face, pixelRatio) {
  const sprite = document.createElement('canvas');
  const side = Math.round(SPRITE_PX * pixelRatio);
  sprite.width = side;
  sprite.height = side;
  const pen = sprite.getContext('2d');
  if (!pen) {
    return sprite;
  }
  const fontSize = GLYPH_PX * pixelRatio;
  const middle = side / 2;
  pen.font = `${fontSize}px ${face}`;
  pen.textAlign = 'center';
  pen.textBaseline = 'middle';
  pen.fillStyle = ink;
  pen.fillText(glyph, middle, middle);
  return sprite;
}

function inkGlyphs(surface) {
  const style = getComputedStyle(surface.canvas);
  surface.sprites = GLYPHS.map((glyph) =>
    spriteOf(glyph, style.color, style.fontFamily, surface.pixelRatio)
  );
}

function measure(surface) {
  const box = surface.canvas.getBoundingClientRect();
  const devicePixelRatio = window.devicePixelRatio || 1;
  const pixelRatio = Math.min(devicePixelRatio, MAX_PIXEL_RATIO);
  const deviceWidth = box.width * pixelRatio;
  const deviceHeight = box.height * pixelRatio;
  surface.width = box.width;
  surface.height = box.height;
  surface.pixelRatio = pixelRatio;
  surface.canvas.width = Math.round(deviceWidth);
  surface.canvas.height = Math.round(deviceHeight);
  surface.pen.setTransform(pixelRatio, 0, 0, pixelRatio, 0, 0);
  surface.inked = [];
  inkGlyphs(surface);
}

function cellAt(position) {
  return Math.floor(position / CELL_PX);
}

function cellsAround(centre, reach, extent) {
  const lowest = cellAt(centre - reach);
  const highest = cellAt(centre + reach);
  const lastCell = cellAt(extent);
  const first = Math.max(0, lowest);
  const last = Math.min(lastCell, highest);
  return { first, last };
}

function centreOf(cell) {
  const start = cell * CELL_PX;
  return start + HALF_CELL_PX;
}

function stamp(surface, column, row, x, y, ink) {
  const glyphIndex = glyphIndexOf(column, row);
  const sprite = surface.sprites[glyphIndex];
  if (!sprite) {
    return;
  }
  surface.pen.globalAlpha = ink;
  surface.pen.drawImage(
    sprite,
    x - HALF_SPRITE_PX,
    y - HALF_SPRITE_PX,
    SPRITE_PX,
    SPRITE_PX
  );
}

function patchAround(x, y, reach) {
  const margin = reach + SPRITE_PX;
  const left = x - margin;
  const top = y - margin;
  const side = margin * 2;
  return { x: left, y: top, side };
}

function wipe(surface) {
  surface.pen.globalAlpha = 1;
  for (const patch of surface.inked) {
    surface.pen.clearRect(patch.x, patch.y, patch.side, patch.side);
  }
  surface.inked = [];
}

function paintLens(surface, lens) {
  if (lens.alpha <= REST_ALPHA) {
    return;
  }
  const patch = patchAround(lens.x, lens.y, LENS_RADIUS_PX);
  surface.inked.push(patch);
  const columns = cellsAround(lens.x, LENS_RADIUS_PX, surface.width);
  const rows = cellsAround(lens.y, LENS_RADIUS_PX, surface.height);
  for (let row = rows.first; row <= rows.last; row += 1) {
    for (let column = columns.first; column <= columns.last; column += 1) {
      const x = centreOf(column);
      const y = centreOf(row);
      const offsetX = x - lens.x;
      const offsetY = y - lens.y;
      const distance = Math.hypot(offsetX, offsetY);
      if (distance >= LENS_RADIUS_PX) {
        continue;
      }
      const farness = distance / LENS_RADIUS_PX;
      const closeness = 1 - farness;
      const softness = closeness * closeness;
      const shown = softness * lens.alpha;
      const ink = shown * LENS_INK;
      stamp(surface, column, row, x, y, ink);
    }
  }
}

function paintRipple(surface, ripple, now) {
  const age = now - ripple.startedAt;
  const spent = age / RIPPLE_MS;
  const life = 1 - spent;
  const seconds = age / 1000;
  const radius = seconds * RIPPLE_SPEED_PX;
  const reach = radius + RIPPLE_HALF_BAND_PX;
  const inkedReach = reach + RIPPLE_PUSH_PX;
  const patch = patchAround(ripple.x, ripple.y, inkedReach);
  surface.inked.push(patch);
  const columns = cellsAround(ripple.x, reach, surface.width);
  const rows = cellsAround(ripple.y, reach, surface.height);
  for (let row = rows.first; row <= rows.last; row += 1) {
    for (let column = columns.first; column <= columns.last; column += 1) {
      const x = centreOf(column);
      const y = centreOf(row);
      const offsetX = x - ripple.x;
      const offsetY = y - ripple.y;
      const distance = Math.hypot(offsetX, offsetY);
      const gap = Math.abs(distance - radius);
      if (gap >= RIPPLE_HALF_BAND_PX) {
        continue;
      }
      const offCrest = gap / RIPPLE_HALF_BAND_PX;
      const crest = 1 - offCrest;
      const strength = crest * life;
      const pushPx = strength * RIPPLE_PUSH_PX;
      const pushShare = pushPx / Math.max(distance, 1);
      const pushX = offsetX * pushShare;
      const pushY = offsetY * pushShare;
      const pushedX = x + pushX;
      const pushedY = y + pushY;
      const ink = strength * RIPPLE_INK;
      stamp(surface, column, row, pushedX, pushedY, ink);
    }
  }
}

function paint(surface, lens, ripples, now) {
  wipe(surface);
  paintLens(surface, lens);
  for (const ripple of ripples) {
    paintRipple(surface, ripple, now);
  }
}
"#;
