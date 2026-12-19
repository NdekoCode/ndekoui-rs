//! Sharpens and rises a block into place the first time it scrolls into
//! view, as `app/_home/reveal.tsx` does (`reveal` in `tailwind.css`). One
//! page script watches every block of the page: it writes `data-inview` on
//! the element itself, which Dioxus never writes again.

use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use crate::site::page_events::use_page_events;

/// Watches the blocks once the page has drawn them, until it receives
/// `null`. A block counts as entered once it is a little inside the screen,
/// not at its very edge.
const REVEAL_WATCH: &str = r#"
await dioxus.recv();
const show = (entries, observer) => {
  for (const entry of entries) {
    if (!entry.isIntersecting) {
      continue;
    }
    entry.target.dataset.inview = "true";
    observer.unobserve(entry.target);
  }
};
const observer = new IntersectionObserver(show, {
  rootMargin: "0px 0px -12% 0px",
});
const blocks = document.querySelectorAll('[data-inview="false"]');
for (const block of blocks) {
  observer.observe(block);
}
await dioxus.recv();
observer.disconnect();
"#;

/// Watches the page's blocks for as long as the calling page lives.
pub fn use_reveal_watch() {
    let watch = use_page_events(REVEAL_WATCH, |(): ()| {});
    // Effects run once the blocks are on the page.
    use_effect(move || {
        let _ = watch.send(true);
    });
}

fn reveal_class_of(is_large: bool) -> &'static str {
    if is_large {
        return "reveal-plain";
    }
    "reveal"
}

#[component]
pub fn Reveal(
    /// Milliseconds after the block enters the screen, for a short stagger
    /// between neighbours.
    #[props(default)]
    delay: usize,
    /// Large blocks skip the blur and only fade and rise.
    #[props(default)]
    is_large: bool,
    #[props(default)] class: &'static str,
    children: Element,
) -> Element {
    let classes = cn(&[reveal_class_of(is_large), class]);
    rsx! {
        div {
            "data-inview": "false",
            style: "--reveal-delay:{delay}ms",
            class: classes,
            {children}
        }
    }
}
