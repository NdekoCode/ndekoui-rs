//! One giant line that runs with the scroll, as `app/_home/editor-marquee.tsx`
//! and `components/core/scroll-text-marquee.tsx` draw it: what an editor does
//! with the library, and the editors that do it. Scrolling speeds the line
//! up, and scrolling back turns it round. A page script moves the line, so
//! its frames ask nothing of Rust.

use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use crate::components::lib::brand_logos::{BrandLogo, BrandSlug};
use crate::site::page_events::use_page_events;

const MARQUEE_ID: &str = "home-editor-marquee";

/// Runs the line inside the element whose id it receives, until it receives
/// `null`. The line runs at 48px per second, four times faster for each
/// 1000px per second of scroll, whose speed a spring follows. It holds off
/// screen and with reduced motion. A tab put in the background stops the
/// frames, and on its return the line resumes: no step is longer than 40ms.
const RUN_LINE: &str = r#"
const speed = 48;
const boostPer1000Px = 4;
const stiffness = 400;
const damping = 50;
const longestStep = 0.04;
const springSteps = 5;

const root = document.getElementById(await dioxus.recv());
if (root === null) {
  return;
}
const line = root.firstElementChild;
const copy = line.firstElementChild;
const reducedMotion = window.matchMedia("(prefers-reduced-motion: reduce)");
let isInView = false;
let frame = null;
let last = 0;
let offset = 0;
let direction = -1;
let scrollY = window.scrollY;
let velocity = 0;
let velocityChange = 0;

const followScroll = (seconds, step) => {
  const target = (window.scrollY - scrollY) / seconds;
  scrollY = window.scrollY;
  const springStep = step / springSteps;
  for (let count = 0; count < springSteps; count += 1) {
    const pull = stiffness * (target - velocity);
    const drag = damping * velocityChange;
    velocityChange += (pull - drag) * springStep;
    velocity += velocityChange * springStep;
  }
};
const advance = (seconds) => {
  const step = Math.min(seconds, longestStep);
  followScroll(seconds, step);
  const boost = (velocity / 1000) * boostPer1000Px;
  if (boost < 0) {
    direction = 1;
  }
  if (boost > 0) {
    direction = -1;
  }
  offset += direction * speed * step * (1 + Math.abs(boost));
};
const place = () => {
  const width = copy.getBoundingClientRect().width;
  if (width <= 0) {
    return;
  }
  // The line starts again each time one copy has gone by.
  const passed = offset % width;
  const shown = (passed + width) % width;
  line.style.transform = `translateX(${shown - width}px)`;
};
const draw = (now) => {
  const seconds = (now - last) / 1000;
  last = now;
  if (seconds > 0) {
    advance(seconds);
    place();
  }
  frame = requestAnimationFrame(draw);
};
const stop = () => {
  if (frame !== null) {
    cancelAnimationFrame(frame);
    frame = null;
  }
};
const update = () => {
  stop();
  const shouldRun = isInView && !reducedMotion.matches;
  if (!shouldRun) {
    return;
  }
  last = performance.now();
  frame = requestAnimationFrame(draw);
};
const follow = (entries) => {
  isInView = entries.at(-1).isIntersecting;
  update();
};
const observer = new IntersectionObserver(follow);
observer.observe(root);
reducedMotion.addEventListener("change", update);
await dioxus.recv();
stop();
observer.disconnect();
reducedMotion.removeEventListener("change", update);
"#;

const COPIES: usize = 3;

const TILE: &str = "relative mx-[0.12em] inline-flex size-[0.8em] items-center justify-center rounded-[0.22em] bg-[linear-gradient(to_bottom,color-mix(in_oklab,var(--tile)_82%,white),var(--tile))] align-[-0.08em] shadow-[inset_0_1px_0_rgb(255_255_255/0.25),inset_0_0_0_1px_rgb(255_255_255/0.08),0_0.08em_0.2em_rgb(0_0_0/0.35)]";

/// An editor's mark on a tile in its own colour, set in the line of text
/// like an app icon among letters.
#[component]
fn EditorTile(
    mark: BrandSlug,
    /// How the tile sits in the line: a small turn and a nudge up or down.
    pose: &'static str,
) -> Element {
    let tile = mark.brand().hex;
    let classes = cn(&[TILE, pose]);
    rsx! {
        span { style: "--tile:{tile}", class: classes,
            BrandLogo { brand: mark, class: "size-[0.44em] text-white dark:text-white" }
        }
    }
}

#[component]
fn Phrase(text: &'static str) -> Element {
    rsx! {
        span { class: "mx-[0.1em]", "{text}" }
    }
}

#[component]
fn Line() -> Element {
    rsx! {
        Phrase { text: "Search it" }
        EditorTile { mark: BrandSlug::ClaudeCode, pose: "-rotate-6 -translate-y-[0.06em]" }
        Phrase { text: "fetch it" }
        EditorTile { mark: BrandSlug::Cursor, pose: "rotate-3 translate-y-[0.05em]" }
        Phrase { text: "install it" }
        EditorTile { mark: BrandSlug::Windsurf, pose: "-rotate-3" }
        Phrase { text: "from your editor" }
        EditorTile { mark: BrandSlug::Zed, pose: "rotate-6 -translate-y-[0.05em]" }
        EditorTile { mark: BrandSlug::Gemini, pose: "-rotate-12 translate-y-[0.06em]" }
    }
}

#[component]
pub fn EditorMarquee() -> Element {
    let run = use_page_events(RUN_LINE, |(): ()| {});
    // Effects run once the line is on the page.
    use_effect(move || {
        let _ = run.send(MARQUEE_ID);
    });
    rsx! {
        div {
            id: MARQUEE_ID,
            class: "flex overflow-hidden py-[0.12em] text-[4.5rem] leading-[1.2] font-semibold tracking-[-0.03em] whitespace-nowrap sm:text-[8rem] lg:text-[10.5rem]",
            div { class: "flex w-max",
                span { class: "shrink-0 pr-[0.4em]", Line {} }
                for _ in 1..COPIES {
                    span { aria_hidden: "true", class: "shrink-0 pr-[0.4em]", Line {} }
                }
            }
        }
    }
}
