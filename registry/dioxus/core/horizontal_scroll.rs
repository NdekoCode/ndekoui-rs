use dioxus::prelude::*;
use ndekoui_dioxus::motion::{ScrollContainer, scroll_script, use_page_script};
use ndekoui_dioxus::{cn, use_prefers_reduced_motion};

const FRAME_CLASS: &str = "sticky top-0 flex h-svh flex-col justify-center gap-6";

const FRAME_REDUCED_CLASS: &str = "motion-reduce:static motion-reduce:h-auto motion-reduce:py-8";

/// Slides the track with the scroll, over as much height as the track is
/// wider than its frame. The track is clipped, not scrolled, so the browser
/// cannot bring a focused card into view by itself: the page scrolls by the
/// distance that moves the card in.
const SLIDE: &str = r#"
const FOCUS_INSET = 24;
const reducesMotion = __REDUCED__;
const frame = element.firstElementChild;
const viewport = frame.firstElementChild;
const track = viewport.firstElementChild;
const bar = frame.children[1]?.firstElementChild;
const spacer = element.lastElementChild;
let distance = 0;
let sign = 1;
let travel = 0;
function drawBar(progress) {
  if (bar) {
    bar.style.transform = scaleTransform('scaleX', progress);
  }
}
function draw() {
  if (reducesMotion) {
    track.style.transform = 'none';
    return;
  }
  const progress = progressThrough(element, ['start start', 'end end']);
  travel = progress * distance;
  track.style.transform = offsetTransform('translateX', -travel * sign);
  drawBar(progress);
}
function measure() {
  const overflow = track.offsetWidth - viewport.clientWidth;
  distance = Math.max(0, overflow);
  sign = 1;
  if (getComputedStyle(viewport).direction === 'rtl') {
    sign = -1;
  }
  spacer.style.height = `${distance}px`;
  draw();
}
function startGapOf(card, frameRect) {
  if (sign < 0) {
    return frameRect.right - card.right;
  }
  return card.left - frameRect.left;
}
function revealFocused(event) {
  const card = event.target.getBoundingClientRect();
  const frameRect = viewport.getBoundingClientRect();
  const startsBefore = card.left < frameRect.left;
  const endsAfter = card.right > frameRect.right;
  const isFullyVisible = !startsBefore && !endsAfter;
  if (isFullyVisible || distance === 0) {
    return;
  }
  const shift = startGapOf(card, frameRect) - FOCUS_INSET;
  const wantedTravel = clamp(0, distance, travel + shift);
  const viewportHeight = container?.clientHeight ?? window.innerHeight;
  const scrollRange = element.offsetHeight - viewportHeight;
  const top = (wantedTravel - travel) * (scrollRange / distance);
  const scroller = container ?? window;
  scroller.scrollBy({ top, behavior: 'instant' });
}
const observer = new ResizeObserver(measure);
observer.observe(viewport);
observer.observe(track);
onClose(() => observer.disconnect());
measure();
followScroll(container, draw);
if (reducesMotion) {
  followScroll(viewport, () => drawBar(xProgressOf(viewport)));
} else {
  listen(viewport, 'focusin', revealFocused);
}
"#;

/// A row that stays in view while the page scrolls down, and slides
/// sideways with it from its first item to its last. Under reduced motion
/// it is a row to scroll by hand.
#[component]
pub fn HorizontalScroll(
    #[props(into)] class: Option<String>,
    /// The class of the frame that stays, which takes its height.
    #[props(into)]
    frame_class: Option<String>,
    /// The class of the row that slides.
    #[props(into)]
    track_class: Option<String>,
    /// The scrolling area to follow, instead of the page.
    container_ref: Option<ScrollContainer>,
    /// Draws how far the row has gone under it.
    #[props(default)]
    show_progress: bool,
    /// The name of the section for screen readers.
    #[props(into)]
    aria_label: Option<String>,
    children: Element,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let reduced = should_reduce_motion().to_string();
    let body = SLIDE.replace("__REDUCED__", &reduced);
    // The script finds the bar once, so showing it starts a new one.
    let body = format!("const showsProgress = {show_progress};{body}");
    let source = scroll_script(container_ref, &body);
    let page = use_page_script(&source, |_: ()| {});
    let caller_class = class.unwrap_or_default();
    let root_class = cn(&["relative", &caller_class]);
    let caller_frame_class = frame_class.unwrap_or_default();
    let frame_classes = cn(&[FRAME_CLASS, FRAME_REDUCED_CLASS, &caller_frame_class]);
    let caller_track_class = track_class.unwrap_or_default();
    let track_classes = cn(&["flex w-max gap-4 px-6", &caller_track_class]);

    rsx! {
        section {
            "data-ndekoui-script": page.mark(),
            onmounted: move |event| page.on_mounted(event),
            "aria-label": aria_label,
            class: root_class,
            div { class: frame_classes,
                div { class: "overflow-clip motion-reduce:overflow-x-auto",
                    div { style: "transform:none", class: track_classes, {children} }
                }
                if show_progress {
                    div {
                        "aria-hidden": "true",
                        class: "bg-foreground/10 mx-6 h-0.5 overflow-clip rounded-full",
                        div {
                            style: "transform:scaleX(0)",
                            class: "bg-primary h-full origin-left rtl:origin-right",
                        }
                    }
                }
            }
            div {
                "aria-hidden": "true",
                style: "height:0px",
                class: "motion-reduce:hidden",
            }
        }
    }
}
