/// Drawing on a canvas, as page JavaScript a script declares before it
/// uses it: Dioxus desktop and mobile run Rust outside the webview.
///
/// `penOf(canvas, size)` sizes the backing store for `size` points on this
/// screen, at most two device pixels a point, since more costs four times
/// the fill for a picture nobody sees sharper, and gives the 2D context
/// scaled to points. `tokenOf(element, token)` reads a CSS custom
/// property, or the text colour when it is not set. `watchTheme(onChange)`
/// tells a canvas, which holds the colours it was drawn with, when the
/// theme of the page changes, and gives back how to stop.
pub const CANVAS_JS: &str = r#"
const MAX_PIXEL_RATIO = 2;
function pixelRatioOf() {
  const screenRatio = window.devicePixelRatio || 1;
  return Math.min(screenRatio, MAX_PIXEL_RATIO);
}
function penOf(canvas, size) {
  const ratio = pixelRatioOf();
  const pixels = Math.round(size * ratio);
  if (canvas.width !== pixels) {
    canvas.width = pixels;
    canvas.height = pixels;
  }
  const pen = canvas.getContext("2d");
  pen?.setTransform(ratio, 0, 0, ratio, 0, 0);
  return pen;
}
function tokenOf(element, token) {
  const styles = getComputedStyle(element);
  const value = styles.getPropertyValue(token).trim();
  return value || styles.color;
}
function watchTheme(onChange) {
  const observer = new MutationObserver(onChange);
  observer.observe(document.documentElement, {
    attributes: true,
    attributeFilter: ["class", "style", "data-theme"],
  });
  return () => observer.disconnect();
}
"#;
