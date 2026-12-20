use dioxus::prelude::*;
use ndekoui_dioxus::motion::{ScrollContainer, scroll_script, use_page_script};
use ndekoui_dioxus::{cn, use_prefers_reduced_motion};

/// The way a row runs at rest.
#[allow(dead_code, reason = "an app runs its rows one way or the other")]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ScrollVelocityDirection {
    #[default]
    Left,
    Right,
}

const FIRST_COPY_COUNT: usize = 3;

/// The copy that screen readers and the keyboard reach; the others are
/// visual repeats.
const READABLE_COPY: usize = 1;

const FADE_CLASS: &str = "mask-x-from-85%";

/// Runs one row while the rows are in view, and tells how many copies it
/// needs: enough to cover the row twice over the width of one copy, so
/// neither edge ever shows a gap. The track starts one copy to the left, so
/// the readable copy sits at the left edge at rest.
const RUN: &str = r#"
const reducesMotion = __REDUCED__;
const speed = __SPEED__;
const baseSign = __SIGN__;
const reverses = __REVERSES__;
const leans = __LEANS__;
const track = element.firstElementChild;
const copy = track.children[__READABLE__];
let sign = baseSign;
let offset = 0;
let copyWidth = 0;
let tilt = 0;
let boostAt = scrollBoost();
function draw() {
  track.style.transform = `translateX(${offset - copyWidth}px) skewX(${tilt}deg)`;
}
function signFor(boost) {
  if (!reverses) {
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
function copyCountOf(rowWidth) {
  if (copyWidth <= 0) {
    return 3;
  }
  const covering = Math.ceil(rowWidth / copyWidth);
  return Math.min(covering + 2, 24);
}
const loop = frameLoop((now, delta) => {
  const boost = boostAt(now);
  sign = signFor(boost);
  if (copyWidth <= 0) {
    return true;
  }
  const boostSize = Math.abs(boost);
  const distanceAtRest = (speed * delta) / 1000;
  const travelled = offset + sign * distanceAtRest * (1 + boostSize);
  offset = wrap(-copyWidth, 0, travelled);
  if (leans) {
    tilt = Math.min(boostSize * 2, 6) * -sign;
  }
  draw();
  return true;
});
let copyCount = 0;
const observer = new ResizeObserver(() => {
  copyWidth = copy.getBoundingClientRect().width;
  draw();
  const nextCount = copyCountOf(element.getBoundingClientRect().width);
  if (nextCount !== copyCount) {
    copyCount = nextCount;
    dioxus.send(copyCount);
  }
});
observer.observe(element);
observer.observe(copy);
onClose(() => observer.disconnect());
if (!reducesMotion) {
  watchView(element.parentElement, {}, (isInView) => {
    loop.stop();
    if (isInView) {
      boostAt = scrollBoost();
      loop.start();
    }
  });
}
"#;

/// What a `ScrollVelocity` hands its rows.
#[derive(Clone, Copy)]
struct ScrollVelocityContext {
    container_ref: Option<ScrollContainer>,
    reverse_on_scroll_up: bool,
    lean: bool,
}

fn sign_of(direction: ScrollVelocityDirection) -> &'static str {
    match direction {
        ScrollVelocityDirection::Left => "-1",
        ScrollVelocityDirection::Right => "1",
    }
}

fn padding_of(gap: f64) -> String {
    if gap == 0.0 {
        return "padding-inline-end:0".to_string();
    }
    format!("padding-inline-end:{gap}px")
}

/// Rows of content that run without end, faster while the page scrolls.
/// They rest out of view, and stay still under reduced motion.
#[component]
pub fn ScrollVelocity(
    /// The scrolling area to follow, instead of the page.
    container_ref: Option<ScrollContainer>,
    /// Turns the rows around while the page scrolls up.
    #[props(default = true)]
    reverse_on_scroll_up: bool,
    /// Leans the rows against the way they run, with the speed.
    #[props(default = true)]
    lean: bool,
    /// Fades the rows out at both ends.
    #[props(default = true)]
    fade: bool,
    #[props(into)] class: Option<String>,
    /// The `ScrollVelocityRow`s.
    children: Element,
) -> Element {
    use_context_provider(|| ScrollVelocityContext {
        container_ref,
        reverse_on_scroll_up,
        lean,
    });
    let mut fade_class = "";
    if fade {
        fade_class = FADE_CLASS;
    }
    let caller_class = class.unwrap_or_default();
    let root_class = cn(&["flex flex-col overflow-hidden", fade_class, &caller_class]);

    rsx! {
        div { class: root_class, {children} }
    }
}

/// One row of a `ScrollVelocity`. Its content repeats as often as the row
/// needs; only one copy reaches screen readers and the keyboard.
#[component]
pub fn ScrollVelocityRow(
    /// How fast the row runs at rest, in pixels per second.
    #[props(default = 40.0)]
    speed: f64,
    #[props(default)] direction: ScrollVelocityDirection,
    /// The space after each copy, in pixels.
    #[props(default = 32.0)]
    gap: f64,
    #[props(into)] class: Option<String>,
    children: Element,
) -> Element {
    let context = use_context::<ScrollVelocityContext>();
    let should_reduce_motion = use_prefers_reduced_motion();
    let mut copy_count = use_signal(|| FIRST_COPY_COUNT);
    let reduced = should_reduce_motion().to_string();
    let readable = READABLE_COPY.to_string();
    let body = RUN.replace("__REDUCED__", &reduced);
    let body = body.replace("__SPEED__", &speed.to_string());
    let body = body.replace("__SIGN__", sign_of(direction));
    let body = body.replace("__REVERSES__", &context.reverse_on_scroll_up.to_string());
    let body = body.replace("__LEANS__", &context.lean.to_string());
    let body = body.replace("__READABLE__", &readable);
    let source = scroll_script(context.container_ref, &body);
    let page = use_page_script(&source, move |count: usize| copy_count.set(count));
    let caller_class = class.unwrap_or_default();
    let root_class = cn(&["flex overflow-hidden", &caller_class]);
    let copy_style = padding_of(gap);

    rsx! {
        div {
            "data-ndekoui-script": page.mark(),
            onmounted: move |event| page.on_mounted(event),
            class: root_class,
            div {
                class: "flex w-max shrink-0 whitespace-nowrap",
                style: "transform:translateX(0px) skewX(0deg)",
                for index in 0..copy_count() {
                    RowCopy { key: "{index}", index, style: copy_style.clone(), {children.clone()} }
                }
            }
        }
    }
}

/// One copy of a row's content.
#[component]
fn RowCopy(index: usize, style: String, children: Element) -> Element {
    let is_repeated = index != READABLE_COPY;
    let aria_hidden = is_repeated.then_some("true");
    // Dioxus writes `inert="false"` for `false`, which browsers read as
    // inert, so the readable copy has no attribute at all.
    let inert = is_repeated.then_some(true);

    rsx! {
        div {
            "aria-hidden": aria_hidden,
            inert,
            class: "flex shrink-0 items-center",
            style,
            {children}
        }
    }
}
