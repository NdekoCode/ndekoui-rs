use dioxus::prelude::*;
use ndekoui_dioxus::motion::use_page_script;
use ndekoui_dioxus::{cn, use_id, use_prefers_reduced_motion};

/// A place in the lens's box, in pixels from its top left corner.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LensPosition {
    pub x: f64,
    pub y: f64,
}

const RESTING_SCALE: f64 = 0.9;

/// The typed properties the lens moves on, which the script sets on its
/// root.
const LENS_X: &str = "--ndekoui-lens-x";
const LENS_Y: &str = "--ndekoui-lens-y";
const LENS_SCALE: &str = "--ndekoui-lens-scale";
const LENS_OPENNESS: &str = "--ndekoui-lens-openness";

const ROOT_CLASS: &str = "focus-visible:outline-ring relative cursor-zoom-in touch-pan-y overflow-hidden rounded-xl outline-none focus-visible:outline-2 focus-visible:outline-offset-2";

const RING_CLASS: &str = "hairline-ring ring-card/80 pointer-events-none absolute top-0 left-0 rounded-full shadow-[0_8px_24px_-6px_rgb(0_0_0/0.3)]";

/// Shows the lens under the pointer or for the keyboard, and moves it. The
/// component tells it whether motion is reduced.
const MAGNIFY: &str = r#"
const restingScale = __RESTING_SCALE__;
const alwaysVisible = __ALWAYS_VISIBLE__;
const easing = 'cubic-bezier(0.23, 1, 0.32, 1)';
const directions = {
  ArrowLeft: [-1, 0],
  ArrowRight: [1, 0],
  ArrowUp: [0, -1],
  ArrowDown: [0, 1],
};
registerProperty('__X__', '<length>', true, '0px');
registerProperty('__Y__', '<length>', true, '0px');
registerProperty('__SCALE__', '<number>', true, '1');
registerProperty('__OPENNESS__', '<number>', true, '0');
let [x, y] = __POSITION__ ?? [element.clientWidth / 2, element.clientHeight / 2];
let isGliding = false;
let isShown = alwaysVisible;
let isPointerInside = false;
let isKeyboardActive = false;
let reducesMotion = false;
let hasTransitions = false;
function draw() {
  const hasFullSize = isShown || reducesMotion;
  let glideMs = 0;
  if (isGliding) {
    glideMs = 160;
  }
  let fadeMs = 120;
  let scale = restingScale;
  if (isShown) {
    fadeMs = 180;
  }
  if (hasFullSize) {
    scale = 1;
  }
  const transitions = [
    `__X__ ${glideMs}ms ${easing}`,
    `__Y__ ${glideMs}ms ${easing}`,
    `__SCALE__ ${fadeMs}ms ${easing}`,
    `__OPENNESS__ ${fadeMs}ms ${easing}`,
  ];
  if (hasTransitions) {
    element.style.transition = transitions.join(',');
  }
  element.style.setProperty('__X__', `${x}px`);
  element.style.setProperty('__Y__', `${y}px`);
  element.style.setProperty('__SCALE__', scale);
  element.style.setProperty('__OPENNESS__', Number(isShown));
}
function setShown(value) {
  isShown = value;
  draw();
}
function followPointer(event) {
  const rect = element.getBoundingClientRect();
  isGliding = false;
  x = event.clientX - rect.left;
  y = event.clientY - rect.top;
  draw();
}
function showForPointer(event) {
  followPointer(event);
  isPointerInside = true;
  setShown(true);
}
function enter(event) {
  if (event.pointerType !== 'touch') {
    showForPointer(event);
  }
}
function leave() {
  isPointerInside = false;
  setShown(isKeyboardActive || alwaysVisible);
}
function showForKeyboard() {
  if (!element.matches(':focus-visible')) {
    return;
  }
  isKeyboardActive = true;
  setShown(true);
}
function hideForKeyboard() {
  isKeyboardActive = false;
  setShown(isPointerInside || alwaysVisible);
}
function currentOf(property) {
  const text = getComputedStyle(element).getPropertyValue(property);
  return Number.parseFloat(text) || 0;
}
function clamp(value, max) {
  const atLeastMin = Math.max(value, 0);
  return Math.min(atLeastMin, max);
}
function moveWithKeys(event) {
  if (event.key === 'Escape') {
    hideForKeyboard();
    return;
  }
  const direction = directions[event.key];
  if (!direction) {
    return;
  }
  event.preventDefault();
  let step = 12;
  if (event.shiftKey) {
    step = 48;
  }
  const movedX = currentOf('__X__') + direction[0] * step;
  const movedY = currentOf('__Y__') + direction[1] * step;
  x = clamp(movedX, element.clientWidth);
  y = clamp(movedY, element.clientHeight);
  isGliding = !reducesMotion;
  isKeyboardActive = true;
  setShown(true);
}
onTold = (message) => {
  reducesMotion = message === 'still';
  draw();
};
draw();
// The first values land at once: only later ones move.
getComputedStyle(element).getPropertyValue('__OPENNESS__');
hasTransitions = true;
dioxus.send(true);
listen(element, 'pointerenter', enter);
listen(element, 'pointermove', followPointer);
listen(element, 'pointerleave', leave);
listen(element, 'pointerdown', showForPointer);
listen(element, 'focusin', showForKeyboard);
listen(element, 'focusout', hideForKeyboard);
listen(element, 'keydown', moveWithKeys, { passive: false });
"#;

/// The position given to the script: `null` for the centre.
fn position_text_of(position: Option<LensPosition>) -> String {
    let Some(LensPosition { x, y }) = position else {
        return "null".to_string();
    };
    format!("[{x}, {y}]")
}

fn script_of(position: Option<LensPosition>, always_visible: bool) -> String {
    let source = MAGNIFY.replace("__POSITION__", &position_text_of(position));
    let source = source.replace("__ALWAYS_VISIBLE__", &always_visible.to_string());
    let source = source.replace("__RESTING_SCALE__", &RESTING_SCALE.to_string());
    let source = source.replace("__X__", LENS_X);
    let source = source.replace("__Y__", LENS_Y);
    let source = source.replace("__SCALE__", LENS_SCALE);
    source.replace("__OPENNESS__", LENS_OPENNESS)
}

fn order_of(reduces_motion: bool) -> &'static str {
    if reduces_motion {
        return "still";
    }
    "moves"
}

fn scale_of(is_shown: bool) -> f64 {
    if is_shown {
        return 1.0;
    }
    RESTING_SCALE
}

/// The transform of the ring on the server, each part at rest left out as
/// motion does.
fn first_ring_transform_of(x: f64, y: f64, scale: f64) -> String {
    let mut parts = Vec::new();
    if x != 0.0 {
        parts.push(format!("translateX({x}px)"));
    }
    if y != 0.0 {
        parts.push(format!("translateY({y}px)"));
    }
    if scale != 1.0 {
        parts.push(format!("scale({scale})"));
    }
    if parts.is_empty() {
        return "none".to_string();
    }
    parts.join(" ")
}

/// The styles of the lens's three layers.
struct LensStyles {
    glass: String,
    zoom: String,
    ring: String,
}

/// The lens at rest, as the server draws it.
fn first_styles_of(position: LensPosition, size: f64, zoom: f64, is_shown: bool) -> LensStyles {
    let LensPosition { x, y } = position;
    let radius = size / 2.0;
    let scale = scale_of(is_shown);
    let shown_radius = radius * scale;
    let openness = u8::from(is_shown);
    let transform = first_ring_transform_of(x - radius, y - radius, scale);
    LensStyles {
        glass: format!("clip-path:circle({shown_radius}px at {x}px {y}px);opacity:{openness}"),
        zoom: format!("transform-origin:{x}px {y}px;transform:scale({zoom})"),
        ring: format!("width:{size}px;height:{size}px;opacity:{openness};transform:{transform}"),
    }
}

/// The lens on the properties the script moves.
fn moving_styles_of(size: f64, zoom: f64) -> LensStyles {
    let radius = size / 2.0;
    LensStyles {
        glass: format!(
            "clip-path:circle(calc(var({LENS_SCALE}) * {radius}px) at var({LENS_X}) var({LENS_Y}));opacity:var({LENS_OPENNESS})"
        ),
        zoom: format!("transform-origin:var({LENS_X}) var({LENS_Y});transform:scale({zoom})"),
        ring: format!(
            "width:{size}px;height:{size}px;opacity:var({LENS_OPENNESS});transform:translateX(calc(var({LENS_X}) - {radius}px)) translateY(calc(var({LENS_Y}) - {radius}px)) scale(var({LENS_SCALE}))"
        ),
    }
}

/// A magnifier over its content, under the pointer or moved with the arrow
/// keys, and hidden with Escape. Under reduced motion it only fades.
#[component]
pub fn Lens(
    children: Element,
    /// How many times larger the content shows.
    #[props(default = 2.0)]
    zoom: f64,
    /// The width of the lens, in pixels.
    #[props(default = 160.0)]
    size: f64,
    /// Where the lens starts: by default, at the centre.
    default_position: Option<LensPosition>,
    /// Keeps the lens shown when nothing points at it.
    #[props(default)]
    always_visible: bool,
    /// The accessible name of the magnifier.
    #[props(into, default = "Magnifier".to_string())]
    label: String,
    #[props(into)] class: Option<String>,
) -> Element {
    let hint_id = use_id();
    let prefers_reduced_motion = use_prefers_reduced_motion();
    let mut is_moving = use_signal(|| false);
    let source = script_of(default_position, always_visible);
    let page = use_page_script(&source, move |has_started: bool| is_moving.set(has_started));
    page.tell(order_of(prefers_reduced_motion()));
    let first_position = default_position.unwrap_or_default();
    let mut styles = first_styles_of(first_position, size, zoom, always_visible);
    if is_moving() {
        styles = moving_styles_of(size, zoom);
    }
    let caller_class = class.unwrap_or_default();
    let root_class = cn(&[ROOT_CLASS, &caller_class]);

    rsx! {
        div {
            role: "group",
            "aria-roledescription": "magnifier",
            "aria-label": label,
            "aria-describedby": "{hint_id}",
            tabindex: "0",
            class: root_class,
            "data-ndekoui-script": page.mark(),
            onmounted: move |event| page.on_mounted(event),
            {children.clone()}
            div {
                "aria-hidden": "true",
                inert: true,
                class: "pointer-events-none absolute inset-0",
                style: styles.glass,
                div { class: "size-full", style: styles.zoom, {children} }
            }
            div { "aria-hidden": "true", class: RING_CLASS, style: styles.ring }
            span { id: "{hint_id}", class: "sr-only",
                "Use the arrow keys to move the magnifier, and Escape to hide it"
            }
        }
    }
}
