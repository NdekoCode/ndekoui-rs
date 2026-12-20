use dioxus::prelude::*;
use ndekoui_dioxus::motion::{ScrollContainer, scroll_script, use_page_script};
use ndekoui_dioxus::{cn, use_prefers_reduced_motion};

/// The way the text runs at rest.
#[allow(dead_code, reason = "an app runs its text one way or the other")]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ScrollTextMarqueeDirection {
    #[default]
    Left,
    Right,
}

const ROOT_CLASS: &str =
    "flex overflow-hidden text-5xl leading-tight font-semibold whitespace-nowrap sm:text-7xl";

const COPY_CLASS: &str = "shrink-0 pr-[0.4em]";

/// Runs the track while it is in view, by one copy at most. A
/// bidirectional one turns with the scroll and keeps its way when the
/// scroll stops.
const RUN: &str = r#"
const reducesMotion = __REDUCED__;
const speed = __SPEED__;
const baseSign = __SIGN__;
const bidirectional = __BIDIRECTIONAL__;
const track = element.firstElementChild;
const copy = track.firstElementChild;
let sign = baseSign;
let offset = 0;
let copyWidth = 0;
let boostAt = scrollBoost();
function draw() {
  let shown = 0;
  if (copyWidth > 0) {
    shown = wrap(-copyWidth, 0, offset);
  }
  track.style.transform = `translateX(${shown}px)`;
}
function signFor(boost) {
  if (!bidirectional) {
    return baseSign;
  }
  if (boost < 0) {
    return -baseSign;
  }
  if (boost > 0) {
    return baseSign;
  }
  return sign;
}
const loop = frameLoop((now, delta) => {
  const boost = boostAt(now);
  sign = signFor(boost);
  const distanceAtRest = (speed * delta) / 1000;
  offset += sign * distanceAtRest * (1 + Math.abs(boost));
  draw();
  return true;
});
if (copy) {
  const observer = new ResizeObserver(() => {
    copyWidth = copy.getBoundingClientRect().width;
    draw();
  });
  observer.observe(copy);
  onClose(() => observer.disconnect());
}
if (!reducesMotion) {
  watchView(element, {}, (isInView) => {
    loop.stop();
    if (isInView) {
      boostAt = scrollBoost();
      loop.start();
    }
  });
}
"#;

fn sign_of(direction: ScrollTextMarqueeDirection) -> &'static str {
    match direction {
        ScrollTextMarqueeDirection::Left => "-1",
        ScrollTextMarqueeDirection::Right => "1",
    }
}

/// A line of large text that runs without end, faster while the page
/// scrolls. It rests out of view, and stays still under reduced motion.
#[component]
pub fn ScrollTextMarquee(
    /// How fast the text runs at rest, in pixels per second.
    #[props(default = 60.0)]
    speed: f64,
    #[props(default)] direction: ScrollTextMarqueeDirection,
    /// Turns the text around while the page scrolls up.
    #[props(default)]
    bidirectional: bool,
    /// How many copies of the text follow each other.
    #[props(default = 4)]
    repeat: usize,
    /// The scrolling area to follow, instead of the page.
    container_ref: Option<ScrollContainer>,
    #[props(into)] class: Option<String>,
    children: Element,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let reduced = should_reduce_motion().to_string();
    let body = RUN.replace("__REDUCED__", &reduced);
    let body = body.replace("__SPEED__", &speed.to_string());
    let body = body.replace("__SIGN__", sign_of(direction));
    let body = body.replace("__BIDIRECTIONAL__", &bidirectional.to_string());
    let source = scroll_script(container_ref, &body);
    let page = use_page_script(&source, |_: ()| {});
    let caller_class = class.unwrap_or_default();
    let root_class = cn(&[ROOT_CLASS, &caller_class]);

    rsx! {
        div {
            "data-ndekoui-script": page.mark(),
            onmounted: move |event| page.on_mounted(event),
            class: root_class,
            div { class: "flex w-max", style: "transform:translateX(0px)",
                for index in 0..repeat {
                    span {
                        key: "{index}",
                        "aria-hidden": (index > 0).then_some("true"),
                        class: COPY_CLASS,
                        {children.clone()}
                    }
                }
            }
        }
    }
}
