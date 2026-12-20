//! The canvas of a background, as page JavaScript a stage declares before
//! it uses it.

/// `createSurface`, `fitSurface`, `isFitted`, `wipeSurface`, `inksOf`,
/// `hasSameInks` and `watchSurface`.
///
/// A surface is the canvas, its 2D context (`pen`), its box in CSS pixels
/// and the pixel ratio of its backing store, at most two device pixels a
/// point, since more costs four times the fill for a picture nobody sees
/// sharper. A canvas cannot take a colour from a class, so its inks are
/// read from its own computed style: the hue on `color` and the neutral of
/// lines on `text-decoration-color`, which paints nothing on a canvas.
/// `watchSurface` calls `onResize` when the box or the density of the
/// screen changes, and `onTheme` when the page may have changed theme, and
/// gives back how to stop.
pub const SURFACE_JS: &str = r#"
const MAX_PIXEL_RATIO = 2;
const THEME_WATCH = {
  attributes: true,
  attributeFilter: ["class", "data-theme"],
};
const DARK_SCHEME = "(prefers-color-scheme: dark)";
function createSurface(canvas) {
  const pen = canvas.getContext("2d");
  if (!pen) {
    return null;
  }
  return { canvas, pen, width: 0, height: 0, pixelRatio: 1 };
}
function pixelRatioOf() {
  const devicePixelRatio = window.devicePixelRatio || 1;
  return Math.min(devicePixelRatio, MAX_PIXEL_RATIO);
}
function fitSurface(surface) {
  const { canvas, pen } = surface;
  const pixelRatio = pixelRatioOf();
  const width = canvas.clientWidth;
  const height = canvas.clientHeight;
  const deviceWidth = width * pixelRatio;
  const deviceHeight = height * pixelRatio;
  surface.width = width;
  surface.height = height;
  surface.pixelRatio = pixelRatio;
  canvas.width = Math.round(deviceWidth);
  canvas.height = Math.round(deviceHeight);
  pen.setTransform(pixelRatio, 0, 0, pixelRatio, 0, 0);
}
function isFitted(surface) {
  const { canvas } = surface;
  const hasWidth = surface.width === canvas.clientWidth;
  const hasHeight = surface.height === canvas.clientHeight;
  const hasRatio = surface.pixelRatio === pixelRatioOf();
  const hasSize = hasWidth && hasHeight;
  return hasSize && hasRatio;
}
function wipeSurface(surface) {
  surface.pen.globalAlpha = 1;
  surface.pen.clearRect(0, 0, surface.width, surface.height);
}
function inksOf(canvas) {
  const style = getComputedStyle(canvas);
  return { hue: style.color, line: style.textDecorationColor };
}
function hasSameInks(first, second) {
  const hasSameHue = first.hue === second.hue;
  const hasSameLine = first.line === second.line;
  return hasSameHue && hasSameLine;
}
function densityQueryOf() {
  return `(resolution: ${window.devicePixelRatio}dppx)`;
}
function watchSurface(canvas, onResize, onTheme) {
  const sizeObserver = new ResizeObserver(() => onResize());
  const themeObserver = new MutationObserver(() => onTheme());
  const scheme = window.matchMedia(DARK_SCHEME);
  let density = window.matchMedia(densityQueryOf());
  function onScheme() {
    onTheme();
  }
  function onDensity() {
    density.removeEventListener("change", onDensity);
    density = window.matchMedia(densityQueryOf());
    density.addEventListener("change", onDensity);
    onResize();
  }
  sizeObserver.observe(canvas);
  themeObserver.observe(document.documentElement, THEME_WATCH);
  themeObserver.observe(document.body, THEME_WATCH);
  scheme.addEventListener("change", onScheme);
  density.addEventListener("change", onDensity);
  return () => {
    sizeObserver.disconnect();
    themeObserver.disconnect();
    scheme.removeEventListener("change", onScheme);
    density.removeEventListener("change", onDensity);
  };
}
"#;
