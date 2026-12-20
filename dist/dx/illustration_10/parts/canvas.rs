/// Drawing on a canvas, as page JavaScript a scene script declares before
/// it uses it: Dioxus desktop and mobile run Rust outside the webview.
///
/// `penOf(canvas, width, height)` sizes the backing store of a canvas for
/// the screen, at most two device pixels a point, since more costs four
/// times the fill for a picture nobody sees sharper, and hands back a pen
/// that draws in CSS pixels. `tokenOf(element, token)` reads a theme token
/// where the element stands, or its text colour when the token is not set.
/// `watchTheme(onChange)` tells a canvas, which holds the colours it was
/// drawn with, when the theme of the page changes, and gives back how to
/// stop.
pub const CANVAS_JS: &str = r#"
const MAX_PIXEL_RATIO = 2;
function pixelRatioOf() {
  const screenRatio = window.devicePixelRatio || 1;
  return Math.min(screenRatio, MAX_PIXEL_RATIO);
}
function penOf(canvas, width, height) {
  const ratio = pixelRatioOf();
  const pixelWidth = Math.round(width * ratio);
  const pixelHeight = Math.round(height * ratio);
  if (canvas.width !== pixelWidth) {
    canvas.width = pixelWidth;
  }
  if (canvas.height !== pixelHeight) {
    canvas.height = pixelHeight;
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
