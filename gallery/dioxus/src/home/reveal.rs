use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use crate::site::page_events::use_page_events;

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

pub fn use_reveal_watch() {
    let watch = use_page_events(REVEAL_WATCH, |(): ()| {});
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
    #[props(default)] delay: usize,
    #[props(default)] is_large: bool,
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
