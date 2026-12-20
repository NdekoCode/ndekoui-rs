use dioxus::document::{Eval, EvalError};
use dioxus::prelude::*;

/// Draws the placeholder in the page's card, brand and info colours and
/// sends it as a PNG data URL (null without a canvas), then again each time
/// the theme's classes change, until it receives anything.
const DRAW_PLACEHOLDER: &str = r#"
const root = document.documentElement;
const width = 1200;
const height = 800;
const washAlpha = 0.35;
const fullTurn = Math.PI * 2;
const brandCircle = { x: 840, y: 280, radius: 150, alpha: 0.45 };
const infoCircle = { x: 360, y: 640, radius: 260, alpha: 0.3 };
let drawnKey = null;
const tokenOf = (styles, name) => styles.getPropertyValue(name).trim();
const fillCircle = (context, circle, color) => {
  context.globalAlpha = circle.alpha;
  context.fillStyle = color;
  context.beginPath();
  context.arc(circle.x, circle.y, circle.radius, 0, fullTurn);
  context.fill();
};
const draw = () => {
  const styles = getComputedStyle(root);
  const base = tokenOf(styles, "--card");
  const brand = tokenOf(styles, "--primary");
  const info = tokenOf(styles, "--info");
  const canvas = document.createElement("canvas");
  canvas.width = width;
  canvas.height = height;
  const context = canvas.getContext("2d");
  if (!context) {
    return null;
  }
  context.fillStyle = base;
  context.fillRect(0, 0, width, height);
  const wash = context.createLinearGradient(0, 0, width, height);
  wash.addColorStop(0, brand);
  wash.addColorStop(1, info);
  context.globalAlpha = washAlpha;
  context.fillStyle = wash;
  context.fillRect(0, 0, width, height);
  fillCircle(context, brandCircle, brand);
  fillCircle(context, infoCircle, info);
  return canvas.toDataURL("image/png");
};
const follow = () => {
  const key = root.className;
  if (key === drawnKey) {
    return;
  }
  drawnKey = key;
  dioxus.send(draw());
};
follow();
const observer = new MutationObserver(follow);
observer.observe(root, { attributes: true, attributeFilter: ["class", "style", "data-theme"] });
await dioxus.recv();
observer.disconnect();
"#;

/// Takes each placeholder the page draws for as long as the cropper lives.
async fn follow_placeholder(mut image: Signal<Option<String>>, mut page: Eval) {
    loop {
        let received = page.recv::<Option<String>>().await;
        match received {
            Ok(url) => image.set(url),
            Err(EvalError::Finished | EvalError::Unsupported) => return,
            Err(_) => continue,
        }
    }
}

/// The placeholder image the croppers show, drawn in the page's theme: none
/// on the server and until the page has loaded, then a PNG data URL, drawn
/// again when the theme changes.
pub fn use_placeholder_image() -> Option<String> {
    let image = use_signal(|| None::<String>);
    let mut page = use_hook(|| CopyValue::new(None::<Eval>));
    // Effects run once the page has the render, and never on the server.
    use_effect(move || {
        let follow = document::eval(DRAW_PLACEHOLDER);
        page.set(Some(follow));
        spawn(follow_placeholder(image, follow));
    });
    use_drop(move || {
        let follow = page.try_peek().map(|follow| *follow);
        if let Ok(Some(follow)) = follow {
            let _ = follow.send(false);
        }
    });
    image()
}
