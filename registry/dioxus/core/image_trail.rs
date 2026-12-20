use dioxus::prelude::*;
use ndekoui_dioxus::motion::use_page_script;
use ndekoui_dioxus::{cn, use_prefers_reduced_motion};

const DEFAULT_DISTANCE: f64 = 80.0;

const DEFAULT_MAX_VISIBLE: usize = 5;

/// How long an image stays when `lifetime` is not given, in milliseconds.
const DEFAULT_LIFETIME: u64 = 900;

const ROOT_CLASS: &str = "relative isolate overflow-hidden";

const IMAGE_CLASS: &str = "h-40 w-32 max-w-none -translate-x-1/2 -translate-y-1/2 rounded-lg object-cover shadow-[0_1px_2px_rgb(0_0_0/0.08)]";

/// An image the trail draws.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ImageTrailImage {
    pub src: String,
}

/// Between two addresses handed to the script: no address holds one.
const ADDRESS_BREAK: &str = "\n";

/// Drops an image each time the pointer has moved `distance` pixels. The
/// addresses of the images come through `onTold`.
const DRAW_TRAIL: &str = r#"
const distance = __DISTANCE__;
const maxVisible = __MAX_VISIBLE__;
const lifetime = __LIFETIME__;
const persists = __PERSISTS__;
const easing = "cubic-bezier(0.23, 1, 0.32, 1)";
const enterFrames = [
  { opacity: 0, transform: "scale(0.9)" },
  { opacity: 1, transform: "scale(1)" },
];
const exitFrames = [{ opacity: 0, transform: "scale(0.82)" }];
const slots = Array.from(element.firstElementChild.children);
const timers = new Map();
let sources = [];
let last = null;
let spawnCount = 0;

function settle(slot) {
  clearTimeout(timers.get(slot));
  timers.delete(slot);
  for (const animation of slot.getAnimations()) {
    animation.cancel();
  }
}
function reset() {
  slots.forEach(settle);
  last = null;
  spawnCount = 0;
}
function preload(source) {
  const picture = new Image();
  picture.src = source;
}
onTold = (message) => {
  reset();
  sources = message.split("\n").filter(Boolean);
  sources.forEach(preload);
};
onClose(reset);

function retire(slot) {
  slot.animate(exitFrames, { duration: 200, easing, fill: "forwards" });
}
function spawn(x, y) {
  const slot = slots[spawnCount % slots.length];
  if (!slot) {
    return;
  }
  const source = sources[spawnCount % sources.length];
  const picture = slot.firstElementChild;
  settle(slot);
  if (picture.getAttribute("src") !== source) {
    picture.src = source;
  }
  slot.style.translate = `${x}px ${y}px`;
  slot.style.zIndex = String(spawnCount + 1);
  slot.animate(enterFrames, { duration: 240, easing, fill: "forwards" });
  if (spawnCount >= maxVisible) {
    retire(slots[(spawnCount - maxVisible) % slots.length]);
  }
  if (!persists) {
    timers.set(slot, setTimeout(() => retire(slot), lifetime));
  }
  spawnCount += 1;
}
function hasMovedFarEnough(x, y) {
  return !last || Math.hypot(x - last.x, y - last.y) >= distance;
}
listen(element, "pointermove", (event) => {
  if (event.pointerType === "touch" || sources.length === 0) {
    return;
  }
  const bounds = element.getBoundingClientRect();
  const x = event.clientX - bounds.left;
  const y = event.clientY - bounds.top;
  if (hasMovedFarEnough(x, y)) {
    last = { x, y };
    spawn(x, y);
  }
});
listen(element, "pointerleave", () => {
  last = null;
});
"#;

/// Twice the images shown at once: a leaving image keeps its slot.
fn slot_count_of(max_visible: usize) -> usize {
    max_visible * 2
}

/// The addresses of the images, for the script.
fn addresses_of(images: &[ImageTrailImage]) -> String {
    let addresses: Vec<&str> = images.iter().map(|image| image.src.as_str()).collect();
    addresses.join(ADDRESS_BREAK)
}

/// Images dropped behind the pointer as it crosses the area, each leaving
/// after a while or once enough others follow. Touch and reduced motion
/// draw none.
#[component]
pub fn ImageTrail(
    /// The images, in the order the trail draws them.
    images: Vec<ImageTrailImage>,
    /// What the area shows over the trail.
    children: Element,
    /// Classes of the area.
    #[props(into)]
    class: Option<String>,
    /// Classes of each image, such as its size.
    #[props(into)]
    image_class: Option<String>,
    /// How far the pointer moves between two images, in pixels.
    #[props(default = DEFAULT_DISTANCE)]
    distance: f64,
    /// The most images shown at once.
    #[props(default = DEFAULT_MAX_VISIBLE)]
    max_visible: usize,
    /// How long each image stays, in milliseconds.
    #[props(default = DEFAULT_LIFETIME)]
    lifetime: u64,
    /// Keeps the last images where they landed.
    #[props(default)]
    persist: bool,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let slot_count = slot_count_of(max_visible);
    let mut script = String::new();
    if !should_reduce_motion() {
        script = DRAW_TRAIL.replace("__DISTANCE__", &distance.to_string());
        script = script.replace("__MAX_VISIBLE__", &max_visible.to_string());
        script = script.replace("__LIFETIME__", &lifetime.to_string());
        script = script.replace("__PERSISTS__", &persist.to_string());
    }
    let page = use_page_script(&script, |_: bool| {});
    page.tell(&addresses_of(&images));
    let caller_class = class.unwrap_or_default();
    let root_class = cn(&[ROOT_CLASS, &caller_class]);
    let caller_image_class = image_class.unwrap_or_default();
    let picture_class = cn(&[IMAGE_CLASS, &caller_image_class]);

    rsx! {
        div {
            class: root_class,
            "data-ndekoui-script": page.mark(),
            onmounted: move |event| page.on_mounted(event),
            div {
                aria_hidden: "true",
                class: "pointer-events-none absolute inset-0 z-0 overflow-hidden",
                for slot_index in 0..slot_count {
                    div {
                        key: "{slot_index}",
                        class: "absolute top-0 left-0 opacity-0",
                        img {
                            alt: "",
                            draggable: "false",
                            decoding: "async",
                            class: picture_class.clone(),
                        }
                    }
                }
            }
            div { class: "relative z-10", {children} }
        }
    }
}
